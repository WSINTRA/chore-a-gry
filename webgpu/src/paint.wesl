// Lacquered car paint and window glass: the standard physically based material with three things
// put right or added.
//
// 1. The clear coat's normal. With a normal prepass on the camera (ambient occlusion needs one)
//    the stock shader reads the surface normal back from the prepass and never sets the clear
//    coat's, which is left as zero: the coat's Fresnel term then comes out as 1 everywhere and
//    the whole panel mirrors the sky at full strength ("everything goes white"). The coat lies
//    smooth over the paint, so it takes the mesh normal.
// 2. Glass. A blended surface is not in the prepass, so the normal read back there belongs to
//    whatever is behind the pane. Glass takes the mesh normal too, reflects at full strength
//    whatever its tint lets through, and lets less through the more it reflects.
// 3. Metallic flake: tiny mirrors under the lacquer, each tilted its own way.
// 4. Something to reflect. The environment light is the sky alone, and a polished panel that
//    mirrors only a smooth sky reads as satin. Below a skyline the mirror image is replaced by
//    the town: a band of roofs and trees in shade, then sunlit ground, their brightness taken
//    from the sky light of the moment. It is a stand-in for real reflections of the scene, and
//    what makes the horizon line run along a car's flank.
import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings as view_bindings,
};

struct Lacquer {
    // x: how far the flakes tilt (0 = solid colour), y: flakes per unit of uv,
    // z: 1 for glass, w: metallic of the paint under the lacquer
    params: vec4<f32>,
    // x: how much of the roughness map's variation the pigment keeps, y: the roughness it varies
    // about, z: strength of the reflected town (0 = sky only), w: roughness of the mirror layer
    // (the lacquer, or the glass itself)
    more: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> lacquer: Lacquer;

fn flake_hash(p: vec2<f32>) -> vec3<f32> {
    var q = fract(vec3<f32>(p.x, p.y, p.x) * vec3<f32>(0.1031, 0.1030, 0.0973));
    q = q + dot(q, q.yxz + 33.33);
    return fract((q.xxy + q.yxx) * q.zyx);
}

/// Sky light as the mirror layer sees it in a direction, and the sky's light on level ground.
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

fn sky_on_ground() -> vec3<f32> {
    let i = view_bindings::light_probes.view_cubemap_index;
    if i < 0 {
        return vec3<f32>(0.0);
    }
    let up = vec3<f32>(0.0, 1.0, 0.0);
@if(MULTIPLE_LIGHT_PROBES_IN_ARRAY) {
    return textureSampleLevel(view_bindings::diffuse_environment_maps[i], view_bindings::environment_map_sampler, up, 0.0).rgb
        * view_bindings::light_probes.intensity_for_view;
} @else {
    return textureSampleLevel(view_bindings::diffuse_environment_map, view_bindings::environment_map_sampler, up, 0.0).rgb
        * view_bindings::light_probes.intensity_for_view;
}
}

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    // derivatives first, while control flow is still uniform
    var flake_cell = vec2<f32>(0.0);
    var flake_fade = 0.0;
@if(VERTEX_UVS_A) {
    flake_cell = in.uv * lacquer.params.y;
    let fw = fwidth(flake_cell);
    // flakes smaller than a pixel only make noise: fade them out with distance
    flake_fade = clamp(1.5 - 0.6 * max(fw.x, fw.y), 0.0, 1.0);
}

    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color
    );

    let mesh_n = normalize(pbr_input.world_normal);
    pbr_input.clearcoat_N = mesh_n;

    let glass = lacquer.params.z > 0.5;
    var alpha = pbr_input.material.base_color.a;
    if glass {
        pbr_input.N = mesh_n;
        // the tint's own colour is what the pane adds to what is behind it
        pbr_input.material.base_color = vec4<f32>(pbr_input.material.base_color.rgb * alpha, 1.0);
        let n_dot_v = clamp(dot(mesh_n, pbr_input.V), 0.0, 1.0);
        let fresnel = 0.04 + 0.96 * pow(1.0 - n_dot_v, 5.0);
        alpha = alpha + (1.0 - alpha) * fresnel;
    } else {
        pbr_input.material.metallic = max(pbr_input.material.metallic, lacquer.params.w);
        // the map's wear and smears are on the pigment; under lacquer most of that evens out
        pbr_input.material.perceptual_roughness = clamp(
            lacquer.more.y + (pbr_input.material.perceptual_roughness - lacquer.more.y) * lacquer.more.x, 0.05, 1.0);
        let tilt = lacquer.params.x * flake_fade;
        if tilt > 0.0 {
            let h = flake_hash(floor(flake_cell)) - vec3<f32>(0.5);
            pbr_input.N = normalize(pbr_input.N + h * tilt);
        }
    }

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    if glass {
        out.color.a = alpha;
    }

    // the town in the mirror layer, in place of the sky below the skyline
    let scene = lacquer.more.z;
    if scene > 0.0 {
        let r = reflect(-pbr_input.V, mesh_n);
        let az = atan2(r.z, r.x);
        // roofs and tree tops: a ragged line a few degrees up
        let skyline = 0.045 + 0.022 * sin(az * 7.0) + 0.014 * sin(az * 23.0 + 1.3) + 0.008 * sin(az * 61.0);
        let below = 1.0 - smoothstep(skyline - 0.012, skyline + 0.012, r.y);
        if below > 0.0 {
            var sun_up = 0.0;
            if view_bindings::lights.n_directional_lights > 0u {
                sun_up = clamp(view_bindings::lights.directional_lights[0].direction_to_light.y, 0.0, 1.0);
            }
            let ground_light = sky_on_ground();
            // sunlit ground (grass, tarmac, paving), and the shaded faces of what stands on it
            let ground = ground_light * vec3<f32>(0.16, 0.17, 0.13) * (1.0 + 3.0 * sun_up);
            let walls = ground_light * vec3<f32>(0.10, 0.09, 0.08);
            let town = mix(ground, walls, smoothstep(-0.07, -0.01, r.y));
            let n_dot_v = clamp(dot(mesh_n, pbr_input.V), 0.0, 1.0);
            var strength = (0.04 + 0.96 * pow(1.0 - n_dot_v, 5.0)) * scene;
            if !glass {
                strength = strength * pbr_input.material.clearcoat;
            }
            let swap = (town - sky_mirror(r, lacquer.more.w)) * strength * below * view_bindings::view.exposure;
            out.color = vec4<f32>(max(out.color.rgb + swap, vec3<f32>(0.0)), out.color.a);
        }
    }
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
