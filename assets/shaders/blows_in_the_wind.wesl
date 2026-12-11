
import bevy_pbr::render::forward_io::{Vertex, VertexOutput};

import bevy_pbr::render::{
    mesh_functions,
    view_transformations::position_world_to_clip
};

struct WindStatus {
    translation: vec2,
    force: vec2,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<storage, read> wind_status: WindStatus;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var wind_noise_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var wind_noise_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var flexibility: f32;

@vertex
fn vertex(in: Vertex) -> VertexOutput {
    /* --- Model → World transform (Bevy helper) ------------------- */
    var model = mesh_functions::get_world_from_local(in.instance_index);
    var world_pos = mesh_functions::mesh_position_local_to_world(
        model,
        vec4<f32>(in.position, 1.0)
    );

    /* --- Apply wobble in world space ----------------------------- */

    /* --- Fill the required output struct ------------------------- */
    var out : VertexOutput;
    out.world_position = world_pos;
    out.position = position_world_to_clip(world_pos.xyz);

    /* Pass-through you may need later */
    out.world_normal = mesh_functions::mesh_normal_local_to_world(
        in.normal, in.instance_index
    );
    out.uv = in.uv;

    return out;
}
