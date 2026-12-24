//! The walk-in lights: the look while the audience comes in.

use serde::{Deserialize, Serialize};

use crate::PartialLook;

/// Walk-in and walk-out lamps (D138): the house and audience light of the venue. They have a
/// look of their own and are on as soon as the console starts, under the scenes, until the
/// operator turns them off.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WalkInLights {
    pub ids: Vec<u32>,
    #[serde(default)]
    pub look: PartialLook,
}

impl WalkInLights {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }
}
