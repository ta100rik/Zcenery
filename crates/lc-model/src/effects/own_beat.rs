//! A beat of its own for one effect or special, beside the beat of the show.

use serde::{Deserialize, Serialize};

/// The slowest and fastest tempo a beat can have.
pub const BPM_RANGE: std::ops::RangeInclusive<f64> = 30.0..=300.0;

/// A beat tapped for one effect or special: it keeps this tempo, whatever the show's is.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct OwnBeat {
    bpm: f64,
    /// When its beat 0 was, in seconds since the program started; not kept in the file.
    #[serde(skip)]
    started_at: f64,
}

impl OwnBeat {
    /// A beat of `bpm` that is `beats` beats on its way at `now`.
    #[must_use]
    pub fn new(bpm: f64, beats: f64, now: f64) -> Self {
        let bpm = bpm.clamp(*BPM_RANGE.start(), *BPM_RANGE.end());
        Self {
            bpm,
            started_at: now - beats * 60.0 / bpm,
        }
    }

    /// Its tempo; one from a damaged file stays within what a beat can be.
    #[must_use]
    pub fn bpm(&self) -> f64 {
        self.bpm.clamp(*BPM_RANGE.start(), *BPM_RANGE.end())
    }

    /// Beats since its beat 0.
    #[must_use]
    pub fn beats(&self, now: f64) -> f64 {
        (now - self.started_at) * self.bpm() / 60.0
    }
}

#[cfg(test)]
#[path = "../../tests/effects/own_beat.rs"]
mod tests;
