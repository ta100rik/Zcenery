//! One view's own picture: where it is drawn before it goes to the window.

use super::meshes::{Group, THING_NUMBERS};
use super::pipelines::Layouts;
use crate::frame::Frame;
use crate::wgpu;

/// Amounts of light, far brighter than a screen can show.
pub(super) const LIGHT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
pub(super) const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// Samples per pixel, for smooth edges.
pub(super) const SAMPLES: u32 = 4;

pub(super) struct Picture {
    pub canvas: Canvas,
    /// The things in it, one after the other.
    pub things: wgpu::Buffer,
    /// What it shows now; the same frame isn't drawn twice.
    pub shown: Option<Frame>,
    /// The things as they were when the shadows were drawn.
    pub groups: Vec<Group>,
}

/// The surfaces a picture is drawn on, all made for one size.
pub(super) struct Canvas {
    pub size: [u32; 2],
    pub samples: wgpu::TextureView,
    pub depth: wgpu::TextureView,
    pub light: wgpu::TextureView,
    pub beams: wgpu::TextureView,
    /// Lets the beams see the depths, and the window see the picture.
    pub depths: wgpu::BindGroup,
    pub show: wgpu::BindGroup,
}

impl Picture {
    pub fn new(device: &wgpu::Device, layouts: &Layouts, size: [u32; 2]) -> Self {
        Self {
            canvas: Canvas::new(device, layouts, size),
            things: things_buffer(device, 256),
            shown: None,
            groups: vec![],
        }
    }

    /// Makes room for this many numbers about its things.
    pub fn make_room(&mut self, device: &wgpu::Device, numbers: usize) {
        let needed = (numbers * size_of::<f32>()) as u64;
        if self.things.size() < needed {
            self.things = things_buffer(device, numbers / THING_NUMBERS * 2);
        }
    }
}

fn things_buffer(device: &wgpu::Device, things: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("stage things"),
        size: (things * THING_NUMBERS * size_of::<f32>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

impl Canvas {
    fn new(device: &wgpu::Device, layouts: &Layouts, size: [u32; 2]) -> Self {
        let surface = |[width, height]: [u32; 2], format, samples| {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("stage picture"),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: samples,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            texture.create_view(&wgpu::TextureViewDescriptor::default())
        };
        let depth = surface(size, DEPTH, SAMPLES);
        let light = surface(size, LIGHT, 1);
        let beams = surface(size.map(|side| side.div_ceil(2)), LIGHT, 1);
        let depths = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("stage depths"),
            layout: &layouts.depths,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&depth),
            }],
        });
        let show = show_binding(device, layouts, &light, &beams);
        Self {
            size,
            samples: surface(size, LIGHT, SAMPLES),
            depth,
            light,
            beams,
            depths,
            show,
        }
    }
}

fn show_binding(
    device: &wgpu::Device,
    layouts: &Layouts,
    light: &wgpu::TextureView,
    beams: &wgpu::TextureView,
) -> wgpu::BindGroup {
    let smooth = device.create_sampler(&wgpu::SamplerDescriptor {
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("stage show"),
        layout: &layouts.show,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(light),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(beams),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(&smooth),
            },
        ],
    })
}
