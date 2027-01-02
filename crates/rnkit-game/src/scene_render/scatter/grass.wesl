@if(PREPASS_PIPELINE)
import bevy_pbr::prepass::io::{Vertex, VertexOutput, decompress_vertex};
@else
import bevy_pbr::render::forward_io::{Vertex, VertexOutput, decompress_vertex};
import bevy_pbr::render::{
    mesh_functions,
    mesh_view_bindings::view,
    view_transformations::position_world_to_clip,
};
@if(!PREPASS_PIPELINE)
import bevy_pbr::render::mesh_view_bindings::globals;
@if(PREPASS_PIPELINE)
import bevy_render::globals::Globals;
// The depth pass has it in another place.
@if(PREPASS_PIPELINE)
@group(0) @binding(1) var<uniform> globals: Globals;

struct Wind {
    // Strength, and the distance where the grass ends.
    settings: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> wind: Wind;

// Where a gust pushes, at a place and a time.
fn gust_at(root: vec2<f32>, time: f32) -> f32 {
    let along = dot(root, vec2(0.94, 0.33));
    return 0.5 + 0.5 * sin(along * 0.21 - time * 1.3 + sin(root.y * 0.13 + time * 0.4) * 1.7);
}

// `plant` is a number between 0 and 1 for the plant, `high` how far up the
// vertex is on it. Both passes must come to exactly the same place.
fn grown_place(root: vec3<f32>, arm: vec3<f32>, plant: f32, high: f32, time: f32) -> vec3<f32> {
    let away = distance(root, view.world_position);
    let end = wind.settings.y;
    // Fewer plants far away. Each shrinks into the ground instead of
    // disappearing at once.
    let keep = clamp(14.0 / max(away, 0.1), 0.18, 1.0);
    var grown = 1.0 - smoothstep(keep * 0.85, keep, plant);
    grown *= 1.0 - smoothstep(end * 0.7, end, away + plant * end * 0.15);
    // The remaining ones get wider, so that the meadow stays closed.
    let wide = min(sqrt(1.0 / keep), 2.0);
    // Gusts travel over the meadow, and each plant trembles by itself.
    let gust = gust_at(root.xz, time);
    let tremble = sin(time * 5.0 + plant * 40.0 + root.x) * 0.12;
    let push = wind.settings.x * (gust * gust * 0.8 + 0.12 + tremble)
        * high * high * abs(arm.y) * grown;
    let blown = vec3(0.94, -0.35 * push, 0.33) * push;
    return root + vec3(arm.x * wide, arm.y, arm.z * wide) * grown + blown;
}

// The second texture position is the root of the plant, and the opacity of the
// color how far the vertex is above it.
@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    var out: VertexOutput;
    // Write packed.instance_index out at every use. Kept in a variable it loses
    // its first number on DirectX. See https://github.com/gfx-rs/naga/issues/2416
    let vertex = decompress_vertex(packed, packed.instance_index);
    let world = mesh_functions::get_world_from_local(packed.instance_index);
    let up = vertex.color.a;
    let local_root = vec3(vertex.uv_b.x, vertex.position.y - up, vertex.uv_b.y);
    let root = (world * vec4(local_root, 1.0)).xyz;
    let arm = vertex.position - local_root;
    let place = grown_place(root, arm, vertex.uv.x, vertex.uv.y, globals.time);

    out.world_position = vec4(place, 1.0);
    out.position = position_world_to_clip(place);
@if(UNCLIPPED_DEPTH_ORTHO_EMULATION) {
    out.unclipped_depth = out.position.z;
    out.position.z = min(out.position.z, 1.0);
}
@if(!PREPASS_PIPELINE || NORMAL_PREPASS_OR_DEFERRED_PREPASS)
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, packed.instance_index);
@if(PREPASS_PIPELINE && MOTION_VECTOR_PREPASS)
    out.previous_world_position = vec4(
        grown_place(root, arm, vertex.uv.x, vertex.uv.y, globals.time - globals.delta_time),
        1.0,
    );
@if(VERTEX_UVS_A)
    out.uv = vertex.uv;
@if(VERTEX_UVS_B)
    out.uv_b = vertex.uv_b;
@if(VERTEX_COLORS) {
    // A gust shows its silvery side.
    let shine = 0.35 * vertex.uv.y * vertex.uv.y * gust_at(root.xz, globals.time);
    out.color = vec4(vertex.color.rgb * (1.0 + shine * wind.settings.x), 1.0);
}
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = packed.instance_index;
@if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither =
        mesh_functions::get_visibility_range_dither_level(packed.instance_index, world[3]);
    return out;
}
