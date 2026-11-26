// Roads, pavements and yards after rain: the standard physically based material, made wet and
// given something real to mirror.
//
// 1. Wetness (`wet.params.x`, 0 dry .. 1 just rained on). A damp surface is darker (water fills
//    the pores) and glossier; where the ground is low the water stands, and a puddle is a flat
//    mirror whatever the surface under it. Low spots are not known to the shader (the terrain is
//    drawn flat between kerbs), so they are placed by a slow noise over the map: the same
//    puddles every time, more and larger the wetter it is.
// 2. Reflections of the scene. The environment light is the sky alone; here the mirror direction
//    is marched through the depth buffer and, where it meets something, the sky's reflection is
//    exchanged for what was drawn there LAST frame (`reflect.wesl`, shared with open water). A
//    frame late is not seen under temporal anti-aliasing; it is what lets this run in the
//    forward pass, on an opaque surface that keeps its place in the depth prepass (ambient
//    occlusion, motion vectors).
//    One ray a pixel: rough surfaces jitter it and the anti-aliasing blurs the result.
import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing, calculate_F0_dielectric},
    pbr_lighting::F_AB,
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings as view_bindings,
    utils::interleaved_gradient_noise,
};
import chore_client::reflect::{hash2, noise2, sky_mirror, mirror_scene_late, rain_rings};

