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
import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    forward_io::{VertexOutput, FragmentOutput},
};

struct Lacquer {
    // x: how far the flakes tilt (0 = solid colour), y: flakes per unit of uv,
    // z: 1 for glass, w: metallic of the paint under the lacquer
    params: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> lacquer: Lacquer;

fn flake_hash(p: vec2<f32>) -> vec3<f32> {
    var q = fract(vec3<f32>(p.x, p.y, p.x) * vec3<f32>(0.1031, 0.1030, 0.0973));
    q = q + dot(q, q.yxz + 33.33);
    return fract((q.xxy + q.yxx) * q.zyx);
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
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
