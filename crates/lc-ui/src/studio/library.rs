//! Library › Browse and share (D187): the library is kept up from Studio now, not the website.
//! Find venues, artists and scenes and take them into the show; share this show or an artist
//! (again with the same name is a new version); see and take out your own files.
//! The website keeps a read-only library. The console stays offline and never shows this.

mod report;

use std::sync::mpsc::{Receiver, TryRecvError, channel};

use eframe::egui::{self, RichText, Ui};
use lc_engine::{Engine, tr, trf};
use lc_io::profile::Library;
use lc_model::Show;
use lc_model::lineup::LineupFile;
use serde_json::{Value, json};

use crate::App;
use lc_widgets::theme::{self, AMBER, BRAND, CUE, PROG, btn, card};

/// The library dialog's pages.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum LibTab {
    #[default]
    Find,
    Share,
    Mine,
}

/// What is shared: this show (a venue) or one artist of the line-up.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum What {
    #[default]
    Show,
    Artist(usize),
}

/// A call on its way, and what to do with its answer.
enum Job {
    Find,
    Mine,
    Take(String),
    Shared,
    Gone,
    Starred,
    Reported,
}

/// What the library dialog holds between frames.
#[derive(Default)]
pub(crate) struct LibraryUi {
    pub tab: LibTab,
    query: String,
    /// "" for all, else zhow, zinger or zcene.
    kind: &'static str,
    found: Vec<Value>,
    mine: Vec<Value>,
    /// The Find list was asked for once since the dialog opened.
    asked: bool,
    what: What,
    name: String,
    note: String,
    tags: String,
    changes: String,
    /// The file about to be reported, while Studio asks whether to.
    report: Option<report::Report>,
    busy: Option<(Job, Receiver<Result<Value, String>>)>,
    error: String,
    done: String,
}

/// The kinds, as the library names them.
const KINDS: [(&str, &str); 4] = [
    ("", lc_engine::tx("All")),
    ("zhow", lc_engine::tx("Venues")),
    ("zinger", lc_engine::tx("Artists")),
    ("zcene", lc_engine::tx("Scenes")),
];

fn text(item: &Value, key: &str) -> String {
    item.get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned()
}

fn number(item: &Value, key: &str) -> u64 {
    item.get(key).and_then(Value::as_u64).unwrap_or(0)
}

fn kind_name(kind: &str) -> &'static str {
    match kind {
        "zhow" => tr("Venue"),
        "zinger" => tr("Artist"),
        "zcene" => tr("Scene"),
        _ => "",
    }
}

