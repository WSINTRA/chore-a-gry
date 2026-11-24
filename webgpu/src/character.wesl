// A skinned character shaded by what each texel is made of (character.rs; assets/MAPS.md, "The ID
// pass"). The class is in the top three bits of the ID texture's red, the way up the island in
// the low five; green is the density of the woven detail (cloth) or the light thin skin lets
// through (skin). On top of the standard physically based material:
//
// - skin: a lower specular (4% is for most dielectrics, skin is nearer 2.8%), a second, tight,
//   oily lobe (the clear coat, whose normal must be set: see paint.wesl, point 1), the sun's
//   light scattered under the skin round into the shadow side (Penner's pre-integrated table,
//   read at the curvature the screen derivatives give), red at the edge of a cast shadow, and
//   light through the ears and fingers from behind (diffuse transmission, per texel);
// - cloth: a sheen lobe (Charlie distribution, Neubelt visibility) for the sun, a grazing sheen
//   from the sky, and on tweed a herringbone woven into the normal and the colour, laid along the
//   island's way up and faded out before it would shimmer;
// - leather: a little clear coat, rougher or smoother; metal: smoother; the eyes: a wet coat.
import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings as view_bindings,
    mesh_view_types,
    mesh_types::MESH_FLAGS_SHADOW_RECEIVER_BIT,
    pbr_lighting as lighting,
    shadows,
};

