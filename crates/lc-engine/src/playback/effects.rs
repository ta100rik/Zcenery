//! Effects: the wave each one makes, and starting, stopping and changing them.

use crate::Engine;
use crate::playback::steps::{Turn, apply_steps};
use crate::trf;
use lc_model::{Attribute, Effect, FixtureLook, FixtureType, Place, Shape};

/// One effect the programmer runs now (D99): its part, its name, and what it runs on.
/// Effects stored in a scene belong to the scene: they stop with it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FxNow {
    pub part_index: usize,
    pub name: String,
    pub on: String,
}

/// What a fixture needs for an effect on this attribute, in words.
pub(crate) const fn need(attr: Attribute) -> &'static str {
    match attr {
        Attribute::Dim => "a dimmer",
        Attribute::Pan | Attribute::Tilt => "pan and tilt (moving heads)",
        Attribute::Hue | Attribute::Sat => "colour mixing",
        Attribute::Zoom => "a zoom",
    }
}

/// True when this type of light has `attr`.
pub(crate) const fn can_change(kind: &FixtureType, attr: Attribute) -> bool {
    match attr {
        Attribute::Dim => true,
        Attribute::Pan | Attribute::Tilt => kind.pan_tilt,
        Attribute::Hue | Attribute::Sat => kind.col,
        Attribute::Zoom => kind.zoom,
    }
}

/// Cycles since the start for a light with this turn: the later its turn, the further behind.
fn cycles_at(effect: &Effect, place: Place, sec: f64) -> f64 {
    let behind = place.turn as f64 / place.turns as f64 * effect.spread / 360.0;
    sec * effect.cycles_per_sec() - behind
}

/// The wave (0 to 1) of fixture `j` of `n` at `sec` seconds, `lag` cycles late.
fn wave(effect: &Effect, index: usize, count: usize, sec: f64, lag: f64) -> f64 {
    let place = effect.order.place(index, count);
    let cycles = cycles_at(effect, place, sec) - lag;
    let phase = cycles.rem_euclid(1.0);
    match effect.shape {
        Shape::Square => f64::from(u8::from(phase < 0.5)),
        Shape::Sine => (phase * std::f64::consts::TAU).sin().mul_add(0.5, 0.5),
        Shape::Saw => phase,
        Shape::Pulse => f64::from(u8::from(phase < 0.15)),
        Shape::Bounce => 1.0 - (2.0f64.mul_add(phase, -1.0)).abs(),
        Shape::Random => random(cycles.floor(), place.turn),
        // One at a time: each fixture's turn is its share of the cycle (D224).
        Shape::Chase => f64::from(u8::from(phase < 1.0 / place.turns as f64)),
        // Where the fixture sits in the group (-1 left .. 1 right), opened and closed by a
        // sine: the outer ones move most, the middle stays (D224).
        Shape::Fan => {
            let across = if count > 1 {
                (index as f64 / (count - 1) as f64).mul_add(2.0, -1.0)
            } else {
                0.0
            };
            let open = (phase * std::f64::consts::TAU).sin().mul_add(0.5, 0.5);
            (across * open).mul_add(0.5, 0.5)
        }
    }
}

/// The same number (0 to 1) for the same cycle and fixture, a different one for the next.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
fn random(cycle: f64, index: usize) -> f64 {
    let mut hash = (cycle as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (index as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    hash ^= hash >> 31;
    hash = hash.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    hash ^= hash >> 29;
    (hash >> 11) as f64 / (1u64 << 53) as f64
}

/// What effect `f` does to fixture `j` of `n` at `sec` seconds on top of `o`, at level `lv`.
pub(crate) fn apply_effect(
    look: &mut FixtureLook,
    effect: &Effect,
    index: usize,
    count: usize,
    sec: f64,
    level: f64,
) {
    if let Some(base) = &effect.base {
        look.apply(base);
    }
    let side = effect.order.side(index, count);
    if !effect.steps.is_empty() {
        let phase = cycles_at(effect, effect.order.place(index, count), sec);
        let turn = Turn {
            phase,
            side,
            index,
            count,
        };
        return apply_steps(look, effect, turn, level);
    }
    let moves = [(effect.attr, 0.0)]
        .into_iter()
        .chain(effect.with.map(|with| (with, 0.25)));
    for (attr, lag) in moves {
        let wave_now = wave(effect, index, count, sec, lag);
        if attr == Attribute::Dim {
            look.dim = look.dim.max(effect.size * wave_now * level);
        } else {
            let side = if attr == Attribute::Pan { side } else { 1.0 };
            let swing = effect.size * side * wave_now.mul_add(2.0, -1.0);
            look.set(attr, swing.mul_add(level, look.get(attr)));
        }
    }
}

impl Engine {
    /// How many of these fixtures have the attribute the effect moves.
    #[must_use]
    pub fn effect_fits(&self, effect: &Effect, ids: &[u32]) -> usize {
        ids.iter()
            .filter(|&&id| {
                let Some(kind) = self
                    .show
                    .fixture(id)
                    .and_then(|fixture| self.show.fixture_type(&fixture.kind))
                else {
                    return false;
                };
                // One attribute it can do is enough: a par joins in with the colours of an
                // effect that also moves.
                effect
                    .attributes()
                    .into_iter()
                    .any(|attr| can_change(kind, attr))
            })
            .count()
    }

    /// Removes the operator's preset `k`.
    pub fn delete_preset(&mut self, index: usize) {
        if index < self.show.presets.len() {
            let removed = self.show.presets.remove(index);
            self.changed();
            self.say(&trf("Preset {} deleted", &[&removed.name]));
        }
    }

    /// Every effect the programmer runs now (D99). Each one can be stopped.
    #[must_use]
    pub fn effects_now(&self) -> Vec<FxNow> {
        self.programmer
            .parts
            .iter()
            .enumerate()
            .filter(|(_, part)| part.fx.is_some())
            .map(|(part_index, part)| FxNow {
                part_index,
                name: part.effect.clone(),
                on: part.name.clone(),
            })
            .collect()
    }

    /// Stops the effect of the programmer's part `k` (undo brings it back).
    pub fn stop_effect(&mut self, index: usize) {
        let lights = self
            .programmer
            .parts
            .get(index)
            .map(|part| part.ids.clone());
        let name = self
            .programmer
            .parts
            .get(index)
            .map(|part| part.effect.clone())
            .unwrap_or_default();
        self.undo_push();
        self.programmer_effect_off(index);
        self.light_coloured(&lights.unwrap_or_default());
        self.say(&trf("{} stopped", &[&name]));
    }

    /// Stops every effect in the programmer.
    pub fn all_effects_off(&mut self) {
        let mut stopped = 0;
        if self.programmer.parts.iter().any(|part| part.fx.is_some()) {
            self.undo_push();
            while let Some(index) = self
                .programmer
                .parts
                .iter()
                .position(|part| part.fx.is_some())
            {
                self.programmer_effect_off(index);
                stopped += 1;
            }
        }
        self.say(&trf("All effects off ({} stopped)", &[&stopped]));
    }
}

#[cfg(test)]
#[path = "../../tests/playback/effects.rs"]
mod tests;