/// `q` as it goes in an address: letters and digits stay, the rest is %-encoded.
fn encode(q: &str) -> String {
    q.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

impl App {
    /// Opens the library dialog on a page.
    pub(crate) fn open_library(&mut self, tab: LibTab) {
        self.sui.library.tab = tab;
        self.sui.library.asked = false;
        self.sui.library.report = None;
        self.sui.library.error.clear();
        self.sui.library.done.clear();
        self.open_dialog(crate::Dialog::Library);
    }

    /// The library as the signed-in profile, else the public one (reading only).
    fn library(&mut self) -> (Library, Option<String>) {
        match self.profile().cloned() {
            Some(profile) => (Library::new(&profile), Some(profile.name)),
            None => (Library::public(&crate::studio::profile::server()), None),
        }
    }

    /// Runs one library call off the UI thread.
    fn library_call(
        &mut self,
        job: Job,
        call: impl FnOnce(&Library) -> Result<Value, String> + Send + 'static,
    ) {
        let (library, _) = self.library();
        let (send, answer) = channel();
        std::thread::spawn(move || {
            let _ = send.send(call(&library));
        });
        self.sui.library.error.clear();
        self.sui.library.done.clear();
        self.sui.library.busy = Some((job, answer));
    }

    fn library_find(&mut self) {
        let state = &self.sui.library;
        let path = format!(
            "/api/library?q={}&kind={}",
            encode(state.query.trim()),
            state.kind
        );
        self.library_call(Job::Find, move |library| library.get(&path));
    }

    fn library_mine(&mut self) {
        let Some(name) = self.profile().map(|profile| profile.name.clone()) else {
            return;
        };
        let path = format!("/api/library?by={}", encode(&name));
        self.library_call(Job::Mine, move |library| library.get(&path));
    }

    /// Picks up a finished call.
    fn library_answer(&mut self, ui: &Ui, engine: &mut Engine) {
        let Some((_, answer)) = &self.sui.library.busy else {
            return;
        };
        let result = match answer.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return ui.ctx().request_repaint(),
            Err(TryRecvError::Disconnected) => Err(tr("Something went wrong: try again.").into()),
        };
        let Some((job, _)) = self.sui.library.busy.take() else {
            return;
        };
        let value = match result {
            Ok(value) => value,
            Err(error) => {
                self.sui.library.error = error;
                return;
            }
        };
        let items = || {
            value
                .get("items")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
        };
        match job {
            Job::Find => self.sui.library.found = items(),
            Job::Mine => self.sui.library.mine = items(),
            Job::Take(kind) => self.library_take(engine, &kind, &value),
            Job::Shared => {
                let meta = value.get("meta").cloned().unwrap_or(Value::Null);
                let version = number(&meta, "version").max(1);
                self.sui.library.done = trf(
                    "\"{}\" is in the library (version {})",
                    &[&text(&meta, "name"), &version],
                );
                self.sui.library.changes.clear();
                self.library_mine();
            }
            Job::Gone => self.library_mine(),
            Job::Starred => self.library_find(),
            Job::Reported => {
                self.library_find();
                self.sui.library.done = tr("Reported: thank you, someone will look at it").into();
            }
        }
    }

    /// A file from the library into Studio: a venue opens as the show, an artist joins the
    /// line-up, a scene goes into the chosen song.
    fn library_take(&mut self, engine: &mut Engine, kind: &str, file: &Value) {
        let body = file.to_string();
        if kind == "zhow" {
            match Show::open(&body) {
                Ok(show) => {
                    self.save_now(engine);
                    self.open(engine, show, false);
                    engine.changed();
                    engine.say(tr("Opened from the library"));
                }
                Err(error) => self.sui.library.error = error.to_string(),
            }
            return;
        }
        let Some(block) = LineupFile::open(&body) else {
            self.sui.library.error = tr("This file could not be read").into();
            return;
        };
        let sel = self.lineup.sel;
        let scene = kind == "zcene";
        let song_there = engine
            .show
            .lineup
            .artists
            .get(sel.artist)
            .is_some_and(|artist| sel.song < artist.songs.len());
        if scene && !song_there {
            self.sui.library.error =
                tr("Pick a song in the line-up first: the scene goes into it").into();
            return;
        }
        if engine
            .block_in(block, false, sel.artist, sel.song, false)
            .is_some()
        {
            engine.changed();
            self.sui.library.done = tr("Added to the show").into();
        }
    }

    /// The library dialog.
    pub(crate) fn library_ui(&mut self, ui: &mut Ui, engine: &mut Engine) {
        self.library_answer(ui, engine);
        self.head(ui, tr("Library"));
        let signed_in = self.profile().is_some();
        ui.horizontal(|ui| {
            for (tab, name) in [
                (LibTab::Find, tr("Find")),
                (LibTab::Share, tr("Share")),
                (LibTab::Mine, tr("My files")),
            ] {
                if btn(ui, name, self.sui.library.tab == tab, BRAND).clicked() {
                    self.sui.library.tab = tab;
                    self.sui.library.asked = false;
                    self.sui.library.done.clear();
                    self.sui.library.error.clear();
                }
            }
            self.library_rules_link(ui);
        });
        ui.add_space(6.0);
        library_news(ui, &self.sui.library);
        match self.sui.library.tab {
            LibTab::Find => self.library_find_ui(ui),
            LibTab::Share | LibTab::Mine if !signed_in => {
                ui.label(theme::dim(tr(
                    "Sign in with your Zcenery profile to share files and see your own.",
                )));
                card(ui, |ui| self.profile_panel(ui));
            }
            LibTab::Share => self.library_share_ui(ui, engine),
            LibTab::Mine => self.library_mine_ui(ui),
        }
    }

    fn library_find_ui(&mut self, ui: &mut Ui) {
        if !self.sui.library.asked && self.sui.library.busy.is_none() {
            self.sui.library.asked = true;
            self.library_find();
        }
        let mut again = false;
        ui.horizontal(|ui| {
            let state = &mut self.sui.library;
            let typed = ui.add(
                egui::TextEdit::singleline(&mut state.query)
                    .hint_text(tr("Search: name, tag or maker"))
                    .desired_width(280.0),
            );
            again |= typed.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
            for (kind, name) in KINDS {
                if btn(ui, tr(name), state.kind == kind, BRAND).clicked() {
                    state.kind = kind;
                    again = true;
                }
            }
        });
        if again {
            self.library_find();
        }
        ui.add_space(4.0);
        self.report_question(ui);
        let user = self.profile().map(|profile| profile.name.clone());
        let found = self.sui.library.found.clone();
        if found.is_empty() && self.sui.library.busy.is_none() {
            ui.label(theme::dim(tr("Nothing found")));
        }
        let mut take = None;
        let mut star = None;
        let mut reported = None;
        egui::Grid::new("library-found")
            .striped(true)
            .num_columns(4)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                for item in found.iter().take(60) {
                    let kind = text(item, "kind");
                    ui.vertical(|ui| {
                        ui.set_width(320.0);
                        ui.label(RichText::new(text(item, "name")).strong());
                        let note = text(item, "note");
                        if !note.is_empty() {
                            ui.add(egui::Label::new(theme::dim(note)).truncate());
                        }
                    });
                    ui.label(theme::dim(format!(
                        "{} · {}",
                        kind_name(&kind),
                        text(item, "by")
                    )));
                    ui.label(theme::dim(format!("★ {}", number(item, "stars"))));
                    ui.horizontal(|ui| {
                        let label = if kind == "zhow" {
                            tr("Open")
                        } else {
                            tr("Add to show")
                        };
                        if ui.button(label).clicked() {
                            take = Some((text(item, "id"), kind.clone()));
                        }
                        if user.is_some() && ui.button("★").on_hover_text(tr("Star")).clicked() {
                            star = Some(text(item, "id"));
                        }
                        if report::can_report(item, user.as_deref())
                            && ui.button(theme::dim(tr("Report"))).clicked()
                        {
                            reported = Some(report::Report::of(item));
                        }
                    });
                    ui.end_row();
                }
            });
        if reported.is_some() {
            self.sui.library.report = reported;
        }
        if let Some((id, kind)) = take {
            let path = format!("/api/library/{}?file", encode(&id));
            self.library_call(Job::Take(kind), move |library| library.get(&path));
        }
        if let Some(id) = star {
            let path = format!("/api/library/{}/star", encode(&id));
            self.library_call(Job::Starred, move |library| library.post(&path, &json!({})));
        }
    }

    fn library_share_ui(&mut self, ui: &mut Ui, engine: &Engine) {
        let artists: Vec<String> = engine
            .show
            .lineup
            .artists
            .iter()
            .map(|artist| artist.name.clone())
            .collect();
        let state = &mut self.sui.library;
        what_to_share(ui, state, &engine.show.name, &artists);
        ui.add_space(4.0);
        share_fields(ui, state);
        ui.label(theme::dim(tr(
            "Shared again with the same name, it becomes a new version of your file. Anyone can find and use it (CC BY 4.0).",
        )));
        if state.what == What::Show {
            errors_in_the_show(ui, engine);
        }
        ui.add_space(4.0);
        let is_ready = state.busy.is_none() && !state.name.trim().is_empty();
        let share = RichText::new(tr("Share in the library")).strong();
        if ui.add_enabled(is_ready, egui::Button::new(share)).clicked() {
            self.share_in_the_library(engine);
        }
    }

    /// Sends the show or the artist to the library with what was typed about it.
    fn share_in_the_library(&mut self, engine: &Engine) {
        let state = &mut self.sui.library;
        let Some(file) = file_to_share(state.what, engine) else {
            state.error = tr("Something went wrong: try again.").into();
            return;
        };
        let body = json!({
            "file": file,
            "name": state.name.trim(),
            "note": state.note.trim(),
            "tags": state.tags.trim(),
            "changes": state.changes.trim(),
        });
        self.library_call(Job::Shared, move |library| {
            library.post("/api/library", &body)
        });
    }

    fn library_mine_ui(&mut self, ui: &mut Ui) {
        if !self.sui.library.asked && self.sui.library.busy.is_none() {
            self.sui.library.asked = true;
            self.library_mine();
        }
        let mine = self.sui.library.mine.clone();
        if mine.is_empty() && self.sui.library.busy.is_none() {
            ui.label(theme::dim(tr(
                "Nothing shared yet: share this show or an artist on Share.",
            )));
        }
        let mut gone = None;
        egui::Grid::new("library-mine")
            .striped(true)
            .num_columns(4)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                for item in &mine {
                    ui.vertical(|ui| {
                        ui.set_width(320.0);
                        ui.label(RichText::new(text(item, "name")).strong());
                    });
                    ui.label(theme::dim(format!(
                        "{} · {}",
                        kind_name(&text(item, "kind")),
                        trf("version {}", &[&number(item, "version").max(1)])
                    )));
                    ui.label(theme::dim(format!(
                        "★ {} · ⬇ {}",
                        number(item, "stars"),
                        number(item, "pulls")
                    )));
                    if ui.button(tr("Take out")).clicked() {
                        gone = Some(text(item, "id"));
                    }
                    ui.end_row();
                }
            });
        if let Some(id) = gone {
            let path = format!("/api/library/{}", encode(&id));
            self.library_call(Job::Gone, move |library| library.delete(&path));
        }
    }
}

