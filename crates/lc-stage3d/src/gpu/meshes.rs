//! Models on the graphics card, and which of them a picture shows where.

use std::collections::HashMap;
use std::ops::Range;

use glam::{Mat4, Vec3};
use wgpu::util::DeviceExt;

use super::sight::Sight;
use crate::frame::{Shape, Thing};
use crate::library::{Library, Model};
use crate::shapes::Mesh;
use crate::wgpu;

/// A shape on the graphics card.
struct Stored {
    corners: wgpu::Buffer,
    triangles: wgpu::Buffer,
    count: u32,
    radius: f32,
}

/// How a shape is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Detail {
    /// Every screw, for what is close by.
    Detailed,
    /// Few triangles, for what is far away and for shadows.
    Plain,
}

/// Every shape that has been drawn so far.
pub(super) struct Meshes {
    stored: HashMap<Shape, Stored>,
    /// The models once more with few triangles. Made pieces are simple enough as they are.
    plain: HashMap<Shape, Stored>,
}

impl Meshes {
    /// Loads the model files; None when one misses a model.
    pub fn load(device: &wgpu::Device) -> Option<Self> {
        let library = Library::read()?;
        let store = |models: HashMap<Model, Mesh>| {
            models
                .into_iter()
                .map(|(model, mesh)| (Shape::Model(model), Stored::new(device, &mesh)))
                .collect()
        };
        Some(Self {
            stored: store(library.detailed),
            plain: store(library.plain),
        })
    }

    /// Makes the pieces of these things that aren't here yet, and drops sizes nobody shows.
    pub fn keep_only_used(&mut self, device: &wgpu::Device, things: &[Thing]) {
        const SPARE: usize = 200;
        if self.stored.len() > SPARE {
            self.stored.retain(|shape, _| {
                matches!(shape, Shape::Model(_)) || things.iter().any(|thing| thing.shape == *shape)
            });
        }
        for thing in things {
            if let Shape::Made(made) = thing.shape {
                self.stored
                    .entry(thing.shape)
                    .or_insert_with(|| Stored::new(device, &made.mesh()));
            }
        }
    }

    /// Draws one shape at each of these places in the list of things.
    pub fn draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        (shape, detail): (Shape, Detail),
        places: Range<u32>,
    ) {
        let plain = match detail {
            Detail::Detailed => None,
            Detail::Plain => self.plain.get(&shape),
        };
        let Some(stored) = plain.or_else(|| self.stored.get(&shape)) else {
            return;
        };
        pass.set_vertex_buffer(0, stored.corners.slice(..));
        pass.set_index_buffer(stored.triangles.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..stored.count, 0, places);
    }

    /// How to draw a thing in the picture itself. A model of few triangles, such as a metre of
    /// truss, is always drawn in detail: a plainer one shines differently and saves nothing.
    fn detail(&self, thing: &Thing, eye: &Eye) -> Detail {
        const FEW: u32 = 3 * 1000;
        match self.stored.get(&thing.shape) {
            Some(stored) if stored.count > FEW => eye.detail_of(&self.ball(thing)),
            _ => Detail::Detailed,
        }
    }

    /// The ball around a thing.
    fn ball(&self, thing: &Thing) -> Ball {
        let stored = self.stored.get(&thing.shape);
        Ball {
            middle: thing.place.w_axis.truncate(),
            radius: stored.map_or(0.0, |stored| stored.radius) * largest_scale(thing.place),
        }
    }
}

impl Stored {
    fn new(device: &wgpu::Device, mesh: &Mesh) -> Self {
        let numbers: Vec<f32> = mesh
            .corners
            .iter()
            .flat_map(|corner| corner.numbers())
            .collect();
        let buffer = |contents: &[u8], usage| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("stage model"),
                contents,
                usage,
            })
        };
        Self {
            corners: buffer(bytemuck::cast_slice(&numbers), wgpu::BufferUsages::VERTEX),
            triangles: buffer(
                bytemuck::cast_slice(&mesh.triangles),
                wgpu::BufferUsages::INDEX,
            ),
            count: mesh.triangles.len() as u32,
            radius: mesh.radius(),
        }
    }
}

/// Numbers per thing in the graphics card's memory.
pub(super) const THING_NUMBERS: usize = 20;

/// The things of one picture, those of the same shape together.
#[derive(Default)]
pub(super) struct Placed {
    pub groups: Vec<Group>,
    pub numbers: Vec<f32>,
    /// The things with an outline, by their place in the list.
    pub outlined: Vec<((Shape, Detail), u32)>,
}

