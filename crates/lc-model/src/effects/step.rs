//! Effects built from steps: each step says how the lights look, and the effect goes from
//! one to the next and round again. Any attributes can change together.

use serde::{Deserialize, Serialize};

use crate::{Aim, Attribute, Effect, FixtureLook, PartialLook, Shape};

/// The most steps one effect can have.
pub const MAX_STEPS: usize = 16;
/// The most directions one step keeps.
const MOST_AIMS: usize = 512;

/// One step. Brightness, colour and zoom are how the light is; pan and tilt are how far it
/// turns from where it points.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Step {
    #[serde(default, skip_serializing_if = "PartialLook::is_empty")]
    pub look: PartialLook,
    /// Where the lights point, spread over them; empty = where the scene points them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aims: Vec<Aim>,
    /// How much of its time goes to getting here, 0 to 1; `None` = as the effect says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fade: Option<f64>,
    /// How long it lasts, against the other steps.
    #[serde(default = "one")]
    pub length: f64,
}

const fn one() -> f64 {
    1.0
}

impl Step {
    #[must_use]
    pub const fn new(look: PartialLook) -> Self {
        Self {
            look,
            aims: vec![],
            fade: None,
            length: 1.0,
        }
    }
}

/// What an effect goes between at a moment: from step `from` to step `to`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Between {
    pub from: usize,
    pub to: usize,
    /// How far it is on its way, 0 to 1.
    pub done: f64,
}

/// A point of a wave: the heights (0 to 1) of its first and second attribute, and its length.
type WavePoint = ([f64; 2], f64);

/// A path for the light to follow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Figure {
    Line,
    Circle,
    Eight,
}

impl Figure {
    /// The fewest steps that draw it.
    #[must_use]
    pub const fn steps(self) -> usize {
        match self {
            Self::Line => 2,
            Self::Circle => 4,
            Self::Eight => 8,
        }
    }

    /// Where the light is, `share` (0 to 1) of the way round: pan and tilt, -1 to 1.
    #[must_use]
    pub fn point(self, share: f64) -> (f64, f64) {
        let angle = share * std::f64::consts::TAU;
        match self {
            Self::Line => (angle.cos(), 0.0),
            Self::Circle => (angle.cos(), angle.sin()),
            Self::Eight => (angle.sin(), (2.0 * angle).sin() * 0.6),
        }
    }
}

impl Effect {
    /// The attributes its steps change; for an effect without steps, those its wave moves.
    #[must_use]
    pub fn attributes(&self) -> Vec<Attribute> {
        if self.steps.is_empty() {
            return std::iter::once(self.attr).chain(self.with).collect();
        }
        Attribute::ALL
            .into_iter()
            .filter(|attr| self.changes(*attr))
            .collect()
    }

    /// True when one of its steps sets `attr`.
    #[must_use]
    pub fn changes(&self, attr: Attribute) -> bool {
        let turns = matches!(attr, Attribute::Pan | Attribute::Tilt);
        self.steps
            .iter()
            .any(|step| step.look.get(attr).is_some() || (turns && !step.aims.is_empty()))
    }

    /// How much of step `index` goes to getting there: 0 snaps, 1 never stands still.
    #[must_use]
    pub fn fade_to(&self, index: usize) -> f64 {
        let own = self.steps.get(index).and_then(|step| step.fade);
        own.unwrap_or(self.fade)
    }

    /// How many beats step `index` takes.
    #[must_use]
    pub fn step_beats(&self, index: usize) -> f64 {
        let total: f64 = self.steps.iter().map(|step| step.length).sum();
        self.beats_per_cycle() * self.steps[index].length / total
    }

    /// Lets step `index` take `beats`; the other steps keep their time.
    pub fn set_step_beats(&mut self, index: usize, beats: f64) {
        let all: Vec<f64> = (0..self.steps.len())
            .map(|at| self.step_beats(at))
            .collect();
        for (step, now) in self.steps.iter_mut().zip(all) {
            step.length = now;
        }
        self.steps[index].length = beats;
        self.beats = Some(self.steps.iter().map(|step| step.length).sum());
    }

    /// Takes step `from` out of the row and puts it back at place `to`.
    pub fn move_step(&mut self, from: usize, to: usize) {
        if from < self.steps.len() && to < self.steps.len() {
            let step = self.steps.remove(from);
            self.steps.insert(to, step);
        }
    }

    /// Where an effect with steps is at `phase` (0 to 1) of its cycle.
    #[must_use]
    pub fn between(&self, phase: f64) -> Option<Between> {
        let total: f64 = self.steps.iter().map(|step| step.length).sum();
        let mut left = phase.rem_euclid(1.0) * total;
        let last = self.steps.len().checked_sub(1)?;
        for (to, step) in self.steps.iter().enumerate() {
            if left < step.length || to == last {
                let share = (left / step.length).clamp(0.0, 1.0);
                let fade = self.fade_to(to);
                let done = if fade > 0.0 {
                    (share / fade).min(1.0)
                } else {
                    1.0
                };
                let from = to.checked_sub(1).unwrap_or(last);
                return Some(Between { from, to, done });
            }
            left -= step.length;
        }
        None
    }

    /// One more step after `index`, a copy of it; the others keep their time.
    pub fn copy_step(&mut self, index: usize) {
        let count = self.steps.len();
        if count >= MAX_STEPS || index >= count {
            return;
        }
        self.keep_step_time(count + 1);
        self.steps.insert(index + 1, self.steps[index].clone());
    }

