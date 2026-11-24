// Open water: the becks, the harbour and the sea (`gfx::Mat::Water`). Drawn after the opaque
// pass, blended over what is under it, so the bed shows through the shallows.
//
// 1. Depth. The depth prepass holds the bed under each pixel (the water is not in it); the
//    length of the view ray through the water gives how much light the water takes out
//    (Beer-Lambert, by the colour of each kind of water: a peaty beck, the grey-green harbour,
//    the sea). Shallow water is clear and the bed shows; at the shoreline the water fades out,
//    and a little foam gathers where it is shallowest.
// 2. The surface. A near-flat normal of a few octaves of noise that drift across the water (it
//    moves). A beck's mesh carries the way it runs in its tangents (x and z the direction, y
//    lifted by how broken it is below a pier or a culvert, w the speed in m/s:
//    `town::graph::water_flowing`), and its ripples are carried down it by flow mapping: two
//    copies of the pattern advected along the flow, each reset in turn while the other is
//    showing, so that the water runs round every bend at its own pace. Rings where rain falls; smooth (roughness 0.04), rougher only as far as the ripples
//    under one pixel spread the highlight (at most 0.15).
// 3. Reflections. The sky through the environment light, and the scene where a ray marched
//    through the depth buffer meets it (`reflect.wesl`, shared with the wet ground), by Fresnel.
// 4. Haze. Drawn after the sky pass, the water lays the distance's haze over itself.
import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings as view_bindings,
    view_transformations::{depth_ndc_to_view_z, position_world_to_view},
    utils::interleaved_gradient_noise,
};
import bevy_pbr::prepass::utils as prepass_utils;
import chore_client::reflect::{noise2, noise2d, sky_mirror, mirror_scene, rain_rings};

struct Water {
    // rgb: colour of the water's body (linear), a: how much light it takes out per metre
    body: vec4<f32>,
    // x: tilt of the ripples, y: how fast they drift (m/s), z: foam at the edge, w: 1 = mirror
    // the scene
    look: vec4<f32>,
    // x: wetness 0..1 (rain just fallen), y: rain falling 0..1, z: haze per metre, w: 1 = the
    // mesh carries the way the water runs (a beck: see below)
    weather: vec4<f32>,
    // x: steps of the reflection march, y: thickness of things in the depth buffer (m),
    // z: reach of the march (m), w: 1 = surf on a beach (the sea)
    march: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> water: Water;

/// The slope of the ripples at a point: three octaves of noise, each drifting its own way.
fn ripples(p: vec2<f32>, t: f32) -> vec2<f32> {
    let v = water.look.y;
    let a = noise2d(p * 0.35 + vec2<f32>(0.8, 0.3) * v * t * 0.35).yz * 0.35;
    let b = noise2d(p * 1.1 + vec2<f32>(-0.4, 0.9) * v * t * 1.1 + 13.0).yz * 1.1 * 0.3;
    let c = noise2d(p * 3.1 + vec2<f32>(0.6, -0.7) * v * t * 3.1 + 41.0).yz * 3.1 * 0.12;
    return (a + b + c) * 0.5;
}

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let pos = in.world_position.xyz;
    let p = pos.xz;
    let t = view_bindings::globals.time;
    let cam = view_bindings::view.world_position.xyz;
    let dist = length(cam - pos);
    let v = normalize(cam - pos);

    // the surface: ripples, calmer far off (they are under a pixel there), and rain rings
    var ripple = vec2<f32>(0.0);
    var broken = 0.0;
    if water.weather.w < 0.5 {
        ripple = ripples(p, t);
    } else {
@if(VERTEX_TANGENTS) {
        let tg = in.world_tangent;
        let lxz = max(length(tg.xz), 1e-3);
        let dir = tg.xz / lxz;
        let speed = tg.w;
        broken = clamp(tg.y / lxz / 0.6, 0.0, 1.0);
        let period = 1.6;
        let jitter = noise2(p * 0.05);
        let ph0 = fract(t / period + jitter);
        let ph1 = fract(t / period + jitter + 0.5);
        let run = dir * speed * period;
        let r0 = ripples(p - run * ph0, 0.0);
        let r1 = ripples(p - run * ph1 + vec2<f32>(5.2, 1.3), 0.0);
        ripple = mix(r0, r1, abs(1.0 - 2.0 * ph0)) * (0.7 + 0.4 * min(speed, 1.5)) * (1.0 + 2.5 * broken);
}
    }
    var tilt = ripple * water.look.x / (1.0 + dist * 0.004);
    let rain = water.weather.y;
    if rain > 0.0 {
        tilt += rain_rings(p, t) * 0.3 * rain;
    }
    let n = normalize(vec3<f32>(-tilt.x, 1.0, -tilt.y));
    let spread = length(fwidth(tilt));
    let rough = clamp(0.04 + spread * 0.8, 0.04, 0.15);

