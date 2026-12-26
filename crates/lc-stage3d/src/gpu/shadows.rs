//! The shadow pictures: for each of the brightest lamps, how far away the first thing is.

use glam::{Mat4, Vec3};

use super::meshes::{Ball, Meshes, Placed};
use crate::frame::Lamp;
use crate::quality::Effort;
use crate::wgpu;

pub(super) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// Metres from the lamp that a shadow picture covers; the same as in common.wgsl. Closer by is
/// the lamp's own housing.
const NEAREST: f32 = 0.45;
const FURTHEST: f32 = 60.0;

/// Shader numbers of different lamps have to be this far apart.
const STRIDE: u64 = 256;

pub(super) struct Shadows {
    pub pictures: wgpu::TextureView,
    layers: Vec<wgpu::TextureView>,
    lamps: wgpu::Buffer,
    binding: wgpu::BindGroup,
    /// What each layer shows now: a layer is only drawn again when that changes.
    drawn: Vec<Option<Mat4>>,
}

impl Shadows {
    pub fn new(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, effort: &Effort) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("stage shadows"),
            size: wgpu::Extent3d {
                width: effort.shadow_pixels,
                height: effort.shadow_pixels,
                depth_or_array_layers: effort.shadows,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let layer = |number| {
            texture.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2),
                base_array_layer: number,
                array_layer_count: Some(1),
                ..Default::default()
            })
        };
        let lamps = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("stage shadow lamps"),
            size: STRIDE * u64::from(effort.shadows),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let binding = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("stage shadow lamp"),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &lamps,
                    offset: 0,
                    size: wgpu::BufferSize::new(size_of::<Mat4>() as u64),
                }),
            }],
        });
        Self {
            pictures: texture.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2Array),
                ..Default::default()
            }),
            layers: (0..effort.shadows).map(layer).collect(),
            lamps,
            binding,
            drawn: vec![None; effort.shadows as usize],
        }
    }

    /// Makes all pictures be drawn again: something on the stage moved.
    pub fn forget(&mut self) {
        self.drawn.fill(None);
    }

    /// Draws the pictures that are out of date.
    pub fn draw(&mut self, drawing: &mut ShadowDrawing<'_>, lamps: &[Mat4]) {
        for (number, lamp) in lamps.iter().enumerate() {
            if self.drawn[number] == Some(*lamp) {
                continue;
            }
            self.drawn[number] = Some(*lamp);
            let offset = STRIDE * number as u64;
            let numbers = lamp.to_cols_array();
            drawing
                .queue
                .write_buffer(&self.lamps, offset, bytemuck::cast_slice(&numbers));
            self.draw_layer(drawing, number, lamp);
        }
    }

    fn draw_layer(&self, drawing: &mut ShadowDrawing<'_>, number: usize, lamp: &Mat4) {
        let mut pass = drawing
            .encoder
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("stage shadow"),
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.layers[number],
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
        pass.set_pipeline(drawing.pipeline);
        pass.set_bind_group(0, &self.binding, &[(STRIDE * number as u64) as u32]);
        pass.set_vertex_buffer(1, drawing.things.slice(..));
        let sight = Sight::new(lamp);
        for group in drawing
            .placed
            .groups
            .iter()
            .filter(|group| group.has_shadow)
        {
            for range in group.ranges(|ball| sight.reaches(ball)) {
                drawing.meshes.draw(&mut pass, group.shape, range);
            }
        }
    }
}

/// What it takes to draw shadow pictures.
pub(super) struct ShadowDrawing<'a> {
    pub queue: &'a wgpu::Queue,
    pub encoder: &'a mut wgpu::CommandEncoder,
    pub pipeline: &'a wgpu::RenderPipeline,
    pub meshes: &'a Meshes,
    pub placed: &'a Placed,
    pub things: &'a wgpu::Buffer,
}

/// The stage as a lamp sees it, a little wider than its beam.
pub(super) fn seen_from(lamp: &Lamp) -> Mat4 {
    // The same as `metre` in common.wgsl.
    let spread = lamp.half_angle.tan().max(0.005) * 1.1 + 0.04;
    let lens =
        glam::camera::rh::proj::directx::perspective(2.0 * spread.atan(), 1.0, NEAREST, FURTHEST);
    let up = if lamp.aim.y.abs() > 0.9 {
        Vec3::X
    } else {
        Vec3::Y
    };
    lens * glam::camera::rh::view::look_to_mat4(lamp.at, lamp.aim, up)
}

/// The five sides of what a lamp sees; behind its far side nothing matters.
struct Sight {
    /// Each side as its direction inwards and its distance.
    sides: [(Vec3, f32); 5],
}

impl Sight {
    fn new(lamp: &Mat4) -> Self {
        let rows = lamp.transpose();
        let sides = [
            rows.w_axis + rows.x_axis,
            rows.w_axis - rows.x_axis,
            rows.w_axis + rows.y_axis,
            rows.w_axis - rows.y_axis,
            rows.z_axis,
        ];
        Self {
            sides: sides.map(|side| {
                let length = side.truncate().length();
                (side.truncate() / length, side.w / length)
            }),
        }
    }

    fn reaches(&self, ball: &Ball) -> bool {
        self.sides
            .iter()
            .all(|(inwards, distance)| inwards.dot(ball.middle) + distance > -ball.radius)
    }
}

#[cfg(test)]
#[path = "../../tests/gpu/shadows.rs"]
mod tests;
