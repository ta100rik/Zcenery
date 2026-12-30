//! Your own colours and positions (palettes).

use serde::{Deserialize, Serialize};

use crate::PartialLook;

/// The operator's own colour or position, one tap to put it on the selection.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Palette {
    pub name: String,
    pub values: PartialLook,
    /// A position where each light has its own direction, spread over the lights.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aims: Vec<crate::Aim>,
}

impl Palette {
    /// A colour palette (else a position one).
    #[must_use]
    pub const fn is_colour(&self) -> bool {
        self.values.hue.is_some() || self.values.sat.is_some()
    }
}
