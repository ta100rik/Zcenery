//! The ports: what the application asks of the outside world, without saying how.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use lc_engine::tr;

/// One DMX universe: 512 channel values.
pub type Frame = [u8; 512];

/// Where a show lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Internal,
    Usb,
}

impl Place {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Internal => tr("This console"),
            Self::Usb => tr("USB stick"),
        }
    }
}

/// Shows, their building blocks, versions and the settings, kept somewhere (D48, D103).
pub trait ShowStore: Send + Sync {
    /// The name shown for a place.
    fn place_name(&self, place: Place) -> String;
    /// The app's own data folder (shows, versions, settings, logs).
    fn root(&self) -> &Path;
    /// The folder of a place; None when no USB stick is in.
    fn dir(&self, place: Place) -> Option<PathBuf>;
    /// Show names in a place, A to Z.
    fn shows(&self, place: Place) -> Vec<String>;
    /// The line-up's building blocks in a place, as (name, extension).
    fn blocks(&self, place: Place) -> Vec<(String, String)>;
    /// Writes the show's paperwork PDF (D179); returns where.
    ///
    /// # Errors
    /// No stick, a full disk or a read-only stick.
    fn save_paperwork(&self, place: Place, name: &str, pdf: &[u8]) -> Result<PathBuf, String>;
    /// # Errors
    /// No stick, a full disk or a read-only stick.
    fn save_block(&self, place: Place, name: &str, ext: &str, text: &str) -> Result<(), String>;
    /// # Errors
    /// The file is gone or can't be read.
    fn load_block(&self, place: Place, name: &str, ext: &str) -> Result<String, String>;
    /// # Errors
    /// No stick, a full disk or a read-only stick.
    fn save(&self, place: Place, name: &str, text: &str) -> Result<(), String>;
    /// # Errors
    /// The file is gone or can't be read.
    fn load(&self, place: Place, name: &str) -> Result<String, String>;
    /// # Errors
    /// The file can't be removed.
    fn delete(&self, place: Place, name: &str) -> Result<(), String>;
    /// Saves the show internally and keeps it as a new version.
    ///
    /// # Errors
    /// The disk is full or read-only.
    fn autosave(&self, name: &str, stamp: &str, text: &str) -> Result<(), String>;
    /// Versions of a show, newest first, as (time stamp, where).
    fn versions(&self, name: &str) -> Vec<(String, PathBuf)>;
    /// The console's settings as text, if there are any.
    fn settings_text(&self) -> Option<String>;
    /// Keeps the console's settings.
    fn save_settings_text(&self, text: &str);
}

/// Where the DMX frames go: Art-Net, sACN, USB interfaces (D6, D43).
pub trait DmxOut: Send + 'static {
    /// Universes the outputs send on top of the show's own (a USB interface's universe).
    fn extra_universes(&self) -> Vec<u16>;
    /// The newest frame of every universe.
    fn send(&self, frames: BTreeMap<u16, Frame>);
}

/// The fader wing (M9): what it did since last asked, and what it should show.
pub trait WingPort: Send + 'static {
    /// Whether a wing is plugged in.
    fn connected(&self) -> bool;
    /// What the wing did since the last call, oldest first.
    fn events(&mut self) -> Vec<lc_wing::midi::Event>;
    /// Motors and lights for the wing.
    fn send(&mut self, commands: &[lc_wing::midi::Command]);
    /// A controller with its own fixed row of faders, such as a Behringer X-Touch (D238):
    /// how many faders it has, the master last. Its strips are numbered 0, 1, 2… from the
    /// left, and there are no modules to place. None (the default): the Zcenery wing, whose
    /// fader modules report themselves.
    fn faders(&self) -> Option<u8> {
        None
    }
}
