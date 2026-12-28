//! A beat of its own per effect and per special: tapped on that one alone, so a strobe can
//! follow another beat than a wave. Without one they follow the beat of the show.

use crate::playback::beat::Taps;
use crate::{Engine, tr, trf};
use lc_model::{EFFECT_BPM, Effect, OwnBeat, Special};

/// What has a beat: the effect of a part of the programmer, or a special of the scene being
/// edited, by its index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BeatOf {
    Effect(usize),
    Special(usize),
}

/// A beat as the screens show it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeatNow {
    pub bpm: f64,
    /// Where in the beat it is, 0 to 1.
    pub phase: f64,
    /// Tapped for this one alone; else it follows the beat of the show.
    pub own: bool,
}

/// The taps on one effect or special.
#[derive(Default)]
pub struct OwnTaps {
    of: Option<BeatOf>,
    taps: Taps,
}

/// The shortest and longest cycle of an effect, in beats.
const CYCLE_BEATS: std::ops::RangeInclusive<f64> = 0.25..=64.0;

impl Engine {
    /// A tap on the beat of one effect or special; the rest keep theirs.
    pub fn tap_own_beat(&mut self, of: BeatOf) {
        if self.own_taps.of != Some(of) {
            self.own_taps = OwnTaps {
                of: Some(of),
                taps: Taps::default(),
            };
        }
        let Some(bpm) = self.own_taps.taps.tap(self.now) else {
            return self.say(tr("Tap again on the beat"));
        };
        self.set_own_beat(of, Some(bpm));
        self.say(&trf("{} BPM for this effect only", &[&bpm]));
    }

    /// Lets one effect or special follow the beat of the show again.
    pub fn follow_the_beat(&mut self, of: BeatOf) {
        self.own_taps = OwnTaps::default();
        self.set_own_beat(of, None);
        self.say(tr("This effect follows the beat of the show"));
    }

    /// The beat one effect or special runs on now.
    #[must_use]
    pub fn beat_of(&self, of: BeatOf) -> BeatNow {
        match self.own_beat(of) {
            Some(beat) => BeatNow {
                bpm: beat.bpm(),
                phase: beat.beats(self.now).rem_euclid(1.0),
                own: true,
            },
            None => BeatNow {
                bpm: self.bpm(),
                phase: self.beat_phase(),
                own: false,
            },
        }
    }

    /// Beats one cycle of the effect of part `part_index` takes.
    #[must_use]
    pub fn effect_beats(&self, part_index: usize) -> Option<f64> {
        self.programmer_fx(part_index).map(Effect::beats_per_cycle)
    }

    /// Makes the effect of part `part_index` take twice as many beats a cycle, or half.
    pub fn effect_slower(&mut self, part_index: usize, slower: bool) {
        let Some(beats) = self.effect_beats(part_index) else {
            return;
        };
        let changed = if slower { beats * 2.0 } else { beats / 2.0 };
        if !CYCLE_BEATS.contains(&changed) {
            return;
        }
        self.undo_push();
        if let Some(effect) = self.programmer_fx_mut(part_index) {
            effect.beats = Some(changed);
        }
    }

    /// Seconds on the clock `effect` runs on: its own beat's, else the show's.
    pub(crate) fn clock_of(&self, effect: &Effect) -> f64 {
        effect.own_beat.map_or(self.tempo.effects_clock, |beat| {
            beat.beats(self.now) * 60.0 / EFFECT_BPM
        })
    }

    fn own_beat(&self, of: BeatOf) -> Option<OwnBeat> {
        match of {
            BeatOf::Effect(part_index) => self.programmer_fx(part_index)?.own_beat,
            BeatOf::Special(index) => self.specials.being_edited.get(index)?.own_beat,
        }
    }

    fn set_own_beat(&mut self, of: BeatOf, bpm: Option<f64>) {
        match of {
            BeatOf::Effect(part_index) => self.set_effect_beat(part_index, bpm),
            BeatOf::Special(index) => self.set_special_beat(index, bpm),
        }
    }

    /// The effect goes on where its wave was, on a whole beat: the tap.
    fn set_effect_beat(&mut self, part_index: usize, bpm: Option<f64>) {
        let Some(effect) = self.programmer_fx(part_index) else {
            return;
        };
        let beats = (self.clock_of(effect) * EFFECT_BPM / 60.0).round();
        let was_tapped = effect.own_beat.is_some();
        // One undo step for a row of taps.
        if was_tapped != bpm.is_some() {
            self.undo_push();
        }
        let now = self.now;
        if let Some(effect) = self.programmer_fx_mut(part_index) {
            effect.own_beat = bpm.map(|bpm| OwnBeat::new(bpm, beats, now));
        }
    }

    /// The special starts again on the tap, so its new beat shows at once.
    fn set_special_beat(&mut self, index: usize, bpm: Option<f64>) {
        let Some(special) = self.specials.being_edited.get(index).cloned() else {
            return;
        };
        let changed = Special {
            own_beat: bpm.map(|bpm| OwnBeat::new(bpm, 0.0, self.now)),
            ..special
        };
        self.special_set(index, Some(changed));
    }

    fn programmer_fx(&self, part_index: usize) -> Option<&Effect> {
        self.programmer.parts.get(part_index)?.fx.as_ref()
    }

    fn programmer_fx_mut(&mut self, part_index: usize) -> Option<&mut Effect> {
        self.programmer.parts.get_mut(part_index)?.fx.as_mut()
    }
}

#[cfg(test)]
#[path = "../../tests/playback/own_beat.rs"]
mod tests;
