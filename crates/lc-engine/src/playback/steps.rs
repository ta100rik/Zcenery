//! Plays effects made of steps, and changes the one that runs while the operator builds it.

use crate::{Engine, tr, trf};
use lc_model::{Attribute, Effect, FixtureLook, PartialLook, Preset, Step};

/// Changes this close together are one undo step (a slider, a dragged point).
const ONE_CHANGE: f64 = 1.0;
/// The most presets a show keeps.
const MAX_PRESETS: usize = 90;

/// The value of `attr` in step `index`; a step that leaves it alone keeps the light's own.
fn step_value(effect: &Effect, index: usize, attr: Attribute, own: &FixtureLook) -> f64 {
    let set = effect.steps[index].look.get(attr);
    set.unwrap_or(if is_turn(attr) { 0.0 } else { own.get(attr) })
}

const fn is_turn(attr: Attribute) -> bool {
    matches!(attr, Attribute::Pan | Attribute::Tilt)
}

/// Starts and stops gently.
fn eased(done: f64) -> f64 {
    done * done * 2.0f64.mul_add(-done, 3.0)
}

fn mix(from: f64, to: f64, done: f64) -> f64 {
    (to - from).mul_add(done, from)
}

/// The short way round the colour wheel.
fn mix_hue(from: f64, to: f64, done: f64) -> f64 {
    let way = (to - from + 180.0).rem_euclid(360.0) - 180.0;
    way.mul_add(done, from).rem_euclid(360.0)
}

/// A smooth curve through four points in a row, between the middle two: a movement that
/// does not stop at every point.
fn curve(points: [f64; 4], done: f64) -> f64 {
    let [before, from, to, after] = points;
    let (leaving, arriving) = ((to - before) / 2.0, (after - from) / 2.0);
    let (square, cube) = (done * done, done * done * done);
    (2.0 * cube - 3.0 * square + 1.0) * from
        + (cube - 2.0 * square + done) * leaving
        + (3.0 * square - 2.0 * cube) * to
        + (cube - square) * arriving
}

/// What the steps of `effect` do to a light at `phase` of the cycle, at `level`; `side` is
/// -1 for a light that moves mirrored.
pub(crate) fn apply_steps(
    look: &mut FixtureLook,
    effect: &Effect,
    (phase, side): (f64, f64),
    level: f64,
) {
    let Some(between) = effect.between(phase) else {
        return;
    };
    let own = *look;
    let count = effect.steps.len();
    let value = |index: usize, attr| step_value(effect, index % count, attr, &own);
    let done = eased(between.done);
    for attr in effect.attributes() {
        let (from, to) = (value(between.from, attr), value(between.to, attr));
        let new = match attr {
            Attribute::Pan | Attribute::Tilt => {
                let turned = if effect.fade >= 1.0 {
                    let around = [
                        value(between.from + count - 1, attr),
                        from,
                        to,
                        value(between.to + 1, attr),
                    ];
                    curve(around, between.done)
                } else {
                    mix(from, to, done)
                };
                let side = if attr == Attribute::Pan { side } else { 1.0 };
                (turned * side).mul_add(level, own.get(attr))
            }
            Attribute::Hue => mix_hue(own.hue, hue_between(effect, between, &own, done), level),
            _ => mix(own.get(attr), mix(from, to, done), level),
        };
        look.set(attr, new);
    }
}

/// The hue between two steps. White has no hue: it takes that of the other step.
fn hue_between(effect: &Effect, between: lc_model::Between, own: &FixtureLook, done: f64) -> f64 {
    let hue = |index| step_value(effect, index, Attribute::Hue, own);
    let is_white = |index| step_value(effect, index, Attribute::Sat, own) <= 0.0;
    let (from, to) = (hue(between.from), hue(between.to));
    match (is_white(between.from), is_white(between.to)) {
        (true, false) => to,
        (false, true) => from,
        _ => mix_hue(from, to, done),
    }
}

