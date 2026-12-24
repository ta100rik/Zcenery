//! Every Store and Save is a commit in the show's history (D175), signed with this author's
//! key when there is one (`lc_io::keys`). The history travels with the show: saving to a
//! USB stick brings this console's commits onto the stick, and opening from the stick brings
//! the stick's commits here. The next commit builds on the newest.

use lc_core::Place;
use lc_store::history::{Commit, History};

use crate::App;

/// The show's text without when it was saved, to tell a real change from a save of the same.
fn content(text: &str) -> serde_json::Value {
    let mut value: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
    if let Some(object) = value.as_object_mut() {
        object.remove("saved");
    }
    value
}

impl App {
    /// The history of show `name` in `place`, if that place is there.
    pub(crate) fn history(&self, place: Place, name: &str) -> Option<History> {
        self.store.dir(place).map(|dir| History::of(&dir, name))
    }

    /// A commit of `text` in the show's history at `place`, with `note` ("Save", "Store
    /// Scene 3 in Intro"). Nothing when the show is the same as the newest commit's.
    pub(crate) fn commit(
        &self,
        place: Place,
        name: &str,
        text: &str,
        note: &str,
        time: &str,
    ) -> Result<Option<Commit>, String> {
        let Some(history) = self.history(place, name) else {
            return Ok(None);
        };
        let newest = history.newest();
        if let Some(newest) = &newest
            && history
                .show(&newest.id)
                .is_ok_and(|old| content(&old) == content(text))
        {
            return Ok(None);
        }
        let parents: Vec<String> = newest.into_iter().map(|commit| commit.id).collect();
        let draft = match lc_io::keys::mine(self.store.root()) {
            Some(key) => {
                let draft =
                    History::draft_for(text, &parents, time, note, &key.name, &key.public());
                let signature = key.sign(draft.id().as_bytes());
                draft.sig(&signature)
            }
            None => History::draft(text, &parents, time, note),
        };
        history.add(draft).map(Some)
    }

    /// Save (Show files): a commit where it was saved; on the stick, with this console's
    /// commits brought along first. A history that can't be written never stops the save.
    pub(crate) fn commit_save(&self, place: Place, name: &str, text: &str, time: &str) {
        let done = if place == Place::Usb {
            self.bring_history(Place::Internal, Place::Usb, name)
                .map(|_| ())
        } else {
            Ok(())
        }
        .and_then(|()| self.commit(place, name, text, "Save", time).map(|_| ()));
        if let Err(err) = done {
            crate::shell::log::line(&format!("history: {err}"));
        }
    }

    /// Brings the commits of show `name` from one place's history into the other's.
    pub(crate) fn bring_history(
        &self,
        from: Place,
        to: Place,
        name: &str,
    ) -> Result<usize, String> {
        match (self.history(from, name), self.history(to, name)) {
            (Some(from), Some(to)) => to.bring_in(&from),
            _ => Ok(0),
        }
    }
}

#[cfg(test)]
#[path = "../../tests/shell/history.rs"]
mod tests;
