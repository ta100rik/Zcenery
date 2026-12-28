//! How the lights get from one step to the next: at once, or slowly, and how long the step
//! takes.

use eframe::egui::{
    self, Color32, Painter, Pos2, Rect, Response, Sense, Shape, Slider, Stroke, StrokeKind, Ui,
    Vec2,
};
use lc_engine::{tr, trf, tx};
use lc_model::Effect;
use lc_widgets::theme::{self, AMBER, FX, INK, LINE, btn, chip};

use super::{heading, label};

/// The changes one tap away, with how much of the step they take.
const CHANGES: [(f64, &str); 4] = [
    (0.0, tx("Snap")),
    (0.25, tx("Quick")),
    (0.5, tx("Halfway")),
    (1.0, tx("Smooth")),
];

/// Beats a step can take.
const BEATS: [(f64, &str); 6] = [
    (0.25, "¼"),
    (0.5, "½"),
    (1.0, "1"),
    (2.0, "2"),
    (4.0, "4"),
    (8.0, "8"),
];

/// The change to step `index`.
pub(super) fn show(ui: &mut Ui, effect: &mut Effect, index: usize) {
    let count = effect.steps.len();
    let from = (index + count - 1) % count;
    heading(
        ui,
        &trf("From step {} to step {}", &[&(from + 1), &(index + 1)]),
    );
    let mut fade = effect.fade_to(index);
    ui.horizontal_wrapped(|ui| {
        for (share, name) in CHANGES {
            if tile(ui, tr(name), share, (fade - share).abs() < 1e-9).clicked() {
                fade = share;
            }
        }
    });
    ui.horizontal(|ui| {
        label(ui, tr("Change"));
        ui.spacing_mut().slider_width = 260.0;
        ui.add(Slider::new(&mut fade, 0.0..=1.0).show_value(false))
            .on_hover_text(tr(
                "How much of the step goes to getting there; then it stands",
            ));
    });
    if (fade - effect.fade_to(index)).abs() > 1e-9 {
        effect.steps[index].fade = Some(fade);
    }
    beats_row(ui, effect, index);
    if btn(ui, tr("The same between all steps"), false, FX).clicked() {
        same_everywhere(effect, index);
    }
}

fn beats_row(ui: &mut Ui, effect: &mut Effect, index: usize) {
    ui.horizontal_wrapped(|ui| {
        label(ui, &trf("Step {} takes", &[&(index + 1)]));
        for (beats, text) in BEATS {
            let is_on = (effect.step_beats(index) - beats).abs() < 1e-6;
            if chip(ui, text, is_on, FX).clicked() {
                effect.set_step_beats(index, beats);
            }
        }
        ui.label(theme::dim(tr("beats")));
    });
}

/// Every step gets the change and the time of step `index`.
fn same_everywhere(effect: &mut Effect, index: usize) {
    let (fade, beats) = (effect.fade_to(index), effect.step_beats(index));
    effect.fade = fade;
    for step in &mut effect.steps {
        step.fade = None;
        step.length = 1.0;
    }
    effect.beats = Some(beats * effect.steps.len() as f64);
}

/// The nearest name for a change.
pub(super) fn name_of(fade: f64) -> &'static str {
    let away = |share: f64| (share - fade).abs();
    let nearest = CHANGES
        .into_iter()
        .min_by(|(one, _), (other, _)| away(*one).total_cmp(&away(*other)));
    nearest.map_or("", |(_, name)| tr(name))
}

fn tile(ui: &mut Ui, name: &str, fade: f64, is_chosen: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(104.0, 64.0), Sense::click());
    let edge = if is_chosen {
        Stroke::new(2.0, INK)
    } else {
        Stroke::new(1.0, LINE)
    };
    let fill = if response.hovered() {
        theme::KEYHI
    } else {
        theme::PANEL2
    };
    let painter = ui.painter();
    painter.rect(rect, 8.0, fill, edge, StrokeKind::Inside);
    let picture =
        Rect::from_center_size(rect.center() - Vec2::new(0.0, 10.0), Vec2::new(64.0, 22.0));
    paint_line(painter, picture, fade, AMBER);
    let name_at = rect.center_bottom() - Vec2::new(0.0, 6.0);
    let font = egui::FontId::proportional(13.0);
    painter.text(name_at, egui::Align2::CENTER_BOTTOM, name, font, INK);
    response
}

/// The change as a line from low to high: the steeper, the faster.
pub(super) fn paint_line(painter: &Painter, rect: Rect, fade: f64, colour: Color32) {
    let slope = rect.width() * fade as f32;
    let up = |share: f32| share * share * (3.0 - 2.0 * share);
    let on_the_slope = |point: u8| {
        let share = f32::from(point) / 12.0;
        let y = egui::lerp(rect.bottom()..=rect.top(), up(share));
        Pos2::new(rect.left() + slope * share, y)
    };
    let mut line: Vec<Pos2> = (0..=12).map(on_the_slope).collect();
    line.push(rect.right_top());
    painter.add(Shape::line(line, Stroke::new(2.5, colour)));
}

#[cfg(test)]
#[path = "../../../../tests/shared/tools/maker/change.rs"]
mod tests;