struct Wet {
    // x: wetness 0..1, y: how readily puddles form (0 none), z: 1 = mirror the scene,
    // w: rain falling now 0..1 (rings on the puddles)
    params: vec4<f32>,
    // x: steps of the march, y: how thick things in the depth buffer are taken to be (m),
    // z: how far the march reaches (m), w: unused
    more: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> wet: Wet;

// The open country (`wet.more.w`: 1 heather moor, 2 a crop in rows, 3 meadow; never wet here):
// the texture is a few metres' repeat, and from above the same marks stood in a grid over the
// whole moor or field (V46, as the pasture's had, V18). Two copies of it are laid over each
// other, each drifted by its own slow warp of the map (so neither sits on a lattice: their
// repeats wander and never line up), the second turned as well on the moor and the meadow; a
// slow noise picks between them, patches of some thirty metres. The warps change smoothly, so
// no seam shows where one patch gives way to the next. A crop's rows run one way: there both
// copies drift only along them, and the rows go on unbroken. Then the larger variation the
// small repeat cannot hold: a moor's patches of heather in flower, bleached grass and dark peat,
// a field ripening unevenly, a meadow greener in its hollows, each tens of metres across.
fn warp(p: vec2<f32>, s: f32) -> vec2<f32> {
    return vec2<f32>(noise2(p * 0.013 + s), noise2(p * 0.013 + s + 41.7)) * 2.0;
}

fn country(in: VertexOutput, is_front: bool) -> FragmentOutput {
    let mode = wet.more.w;
    let p = in.world_position.xz;
    var a = in;
    var b = in;
@if(VERTEX_UVS_A) {
    let wa = warp(p, 0.0);
    let wb = warp(p, 13.1);
    if mode > 1.5 && mode < 2.5 {
        a.uv = in.uv + vec2<f32>(0.0, wa.x);
        b.uv = in.uv + vec2<f32>(0.0, 0.37 + wb.y);
    } else {
        a.uv = in.uv + wa;
        let r = mat2x2<f32>(0.6, 0.8, -0.8, 0.6);
        b.uv = r * in.uv + wb + vec2<f32>(0.29, 0.61);
    }
}
    var pa = pbr_input_from_standard_material(a, is_front);
    let pb = pbr_input_from_standard_material(b, is_front);
    let w = smoothstep(0.3, 0.7, noise2(p * 0.034 + 5.0));
    var color = mix(pa.material.base_color.rgb, pb.material.base_color.rgb, w);
    pa.N = normalize(mix(pa.N, pb.N, w));
    pa.material.perceptual_roughness = mix(pa.material.perceptual_roughness, pb.material.perceptual_roughness, w);
    // the larger variation
    let m1 = noise2(p * 0.011 + 17.0);
    let m2 = noise2(p * 0.045 + 3.0) * 0.6 + noise2(p * 0.13 + 8.0) * 0.4;
    let m3 = noise2(p * 0.07 + 29.0);
    if mode < 1.5 {
        // heather in flower, darker and purpler; bleached moor grass; the odd black peat hag
        color = mix(color, color * vec3<f32>(0.82, 0.66, 0.86), smoothstep(0.5, 0.78, m2) * 0.8);
        color = mix(color, color * vec3<f32>(1.12, 1.08, 0.86), smoothstep(0.55, 0.85, m1) * (1.0 - smoothstep(0.5, 0.78, m2)) * 0.7);
        color = color * (1.0 - smoothstep(0.72, 0.92, m3) * 0.25);
    } else if mode < 2.5 {
        // ripening unevenly: greener in some parts of the field, golder in others
        color = mix(color * vec3<f32>(0.9, 1.03, 0.88), color * vec3<f32>(1.04, 1.0, 0.86), smoothstep(0.25, 0.75, m1));
        color = color * (0.92 + 0.12 * m2);
    } else {
        color = mix(color * vec3<f32>(0.9, 1.04, 0.88), color * vec3<f32>(1.08, 1.03, 0.86), smoothstep(0.3, 0.7, m1));
        color = color * (0.9 + 0.14 * m2);
    }
    color = color * (0.92 + 0.16 * m1);
    pa.material.base_color = vec4<f32>(color, pa.material.base_color.a);
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pa);
    out.color = main_pass_post_lighting_processing(pa, out.color);
    return out;
}

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    if wet.more.w > 0.5 {
        return country(in, is_front);
    }
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color
    );

    let mesh_n = normalize(pbr_input.world_normal);
    let p = in.world_position.xz;
    // only what faces the sky holds water; a kerb face or a wall is merely damp
    let level = smoothstep(0.6, 0.96, mesh_n.y);
    let wetness = wet.params.x;
    let patchy = noise2(p * 0.23) * 0.6 + noise2(p * 0.9 + 7.0) * 0.4;
    let damp = clamp(wetness * (0.7 + 0.6 * patchy), 0.0, 1.0) * (0.45 + 0.55 * level);
    // standing water: the low spots of a slow noise, and the relief of the surface itself
    // keeps the shoreline ragged (the normal map's tilt stands in for height)
    let low = noise2(p * 0.19) * 0.55 + noise2(p * 0.53 + 3.0) * 0.45;
    let reach = wetness * wet.params.y;
    let shore = 0.17 + 0.24 * reach;
    let rough_in = pbr_input.material.perceptual_roughness;
    var puddle = (1.0 - smoothstep(shore - 0.05, shore + 0.02, low + (rough_in - 0.8) * 0.06)) * level * step(0.02, reach);

    var color = pbr_input.material.base_color.rgb;
    color = color * mix(1.0, 0.58, damp);
    color = mix(color, color * 0.72, puddle);
    pbr_input.material.base_color = vec4<f32>(color, pbr_input.material.base_color.a);
    // At the shore the water first fills the surface's relief (the normal goes flat), and then
    // each speck of the surface (2.5 cm) is either under standing water or not: its roughness is
    // the damp road's or the mirror's, never one between. A roughness ramped from 0.34 down to
    // 0.05 passed through the 0.1-0.25 whose highlight is the broadest bright one for a low sun,
    // and every puddle had a white rim round it (P37); the specks average the two looks instead.
    let filled = smoothstep(0.0, 0.4, puddle);
    let still = smoothstep(0.3, 1.0, puddle);
    let deep = select(0.0, 1.0, hash2(floor(p * 40.0)) < still);
    var rough = mix(rough_in, min(rough_in, 0.34), damp);
    rough = mix(rough, 0.05, deep);
    pbr_input.material.perceptual_roughness = rough;
    var n = normalize(mix(pbr_input.N, mesh_n, filled));
    if wet.params.w > 0.0 && puddle > 0.01 {
        let tilt = rain_rings(p, view_bindings::globals.time) * 0.25 * wet.params.w * puddle;
        n = normalize(n + vec3<f32>(tilt.x, 0.0, tilt.y));
    }
    pbr_input.N = n;

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);

    // the scene in the wet surface, in place of the sky
    let gloss = (1.0 - smoothstep(0.22, 0.5, rough)) * wet.params.z;
    if gloss > 0.01 {
        let n_dot_v = clamp(dot(n, pbr_input.V), 0.0001, 1.0);
        // exactly the weight the lighting gave the sky it mirrored (Bevy's split-sum term with
        // its specular occlusion), so that the sky taken away is the sky that was put there.
        // Schlick's Fresnel, at full strength where the ambient occlusion had dimmed the sky,
        // took away more than had been added: the blue went below nothing and was clipped, and
        // the brick left over showed as orange "lava", and the occluded road along the kerbs as
        // dark smears
        let f_ab = F_AB(rough, n_dot_v);
        let f0 = calculate_F0_dielectric(pbr_input.material.reflectance);
        let fresnel = (f0 * f_ab.x + f_ab.y) * pbr_input.specular_occlusion;
        let noise = interleaved_gradient_noise(in.position.xy, view_bindings::globals.frame_count);
        // a rough surface mirrors a cone of directions: one of them a frame
        let spread = rough * rough * 1.6;
        let wobble = vec3<f32>(hash2(in.position.xy + noise * 61.0) - 0.5, 0.0, hash2(in.position.yx + noise * 37.0) - 0.5) * spread;
        let r = normalize(reflect(-pbr_input.V, n) + wobble);
        let hit = mirror_scene_late(in.world_position.xyz, n, r, noise, wet.more.xyz);
        if hit.a > 0.0 {
            let swap = (hit.rgb - sky_mirror(r, rough) * view_bindings::view.exposure) * fresnel * gloss * hit.a;
            out.color = vec4<f32>(max(out.color.rgb + swap, vec3<f32>(0.0)), out.color.a);
        }
    }
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
