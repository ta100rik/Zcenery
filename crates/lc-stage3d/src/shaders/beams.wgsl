// Beams of light in the haze, and the glare of a lens that shines at you. They are drawn at half
// size over the finished picture, and stop at whatever stands in front of them.

@group(1) @binding(0) var depths: texture_depth_multisampled_2d;

const SIDES = 24u;

struct BeamPoint {
    @builtin(position) screen: vec4<f32>,
    @location(0) place: vec3<f32>,
    @location(1) @interpolate(flat) lamp: u32,
};

struct Sides {
    right: vec3<f32>,
    up: vec3<f32>,
};

fn square_to(aim: vec3<f32>) -> Sides {
    let helper = select(vec3(0.0, 1.0, 0.0), vec3(1.0, 0.0, 0.0), abs(aim.y) > 0.9);
    var sides: Sides;
    sides.right = normalize(cross(aim, helper));
    sides.up = cross(aim, sides.right);
    return sides;
}

fn beam_radius(lamp: Lamp, along: f32) -> f32 {
    return lamp.lens + along * lamp.spread;
}

// A closed cone around the beam: its wall, then its two ends.
@vertex
fn beam_corner(@builtin(vertex_index) corner: u32, @builtin(instance_index) index: u32) -> BeamPoint {
    let lamp = lamps[index];
    let sides = square_to(lamp.aim);
    let part = corner / (SIDES * 6u);
    let step = (corner % (SIDES * 6u)) / 6u;
    var turn = step;
    var far = 0.0;
    var rim = 1.0;
    if part == 0u {
        var turns = array<u32, 6>(0u, 1u, 1u, 0u, 1u, 0u);
        var ends = array<f32, 6>(0.0, 0.0, 1.0, 0.0, 1.0, 1.0);
        turn += turns[corner % 6u];
        far = ends[corner % 6u];
    } else {
        var turns = array<u32, 6>(0u, 0u, 1u, 0u, 1u, 0u);
        var rims = array<f32, 6>(0.0, 1.0, 1.0, 0.0, 1.0, 1.0);
        far = f32((corner % 6u) / 3u);
        turn += turns[corner % 6u];
        rim = rims[corner % 6u];
    }
    let angle = f32(turn) / f32(SIDES) * 2.0 * PI;
    let along = far * lamp.reach;
    // A little wider than the beam, because its sides are flat.
    let radius = beam_radius(lamp, along) * 1.02 * rim;
    let place = lamp.at + lamp.aim * along + (sides.right * cos(angle) + sides.up * sin(angle)) * radius;
    var point: BeamPoint;
    point.place = place;
    point.screen = view.to_screen * vec4(place, 1.0);
    point.lamp = index;
    return point;
}

// How many metres from the eye the picture is at this pixel of the beams' picture.
fn metres_to_picture(pixel: vec2<f32>) -> f32 {
    let whole = vec2<f32>(textureDimensions(depths));
    let share = pixel / ceil(whole * 0.5);
    let depth = textureLoad(depths, vec2<i32>(min(share * whole, whole - 1.0)), 0);
    let place = view.from_screen * vec4(share.x * 2.0 - 1.0, 1.0 - share.y * 2.0, max(depth, 1e-6), 1.0);
    return distance(place.xyz / place.w, view.eye);
}

// The part of a line of sight inside the beam, as metres from the eye; empty when y <= x.
fn inside_beam(lamp: Lamp, way: vec3<f32>) -> vec2<f32> {
    // The point the beam seems to come from, behind the lens.
    let behind = lamp.lens / lamp.spread;
    let from_tip = view.eye - lamp.at + lamp.aim * behind;
    let along_way = dot(way, lamp.aim);
    let along_eye = dot(from_tip, lamp.aim);
    // Between the lens and the end of the beam.
    let steep = select(along_way, select(-1e-5, 1e-5, along_way >= 0.0), abs(along_way) < 1e-5);
    let one = (behind - along_eye) / steep;
    let other = (behind + lamp.reach - along_eye) / steep;
    var part = vec2(max(min(one, other), 0.0), max(one, other));
    // Inside the cone.
    let widest = 1.0 / (1.0 + lamp.spread * lamp.spread);
    let a = along_way * along_way - widest;
    let b = along_way * along_eye - widest * dot(way, from_tip);
    let c = along_eye * along_eye - widest * dot(from_tip, from_tip);
    let root = b * b - a * c;
    if root <= 0.0 {
        return select(vec2(1.0, 0.0), part, a > 0.0);
    }
    let first = (-b - sqrt(root)) / a;
    let second = (-b + sqrt(root)) / a;
    if a < 0.0 {
        part = vec2(max(part.x, second), min(part.y, first));
    } else if along_way > 0.0 {
        part.x = max(part.x, max(first, second));
    } else {
        part.y = min(part.y, min(first, second));
    }
    return part;
}

