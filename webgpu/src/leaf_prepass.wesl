// The depth, motion-vector and shadow passes of foliage: the same wind as `leaf.wesl`, so that
// what is drawn lands exactly on the depth laid down for it, shadows sway with their trees, and
// temporal anti-aliasing is told where each leaf was a frame ago.
import bevy_render::globals::Globals;
import bevy_pbr::{
    prepass::io::{Vertex, VertexOutput, decompress_vertex},
    render::{
        mesh_functions,
        mesh_view_bindings::view,
        view_transformations::position_world_to_clip,
    },
};

struct Leaf {
    params: vec4<f32>,
    wind: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> leaf: Leaf;

// Bevy's time, which the wind follows (`leaf.wesl`): in the prepass's and the shadow passes'
// view bind group it is binding 1 (bevy_pbr `prepass/mod.rs`, the view layouts), not 11 as in
// the main pass. It wraps to 0 after an hour (a one-frame jump of the leaves, once an hour).
@group(0) @binding(1) var<uniform> globals: Globals;

// (keep in step with `wind_push` in leaf.wesl)
fn wind_push(p: vec3<f32>, t: f32, hold: f32, quick: f32) -> vec3<f32> {
    let dir = leaf.wind.xy;
    let across = vec2<f32>(-dir.y, dir.x);
    let along = dot(p.xz, dir);
    let side = dot(p.xz, across);
    let gust = sin(along * 0.07 - t * 1.25 + sin(side * 0.05) * 1.5) * 0.6 + sin(along * 0.19 - t * 2.1 + side * 0.11) * 0.4;
    let lean = 0.45 + 0.55 * gust;
    let ph = dot(p, vec3<f32>(7.13, 3.71, 5.39));
    let flutter = vec3<f32>(sin(t * 5.3 + ph), 0.5 * sin(t * 4.1 + ph * 1.7), cos(t * 4.7 + ph * 1.3));
    let k = leaf.params.z * hold;
    return (vec3<f32>(dir.x, 0.0, dir.y) * lean * 0.11 + flutter * quick * (0.5 + 0.5 * gust)) * k;
}

/// Where the wind has a vertex at time `t` (`rest`: where it stands in still air).
fn blown(rest: vec4<f32>, t: f32, vertex_uv_y: f32, color: vec4<f32>, grass: bool) -> vec4<f32> {
    var world = rest;
    if grass {
        let hold = color.r * color.r;
        world = vec4<f32>(world.xyz + wind_push(world.xyz, t + color.g * 3.0, hold * 1.6, 0.03), 1.0);
        let far = distance(world.xz, view.world_position.xz);
        let sink = smoothstep(leaf.wind.z, leaf.wind.w, far + color.g * 6.0);
        world.y -= color.r * color.b * sink;
    } else {
        let is_leaf = step(vertex_uv_y, 0.5);
        world = vec4<f32>(world.xyz + wind_push(world.xyz, t, is_leaf, 0.022), 1.0);
    }
    return world;
}

@vertex
fn vertex(vertex_no_morph: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(vertex_no_morph, vertex_no_morph.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(vertex_no_morph.instance_index);

    var uv_y = 1.0;
@if(VERTEX_UVS_A)
    uv_y = vertex.uv.y;
    var color = vec4<f32>(0.0);
    var grass = false;
@if(VERTEX_COLORS) {
    color = vertex.color;
    grass = true;
}

    let rest = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(vertex.position, 1.0));
    out.world_position = blown(rest, globals.time, uv_y, color, grass);
    out.position = position_world_to_clip(out.world_position.xyz);
@if(UNCLIPPED_DEPTH_ORTHO_EMULATION) {
    out.unclipped_depth = out.position.z;
    out.position.z = min(out.position.z, 1.0);
}

@if(VERTEX_UVS_A)
    out.uv = vertex.uv;
@if(VERTEX_UVS_B)
    out.uv_b = vertex.uv_b;

@if(NORMAL_PREPASS_OR_DEFERRED_PREPASS) {
@if(VERTEX_NORMALS)
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, vertex_no_morph.instance_index);
@if(VERTEX_TANGENTS)
    out.world_tangent = mesh_functions::mesh_tangent_local_to_world(world_from_local, vertex.tangent, vertex_no_morph.instance_index);
}

@if(VERTEX_COLORS)
    out.color = vertex.color;

@if(MOTION_VECTOR_PREPASS) {
    let prev_model = mesh_functions::get_previous_world_from_local(vertex_no_morph.instance_index);
    let prev_rest = mesh_functions::mesh_position_local_to_world(prev_model, vec4<f32>(vertex.position, 1.0));
    out.previous_world_position = blown(prev_rest, globals.time - globals.delta_time, uv_y, color, grass);
}

@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = vertex_no_morph.instance_index;
@if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(vertex_no_morph.instance_index, world_from_local[3]);
    return out;
}
