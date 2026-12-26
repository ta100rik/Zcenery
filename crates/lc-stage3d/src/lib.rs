//! The realistic 3D view of the stage: detailed models, materials with bumps and reflections,
//! soft shadows, and beams in the haze. It runs on the graphics card, inside egui's window.
//!
//! It knows nothing of shows: `lc-widgets` tells it each frame which things stand where and which
//! lamps burn ([`Frame`]). A computer without a usable graphics card has no [`Viewer`] and keeps
//! the simple drawing.

mod callback;
mod frame;
mod glb;
mod gpu;
mod library;
mod made;
mod materials;
mod quality;
mod shapes;
mod viewer;

pub use frame::{Camera, Frame, Lamp, Room, Shape, Thing};
pub use glam::{Mat3, Mat4, Vec3};
pub use library::Model;
pub use made::Made;
pub use quality::Quality;
pub use viewer::Viewer;

/// The graphics library, in the version egui uses.
use eframe::egui_wgpu::wgpu;
