//! Reads the model files (.glb, the binary form of glTF), as far as our own models use it: named
//! nodes with triangles, and numbers stored in full or in fewer bits (`KHR_mesh_quantization`).

use std::collections::HashMap;

use glam::{Mat4, Quat, Vec2, Vec3};
use serde::Deserialize;

use crate::materials::Material;
use crate::shapes::{Corner, Mesh};

#[derive(Deserialize)]
struct Document {
    nodes: Vec<Node>,
    meshes: Vec<MeshParts>,
    materials: Vec<Named>,
    accessors: Vec<Accessor>,
    #[serde(rename = "bufferViews")]
    views: Vec<View>,
}

#[derive(Deserialize)]
struct Named {
    name: String,
}

#[derive(Deserialize)]
struct Node {
    #[serde(default)]
    name: String,
    mesh: Option<usize>,
    #[serde(default)]
    translation: [f32; 3],
    #[serde(default = "no_turn")]
    rotation: [f32; 4],
    #[serde(default = "same_size")]
    scale: [f32; 3],
}

const fn no_turn() -> [f32; 4] {
    [0.0, 0.0, 0.0, 1.0]
}

const fn same_size() -> [f32; 3] {
    [1.0; 3]
}

#[derive(Deserialize)]
struct MeshParts {
    primitives: Vec<Part>,
}

/// The triangles of one material.
#[derive(Deserialize)]
struct Part {
    attributes: HashMap<String, usize>,
    indices: usize,
    material: usize,
}

#[derive(Deserialize)]
struct Accessor {
    #[serde(rename = "bufferView")]
    view: usize,
    #[serde(default, rename = "byteOffset")]
    offset: usize,
    #[serde(rename = "componentType")]
    number: u32,
    #[serde(default)]
    normalized: bool,
    count: usize,
    #[serde(rename = "type")]
    kind: String,
}

#[derive(Deserialize)]
struct View {
    #[serde(default, rename = "byteOffset")]
    offset: usize,
    #[serde(rename = "byteStride")]
    stride: Option<usize>,
}

/// The models in a file whose name `is_wanted`, or None when it isn't a file we can read.
pub(crate) fn read(file: &[u8], is_wanted: impl Fn(&str) -> bool) -> Option<HashMap<String, Mesh>> {
    let (text, numbers) = chunks(file)?;
    let document: Document = serde_json::from_slice(text).ok()?;
    document
        .nodes
        .iter()
        .filter(|node| is_wanted(&node.name))
        .filter_map(|node| Some((node, node.mesh?)))
        .map(|(node, mesh)| Some((node.name.clone(), document.model(node, mesh, numbers)?)))
        .collect()
}

/// The two parts of the file: its description as JSON, and its numbers.
fn chunks(file: &[u8]) -> Option<(&[u8], &[u8])> {
    const HEADER: usize = 12;
    let length = |at: usize| -> Option<usize> {
        let bytes = file.get(at..at + 4)?.try_into().ok()?;
        usize::try_from(u32::from_le_bytes(bytes)).ok()
    };
    if file.get(..4)? != b"glTF" {
        return None;
    }
    let text_start = HEADER + 8;
    let text_end = text_start + length(HEADER)?;
    let numbers_start = text_end + 8;
    let numbers_end = numbers_start + length(text_end)?;
    Some((
        file.get(text_start..text_end)?,
        file.get(numbers_start..numbers_end)?,
    ))
}

impl Document {
    fn model(&self, node: &Node, mesh: usize, numbers: &[u8]) -> Option<Mesh> {
        let place = Mat4::from_scale_rotation_translation(
            Vec3::from(node.scale),
            Quat::from_array(node.rotation),
            Vec3::from(node.translation),
        );
        let mut model = Mesh::default();
        for part in &self.meshes.get(mesh)?.primitives {
            self.add_part(&mut model, part, place, numbers)?;
        }
        Some(model)
    }

    fn add_part(&self, model: &mut Mesh, part: &Part, place: Mat4, numbers: &[u8]) -> Option<()> {
        let material = Material::named(&self.materials.get(part.material)?.name)?;
        let list = |name: &str| self.numbers(*part.attributes.get(name)?, numbers);
        let places = list("POSITION")?;
        let normals = list("NORMAL")?;
        let textures = list("TEXCOORD_0")?;
        let shades = list("COLOR_0")?;
        let first = model.corners.len() as u32;
        for (((at, normal), texture), shade) in
            places.iter().zip(&normals).zip(&textures).zip(&shades)
        {
            model.corners.push(Corner {
                place: place.transform_point3(vector(at)?),
                normal: vector(normal)?.normalize_or_zero(),
                texture: Vec2::new(*texture.first()?, *texture.get(1)?),
                shade: *shade.first()?,
                material,
            });
        }
        let triangles = self.numbers(part.indices, numbers)?;
        model.triangles.extend(
            triangles
                .iter()
                .flatten()
                .map(|corner| first + *corner as u32),
        );
        Some(())
    }

    /// The rows of numbers of one accessor.
    fn numbers(&self, accessor: usize, bytes: &[u8]) -> Option<Vec<Vec<f32>>> {
        let accessor = self.accessors.get(accessor)?;
        let view = self.views.get(accessor.view)?;
        let columns = match accessor.kind.as_str() {
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" => 4,
            _ => return None,
        };
        let size = number_size(accessor.number)?;
        let stride = view.stride.unwrap_or(size * columns);
        let start = view.offset + accessor.offset;
        (0..accessor.count)
            .map(|row| {
                (0..columns)
                    .map(|column| {
                        let at = start + row * stride + column * size;
                        number(bytes.get(at..at + size)?, accessor)
                    })
                    .collect()
            })
            .collect()
    }
}

fn vector(row: &[f32]) -> Option<Vec3> {
    Some(Vec3::from(<[f32; 3]>::try_from(row).ok()?))
}

const SIGNED_BYTE: u32 = 5120;
const BYTE: u32 = 5121;
const SIGNED_SHORT: u32 = 5122;
const SHORT: u32 = 5123;
const WHOLE: u32 = 5125;
const FLOAT: u32 = 5126;

const fn number_size(kind: u32) -> Option<usize> {
    match kind {
        SIGNED_BYTE | BYTE => Some(1),
        SIGNED_SHORT | SHORT => Some(2),
        WHOLE | FLOAT => Some(4),
        _ => None,
    }
}

/// One stored number; a normalized one is a share of the largest its kind can hold.
fn number(bytes: &[u8], accessor: &Accessor) -> Option<f32> {
    let (value, largest) = match accessor.number {
        SIGNED_BYTE => (f32::from(i8::from_le_bytes(bytes.try_into().ok()?)), 127.0),
        BYTE => (f32::from(*bytes.first()?), 255.0),
        SIGNED_SHORT => (
            f32::from(i16::from_le_bytes(bytes.try_into().ok()?)),
            32767.0,
        ),
        SHORT => (
            f32::from(u16::from_le_bytes(bytes.try_into().ok()?)),
            65535.0,
        ),
        WHOLE => (u32::from_le_bytes(bytes.try_into().ok()?) as f32, 1.0),
        FLOAT => (f32::from_le_bytes(bytes.try_into().ok()?), 1.0),
        _ => return None,
    };
    Some(if accessor.normalized {
        (value / largest).max(-1.0)
    } else {
        value
    })
}

#[cfg(test)]
#[path = "../tests/glb.rs"]
mod tests;
