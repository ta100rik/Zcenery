// What all pictures of the stage share: the view, the lamps, the materials and the shadows.

struct View {
    to_screen: mat4x4<f32>,
    from_screen: mat4x4<f32>,
    eye: vec3<f32>,
    haze: f32,
    // Light without a direction, and the colour that the lamps spill in the room.
    around: vec3<f32>,
    lamp_count: f32,
    spill: vec3<f32>,
    beam_steps: f32,
    room: vec3<f32>,
    shadow_samples: f32,
    // The picture's width and height in pixels, and how bright the metre lines are.
    pixels: vec2<f32>,
    lines: f32,
    unused: f32,
};

struct Lamp {
    at: vec3<f32>,
    // How large the lamp is: a larger one has softer shadows.
    size: f32,
    aim: vec3<f32>,
    // The tangent of half its angle.
    spread: f32,
    colour: vec3<f32>,
    softness: f32,
    reach: f32,
    // Its layer in the shadow pictures, or -1.
    shadow: f32,
    lens: f32,
    // How strongly its beam shows in the haze.
    beam: f32,
    to_shadow: mat4x4<f32>,
};

const MAX_LAMPS = 97;
// The same as in shadows.rs: metres from the lamp that a shadow picture covers.
const NEAREST = 0.45;
const FURTHEST = 60.0;
const PI = 3.14159265;

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var<uniform> lamps: array<Lamp, MAX_LAMPS>;
@group(0) @binding(2) var shadow_pictures: texture_depth_2d_array;
@group(0) @binding(3) var shadow_sampler: sampler_comparison;

// A different number from 0 to 1 for each pixel, spread evenly over neighbours.
fn grain(pixel: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(pixel, vec2(0.06711056, 0.00583715))));
}

fn spiral(i: u32, count: f32, turn: f32) -> vec2<f32> {
    let angle = f32(i) * 2.399963 + turn;
    return sqrt((f32(i) + 0.5) / count) * vec2(cos(angle), sin(angle));
}

fn metres_away(depth: f32) -> f32 {
    return NEAREST * FURTHEST / (FURTHEST - depth * (FURTHEST - NEAREST));
}

// Where a point is in a lamp's shadow picture: across, down, and its depth.
fn in_shadow_picture(lamp: Lamp, place: vec3<f32>) -> vec3<f32> {
    let clip = lamp.to_shadow * vec4(place, 1.0);
    let flat_place = clip.xyz / clip.w;
    return vec3(flat_place.x * 0.5 + 0.5, 0.5 - flat_place.y * 0.5, flat_place.z);
}

// One quick look: 1 when the lamp reaches this place.
fn quick_shadow(lamp: Lamp, place: vec3<f32>) -> f32 {
    if lamp.shadow < 0.0 {
        return 1.0;
    }
    let at = in_shadow_picture(lamp, place);
    return textureSampleCompareLevel(shadow_pictures, shadow_sampler, at.xy, i32(lamp.shadow), at.z);
}

// Soft shadows as in real life: sharp where feet touch the floor, softer the further the shadow
// falls. First it looks how far away the thing is that blocks the light, then it blurs the
// shadow's edge by that distance.
fn soft_shadow(lamp: Lamp, place: vec3<f32>, turn: f32) -> f32 {
    if lamp.shadow < 0.0 {
        return 1.0;
    }
    let at = in_shadow_picture(lamp, place);
    let layer = i32(lamp.shadow);
    let side = f32(textureDimensions(shadow_pictures).x);
    let here = metres_away(at.z);
    // How wide one metre at one metre from the lamp is in the picture.
    let metre = 0.5 / (lamp.spread * 1.1 + 0.04);
    // Wide enough for things from halfway the lamp to here.
    let search = clamp(lamp.size * metre / here, 2.0 / side, 0.06);
    let samples = view.shadow_samples;
    // Finding what blocks the light needs fewer looks than a smooth edge.
    let looks = ceil(samples * 0.5);
    var blockers = 0.0;
    var distance = 0.0;
    for (var i = 0u; i < u32(looks); i++) {
        // The first look is straight at the lamp, so a thin thing is never missed.
        let aside = select(spiral(i, looks, turn) * search, vec2(0.0), i == 0u);
        let spot = clamp(at.xy + aside, vec2(0.0), vec2(0.9999));
        let depth = textureLoad(shadow_pictures, vec2<i32>(spot * side), layer, 0);
        if depth < at.z {
            blockers += 1.0;
            distance += metres_away(depth);
        }
    }
    if blockers < 0.5 {
        return 1.0;
    }
    let blocker = distance / blockers;
    let blur = clamp(lamp.size * (here - blocker) / blocker / here * metre, 1.2 / side, 0.06);
    var lit = 0.0;
    for (var i = 0u; i < u32(samples); i++) {
        let spot = at.xy + spiral(i, samples, turn) * blur;
        lit += textureSampleCompareLevel(shadow_pictures, shadow_sampler, spot, layer, at.z);
    }
    return lit / samples;
}

// How much of a lamp's cone falls at this place, 0 to 1, without its distance.
fn in_cone(lamp: Lamp, from_lamp: vec3<f32>) -> f32 {
    let along = dot(from_lamp, lamp.aim);
    if along <= 0.0 {
        return 0.0;
    }
    let aside = length(from_lamp - lamp.aim * along);
    let edge = aside / (along * lamp.spread + lamp.lens);
    return 1.0 - smoothstep(1.0 - lamp.softness, 1.0, edge);
}