struct Params {
    skin: vec4<f32>,
    skin2: vec4<f32>,
    cloth: vec4<f32>,
    more: vec4<f32>,
    hard: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> params: Params;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var id_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var id_samp: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var lut_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var lut_samp: sampler;

const SKIN: u32 = 1u;
const COTTON: u32 = 2u;
const TWEED: u32 = 3u;
const LEATHER: u32 = 4u;
const METAL: u32 = 5u;
const EYE: u32 = 7u;
const PI: f32 = 3.14159265;
// curvature (1/m) of the last row of the scattering table (tools/maps, ids.rs: 0.5 / mm)
const LUT_CURV: f32 = 500.0;

/// The sky's light on a surface facing `n` (the diffuse environment map), as paint.wesl reads it.
fn sky_light(n: vec3<f32>) -> vec3<f32> {
    let i = view_bindings::light_probes.view_cubemap_index;
    if i < 0 {
        return vec3<f32>(0.0);
    }
    let d = vec3<f32>(n.x, n.y, -n.z);
@if(MULTIPLE_LIGHT_PROBES_IN_ARRAY) {
    return textureSampleLevel(view_bindings::diffuse_environment_maps[i], view_bindings::environment_map_sampler, d, 0.0).rgb
        * view_bindings::light_probes.intensity_for_view;
} @else {
    return textureSampleLevel(view_bindings::diffuse_environment_map, view_bindings::environment_map_sampler, d, 0.0).rgb
        * view_bindings::light_probes.intensity_for_view;
}
}

/// The light a directional light brings to a surface square on to it (its colour, through the
/// atmosphere), from Bevy's own code for it: a white diffuse surface facing it and seen from it.
fn sun_light(i: u32, p: vec3<f32>) -> vec3<f32> {
    let L = view_bindings::lights.directional_lights[i].direction_to_light.xyz;
    var li: lighting::LightingInput;
    li.layers[lighting::LAYER_BASE].NdotV = 1.0;
    li.layers[lighting::LAYER_BASE].N = L;
    li.layers[lighting::LAYER_BASE].R = L;
    li.layers[lighting::LAYER_BASE].perceptual_roughness = 1.0;
    li.layers[lighting::LAYER_BASE].roughness = 1.0;
    li.P = p;
    li.V = L;
    li.diffuse_color = vec3<f32>(PI);
    li.metallic = 0.0;
    li.F0_dielectric = vec3<f32>(0.0);
    li.F0_metallic = vec3<f32>(0.0);
    // (the energy compensation divides by these: keep them off zero)
    li.F_ab = vec2<f32>(1.0, 0.0);
@if(STANDARD_MATERIAL_CLEARCOAT) {
    li.layers[lighting::LAYER_CLEARCOAT].NdotV = 1.0;
    li.layers[lighting::LAYER_CLEARCOAT].N = L;
    li.layers[lighting::LAYER_CLEARCOAT].R = L;
    li.layers[lighting::LAYER_CLEARCOAT].perceptual_roughness = 1.0;
    li.layers[lighting::LAYER_CLEARCOAT].roughness = 1.0;
    li.clearcoat_strength = 0.0;
}
@if(STANDARD_MATERIAL_ANISOTROPY) {
    li.anisotropy = 0.0;
    li.Ta = vec3<f32>(1.0, 0.0, 0.0);
    li.Ba = vec3<f32>(0.0, 0.0, 1.0);
}
    return lighting::directional_light(i, &li, true);
}

/// Herringbone over pattern coordinates `q` (1 = one repeat: two columns of diagonal ribs, which
/// lean opposite ways): height 0..1 and its gradient in `q`. `rib` and `col` fade the ribs and
/// the columns' seams out as they get smaller than a pixel.
fn herringbone(q: vec2<f32>, rib: f32, col: f32) -> vec3<f32> {
    let cx = q.x * 2.0;
    let c = floor(cx);
    let fx = cx - c;
    let s = select(-1.0, 1.0, (i32(c) & 1) == 0);
    // three ribs a repeat, at 45 degrees, leaning with the column
    let ph = (q.y + s * fx * 0.5) * 3.0;
    let h_rib = 0.5 + 0.5 * sin(2.0 * PI * ph);
    let d_rib = PI * cos(2.0 * PI * ph);
    // where two columns meet the ribs break: a shallow groove
    let e = min(fx, 1.0 - fx);
    let g = smoothstep(0.0, 0.14, e);
    let dg = select(0.0, 1.0, e < 0.14) * 6.0 * (1.0 - g) * select(-1.0, 1.0, fx < 0.5) * 2.0;
    let h = mix(0.5, h_rib, rib) * mix(1.0, g, col);
    // d/dqx: the rib's phase moves 3 * s * 0.5 * 2 per unit of q.x; d/dqy: 3
    let dx = rib * d_rib * 3.0 * s * mix(1.0, g, col) + mix(0.5, h_rib, rib) * col * dg;
    let dy = rib * d_rib * 3.0 * mix(1.0, g, col);
    return vec3<f32>(h, dx, dy);
}

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    // everything with derivatives first, while control flow is still uniform
    var uv = vec2<f32>(0.0);
@if(VERTEX_UVS_A) {
    uv = in.uv;
}
    let idt = textureSample(id_tex, id_samp, uv);
    let raw = u32(idt.r * 255.0 + 0.5);
    let on = params.more.z > 0.5;
    let cls = select(0u, raw >> 5u, on);
    let turn = f32(raw & 31u) / 32.0 * 2.0 * PI;
    let extra = idt.g;
    // curvature of the surface, from how fast its normal turns across the pixel
    let wn = normalize(in.world_normal);
    let curv = length(fwidth(wn)) / max(length(fwidth(in.world_position.xyz)), 1e-5);
    let lut_v = clamp(curv * params.skin.w / LUT_CURV, 0.0, 1.0);
    // the woven detail's coordinates: along the island's way up the model, in repeats
    let up = vec2<f32>(cos(turn), sin(turn));
    let k = extra * 255.0 * 4.0 * params.more.y;
    let q = vec2<f32>(dot(uv, vec2<f32>(up.y, -up.x)), dot(uv, up)) * k;
    let fq = fwidth(q);
    let f = max(fq.x, fq.y);
    let rib_fade = 1.0 - smoothstep(0.08, 0.22, f);
    let col_fade = 1.0 - smoothstep(0.2, 0.5, f);

    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(pbr_input.material.flags, pbr_input.material.alpha_cutoff, pbr_input.material.base_color);
    // the clear coat lies on the surface as modelled (see paint.wesl, point 1)
    let mesh_n = normalize(pbr_input.world_normal);
    pbr_input.clearcoat_N = mesh_n;
    pbr_input.material.clearcoat = 0.0;
    pbr_input.material.diffuse_transmission = 0.0;

