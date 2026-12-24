//! Opening and saving shows: opening a show or file, the autosave, and the save job that
//! is written once the engine is unlocked.

use super::app::{App, clock_text};
use super::run::start_mode;
use super::views::{Dialog, Mode, View};
use crate::shell::store;
use lc_core::Shared;
use lc_engine::Engine;
use lc_io::lock;
use lc_model::Show;
use std::time::{Duration, Instant};
use store::Place;

pub(crate) const AUTOSAVE: Duration = Duration::from_secs(2);

/// When only faders moved, the show is saved at most this often, without a new version (D89).
/// A save to do once the engine is unlocked.
pub(crate) struct Job {
    pub(crate) name: String,
    pub(crate) stamp: String,
    pub(crate) text: String,
    pub(crate) edits: u64,
    pub(crate) faders: lc_model::SavedState,
    /// A show change (keep a version), not only faders that moved.
    pub(crate) version: bool,
    /// The engine's Store count and what was stored last (D175: each Store is a commit).
    pub(crate) stores: u64,
    pub(crate) store_note: String,
}

pub(crate) const FADER_SAVE: Duration = Duration::from_secs(30);

impl App {
    /// Puts a show in the engine. `fresh`: it was not saved yet, so it gets saved now.
    pub(crate) fn open(&mut self, engine: &mut Engine, mut show: Show, fresh: bool) {
        self.file_name.clone_from(&show.name);
        let setup = show.setup.take();
        engine.load(show);
        self.use_setup(setup);
        self.stage.piece = None;
        self.dialog = None;
        self.mode = start_mode(&engine.show);
        // A venue's technician works on the rig first (D185).
        if self.studio && self.settings.role == Some(store::Role::Venue) {
            self.mode = Mode::Scenery;
        }
        self.view = View::Stage;
        self.saved_edits = if fresh { u64::MAX } else { engine.edit_count };
        self.committed_stores = engine.stores;
        self.saved_faders = Some(engine.playback());
        let name = engine.show.name.clone();
        self.remember_show(&name);
    }

    /// Opens an example show as a new show of your own. When you already have a show with
    /// the example's name, the example gets a free name ("Koningsdag-2027 (2)"), so opening
    /// it never replaces your show.
    pub(crate) fn open_example(&mut self, engine: &mut Engine, example: &Show) {
        let mut show = example.clone();
        show.name = free_name(&example.name, &self.store.shows(Place::Internal));
        self.open(engine, show, true);
    }

    pub(crate) fn open_file(&mut self, engine: &mut Engine, place: Place, name: &str) {
        match self
            .store
            .load(place, name)
            .and_then(|text| Show::open(&text).map_err(|x| x.to_string()))
        {
            Ok(show) => {
                // The stick's history comes along, so this console knows who did what.
                if place == Place::Usb
                    && let Err(err) = self.bring_history(Place::Usb, Place::Internal, name)
                {
                    crate::shell::log::line(&format!("history: {err}"));
                }
                self.open(engine, show, place == Place::Usb);
            }
            Err(err) => {
                self.file_msg = (format!("{name}: {err}"), true);
                engine.warn(&format!("{name}: {err}"));
            }
        }
    }

    pub(crate) fn remember_show(&mut self, name: &str) {
        if self.settings.last_show.as_deref() != Some(name) {
            self.settings.last_show = Some(name.to_owned());
            self.store.save_settings(&self.settings);
        }
    }

    /// A show name that isn't used yet.
    pub(crate) fn free_name(&self, base: &str) -> String {
        let used = self.store.shows(Place::Internal);
        // One of the first used.len() + 1 names is always free.
        (1..=used.len() + 1)
            .map(|n| {
                if n == 1 {
                    base.to_owned()
                } else {
                    format!("{base} {n}")
                }
            })
            .find(|n| !used.contains(n))
            .unwrap_or_default()
    }

    /// The console setup to save with the show (D89): the DMX outputs.
    pub(crate) fn setup(&self) -> Option<serde_json::Value> {
        serde_json::to_value(store::ShowSetup {
            outputs: self.settings.outputs.clone(),
        })
        .ok()
    }

