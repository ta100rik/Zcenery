//! The prototype's own icons and pictures (Step 2), as SVG files in `assets/svg`.
//! Single-colour icons are white in the file and tinted here; pictures keep their colours.
//! Close, the page arrows and a few line-up symbols (stop, zoom, beat), which have no
//! SVG in the prototype, are drawn as shapes.

/// One of the prototype's SVG files. Defined before the files below, so they can all use it.
macro_rules! svg {
    ($name:literal) => {
        eframe::egui::include_image!(concat!("../../assets/svg/", $name, ".svg"))
    };
}

mod icon;
mod pictures;
mod rig_map;
mod shapes;
mod widgets;

pub use icon::Icon;
pub use pictures::{attr, fixture, key, named, piece};
pub use rig_map::{beam, scene_summary_in, stage_map};
pub use shapes::paint;
pub use widgets::{
    button, delete_button, delete_item, dot, draw, labelled, picture, picture_tab,
    row_delete_button, show, tab, tab_width, tile,
};
