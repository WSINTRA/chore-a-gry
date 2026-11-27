// Foliage: the trees' leaf cards and bark, the hedge sprays, and the grass tufts and flowers
// that `grass.rs` scatters near the camera. The standard physically based material with wind in
// the vertex shader (the same movement is in `leaf_prepass.wesl`, so depth and shadows agree),
// light coming through the leaves towards the eye, and a cut-out that keeps its coverage in the
// distance.
//
// Two kinds of mesh use it. Tree and hedge meshes carry no vertex colours: a vertex is leaf or
// bark by where it is in the atlas (leaf sprays are the top half), leaves sway and flutter and
// bark stands still. Grass meshes carry a colour per vertex: r = how far up the blade (0 at the
// root, which stays put), g = a random number per tuft, b = the height of the tuft in metres,
// so that tufts can sink into the ground as they near the edge of where grass is drawn, and
// a = the mean colour of the ground they grow on (`grass.rs` `pack_colour`; below 0: none).
import bevy_pbr::render::{
    mesh_functions,
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    view_transformations::position_world_to_clip,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    mesh_view_bindings as view_bindings,
};

@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

struct Leaf {
    // x, y: unused (the wind's time is Bevy's `globals.time`, so that the material is not
    // changed every frame), z: strength of the wind (0 still, 1 a breeze),
    // w: how much light comes through a leaf towards the eye
    params: vec4<f32>,
    // xy: the way the wind blows (x, z), z and w: grass sinks into the ground between these
    // distances from the camera
    wind: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> leaf: Leaf;

/// How far the wind has pushed a point at time `t`. `hold`: 0 for what does not move (bark, the
/// root of a blade), 1 for a leaf or the tip of a blade; `quick`: how lively the small movement
/// is (leaves flutter, grass shivers).
fn wind_push(p: vec3<f32>, t: f32, hold: f32, quick: f32) -> vec3<f32> {
    let dir = leaf.wind.xy;
    let across = vec2<f32>(-dir.y, dir.x);
    // gusts: long waves travelling downwind, so a whole crown leans together and a field ripples
    let along = dot(p.xz, dir);
    let side = dot(p.xz, across);
    let gust = sin(along * 0.07 - t * 1.25 + sin(side * 0.05) * 1.5) * 0.6 + sin(along * 0.19 - t * 2.1 + side * 0.11) * 0.4;
    let lean = 0.45 + 0.55 * gust;
    // flutter: every leaf to its own beat
    let ph = dot(p, vec3<f32>(7.13, 3.71, 5.39));
    let flutter = vec3<f32>(sin(t * 5.3 + ph), 0.5 * sin(t * 4.1 + ph * 1.7), cos(t * 4.7 + ph * 1.3));
    let k = leaf.params.z * hold;
    return (vec3<f32>(dir.x, 0.0, dir.y) * lean * 0.11 + flutter * quick * (0.5 + 0.5 * gust)) * k;
}

@vertex
fn vertex(vertex_no_morph: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(vertex_no_morph, vertex_no_morph.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(vertex_no_morph.instance_index);

@if(VERTEX_NORMALS)
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, vertex_no_morph.instance_index);

    var world = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(vertex.position, 1.0));
@if(VERTEX_COLORS) {
    // grass: the tip leans and shivers, the root holds; far tufts sink away
    let hold = vertex.color.r * vertex.color.r;
    world = vec4<f32>(world.xyz + wind_push(world.xyz, view_bindings::globals.time + vertex.color.g * 3.0, hold * 1.6, 0.03), 1.0);
    let far = distance(world.xz, view_bindings::view.world_position.xz);
    let sink = smoothstep(leaf.wind.z, leaf.wind.w, far + vertex.color.g * 6.0);
    world.y -= vertex.color.r * vertex.color.b * sink;
} @else {
@if(VERTEX_UVS_A) {
    let is_leaf = step(vertex.uv.y, 0.5);
    world = vec4<f32>(world.xyz + wind_push(world.xyz, view_bindings::globals.time, is_leaf, 0.022), 1.0);
}
}
    out.world_position = world;
    out.position = position_world_to_clip(world.xyz);
    // The depth prepass (`leaf_prepass.wesl`) moves the same vertex the same way, but in another
    // shader the GPU may round the result a hair differently, and where this pass came out a
    // hair further away its fragment failed the depth test against the prepass's own: the ground
    // behind had failed it too, so nothing was drawn there and the pixel stayed black. Leaf and
    // grass cut-outs were full of black specks that moved with every frame of camera movement
    // (the grass of The Green "active"). A few millionths nearer (reverse Z: larger, about 0.1
    // mm at 30 m) always passes, and is too little to come through anything in front.
    out.position.z = out.position.z * (1.0 + 4e-6);

@if(VERTEX_UVS_A)
    out.uv = vertex.uv;
@if(VERTEX_UVS_B)
    out.uv_b = vertex.uv_b;
@if(VERTEX_TANGENTS)
    out.world_tangent = mesh_functions::mesh_tangent_local_to_world(world_from_local, vertex.tangent, vertex_no_morph.instance_index);
@if(VERTEX_COLORS)
    out.color = vertex.color;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = vertex_no_morph.instance_index;
@if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(vertex_no_morph.instance_index, world_from_local[3]);
    return out;
}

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

