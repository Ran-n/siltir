// Moves blades of grass with the wind and lets them sink away with distance.
// `uv.x` is how far up the blade a corner is, in metres, and `uv.y` the same from 0 to 1.

import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, decompress_vertex},
    mesh_functions,
    mesh_view_bindings::{globals, view},
    view_transformations::position_world_to_clip,
};
import siltir_ui_shared::noise::noise;

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    let blade = decompress_vertex(packed, packed.instance_index);
    var out: VertexOutput;
    let world_from_local = mesh_functions::get_world_from_local(packed.instance_index);
    var at = mesh_functions::mesh_position_local_to_world(world_from_local, vec4(blade.position, 1.0));

    let time = globals.time;
    let gust = noise(vec3(at.x * 0.13 - time * 0.75, time * 0.22, at.z * 0.13 - time * 0.4)).x;
    let shiver = sin(time * 3.4 + at.x * 2.7 + at.z * 1.9) * 0.18;
    let bend = (gust * gust * 0.75 + shiver * gust) * blade.uv.x * blade.uv.y;
    at += vec4(bend * 0.8, -bend * 0.22, bend * 0.45, 0.0);

    let far = distance(at.xyz, view.world_position);
    at.y -= blade.uv.x * smoothstep(34.0, 52.0, far);

    out.world_position = at;
    out.position = position_world_to_clip(at.xyz);
    out.world_normal = blade.normal;
    out.uv = blade.uv;
@if(VERTEX_COLORS)
    out.color = blade.color;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = packed.instance_index;
@if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither =
        mesh_functions::get_visibility_range_dither_level(packed.instance_index, world_from_local[3]);
    return out;
}