    /// Takes step `index` out; an effect keeps at least two.
    pub fn remove_step(&mut self, index: usize) {
        let count = self.steps.len();
        if count <= 2 || index >= count {
            return;
        }
        self.keep_step_time(count - 1);
        self.steps.remove(index);
    }

    fn keep_step_time(&mut self, new_count: usize) {
        let beats = self.beats_per_cycle();
        self.beats = Some(beats * new_count as f64 / self.steps.len() as f64);
    }

    /// Lets the lights follow `figure` around where the scene points them, `size` degrees to
    /// each side, with more steps when it needs them.
    pub fn follow(&mut self, figure: Figure, size: f64) {
        self.stretch_to(figure.steps());
        let count = self.steps.len() as f64;
        for (index, step) in self.steps.iter_mut().enumerate() {
            let (pan, tilt) = figure.point(index as f64 / count);
            step.look.pan = Some((pan * size).round());
            step.look.tilt = Some((tilt * size).round());
            step.aims.clear();
        }
    }

    /// Spreads its looks over at least `count` steps; each step keeps its time.
    fn stretch_to(&mut self, count: usize) {
        let before = self.steps.len();
        if count > before {
            self.keep_step_time(count);
            self.steps = (0..count)
                .map(|index| self.steps[index * before / count].clone())
                .collect();
        }
    }

    /// The same effect in steps, to change it by hand, for `count` lights. `None` for one no
    /// steps can make: random values, and a fan.
    #[must_use]
    pub fn in_steps(&self, count: usize) -> Option<Self> {
        if !self.steps.is_empty() {
            return Some(self.clone());
        }
        let (waves, fade) = self.wave_in_points(count)?;
        let steps = waves
            .iter()
            .map(|(wave, length)| Step {
                length: *length,
                ..Step::new(self.look_at(*wave))
            })
            .collect();
        Some(Self {
            attr: self.attr,
            shape: Shape::Sine,
            with: None,
            size: 0.0,
            beats: Some(self.beats_per_cycle()),
            steps,
            fade,
            ..self.clone()
        })
    }

    /// The wave as points: its height (and that of the second attribute), how long each
    /// lasts, and how much of that is fading.
    fn wave_in_points(&self, count: usize) -> Option<(Vec<WavePoint>, f64)> {
        let both = |height: f64| [height, height];
        // Half the colour wheel to each side: two points would be the same colour.
        let round_the_wheel = self.attr == Attribute::Hue && self.size > 90.0;
        Some(match self.shape {
            Shape::Sine if self.with.is_some() || round_the_wheel => {
                let count = if round_the_wheel { 8 } else { 4 };
                let height = |share: f64| (share * std::f64::consts::TAU).sin().mul_add(0.5, 0.5);
                let points = (0..count)
                    .map(|index| f64::from(index) / f64::from(count))
                    .map(|share| ([height(share), height(share - 0.25)], 1.0))
                    .collect();
                (points, 1.0)
            }
            Shape::Sine | Shape::Bounce => (vec![(both(1.0), 1.0), (both(0.0), 1.0)], 1.0),
            Shape::Square => (vec![(both(1.0), 1.0), (both(0.0), 1.0)], 0.0),
            Shape::Pulse => (vec![(both(1.0), 0.15), (both(0.0), 0.85)], 0.0),
            Shape::Saw if round_the_wheel => {
                let points = (0..6).map(|index| (both(f64::from(index) / 6.0), 1.0));
                (points.collect(), 1.0)
            }
            Shape::Saw => (vec![(both(1.0), 0.98), (both(0.0), 0.02)], 1.0),
            Shape::Chase => {
                let dark = self.order.place(0, count).turns.max(2) - 1;
                (vec![(both(1.0), 1.0), (both(0.0), dark as f64)], 0.0)
            }
            Shape::Random | Shape::Fan => return None,
        })
    }

    /// The look its wave makes at these heights (0 to 1) of its first and second attribute.
    fn look_at(&self, heights: [f64; 2]) -> PartialLook {
        let mut look = PartialLook::default();
        for (attr, height) in std::iter::once(self.attr).chain(self.with).zip(heights) {
            let swing = self.size * height.mul_add(2.0, -1.0);
            let value = match attr {
                Attribute::Dim => self.size * height,
                Attribute::Pan | Attribute::Tilt => swing,
                _ => {
                    let set = self.base.and_then(|base| base.get(attr));
                    set.unwrap_or_else(|| FixtureLook::default().get(attr)) + swing
                }
            };
            look.set(attr, attr.clamp(value));
        }
        // A colour without saturation is white.
        if look.hue.is_some() {
            look.sat = Some(self.base.and_then(|base| base.sat).unwrap_or(100.0));
        }
        look
    }

    /// Its steps as they can be played, whatever the file said.
    #[must_use]
    pub fn cleaned(mut self) -> Self {
        self.steps.truncate(MAX_STEPS);
        for step in &mut self.steps {
            step.length = step.length.clamp(0.01, 64.0);
            step.fade = step.fade.map(|fade| fade.clamp(0.0, 1.0));
            step.aims.truncate(MOST_AIMS);
        }
        self.fade = self.fade.clamp(0.0, 1.0);
        self
    }
}

#[cfg(test)]
#[path = "../../tests/effects/step.rs"]
mod tests;
