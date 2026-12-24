//! Settings › System › Update (D208): a new app and wing firmware from a USB stick, signed
//! with Zcenery's release key (`lc_io::console_update`). After installing, the app stops and
//! the console starts it again: the new app runs on trial, and the console goes back to the
//! app before it if the new one doesn't run a minute in 3 starts (os/config `zcenery`).

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use eframe::egui::{RichText, Ui};
use lc_engine::{Engine, tr, trf};
use lc_io::console_update::{self, Offer};
use lc_widgets::theme::{BRAND, CUE, PROG, btn, dim};

use crate::App;

/// Where other USB sticks are mounted (os/config `zcenery-usb`).
const STICKS: &str = "/media";
const SURE: &str = "console-update";

/// An install running in its own thread: None until it is done.
type Job = Arc<Mutex<Option<Result<(), String>>>>;

/// The Update row's state.
#[derive(Debug, Default)]
pub struct UpdateUi {
    /// What the last look found: nothing, an update, or why it can't be used.
    found: Option<Option<Result<Offer, String>>>,
    /// An install running, then its result.
    job: Option<Job>,
}

impl App {
    fn system_dir(&self) -> PathBuf {
        self.store.root().join("system")
    }

    /// The Update row's contents.
    pub(crate) fn update_row(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let system = self.system_dir();
        if let Some(build) = console_update::installed(&system) {
            let how = match console_update::state(&system).as_deref() {
                Some("good") => tr("it stays"),
                _ => tr("on trial: it stays once it has run a minute"),
            };
            ui.label(dim(trf(
                "Runs update {} from a USB stick, {}",
                &[&build, &how],
            )));
        }
        if let Some(job) = self.update_ui.job.clone() {
            let done = job.lock().ok().and_then(|done| done.clone());
            match done {
                None => {
                    ui.label(RichText::new(tr("Installing the update…")).strong());
                    ui.ctx().request_repaint();
                }
                Some(Ok(())) => {
                    // The show is saved and the console comes back where it was (D200), with
                    // the new app.
                    self.save_now(engine);
                    crate::shell::log::line("zcenery update installed: starting the new app");
                    std::process::exit(0);
                }
                Some(Err(error)) => {
                    ui.label(RichText::new(error).color(PROG));
                    if btn(ui, tr("OK"), false, BRAND).clicked() {
                        self.update_ui.job = None;
                    }
                }
            }
            return;
        }
        if btn(ui, tr("Look for an update"), false, BRAND).clicked() {
            self.update_ui.found = Some(console_update::find(
                &[PathBuf::from(STICKS)],
                self.store.root(),
            ));
            self.confirm = None;
        }
        let Some(found) = self.update_ui.found.clone() else {
            return;
        };
        ui.add_space(4.0);
        match found {
            None => {
                ui.label(dim(tr(
                    "No update found. Put the zcenery-update folder at the top of a USB stick and plug it in",
                )));
            }
            Some(Err(error)) => {
                ui.label(RichText::new(error).color(PROG));
            }
            Some(Ok(offer)) => {
                ui.label(
                    RichText::new(trf(
                        "Update {} of {}, signed by Zcenery",
                        &[&offer.release.version, &offer.release.date],
                    ))
                    .strong()
                    .color(CUE),
                );
                for note in &offer.release.notes {
                    ui.label(dim(format!("• {note}")));
                }
                let sure = self.confirm.as_deref() == Some(SURE);
                let label = if sure {
                    tr("Sure? Tap again")
                } else {
                    tr("Install and start again")
                };
                if btn(ui, label, sure, if sure { PROG } else { BRAND }).clicked() {
                    if sure {
                        self.confirm = None;
                        let job: Job = Arc::new(Mutex::new(None));
                        self.update_ui.job = Some(Arc::clone(&job));
                        std::thread::spawn(move || {
                            let result = console_update::install(&offer, &system);
                            if let Ok(mut done) = job.lock() {
                                *done = Some(result);
                            }
                        });
                    } else {
                        self.confirm = Some(SURE.to_owned());
                    }
                }
            }
        }
    }
}
