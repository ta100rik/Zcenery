//! Models on the graphics card, and which of them a picture shows where.

use std::collections::HashMap;
use std::ops::Range;

use glam::{Mat4, Vec3};
use wgpu::util::DeviceExt;

use crate::frame::{Shape, Thing};
use crate::library;
use crate::shapes::Mesh;
use crate::wgpu;

/// A shape on the graphics card.
struct Stored {
    corners: wgpu::Buffer,
    triangles: wgpu::Buffer,
    count: u32,
    radius: f32,
}

/// Every shape that has been drawn so far.
pub(super) struct Meshes {
    stored: HashMap<Shape, Stored>,
}

impl Meshes {
    /// Loads the model files; None when one misses a model.
    pub fn load(device: &wgpu::Device) -> Option<Self> {
        let stored = library::read_all()?
            .into_iter()
            .map(|(model, mesh)| (Shape::Model(model), Stored::new(device, &mesh)))
            .collect();
        Some(Self { stored })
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
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, shape: Shape, places: Range<u32>) {
        let Some(stored) = self.stored.get(&shape) else {
            return;
        };
        pass.set_vertex_buffer(0, stored.corners.slice(..));
        pass.set_index_buffer(stored.triangles.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..stored.count, 0, places);
    }

    fn radius(&self, shape: Shape) -> f32 {
        self.stored.get(&shape).map_or(0.0, |stored| stored.radius)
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
    pub outlined: Vec<(Shape, u32)>,
}

/// Things of one shape: where they are in the list, and a ball around each.
#[derive(PartialEq)]
pub(super) struct Group {
    pub shape: Shape,
    pub first: u32,
    pub balls: Vec<Ball>,
    /// Whether it blocks light: the room itself doesn't.
    pub has_shadow: bool,
}

/// A ball that a thing fits in, to skip what a lamp can't reach.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Ball {
    pub middle: Vec3,
    pub radius: f32,
}

impl Placed {
    pub fn new(meshes: &Meshes, things: &[Thing], room: &Thing) -> Self {
        let mut placed = Self::default();
        placed.add(meshes, room.shape, &[room], false);
        let mut shapes: Vec<Shape> = vec![];
        let mut by_shape: HashMap<Shape, Vec<&Thing>> = HashMap::new();
        for thing in things {
            let group = by_shape.entry(thing.shape).or_default();
            if group.is_empty() {
                shapes.push(thing.shape);
            }
            group.push(thing);
        }
        for shape in shapes {
            placed.add(meshes, shape, &by_shape[&shape], true);
        }
        placed
    }

    fn add(&mut self, meshes: &Meshes, shape: Shape, things: &[&Thing], has_shadow: bool) {
        let radius = meshes.radius(shape);
        let first = (self.numbers.len() / THING_NUMBERS) as u32;
        self.groups.push(Group {
            shape,
            first,
            balls: things
                .iter()
                .map(|thing| Ball {
                    middle: thing.place.w_axis.truncate(),
                    radius: radius * largest_scale(thing.place),
                })
                .collect(),
            has_shadow,
        });
        for (thing, number) in things.iter().zip(0..) {
            self.numbers.extend(thing_numbers(thing));
            if thing.outline.is_some() {
                self.outlined.push((shape, first + number));
            }
        }
    }
}

impl Group {
    pub fn all(&self) -> Range<u32> {
        self.first..self.first + self.balls.len() as u32
    }

    /// The things that `is_wanted`, as ranges of neighbours in the list.
    pub fn ranges(&self, is_wanted: impl Fn(&Ball) -> bool) -> Vec<Range<u32>> {
        let mut ranges: Vec<Range<u32>> = vec![];
        for (ball, number) in self.balls.iter().zip(self.first..) {
            if !is_wanted(ball) {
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
