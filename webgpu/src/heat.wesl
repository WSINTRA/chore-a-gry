// Hot air over a fire (`fire.rs`): a quad standing over the flames that shows the opaque scene
// behind it (the copy Bevy keeps for transmission) pushed about by noise rising through it, so
// what is seen through the heat wavers. Drawn before the smoke and flames, which are not bent.
import bevy_pbr::render::mesh_view_bindings as view_bindings;

struct FxParams {
    a: vec4<f32>,
    b: vec4<f32>,
    // y: strength
    c: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> fx: FxParams;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var noise_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var noise_smp: sampler;

struct In {
    @location(0) centre: vec3<f32>,
    @location(1) axis: vec4<f32>,
    @location(2) corner: vec4<f32>,
    @location(3) kind: vec4<f32>,
    @location(4) tint: vec4<f32>,
    @location(5) glow: vec4<f32>,
}

struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    // x: seed, y: strength, z: distance
    @location(1) @interpolate(flat) info: vec4<f32>,
}

@vertex
fn vertex(v: In) -> Out {
    var o: Out;
    let view = view_bindings::view;
    let to_cam = view.world_position - v.centre;
    let dist = length(to_cam);
    let dir = normalize(v.axis.xyz + vec3<f32>(0.0, 1e-5, 0.0));
    var side = cross(dir, to_cam / max(dist, 1e-3));
    if dot(side, side) < 1e-6 {
        side = view.world_from_view[0].xyz;
    }
    let world = v.centre + normalize(side) * v.axis.w * v.corner.x + v.axis.xyz * v.corner.y;
    o.clip = view.clip_from_world * vec4<f32>(world, 1.0);
    if v.kind.x < 0.0 {
        o.clip = vec4<f32>(0.0, 0.0, -1.0, 1.0);
    }
    o.uv = v.corner.xy;
    o.info = vec4<f32>(v.corner.w, v.tint.a, dist, 0.0);
    return o;
}

@fragment
fn fragment(o: Out) -> @location(0) vec4<f32> {
    var out = vec4<f32>(0.0);
@if(VIEW_TRANSMISSION_TEXTURE) {
    let v = o.uv.y * 0.5 + 0.5;
    // strongest low over the flames, fading up and to the sides
    let mask = pow(max(1.0 - abs(o.uv.x), 0.0), 1.3) * sin(clamp(v, 0.0, 1.0) * 3.14159) * (1.0 - v * 0.5);
    // (Bevy's time, not the material's: see `fire.rs` `update`)
    let t = view_bindings::globals.time;
    let q = vec2<f32>(o.uv.x * 0.35 + o.info.x * 5.0, v * 0.5 - t * 0.9);
    let n = textureSampleLevel(noise_tex, noise_smp, q, 0.0).rg - vec2<f32>(0.5);
    let n2 = textureSampleLevel(noise_tex, noise_smp, q * 2.7 + vec2<f32>(0.0, -t * 0.7), 0.0).ba - vec2<f32>(0.5);
    let size = vec2<f32>(textureDimensions(view_bindings::view_transmission_texture));
    let screen = o.clip.xy / size;
    // a few pixels at most, less far away
    let px = 7.0 * fx.c.y * o.info.y / max(1.0, o.info.z / 12.0);
    let off = (n + n2 * 0.6) * px * mask / size;
    let c = textureSampleLevel(view_bindings::view_transmission_texture, view_bindings::view_transmission_sampler, screen + off, 0.0).rgb;
    let a = clamp(mask * 2.0, 0.0, 1.0);
    out = vec4<f32>(c * a, a);
}
    return out;
}
