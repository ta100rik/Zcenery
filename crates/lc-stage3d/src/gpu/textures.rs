//! Puts the material pictures on the graphics card, with smaller copies for things far away.

use image::{ImageFormat, RgbaImage, imageops};

use crate::materials::{PEOPLE_BUMPS, PEOPLE_COLOUR, TEXTURES, TextureFiles};
use crate::wgpu;

const SIZE: u32 = 512;

/// The pictures every material is drawn with.
pub(super) struct Textures {
    pub colours: wgpu::TextureView,
    pub bumps: wgpu::TextureView,
    pub people_colours: wgpu::TextureView,
    pub people_bumps: wgpu::TextureView,
}

impl Textures {
    /// None when a picture can't be read.
    pub fn load(device: &wgpu::Device, queue: &wgpu::Queue) -> Option<Self> {
        let white = RgbaImage::from_pixel(SIZE, SIZE, image::Rgba([255; 4]));
        // Straight up, and fully rough: the material's own roughness counts.
        let smooth = RgbaImage::from_pixel(SIZE, SIZE, image::Rgba([128, 128, 255, 255]));
        let mut colours = vec![white.clone()];
        let mut bumps = vec![smooth];
        for files in &TEXTURES {
            colours.push(match files.colour {
                Some(file) => repeated(&read(file)?),
                None => white.clone(),
            });
            bumps.push(bumps_and_roughness(files)?);
        }
        let upload = |pictures: Vec<RgbaImage>, is_colour| {
            Upload { device, queue }.pictures(pictures, is_colour)
        };
        Some(Self {
            colours: upload(colours, true)?,
            bumps: upload(bumps, false)?,
            people_colours: single(&upload(vec![read(PEOPLE_COLOUR)?], true)?),
            people_bumps: single(&upload(vec![read(PEOPLE_BUMPS)?], false)?),
        })
    }
}

fn read(file: &[u8]) -> Option<RgbaImage> {
    let picture = image::load_from_memory_with_format(file, ImageFormat::WebP).ok()?;
    Some(picture.into_rgba8())
}

/// All pictures in a stack have one size: a smaller one is repeated to fill it.
fn repeated(picture: &RgbaImage) -> RgbaImage {
    RgbaImage::from_fn(SIZE, SIZE, |x, y| {
        *picture.get_pixel(x % picture.width(), y % picture.height())
    })
}

/// One picture with the bumps in its colours and the roughness in its alpha.
fn bumps_and_roughness(files: &TextureFiles) -> Option<RgbaImage> {
    let mut bumps = repeated(&read(files.bumps)?);
    let roughness = repeated(&read(files.roughness)?);
    for (pixel, rough) in bumps.pixels_mut().zip(roughness.pixels()) {
        pixel[3] = rough[0];
    }
    Some(bumps)
}

/// The same picture as a texture on its own instead of a stack of one.
fn single(stack: &wgpu::TextureView) -> wgpu::TextureView {
    stack.texture().create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2),
        ..Default::default()
    })
}

struct Upload<'a> {
    device: &'a wgpu::Device,
    queue: &'a wgpu::Queue,
}

impl Upload<'_> {
    /// A stack of pictures of the same size, each with its smaller copies.
    fn pictures(&self, pictures: Vec<RgbaImage>, is_colour: bool) -> Option<wgpu::TextureView> {
        let (width, height) = pictures.first()?.dimensions();
        let copies = width.min(height).ilog2() + 1;
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("stage materials"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: pictures.len() as u32,
            },
            mip_level_count: copies,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: if is_colour {
                wgpu::TextureFormat::Rgba8UnormSrgb
            } else {
                wgpu::TextureFormat::Rgba8Unorm
            },
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for (layer, mut picture) in pictures.into_iter().enumerate() {
            for copy in 0..copies {
                if copy > 0 {
                    let (width, height) = picture.dimensions();
                    picture = imageops::thumbnail(&picture, width / 2, height / 2);
                }
                self.write(&texture, &picture, layer as u32, copy);
            }
        }
        Some(texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        }))
    }

    fn write(&self, texture: &wgpu::Texture, picture: &RgbaImage, layer: u32, copy: u32) {
        let (width, height) = picture.dimensions();
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: copy,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: 0,
                    z: layer,
                },
                aspect: wgpu::TextureAspect::All,
            },
            picture.as_raw(),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
    }
}
