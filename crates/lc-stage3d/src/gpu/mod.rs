//! Draws the stage on the graphics card, in four steps: the shadow pictures, the room and the
//! things in it, the beams in the haze, and the result into egui's window.

mod lights;
mod meshes;
mod picture;
mod pipelines;
mod shadows;
mod sight;
mod textures;

use std::collections::HashMap;

use glam::{Mat4, Vec3};

use self::lights::{LAMP_NUMBERS, Lights, MAX_LAMPS, VIEW_NUMBERS};
use self::meshes::{Eye, Meshes, Placed};
use self::picture::Picture;
use self::pipelines::{Layouts, Pipelines};
use self::shadows::{ShadowDrawing, Shadows};
use self::sight::Sight;
use self::textures::Textures;
use crate::frame::{Shape, Thing};
use crate::quality::{Effort, Quality};
use crate::{Frame, Made, materials, wgpu};

/// Corners of a beam's cone in beams.wgsl: a wall and two ends of 24 sides.
const BEAM_CORNERS: u32 = 24 * 6 * 2;
const GLARE_CORNERS: u32 = 6;

/// Everything on the graphics card that pictures of the stage are made with.
pub(crate) struct Studio {
    device: wgpu::Device,
    queue: wgpu::Queue,
    quality: Quality,
    layouts: Layouts,
    pipelines: Pipelines,
    meshes: Meshes,
    stage: StageData,
    shadows: Shadows,
    /// Which view the shadows were drawn for last.
    shadows_of: Option<u64>,
    pictures: HashMap<u64, Picture>,
    has_drawn: bool,
}

