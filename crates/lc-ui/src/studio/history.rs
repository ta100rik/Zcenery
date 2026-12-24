//! File › History and author key (D175): every Save in Studio is a commit, signed with the
//! author's own key; the list shows who saved what and when, any version opens again, and the
//! console's commits come in from the USB stick. When two people edited apart, both versions
//! are in the list and the operator opens the one to keep.

use std::sync::mpsc::{Receiver, TryRecvError, channel};

use eframe::egui::{self, RichText, Ui};
use lc_engine::{Engine, tr, trf};
use lc_io::keys::{self, AuthorKey};
use lc_model::Show;
use lc_store::history::{Commit, History};

use crate::App;
use crate::shell::store::Place;
use lc_widgets::theme::{self, BRAND, CUE, PROG, btn, card};

mod key_card;

/// What the history dialog holds between frames.
#[derive(Default)]
pub(crate) struct HistoryUi {
    /// The name to make a key with.
    name: String,
    pin: String,
    pin2: String,
    /// A key backup or restore on its way (a PIN takes a moment to stretch).
    busy: Option<Receiver<Result<String, String>>>,
    error: String,
    done: String,
}

/// How a commit's signature reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Signed {
    No,
    Yes,
    Wrong,
}

fn signed(commit: &Commit) -> Signed {
    if commit.key.is_empty() || commit.sig.is_empty() {
        Signed::No
    } else if keys::check(&commit.key, commit.id.as_bytes(), &commit.sig) {
        Signed::Yes
    } else {
        Signed::Wrong
    }
}

/// "2026-12-20 11:20" from an ISO time.
fn when(time: &str) -> String {
    time.get(..16).unwrap_or(time).replace('T', " ")
}

impl App {
    /// The history of the open show, next to it in the shows folder.
    fn show_history(&self, engine: &Engine) -> Option<History> {
        self.history(Place::Internal, &engine.show.name)
    }

    fn author_key(&self) -> Option<AuthorKey> {
        keys::mine(self.store.root())
    }

    /// Save in Studio: saves now and adds a commit when the show changed since the newest
    /// one, signed when this computer has an author key. Says what happened.
    pub(crate) fn save_commit(&mut self, engine: &mut Engine) {
        self.save_now(engine);
        if !self.studio {
            engine.say(tr("Saved"));
            return;
        }
        let text = self.show_text(engine);
        let name = engine.show.name.clone();
        match self.commit(Place::Internal, &name, &text, "Save", &lc_model::iso_now()) {
            Ok(Some(commit)) if signed(&commit) == Signed::Yes => {
                engine.say(&trf("Saved and signed by {}", &[&commit.author]));
            }
            Ok(Some(_)) => engine.say(tr(
                "Saved. Make an author key (File › History) to sign what you save",
            )),
            Ok(None) => engine.say(tr("Saved")),
            Err(err) => engine.warn(&format!("{}: {err}", tr("Could not keep the history"))),
        }
    }

