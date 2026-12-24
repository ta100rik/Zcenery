//! The first-start self check of a Raspberry Pi console (D221): `zcenery-selfcheck` (os/config)
//! checks both HDMI outputs, USB DMX and touch before the app starts and writes the result to
//! `$XDG_RUNTIME_DIR/zcenery-selfcheck.json`; the console shows it once, as pass or fail.

use std::path::PathBuf;

use eframe::egui::{self, RichText};
use lc_engine::{tr, trf};
use lc_widgets::theme::{BRAND, CUE, PROG, btn, dim};
use serde::Deserialize;

use crate::App;

/// One check.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Check {
    /// "HDMI 1", "HDMI 2", "USB DMX" or "Touch".
    pub name: String,
    pub ok: bool,
    /// What was found.
    pub what: String,
}

/// The self check's result.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct SelfCheck {
    pub checks: Vec<Check>,
}

fn file() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map_or_else(|| PathBuf::from("/tmp"), PathBuf::from)
        .join("zcenery-selfcheck.json")
}

/// The result of this start's self check, if there was one. The file is removed, so it shows
/// only once.
#[must_use]
pub fn take() -> Option<SelfCheck> {
    let path = file();
    let text = std::fs::read_to_string(&path).ok()?;
    std::fs::remove_file(&path).ok();
    serde_json::from_str(&text).ok()
}

/// What to do when a check fails.
fn hint(name: &str) -> String {
    match name {
        "USB DMX" => {
            tr("No USB DMX interface found: plug one in, or use Art-Net or sACN").to_owned()
        }
        "Touch" => {
            tr("No touch panel found: plug in the screen's USB cable, or use a mouse").to_owned()
        }
        hdmi => trf(
            "No screen found on {}: check the cable and that the screen is on",
            &[&hdmi],
        ),
    }
}

impl App {
    /// The self check's result, over everything else until OK.
    pub(crate) fn selfcheck_ui(&mut self, ctx: &egui::Context) {
        let Some(result) = self.selfcheck.clone() else {
            return;
        };
        let passed = result.checks.iter().all(|check| check.ok);
        egui::Modal::new(egui::Id::unique("selfcheck")).show(ctx, |ui| {
            ui.set_width(560.0);
            ui.heading(tr("Self check"));
            ui.label(
                RichText::new(if passed {
                    tr("Everything works")
                } else {
                    tr("Something is missing: the console works, but check this")
                })
                .strong()
                .color(if passed { CUE } else { PROG }),
            );
            ui.add_space(8.0);
            for check in &result.checks {
                ui.horizontal_top(|ui| {
                    ui.label(
                        RichText::new(if check.ok { "✔" } else { "✖" })
                            .size(20.0)
                            .color(if check.ok { CUE } else { PROG }),
                    );
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&check.name).strong());
                        if check.ok {
                            ui.label(dim(&check.what));
                        } else {
                            ui.label(dim(hint(&check.name)));
                        }
                    });
                });
                ui.add_space(4.0);
            }
            ui.label(dim(tr("Also on the card: logs/selfcheck.txt")));
            ui.add_space(6.0);
            if btn(ui, tr("OK"), false, BRAND).clicked() {
                self.selfcheck = None;
            }
        });
    }
}

#[cfg(test)]
#[path = "../../tests/console/selfcheck.rs"]
mod tests;