/// The path the lights follow, as `count` points of pan and tilt around where they stand.
#[must_use]
pub fn path_of(effect: &Effect, count: usize) -> Vec<(f64, f64)> {
    let still = FixtureLook {
        pan: 0.0,
        tilt: 0.0,
        ..FixtureLook::default()
    };
    (0..count)
        .map(|index| {
            let mut look = still;
            apply_steps(&mut look, effect, (index as f64 / count as f64, 1.0), 1.0);
            (look.pan, look.tilt)
        })
        .collect()
}

impl Engine {
    /// Puts a new effect of two steps, bright and dark, on the selection, to build on. Gives
    /// its part.
    pub fn new_effect(&mut self) -> Option<usize> {
        let ids = self.programmer.selection.clone();
        let step = |dim| {
            Step::new(PartialLook {
                dim: Some(dim),
                ..PartialLook::default()
            })
        };
        let effect = Effect {
            steps: vec![step(100.0), step(0.0)],
            fade: 1.0,
            ..Effect::shaped(Attribute::Dim, lc_model::Shape::Sine, 2.0, 0.0)
        };
        self.programmer_effect(tr("My effect"), &effect, &ids);
        let first = ids.first()?;
        self.programmer
            .parts
            .iter()
            .position(|part| part.fx.is_some() && part.ids.contains(first))
    }

    /// The effect of part `part_index` of the programmer.
    #[must_use]
    pub fn effect_of(&self, part_index: usize) -> Option<&Effect> {
        self.programmer.parts.get(part_index)?.fx.as_ref()
    }

    /// Opens the effect of part `part_index` for changes: in steps, when steps can make it.
    pub fn open_effect(&mut self, part_index: usize) {
        let in_steps = self
            .effect_of(part_index)
            .and_then(|effect| effect.in_steps(effect.ids.len()));
        if let Some(in_steps) = in_steps {
            self.change_effect(part_index, in_steps);
        }
    }

    /// Takes `changed` for the effect of part `part_index`; it plays on while it changes.
    pub fn change_effect(&mut self, part_index: usize, changed: Effect) {
        if self.effect_of(part_index).is_none_or(|now| *now == changed) {
            return;
        }
        if self.now - self.programmer.effect_changed_at > ONE_CHANGE {
            self.undo_push();
        }
        self.programmer.effect_changed_at = self.now;
        let lights = changed.ids.clone();
        self.programmer.parts[part_index].fx = Some(changed);
        self.light_coloured(&lights);
    }

    /// Keeps the effect of part `part_index` as the operator's own preset; gives its number.
    pub fn keep_effect(&mut self, part_index: usize) -> Option<usize> {
        if self.show.presets.len() >= MAX_PRESETS {
            self.warn(tr("There is no room for more presets: delete one first"));
            return None;
        }
        let fx = Effect {
            ids: vec![],
            grp: String::new(),
            ..self.effect_of(part_index)?.clone()
        };
        let name = trf("My effect {}", &[&(self.show.presets.len() + 1)]);
        self.say(&trf("{} is in My presets", &[&name]));
        self.show.presets.push(Preset { name, fx });
        self.changed();
        Some(self.show.presets.len() - 1)
    }

    /// Its lights as they are at this moment, for the screens.
    #[must_use]
    pub fn effect_look_now(&self, effect: &Effect) -> Vec<FixtureLook> {
        Self::effect_look(effect, self.clock_of(effect))
    }

    /// The step the first light of part `part_index` is in now, for the screens.
    #[must_use]
    pub fn step_now(&self, part_index: usize) -> Option<usize> {
        let effect = self.effect_of(part_index)?;
        let phase = self.clock_of(effect) * effect.cycles_per_sec();
        effect.between(phase).map(|between| between.to)
    }
}

#[cfg(test)]
#[path = "../../tests/playback/steps.rs"]
mod tests;