    /// The dialog.
    pub(crate) fn history_ui(&mut self, ui: &mut Ui, engine: &mut Engine) {
        self.key_answer(ui);
        self.head(ui, tr("History and author key"));
        ui.label(theme::dim(tr(
            "Every Save keeps a version of the show, signed with your author key, so everyone can see who changed what. The history travels with the show on the USB stick.",
        )));
        ui.add_space(6.0);
        card(ui, |ui| self.key_card(ui));
        ui.add_space(6.0);
        let Some(history) = self.show_history(engine) else {
            return;
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr("Versions")).strong().color(BRAND));
            self.bring_in_from_the_stick(ui, engine, &history);
        });
        let versions = history.log();
        if versions.is_empty() {
            ui.label(theme::dim(tr("No versions yet: the first Save makes one.")));
        }
        if let Some(id) = versions_list(ui, &versions) {
            self.open_version(engine, &history, &id);
        }
        let state = &self.sui.history;
        if !state.error.is_empty() {
            ui.label(RichText::new(&state.error).color(PROG));
        }
        if !state.done.is_empty() {
            ui.label(RichText::new(&state.done).color(CUE));
        }
    }

    /// The button that adds the versions the console saved on the show's USB stick.
    fn bring_in_from_the_stick(&mut self, ui: &mut Ui, engine: &Engine, history: &History) {
        let usb = self.store.dir(Place::Usb);
        let button = ui
            .add_enabled(
                usb.is_some(),
                egui::Button::new(tr("Bring in from the USB stick")),
            )
            .on_disabled_hover_text(tr("Put in the show's USB stick first"));
        let Some(usb) = usb else {
            return;
        };
        if !button.clicked() {
            return;
        }
        let state = &mut self.sui.history;
        match history.bring_in(&history_on_the_stick(&usb, &engine.show.name)) {
            Ok(0) => state.done = tr("Nothing new on the stick").into(),
            Ok(count) => state.done = trf("{} versions came in from the stick", &[&count]),
            Err(problem) => state.error = problem,
        }
    }

    /// Opens an older version as the show; the next Save keeps it as the newest.
    fn open_version(&mut self, engine: &mut Engine, history: &History, id: &str) {
        let version = history
            .show(id)
            .and_then(|text| Show::open(&text).map_err(|problem| problem.to_string()));
        match version {
            Ok(show) => {
                self.open(engine, show, false);
                engine.changed();
                engine.say(tr("Version opened: Save keeps it as the newest"));
            }
            Err(problem) => self.sui.history.error = problem,
        }
    }

    fn key_answer(&mut self, ui: &Ui) {
        let state = &mut self.sui.history;
        let Some(answer) = &state.busy else { return };
        match answer.try_recv() {
            Err(TryRecvError::Empty) => return ui.ctx().request_repaint(),
            Ok(Ok(done)) => state.done = done,
            Ok(Err(err)) => state.error = err,
            Err(TryRecvError::Disconnected) => {
                state.error = tr("Something went wrong: try again.").into();
            }
        }
        state.busy = None;
    }
}

/// The newest 80 versions, newest on top. Gives the id of the one to open, when its button
/// was pressed.
fn versions_list(ui: &mut Ui, versions: &[Commit]) -> Option<String> {
    let mut to_open = None;
    egui::ScrollArea::vertical()
        .max_height(300.0)
        .show(ui, |ui| {
            egui::Grid::new("history-log")
                .striped(true)
                .num_columns(4)
                .spacing([14.0, 6.0])
                .show(ui, |ui| {
                    for commit in versions.iter().rev().take(80) {
                        ui.label(theme::dim(when(&commit.time)));
                        author_cell(ui, commit);
                        ui.label(theme::dim(note(&commit.note)));
                        if ui.button(tr("Open this version")).clicked() {
                            to_open = Some(commit.id.clone());
                        }
                        ui.end_row();
                    }
                });
        });
    to_open
}

/// Who saved the version, with a mark for its signature.
fn author_cell(ui: &mut Ui, commit: &Commit) {
    let (mark, colour, meaning) = match signed(commit) {
        Signed::Yes => ("✓", CUE, tr("Signed with this author's key")),
        Signed::No => ("–", theme::DIM, tr("Not signed")),
        Signed::Wrong => (
            "✗",
            PROG,
            tr("The signature does not match: changed after saving"),
        ),
    };
    let text = format!("{mark} {}", author_name(commit));
    ui.label(RichText::new(text).color(colour))
        .on_hover_text(meaning);
}

fn author_name(commit: &Commit) -> String {
    if commit.author.is_empty() {
        tr("Nobody (no key)").to_owned()
    } else {
        commit.author.clone()
    }
}

/// The show's history on the stick: in its shows folder, else beside it.
fn history_on_the_stick(usb: &std::path::Path, show_name: &str) -> History {
    let shows = usb.join("shows");
    if stick_has(&shows, show_name) {
        History::of(&shows, show_name)
    } else {
        History::of(usb, show_name)
    }
}

/// A commit's note on screen: the known ones in the screen's language.
fn note(text: &str) -> String {
    match text {
        "Save" => tr("Save").into(),
        "Store" => tr("Store").into(),
        other => other.into(),
    }
}

/// Whether `dir` holds the history of show `name`.
fn stick_has(dir: &std::path::Path, name: &str) -> bool {
    dir.join(format!("{name}.zhistory")).is_dir()
}

#[cfg(test)]
#[path = "../../tests/studio/history.rs"]
mod tests;
