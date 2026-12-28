//! What a step does, genre by genre: position, colour, brightness or zoom, each with its own
//! options one tap away.

use eframe::egui::{self, Color32, Response, Sense, Slider, Stroke, StrokeKind, Ui, Vec2};
use lc_engine::{Block, Engine, INTENSITIES, POSITIONS, tr, tx};
use lc_model::{Attribute, Effect, Figure, FixtureLook, Ingredient, PartialLook, Step};
use lc_widgets::icons::{self, Icon};
use lc_widgets::theme::{AMBER, BRAND, FX, GRP, INK, LINE, PROG, SEL, btn, chip};

use super::{Asked, aim, label};
use crate::shared::screen2::{BEAMS, Pic, choice};

const GENRES: [(Ingredient, &str, Icon, Color32); 4] = [
    (Ingredient::Movement, tx("Position"), Icon::Position, GRP),
    (Ingredient::Colour, tx("Colour"), Icon::Colour, AMBER),
    (Ingredient::Brightness, tx("Brightness"), Icon::Lights, SEL),
    (Ingredient::Zoom, tx("Zoom"), Icon::ZoomFit, FX),
];

/// Movements around where the scene points the lights, for all steps together.
const FIGURES: [(Figure, &str); 3] = [
    (Figure::Line, tx("Line")),
    (Figure::Circle, tx("Circle")),
    (Figure::Eight, "8"),
];
/// How far a figure goes to each side, in degrees.
const FIGURE_SIZE: f64 = 30.0;

/// How wide and high a colour one tap away is.
const SWATCH: f32 = 34.0;
/// Colours one tap away: hue and saturation.
const SWATCHES: [(f64, f64); 12] = [
    (0.0, 0.0),
    (35.0, 45.0),
    (0.0, 100.0),
    (25.0, 100.0),
    (50.0, 100.0),
    (90.0, 100.0),
    (120.0, 100.0),
    (180.0, 100.0),
    (205.0, 100.0),
    (225.0, 100.0),
    (275.0, 100.0),
    (320.0, 100.0),
];

/// The genres, and the options of the open one for step `index`.
pub(super) fn show(
    ui: &mut Ui,
    engine: &Engine,
    effect: &mut Effect,
    index: usize,
    genre: &mut Ingredient,
) -> Option<Asked> {
    genres(ui, engine, effect, genre);
    let asked = match *genre {
        Ingredient::Movement => positions(ui, engine, effect, index),
        Ingredient::Colour => {
            colours(ui, &mut effect.steps[index]);
            None
        }
        Ingredient::Brightness => {
            brightness(ui, &mut effect.steps[index]);
            None
        }
        Ingredient::Zoom => {
            value_row(ui, tr("Zoom"), &mut effect.steps[index], Attribute::Zoom);
            None
        }
    };
    if effect.can_lose(*genre) {
        let tip = tr("The lights then keep what the scene gives them");
        if icons::tab(
            ui,
            Icon::Close,
            tr("Leave this out of the effect"),
            false,
            PROG,
        )
        .on_hover_text(tip)
        .clicked()
        {
            effect.take_out(*genre);
        }
    }
    asked
}

/// What none of the lights can do is dim.
fn genres(ui: &mut Ui, engine: &Engine, effect: &Effect, open: &mut Ingredient) {
    let can = engine.ingredients_of(&effect.ids);
    ui.horizontal_wrapped(|ui| {
        for (genre, name, icon, tint) in GENRES {
            let is_possible = can.contains(&genre) || effect.has(genre);
            let tab = |ui: &mut Ui| icons::tab(ui, icon, tr(name), *open == genre, tint);
            let response = ui.add_enabled_ui(is_possible, tab).inner;
            if response
                .on_disabled_hover_text(tr("These lights can't do this"))
                .clicked()
            {
                *open = genre;
            }
        }
    });
}

/// Ready positions, the operator's own, and a pad to make new ones.
fn positions(ui: &mut Ui, engine: &Engine, effect: &mut Effect, index: usize) -> Option<Asked> {
    let mut asked = None;
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(aim::PAD);
            aim::pad(ui, engine, effect, index);
        });
        ui.vertical(|ui| {
            let mut tapped = position_tiles(ui, engine, effect, index);
            ui.horizontal_wrapped(|ui| {
                tapped = own_positions(ui, engine, effect, index).or(tapped);
                let tip = tr("Keeps where the lights point now, to use again");
                if btn(ui, tr("+ My position"), false, BRAND)
                    .on_hover_text(tip)
                    .clicked()
                {
                    asked = Some(Asked::KeepPosition);
                }
                for (figure, name) in FIGURES {
                    let tip = tr("Fills all steps with this movement");
                    if chip(ui, tr(name), false, GRP).on_hover_text(tip).clicked() {
                        effect.follow(figure, FIGURE_SIZE);
                    }
                }
            });
            if let Some(block) = tapped {
                let aims = engine.aims_for(block, &effect.ids);
                aim::point(&mut effect.steps[index], aims);
            }
        });
    });
    asked
}

