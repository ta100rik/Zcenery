//! The parts a scene is made of: each fixture in one part.

use serde::{Deserialize, Serialize};

use crate::Effect;

/// One part of a scene being made: these fixtures, and the effect they run (if any).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ScenePart {
    pub name: String,
    pub ids: Vec<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fx: Option<Effect>,
    /// The effect's name, as the library calls it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub effect: String,
}

/// Gives `ids` their own part (D83): takes them out of every other part (a fixture is
/// in one part at most), drops parts left empty, and returns the index of their part.
pub fn assign_part(parts: &mut Vec<ScenePart>, ids: &[u32], name: &str) -> usize {
    let mut want = ids.to_vec();
    want.sort_unstable();
    want.dedup();
    for piece in parts.iter_mut() {
        let mut have = piece.ids.clone();
        have.sort_unstable();
        if have == want {
            continue;
        }
        piece.ids.retain(|id| !want.contains(id));
    }
    parts.retain(|piece| !piece.ids.is_empty());
    if let Some(index) = parts.iter().position(|piece| {
        let mut have = piece.ids.clone();
        have.sort_unstable();
        have == want
    }) {
        return index;
    }
    parts.push(ScenePart {
        name: name.to_owned(),
        ids: want,
        fx: None,
        effect: String::new(),
    });
    parts.len() - 1
}

/// Takes fixtures (that are deleted) out of every part; parts left empty go.
pub fn remove_from_parts(parts: &mut Vec<ScenePart>, ids: &[u32]) {
    for piece in parts.iter_mut() {
        piece.ids.retain(|i| !ids.contains(i));
        if let Some(effect) = &mut piece.fx {
            effect.ids.retain(|i| !ids.contains(i));
        }
    }
    parts.retain(|piece| !piece.ids.is_empty());
}