    /// Takes over the setup saved with a show, so it plays on the same outputs.
    pub(crate) fn use_setup(&mut self, setup: Option<serde_json::Value>) {
        let Some(show_setup) =
            setup.and_then(|value| serde_json::from_value::<store::ShowSetup>(value).ok())
        else {
            return;
        };
        if show_setup.outputs == self.settings.outputs {
            return;
        }
        self.settings.outputs = show_setup.outputs;
        lc_io::lock(&self.io).outputs = self.settings.outputs.clone();
        self.store.save_settings(&self.settings);
        crate::shell::log::line("DMX outputs taken from the show");
    }

    /// The show as `.zhow` text with everything that is set up: the faders, the
    /// programmer and the console setup (D89).
    pub(crate) fn show_text(&self, engine: &mut Engine) -> String {
        engine.show.setup = self.setup();
        let text = engine.show_json();
        engine.show.setup = None;
        text
    }

    /// Saves the show and the faders now, whatever the timer says (closing, restart, shut down).
    pub(crate) fn save_now(&mut self, engine: &mut Engine) {
        self.last_save = Instant::now() - FADER_SAVE;
        if let Some(job) = self.save_job(engine)
            && let Err(err) = self.write_save(&job)
        {
            engine.warn(&err);
        }
    }

    /// Saves the show internally with a new version, at most every 2 seconds, after a change.
    /// The engine is only locked to copy the show: writing to a slow USB stick must not
    /// hold up the light output.
    pub(crate) fn autosave(&mut self, eng: &Shared) {
        let job = self.save_job(&mut lock(eng));
        if let Some(job) = job
            && let Err(err) = self.write_save(&job)
        {
            lock(eng).warn(&err);
        }
    }

    /// The show to save, or None when nothing changed. Show changes are saved after 2 s
    /// with a new version; faders that only moved after 30 s, without one.
    pub(crate) fn save_job(&mut self, engine: &mut Engine) -> Option<Job> {
        if self.dialog == Some(Dialog::Welcome) {
            return None;
        }
        let gone = self.last_save.elapsed();
        let faders = engine.playback();
        let edited = self.saved_edits != engine.edit_count && gone >= AUTOSAVE;
        let moved = self.saved_faders.as_ref() != Some(&faders) && gone >= FADER_SAVE;
        if !edited && !moved {
            return None;
        }
        self.last_save = Instant::now();
        engine.show.saved = lc_model::iso_now();
        Some(Job {
            name: engine.show.name.clone(),
            stamp: engine.show.saved.clone(),
            text: self.show_text(engine),
            edits: engine.edit_count,
            faders,
            version: edited,
            stores: engine.stores,
            store_note: engine.last_store.clone(),
        })
    }

    pub(crate) fn write_save(&mut self, job: &Job) -> Result<(), String> {
        let done = if job.version {
            self.store.autosave(&job.name, &job.stamp, &job.text)
        } else {
            self.store.save(Place::Internal, &job.name, &job.text)
        };
        done.map_err(|err| format!("Could not save: {err}"))?;
        if job.version && job.stores != self.committed_stores {
            let note = format!("Store {}", job.store_note);
            if let Err(err) = self.commit(Place::Internal, &job.name, &job.text, &note, &job.stamp)
            {
                crate::shell::log::line(&format!("history: {err}"));
            }
            self.committed_stores = job.stores;
        }
        self.saved_edits = job.edits;
        self.saved_faders = Some(job.faders.clone());
        self.saved_at = clock_text();
        Ok(())
    }
}

/// `name`, or with " (2)", " (3)" … after it: the first that isn't in `taken`.
fn free_name(name: &str, taken: &[String]) -> String {
    (1..)
        .map(|number| match number {
            1 => name.to_owned(),
            _ => format!("{name} ({number})"),
        })
        .find(|candidate| !taken.contains(candidate))
        .unwrap_or_else(|| name.to_owned())
}

#[cfg(test)]
#[path = "../../tests/shell/saving.rs"]
mod tests;