    var sheen = 0.0;
    if cls == SKIN {
        pbr_input.material.reflectance = vec3<f32>(params.skin.x);
        pbr_input.material.clearcoat = params.skin.y;
        pbr_input.material.clearcoat_perceptual_roughness = params.skin.z;
        pbr_input.material.perceptual_roughness = clamp(pbr_input.material.perceptual_roughness * params.skin2.w, 0.08, 1.0);
        pbr_input.material.diffuse_transmission = extra * params.skin2.y;
    } else if cls == COTTON {
        sheen = params.cloth.x;
    } else if cls == TWEED {
        sheen = params.cloth.y;
        if k > 0.0 && col_fade > 0.0 {
            let hb = herringbone(q, rib_fade, col_fade);
            // the gradient from q back to uv (a turn), then into the tangent frame, whose x runs
            // along u and whose y runs up the image (against the game's v)
            let gu = hb.y * up.y + hb.z * up.x;
            let gv = -hb.y * up.x + hb.z * up.y;
@if(VERTEX_TANGENTS) {
            let T = normalize(in.world_tangent.xyz - mesh_n * dot(mesh_n, in.world_tangent.xyz));
            let B = cross(mesh_n, T) * sign(in.world_tangent.w);
            let s = params.cloth.w * 0.06;
            pbr_input.N = normalize(pbr_input.N - (T * gu - B * gv) * s);
}
            let c = 1.0 + params.more.x * (hb.x - 0.5) * 2.0 * col_fade;
            pbr_input.material.base_color = vec4<f32>(pbr_input.material.base_color.rgb * c, pbr_input.material.base_color.a);
        }
    } else if cls == LEATHER {
        pbr_input.material.perceptual_roughness = clamp(pbr_input.material.perceptual_roughness * params.hard.x, 0.08, 1.0);
        pbr_input.material.clearcoat = params.hard.y;
        pbr_input.material.clearcoat_perceptual_roughness = 0.35;
    } else if cls == METAL {
        pbr_input.material.perceptual_roughness = clamp(pbr_input.material.perceptual_roughness * params.hard.z, 0.06, 1.0);
    } else if cls == EYE {
        pbr_input.material.clearcoat = params.more.w;
        pbr_input.material.clearcoat_perceptual_roughness = 0.03;
    }

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);

    // the sun's own terms: scattering under the skin, the sheen of cloth
    if (cls == SKIN && params.skin2.x > 0.0) || sheen > 0.0 {
        let N = pbr_input.N;
        let V = pbr_input.V;
        let NdotV = max(dot(N, V), 1e-4);
        let albedo = pbr_input.material.base_color.rgb * (1.0 - pbr_input.material.metallic) * (1.0 - pbr_input.material.diffuse_transmission);
        let view_z = dot(vec4<f32>(
            view_bindings::view.view_from_world[0].z,
            view_bindings::view.view_from_world[1].z,
            view_bindings::view.view_from_world[2].z,
            view_bindings::view.view_from_world[3].z
        ), pbr_input.world_position);
        var add = vec3<f32>(0.0);
        let n_lights = view_bindings::lights.n_directional_lights;
        for (var i = 0u; i < n_lights; i = i + 1u) {
            let light = &view_bindings::lights.directional_lights[i];
            let L = (*light).direction_to_light.xyz;
            let E = sun_light(i, pbr_input.world_position.xyz);
            if max(E.r, max(E.g, E.b)) <= 0.0 {
                continue;
            }
            var shadow = 1.0;
            var wide = 1.0;
            if (pbr_input.flags & MESH_FLAGS_SHADOW_RECEIVER_BIT) != 0u
                    && ((*light).flags & mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
                shadow = shadows::fetch_directional_shadow(i, pbr_input.world_position, pbr_input.world_normal, view_z, in.position.xy)
                    * pbr_input.directional_shadow_factor;
                if cls == SKIN {
                    // a little further towards the light: lit sooner, so the red reaches past the edge
                    wide = shadows::fetch_directional_shadow(i, pbr_input.world_position + vec4<f32>(L * params.skin2.z, 0.0), pbr_input.world_normal, view_z, in.position.xy)
                        * pbr_input.directional_shadow_factor;
                }
            }
            let NdotL = dot(N, L);
            if cls == SKIN {
                let lut = textureSampleLevel(lut_tex, lut_samp, vec2<f32>(NdotL * 0.5 + 0.5, lut_v), 0.0).rgb;
                let s3 = mix(vec3<f32>(shadow), vec3<f32>(max(shadow, wide)), vec3<f32>(1.0, 0.25, 0.1));
                add += albedo / PI * E * (lut * s3 - vec3<f32>(max(NdotL, 0.0) * shadow)) * params.skin2.x;
            } else if NdotL > 0.0 {
                let H = normalize(L + V);
                let NdotH = max(dot(N, H), 0.0);
                let a = max(params.cloth.z * params.cloth.z, 0.07);
                let sin2 = max(1.0 - NdotH * NdotH, 0.0);
                let D = (2.0 + 1.0 / a) * pow(sin2, 0.5 / a) / (2.0 * PI);
                let Vis = 1.0 / (4.0 * (NdotL + NdotV - NdotL * NdotV));
                // the fibres' own colour, lighter (a dark cloth's fuzz is still dark)
                add += sqrt(albedo) * sheen * D * Vis * NdotL * E * shadow;
            }
        }
        if sheen > 0.0 {
            // the sky's sheen at a grazing angle
            add += sqrt(albedo) * sheen * 0.5 * pow(1.0 - NdotV, 4.0) * sky_light(N) * pbr_input.diffuse_occlusion;
        }
        out.color = vec4<f32>(max(out.color.rgb + add * view_bindings::view.exposure, vec3<f32>(0.0)), out.color.a);
    }
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
