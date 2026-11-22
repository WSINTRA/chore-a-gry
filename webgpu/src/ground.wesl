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
//    exchanged for what was drawn there LAST frame (the copy Bevy keeps of the opaque pass for
//    refraction: `view_transmission_texture`). A frame late is not seen under temporal
//    anti-aliasing; it is what lets this run in the forward pass, on an opaque surface that
//    keeps its place in the depth prepass (ambient occlusion, motion vectors).
//    One ray a pixel: rough surfaces jitter it and the anti-aliasing blurs the result.
import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings as view_bindings,
    view_transformations::position_world_to_ndc,
    utils::interleaved_gradient_noise,
};
import bevy_pbr::ssr::raymarch;

struct Wet {
    // x: wetness 0..1, y: how readily puddles form (0 none), z: 1 = mirror the scene,
    // w: rain falling now 0..1 (rings on the puddles)
    params: vec4<f32>,
    // x: steps of the march, y: how thick things in the depth buffer are taken to be (m),
    // z: how far the march reaches (m), w: unused
    more: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> wet: Wet;

fn hash2(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    q = q + dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash2(i), hash2(i + vec2<f32>(1.0, 0.0)), u.x), mix(hash2(i + vec2<f32>(0.0, 1.0)), hash2(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}

/// Sky light along a direction, as a surface of this roughness mirrors it.
fn sky_mirror(dir: vec3<f32>, rough: f32) -> vec3<f32> {
    let d = vec3<f32>(dir.x, dir.y, -dir.z);
    let i = view_bindings::light_probes.view_cubemap_index;
    if i < 0 {
        return vec3<f32>(0.0);
    }
@if(MULTIPLE_LIGHT_PROBES_IN_ARRAY) {
    let lod = rough * f32(textureNumLevels(view_bindings::specular_environment_maps[i]) - 1u);
    return textureSampleLevel(view_bindings::specular_environment_maps[i], view_bindings::environment_map_sampler, d, lod).rgb
        * view_bindings::light_probes.intensity_for_view;
} @else {
    let lod = rough * f32(view_bindings::light_probes.smallest_specular_mip_level_for_view);
    return textureSampleLevel(view_bindings::specular_environment_map, view_bindings::environment_map_sampler, d, lod).rgb
        * view_bindings::light_probes.intensity_for_view;
}
}

/// What lies along `r` from a point on the surface: its colour as drawn last frame (already
/// exposed), and in alpha how far to believe it (0 = nothing found: keep the sky).
fn mirror_scene(world_pos: vec3<f32>, n: vec3<f32>, r: vec3<f32>, jitter: f32) -> vec4<f32> {
@if(DEPTH_PREPASS && VIEW_TRANSMISSION_TEXTURE) {
    let depth_size = vec2<f32>(textureDimensions(view_bindings::depth_prepass_texture));
    var rm = raymarch::depth_ray_march_new_from_depth(depth_size);
    raymarch::depth_ray_march_from_cs(&rm, position_world_to_ndc(world_pos + n * 0.04));
    raymarch::depth_ray_march_to_ws(&rm, world_pos + r * wet.more.z);
    rm.linear_steps = u32(wet.more.x);
    rm.bisection_steps = 4u;
    rm.use_secant = true;
    rm.depth_thickness_linear_z = wet.more.y;
    rm.jitter = jitter;
    rm.march_behind_surfaces = false;
    let res = raymarch::depth_ray_march_march(&rm);
    if res.hit {
        let c = textureSampleLevel(view_bindings::view_transmission_texture, view_bindings::view_transmission_sampler, res.hit_uv, 0.0).rgb;
        // nothing is known beyond the edge of the screen: let go of the reflection towards it
        let e = min(res.hit_uv, vec2<f32>(1.0) - res.hit_uv);
        let edge = smoothstep(0.0, 0.06, e.x) * smoothstep(0.0, 0.06, e.y);
        return vec4<f32>(c, edge * (1.0 - smoothstep(0.8, 1.0, res.hit_t)));
    }
}
    return vec4<f32>(0.0);
}

/// Rings spreading from raindrops on standing water: a tilt to add to the normal.
fn rain_rings(p: vec2<f32>, t: f32) -> vec2<f32> {
    var tilt = vec2<f32>(0.0);
    for (var k = 0; k < 2; k++) {
        let scale = 2.3 + f32(k) * 1.7;
        let cell = floor(p * scale + f32(k) * 17.0);
        let h = hash2(cell);
        let centre = (cell - f32(k) * 17.0 + vec2<f32>(0.25 + 0.5 * h, 0.25 + 0.5 * fract(h * 7.3))) / scale;
        let age = fract(t * (0.7 + 0.5 * h) + h * 13.0);
        let d = p - centre;
        let dist = length(d);
        let ring = dist * scale * 2.2 - age * 1.4;
        let wave = sin(ring * 22.0) * exp(-ring * ring * 30.0) * (1.0 - age);
        tilt += normalize(d + vec2<f32>(1e-5)) * wave;
    }
    return tilt;
}

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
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
    var rough = mix(rough_in, min(rough_in, 0.34), damp);
    rough = mix(rough, 0.05, puddle);
    pbr_input.material.perceptual_roughness = rough;
    var n = normalize(mix(pbr_input.N, mesh_n, puddle));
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
        let n_dot_v = clamp(dot(n, pbr_input.V), 0.0, 1.0);
        let fresnel = 0.03 + 0.97 * pow(1.0 - n_dot_v, 5.0);
        let noise = interleaved_gradient_noise(in.position.xy, view_bindings::globals.frame_count);
        // a rough surface mirrors a cone of directions: one of them a frame
        let spread = rough * rough * 1.6;
        let wobble = vec3<f32>(hash2(in.position.xy + noise * 61.0) - 0.5, 0.0, hash2(in.position.yx + noise * 37.0) - 0.5) * spread;
        let r = normalize(reflect(-pbr_input.V, n) + wobble);
        let hit = mirror_scene(in.world_position.xyz, n, r, noise);
        if hit.a > 0.0 {
            let swap = (hit.rgb - sky_mirror(r, rough) * view_bindings::view.exposure) * fresnel * gloss * hit.a;
            out.color = vec4<f32>(max(out.color.rgb + swap, vec3<f32>(0.0)), out.color.a);
        }
    }
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
