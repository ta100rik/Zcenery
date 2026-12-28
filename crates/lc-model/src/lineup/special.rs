//! Specials: effect faders, special scenes and blackout except the door.

use crate::{OwnBeat, PartialLook};

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What a special does (D158), on top of the scene, for a few beats.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SpecialKind {
    /// White flashes, four a beat.
    Strobe,
    /// Everything full white, fading into the scene.
    Blinder,
    /// Dark, then the scene hits.
    Blackout,
    /// The moving heads swing across the stage and back.
    Sweep,
    /// One fixture after the other, two a beat.
    Chase,
    /// A flash from the middle out to the sides.
    Burst,
    /// A small scene of its own (D173): its fixtures take its look over the playing scene
    /// while it is on (a performer running to the front lit up); every other fixture keeps
    /// the scene. On until it is tapped off, or as high as its fader.
    Look,
}

/// Every special, in the order of the picker.
pub const SPECIALS: [SpecialKind; 6] = [
    SpecialKind::Strobe,
    SpecialKind::Blinder,
    SpecialKind::Blackout,
    SpecialKind::Sweep,
    SpecialKind::Chase,
    SpecialKind::Burst,
];

/// A scene's special (D160): what it does, for how many beats, on which fixtures (a group,
/// else these; neither: every lamp), and whether the scene's Go plays it too.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Special {
    pub kind: SpecialKind,
    #[serde(default = "four")]
    pub beats: u32,
    /// Its own beat; none: it follows the beat of the show.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own_beat: Option<OwnBeat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grp: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ids: Vec<u32>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub go: bool,
    /// A look special's name (D173), shown on its pad.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// A look special's values per fixture (D173): those fixtures take them over the scene.
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        deserialize_with = "crate::number_keys"
    )]
    pub look: BTreeMap<u32, PartialLook>,
}

impl Special {
    /// A special of `kind` on every lamp, four beats, not on Go.
    #[must_use]
    pub const fn new(kind: SpecialKind) -> Self {
        Self {
            kind,
            beats: 4,
            own_beat: None,
            grp: None,
            ids: vec![],
            go: false,
            name: String::new(),
            look: BTreeMap::new(),
        }
    }

    /// True for a small scene of its own (D173), as against an effect kind.
    #[must_use]
    pub const fn is_look(&self) -> bool {
        matches!(self.kind, SpecialKind::Look)
    }
}

const fn four() -> u32 {
    4
}
