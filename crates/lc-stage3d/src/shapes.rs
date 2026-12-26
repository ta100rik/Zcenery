//! Meshes, and the simple shapes that made-to-size pieces are built from.

use glam::{Mat4, Vec2, Vec3};

use crate::materials::Material;

/// One corner of a triangle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Corner {
    pub place: Vec3,
    pub normal: Vec3,
    /// Where it is on the texture, in metres.
    pub texture: Vec2,
    /// How much light reaches it past the thing itself, 0 to 1.
    pub shade: f32,
    pub material: Material,
}

/// Numbers per corner in the graphics card's memory.
pub(crate) const CORNER_NUMBERS: usize = 10;

impl Corner {
    pub fn numbers(&self) -> [f32; CORNER_NUMBERS] {
        let (place, normal) = (self.place, self.normal);
        [
            place.x,
            place.y,
            place.z,
            normal.x,
            normal.y,
            normal.z,
            self.texture.x,
            self.texture.y,
            self.shade,
            f32::from(self.material as u8),
        ]
    }
}

/// A shape as triangles.
#[derive(Clone, Debug, Default)]
pub(crate) struct Mesh {
    pub corners: Vec<Corner>,
    pub triangles: Vec<u32>,
}

impl Mesh {
    /// The furthest corner from the origin.
    pub fn radius(&self) -> f32 {
        self.corners
            .iter()
            .map(|corner| corner.place.length())
            .fold(0.0, f32::max)
    }

    /// A flat four-sided face; its corners go round anticlockwise, seen from its front.
    pub fn face(&mut self, places: [Vec3; 4], material: Material) {
        let normal = (places[1] - places[0])
            .cross(places[2] - places[0])
            .normalize_or_zero();
        self.smooth_face(places.map(|place| (place, normal)), material);
    }

    /// A four-sided face with its own normal at each corner, so neighbours look round.
    pub fn smooth_face(&mut self, corners: [(Vec3, Vec3); 4], material: Material) {
        let first = self.corners.len() as u32;
        let flat = (corners[1].0 - corners[0].0).cross(corners[2].0 - corners[0].0);
        self.corners.extend(corners.map(|(place, normal)| Corner {
            place,
            normal,
            texture: flattened(place, flat),
            shade: 1.0,
            material,
        }));
        self.triangles
            .extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }

    /// A box with rounded edges, standing with the middle of its bottom on `foot`.
    pub fn block(&mut self, foot: Vec3, size: Vec3, edge: f32, material: Material) {
        const SIDES: [(Vec3, Vec3); 6] = [
            (Vec3::X, Vec3::Y),
            (Vec3::NEG_X, Vec3::Y),
            (Vec3::Y, Vec3::Z),
            (Vec3::NEG_Y, Vec3::Z),
            (Vec3::Z, Vec3::Y),
            (Vec3::NEG_Z, Vec3::Y),
        ];
        let half = size / 2.0;
        let edge = edge.min(half.min_element() * 0.9);
        let middle = foot + Vec3::Y * half.y;
        for (out, up) in SIDES {
            self.block_side(middle, half, edge, out, up, material);
        }
    }

    /// One side of a box, as a grid whose outer rows bend round the edges.
    fn block_side(
        &mut self,
        middle: Vec3,
        half: Vec3,
        edge: f32,
        out: Vec3,
        up: Vec3,
        material: Material,
    ) {
        const BENDS: [f32; 6] = [-1.0, -0.5, 0.0, 0.0, 0.5, 1.0];
        let across = up.cross(out);
        let inner = half - Vec3::splat(edge);
        let point = |column: usize, row: usize| {
            let side = |step: usize| if step < 3 { -1.0 } else { 1.0 };
            let core = inner * (out + across * side(column) + up * side(row));
            let normal = (out + across * bend(BENDS[column]) + up * bend(BENDS[row])).normalize();
            (middle + core + normal * edge, normal)
        };
        for column in 0..BENDS.len() - 1 {
            for row in 0..BENDS.len() - 1 {
                self.smooth_face(
                    [
                        point(column, row),
                        point(column + 1, row),
                        point(column + 1, row + 1),
                        point(column, row + 1),
                    ],
                    material,
                );
            }
        }
    }

    /// A round tube between two points, with closed ends.
    pub fn tube(&mut self, from: Vec3, to: Vec3, radius: f32, material: Material) {
        const SIDES: u16 = 20;
        let along = (to - from).normalize_or_zero();
        let (side, up) = along.any_orthonormal_pair();
        let rim = |step: u16| {
            let angle = f32::from(step) / f32::from(SIDES) * std::f32::consts::TAU;
            side * angle.cos() + up * angle.sin()
        };
        for step in 0..SIDES {
            let (one, next) = (rim(step), rim(step + 1));
            let ends = [
                (from + one * radius, one),
                (from + next * radius, next),
                (to + next * radius, next),
                (to + one * radius, one),
            ];
            self.smooth_face(ends, material);
            self.face(
                [from, from + next * radius, from + one * radius, from],
                material,
            );
            self.face([to, to + one * radius, to + next * radius, to], material);
        }
    }

    /// Adds another mesh, moved by `place` (a move and a turn, no resizing).
    pub fn add(&mut self, other: &Self, place: Mat4) {
        let first = self.corners.len() as u32;
        self.corners
            .extend(other.corners.iter().map(|corner| Corner {
                place: place.transform_point3(corner.place),
                normal: place.transform_vector3(corner.normal),
                ..*corner
            }));
        self.triangles
            .extend(other.triangles.iter().map(|corner| first + corner));
    }

    /// Darkens the corners near the floor, where less light comes.
    pub fn shade_towards_floor(&mut self, height: f32) {
        for corner in &mut self.corners {
            let up = (corner.place.y / height).clamp(0.0, 1.0);
            corner.shade *= 0.55 + 0.45 * up;
        }
    }
}

/// How far a normal leans over at the edge of a box: 45 degrees, where two sides meet.
fn bend(step: f32) -> f32 {
    (step * std::f32::consts::FRAC_PI_4).tan()
}

/// A point on the texture of a face that looks along `normal`, one texture metre per metre.
fn flattened(place: Vec3, normal: Vec3) -> Vec2 {
    let size = normal.abs();
    if size.x >= size.y && size.x >= size.z {
        Vec2::new(place.z, place.y)
    } else if size.y >= size.z {
        Vec2::new(place.x, place.z)
    } else {
        Vec2::new(place.x, place.y)
    }
}

#[cfg(test)]
#[path = "../tests/shapes.rs"]
mod tests;