@fragment
fn beam_colour(point: BeamPoint) -> @location(0) vec4<f32> {
    let lamp = lamps[point.lamp];
    let way = normalize(point.place - view.eye);
    var part = inside_beam(lamp, way);
    part.y = min(part.y, metres_to_picture(point.screen.xy));
    if part.y <= part.x {
        discard;
    }
    let steps = view.beam_steps;
    let stride = (part.y - part.x) / steps;
    let start = part.x + stride * grain(point.screen.xy);
    var light = 0.0;
    for (var i = 0u; i < u32(steps); i++) {
        let place = view.eye + way * (start + stride * f32(i));
        let from_lamp = place - lamp.at;
        let along = max(dot(from_lamp, lamp.aim), 0.0);
        let radius = beam_radius(lamp, along);
        let aside = length(from_lamp - lamp.aim * along) / radius;
        let core = max(1.0 - aside * aside, 0.0);
        // The same light over a wider circle is weaker; the beam ends softly.
        let thin = 1.0 / (1.0 + radius * radius * 14.0) + 0.012;
        let end = 1.0 - smoothstep(0.82, 1.0, along / lamp.reach);
        light += core * core * thin * end * quick_shadow(lamp, place);
    }
    // Haze throws more light forward, so a beam that comes towards you looks brighter.
    let towards = 0.75 + 0.9 * pow(max(dot(lamp.aim, -way), 0.0), 3.0);
    return vec4(lamp.colour * lamp.beam * light * stride * towards * view.haze, 0.0);
}

struct GlarePoint {
    @builtin(position) screen: vec4<f32>,
    @location(0) across: vec2<f32>,
    @location(1) @interpolate(flat) light: vec3<f32>,
};

@vertex
fn glare_corner(@builtin(vertex_index) corner: u32, @builtin(instance_index) index: u32) -> GlarePoint {
    let lamp = lamps[index];
    var spots = array<vec2<f32>, 6>(
        vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0),
        vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0),
    );
    let to_eye = view.eye - lamp.at;
    let far = length(to_eye);
    let facing = max(dot(to_eye / far, lamp.aim), 0.0);
    let sides = square_to(to_eye / far);
    let size = (0.16 + 0.5 * pow(facing, 4.0)) * (0.6 + 0.4 * far / 15.0) + lamp.lens;
    let spot = spots[corner];
    var point: GlarePoint;
    // A little towards the eye, clear of the lens itself.
    let middle = lamp.at + to_eye / far * 0.15;
    let place = middle + (sides.right * spot.x + sides.up * spot.y) * size;
    point.screen = view.to_screen * vec4(place, 1.0);
    point.across = spot;
    let seen = smoothstep(-0.15, 0.5, dot(to_eye / far, lamp.aim));
    point.light = lamp.colour * lamp.beam * seen * (0.02 + 0.10 * pow(facing, 6.0)) * lens_in_sight(middle, far);
    return point;
}

// 1 when nothing stands between the eye and the lens.
fn lens_in_sight(middle: vec3<f32>, far: f32) -> f32 {
    let clip = view.to_screen * vec4(middle, 1.0);
    let whole = vec2<f32>(textureDimensions(depths));
    let spot = vec2(clip.x / clip.w * 0.5 + 0.5, 0.5 - clip.y / clip.w * 0.5) * whole;
    if clip.w <= 0.0 || any(spot < vec2(0.0)) || any(spot >= whole) {
        return 0.0;
    }
    let depth = textureLoad(depths, vec2<i32>(spot), 0);
    return select(0.0, 1.0, depth <= clip.z / clip.w);
}

@fragment
fn glare_colour(point: GlarePoint) -> @location(0) vec4<f32> {
    let out = length(point.across);
    let fade = max(1.0 - out, 0.0);
    return vec4(point.light * (fade * fade * fade * 6.0 + fade * 0.6), 0.0);
}