    // the water under this pixel: how far the view ray runs through it, and how deep it is
    var path = 1e4;
@if(DEPTH_PREPASS) {
    let raw = prepass_utils::prepass_depth(in.position, 0u);
    if raw > 0.0 {
        let bed_z = depth_ndc_to_view_z(raw);
        let surf_z = position_world_to_view(pos).z;
        path = max(dist * (bed_z / min(surf_z, -1e-3) - 1.0), 0.0);
    }
}
    let depth = path * max(v.y, 0.02);
    let through = exp(-water.body.a * path);
    var body = 1.0 - through;
    // foam where it is shallowest, in drifting clots, and none on the open sea far out
    let froth = noise2(p * 1.7 + vec2<f32>(0.3, 0.2) * t) * 0.6 + noise2(p * 4.3 - vec2<f32>(0.2, 0.4) * t) * 0.4;
    var foam = water.look.z * (1.0 - smoothstep(0.03, 0.16, depth)) * smoothstep(0.0, 0.02, depth) * smoothstep(0.42, 0.7, froth) / (1.0 + dist * 0.01);
    // the water's edge: no hard line where the surface meets the bank
    let edge = smoothstep(0.0, 0.05, depth);
    // the sea's surf: a band of foam that runs up the beach and back (the swash), broken along
    // the shore, and the shallowest water churned white
    if water.march.w > 0.5 {
        let swash = 0.5 + 0.5 * sin(t * 0.55 + noise2(p * 0.015) * 9.0 + p.y * 0.02);
        let reach = 0.08 + 0.32 * swash;
        let churn = smoothstep(0.3, 0.62, froth) * (1.0 - smoothstep(reach * 0.4, reach, depth)) * smoothstep(0.0, 0.01, depth);
        foam = max(foam, churn * 0.95 / (1.0 + dist * 0.006));
    }
    // white water below a pier or where it comes out from under a road
    let white = broken * 0.8 * smoothstep(0.45, 0.78, froth) / (1.0 + dist * 0.01);
    let foam_all = max(foam, white);
    body = max(body, foam_all);

    let n_dot_v = clamp(dot(n, v), 0.0, 1.0);
    let fresnel = (0.02 + 0.98 * pow(1.0 - n_dot_v, 5.0)) * edge;

    // lit: the body (and foam) as a diffuse layer as thick as it is, and the reflection on top
    let colour = mix(water.body.rgb * mix(1.0, 0.8, water.weather.x), vec3<f32>(0.75, 0.77, 0.74), foam_all);
    pbr_input.material.base_color = vec4<f32>(colour * body, 1.0);
    pbr_input.material.perceptual_roughness = rough;
    pbr_input.material.metallic = 0.0;
    pbr_input.material.reflectance = vec3<f32>(0.354 * edge);
    pbr_input.N = n;
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    var rgb = out.color.rgb;

    // the scene in the water, in place of the sky
    if water.look.w > 0.5 && edge > 0.01 {
        let noise = interleaved_gradient_noise(in.position.xy, view_bindings::globals.frame_count);
        let r = reflect(-v, n);
        let hit = mirror_scene(pos, n, r, noise, water.march.xyz);
        if hit.a > 0.0 {
            let swap = (hit.rgb - sky_mirror(r, rough) * view_bindings::view.exposure) * fresnel * hit.a;
            rgb = max(rgb + swap, vec3<f32>(0.0));
        }
    }
    // what is under it is hidden by the body and by what the surface reflects
    var alpha = clamp(body + (1.0 - body) * fresnel, 0.0, 1.0) * edge;
    // the haze of the distance, over the water as the sky pass laid it over the land
    let haze = 1.0 - exp(-dist * water.weather.z);
    let air = sky_mirror(normalize(vec3<f32>(-v.x, 0.02, -v.z)), 0.6) * view_bindings::view.exposure;
    rgb = mix(rgb, air * alpha, haze);
    out.color = vec4<f32>(rgb, alpha);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
