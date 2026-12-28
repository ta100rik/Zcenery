//! Making a position: a pad with every light on it, seen from above. Drag to point them all,
//! and fan them out.

use eframe::egui::{self, Pos2, Rect, Sense, Slider, Stroke, StrokeKind, Ui, Vec2};
use lc_engine::{Engine, tr};
use lc_model::{Aim, Effect, Step, lean, leaning};
use lc_widgets::theme::{self, BG, DIM, GRP, INK, LINE};

/// How wide the pad and the colour field are.
pub(super) const PAD: f32 = 150.0;
/// Degrees from the middle of the pad to its edge.
const REACH: f64 = 75.0;

/// The pad for step `index`: up is to the back of the stage, down is to the audience.
pub(super) fn pad(ui: &mut Ui, engine: &Engine, effect: &mut Effect, index: usize) {
    let leans: Vec<(f64, f64)> = engine
        .step_aims(effect, index)
        .into_iter()
        .map(lean)
        .collect();
    if leans.is_empty() {
        return;
    }
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(PAD), Sense::click_and_drag());
    if let Some(at) = response.interact_pointer_pos() {
        let moved = moved_to(&leans, lean_at(rect, at));
        point(&mut effect.steps[index], aims(&moved));
    }
    paint(ui, rect, &leans);
    response.on_hover_text(tr("Drag to point the lights: down is to the audience"));
    let mut fan = fan_of(&leans);
    let before = fan;
    ui.horizontal(|ui| {
        ui.spacing_mut().slider_width = PAD - 50.0;
        ui.label(theme::dim(tr("Fan")));
        ui.add(Slider::new(&mut fan, -60.0..=60.0).show_value(false))
            .on_hover_text(tr("Spreads the lights out, or crosses them"));
    });
    if (fan - before).abs() > 1e-9 {
        point(&mut effect.steps[index], aims(&fanned(&leans, fan)));
    }
}

/// Points the lights in this step, instead of any figure around the scene's position.
pub(super) fn point(step: &mut Step, aims: Vec<Aim>) {
    step.look.pan = None;
    step.look.tilt = None;
    step.aims = aims;
}

fn aims(leans: &[(f64, f64)]) -> Vec<Aim> {
    let leaning = |(right, front): &(f64, f64)| leaning(*right, *front);
    leans.iter().map(leaning).collect()
}

fn middle(leans: &[(f64, f64)]) -> (f64, f64) {
    let count = leans.len().max(1) as f64;
    let sum = leans
        .iter()
        .fold((0.0, 0.0), |sum, lean| (sum.0 + lean.0, sum.1 + lean.1));
    (sum.0 / count, sum.1 / count)
}

/// All lights, with their middle at `to`.
fn moved_to(leans: &[(f64, f64)], to: (f64, f64)) -> Vec<(f64, f64)> {
    let from = middle(leans);
    let moved = |lean: &(f64, f64)| (lean.0 + to.0 - from.0, lean.1 + to.1 - from.1);
    leans.iter().map(moved).collect()
}

/// How far the last light leans further to the right than the middle.
fn fan_of(leans: &[(f64, f64)]) -> f64 {
    match (leans.first(), leans.last()) {
        (Some(first), Some(last)) => (last.0 - first.0) / 2.0,
        _ => 0.0,
    }
}

/// The lights spread evenly to both sides, `fan` degrees at the ends.
fn fanned(leans: &[(f64, f64)], fan: f64) -> Vec<(f64, f64)> {
    let centre = middle(leans).0;
    let last = leans.len().saturating_sub(1).max(1) as f64;
    let spread = |(index, lean): (usize, &(f64, f64))| {
        let side = (index as f64 / last).mul_add(2.0, -1.0);
        (fan.mul_add(side, centre), lean.1)
    };
    leans.iter().enumerate().map(spread).collect()
}

fn paint(ui: &Ui, rect: Rect, leans: &[(f64, f64)]) {
    let painter = ui.painter_at(rect);
    let thin = Stroke::new(1.0, LINE);
    painter.rect(rect, 8.0, BG, thin, StrokeKind::Inside);
    painter.hline(rect.x_range(), rect.center().y, thin);
    painter.vline(rect.center().x, rect.y_range(), thin);
    let small = egui::FontId::proportional(11.0);
    let foot = rect.center_bottom() - Vec2::new(0.0, 4.0);
    let bottom = egui::Align2::CENTER_BOTTOM;
    painter.text(foot, bottom, tr("Audience"), small, DIM);
    for lean in leans {
        painter.circle(spot(rect, *lean), 6.0, GRP, Stroke::new(1.5, INK));
    }
}

fn spot(pad: Rect, (right, front): (f64, f64)) -> Pos2 {
    let share = Vec2::new((right / REACH) as f32, (front / REACH) as f32);
    pad.center() + share * pad.size() / 2.0
}

/// The lean at a place on the pad, never past its edge.
fn lean_at(pad: Rect, at: Pos2) -> (f64, f64) {
    let share = (at - pad.center()) / (pad.size() / 2.0);
    let degrees = |share: f32| (f64::from(share.clamp(-1.0, 1.0)) * REACH).round();
    (degrees(share.x), degrees(share.y))
}

#[cfg(test)]
#[path = "../../../../tests/shared/tools/maker/aim.rs"]
mod tests;
