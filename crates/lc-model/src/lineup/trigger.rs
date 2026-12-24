//! What moves a song on to its next scene.

use serde::{Deserialize, Serialize};

/// What moves a song on to a scene.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Trigger {
    /// The operator taps Go. A show from before 24 Dec 2026 can hold "tc", a scene on
    /// timecode; the console has no timecode any more, so that scene waits for Go.
    #[default]
    #[serde(alias = "tc")]
    Go,
    /// Seconds into the song.
    Time,
    /// A bar of the song (from its BPM, or the tapped tempo).
    Bar,
}

impl Trigger {
    pub const ALL: [Self; 3] = [Self::Go, Self::Time, Self::Bar];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Go => "Go",
            Self::Time => "Time",
            Self::Bar => "Bar",
        }
    }
}