@fragment
fn fragment(
    vertex_output: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var in = vertex_output;
@if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);

    var up = 1.0;
    var seed = 0.5;
    var ground = -1.0;
@if(VERTEX_COLORS) {
    // the tuft's own shading is in its colour (root in shade, tip in the light); the vertex
    // colour is data, not paint
    up = in.color.r;
    seed = in.color.g;
    ground = in.color.a;
    in.color = vec4<f32>(1.0);
}
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    // a cut-out thins as its texture shrinks (the mips average the holes in): ask for less
    // alpha the further away, so crowns and tufts keep their mass
    let far = distance(in.world_position.xyz, view_bindings::view.world_position);
    let cutoff = pbr_input.material.alpha_cutoff * mix(1.0, 0.45, smoothstep(12.0, 90.0, far));
    pbr_input.material.base_color = alpha_discard(pbr_input.material.flags, cutoff, pbr_input.material.base_color);

    var color = pbr_input.material.base_color.rgb;
@if(VERTEX_COLORS) {
    // down among the stems it is dark; no two tufts are quite one green
    color = color * mix(0.5, 1.12, up) * (0.86 + 0.3 * seed);
    // Further off a blade is narrower than a pixel, and the cut-out's edges land on other
    // pixels every frame the camera moves: tufts darker and greener than the lawn under them
    // (as the atlas's are, and more so on a pale pasture) made the grass beyond a few metres
    // crawl, worst in a bright sun. So with distance a tuft takes the colour of the ground it
    // grows on and the ground's upward normal, and reads as the lawn's own relief.
    if ground >= 0.0 {
        let p = u32(ground + 0.5);
        let srgb = vec3<f32>(f32((p >> 12u) & 63u), f32((p >> 6u) & 63u), f32(p & 63u)) / 63.0;
        let lawn = pow(srgb, vec3<f32>(2.2)) * (0.94 + 0.08 * up);
        let even = smoothstep(4.0, 16.0, far);
        color = mix(color, lawn, even);
        pbr_input.N = normalize(mix(pbr_input.N, vec3<f32>(0.0, 1.0, 0.0), even));
        // (and the lawn's light: a card that lets some through reflects that much less, and the
        // ambient occlusion round cards standing on the ground, noisy where they are thinner
        // than a pixel, darkened the far tufts in patches that came and went)
        pbr_input.material.diffuse_transmission = pbr_input.material.diffuse_transmission * (1.0 - even);
        pbr_input.diffuse_occlusion = mix(pbr_input.diffuse_occlusion, vec3<f32>(1.0), even);
        pbr_input.specular_occlusion = mix(pbr_input.specular_occlusion, 1.0, even);
    }
    pbr_input.material.perceptual_roughness = 0.85;
} @else {
    // no two trees are quite one green either: a slow drift over the map
    let drift = noise2(in.world_position.xz * 0.045);
    color = color * mix(vec3<f32>(0.80, 0.86, 0.74), vec3<f32>(1.10, 1.06, 0.94), drift);
}
    pbr_input.material.base_color = vec4<f32>(color, pbr_input.material.base_color.a);

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);

    // light through the leaves: looking towards the sun, a crown's edge and a tuft glow in the
    // leaf's own yellow-green. (The lobe is the eye's, the strength the leaf's facing away.)
    if leaf.params.w > 0.0 && view_bindings::lights.n_directional_lights > 0u {
        let sun = view_bindings::lights.directional_lights[0];
        let towards = clamp(dot(-pbr_input.V, sun.direction_to_light), 0.0, 1.0);
        let behind = clamp(0.35 - dot(pbr_input.N, sun.direction_to_light), 0.0, 1.0);
        let through = pow(towards, 3.0) * behind * leaf.params.w * clamp(sun.direction_to_light.y * 6.0, 0.0, 1.0);
        out.color = vec4<f32>(out.color.rgb + color * vec3<f32>(1.0, 0.95, 0.45) * sun.color.rgb * through * view_bindings::view.exposure * 0.08, out.color.a);
    }
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
