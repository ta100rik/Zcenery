//! The drawing steps, compiled for this graphics card.

use super::meshes::THING_NUMBERS;
use super::{picture, shadows};
use crate::shapes::CORNER_NUMBERS;
use crate::wgpu;

const NUMBER: u64 = size_of::<f32>() as u64;

/// The shaders' texts; the steps on the stage share the view, the lamps and the shadows.
const THINGS: &str = concat!(
    include_str!("../shaders/common.wgsl"),
    include_str!("../shaders/things.wgsl")
);
const BEAMS: &str = concat!(
    include_str!("../shaders/common.wgsl"),
    include_str!("../shaders/beams.wgsl")
);
const SHADOW: &str = include_str!("../shaders/shadow.wgsl");
const SHOW: &str = include_str!("../shaders/show.wgsl");

/// How the shaders find their data.
pub(super) struct Layouts {
    /// The view, the lamps, the shadows and the materials.
    pub stage: wgpu::BindGroupLayout,
    /// How far away the picture is at each pixel, for the beams.
    pub depths: wgpu::BindGroupLayout,
    pub shadow_lamp: wgpu::BindGroupLayout,
    pub show: wgpu::BindGroupLayout,
}

pub(super) struct Pipelines {
    pub things: wgpu::RenderPipeline,
    pub outlines: wgpu::RenderPipeline,
    pub shadow: wgpu::RenderPipeline,
    pub beams: wgpu::RenderPipeline,
    pub glare: wgpu::RenderPipeline,
    pub show: wgpu::RenderPipeline,
}

impl Layouts {
    pub fn new(device: &wgpu::Device) -> Self {
        use wgpu::{SamplerBindingType, ShaderStages, TextureSampleType, TextureViewDimension};
        let make = |label, entries: &[(ShaderStages, wgpu::BindingType)]| {
            let entries: Vec<wgpu::BindGroupLayoutEntry> = entries
                .iter()
                .zip(0..)
                .map(|((visibility, ty), binding)| wgpu::BindGroupLayoutEntry {
                    binding,
                    visibility: *visibility,
                    ty: *ty,
                    count: None,
                })
                .collect();
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some(label),
                entries: &entries,
            })
        };
        let picture = |dimension, sample_type, multisampled| wgpu::BindingType::Texture {
            sample_type,
            view_dimension: dimension,
            multisampled,
        };
        let colours = TextureSampleType::Float { filterable: true };
        let (flat, stack) = (TextureViewDimension::D2, TextureViewDimension::D2Array);
        let numbers = |has_dynamic_offset| wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset,
            min_binding_size: None,
        };
        let sampler = |kind| wgpu::BindingType::Sampler(kind);
        let (pixels, both) = (ShaderStages::FRAGMENT, ShaderStages::VERTEX_FRAGMENT);
        Self {
            stage: make(
                "stage",
                &[
                    (both, numbers(false)),
                    (both, numbers(false)),
                    (pixels, picture(stack, TextureSampleType::Depth, false)),
                    (pixels, sampler(SamplerBindingType::Comparison)),
                    (pixels, numbers(false)),
                    (pixels, picture(stack, colours, false)),
                    (pixels, picture(stack, colours, false)),
                    (pixels, picture(flat, colours, false)),
                    (pixels, picture(flat, colours, false)),
                    (pixels, sampler(SamplerBindingType::Filtering)),
                ],
            ),
            depths: make(
                "stage depths",
                &[(both, picture(flat, TextureSampleType::Depth, true))],
            ),
            shadow_lamp: make(
                "stage shadow lamp",
                &[(ShaderStages::VERTEX, numbers(true))],
            ),
            show: make(
                "stage show",
                &[
                    (pixels, picture(flat, colours, false)),
                    (pixels, picture(flat, colours, false)),
                    (pixels, sampler(SamplerBindingType::Filtering)),
                ],
            ),
        }
    }
}

/// One drawing step, before it is compiled.
struct Step<'a> {
    shader: &'a wgpu::ShaderModule,
    layouts: &'a [&'a wgpu::BindGroupLayout],
    corner: &'static str,
    pixel: Option<(&'static str, wgpu::ColorTargetState)>,
    has_things: bool,
    cull: Option<wgpu::Face>,
    depth: Option<wgpu::DepthStencilState>,
    samples: u32,
}

