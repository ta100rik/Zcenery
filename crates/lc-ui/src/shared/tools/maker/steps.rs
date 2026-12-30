//! The steps in a row, each with a picture of its lights, and an arrow between every two.

use eframe::egui::{self, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, Vec2};
use lc_engine::{Engine, tr, trf};
use lc_model::{Aim, Effect, FixtureLook, MAX_STEPS, lean};
use lc_widgets::icons::{self, Icon};
use lc_widgets::theme::{self, AMBER, DIM, FX, INK, LINE, PROG};

use super::super::rhythm::beats_text;
use super::{Maker, Open, change};

const CARD: Vec2 = Vec2::new(104.0, 84.0);
const ARROW: Vec2 = Vec2::new(46.0, 84.0);
/// The most lights in the picture of a step.
const MOST_BEAMS: usize = 6;
/// How long a beam that hangs straight down is.
const BEAM: f32 = 36.0;

pub(super) fn row(ui: &mut Ui, engine: &Engine, effect: &mut Effect, maker: &mut Maker) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let cards = cards_and_arrows(ui, engine, effect, maker);
        ui.add_space(8.0);
        add_and_take_out(ui, effect, maker);
        move_what_is_dragged(&cards, effect, maker);
    });
}

fn cards_and_arrows(
    ui: &mut Ui,
    engine: &Engine,
    effect: &Effect,
    maker: &mut Maker,
) -> Vec<Response> {
    let plays = engine.step_now(maker.part_index);
    let count = effect.steps.len();
    let mut cards = vec![];
    for index in 0..count {
        let card = Card {
            number: index + 1,
            beats: effect.step_beats(index),
            lights: lights_in_step(engine, effect, index),
            is_open: maker.open == Open::Step && maker.step == index,
            is_on_now: maker.is_playing && plays == Some(index),
        };
        let response = card.show(ui);
        if response.clicked() {
            maker.open_step(index);
        }
        cards.push(response);
        let next = (index + 1) % count;
        let is_open = maker.open == Open::Change && maker.step == next;
        if arrow(ui, effect.fade_to(next), is_open)
            .on_hover_text(trf(
                "How the lights go from step {} to step {}",
                &[&(index + 1), &(next + 1)],
            ))
            .clicked()
        {
            maker.open_change_to(next);
        }
    }
    cards
}

/// One step more, after the open one, or one less.
fn add_and_take_out(ui: &mut Ui, effect: &mut Effect, maker: &mut Maker) {
    let step = maker.step;
    let has_room = effect.steps.len() < MAX_STEPS;
    let add = |ui: &mut Ui| icons::tab(ui, Icon::Add, tr("Step"), false, FX);
    if ui.add_enabled_ui(has_room, add).inner.clicked() {
        effect.copy_step(step);
        maker.open_step(step + 1);
    }
    if effect.steps.len() > 2
        && icons::button(ui, Icon::Delete, tr("Take this step out"), false, PROG).clicked()
    {
        effect.remove_step(step);
        maker.open_step(step.saturating_sub(1));
    }
    let is_order = maker.open == Open::Order;
    if icons::tab(ui, Icon::Lights, tr("Order of the lights"), is_order, FX)
        .on_hover_text(tr("All lights together, or one after another"))
        .clicked()
    {
        maker.open_order();
    }
}

/// A dragged card goes to the place of the card it is over.
fn move_what_is_dragged(cards: &[Response], effect: &mut Effect, maker: &mut Maker) {
    let Some(from) = cards.iter().position(Response::dragged) else {
        return;
    };
    let Some(at) = cards[from].interact_pointer_pos() else {
        return;
    };
    let over = cards.iter().position(|card| card.rect.contains(at));
    // The card itself keeps its place on screen, so the drag goes on with the open step.
    let moving = if cards[from].drag_started() {
        maker.open_step(from);
        from
    } else {
        maker.step
    };
    if let Some(to) = over.filter(|to| *to != moving) {
        effect.move_step(moving, to);
        maker.open_step(to);
    }
}

/// What the picture of a step shows.
struct Card {
    number: usize,
    beats: f64,
    /// Each light, with its lean to the right and to the front.
    lights: Vec<(FixtureLook, (f64, f64))>,
    is_open: bool,
    is_on_now: bool,
}