/// What the library is doing or just did, above the list: that can be longer than the window.
fn library_news(ui: &mut Ui, state: &LibraryUi) {
    if state.busy.is_some() {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(theme::dim(tr("Asking the library…")));
        });
    }
    if !state.error.is_empty() {
        ui.label(RichText::new(&state.error).color(PROG));
    }
    if !state.done.is_empty() {
        ui.label(RichText::new(&state.done).color(CUE));
    }
}

/// The show or one of its artists; the name follows the pick until one is typed.
fn what_to_share(ui: &mut Ui, state: &mut LibraryUi, show_name: &str, artists: &[String]) {
    if let What::Artist(index) = state.what
        && index >= artists.len()
    {
        state.what = What::Show;
    }
    ui.label(RichText::new(tr("What to share")).strong().color(BRAND));
    ui.horizontal_wrapped(|ui| {
        let this_show = tr("This show (the venue)");
        if btn(ui, this_show, state.what == What::Show, BRAND).clicked() {
            state.what = What::Show;
            show_name.clone_into(&mut state.name);
        }
        for (index, artist) in artists.iter().enumerate() {
            let is_picked = state.what == What::Artist(index);
            if btn(ui, trf("Artist: {}", &[artist]), is_picked, BRAND).clicked() {
                state.what = What::Artist(index);
                state.name.clone_from(artist);
            }
        }
    });
    if state.name.is_empty() {
        state.name = match state.what {
            What::Show => show_name.to_owned(),
            What::Artist(index) => artists.get(index).cloned().unwrap_or_default(),
        };
    }
}

