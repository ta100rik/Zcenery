//! How the console stood when the show was saved (D89).

use crate::number_keys;

use serde::{Deserialize, Serialize};

use crate::{PartialLook, ScenePart};
use std::collections::BTreeMap;

/// How the console stood when the show was saved (D89): the grand master, the programmer,
/// the selection and Haze.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SavedState {
    #[serde(rename = "gm", default = "full")]
    pub grand_master: f64,
    /// The programmer: values set and not stored yet, and how they are made up (D83).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prog: Option<SavedProgrammer>,
    /// Selected fixtures, in the order they were selected.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sel: Vec<u32>,
    /// The Haze button (D84).
    #[serde(default, skip_serializing_if = "is_false")]
    pub haze: bool,
}

/// The programmer as saved: its values and parts.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SavedProgrammer {
    #[serde(default, deserialize_with = "number_keys")]
    pub values: BTreeMap<u32, PartialLook>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<ScenePart>,
}

pub(super) const fn is_false(flag: &bool) -> bool {
    !*flag
}

pub(super) const fn full() -> f64 {
    1.0
}

impl SavedState {
    /// Keeps only what fits this show: a level 0..1, fixtures that exist.
    #[must_use]
    pub fn fit(self, ids: &[u32]) -> Self {
        let known = |id: &u32| ids.contains(id);
        let prog = self.prog.map(|mut saved| {
            saved.values.retain(|id, _| known(id));
            for piece in &mut saved.parts {
                piece.ids.retain(known);
            }
            saved.parts.retain(|piece| !piece.ids.is_empty());
            saved
        });
        Self {
            grand_master: if self.grand_master.is_finite() {
                self.grand_master.clamp(0.0, 1.0)
            } else {
                0.0
            },
            prog: prog.filter(|saved| !saved.values.is_empty() || !saved.parts.is_empty()),
            sel: self.sel.into_iter().filter(known).collect(),
            haze: self.haze,
        }
    }
}
