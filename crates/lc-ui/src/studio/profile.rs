//! The Zcenery profile in Studio (D175): sign in or make an account for the library and for
//! updates, in the browser with Google. One card that the Studio shell can place anywhere; for now it is in Settings.
//! The console stays offline and never shows it.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};

use eframe::egui::{RichText, Ui};
use lc_engine::{tr, trf};
use lc_io::profile::{self, Profile};

use crate::App;
use lc_widgets::theme::{BRAND, PROG, btn, dim};

/// What the profile card holds between frames.
#[derive(Default)]
pub(crate) struct ProfileUi {
    /// The profile, read from disk once.
    profile: Option<Option<Profile>>,
    /// A sign-in waiting for the browser; it never holds up drawing.
    busy: Option<Receiver<Result<Profile, String>>>,
    /// Set to stop waiting for the browser.
    stop: Arc<AtomicBool>,
    /// The last problem, shown under the button.
    error: String,
}

/// The library server: `ZCENERY_LIBRARY` for a test server, else zcenery.nl.
pub(crate) fn server() -> String {
    std::env::var("ZCENERY_LIBRARY").unwrap_or_else(|_| profile::SERVER.to_owned())
}

impl App {
    /// The signed-in profile, if any (read from disk the first time).
    pub(crate) fn profile(&mut self) -> Option<&Profile> {
        let root = self.store.root().to_path_buf();
        self.pui
            .profile
            .get_or_insert_with(|| profile::current(&root))
            .as_ref()
    }

    /// The card: who is signed in, or the button to sign in.
    pub(crate) fn profile_panel(&mut self, ui: &mut Ui) {
        if !self.studio {
            return;
        }
        self.profile_answer(ui);
        if let Some(profile) = self.profile().cloned() {
            ui.label(RichText::new(&profile.display).size(18.0));
            ui.label(dim(trf(
                "Signed in as {} at {}",
                &[&profile.name, &profile.server],
            )));
            ui.label(dim(tr("Used for the library and for updates.")));
            if btn(ui, tr("Sign out"), false, PROG).clicked() {
                profile::sign_out(self.store.root());
                self.pui.profile = Some(None);
            }
            return;
        }
        if self.pui.busy.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(dim(tr("Go on in your browser…")));
            });
            if btn(ui, tr("Cancel"), false, PROG).clicked() {
                self.pui.stop.store(true, Ordering::Relaxed);
                self.pui.busy = None;
            }
        } else if btn(ui, tr("Sign in with Google"), true, BRAND).clicked() {
            self.profile_send();
        }
        if !self.pui.error.is_empty() {
            ui.label(RichText::new(&self.pui.error).color(PROG));
        }
        ui.label(dim(tr(
            "One profile for the library and for updates. Your browser opens to sign in; a new account is made there too.",
        )));
    }

    /// Opens the browser and waits for it on a thread of its own.
    fn profile_send(&mut self) {
        let (send, answer) = channel();
        let data = self.store.root().to_path_buf();
        let stop = Arc::new(AtomicBool::new(false));
        self.pui.stop = Arc::clone(&stop);
        self.pui.error.clear();
        self.pui.busy = Some(answer);
        std::thread::spawn(move || {
            let _ = send.send(profile::sign_in(&data, &server(), &stop));
        });
    }

    /// Picks up a finished sign-in.
    fn profile_answer(&mut self, ui: &Ui) {
        let Some(answer) = &self.pui.busy else {
            return;
        };
        match answer.try_recv() {
            Ok(Ok(profile)) => {
                self.pui.profile = Some(Some(profile));
                self.pui.busy = None;
            }
            Ok(Err(error)) => {
                self.pui.error = error;
                self.pui.busy = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(250));
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.pui.error = tr("Something went wrong: try again.").to_owned();
                self.pui.busy = None;
            }
        }
    }
}
