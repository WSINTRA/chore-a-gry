// What wet ground (`ground.wesl`) and open water (`water.wesl`) share: a little noise, the sky as
// a smooth surface mirrors it, the scene found along a mirrored ray (screen-space reflection),
// and rings spreading from raindrops.
//
// The scene: the mirror direction is marched through the depth buffer and, where it meets
// something, the colour drawn there is taken from the copy Bevy keeps of the opaque pass for
// refraction (`view_transmission_texture`). Wet ground is drawn in the opaque pass, so it sees
// LAST frame's copy (a frame late is not seen under temporal anti-aliasing); water is drawn after
// the opaque pass and sees this frame's.
import bevy_pbr::render::{
    mesh_view_bindings as view_bindings,
    view_transformations::position_world_to_ndc,
};
import bevy_pbr::ssr::raymarch;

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

/// Value noise and its slope (x: value, yz: d/dx, d/dy).
fn noise2d(p: vec2<f32>) -> vec3<f32> {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let du = 6.0 * f * (1.0 - f);
    let a = hash2(i);
    let b = hash2(i + vec2<f32>(1.0, 0.0));
    let c = hash2(i + vec2<f32>(0.0, 1.0));
    let d = hash2(i + vec2<f32>(1.0, 1.0));
    let k = a - b - c + d;
    return vec3<f32>(a + (b - a) * u.x + (c - a) * u.y + k * u.x * u.y, du * vec2<f32>(b - a + k * u.y, c - a + k * u.x));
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

/// What lies along `r` from a point on the surface: its colour as drawn (already exposed), and in
/// alpha how far to believe it (0 = nothing found: keep the sky). `march`: x steps, y how thick
/// things in the depth buffer are taken to be (m), z how far the march reaches (m).
fn mirror_scene(world_pos: vec3<f32>, n: vec3<f32>, r: vec3<f32>, jitter: f32, march: vec3<f32>) -> vec4<f32> {
@if(DEPTH_PREPASS && VIEW_TRANSMISSION_TEXTURE) {
    let depth_size = vec2<f32>(textureDimensions(view_bindings::depth_prepass_texture));
    var rm = raymarch::depth_ray_march_new_from_depth(depth_size);
    raymarch::depth_ray_march_from_cs(&rm, position_world_to_ndc(world_pos + n * 0.04));
    raymarch::depth_ray_march_to_ws(&rm, world_pos + r * march.z);
    rm.linear_steps = u32(march.x);
    rm.bisection_steps = 4u;
    rm.use_secant = true;
    rm.depth_thickness_linear_z = march.y;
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
