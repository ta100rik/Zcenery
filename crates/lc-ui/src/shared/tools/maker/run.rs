//! How an effect runs over its lights: snap or smooth, together or one after another, from
//! which side, and mirrored.

use eframe::egui::{Slider, Ui};
use lc_engine::{tr, tx};
use lc_model::{Direction, Effect};
use lc_widgets::theme::{BRAND, FX, GRP, chip, stepper};

use super::label;

const DIRECTIONS: [(Direction, &str, &str); 5] = [
    (Direction::Forward, "→", tx("First light to last")),
    (Direction::Backward, "←", tx("Last light to first")),
    (Direction::Out, "← →", tx("From the middle out")),
    (Direction::In, "→ ←", tx("From both ends to the middle")),
    (Direction::Mixed, "?", tx("Mixed up")),
];

/// The most lights that go together.
const MOST_TOGETHER: usize = 8;

pub(super) fn over_the_lights(ui: &mut Ui, effect: &mut Effect) {
    if !effect.steps.is_empty() {
        let ends = (tr("Snap"), tr("Smooth"));
        share_row(ui, tr("Change"), ends, &mut effect.fade);
    }
    let mut apart = effect.spread / 360.0;
    let ends = (tr("All together"), tr("One by one"));
    share_row(ui, tr("Lights"), ends, &mut apart);
    effect.spread = apart * 360.0;
    ui.horizontal_wrapped(|ui| {
        label(ui, tr("Direction"));
        for (direction, arrows, tip) in DIRECTIONS {
            let is_on = effect.order.direction == direction;
            if chip(ui, arrows, is_on, BRAND)
                .on_hover_text(tr(tip))
                .clicked()
            {
                effect.order.direction = direction;
            }
        }
    });
    ui.horizontal_wrapped(|ui| {
        label(ui, tr("Groups of"));
        let together = effect.order.together;
        match stepper(ui, "", &together.to_string()) {
            1 => effect.order.together = (together + 1).min(MOST_TOGETHER),
            -1 => effect.order.together = together.saturating_sub(1).max(1),
            _ => {}
        }
        if chip(ui, tr("Mirror"), effect.order.mirror, GRP)
            .on_hover_text(tr("The second half of the lights turns the other way"))
            .clicked()
        {
            effect.order.mirror = !effect.order.mirror;
        }
    });
}

/// A slider from 0 to 1 between two named ends; a tap on a name goes all the way.
fn share_row(ui: &mut Ui, name: &str, (start, end): (&str, &str), share: &mut f64) {
    ui.horizontal(|ui| {
        label(ui, name);
        if chip(ui, start, *share <= 0.0, FX).clicked() {
            *share = 0.0;
        }
        ui.spacing_mut().slider_width = (ui.available_width() - 130.0).clamp(60.0, 220.0);
        ui.add(Slider::new(share, 0.0..=1.0).show_value(false));
        if chip(ui, end, *share >= 1.0, FX).clicked() {
            *share = 1.0;
        }
    });
}
