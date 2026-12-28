//! Where the lights go: the path through the steps, with a point per step to drag, and
//! ready-made figures.

use eframe::egui::{self, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};
use lc_engine::{Engine, path_of, tr, tx};
use lc_model::{Effect, Figure};
use lc_widgets::theme::{self, BG, FX, GRP, INK, LINE, chip};

/// How wide the pad and the colour field are.
pub(super) const PAD: f32 = 160.0;
/// Degrees from the middle of the pad to its edge.
pub(super) const REACH: f64 = 90.0;

const FIGURES: [(Figure, &str); 3] = [
    (Figure::Line, tx("Line")),
    (Figure::Circle, tx("Circle")),
    (Figure::Eight, "8"),
];

/// The pad, with the figures beside it.
pub(super) fn movement(ui: &mut Ui, engine: &Engine, effect: &mut Effect, index: usize) {
    pad(ui, engine, effect, index);
    ui.vertical(|ui| {
        for (figure, name) in FIGURES {
            if chip(ui, tr(name), false, GRP).clicked() {
                effect.follow(figure, swing(effect));
            }
        }
    });
}

/// How far the effect goes to its farthest side now, to keep that for a new figure.
fn swing(effect: &Effect) -> f64 {
    let looks = effect.steps.iter().map(|step| step.look);
    let farthest = looks
        .flat_map(|look| [look.pan, look.tilt])
        .flatten()
        .fold(0.0, |far: f64, degrees| far.max(degrees.abs()));
    if farthest < 1.0 { 30.0 } else { farthest }
}

fn pad(ui: &mut Ui, engine: &Engine, effect: &mut Effect, index: usize) {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(PAD), Sense::click_and_drag());
    if let Some(at) = response.interact_pointer_pos() {
        let (pan, tilt) = degrees_at(rect, at);
        effect.steps[index].look.pan = Some(pan);
        effect.steps[index].look.tilt = Some(tilt);
    }
    response.on_hover_text(tr("Drag to turn the lights in this step"));
    paint(ui, rect, engine, effect, index);
}

fn paint(ui: &Ui, rect: Rect, engine: &Engine, effect: &Effect, open: usize) {
    let painter = ui.painter_at(rect);
    let thin = Stroke::new(1.0, LINE);
    painter.rect(rect, 8.0, BG, thin, StrokeKind::Inside);
    painter.hline(rect.x_range(), rect.center().y, thin);
    painter.vline(rect.center().x, rect.y_range(), thin);
    let mut path = path_of(effect, 96);
    path.extend(path.first().copied());
    let points = path.into_iter().map(|at| spot(rect, at)).collect();
    painter.add(egui::Shape::line(points, Stroke::new(2.0, GRP)));
    for look in engine.effect_look_now(&without_base(effect)) {
        let at = spot(rect, (look.pan, look.tilt));
        painter.circle_filled(at, 4.0, theme::light(&look, 0.3));
    }
    for (index, step) in effect.steps.iter().enumerate() {
        let at = (step.look.pan.unwrap_or(0.0), step.look.tilt.unwrap_or(0.0));
        let fill = if index == open { INK } else { FX };
        let at = spot(rect, at);
        painter.circle_filled(at, 10.0, fill);
        let number = format!("{}", index + 1);
        painter.text(
            at,
            egui::Align2::CENTER_CENTER,
            number,
            theme::head(13.0),
            BG,
        );
    }
}

/// The effect around the middle, not around the position it brings along.
fn without_base(effect: &Effect) -> Effect {
    Effect {
        base: None,
        ..effect.clone()
    }
}

/// Where these degrees are on the pad: up is a higher tilt.
fn spot(pad: Rect, (pan, tilt): (f64, f64)) -> Pos2 {
    let share = Vec2::new((pan / REACH) as f32, (-tilt / REACH) as f32);
    pad.center() + share * pad.size() / 2.0
}

/// The degrees at a place on the pad, never past its edge.
fn degrees_at(pad: Rect, at: Pos2) -> (f64, f64) {
    let share = (at - pad.center()) / (pad.size() / 2.0);
    let degrees = |share: f32| (f64::from(share.clamp(-1.0, 1.0)) * REACH).round();
    (degrees(share.x), degrees(-share.y))
}

#[cfg(test)]
#[path = "../../../../tests/shared/tools/maker/path.rs"]
mod tests;
