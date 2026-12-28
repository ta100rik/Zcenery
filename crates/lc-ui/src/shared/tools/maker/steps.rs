//! The steps of the effect in a row, and the look of the open one.

use eframe::egui::{self, Color32, Rect, Response, Sense, Slider, Stroke, StrokeKind, Ui, Vec2};
use lc_engine::{Engine, tr, trf, tx};
use lc_model::{Attribute, Effect, FixtureLook, Ingredient, MAX_STEPS, Step};
use lc_widgets::icons::{self, Icon};
use lc_widgets::theme::{self, AMBER, FX, GRP, INK, LINE, PROG, SEL, chip};

use super::{Maker, label, path};

const CARD: Vec2 = Vec2::new(92.0, 72.0);

/// What each step can change, with its name, picture and colour.
const INGREDIENTS: [(Ingredient, &str, Icon, Color32); 4] = [
    (Ingredient::Brightness, tx("Brightness"), Icon::Lights, SEL),
    (Ingredient::Colour, tx("Colour"), Icon::Colour, AMBER),
    (Ingredient::Movement, tx("Movement"), Icon::Position, GRP),
    (Ingredient::Zoom, tx("Zoom"), Icon::ZoomFit, FX),
];

/// How long a step can last against the others.
const LENGTHS: [(f64, &str); 5] = [(0.25, "¼"), (0.5, "½"), (1.0, "1"), (2.0, "2"), (4.0, "4")];

/// Colours one tap away: hue and saturation.
const SWATCHES: [(f64, f64); 9] = [
    (0.0, 0.0),
    (0.0, 100.0),
    (25.0, 100.0),
    (50.0, 100.0),
    (120.0, 100.0),
    (180.0, 100.0),
    (225.0, 100.0),
    (275.0, 100.0),
    (320.0, 100.0),
];

/// Every step as a card, the one that plays marked; and one more, a copy, or one less.
pub(super) fn row(ui: &mut Ui, engine: &Engine, effect: &mut Effect, maker: &mut Maker) {
    maker.step = maker.step.min(effect.steps.len() - 1);
    let plays = engine.step_now(maker.part_index);
    let own = own_look(engine, effect);
    for (index, step) in effect.steps.iter().enumerate() {
        let state = CardState {
            is_open: maker.step == index,
            plays: plays == Some(index),
        };
        if card(ui, &look_of(step, own), index, state).clicked() {
            maker.step = index;
        }
    }
    let has_room = effect.steps.len() < MAX_STEPS;
    let add = |ui: &mut Ui| icons::tab(ui, Icon::Add, tr("Step"), false, FX);
    if ui.add_enabled_ui(has_room, add).inner.clicked() {
        effect.copy_step(maker.step);
        maker.step += 1;
    }
    if effect.steps.len() > 2
        && icons::button(ui, Icon::Delete, tr("Take this step out"), false, PROG).clicked()
    {
        effect.remove_step(maker.step);
        maker.step = maker.step.saturating_sub(1);
    }
}

struct CardState {
    is_open: bool,
    plays: bool,
}

/// One step: its light in colour, its number, and where it points.
fn card(ui: &mut Ui, look: &FixtureLook, index: usize, state: CardState) -> Response {
    let (rect, response) = ui.allocate_exact_size(CARD, Sense::click());
    let edge = if state.is_open {
        Stroke::new(3.0, INK)
    } else {
        Stroke::new(1.0, LINE)
    };
    let painter = ui.painter();
    painter.rect(rect, 10.0, theme::PANEL2, edge, StrokeKind::Inside);
    let number_at = rect.left_top() + Vec2::new(10.0, 6.0);
    let number = format!("{}", index + 1);
    painter.text(
        number_at,
        egui::Align2::LEFT_TOP,
        number,
        theme::head(15.0),
        INK,
    );
    let pointing = Vec2::new(look.pan as f32, -look.tilt as f32) / path::REACH as f32;
    let light_at = rect.center() + pointing * Vec2::new(22.0, 14.0);
    let radius = 8.0 + look.zoom as f32 / 5.0;
    let light = theme::light(look, 0.1);
    painter.circle(light_at, radius, light, Stroke::new(1.0, LINE));
    if state.plays {
        let bar = Rect::from_min_max(rect.left_bottom() - Vec2::new(-8.0, 7.0), {
            rect.right_bottom() - Vec2::new(8.0, 3.0)
        });
        painter.rect_filled(bar, 2.0, FX);
    }
    response.on_hover_text(trf("Step {}: tap to change it", &[&(index + 1)]))
}

/// The first light as the scene has it, at full, pointing at the middle of its card.
fn own_look(engine: &Engine, effect: &Effect) -> FixtureLook {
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
fn look_of(step: &Step, own: FixtureLook) -> FixtureLook {
    let mut look = own;
    look.apply(&step.look);
    look
}

/// What the effect changes, and how it is in step `index`.
pub(super) fn look(ui: &mut Ui, engine: &Engine, effect: &mut Effect, index: usize) {
    ui.horizontal_wrapped(|ui| {
        for (ingredient, name, icon, tint) in INGREDIENTS {
            let is_on = effect.has(ingredient);
            let tip = tr("In the effect or not, for all its steps");
            if icons::tab(ui, icon, tr(name), is_on, tint)
                .on_hover_text(tip)
                .clicked()
            {
                effect.switch(ingredient);
            }
        }
    });
    if effect.has(Ingredient::Brightness) {
        value_row(
            ui,
            tr("Brightness"),
            &mut effect.steps[index],
            Attribute::Dim,
        );
    }
    if effect.has(Ingredient::Zoom) {
        value_row(ui, tr("Zoom"), &mut effect.steps[index], Attribute::Zoom);
    }
    ui.horizontal_top(|ui| {
        if effect.has(Ingredient::Colour) {
            ui.vertical(|ui| colour(ui, &mut effect.steps[index]));
            ui.add_space(12.0);
        }
        if effect.has(Ingredient::Movement) {
            path::movement(ui, engine, effect, index);
        }
    });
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

/// How long step `index` lasts.
pub(super) fn length_row(ui: &mut Ui, effect: &mut Effect, index: usize) {
    let step = &mut effect.steps[index];
    ui.horizontal_wrapped(|ui| {
        label(ui, &trf("Step {} lasts", &[&(index + 1)]));
        for (length, text) in LENGTHS {
            let is_on = (step.length - length).abs() < 1e-9;
            if chip(ui, text, is_on, FX)
                .on_hover_text(tr("How long this step lasts, against the other steps"))
                .clicked()
            {
                step.length = length;
            }
        }
    });
}

fn colour(ui: &mut Ui, step: &mut Step) {
    let now = step.look.hue.zip(step.look.sat);
    let mut picked = lc_widgets::colour::field(ui, now, path::PAD);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        for (hue, sat) in SWATCHES {
            if swatch(ui, hue, sat, now == Some((hue, sat))).clicked() {
                picked = Some((hue, sat));
            }
        }
    });
    if let Some((hue, sat)) = picked {
        step.look.hue = Some(hue);
        step.look.sat = Some(sat);
    }
}

fn swatch(ui: &mut Ui, hue: f64, sat: f64, is_chosen: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(17.0, 30.0), Sense::click());
    let edge = if is_chosen { INK } else { LINE };
    let fill = lc_widgets::colour::of(hue, sat);
    let stroke = Stroke::new(2.0, edge);
    ui.painter()
        .rect(rect, 4.0, fill, stroke, StrokeKind::Inside);
    response
}
