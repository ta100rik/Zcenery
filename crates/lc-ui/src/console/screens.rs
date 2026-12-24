//! The screens and touch panels in Settings › Screens & wing: which monitor is screen 1 and 2,
//! and which screen each touch panel works on, for when the console's own guess is wrong.
//! `zcenery-screens` (the OS, os/config) finds them, writes what it found to
//! `$XDG_RUNTIME_DIR/zcenery-screens.json` and maps each touch panel; a choice made here goes
//! into the settings (`touch`), and the page runs `zcenery-screens` again to apply it.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui::{RichText, Ui};
use lc_engine::{tr, trf};
use lc_widgets::theme::{BRAND, btn, dim, mono};
use serde::Deserialize;

use crate::App;
use crate::shared::tools::settings::row;

/// What `zcenery-screens` found.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Found {
    /// The screens in order: screen 1, then screen 2.
    pub screens: Vec<Screen>,
    /// The touch panels.
    pub touch: Vec<Panel>,
}

/// A monitor.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Screen {
    /// Where it is plugged in (eDP-1, HDMI-A-1).
    pub name: String,
    /// Make, model and serial: the same monitor on any port.
    pub id: String,
    /// Make and model, to show.
    pub label: String,
    /// Width x height.
    pub size: String,
    /// 1 or 2.
    pub number: u8,
}

/// A touch panel.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Panel {
    /// Sway's name for it, the key in the settings.
    pub id: String,
    /// Its own name.
    pub name: String,
    /// "built-in" or "external".
    #[serde(rename = "where")]
    pub place: String,
    /// The screen (port) it works on now.
    pub screen: String,
    /// On that screen because it was chosen here.
    pub chosen: bool,
}

/// The page's view of the screens, read again now and then while it is open.
#[derive(Debug, Default)]
pub struct ScreenSetup {
    found: Option<Found>,
    read: Option<Instant>,
}

fn state_file() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map_or_else(|| PathBuf::from("/tmp"), PathBuf::from)
        .join("zcenery-screens.json")
}

impl ScreenSetup {
    /// What was found, read again when it is older than a second (a screen plugged in, or the
    /// result of a choice).
    fn found(&mut self) -> Option<&Found> {
        if self
            .read
            .is_none_or(|read| read.elapsed() > Duration::from_secs(1))
        {
            self.read = Some(Instant::now());
            self.found = std::fs::read_to_string(state_file())
                .ok()
                .and_then(|text| serde_json::from_str(&text).ok());
        }
        self.found.as_ref()
    }
}

/// Puts the screens and touch right again, with the new choice; in the background, as it asks
/// sway and udev about every panel.
fn apply() {
    std::thread::spawn(|| {
        if let Err(err) = std::process::Command::new("zcenery-screens").status() {
            crate::shell::log::line(&format!("zcenery-screens did not run: {err}"));
        }
    });
}

impl App {
    /// The Monitors and Touch rows. Nothing when the console did not start from its stick
    /// (no `zcenery-screens`).
    pub(crate) fn screen_rows(&mut self, ui: &mut Ui) {
        let Some(found) = self.screen_setup.found().cloned() else {
            return;
        };
        row(ui, tr("Monitors"), tr("Found by the console now"), |ui| {
            for screen in &found.screens {
                ui.label(
                    RichText::new(trf("Monitor {}: {}", &[&screen.number, &screen.label])).strong(),
                );
                ui.label(mono(format!("{} · {}", screen.name, screen.size), 12.5));
                ui.add_space(4.0);
            }
            if found.screens.is_empty() {
                ui.label(dim(tr("None found")));
            }
        });
        let mut choice: Option<(String, Option<String>)> = None;
        let chosen_now = self.settings.touch.clone();
        row(
            ui,
            tr("Touch"),
            tr(
                "The monitor each touch panel works on. Auto: a built-in panel on monitor 1, a plugged-in one on monitor 2",
            ),
            |ui| {
                if found.touch.is_empty() {
                    ui.label(dim(tr("No touch panel found: mouse and keyboard only")));
                }
                for panel in &found.touch {
                    let on = found
                        .screens
                        .iter()
                        .find(|screen| screen.name == panel.screen);
                    ui.label(RichText::new(&panel.name).strong());
                    ui.label(dim(match on {
                        Some(screen) => trf(
                            "Works on monitor {} ({}) now",
                            &[&screen.number, &screen.label],
                        ),
                        None => tr("Works on no monitor now").to_owned(),
                    }));
                    let chosen = chosen_now.get(&panel.id);
                    ui.horizontal(|ui| {
                        if btn(ui, tr("Auto"), chosen.is_none(), BRAND).clicked()
                            && chosen.is_some()
                        {
                            choice = Some((panel.id.clone(), None));
                        }
                        for screen in &found.screens {
                            let this = chosen == Some(&screen.id);
                            if btn(ui, trf("Monitor {}", &[&screen.number]), this, BRAND).clicked()
                                && !this
                            {
                                choice = Some((panel.id.clone(), Some(screen.id.clone())));
                            }
                        }
                    });
                    ui.add_space(4.0);
                }
            },
        );
        if let Some((panel, screen)) = choice {
            match screen {
                Some(screen) => self.settings.touch.insert(panel, screen),
                None => self.settings.touch.remove(&panel),
            };
            self.store.save_settings(&self.settings);
            apply();
            // Read the result as soon as it is there.
            self.screen_setup.read = None;
        }
    }
}

#[cfg(test)]
#[path = "../../tests/console/screens.rs"]
mod tests;
