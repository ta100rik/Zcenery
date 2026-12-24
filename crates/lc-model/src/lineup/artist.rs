//! An artist, their set, and the fixtures and groups they bring.

use super::some;
use crate::{FixtureType, Song, parse_clock};

use serde::{Deserialize, Serialize};

/// One of the artist's own fixtures: its type and group; `id` once the technician placed it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArtistFixture {
    #[serde(rename = "type")]
    pub kind: String,
    pub name: String,
    #[serde(default)]
    pub group: String,
    #[serde(default)]
    pub id: Option<u32>,
    /// In a `.zinger` file: the fixture type, so it opens on a console that lacks it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub def: Option<FixtureType>,
}

/// One of the artist's groups, and the venue group it plays with.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArtistGroup {
    pub name: String,
    #[serde(default)]
    pub merge: Option<String>,
}

/// One artist (`.zinger`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Artist {
    pub name: String,
    /// Start time, "21:30".
    #[serde(default)]
    pub slot: String,
    /// The next song starts by itself when one ends (else on a tap).
    #[serde(default)]
    pub auto: bool,
    /// The default mini .zong between songs (an id in the event's library).
    #[serde(rename = "trans", default)]
    pub interlude_id: Option<u32>,
    #[serde(default, deserialize_with = "some")]
    pub fixtures: Vec<ArtistFixture>,
    #[serde(default, deserialize_with = "some")]
    pub groups: Vec<ArtistGroup>,
    #[serde(rename = "zongs", default, deserialize_with = "some")]
    pub songs: Vec<Song>,
    /// Parts a newer Zcenery wrote that this one doesn't know: kept as they are, so
    /// saving here doesn't lose them.
    #[serde(flatten)]
    pub extra: crate::Extra,
}

impl Artist {
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self {
            extra: Default::default(),
            name: name.into(),
            slot: String::new(),
            auto: false,
            interlude_id: None,
            fixtures: vec![],
            groups: vec![],
            songs: vec![],
        }
    }

    /// Start time in seconds after midnight ("21:30"), 0 when not set.
    #[must_use]
    pub fn start(&self) -> f64 {
        parse_clock(&self.slot).unwrap_or(0.0)
    }
}