impl Card {
    fn show(&self, ui: &mut Ui) -> Response {
        let (rect, response) = ui.allocate_exact_size(CARD, Sense::click_and_drag());
        let edge = if self.is_open {
            Stroke::new(3.0, INK)
        } else {
            Stroke::new(1.0, LINE)
        };
        let painter = ui.painter_at(rect);
        painter.rect(rect, 10.0, theme::PANEL2, edge, StrokeKind::Inside);
        let inside = rect.shrink2(Vec2::new(18.0, 0.0));
        for (index, (look, leaning)) in self.lights.iter().enumerate() {
            let share = (index as f32 + 0.5) / self.lights.len() as f32;
            let lens = Pos2::new(egui::lerp(inside.x_range(), share), rect.top() + 24.0);
            painter.add(beam(lens, look, *leaning));
            painter.circle_filled(lens, 2.5, DIM);
        }
        let corner = rect.left_top() + Vec2::new(8.0, 4.0);
        let (top_left, bottom) = (egui::Align2::LEFT_TOP, egui::Align2::CENTER_BOTTOM);
        let number = trf("Step {}", &[&self.number]);
        painter.text(corner, top_left, number, theme::head(12.0), INK);
        let foot = rect.center_bottom() - Vec2::new(0.0, 5.0);
        let small = egui::FontId::proportional(11.0);
        painter.text(foot, bottom, beats_text(self.beats), small, DIM);
        if self.is_on_now {
            painter.hline(inside.x_range(), rect.bottom() - 3.0, Stroke::new(3.0, FX));
        }
        response.on_hover_text(tr("Tap to change this step, drag to move it"))
    }
}

/// A beam as seen from the audience: to the front it gets shorter and wider.
fn beam(lens: Pos2, look: &FixtureLook, (right, front): (f64, f64)) -> Shape {
    let (sin, cos) = (right.to_radians() as f32).sin_cos();
    let towards_us = (front.to_radians() as f32).sin().abs();
    let length = BEAM * (1.0 - 0.5 * towards_us);
    let half = 2.5 + look.zoom as f32 / 12.0 + 4.0 * towards_us;
    let end = lens + Vec2::new(sin, cos) * length;
    let side = Vec2::new(cos, -sin) * half;
    let strength = 0.12 + 0.75 * look.dim as f32 / 100.0;
    let colour = lc_widgets::colour::of(look.hue, look.sat).gamma_multiply(strength);
    Shape::convex_polygon(vec![lens, end + side, end - side], colour, Stroke::NONE)
}

/// Some of the lights as they are in step `index`.
fn lights_in_step(
    engine: &Engine,
    effect: &Effect,
    index: usize,
) -> Vec<(FixtureLook, (f64, f64))> {
    let aims: Vec<Aim> = engine.step_aims(effect, index);
    let shown = aims.len().min(MOST_BEAMS);
    let last = aims.len().saturating_sub(1);
    let at = |beam: usize| beam * last / shown.saturating_sub(1).max(1);
    (0..shown)
        .map(at)
        .map(|light| {
            let mut look = own_look(engine, effect.ids[light]);
            look.apply(&effect.steps[index].look);
            (look, lean(aims[light]))
        })
        .collect()
}

/// A light as the scene has it; at full when the scene doesn't say.
fn own_look(engine: &Engine, id: u32) -> FixtureLook {
    let mut look = FixtureLook {
        dim: 100.0,
        sat: 0.0,
        ..FixtureLook::default()
    };
    if let Some(set) = engine.programmer.values.get(&id) {
        look.apply(set);
    }
    look
}

/// How the lights go to the next step, as a line: straight up for snap, a slope for smooth.
fn arrow(ui: &mut Ui, fade: f64, is_open: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(ARROW, Sense::click());
    let colour = if is_open { AMBER } else { FX };
    if is_open || response.hovered() {
        ui.painter().rect_filled(rect, 8.0, theme::PANEL2);
    }
    let picture =
        Rect::from_center_size(rect.center() - Vec2::new(0.0, 8.0), Vec2::new(32.0, 24.0));
    change::paint_line(ui.painter(), picture, fade, colour);
    let name_at = rect.center_bottom() - Vec2::new(0.0, 14.0);
    let small = egui::FontId::proportional(11.0);
    let centre = egui::Align2::CENTER_BOTTOM;
    ui.painter()
        .text(name_at, centre, change::name_of(fade), small, colour);
    response
}
