//! Restore mode (D220): for 10 seconds after the console starts, a Restore button (or R on a
//! keyboard) opens a window to bring back a show from a backup the console made at a start
//! (D207, `backups/` on the stick) or an earlier version saved automatically. No computer
//! needed, also when the show on the stick is broken. A restored show opens as the current
//! show and is saved as its newest version, so what was there before stays in its versions.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use eframe::egui::{self, RichText, Ui};
use lc_engine::{Engine, tr, trf};
use lc_model::Show;
use lc_widgets::theme::{BRAND, PROG, btn, dim, mono};

use crate::App;

/// How long the Restore button shows after the start.
pub const OFFER: Duration = Duration::from_secs(10);

/// Restore mode's state.
#[derive(Debug)]
pub struct RestoreUi {
    /// The Restore button is still to come: it starts counting at the first frame on screen.
    offer: bool,
    /// Until when the Restore button shows; None once it is gone.
    offer_until: Option<Instant>,
    /// The window is open.
    open: bool,
    /// What went wrong last.
    error: Option<String>,
}

impl RestoreUi {
    /// The button shows for [`OFFER`] from the first frame (the console), or never (Studio).
    #[must_use]
    pub fn new(console: bool) -> Self {
        Self {
            offer: console,
            offer_until: None,
            open: false,
            error: None,
        }
    }
}

/// A backup made at a start: its folder name (the date and time) and its shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Backup {
    pub name: String,
    pub shows: Vec<(String, PathBuf)>,
}

/// The backups in `root/backups`, newest first.
#[must_use]
pub fn backups(root: &Path) -> Vec<Backup> {
    let Ok(entries) = std::fs::read_dir(root.join("backups")) else {
        return vec![];
    };
    let mut list: Vec<Backup> = entries
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                return None;
            }
            let mut shows: Vec<(String, PathBuf)> = std::fs::read_dir(entry.path())
                .ok()?
                .flatten()
                .map(|show| show.path())
                .filter(|path| path.extension().is_some_and(|ext| ext == "zhow"))
                .map(|path| {
                    let stem = path
                        .file_stem()
                        .map(|stem| stem.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    (stem, path)
                })
                .collect();
            shows.sort();
            Some(Backup { name, shows })
        })
        .collect();
    list.sort_by(|a, b| b.name.cmp(&a.name));
    list
}

impl App {
    /// The Restore button in the first seconds, and the restore window.
    pub(crate) fn restore_ui(&mut self, ctx: &egui::Context, engine: &mut Engine) {
        if std::mem::take(&mut self.restore.offer) {
            self.restore.offer_until = Some(Instant::now() + OFFER);
        }
        if let Some(until) = self.restore.offer_until {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                self.restore.offer_until = None;
            } else {
                let key =
                    ctx.input(|i| i.key_pressed(egui::Key::R)) && !ctx.egui_wants_keyboard_input();
                let mut clicked = false;
                egui::Area::new(egui::Id::unique("restore-offer"))
                    .order(egui::Order::Tooltip)
                    .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -70.0])
                    .show(ctx, |ui| {
                        egui::Frame::popup(ui.style()).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(dim(tr("Show broken or gone?")));
                                clicked = btn(
                                    ui,
                                    trf("Restore… ({})", &[&left.as_secs().saturating_add(1)]),
                                    false,
                                    BRAND,
                                )
                                .clicked();
                            });
                        });
                    });
                if clicked || key {
                    crate::shell::log::line("restore mode");
                    self.restore.offer_until = None;
                    self.restore.open = true;
                }
                ctx.request_repaint_after(Duration::from_millis(250));
            }
        }
        if !self.restore.open {
            return;
        }
        let root = self.store.root().to_owned();
        let list = backups(&root);
        let versions = self.store.versions(&engine.show.name);
        let mut chosen: Option<(PathBuf, String)> = None;
        let response = egui::Modal::new(egui::Id::unique("restore")).show(ctx, |ui| {
            ui.set_width(640.0_f32.min(ctx.content_rect().width() - 40.0));
            ui.set_max_height(ctx.content_rect().height() - 60.0);
            ui.horizontal(|ui| {
                ui.heading(tr("Restore a show"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if btn(ui, tr("Close"), false, BRAND).clicked() {
                        self.restore.open = false;
                    }
                });
            });
            ui.label(dim(tr(
                "The restored show opens now; the show it replaces stays in its versions",
            )));
            if let Some(error) = &self.restore.error {
                ui.label(RichText::new(error).color(PROG));
            }
            ui.add_space(6.0);
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.label(RichText::new(tr("Backups made at a start")).strong());
                if list.is_empty() {
                    ui.label(dim(tr("No backups yet: the console makes one at every start when the shows changed")));
                }
                for backup in &list {
                    backups_row(ui, backup, &mut chosen);
                }
                ui.add_space(10.0);
                ui.label(
                    RichText::new(trf("Earlier versions of {}", &[&engine.show.name])).strong(),
                );
                if versions.len() < 2 {
                    ui.label(dim(tr("No earlier versions")));
                }
                egui::Grid::new("restore-versions")
                    .spacing([16.0, 4.0])
                    .show(ui, |ui| {
                        for (saved_at, path) in versions.iter().skip(1) {
                            ui.label(mono(saved_at, 13.0));
                            if btn(ui, tr("Restore"), false, BRAND).clicked() {
                                chosen = Some((path.clone(), saved_at.clone()));
                            }
                            ui.end_row();
                        }
                    });
            });
        });
        if response.should_close() {
            self.restore.open = false;
        }
        if let Some((path, from)) = chosen {
            self.restore_from(engine, &path, &from);
        }
    }

    /// Opens the show in `path` as the current show and saves it as its newest version.
    fn restore_from(&mut self, engine: &mut Engine, path: &Path, from: &str) {
        match std::fs::read_to_string(path)
            .map_err(|error| error.to_string())
            .and_then(|text| Show::open(&text).map_err(|error| error.to_string()))
        {
            Ok(show) => {
                crate::shell::log::line(&format!("restored {} from {from}", path.display()));
                self.open(engine, show, false);
                engine.changed();
                engine.say(&trf("{} restored from {}", &[&engine.show.name, &from]));
                self.restore.open = false;
                self.restore.error = None;
            }
            Err(error) => {
                self.restore.error = Some(trf("This one can't be opened: {}", &[&error]));
            }
        }
    }
}

/// One backup: its date and time, then a Restore button for each show in it.
fn backups_row(ui: &mut Ui, backup: &Backup, chosen: &mut Option<(PathBuf, String)>) {
    ui.label(mono(&backup.name, 13.0));
    egui::Grid::new(("restore-backup", &backup.name))
        .spacing([16.0, 4.0])
        .show(ui, |ui| {
            for (show, path) in &backup.shows {
                ui.label(format!("   {show}"));
                if btn(ui, tr("Restore"), false, BRAND).clicked() {
                    *chosen = Some((path.clone(), backup.name.clone()));
                }
                ui.end_row();
            }
        });
    ui.add_space(4.0);
}

#[cfg(test)]
#[path = "../../tests/console/restore.rs"]
mod tests;
