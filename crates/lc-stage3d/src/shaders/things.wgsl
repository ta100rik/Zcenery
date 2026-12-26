// The room and everything that stands in it, with light that behaves as on real materials.

struct Surface {
    colour: vec3<f32>,
    metal: f32,
    glow: vec3<f32>,
    kind: f32,
    roughness: f32,
    bump: f32,
    reflects: f32,
    tiles_per_metre: f32,
    texture: f32,
    has_colour: f32,
    unused: vec2<f32>,
};

const SURFACES = 22;
// As in materials.rs.
const KIND_LAMP = 1.0;
const KIND_PERSON = 2.0;
const KIND_ONE_SIDED = 3.0;
const KIND_VENUE_FLOOR = 4.0;

@group(0) @binding(4) var<uniform> surfaces: array<Surface, SURFACES>;
@group(0) @binding(5) var colours: texture_2d_array<f32>;
// Red, green and blue: which way the surface leans. Alpha: how rough it is.
@group(0) @binding(6) var bumps: texture_2d_array<f32>;
@group(0) @binding(7) var people_colours: texture_2d<f32>;
@group(0) @binding(8) var people_bumps: texture_2d<f32>;
@group(0) @binding(9) var repeating: sampler;

struct Corner {
    @location(0) place: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) texture: vec2<f32>,
    @location(3) shade: f32,
    @location(4) surface: f32,
};

struct Thing {
    @location(5) row_x: vec4<f32>,
    @location(6) row_y: vec4<f32>,
    @location(7) row_z: vec4<f32>,
    @location(8) glow: vec4<f32>,
    // The outline's colour; alpha is 1 when it has one.
    @location(9) outline: vec4<f32>,
};

struct Point {
    @builtin(position) screen: vec4<f32>,
    @location(0) place: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) texture: vec2<f32>,
    @location(3) shade: f32,
    @location(4) @interpolate(flat) surface: u32,
    @location(5) @interpolate(flat) glow: vec3<f32>,
    @location(6) @interpolate(flat) outline: vec4<f32>,
};

fn placed(corner: Corner, thing: Thing) -> vec3<f32> {
    let place = vec4(corner.place, 1.0);
    return vec3(dot(thing.row_x, place), dot(thing.row_y, place), dot(thing.row_z, place));
}

// Normals of a resized thing stay square to its surface.
fn turned(corner: Corner, thing: Thing) -> vec3<f32> {
    let x = thing.row_x.xyz;
    let y = thing.row_y.xyz;
    let z = thing.row_z.xyz;
    return normalize(vec3(
        dot(cross(y, z), corner.normal),
        dot(cross(z, x), corner.normal),
        dot(cross(x, y), corner.normal),
    ));
}

fn on_screen(corner: Corner, thing: Thing) -> Point {
    var point: Point;
    point.place = placed(corner, thing);
    point.normal = turned(corner, thing);
    point.screen = view.to_screen * vec4(point.place, 1.0);
    point.texture = corner.texture;
    point.shade = corner.shade;
    point.surface = u32(corner.surface);
    point.glow = thing.glow.rgb;
    point.outline = thing.outline;
    return point;
}

@vertex
fn thing_corner(corner: Corner, thing: Thing) -> Point {
    return on_screen(corner, thing);
}

// The thing a little larger, behind itself: what sticks out is its outline.
@vertex
fn outline_corner(corner: Corner, thing: Thing) -> Point {
    var point = on_screen(corner, thing);
    let wide = thing.outline.a * 0.0028 * point.screen.w;
    point.screen = view.to_screen * vec4(point.place + point.normal * wide, 1.0);
    return point;
}

@fragment
fn outline_colour(point: Point) -> @location(0) vec4<f32> {
    if point.outline.a < 0.5 {
        discard;
    }
    return vec4(point.outline.rgb * 1.6, 1.0);
}

// The surface's lean from a bump picture, turned to how the texture lies on the thing.
fn lean(normal: vec3<f32>, picture: vec3<f32>, depth: f32, place_x: vec3<f32>, place_y: vec3<f32>,
        texture_x: vec2<f32>, texture_y: vec2<f32>) -> vec3<f32> {
    let across_y = cross(place_y, normal);
    let across_x = cross(normal, place_x);
    let right = across_y * texture_x.x + across_x * texture_y.x;
    let down = across_y * texture_x.y + across_x * texture_y.y;
    let longest = max(dot(right, right), dot(down, down));
    if longest < 1e-20 {
        return normal;
    }
    let tilt = (picture.xy * 2.0 - 1.0) * depth / sqrt(longest);
    return normalize(normal * (picture.z * 2.0 - 1.0) + right * tilt.x - down * tilt.y);
}

// What a shiny surface mirrors: a dark hall with a few soft strips of light under its roof.
fn hall(way: vec3<f32>, roughness: f32) -> vec3<f32> {
    let sky = view.around * (0.35 + 0.65 * smoothstep(-0.6, 0.8, way.y));
    let blur = 0.08 + roughness * 0.7;
    let strip = smoothstep(blur, 0.0, abs(fract(way.x * 1.4 + 0.5) - 0.5)) * smoothstep(0.05, 0.6, way.y);
    let low = smoothstep(0.5, 0.0, abs(way.y - 0.1)) * 0.5;
    return sky * (1.0 + strip * 6.0 * (1.0 - roughness * 0.7)) + view.spill * (low + strip);
}

struct Look {
    colour: vec3<f32>,
    metal: f32,
    roughness: f32,
    normal: vec3<f32>,
    to_eye: vec3<f32>,
};

