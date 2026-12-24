//! The console's settings, and the store the screens keep shows in.
//!
//! The store is a port ([`lc_core::ShowStore`]); on this console it is the file adapter
//! [`lc_store::FileStore`] (D178).

use std::sync::Arc;

use serde::{Deserialize, Serialize};

pub use lc_core::Place;

/// Console settings (D50), not part of a show.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub outputs: lc_io::Outputs,
    /// 1 = both screens in one window with a switch (D53), 2 = two windows, None = find out.
    pub screens: Option<u8>,
    /// The show that was open last; it opens again at start.
    pub last_show: Option<String>,
    /// Two windows: screen 1 on the second monitor and screen 2 on the first.
    pub swap: bool,
    /// The faders on screen 2 hidden, for more room above (one tap shows them again).
    #[serde(default)]
    pub hide_faders: bool,
    /// The faders shown in Build mode too. Off by default: building needs the room,
    /// and screen 1 has the fader slots to drop on (D81).
    #[serde(default)]
    pub build_faders: bool,
    /// The language on screen (D134): a code from `lc_engine::LANGS`; empty is English.
    pub lang: String,
    /// How the on-screen keyboard docks and how big its keys are (D164).
    #[serde(default)]
    pub keyboard: lc_widgets::keyboard::KeyboardPreferences,
    /// Zcenery Studio's window: the layout and its panels (D181).
    pub studio: StudioLayout,
    /// Layouts the user saved under a name, from the View menu (D181).
    pub layouts: Vec<(String, StudioLayout)>,
    /// Who uses Studio (D185); None until picked at the first start.
    pub role: Option<Role>,
    /// The fader wing's modules from left to right, by id (M9): learned once by a Go
    /// press on each, kept for the next start.
    pub wing_order: Vec<u64>,
    /// The monitor each touch panel works on, when chosen in Settings: sway's name for the
    /// panel to the monitor's make, model and serial. `zcenery-screens` reads it (os/config).
    pub touch: std::collections::BTreeMap<String, String>,
}

/// Who uses Zcenery Studio (D185): it decides the steps to a finished show.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Dj,
    Event,
    Venue,
    Designer,
}

/// How Zcenery Studio lays out its window (D181), chosen in the View menu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Layout {
    /// Menu bar, project tree, the stage in the middle, tools on the right, problems below.
    #[default]
    Workspace,
    /// The stage in this window and the tools in a second one, like the console's two screens.
    TwoWindows,
    /// The stage and the tools side by side, each half the window.
    SideBySide,
    /// Only the 3D stage.
    FocusStage,
    /// Screen 1 and 2 exactly as the console on the USB stick shows them.
    ConsolePreview,
}

/// Zcenery Studio's layout with its panels (D181).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StudioLayout {
    pub layout: Layout,
    /// The project tree on the left.
    pub project: bool,
    /// The tools (screen 2) on the right.
    pub tools: bool,
    /// The problems list below.
    pub problems: bool,
    /// Bigger text and buttons, for a touch screen or a screen far away.
    pub big: bool,
    /// The calm workspace (Zyad's pick, 21 Dec): the line-up and the tools in a strip
    /// under the stage, Problems as a badge in the status bar, no Cmd line until typing.
    /// On by default, also for settings saved before it existed.
    pub calm: bool,
}

impl Default for StudioLayout {
    fn default() -> Self {
        Self {
            layout: Layout::Workspace,
            project: true,
            tools: true,
            problems: true,
            big: false,
            calm: true,
        }
    }
}

/// The part of the settings that travels with a show (D89): where the DMX goes. The screens stay with the console.
#[derive(Serialize, Deserialize)]
pub struct ShowSetup {
    pub outputs: lc_io::Outputs,
}

/// Where the screens keep shows, versions and the settings: any [`lc_core::ShowStore`].
#[derive(Clone)]
pub struct Store(Arc<dyn lc_core::ShowStore>);

impl std::ops::Deref for Store {
    type Target = dyn lc_core::ShowStore;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

impl Store {
    /// The console's own storage on disk.
    #[must_use]
    pub fn new() -> Self {
        Self::with(lc_store::FileStore::new())
    }

    /// Any store, e.g. one in a test folder.
    #[must_use]
    pub fn with(store: impl lc_core::ShowStore + 'static) -> Self {
        Self(Arc::new(store))
    }

    #[must_use]
    pub fn settings(&self) -> Settings {
        self.0
            .settings_text()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save_settings(&self, settings: &Settings) {
        if let Ok(text) = serde_json::to_string_pretty(settings) {
            self.0.save_settings_text(&text);
        }
    }
}

impl Default for Store {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[path = "../../tests/shell/store.rs"]
mod tests;
