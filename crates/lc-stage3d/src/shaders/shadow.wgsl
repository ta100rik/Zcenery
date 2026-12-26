// A picture from a lamp's place that holds only how far away things are.

@group(0) @binding(0) var<uniform> to_shadow: mat4x4<f32>;

@vertex
fn shadow_corner(
    @location(0) place: vec3<f32>,
    @location(5) row_x: vec4<f32>,
    @location(6) row_y: vec4<f32>,
    @location(7) row_z: vec4<f32>,
) -> @builtin(position) vec4<f32> {
    let point = vec4(place, 1.0);
    return to_shadow * vec4(dot(row_x, point), dot(row_y, point), dot(row_z, point), 1.0);
}
