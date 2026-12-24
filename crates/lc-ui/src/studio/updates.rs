//! Help › Check for updates (D175, SCRUM-26), as the owner chose: Studio checks once when it
//! starts, shows what's new, and downloads and installs only after a yes. Only a release list
//! signed with the owner's release key counts, and a download must match it (`lc_io::update`).

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use eframe::egui::{self, RichText, Ui};
use lc_engine::{tr, trf};
use lc_io::update::{self, Found, Release};

use crate::{App, Dialog};
use lc_widgets::theme::{self, AMBER, BRAND, CUE, PROG};

/// Where updates stand.
#[derive(Default)]
pub(crate) enum UpdateState {
    #[default]
    NotAsked,
    Checking(Receiver<Result<Found, String>>),
    Found(Found),
    Failed(String),
    Downloading {
        release: Release,
        done: Arc<AtomicU64>,
        answer: Receiver<Result<PathBuf, String>>,
    },
    Installing(String),
}

#[derive(Default)]
pub(crate) struct UpdateUi {
    pub state: UpdateState,
}

/// "12.3 MB".
fn megabytes(bytes: u64) -> String {
    #[expect(clippy::cast_precision_loss, reason = "a size on screen")]
    let mb = bytes as f64 / 1_000_000.0;
    format!("{mb:.1} MB")
}

impl App {
    /// Starts a check off the UI thread.
    pub(crate) fn check_updates(&mut self) {
        let (send, answer) = channel();
        std::thread::spawn(move || {
            let _ = send.send(update::check(env!("CARGO_PKG_VERSION")));
        });
        self.sui.updates.state = UpdateState::Checking(answer);
    }

    /// Every frame in Studio: the check at start, and picking up answers.
    pub(crate) fn update_tick(&mut self, ui: &Ui) {
        let state = &mut self.sui.updates.state;
        match state {
            UpdateState::NotAsked => self.check_updates(),
            UpdateState::Checking(answer) => match answer.try_recv() {
                Ok(Ok(found)) => *state = UpdateState::Found(found),
                Ok(Err(err)) => *state = UpdateState::Failed(err),
                Err(TryRecvError::Empty) => ui.ctx().request_repaint(),
                Err(TryRecvError::Disconnected) => {
                    *state = UpdateState::Failed(tr("Something went wrong: try again.").into());
                }
            },
            UpdateState::Downloading { answer, .. } => match answer.try_recv() {
                Ok(Ok(path)) => match update::open_installer(&path) {
                    Ok(()) => {
                        *state = UpdateState::Installing(path.display().to_string());
                    }
                    Err(err) => *state = UpdateState::Failed(err),
                },
                Ok(Err(err)) => *state = UpdateState::Failed(err),
                Err(TryRecvError::Empty) => ui.ctx().request_repaint(),
                Err(TryRecvError::Disconnected) => {
                    *state = UpdateState::Failed(tr("Something went wrong: try again.").into());
                }
            },
            _ => {}
        }
    }

    /// The newer version when there is one, for the menu bar's notice.
    pub(crate) fn update_ready(&self) -> Option<&str> {
        match &self.sui.updates.state {
            UpdateState::Found(Found::Newer(release)) => Some(&release.version),
            _ => None,
        }
    }

    /// The dialog.
    pub(crate) fn updates_ui(&mut self, ui: &mut Ui) {
        self.head(ui, tr("Updates"));
        ui.label(theme::dim(trf(
            "This is Zcenery Studio {}.",
            &[&crate::shell::run::version()],
        )));
        ui.add_space(6.0);
        let state = &self.sui.updates.state;
        let pressed = where_updates_stand(ui, state);
        let can_check = !matches!(
            state,
            UpdateState::Checking(_)
                | UpdateState::Downloading { .. }
                | UpdateState::Found(Found::ByMicrosoftStore)
        );
        if can_check && ui.button(tr("Check again")).clicked() {
            self.check_updates();
        }
        match pressed {
            Some(Pressed::Download) => self.download_update(),
            Some(Pressed::Later) => self.dialog = None,
            None => {}
        }
    }