/// Things of one shape in one detail: where they are in the list, and a ball around each.
pub(super) struct Group {
    pub shape: Shape,
    pub detail: Detail,
    pub first: u32,
    pub balls: Vec<Ball>,
    /// Whether it blocks light: the room itself doesn't.
    pub has_shadow: bool,
}

/// A ball that a thing fits in, to skip what the camera or a lamp doesn't see.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Ball {
    pub middle: Vec3,
    pub radius: f32,
}

/// Where the picture is taken from, to choose what to draw in detail.
pub(super) struct Eye {
    pub place: Vec3,
    /// The height in pixels of a thing of one metre at one metre away.
    pub pixels_at_one_metre: f32,
    /// How many pixels from its middle to its edge a thing in detail has at least.
    pub detailed_from: f32,
}

impl Eye {
    fn metres_to(&self, ball: &Ball) -> f32 {
        (self.place.distance(ball.middle) - ball.radius).max(0.0)
    }

    fn detail_of(&self, ball: &Ball) -> Detail {
        let pixels = ball.radius * self.pixels_at_one_metre / self.metres_to(ball).max(0.01);
        if pixels >= self.detailed_from {
            Detail::Detailed
        } else {
            Detail::Plain
        }
    }
}

impl Placed {
    /// The nearest things come first and the room last: what is hidden behind something that is
    /// already drawn costs next to nothing.
    pub fn new(meshes: &Meshes, things: &[Thing], room: &Thing, eye: &Eye) -> Self {
        let mut nearest_first: Vec<(f32, &Thing)> = things
            .iter()
            .map(|thing| (eye.metres_to(&meshes.ball(thing)), thing))
            .collect();
        nearest_first.sort_by(|one, other| one.0.total_cmp(&other.0));
        let mut kinds: Vec<(Shape, Detail)> = vec![];
        let mut by_kind: HashMap<(Shape, Detail), Vec<&Thing>> = HashMap::new();
        for (_, thing) in nearest_first {
            let kind = (thing.shape, meshes.detail(thing, eye));
            let group = by_kind.entry(kind).or_default();
            if group.is_empty() {
                kinds.push(kind);
            }
            group.push(thing);
        }
        let mut placed = Self::default();
        for kind in kinds {
            placed.add(meshes, kind, &by_kind[&kind], true);
        }
        placed.add(meshes, (room.shape, Detail::Detailed), &[room], false);
        placed
    }

    fn add(
        &mut self,
        meshes: &Meshes,
        (shape, detail): (Shape, Detail),
        things: &[&Thing],
        has_shadow: bool,
    ) {
        let first = (self.numbers.len() / THING_NUMBERS) as u32;
        self.groups.push(Group {
            shape,
            detail,
            first,
            balls: things.iter().map(|thing| meshes.ball(thing)).collect(),
            has_shadow,
        });
        for (thing, number) in things.iter().zip(0..) {
            self.numbers.extend(thing_numbers(thing));
            if thing.outline.is_some() {
                self.outlined.push(((shape, detail), first + number));
            }
        }
    }
}

impl Group {
    pub const fn kind(&self) -> (Shape, Detail) {
        (self.shape, self.detail)
    }

    /// The things in `sight`, as ranges of neighbours in the list.
    pub fn seen(&self, sight: &Sight) -> Vec<Range<u32>> {
        let mut ranges: Vec<Range<u32>> = vec![];
        for (ball, number) in self.balls.iter().zip(self.first..) {
            if !sight.reaches(ball) {
                continue;
            }
            match ranges.last_mut() {
                Some(range) if range.end == number => range.end += 1,
                _ => ranges.push(number..number + 1),
            }
        }
        ranges
    }
}

fn largest_scale(place: Mat4) -> f32 {
    [place.x_axis, place.y_axis, place.z_axis]
        .map(|axis| axis.truncate().length())
        .into_iter()
        .fold(0.0, f32::max)
}

fn thing_numbers(thing: &Thing) -> [f32; THING_NUMBERS] {
    let rows = thing.place.transpose();
    let outline = thing
        .outline
        .map_or([0.0; 4], |colour| [colour.x, colour.y, colour.z, 1.0]);
    let glow = [thing.glow.x, thing.glow.y, thing.glow.z, 0.0];
    let rows = [rows.x_axis, rows.y_axis, rows.z_axis].map(|row| row.to_array());
    let parts = [rows[0], rows[1], rows[2], glow, outline];
    std::array::from_fn(|number| parts[number / 4][number % 4])
}

#[cfg(test)]
#[path = "../../tests/gpu/meshes.rs"]
mod tests;
