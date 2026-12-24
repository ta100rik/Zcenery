//! An interlude: a short run of scenes between songs.

use super::{some, yes};
use crate::Scene;

use serde::{Deserialize, Serialize};

/// A mini .zong (D104): a few scenes in a row, each with a fade and a hold. `id` only in the
/// event's library; a song keeps its own copy.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Interlude {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    pub name: String,
    /// Always true: marks a .zong file as an interlude (file key "mini").
    #[serde(rename = "mini", default = "yes")]
    pub is_interlude: bool,
    /// Older files call them steps.
    #[serde(rename = "zcenes", default, alias = "steps", deserialize_with = "some")]
    pub scenes: Vec<Scene>,
}

impl Interlude {
    /// Seconds it takes: every fade and hold.
    #[must_use]
    pub fn len(&self) -> f64 {
        self.scenes.iter().map(|z| z.fade + z.hold).sum()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.scenes.is_empty()
    }

    /// A copy to keep in a song (without the library's id).
    #[must_use]
    pub fn copy(&self) -> Self {
        Self {
            id: None,
            ..self.clone()
        }
    }
}