/// The ready positions, with a ring around the one this step has. Gives the tapped one.
fn position_tiles(ui: &mut Ui, engine: &Engine, effect: &Effect, index: usize) -> Option<Block> {
    let mut tapped = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(6.0);
        for (position, name) in POSITIONS.iter().enumerate() {
            let block = Block::Position(position);
            let picture = Pic::Beams(BEAMS[position]);
            if choice(ui, name, picture, stands_in(engine, effect, index, block)).clicked() {
                tapped = Some(block);
            }
        }
    });
    tapped
}

/// The positions the operator kept. Gives the tapped one.
fn own_positions(ui: &mut Ui, engine: &Engine, effect: &Effect, index: usize) -> Option<Block> {
    let mut tapped = None;
    for (palette, own) in engine.show.palettes.iter().enumerate() {
        let block = Block::Palette(palette);
        let is_now = stands_in(engine, effect, index, block);
        if !own.is_colour() && chip(ui, &own.name, is_now, BRAND).clicked() {
            tapped = Some(block);
        }
    }
    tapped
}

/// The lights stand in this position in step `index`.
fn stands_in(engine: &Engine, effect: &Effect, index: usize, position: Block) -> bool {
    let aims = &effect.steps[index].aims;
    !aims.is_empty() && *aims == engine.aims_for(position, &effect.ids)
}

/// The colour field, and beside it colours one tap away.
fn colours(ui: &mut Ui, step: &mut Step) {
    let now = step.look.hue.zip(step.look.sat);
    let mut picked = None;
    ui.horizontal_top(|ui| {
        picked = lc_widgets::colour::field(ui, now, aim::PAD);
        egui::Grid::new("swatches")
            .spacing(Vec2::splat(6.0))
            .min_row_height(SWATCH)
            .min_col_width(SWATCH)
            .show(ui, |ui| {
                for (index, (hue, sat)) in SWATCHES.into_iter().enumerate() {
                    if swatch(ui, hue, sat, now == Some((hue, sat))).clicked() {
                        picked = Some((hue, sat));
                    }
                    if index % 6 == 5 {
                        ui.end_row();
                    }
                }
            });
    });
    if let Some((hue, sat)) = picked {
        step.look.hue = Some(hue);
        step.look.sat = Some(sat);
    }
}

fn swatch(ui: &mut Ui, hue: f64, sat: f64, is_chosen: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(SWATCH), Sense::click());
    let edge = if is_chosen { INK } else { LINE };
    let fill = lc_widgets::colour::of(hue, sat);
    let stroke = Stroke::new(2.0, edge);
    ui.painter()
        .rect(rect, 6.0, fill, stroke, StrokeKind::Inside);
    response
}

fn brightness(ui: &mut Ui, step: &mut Step) {
    ui.horizontal_wrapped(|ui| {
        for (name, dim) in INTENSITIES {
            let mut look = FixtureLook::default();
            look.apply(&PartialLook {
                dim: Some(dim),
                hue: Some(30.0),
                sat: Some(30.0),
                ..PartialLook::default()
            });
            let is_now = step.look.dim == Some(dim);
            if choice(ui, name, Pic::Look(&[look]), is_now).clicked() {
                step.look.dim = Some(dim);
            }
        }
    });
    value_row(ui, tr("Brightness"), step, Attribute::Dim);
}

fn value_row(ui: &mut Ui, name: &str, step: &mut Step, attr: Attribute) {
    let info = attr.info();
    let mut value = step.look.get(attr).unwrap_or(info.max);
    ui.horizontal(|ui| {
        label(ui, name);
        ui.spacing_mut().slider_width = (ui.available_width() - 90.0).clamp(100.0, 320.0);
        let slider = Slider::new(&mut value, info.min..=info.max)
            .suffix(info.unit)
            .fixed_decimals(0);
        if ui.add(slider).changed() {
            step.look.set(attr, value);
        }
    });
}
