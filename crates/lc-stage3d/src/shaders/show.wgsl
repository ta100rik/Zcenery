// The last step: the picture and its beams together, brought back to what a screen can show.

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var beams: texture_2d<f32>;
@group(0) @binding(2) var smooth_sampler: sampler;

struct Point {
    @builtin(position) screen: vec4<f32>,
    @location(0) at: vec2<f32>,
};

// One triangle that covers everything.
@vertex
fn show_corner(@builtin(vertex_index) corner: u32) -> Point {
    let at = vec2(f32((corner << 1u) & 2u), f32(corner & 2u));
    var point: Point;
    point.at = at;
    point.screen = vec4(at.x * 2.0 - 1.0, 1.0 - at.y * 2.0, 0.0, 1.0);
    return point;
}

// Bright light rolls off softly, as on film (ACES, the fit by Narkowicz).
fn film(light: vec3<f32>) -> vec3<f32> {
    return clamp(light * (2.51 * light + 0.03) / (light * (2.43 * light + 0.59) + 0.14), vec3(0.0), vec3(1.0));
}

// Four neighbours of the half-size beams, so their grain doesn't show.
fn soft_beams(at: vec2<f32>) -> vec3<f32> {
    let step = 0.75 / vec2<f32>(textureDimensions(beams));
    var light = vec3(0.0);
    light += textureSampleLevel(beams, smooth_sampler, at + step * vec2(-1.0, -1.0), 0.0).rgb;
    light += textureSampleLevel(beams, smooth_sampler, at + step * vec2(1.0, -1.0), 0.0).rgb;
    light += textureSampleLevel(beams, smooth_sampler, at + step * vec2(-1.0, 1.0), 0.0).rgb;
    light += textureSampleLevel(beams, smooth_sampler, at + step * vec2(1.0, 1.0), 0.0).rgb;
    return light * 0.25;
}

fn shown(point: Point) -> vec3<f32> {
    let light = textureSampleLevel(picture, smooth_sampler, point.at, 0.0).rgb + soft_beams(point.at);
    // Strong colours lose some of their colour, as in a camera.
    let brightest = max(light.r, max(light.g, light.b));
    let washed = mix(light, vec3(brightest), smoothstep(1.0, 12.0, brightest) * 0.6);
    return film(washed);
}

fn for_screen(light: vec3<f32>, pixel: vec2<f32>) -> vec3<f32> {
    let grain = fract(52.9829189 * fract(dot(pixel, vec2(0.06711056, 0.00583715)))) - 0.5;
    return pow(light, vec3(1.0 / 2.2)) + grain / 255.0;
}

@fragment
fn show_colour(point: Point) -> @location(0) vec4<f32> {
    return vec4(for_screen(shown(point), point.screen.xy), 1.0);
}

// For a window that brightens its colours itself.
@fragment
fn show_colour_linear(point: Point) -> @location(0) vec4<f32> {
    return vec4(shown(point), 1.0);
}