/// Name, what it is, tags and what changed.
fn share_fields(ui: &mut Ui, state: &mut LibraryUi) {
    let fields = [
        (tr("Name"), &mut state.name, ""),
        (
            tr("About it"),
            &mut state.note,
            tr("What it is for, what is special"),
        ),
        (tr("Tags"), &mut state.tags, tr("festival, club, techno")),
        (
            tr("What changed"),
            &mut state.changes,
            tr("Only for a new version"),
        ),
    ];
    egui::Grid::new("library-share")
        .num_columns(2)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
            for (label, text, hint) in fields {
                ui.label(theme::dim(label));
                ui.add(
                    egui::TextEdit::singleline(text)
                        .hint_text(hint)
                        .desired_width(420.0),
                );
                ui.end_row();
            }
        });
}

/// Warns before a show with errors is shared.
fn errors_in_the_show(ui: &mut Ui, engine: &Engine) {
    let errors = crate::studio::problems::problems(&engine.show)
        .iter()
        .filter(|problem| problem.error)
        .count();
    if errors > 0 {
        let warning = trf(
            "{} errors in this show: see Problems before sharing",
            &[&errors],
        );
        ui.label(RichText::new(warning).color(AMBER));
    }
}

/// The show, or one artist as a block, the way the library keeps files.
fn file_to_share(what: What, engine: &Engine) -> Option<Value> {
    let text = match what {
        What::Show => engine.show.to_json(),
        What::Artist(index) => engine.artist_out(index)?.to_json(),
    };
    serde_json::from_str(&text).ok()
}

#[cfg(test)]
#[path = "../../tests/studio/library.rs"]
mod tests;
