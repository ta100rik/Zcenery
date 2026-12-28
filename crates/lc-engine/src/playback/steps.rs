//! Plays effects made of steps, and changes the one that runs while the operator builds it.

use crate::playback::effects::can_change;
use crate::playback::programmer::{Block, position_aim};
use crate::{Engine, tr, trf};
use lc_model::{
    Aim, Attribute, Effect, FixtureLook, Ingredient, Palette, PartialLook, Preset, Step, aim_of,
    lean, leaning,
};

/// Changes this close together are one undo step (a slider, a dragged point).
const ONE_CHANGE: f64 = 1.0;
/// How many seconds a step stands still after the screen last asked for it.
const HELD_FOR: f64 = 0.6;
/// The most presets, and the most own colours and positions, a show keeps.
const MAX_PRESETS: usize = 90;

/// The value of `attr` in step `index`; a step that leaves it alone keeps the light's own.
fn step_value(effect: &Effect, index: usize, attr: Attribute, own: &FixtureLook) -> f64 {
    let set = effect.steps[index].look.get(attr);
    set.unwrap_or_else(|| own.get(attr))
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

/// Which light of the effect, and where it is in the cycle.
#[derive(Clone, Copy)]
pub(crate) struct Turn {
    /// 0 to 1.
    pub phase: f64,
    /// -1 for a light that moves mirrored, else 1.
    pub side: f64,
    pub index: usize,
    pub count: usize,
}

/// What the steps of `effect` do to a light at its `turn`, at `level`.
pub(crate) fn apply_steps(look: &mut FixtureLook, effect: &Effect, turn: Turn, level: f64) {
    let Some(between) = effect.between(turn.phase) else {
        return;
    };
    let own = *look;
    let done = eased(between.done);
    for attr in effect.attributes() {
        let new = match attr {
            Attribute::Pan | Attribute::Tilt => turned(effect, attr, turn, own.get(attr)),
            Attribute::Hue => hue_between(effect, between, &own, done),
            _ => {
                let value = |index| step_value(effect, index, attr, &own);
                mix(value(between.from), value(between.to), done)
            }
        };
        let new = if attr == Attribute::Hue {
            mix_hue(own.hue, new, level)
        } else {
            mix(own.get(attr), new, level)
        };
        look.set(attr, new);
    }
}

/// The pan or tilt of a light at its `turn`; `own` is where the scene has it.
fn turned(effect: &Effect, attr: Attribute, turn: Turn, own: f64) -> f64 {
    let Some(between) = effect.between(turn.phase) else {
        return own;
    };
    let count = effect.steps.len();
    let value = |index: usize| {
        let step = &effect.steps[index % count];
        let aim = aim_of(&step.aims, turn.index, turn.count);
        let is_pan = attr == Attribute::Pan;
        let from = aim.map_or(own, |(pan, tilt)| if is_pan { pan } else { tilt });
        let side = if is_pan { turn.side } else { 1.0 };
        step.look.get(attr).unwrap_or(0.0).mul_add(side, from)
    };
    let (from, to) = (value(between.from), value(between.to));
    if is_one_flow(effect) {
        let around = [
            value(between.from + count - 1),
            from,
            to,
            value(between.to + 1),
        ];
        return curve(around, between.done);
    }
    mix(from, to, eased(between.done))
}

/// True when a movement never stands still: it then goes round its points. Between positions
/// the light goes straight, and arrives.
fn is_one_flow(effect: &Effect) -> bool {
    let steps = effect.steps.iter().enumerate();
    let mut flows = steps.map(|(index, step)| step.aims.is_empty() && effect.fade_to(index) >= 1.0);
    flows.all(|flows| flows)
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

/// A step that stands still on stage, and since when the screen asked for it.
#[derive(Clone, Copy, Debug)]
pub struct HeldStep {
    part_index: usize,
    step: usize,
    asked_at: f64,
}

impl Engine {
    /// Puts a new effect of two steps on the selection, both at full, to build on. Gives its
    /// part.
    pub fn new_effect(&mut self) -> Option<usize> {
        let ids = self.programmer.selection.clone();
        let step = Step::new(PartialLook {
            dim: Some(100.0),
            ..PartialLook::default()
        });
        let effect = Effect {
            steps: vec![step.clone(), step],
            fade: 0.5,
            spread: 0.0,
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

    /// Shows step `step` of part `part_index` standing still, to look at it while making it.
    /// The screen asks this again and again; once it stops, the effect plays on.
    pub const fn hold_step(&mut self, part_index: usize, step: usize) {
        self.programmer.held_step = Some(HeldStep {
            part_index,
            step,
            asked_at: self.now,
        });
    }

    /// Lets the effect play again.
    pub const fn play_steps(&mut self) {
        self.programmer.held_step = None;
    }

    /// The held step as an effect of its own, and its part.
    pub(crate) fn standing_effect(&self) -> Option<(usize, Effect)> {
        let held = self.programmer.held_step?;
        if self.now - held.asked_at > HELD_FOR {
            return None;
        }
        let effect = self.effect_of(held.part_index)?;
        let step = effect.steps.get(held.step)?.clone();
        let still = Effect {
            steps: vec![step],
            ..effect.clone()
        };
        Some((held.part_index, still))
    }

    /// Where each of these lights points for a position block.
    #[must_use]
    pub fn aims_for(&self, block: Block, ids: &[u32]) -> Vec<Aim> {
        let aim = |index: usize, id: &u32| match block {
            Block::Position(position) => Some(position_aim(position, self.across(*id))),
            Block::Palette(palette) => {
                let palette = self.show.palettes.get(palette)?;
                let same = palette.values.pan.zip(palette.values.tilt);
                aim_of(&palette.aims, index, ids.len()).or(same)
            }
            _ => None,
        };
        let aims = ids.iter().enumerate();
        aims.filter_map(|(index, id)| aim(index, id))
            .map(|aim| {
                let (right, front) = lean(aim);
                leaning(right, front)
            })
            .collect()
    }

    /// Where each light of `effect` points in step `index`.
    #[must_use]
    pub fn step_aims(&self, effect: &Effect, index: usize) -> Vec<Aim> {
        let count = effect.ids.len();
        let Some(step) = effect.steps.get(index) else {
            return vec![];
        };
        let own = |id: &u32| {
            let set = self.programmer.values.get(id);
            set.map_or((0.0, 0.0), |set| {
                (set.pan.unwrap_or(0.0), set.tilt.unwrap_or(0.0))
            })
        };
        let aim = |(at, id): (usize, &u32)| {
            let (pan, tilt) = aim_of(&step.aims, at, count).unwrap_or_else(|| own(id));
            let side = effect.order.side(at, count);
            (
                step.look.pan.unwrap_or(0.0).mul_add(side, pan),
                tilt + step.look.tilt.unwrap_or(0.0),
            )
        };
        effect.ids.iter().enumerate().map(aim).collect()
    }

    /// Keeps `aims` as the operator's own position; gives its number.
    pub fn keep_position(&mut self, aims: Vec<Aim>) -> Option<usize> {
        let (pan, tilt) = *aims.first()?;
        if self.show.palettes.len() >= MAX_PRESETS {
            self.warn(tr("90 own colours and positions is the most"));
            return None;
        }
        self.undo_push();
        let positions = self.show.palettes.iter().filter(|one| !one.is_colour());
        let name = format!("My position {}", positions.count() + 1);
        let values = PartialLook {
            pan: Some(pan),
            tilt: Some(tilt),
            ..PartialLook::default()
        };
        self.show.palettes.push(Palette { name, values, aims });
        self.changed();
        Some(self.show.palettes.len() - 1)
    }

    /// What at least one of these lights can do.
    #[must_use]
    pub fn ingredients_of(&self, ids: &[u32]) -> Vec<Ingredient> {
        let fixtures = ids.iter().filter_map(|id| self.show.fixture(*id));
        let kinds: Vec<_> = fixtures
            .filter_map(|fixture| self.show.fixture_type(&fixture.kind))
            .collect();
        let can = |one: &Ingredient| {
            let attr = one.attributes()[0];
            kinds.iter().any(|kind| can_change(kind, attr))
        };
        Ingredient::ALL.into_iter().filter(can).collect()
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
