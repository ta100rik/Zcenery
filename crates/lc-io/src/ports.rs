//! This crate as the adapter for the application's ports (D178): the outputs take the DMX
//! frames.

use std::collections::BTreeMap;

use lc_core::{DmxOut, Frame};

use crate::{Link, lock};

/// The outputs (Art-Net, sACN, USB interfaces) as the engine's [`DmxOut`].
pub struct DmxPort(pub Link);

impl DmxOut for DmxPort {
    fn extra_universes(&self) -> Vec<u16> {
        lock(&self.0)
            .outputs
            .usb
            .iter()
            .map(|output| output.universe)
            .collect()
    }

    fn send(&self, frames: BTreeMap<u16, Frame>) {
        lock(&self.0).frames = frames;
    }
}
