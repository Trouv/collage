import bevy_pbr::render::forward_io::{Vertex, VertexOutput};

import bevy_pbr::render::{
    mesh_functions,
    view_transformations::position_world_to_clip
};

struct WindStatus {
    translation: vec2f,
    force: vec2f,
}

// The further away a vertex is from its local origin, the longer it takes for the wind to affect it.
fn length_delay(local_position: vec3f) -> f32 {
    return length(local_position) * 0.1;
}

fn sample_point_without_delay(local_position: vec3f, wind_translation: vec2f) -> vec2f {
    return vec2(local_position.x - wind_translation.x, local_position.z - wind_translation.y);
}

fn sample_point_with_delay(local_position: vec3f, wind_status: WindStatus) -> vec2f {
    return sample_point_without_delay(local_position, wind_status.translation) - (length_delay(local_position) * wind_status.force);
}

// The further away a vertex is from its local origin, the more it is affected by wind
fn length_sway(local_position: vec3f) -> f32 {
    return length(local_position) * 1.0;
}

const eye3 = mat3x3f(1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0);

fn skew(v: vec3f) -> mat3x3f {
    return mat3x3f(0.0, -v.z, v.y, v.z, 0.0, -v.x, -v.y, v.x, 0.0);
}

fn angle_between(a: vec3f, b: vec3f) -> f32 {
    return acos(dot(a, b)/(length(a)*length(b)));
}

fn rotation_axis_between(a: vec3f, b: vec3f) -> vec3f {
    var c = cross(a, b);
    return c/length(c);
}

fn angle_axis_rotation_matrix(angle: f32, axis: vec3f) -> mat3x3f {
    var a = skew(axis);
    return eye3 + sin(angle)*a + (1 - cos(angle))*a*a;
}

fn rotate_percentage_towards(a: vec3f, b: vec3f, p: f32) -> vec3f {
    var full_angle = angle_between(a, b);
    var axis = rotation_axis_between(a, b);
    var percentage_angle = full_angle * p;

    var rotation = angle_axis_rotation_matrix(percentage_angle, axis);

    return rotation * a;
}

fn sway_position(position: vec3f, flexibility: f32, wind_force: vec2f, wind_noise: f32) -> vec3f {
    var percentage = flexibility * length(wind_force)/100.0 * wind_noise * length_sway(position);

    return rotate_percentage_towards(position, vec3f(wind_force.x, 0.0, wind_force.y), percentage);
}


fn modulus_vec2f(a: vec2f, b: vec2f) -> vec2f {
    return a - (b * floor(a / b));
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<storage, read> wind_status: WindStatus;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var wind_noise_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var<uniform> flexibility: f32;


@vertex
fn vertex(in: Vertex) -> VertexOutput {
    /* sway position */
    var noise_sample_position = sample_point_with_delay(in.position, wind_status);
    var texture_dimensions = textureDimensions(wind_noise_texture, 0);
    var noise_sample_point = vec2i(modulus_vec2f(noise_sample_position, vec2f(texture_dimensions)));
    var wind_noise = textureLoad(wind_noise_texture, noise_sample_point, 0);
    var swayed_position = sway_position(in.position, flexibility, wind_status.force, wind_noise.x);

    /* --- Model → World transform (Bevy helper) ------------------- */
    var model = mesh_functions::get_world_from_local(in.instance_index);
    var world_pos = mesh_functions::mesh_position_local_to_world(
        model,
        vec4<f32>(swayed_position, 1.0)
    );

    /* --- Fill the required output struct ------------------------- */
    var out: VertexOutput;
    out.world_position = world_pos;
    out.position = position_world_to_clip(world_pos.xyz);

    /* Pass-through you may need later */
    out.world_normal = mesh_functions::mesh_normal_local_to_world(
        in.normal, in.instance_index
    );
    out.uv = in.uv;

    return out;
}