    /// Starts downloading the newer version's installer off the UI thread.
    fn download_update(&mut self) {
        let UpdateState::Found(Found::Newer(release)) = &self.sui.updates.state else {
            return;
        };
        let Some(file) = release.file_for(&update::this_target()).cloned() else {
            return;
        };
        let release = release.clone();
        let done = Arc::new(AtomicU64::new(0));
        let counter = Arc::clone(&done);
        let folder = self.store.root().join("updates");
        let (send, answer) = channel();
        std::thread::spawn(move || {
            let result = update::download(&file, &folder, &mut |bytes| {
                counter.store(bytes, Ordering::Relaxed);
            });
            let _ = send.send(result);
        });
        self.sui.updates.state = UpdateState::Downloading {
            release,
            done,
            answer,
        };
    }

    /// The menu bar's notice when a newer version is ready.
    pub(crate) fn update_notice(&mut self, ui: &mut Ui) {
        if let Some(version) = self.update_ready().map(str::to_owned)
            && ui
                .button(RichText::new(trf("Update {} ready", &[&version])).color(CUE))
                .clicked()
        {
            self.open_dialog(Dialog::Updates);
        }
    }
}

/// A button of the dialog that was pressed.
enum Pressed {
    Download,
    Later,
}

/// The part of the dialog that depends on where updates stand.
fn where_updates_stand(ui: &mut Ui, state: &UpdateState) -> Option<Pressed> {
    match state {
        UpdateState::NotAsked | UpdateState::Checking(_) => {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(theme::dim(tr("Looking for a newer version…")));
            });
        }
        UpdateState::Found(Found::UpToDate) => {
            ui.label(RichText::new(tr("✓ This is the newest version")).color(CUE));
        }
        UpdateState::Found(Found::ByMicrosoftStore) => {
            ui.label(tr("The Microsoft Store keeps Studio up to date."));
        }
        UpdateState::Found(Found::NotSetUp) => {
            ui.label(theme::dim(tr(
                "Updates aren't switched on yet: the first release signed with Zcenery's release key turns them on.",
            )));
        }
        UpdateState::Found(Found::Newer(release)) => return newer_version(ui, release),
        UpdateState::Failed(problem) => {
            ui.label(RichText::new(problem).color(PROG));
        }
        UpdateState::Downloading { release, done, .. } => {
            download_progress(ui, release, done.load(Ordering::Relaxed));
        }
        UpdateState::Installing(path) => installer_is_open(ui, path),
    }
    None
}

/// What is new in the release, and the buttons to get it or wait.
fn newer_version(ui: &mut Ui, release: &Release) -> Option<Pressed> {
    let title = trf(
        "Zcenery Studio {} is ready ({})",
        &[&release.version, &release.date],
    );
    ui.label(RichText::new(title).strong().color(BRAND));
    ui.label(RichText::new(tr("What's new")).strong());
    for note in &release.notes {
        ui.label(format!("• {note}"));
    }
    let file = release.file_for(&update::this_target())?;
    ui.add_space(6.0);
    ui.label(theme::dim(trf(
        "Download {}, checked against Zcenery's signature. Your shows stay as they are.",
        &[&megabytes(file.bytes)],
    )));
    let mut pressed = None;
    ui.horizontal(|ui| {
        let download = RichText::new(tr("Download and install"))
            .strong()
            .color(CUE);
        if ui.button(download).clicked() {
            pressed = Some(Pressed::Download);
        }
        if ui.button(tr("Later")).clicked() {
            pressed = Some(Pressed::Later);
        }
    });
    pressed
}

fn download_progress(ui: &mut Ui, release: &Release, done: u64) {
    let total = release
        .file_for(&update::this_target())
        .map_or(0, |file| file.bytes)
        .max(1);
    #[expect(clippy::cast_precision_loss, reason = "a progress bar")]
    let part = done as f32 / total as f32;
    let text = trf(
        "Downloading {} of {}",
        &[&megabytes(done), &megabytes(total)],
    );
    ui.add(egui::ProgressBar::new(part.min(1.0)).text(text));
}

fn installer_is_open(ui: &mut Ui, path: &str) {
    let follow_it = tr("The installer is open: follow it, then start Studio again.");
    ui.label(RichText::new(follow_it).color(CUE));
    ui.label(theme::dim(path));
    let save_first = tr("Save your show first: Studio closes when the installer replaces it.");
    ui.label(RichText::new(save_first).color(AMBER));
}

#[cfg(test)]
#[path = "../../tests/studio/updates.rs"]
mod tests;
