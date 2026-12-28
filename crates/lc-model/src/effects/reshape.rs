//! Changing an effect with steps by hand: moving, stretching and drawing it.

use crate::{Effect, Figure, MAX_STEPS};

/// Edges between steps catch on sixteenths of the cycle.
const CATCHES: f64 = 16.0;
/// How far round the colour wheel a new step is from the one before it, in degrees.
const NEXT_COLOUR: f64 = 60.0;
/// How many steps a drawn path becomes.
const DRAWN_STEPS: usize = 8;
/// The farthest a step can turn a light, in degrees.
const FARTHEST: f64 = 90.0;

impl Effect {
    /// Where each step starts, as a share (0 to 1) of the cycle, and the end of the last one.
    #[must_use]
    pub fn step_edges(&self) -> Vec<f64> {
        let total: f64 = self.steps.iter().map(|step| step.length).sum();
        let mut edge = 0.0;
        let mut edges = vec![0.0];
        for step in &self.steps {
            edge += step.length / total;
            edges.push(edge);
        }
        edges
    }

    /// Moves the edge between step `index` and the next to `share` of the cycle; the other
    /// steps stay as they are.
    pub fn move_edge(&mut self, index: usize, share: f64) {
        if index + 1 >= self.steps.len() {
            return;
        }
        let edges = self.step_edges();
        let (start, end) = (edges[index], edges[index + 2]);
        let shortest = ((end - start) / 4.0).min(1.0 / CATCHES);
        let caught = (share * CATCHES).round() / CATCHES;
        let edge = caught.clamp(start + shortest, end - shortest);
        let both = self.steps[index].length + self.steps[index + 1].length;
        let first = both * (edge - start) / (end - start);
        self.steps[index].length = first;
        self.steps[index + 1].length = both - first;
    }

    /// A new step after step `index`: another colour, and halfway to where the light goes next.
    pub fn add_step_after(&mut self, index: usize) {
        let before = self.steps.len();
        self.copy_step(index);
        if self.steps.len() == before {
            return;
        }
        let next = self.steps[(index + 2) % self.steps.len()].look;
        let new = &mut self.steps[index + 1].look;
        new.hue = new.hue.map(|hue| (hue + NEXT_COLOUR).rem_euclid(360.0));
        let halfway = |from: Option<f64>, to: Option<f64>| {
            let (from, to) = from.zip(to)?;
            Some((from + to) / 2.0)
        };
        new.pan = halfway(new.pan, next.pan);
        new.tilt = halfway(new.tilt, next.tilt);
    }

    /// Takes step `from` out of the row and puts it back at place `to`.
    pub fn move_step(&mut self, from: usize, to: usize) {
        if from < self.steps.len() && to < self.steps.len() {
            let step = self.steps.remove(from);
            self.steps.insert(to, step);
        }
    }

    /// Spreads its looks over `count` steps; each step keeps its time.
    pub fn stretch_to(&mut self, count: usize) {
        let before = self.steps.len();
        let count = count.min(MAX_STEPS);
        if before == 0 || count <= before {
            return;
        }
        let beats = self.beats_per_cycle();
        self.steps = (0..count)
            .map(|index| self.steps[index * before / count])
            .collect();
        self.beats = Some(beats * count as f64 / before as f64);
    }

    /// Lets the lights follow `figure`, `size` degrees to each side, with more steps when it
    /// needs them.
    pub fn follow(&mut self, figure: Figure, size: f64) {
        self.stretch_to(figure.steps());
        let count = self.steps.len() as f64;
        for (index, step) in self.steps.iter_mut().enumerate() {
            let (pan, tilt) = figure.point(index as f64 / count);
            step.look.pan = Some((pan * size).round());
            step.look.tilt = Some((tilt * size).round());
        }
    }

    /// Lets the lights follow a path drawn by hand, as points of pan and tilt.
    pub fn follow_drawn(&mut self, path: &[(f64, f64)]) {
        self.stretch_to(DRAWN_STEPS);
        let count = self.steps.len();
        for (index, (pan, tilt)) in evenly_along(path, count).into_iter().enumerate() {
            self.steps[index].look.pan = Some(pan.round());
            self.steps[index].look.tilt = Some(tilt.round());
        }
    }

    /// The path `times` as big and turned by `angle` (in radians). It stops growing where a
    /// light would turn too far.
    pub fn grow_and_turn(&mut self, times: f64, angle: f64) {
        let (sin, cos) = angle.sin_cos();
        let turned = self.steps.iter().map(|step| {
            let (pan, tilt) = (
                step.look.pan.unwrap_or(0.0) * times,
                step.look.tilt.unwrap_or(0.0) * times,
            );
            (pan * cos - tilt * sin, pan * sin + tilt * cos)
        });
        let turned: Vec<(f64, f64)> = turned.collect();
        let is_too_far = |(pan, tilt): &(f64, f64)| pan.abs().max(tilt.abs()) > FARTHEST;
        if turned.iter().any(is_too_far) {
            return;
        }
        for (step, (pan, tilt)) in self.steps.iter_mut().zip(turned) {
            step.look.pan = Some(pan);
            step.look.tilt = Some(tilt);
        }
    }
}

/// `count` points at equal distances along `path`, and back to its start.
fn evenly_along(path: &[(f64, f64)], count: usize) -> Vec<(f64, f64)> {
    let legs = path.iter().zip(path.iter().cycle().skip(1));
    let legs: Vec<_> = legs
        .map(|(from, to)| (*from, *to, (to.0 - from.0).hypot(to.1 - from.1)))
        .filter(|(_, _, distance)| *distance > 0.0)
        .collect();
    let whole: f64 = legs.iter().map(|(_, _, distance)| distance).sum();
    let point_at = |mut left: f64| {
        for (from, to, distance) in &legs {
            if left <= *distance {
                let share = left / distance;
                let between = |from: f64, to: f64| (to - from).mul_add(share, from);
                return Some((between(from.0, to.0), between(from.1, to.1)));
            }
            left -= distance;
        }
        None
    };
    (0..count)
        .filter_map(|index| point_at(whole * index as f64 / count as f64))
        .collect()
}

#[cfg(test)]
#[path = "../../tests/effects/reshape.rs"]
mod tests;
