//! A song and its scenes.

use super::{bpm, len, some};
use crate::{FogTimer, Interlude, Scene};

use serde::{Deserialize, Serialize};

/// One song (`.zong`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Song {
    pub name: String,
    #[serde(default = "bpm")]
    pub bpm: f64,
    /// Length in seconds.
    #[serde(default = "len")]
    pub len: f64,
    /// Bars follow the tempo the operator taps (D157).
    #[serde(default)]
    pub live: bool,
    /// The mini .zong that plays after it; None: the artist's default.
    #[serde(default)]
    pub out: Option<Interlude>,
    /// Notes for the operator, written in Studio and shown on the console when the song
    /// starts (D212), like "blinders on the drop".
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
    /// Fog and haze timers while it plays (D227); None: the hazers do what the scenes say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub smoke: Option<FogTimer>,
    #[serde(rename = "zcenes", default, deserialize_with = "some")]
    pub scenes: Vec<Scene>,
    /// Parts a newer Zcenery wrote that this one doesn't know: kept as they are, so
    /// saving here doesn't lose them.
    #[serde(flatten)]
    pub extra: crate::Extra,
}

impl Song {
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self {
            extra: Default::default(),
            name: name.into(),
            bpm: bpm(),
            len: len(),
            live: false,
            out: None,
            notes: String::new(),
            smoke: None,
            scenes: vec![],
        }
    }
}
