//! Play live: starts Zcenery Live, the program next to Studio, with the open show (Zyad,
//! 26 Dec 2026: Live is its own program, so the show goes on when Studio closes or crashes).
//!
//! Both use the same data folder. While Live runs, Studio waits: it saves nothing and sends
//! no DMX. When Live closes, Studio opens the show again, with what Live changed in it.

use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use eframe::egui::{self, Frame, RichText, Ui};
use lc_engine::{Engine, tr, trf};
use lc_store::live_lock::is_live_running;
use lc_widgets::theme::{self, BRAND, dim};

use crate::App;
use crate::shell::log;
use crate::shell::run::PLAY;
use crate::shell::store::{Place, Settings};

/// The console program, in Studio's own folder.
const PROGRAM: &str = "zcenery";
const LOOK_EVERY: Duration = Duration::from_secs(1);

/// What Studio knows of the Zcenery Live on this computer.
#[derive(Default)]
pub(crate) struct LiveWatch {
    /// Live as Studio started it: it counts as running before it has its lock.
    started: Option<Child>,
    looked: Option<Instant>,
    is_running: bool,
}

impl LiveWatch {
    /// Studio waits for Live.
    pub(crate) const fn is_running(&self) -> bool {
        self.is_running
    }

    /// Looks again, at most once a second. True when Live started or stopped since.
    fn look(&mut self, root: &Path) -> bool {
        if self.looked.is_some_and(|last| last.elapsed() < LOOK_EVERY) {
            return false;
        }
        self.looked = Some(Instant::now());
        if let Some(child) = &mut self.started
            && !matches!(child.try_wait(), Ok(None))
        {
            self.started = None;
        }
        let was_running = self.is_running;
        self.is_running = self.started.is_some() || is_live_running(root);
        self.is_running != was_running
    }
}

fn program() -> std::io::Result<PathBuf> {
    let name = format!("{PROGRAM}{}", std::env::consts::EXE_SUFFIX);
    Ok(std::env::current_exe()?.with_file_name(name))
}

/// Where Studio's DMX goes when it starts: nowhere while Live has the lights.
pub(crate) fn outputs_at_start(root: &Path, settings: &Settings) -> lc_io::Outputs {
    if is_live_running(root) {
        silence()
    } else {
        settings.outputs.clone()
    }
}

/// No DMX at all: Live has the lights.
const fn silence() -> lc_io::Outputs {
    lc_io::Outputs {
        artnet: false,
        artnet_to: std::net::Ipv4Addr::UNSPECIFIED,
        sacn: false,
        usb: Vec::new(),
    }
}

impl App {
    /// Saves the show and starts Zcenery Live with it.
    pub(crate) fn play_live(&mut self, engine: &mut Engine) {
        self.save_now(engine);
        if self.dialog.is_none() && self.saved_edits != engine.edit_count {
            // save_now said why; Live would play an older version of the show.
            return;
        }
        self.leave_the_lights_to_live();
        match program().and_then(|program| Command::new(program).arg(PLAY).spawn()) {
            Ok(child) => {
                log::line("Zcenery Live started");
                self.sui.live.started = Some(child);
                self.sui.live.is_running = true;
            }
            Err(err) => {
                self.take_the_lights_back();
                engine.warn(&trf("Zcenery Live did not start: {}", &[&err]));
            }
        }
    }

    /// Every frame in Studio: waits for Live, and goes on when it has closed.
    pub(crate) fn watch_live(&mut self, engine: &mut Engine) {
        if !self.sui.live.look(self.store.root()) {
            return;
        }
        if self.sui.live.is_running() {
            self.leave_the_lights_to_live();
        } else {
            self.go_on_after_live(engine);
        }
    }

    fn leave_the_lights_to_live(&self) {
        lc_io::lock(&self.io).outputs = silence();
    }

    fn take_the_lights_back(&self) {
        lc_io::lock(&self.io).outputs = self.settings.outputs.clone();
    }

    /// Live may have changed the settings and the show: both come from disk again.
    fn go_on_after_live(&mut self, engine: &mut Engine) {
        log::line("Zcenery Live closed");
        self.settings = self.store.settings();
        self.take_the_lights_back();
        let (dialog, mode) = (self.dialog, self.mode);
        if let Some(name) = self.settings.last_show.clone() {
            self.open_file(engine, Place::Internal, &name);
        }
        (self.dialog, self.mode) = (dialog, mode);
    }

    /// Studio's whole window while Live runs.
    pub(crate) fn waiting_for_live(&self, ui: &mut Ui, engine: &Engine) {
        egui::CentralPanel::default()
            .frame(Frame::new().fill(theme::BG))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(ui.available_height() * 0.38);
                    ui.label(
                        RichText::new(tr("Zcenery Live is running"))
                            .font(theme::head(28.0))
                            .color(BRAND),
                    );
                    ui.add_space(6.0);
                    ui.label(RichText::new(&engine.show.name).font(theme::head(18.0)));
                    ui.add_space(14.0);
                    ui.label(dim(tr(
                        "Studio waits, so the two never change the show at the same time.",
                    )));
                    ui.label(dim(tr(
                        "Close Zcenery Live to go on here, with what you changed in Live.",
                    )));
                    ui.label(dim(tr("You can close Studio: the lights keep playing.")));
                });
            });
    }
}

#[cfg(test)]
#[path = "../../tests/studio/play_live.rs"]
mod tests;