// Light from one direction on a surface: matt, plus the shine of its tiny facets (GGX).
fn shine(look: Look, to_lamp: vec3<f32>) -> vec3<f32> {
    let facing = max(dot(look.normal, to_lamp), 0.0);
    if facing <= 0.0 {
        return vec3(0.0);
    }
    let half_way = normalize(to_lamp + look.to_eye);
    let eye = max(dot(look.normal, look.to_eye), 0.001);
    let middle = max(dot(look.normal, half_way), 0.0);
    let rough = look.roughness * look.roughness;
    let rough_2 = rough * rough;
    let spread = middle * middle * (rough_2 - 1.0) + 1.0;
    let facets = rough_2 / (PI * spread * spread);
    let hidden = 0.5 / (facing * sqrt(eye * eye * (1.0 - rough_2) + rough_2)
        + eye * sqrt(facing * facing * (1.0 - rough_2) + rough_2));
    let base = mix(vec3(0.04), look.colour, look.metal);
    let mirror = base + (1.0 - base) * pow(1.0 - max(dot(half_way, to_lamp), 0.0), 5.0);
    let matt = look.colour * (1.0 - look.metal) * (1.0 - mirror) / PI;
    return (matt + mirror * facets * hidden) * facing;
}

fn lamp_light(look: Look, place: vec3<f32>, flat_normal: vec3<f32>, turn: f32) -> vec3<f32> {
    var light = vec3(0.0);
    for (var i = 0u; i < u32(view.lamp_count); i++) {
        let from_lamp = place - lamps[i].at;
        let cone = in_cone(lamps[i], from_lamp);
        if cone <= 0.0 {
            continue;
        }
        let far = length(from_lamp);
        let to_lamp = -from_lamp / far;
        let shone = lamps[i].colour * shine(look, to_lamp) * cone / (1.0 + far * far * 0.045);
        // Too little to see, so its shadow doesn't matter either.
        if max(shone.r, max(shone.g, shone.b)) <= 0.0005 {
            continue;
        }
        // A step off the surface, so it doesn't shade itself.
        let off = place + flat_normal * (0.012 + 0.0015 * far);
        light += shone * soft_shadow(lamps[i], off, turn);
    }
    return light;
}

// Thin lines every metre on the venue's floor, fading out where they would flicker.
fn metre_lines(place: vec2<f32>, change: vec2<f32>) -> f32 {
    let near = abs(fract(place - 0.5) - 0.5);
    let wide = max(change, vec2(0.008));
    let line = 1.0 - smoothstep(wide * 0.6, wide * 1.6, near);
    let fade = 1.0 - smoothstep(vec2(0.15), vec2(0.5), change);
    return max(line.x * fade.x, line.y * fade.y);
}

@fragment
fn thing_colour(point: Point, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    let surface = surfaces[point.surface];
    let place_x = dpdx(point.place);
    let place_y = dpdy(point.place);
    let texture = point.texture * surface.tiles_per_metre;
    let texture_x = dpdx(texture);
    let texture_y = dpdy(texture);
    let floor_change = fwidth(point.place.xz);
    let to_eye = normalize(view.eye - point.place);
    let one_sided = surface.kind >= KIND_ONE_SIDED;
    if one_sided && dot(point.normal, to_eye) < 0.0 {
        discard;
    }

    var picture = textureSampleGrad(bumps, repeating, texture, i32(surface.texture), texture_x, texture_y);
    var colour = surface.colour;
    var depth = surface.bump;
    if surface.kind == KIND_PERSON {
        let skin = textureSampleGrad(people_colours, repeating, texture, texture_x, texture_y);
        if skin.a < 0.4 {
            discard;
        }
        colour = skin.rgb;
        picture = vec4(textureSampleGrad(people_bumps, repeating, texture, texture_x, texture_y).rgb, 1.0);
        depth = 1.0;
    } else if surface.has_colour > 0.5 {
        colour *= textureSampleGrad(colours, repeating, texture, i32(surface.texture), texture_x, texture_y).rgb;
    }

    var normal = normalize(point.normal);
    if dot(normal, to_eye) < 0.0 && !front {
        normal = -normal;
    }
    var look: Look;
    look.colour = colour;
    look.metal = surface.metal;
    look.roughness = clamp(surface.roughness * picture.a, 0.06, 1.0);
    look.normal = lean(normal, picture.rgb, depth, place_x, place_y, texture_x, texture_y);
    look.to_eye = to_eye;

    let turn = grain(point.screen.xy) * 2.0 * PI;
    var light = lamp_light(look, point.place, normal, turn) * mix(point.shade, 1.0, 0.4);

    let base = mix(vec3(0.04), colour, surface.metal);
    let edge = pow(1.0 - max(dot(look.normal, to_eye), 0.0), 5.0);
    let mirror = base + (max(vec3(1.0 - look.roughness), base) - base) * edge;
    let up = 0.6 + 0.4 * look.normal.y;
    light += (view.around * up + view.spill * 0.5) * colour * (1.0 - surface.metal) * point.shade;
    light += hall(reflect(-to_eye, look.normal), look.roughness) * mirror * surface.reflects * point.shade;

    if surface.kind == KIND_VENUE_FLOOR {
        light += metre_lines(point.place.xz, floor_change) * view.lines * vec3(0.8, 0.9, 1.1);
    }
    light += surface.glow;
    if surface.kind == KIND_LAMP {
        light += point.glow * (0.35 + 0.65 * max(dot(normal, to_eye), 0.0));
    }
    light = mix(light, point.outline.rgb * 0.5, point.outline.a * 0.07);
    return vec4(light, 1.0);
}