impl Studio {
    /// None when a model or a texture can't be read.
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        window: wgpu::TextureFormat,
        quality: Quality,
    ) -> Option<Self> {
        let layouts = Layouts::new(device);
        let shadows = Shadows::new(device, &layouts.shadow_lamp, &quality.effort());
        let sources = Sources::load(device, queue)?;
        Some(Self {
            pipelines: Pipelines::new(device, &layouts, window),
            meshes: Meshes::load(device)?,
            stage: StageData::new(device, &layouts.stage, sources, &shadows),
            device: device.clone(),
            queue: queue.clone(),
            quality,
            layouts,
            shadows,
            shadows_of: None,
            pictures: HashMap::new(),
            has_drawn: false,
        })
    }

    pub const fn quality(&self) -> Quality {
        self.quality
    }

    pub fn set_quality(&mut self, quality: Quality) {
        self.quality = quality;
        self.shadows = Shadows::new(&self.device, &self.layouts.shadow_lamp, &quality.effort());
        self.shadows_of = None;
        self.stage
            .bind(&self.device, &self.layouts.stage, &self.shadows);
        self.pictures.clear();
    }

    /// Whether a picture was drawn since this was asked before.
    pub const fn has_drawn_since_last_asked(&mut self) -> bool {
        std::mem::replace(&mut self.has_drawn, false)
    }

    /// Draws `frame` as the picture of `view`, `size` pixels of the window large. A frame that
    /// is already there isn't drawn again.
    pub fn draw(&mut self, view: u64, frame: &Frame, size: [f32; 2]) {
        let effort = self.quality.effort();
        let size = size.map(|side| (side * effort.scale).round().max(1.0) as u32);
        let mut picture = self
            .pictures
            .remove(&view)
            .filter(|picture| picture.canvas.size == size)
            .unwrap_or_else(|| Picture::new(&self.device, &self.layouts, size));
        if picture.shown.as_ref() != Some(frame) {
            self.draw_picture(view, &mut picture, frame, &effort);
            picture.shown = Some(frame.clone());
            self.has_drawn = true;
        }
        self.pictures.insert(view, picture);
    }

    fn draw_picture(&mut self, view: u64, picture: &mut Picture, frame: &Frame, effort: &Effort) {
        let lights = Lights::new(frame);
        let lamps = lights.shadows(effort);
        let room = room(frame);
        self.meshes.keep_only_used(&self.device, &frame.things);
        self.meshes
            .keep_only_used(&self.device, std::slice::from_ref(&room));
        let pixels = picture.canvas.size.map(|side| side as f32);
        let eye = Eye {
            place: frame.camera.eye,
            pixels_at_one_metre: pixels[1] / frame.camera.height_at_one_metre,
            detailed_from: effort.detailed_from,
        };
        let placed = Placed::new(&self.meshes, &frame.things, &room, &eye);
        if self.shadows_of != Some(view) || !is_standing_still(picture, frame) {
            self.shadows.forget();
            self.shadows_of = Some(view);
        }
        picture.make_room(&self.device, placed.numbers.len());
        self.queue
            .write_buffer(&picture.things, 0, bytemuck::cast_slice(&placed.numbers));
        let numbers = lights::view_numbers(frame, &lights, effort, pixels);
        self.stage
            .write(&self.queue, &numbers, &lights.numbers(&lamps));

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let mut drawing = ShadowDrawing {
            queue: &self.queue,
            encoder: &mut encoder,
            pipeline: &self.pipelines.shadow,
            meshes: &self.meshes,
            placed: &placed,
            things: &picture.things,
        };
        self.shadows.draw(&mut drawing, &lamps);
        let sight = Sight::of_camera(&lights::to_screen(&frame.camera, pixels));
        self.draw_things(&mut encoder, picture, &placed, &sight);
        self.draw_beams(&mut encoder, picture, lights.lamps.len() as u32);
        // On its own, so another view can use the same memory after it.
        self.queue.submit([encoder.finish()]);
    }

    /// Draws the things that are in `sight`.
    fn draw_things(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        picture: &Picture,
        placed: &Placed,
        sight: &Sight,
    ) {
        let canvas = &picture.canvas;
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("stage things"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &canvas.samples,
                depth_slice: None,
                resolve_target: Some(&canvas.light),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(BACKGROUND),
                    store: wgpu::StoreOp::Discard,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &canvas.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(0.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_bind_group(0, &self.stage.binding, &[]);
        pass.set_vertex_buffer(1, picture.things.slice(..));
        pass.set_pipeline(&self.pipelines.things);
        for group in &placed.groups {
            for range in group.seen(sight) {
                self.meshes.draw(&mut pass, group.kind(), range);
            }
        }
        pass.set_pipeline(&self.pipelines.outlines);
        for (kind, thing) in &placed.outlined {
            self.meshes.draw(&mut pass, *kind, *thing..*thing + 1);
        }
    }

    fn draw_beams(&self, encoder: &mut wgpu::CommandEncoder, picture: &Picture, lamps: u32) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("stage beams"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &picture.canvas.beams,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_bind_group(0, &self.stage.binding, &[]);
        pass.set_bind_group(1, &picture.canvas.depths, &[]);
        // The first lamp is the venue's own light, which has no beam.
        pass.set_pipeline(&self.pipelines.beams);
        pass.draw(0..BEAM_CORNERS, 1..lamps);
        pass.set_pipeline(&self.pipelines.glare);
        pass.draw(0..GLARE_CORNERS, 1..lamps);
    }

    /// Paints the picture of `view` in egui's window.
    pub fn show(&self, view: u64, pass: &mut wgpu::RenderPass<'static>) {
        if let Some(picture) = self.pictures.get(&view) {
            pass.set_pipeline(&self.pipelines.show);
            pass.set_bind_group(0, &picture.canvas.show, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

/// Around the room: nearly black, a little blue.
const BACKGROUND: wgpu::Color = wgpu::Color {
    r: 0.0012,
    g: 0.0016,
    b: 0.003,
    a: 1.0,
};

fn room(frame: &Frame) -> Thing {
    let room = &frame.room;
    Thing {
        shape: Shape::Made(Made::room([room.width, room.height, room.depth])),
        place: Mat4::IDENTITY,
        glow: Vec3::ZERO,
        outline: None,
    }
}

/// Whether everything that throws a shadow is where it was in this picture before.
fn is_standing_still(picture: &Picture, frame: &Frame) -> bool {
    let Some(shown) = &picture.shown else {
        return false;
    };
    shown.things.len() == frame.things.len()
        && shown
            .things
            .iter()
            .zip(&frame.things)
            .all(|(before, now)| before.shape == now.shape && before.place == now.place)
}

/// What is read from files, once.
struct Sources {
    textures: Textures,
    surfaces: wgpu::Buffer,
}

impl Sources {
    fn load(device: &wgpu::Device, queue: &wgpu::Queue) -> Option<Self> {
        use wgpu::util::DeviceExt;
        let surfaces = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("stage materials"),
            contents: bytemuck::cast_slice(&materials::numbers()),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        Some(Self {
            textures: Textures::load(device, queue)?,
            surfaces,
        })
    }
}

/// The view, the lamps and the materials, bound together for the shaders.
struct StageData {
    view: wgpu::Buffer,
    lamps: wgpu::Buffer,
    sources: Sources,
    binding: wgpu::BindGroup,
}

impl StageData {
    fn new(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        sources: Sources,
        shadows: &Shadows,
    ) -> Self {
        let numbers = |label, count: usize| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: (count * size_of::<f32>()) as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let view = numbers("stage view", VIEW_NUMBERS);
        let lamps = numbers("stage lamps", MAX_LAMPS * LAMP_NUMBERS);
        let binding = stage_binding(device, layout, [&view, &lamps], &sources, shadows);
        Self {
            view,
            lamps,
            sources,
            binding,
        }
    }

    /// Binds other shadow pictures.
    fn bind(&mut self, device: &wgpu::Device, layout: &wgpu::BindGroupLayout, shadows: &Shadows) {
        let numbers = [&self.view, &self.lamps];
        self.binding = stage_binding(device, layout, numbers, &self.sources, shadows);
    }

    fn write(&self, queue: &wgpu::Queue, view: &[f32], lamps: &[f32]) {
        queue.write_buffer(&self.view, 0, bytemuck::cast_slice(view));
        queue.write_buffer(&self.lamps, 0, bytemuck::cast_slice(lamps));
    }
}

fn stage_binding(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    [view, lamps]: [&wgpu::Buffer; 2],
    sources: &Sources,
    shadows: &Shadows,
) -> wgpu::BindGroup {
    let in_shadow = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("stage shadows"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        compare: Some(wgpu::CompareFunction::LessEqual),
        ..Default::default()
    });
    let repeating = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("stage materials"),
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        anisotropy_clamp: 8,
        ..Default::default()
    });
    let textures = &sources.textures;
    let picture = wgpu::BindingResource::TextureView;
    let resources = [
        view.as_entire_binding(),
        lamps.as_entire_binding(),
        picture(&shadows.pictures),
        wgpu::BindingResource::Sampler(&in_shadow),
        sources.surfaces.as_entire_binding(),
        picture(&textures.colours),
        picture(&textures.bumps),
        picture(&textures.people_colours),
        picture(&textures.people_bumps),
        wgpu::BindingResource::Sampler(&repeating),
    ];
    let entries: Vec<wgpu::BindGroupEntry<'_>> = resources
        .into_iter()
        .zip(0..)
        .map(|(resource, binding)| wgpu::BindGroupEntry { binding, resource })
        .collect();
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("stage"),
        layout,
        entries: &entries,
    })
}
