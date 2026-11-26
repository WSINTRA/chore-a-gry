// A cob's markings laid over its coat (marks.rs; assets/MAPS.md, "Markings"): white wherever the
// markings mask is under this part's level. The mask is the red of the horse's roughness map
// (`tools/maps` puts `horse_mk.png` there): on the legs the height above the ground in metres, on
// the face 0.1 in a star, 0.2 in a stripe, 0.3 in a blaze, 0.4 in a bald face, 1 elsewhere. The
// hair's relief and roughness are the maps' as before; only the colour changes.
import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    forward_io::{VertexOutput, FragmentOutput},
};

struct Marking {
    // x: the level (white where the mask is under it), y: on (1) or the coat as it is (0)
    params: vec4<f32>,
    // the white, linear (w unused)
    white: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> marking: Marking;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var mask_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var mask_samp: sampler;

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var uv = vec2<f32>(0.0);
@if(VERTEX_UVS_A) {
    uv = in.uv;
}
    let m = textureSample(mask_tex, mask_samp, uv).r;
    // a soft edge a pixel or so wide, however near or far
    let aa = max(fwidth(m) * 0.75, 0.004);
    let w = (1.0 - smoothstep(marking.params.x - aa, marking.params.x + aa, m)) * marking.params.y;

    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(pbr_input.material.flags, pbr_input.material.alpha_cutoff, pbr_input.material.base_color);
    let c = pbr_input.material.base_color.rgb;
    pbr_input.material.base_color = vec4<f32>(mix(c, marking.white.rgb, w), pbr_input.material.base_color.a);

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
