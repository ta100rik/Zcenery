//! The rhythm of each effect and special on its own: a small Tap, how many beats a cycle
//! takes, and back to the beat of the show.

use eframe::egui::{RichText, Ui, Vec2};
use lc_engine::{BeatOf, Engine, FxNow, tr, trf};
use lc_widgets::icons::{self, Icon};
use lc_widgets::theme::{self, AMBER, DIM, FX, PROG, btn};

use super::beat::tap_pad;

/// How big the Tap of one effect is: under a finger, on one line with its name.
const OWN_TAP: Vec2 = Vec2::new(76.0, 48.0);

/// The effects that run now, one line each: its Tap, its name, its speed and Stop.
pub(crate) fn running_effects(ui: &mut Ui, engine: &mut Engine) {
    let running = engine.effects_now();
    if running.is_empty() {
        return;
    }
    ui.horizontal(|ui| {
        icons::show(ui, Icon::Wave, FX);
        ui.label(RichText::new(tr("Running now")).color(FX).strong());
        if running.len() > 1 && btn(ui, tr("All effects off"), false, PROG).clicked() {
            engine.all_effects_off();
        }
    });
    for effect in &running {
        ui.horizontal_wrapped(|ui| effect_line(ui, engine, effect));
    }
    ui.add_space(6.0);
}

fn effect_line(ui: &mut Ui, engine: &mut Engine, effect: &FxNow) {
    let of = BeatOf::Effect(effect.part_index);
    own_tap(ui, engine, of);
    ui.label(format!("{} · {}", effect.name, effect.on));
    if let Some(beats) = engine.effect_beats(effect.part_index) {
        let step = theme::stepper(ui, tr("Every"), &beats_text(beats));
        if step != 0 {
            engine.effect_slower(effect.part_index, step > 0);
        }
    }
    follow_button(ui, engine, of);
    if icons::button(ui, Icon::Delete, tr("Stop it"), false, PROG).clicked() {
        engine.stop_effect(effect.part_index);
    }
}

/// The Tap of one effect or special: its light flashes on the beat it runs on.
pub(crate) fn own_tap(ui: &mut Ui, engine: &mut Engine, of: BeatOf) {
    let tip = tr("Tap the beat for this effect only; the others keep theirs");
    if tap_pad(ui, OWN_TAP, engine.beat_of(of), tip).0 {
        engine.tap_own_beat(of);
    }
}

/// Whose beat it follows: the show's, or its own with a way back.
pub(crate) fn follow_button(ui: &mut Ui, engine: &mut Engine, of: BeatOf) {
    if !engine.beat_of(of).own {
        ui.label(RichText::new(tr("follows the show")).color(DIM));
        return;
    }
    if icons::tab(ui, Icon::Close, tr("Own beat"), true, AMBER)
        .on_hover_text(tr("Tap to follow the beat of the show again"))
        .clicked()
    {
        engine.follow_the_beat(of);
    }
}

/// "½ beats", "1 beat", "4 beats".
pub(crate) fn beats_text(beats: f64) -> String {
    let is = |other: f64| (beats - other).abs() < 1e-9;
    if is(1.0) {
        return tr("1 beat").to_owned();
    }
    let number = if is(0.25) {
        "¼".to_owned()
    } else if is(0.5) {
        "½".to_owned()
    } else {
        format!("{}", (beats * 100.0).round() / 100.0)
    };
    trf("{} beats", &[&number])
}

#[cfg(test)]
#[path = "../../../tests/shared/tools/rhythm.rs"]
mod tests;
