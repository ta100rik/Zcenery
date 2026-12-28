//! The look of the open step, and the buttons for one step more or less.

use eframe::egui::{self, Color32, Response, Sense, Slider, Stroke, StrokeKind, Ui, Vec2};
use lc_engine::{Engine, tr, tx};
use lc_model::{Attribute, Effect, FixtureLook, Ingredient, MAX_STEPS, Step};
use lc_widgets::icons::{self, Icon};
use lc_widgets::theme::{AMBER, FX, GRP, INK, LINE, PROG, SEL};

use super::{Maker, label, path};

/// What each step can change, with its name, picture and colour.
const INGREDIENTS: [(Ingredient, &str, Icon, Color32); 4] = [
    (Ingredient::Brightness, tx("Brightness"), Icon::Lights, SEL),
    (Ingredient::Colour, tx("Colour"), Icon::Colour, AMBER),
    (Ingredient::Movement, tx("Movement"), Icon::Position, GRP),
    (Ingredient::Zoom, tx("Zoom"), Icon::ZoomFit, FX),
];

/// How wide and high a colour one tap away is.
const SWATCH: f32 = 28.0;
/// Colours one tap away: hue and saturation.
const SWATCHES: [(f64, f64); 10] = [
    (0.0, 0.0),
    (0.0, 100.0),
    (25.0, 100.0),
    (50.0, 100.0),
    (120.0, 100.0),
    (180.0, 100.0),
    (205.0, 100.0),
    (225.0, 100.0),
    (275.0, 100.0),
    (320.0, 100.0),
];

/// One step more, after the open one, or one less; and another effect by chance.
pub(super) fn step_buttons(ui: &mut Ui, engine: &Engine, effect: &mut Effect, maker: &mut Maker) {
    ui.horizontal_wrapped(|ui| {
        let has_room = effect.steps.len() < MAX_STEPS;
        let add = |ui: &mut Ui| icons::tab(ui, Icon::Add, tr("Step"), false, FX);
        if ui.add_enabled_ui(has_room, add).inner.clicked() {
            effect.add_step_after(maker.step);
            maker.step += 1;
        }
        let can_go = effect.steps.len() > 2;
        let take_out =
            |ui: &mut Ui| icons::button(ui, Icon::Delete, tr("Take this step out"), false, PROG);
        if ui.add_enabled_ui(can_go, take_out).inner.clicked() {
            effect.remove_step(maker.step);
            maker.step = maker.step.saturating_sub(1);
        }
        if icons::tab(ui, Icon::Special, tr("Surprise me"), false, AMBER)
            .on_hover_text(tr(
                "Another effect by chance: tap until you like one, then change it",
            ))
            .clicked()
        {
            let can = engine.ingredients_of(&effect.ids);
            effect.surprise(engine.now.to_bits(), &can);
            maker.step = 0;
        }
    });
}

/// The first light as the scene has it, at full, pointing where the scene does.
pub(super) fn own_look(engine: &Engine, effect: &Effect) -> FixtureLook {
    let set = effect
        .ids
        .first()
        .and_then(|id| engine.programmer.values.get(id));
    let mut look = FixtureLook {
        sat: 0.0,
        ..FixtureLook::default()
    };
    if let Some(set) = set {
        look.apply(set);
    }
    FixtureLook {
        dim: 100.0,
        pan: 0.0,
        tilt: 0.0,
        ..look
    }
}

/// The light `own` in this step.
pub(super) fn look_of(step: &Step, own: FixtureLook) -> FixtureLook {
    let mut look = own;
    look.apply(&step.look);
    look
}

/// What the effect changes, and the colour and the movement of the open step.
pub(super) fn look(ui: &mut Ui, engine: &Engine, effect: &mut Effect, maker: &mut Maker) {
    ingredients(ui, engine, effect);
    ui.horizontal_top(|ui| {
        if effect.has(Ingredient::Colour) {
            colour(ui, &mut effect.steps[maker.step]);
            ui.add_space(8.0);
        }
        if effect.has(Ingredient::Movement) {
            path::movement(ui, engine, effect, maker);
        }
    });
}

/// What the effect changes, on or off. What none of its lights can do is dim.
fn ingredients(ui: &mut Ui, engine: &Engine, effect: &mut Effect) {
    let can = engine.ingredients_of(&effect.ids);
    ui.horizontal_wrapped(|ui| {
        for (ingredient, name, icon, tint) in INGREDIENTS {
            let is_on = effect.has(ingredient);
            let is_possible = is_on || can.contains(&ingredient);
            let button = |ui: &mut Ui| icons::tab(ui, icon, tr(name), is_on, tint);
            let response = ui.add_enabled_ui(is_possible, button).inner;
            if response
                .on_hover_text(tr("In the effect or not, for all its steps"))
                .on_disabled_hover_text(tr("These lights can't do this"))
                .clicked()
            {
                effect.switch(ingredient);
            }
        }
    });
}

/// How wide the light of the open step is.
pub(super) fn zoom_row(ui: &mut Ui, effect: &mut Effect, index: usize) {
    if effect.has(Ingredient::Zoom) {
        value_row(ui, tr("Zoom"), &mut effect.steps[index], Attribute::Zoom);
    }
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

/// The colour field, and beside it colours one tap away.
fn colour(ui: &mut Ui, step: &mut Step) {
    let now = step.look.hue.zip(step.look.sat);
    let mut picked = lc_widgets::colour::field(ui, now, path::PAD);
    egui::Grid::new("swatches")
        .spacing(Vec2::splat(4.0))
        .min_row_height(SWATCH)
        .min_col_width(SWATCH)
        .show(ui, |ui| {
            for (index, (hue, sat)) in SWATCHES.into_iter().enumerate() {
                if swatch(ui, hue, sat, now == Some((hue, sat))).clicked() {
                    picked = Some((hue, sat));
                }
                if index % 2 == 1 {
                    ui.end_row();
                }
            }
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
        .rect(rect, 4.0, fill, stroke, StrokeKind::Inside);
    response
}