impl Step<'_> {
    fn compile(self, device: &wgpu::Device) -> wgpu::RenderPipeline {
        const CORNER: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![
            0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32, 4 => Float32
        ];
        const THING: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![
            5 => Float32x4, 6 => Float32x4, 7 => Float32x4, 8 => Float32x4, 9 => Float32x4
        ];
        let buffers = [
            Some(wgpu::VertexBufferLayout {
                array_stride: CORNER_NUMBERS as u64 * NUMBER,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &CORNER,
            }),
            Some(wgpu::VertexBufferLayout {
                array_stride: THING_NUMBERS as u64 * NUMBER,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &THING,
            }),
        ];
        let layouts: Vec<_> = self.layouts.iter().copied().map(Some).collect();
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(self.corner),
            bind_group_layouts: &layouts,
            immediate_size: 0,
        });
        let targets = self.pixel.clone().map(|(_, target)| [Some(target)]);
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(self.corner),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: self.shader,
                entry_point: Some(self.corner),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: if self.has_things { &buffers } else { &[] },
            },
            primitive: wgpu::PrimitiveState {
                cull_mode: self.cull,
                ..Default::default()
            },
            depth_stencil: self.depth,
            multisample: wgpu::MultisampleState {
                count: self.samples,
                ..Default::default()
            },
            fragment: self
                .pixel
                .as_ref()
                .zip(targets.as_ref())
                .map(|((entry, _), targets)| wgpu::FragmentState {
                    module: self.shader,
                    entry_point: Some(entry),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    targets,
                }),
            multiview_mask: None,
            cache: None,
        })
    }
}

impl Pipelines {
    pub fn new(device: &wgpu::Device, layouts: &Layouts, window: wgpu::TextureFormat) -> Self {
        let shader = |label, text: &'static str| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(text.into()),
            })
        };
        let things = shader("stage things", THINGS);
        let beams = shader("stage beams", BEAMS);
        let shadow = shader("stage shadow", SHADOW);
        let show = shader("stage show", SHOW);
        let light = |blend| wgpu::ColorTargetState {
            format: picture::LIGHT,
            blend,
            write_mask: wgpu::ColorWrites::ALL,
        };
        let (stage_only, stage_and_depths) = ([&layouts.stage], [&layouts.stage, &layouts.depths]);
        let on_stage = |corner, pixel, cull| Step {
            shader: &things,
            layouts: &stage_only,
            corner,
            pixel: Some((pixel, light(None))),
            has_things: true,
            cull,
            depth: Some(nearest_wins()),
            samples: picture::SAMPLES,
        };
        let in_the_air = |corner, pixel, cull| Step {
            shader: &beams,
            layouts: &stage_and_depths,
            corner,
            pixel: Some((pixel, light(Some(adds_up())))),
            has_things: false,
            cull,
            depth: None,
            samples: 1,
        };
        let shadow_step = Step {
            shader: &shadow,
            layouts: &[&layouts.shadow_lamp],
            corner: "shadow_corner",
            pixel: None,
            has_things: true,
            cull: None,
            depth: Some(shadow_depth()),
            samples: 1,
        };
        let show_step = Step {
            shader: &show,
            layouts: &[&layouts.show],
            corner: "show_corner",
            pixel: Some((
                if window.is_srgb() {
                    "show_colour_linear"
                } else {
                    "show_colour"
                },
                window.into(),
            )),
            has_things: false,
            cull: None,
            depth: None,
            samples: 1,
        };
        let front = Some(wgpu::Face::Front);
        Self {
            things: on_stage("thing_corner", "thing_colour", None).compile(device),
            outlines: on_stage("outline_corner", "outline_colour", front).compile(device),
            shadow: shadow_step.compile(device),
            beams: in_the_air("beam_corner", "beam_colour", front).compile(device),
            glare: in_the_air("glare_corner", "glare_colour", None).compile(device),
            show: show_step.compile(device),
        }
    }
}

/// The nearest thing covers the others; near things have the largest depth.
fn nearest_wins() -> wgpu::DepthStencilState {
    wgpu::DepthStencilState {
        format: picture::DEPTH,
        depth_write_enabled: Some(true),
        depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
        stencil: wgpu::StencilState::default(),
        bias: wgpu::DepthBiasState::default(),
    }
}

/// Shadow pictures are pushed back a little, so a surface doesn't shade itself.
fn shadow_depth() -> wgpu::DepthStencilState {
    wgpu::DepthStencilState {
        format: shadows::FORMAT,
        depth_write_enabled: Some(true),
        depth_compare: Some(wgpu::CompareFunction::Less),
        stencil: wgpu::StencilState::default(),
        bias: wgpu::DepthBiasState {
            constant: 2,
            slope_scale: 1.5,
            clamp: 0.0,
        },
    }
}

/// Light on light gets brighter.
fn adds_up() -> wgpu::BlendState {
    let add = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    };
    wgpu::BlendState {
        color: add,
        alpha: add,
    }
}

#[cfg(test)]
#[path = "../../tests/gpu/pipelines.rs"]
mod tests;
