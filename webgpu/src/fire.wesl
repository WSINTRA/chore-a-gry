// Fire, smoke, embers, sparks, debris, drops and soot (`fire.rs`, `chore_core::fx`): every sprite
// of the frame in one mesh, each a quad expanded here from its middle, drawn back to front with
// premultiplied alpha (flames add light with alpha 0, smoke and soot cover what is behind).
import bevy_pbr::render::mesh_view_bindings as view_bindings;
import bevy_pbr::atmosphere::functions::{calculate_visible_sun_ratio, clamp_to_surface};
import bevy_pbr::atmosphere::bruneton_functions::transmittance_lut_r_mu_to_uv;

struct FxParams {
    // x: game time (s), y: flame brightness, z: soft depth (m), w: sunlight and sky light on smoke
    a: vec4<f32>,
    // xyz: the wind's direction, w: fire light on smoke
    b: vec4<f32>,
    // x: smoke opacity, y: heat shimmer, z: ember brightness, w: 0 by day .. 1 at night
    c: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> fx: FxParams;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var noise_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var noise_smp: sampler;

const SMOKE: u32 = 0u;
const FLAME: u32 = 1u;
const EMBER: u32 = 2u;
const SPARK: u32 = 3u;
const FIREBALL: u32 = 4u;
const DEBRIS: u32 = 5u;
const DROP: u32 = 6u;
const SCORCH: u32 = 7u;

struct In {
    @location(0) centre: vec3<f32>,
    // xyz: half length along the world (0 = face the camera), w: half width
    @location(1) axis: vec4<f32>,
    // xy: corner -1..1, z: turn, w: seed
    @location(2) corner: vec4<f32>,
    // x: kind, y: age
    @location(3) kind: vec4<f32>,
    @location(4) tint: vec4<f32>,
    @location(5) glow: vec4<f32>,
}

struct Out {
    @builtin(position) clip: vec4<f32>,
    // xy: where in the quad (-1..1), zw: the same turned by the sprite's turn (for noise)
    @location(0) uv: vec4<f32>,
    // x: kind, y: age, z: seed, w: fade (near the camera, or a dot kept a pixel wide)
    @location(1) @interpolate(flat) info: vec4<f32>,
    @location(2) tint: vec4<f32>,
    @location(3) glow: vec4<f32>,
    @location(4) world: vec3<f32>,
    // the quad's right and up in the world (unit), for a puff's rounded normal
    @location(5) right: vec3<f32>,
    @location(6) up: vec3<f32>,
    // x: half width (m), y: distance from the camera
    @location(7) size: vec2<f32>,
    // soot: where it lies (xyz) and its half width
    @location(8) @interpolate(flat) spot: vec4<f32>,
}

@vertex
fn vertex(v: In) -> Out {
    var o: Out;
    let view = view_bindings::view;
    let kind = u32(v.kind.x + 0.5);
    let cam = view.world_position;
    let to_cam = cam - v.centre;
    let dist = length(to_cam);
    var size = v.axis.w;
    var fade = 1.0;
    // a world-space size that keeps a dot at least ~1.3 pixels across, dimmed to suit
    let px = dist * 2.0 / (view.clip_from_view[1][1] * view.viewport.w);
    if kind == EMBER || kind == SPARK {
        let want = px * 1.3;
        if size < want {
            fade = (size / want) * (size / want);
            size = want;
        }
    }
    var right: vec3<f32>;
    var up: vec3<f32>;
    let rot = v.corner.z;
    let cr = view.world_from_view[0].xyz;
    let cu = view.world_from_view[1].xyz;
    let ax = v.axis.xyz;
    var centre = v.centre;
    if kind == SCORCH {
        // a lid over the spot, a little above it and wider: the soot itself is found on whatever
        // the depth buffer has there (a projected decal), so it lies on the road however the
        // ground is triangulated
        right = vec3<f32>(cos(rot), 0.0, sin(rot)) * size * 1.3;
        up = vec3<f32>(-sin(rot), 0.0, cos(rot)) * size * 1.3;
        centre = v.centre + vec3<f32>(0.0, 0.6, 0.0);
    } else if dot(ax, ax) > 1e-8 {
        // stands along its axis, turned to face the camera as well as it can
        let dir = normalize(ax);
        var side = cross(dir, to_cam / max(dist, 1e-3));
        if dot(side, side) < 1e-6 {
            side = cr;
        }
        right = normalize(side) * size;
        up = ax;
        if kind == SPARK {
            up = ax + dir * size;
        }
    } else {
        let c = cos(rot);
        let s = sin(rot);
        right = (cr * c + cu * s) * size;
        up = (cu * c - cr * s) * size;
    }
    // smoke right in front of the lens thins away instead of filling the screen
    if kind == SMOKE || kind == FIREBALL {
        fade *= clamp((dist - 0.4) / max(size * 1.2, 0.3), 0.0, 1.0);
    }
    // always wound to face the camera, whatever the pipeline culls
    if dot(cross(right, up), cam - centre) < 0.0 {
        right = -right;
    }
    let world = centre + right * v.corner.x + up * v.corner.y;
    o.spot = vec4<f32>(v.centre, v.axis.w);
    o.clip = view.clip_from_world * vec4<f32>(world, 1.0);
    let c = cos(rot);
    let s = sin(rot);
    o.uv = vec4<f32>(v.corner.xy, v.corner.x * c - v.corner.y * s, v.corner.x * s + v.corner.y * c);
    o.info = vec4<f32>(v.kind.x, v.kind.y, v.corner.w, fade);
    if v.kind.x < 0.0 {
        // a spare quad
        o.clip = vec4<f32>(0.0, 0.0, -1.0, 1.0);
    }
    o.tint = v.tint;
    o.glow = v.glow;
    o.world = world;
    o.right = normalize(right);
    o.up = normalize(up);
    o.size = vec2<f32>(size, dist);
    if kind == SCORCH {
        // (soot has no use for its width here: it carries its turn instead)
        o.size.x = rot;
    }
    return o;
}

fn noise(p: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(noise_tex, noise_smp, p, 0.0);
}

/// How hot a flame is (0 cold .. 1 white hot) as a colour: deep red, orange, yellow, white.
fn flame_colour(t: f32) -> vec3<f32> {
    let red = vec3<f32>(0.55, 0.06, 0.01);
    let orange = vec3<f32>(1.0, 0.33, 0.04);
    let yellow = vec3<f32>(1.0, 0.72, 0.25);
    let white = vec3<f32>(1.0, 0.93, 0.78);
    if t < 0.4 {
        return mix(red, orange, t / 0.4);
    } else if t < 0.75 {
        return mix(orange, yellow, (t - 0.4) / 0.35);
    }
    return mix(yellow, white, (t - 0.75) / 0.25);
}

/// Light from the sky in a direction (the environment map's diffuse part), as the rest of the
/// scene gets it.
fn sky_light(dir: vec3<f32>) -> vec3<f32> {
    let d = vec3<f32>(dir.x, dir.y, -dir.z);
    let i = view_bindings::light_probes.view_cubemap_index;
    if i < 0 {
        return vec3<f32>(0.0);
    }
@if(MULTIPLE_LIGHT_PROBES_IN_ARRAY) {
    return textureSampleLevel(view_bindings::diffuse_environment_maps[i], view_bindings::environment_map_sampler, d, 0.0).rgb
        * view_bindings::light_probes.intensity_for_view;
} @else {
    return textureSampleLevel(view_bindings::diffuse_environment_map, view_bindings::environment_map_sampler, d, 0.0).rgb
        * view_bindings::light_probes.intensity_for_view;
}
}

/// Sunlight (and moonlight) arriving at a point after the air has filtered it.
fn sun_at(p: vec3<f32>, i: u32) -> vec3<f32> {
    let light = view_bindings::lights.directional_lights[i];
    var color = light.color.rgb;
@if(ATMOSPHERE) {
    let atmosphere = view_bindings::atmosphere;
    let p_as = (atmosphere.world_to_atmosphere * vec4<f32>(p, 1.0)).xyz;
    let pc = clamp_to_surface(atmosphere, p_as);
    let r = length(pc);
    let mu = dot(light.direction_to_light, normalize(pc));
    let uv = transmittance_lut_r_mu_to_uv(atmosphere, r, mu);
    let tr = textureSampleLevel(view_bindings::atmosphere_transmittance_texture, view_bindings::atmosphere_transmittance_sampler, uv, 0.0).rgb;
    color *= tr * calculate_visible_sun_ratio(atmosphere, r, mu, light.sun_disk_angular_size);
}
    return color;
}

/// How far something at `frag` stands in front of the opaque scene behind it, metres.
fn depth_room(frag: vec4<f32>) -> f32 {
@if(DEPTH_PREPASS) {
    let near = view_bindings::view.clip_from_view[3][2];
    let scene = textureLoad(view_bindings::depth_prepass_texture, vec2<i32>(frag.xy), 0);
    let behind = near / max(scene, 1e-7);
    let here = near / max(frag.z, 1e-7);
    return behind - here;
} @else {
    return 1e4;
}
}

@fragment
fn fragment(o: Out) -> @location(0) vec4<f32> {
    let kind = u32(o.info.x + 0.5);
    let age = o.info.y;
    let seed = o.info.z;
    let fade = o.info.w;
    // (Bevy's time, not the material's: see `fire.rs` `update`)
    let t = view_bindings::globals.time;
    let uv = o.uv.xy;
    let ur = o.uv.zw;
    let r = length(uv);
    let exposure = view_bindings::view.exposure;
    let room = depth_room(o.clip);

    if kind == SCORCH {
        var ur = ur;
        var r = r;
@if(DEPTH_PREPASS) {
        let vp = view_bindings::view.viewport;
        let depth = textureLoad(view_bindings::depth_prepass_texture, vec2<i32>(o.clip.xy), 0);
        let ndc = vec2<f32>((o.clip.x - vp.x) / vp.z * 2.0 - 1.0, 1.0 - (o.clip.y - vp.y) / vp.w * 2.0);
        let wp = view_bindings::view.world_from_clip * vec4<f32>(ndc, depth, 1.0);
        let at = wp.xyz / wp.w;
        let d = (at.xz - o.spot.xz) / o.spot.w;
        let rot = o.size.x;
        let c = cos(-rot);
        let sn = sin(-rot);
        ur = vec2<f32>(d.x * c - d.y * sn, d.x * sn + d.y * c);
        r = length(d);
        // only on what lies at ground level there (not up the side of the car or a wall)
        let dy = at.y - o.spot.y;
        if dy > 0.4 || dy < -0.8 {
            discard;
        }
}
        let n = noise(ur * 0.3 + vec2<f32>(seed * 7.0, seed * 3.0));
        let ragged = r + (n.r - 0.5) * 0.7 + (n.b - 0.5) * 0.25;
        let a = o.tint.a * (1.0 - smoothstep(0.5, 1.0, ragged)) * (0.75 + 0.25 * n.g);
        return vec4<f32>(0.0, 0.0, 0.0, a);
    }

    if kind == FLAME {
        // u across the sheet, v from the foot (0) to the tip (1)
        let v = uv.y * 0.5 + 0.5;
        let fierce = o.tint.a;
        let speed = 1.5 + 0.6 * fierce;
        let q = vec2<f32>(uv.x * 0.32 + seed * 5.7, v * 0.42 - t * speed * 0.42 + seed * 3.1);
        // licks: broad noise sways the whole tongue, fine noise tears the edges
        let sway = (noise(vec2<f32>(seed * 2.3, v * 0.25 - t * 0.33)).a - 0.5) * 1.1 * v;
        let n1 = noise(q).r;
        let n2 = noise(q * 2.3 + vec2<f32>(0.0, -t * 0.9)).g;
        let n = n1 * 0.6 + n2 * 0.4;
        let x = uv.x + sway + (n2 - 0.5) * 0.45 * v;
        // a teardrop: full at the foot, narrowing to a point
        let width = mix(1.0, 0.18, pow(v, 1.15));
        let body = (1.0 - abs(x) / width) * smoothstep(0.0, 0.12, v);
        let f = body - n * (0.35 + 0.85 * v) + 0.22 - 0.25 * v;
        let cover = smoothstep(0.0, 0.18, f);
        if cover <= 0.001 {
            discard;
        }
        let heat = clamp(f * 1.6 * (1.15 - v * 0.7), 0.0, 1.0) * (0.55 + 0.45 * fierce);
        let colour = flame_colour(heat);
        let bright = fx.a.y * (0.25 + 2.8 * heat * heat * heat) * fierce;
        let soft = clamp(room / max(fx.a.z * 0.5, 1e-3), 0.0, 1.0);
        // soot at the tips: where the flame has cooled it darkens what is behind it
        let soot = smoothstep(0.45, 0.95, v) * (1.0 - heat) * cover * 0.55 * fierce;
        return vec4<f32>(colour * bright * cover * soft * fade, soot * soft * fade);
    }

    if kind == EMBER || kind == SPARK {
        var g: f32;
        if kind == EMBER {
            g = exp(-r * r * 3.5);
        } else {
            let across = 1.0 - abs(uv.x);
            g = across * across * (1.0 - smoothstep(0.5, 1.0, abs(uv.y)));
        }
        let bright = fx.c.z * (1.0 + 2.0 * f32(kind == SPARK));
        let c = mix(o.tint.rgb, vec3<f32>(1.0, 0.95, 0.8), 0.5 * g);
        return vec4<f32>(c * o.tint.a * g * bright * fade, 0.0);
    }

    // round things: smoke, fireballs, debris, drops
    let n_lo = noise(ur * 0.28 + vec2<f32>(seed * 9.1, seed * 4.7 + age * 0.12));
    let n_hi = noise(ur * 0.75 + vec2<f32>(seed * 3.3 - age * 0.2, seed * 6.1));
    let billow = n_lo.r * 0.62 + n_hi.g * 0.38;

    if kind == FIREBALL {
        let edge = r + (billow - 0.5) * 1.0;
        let dens = 1.0 - smoothstep(0.35, 1.0, edge);
        if dens <= 0.001 {
            discard;
        }
        // white-yellow at the burst, orange as it swells, then it chokes into black smoke
        let heat = clamp((1.0 - age * 1.6) * (1.2 - r * 0.7) * (0.5 + 0.8 * billow), 0.0, 1.0);
        let fire = flame_colour(heat) * fx.a.y * (0.3 + 3.5 * heat * heat) * (1.0 - smoothstep(0.3, 0.7, age + (billow - 0.5) * 0.4));
        let soot = smoothstep(0.15, 0.6, age + (0.5 - billow) * 0.3) * dens * 0.9;
        let soft = clamp(room / max(fx.a.z, 1e-3), 0.0, 1.0) * fade;
        return vec4<f32>((fire * dens + vec3<f32>(0.012) * soot * exposure) * soft, soot * soft);
    }

    // lit, matt: smoke, debris, drops
    var dens: f32;
    if kind == SMOKE {
        let edge = r + (billow - 0.5) * 0.95;
        dens = (1.0 - smoothstep(0.2, 1.0, edge)) * (0.75 + 0.5 * n_hi.b);
    } else if kind == DEBRIS {
        dens = step(r + (billow - 0.5) * 0.9, 0.65);
    } else {
        dens = 1.0 - smoothstep(0.5, 1.0, r);
    }
    var alpha = clamp(dens * o.tint.a * fade, 0.0, 1.0);
    if kind == SMOKE {
        alpha = clamp(alpha * fx.c.x, 0.0, 1.0) * clamp(room / max(fx.a.z * min(o.size.x, 3.0), 1e-3), 0.0, 1.0);
    }
    if alpha <= 0.002 {
        discard;
    }
    // a rounded normal, roughened by the billows
    let to_eye = normalize(view_bindings::view.world_position - o.world);
    let rr = min(r, 0.98);
    let bump = vec2<f32>(n_hi.g - 0.5, n_lo.r - 0.5) * 0.9;
    let nrm = normalize(o.right * (uv.x + bump.x) + o.up * (uv.y + bump.y) + to_eye * sqrt(1.0 - rr * rr) * 1.2);
    let albedo = o.tint.rgb;
    let shade = o.glow.a;
    var light = vec3<f32>(0.0);
    let nl = view_bindings::lights.n_directional_lights;
    for (var i = 0u; i < nl; i = i + 1u) {
        let l = view_bindings::lights.directional_lights[i].direction_to_light;
        let sun = sun_at(o.world, i);
        // wrapped round the puff; deep in a column the sun gets less far in
        let wrap = pow(clamp(dot(nrm, l) * 0.6 + 0.4, 0.0, 1.0), 1.5) * (1.0 - shade * 0.75);
        // light through a thin puff towards the eye when it is between the sun and us
        let cos_t = dot(-to_eye, l);
        let g = 0.45;
        let phase = (1.0 - g * g) / pow(1.0 + g * g - 2.0 * g * cos_t, 1.5) * 0.25;
        let through = phase * (1.0 - alpha) * 1.5 * (1.0 - shade);
        light += sun * (wrap * albedo / 3.14159 + through * (albedo + 0.06));
    }
    // the sky: from above more than below
    // (half the sky's blue: smoke scatters back the light it is lit by much less selectively)
    let sky_c = sky_light(nrm);
    let sky = mix(sky_c, vec3<f32>(dot(sky_c, vec3<f32>(0.2126, 0.7152, 0.0722))), 0.5) * (1.0 - shade * 0.45) + view_bindings::lights.ambient_color.rgb;
    light += sky * albedo;
    var rgb = light * exposure * fx.a.w;
    // fire light from below: strongest on the underside
    let under = 0.35 + 0.65 * clamp(0.5 - nrm.y * 0.5, 0.0, 1.0);
    // (by day the sun drowns it)
    rgb += o.glow.rgb * fx.b.w * fx.a.y * 0.9 * under * (albedo + 0.12) * mix(0.12, 1.0, fx.c.w);
    return vec4<f32>(rgb * alpha, alpha);
}
