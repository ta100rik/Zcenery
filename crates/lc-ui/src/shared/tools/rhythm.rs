//! The rhythm of each effect and special on its own: a small Tap, how many beats a cycle
//! takes, and back to the beat of the show.

use eframe::egui::{RichText, Ui, Vec2};
use lc_engine::{BeatOf, Engine, FxNow, tr, trf};
use lc_widgets::icons::{self, Icon};
use lc_widgets::theme::{self, AMBER, DIM, FX, PROG, btn};

use super::beat::tap_pad;

/// How big the Tap of one effect is: under a finger, on one line with its name.
const OWN_TAP: Vec2 = Vec2::new(76.0, 48.0);

/// The effects that run now, one line each: its Tap, its name, its speed, Change and Stop.
/// Gives the part of the effect to change.
pub(crate) fn running_effects(ui: &mut Ui, engine: &mut Engine) -> Option<usize> {
    let running = engine.effects_now();
    if running.is_empty() {
        return None;
    }
    ui.horizontal(|ui| {
        icons::show(ui, Icon::Wave, FX);
        ui.label(RichText::new(tr("Running now")).color(FX).strong());
        if running.len() > 1 && btn(ui, tr("All effects off"), false, PROG).clicked() {
            engine.all_effects_off();
        }
    });
    let mut to_change = None;
    for effect in &running {
        let is_picked = ui.horizontal_wrapped(|ui| effect_line(ui, engine, effect));
        if is_picked.inner {
            to_change = Some(effect.part_index);
        }
    }
    ui.add_space(6.0);
    to_change
}

/// One running effect. True when it is to be changed.
fn effect_line(ui: &mut Ui, engine: &mut Engine, effect: &FxNow) -> bool {
    let of = BeatOf::Effect(effect.part_index);
    own_tap(ui, engine, of);
    ui.label(format!("{} · {}", effect.name, effect.on));
    beats_stepper(ui, engine, effect.part_index);
    follow_button(ui, engine, of);
    let to_change = icons::button(ui, Icon::Edit, tr("Change this effect"), false, FX).clicked();
    if icons::button(ui, Icon::Delete, tr("Stop it"), false, PROG).clicked() {
        engine.stop_effect(effect.part_index);
    }
    to_change
}

/// How many beats one round of an effect takes.
pub(crate) fn beats_stepper(ui: &mut Ui, engine: &mut Engine, part_index: usize) {
    if let Some(beats) = engine.effect_beats(part_index) {
        let step = theme::stepper(ui, tr("Every"), &beats_text(beats));
        if step != 0 {
            engine.effect_slower(part_index, step > 0);
        }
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
