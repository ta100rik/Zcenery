//! A show's history (D175): every Store and Save is a commit, like git, kept next to the show
//! so it travels with it on a USB stick. The owner chose this.
//!
//! `<name>.zhistory/` beside `<name>.zhow` holds `log.jsonl` (one commit a line, oldest
//! first) and `shows/<id>.zhow`, the show as it was. A commit's id is the SHA-256 of what it
//! holds; its author signs the id with their own key (`lc_io::keys`), so a changed show or a
//! forged name shows. History bring-in: commits from another copy (the stick, another
//! console) are added as they are, after the ones already here; the next commit builds on the
//! newest.

use std::collections::BTreeSet;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const LOG: &str = "log.jsonl";
const SHOWS: &str = "shows";

/// One commit: the show as someone stored or saved it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Commit {
    /// SHA-256 of everything below and of the show's text, 64 hex digits.
    pub id: String,
    /// The commit(s) it came from: none for the first.
    #[serde(default)]
    pub parents: Vec<String>,
    /// Who: the author's name (empty when nobody has a key yet).
    #[serde(default)]
    pub author: String,
    /// The author's public key (64 hex digits), empty when unsigned.
    #[serde(default)]
    pub key: String,
    /// When, as the app writes time stamps.
    pub time: String,
    /// What: "Store", "Save" …
    #[serde(default)]
    pub note: String,
    /// The author's signature of `id`, empty when unsigned.
    #[serde(default)]
    pub sig: String,
    /// SHA-256 of the show's text.
    pub show: String,
}

/// A commit not yet in the history: its author signs [`Draft::id`], then [`History::add`].
#[derive(Clone, Debug)]
pub struct Draft {
    commit: Commit,
    text: String,
}

impl Draft {
    /// What the author signs.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.commit.id
    }

    /// With the author's signature of [`Draft::id`] (the draft came from
    /// [`History::draft_for`] with their name and key).
    #[must_use]
    pub fn sig(mut self, sig: &str) -> Self {
        self.commit.sig = sig.to_owned();
        self
    }
}

/// The history of one show.
pub struct History {
    dir: PathBuf,
}

fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The id: a hash of the parents, author, key, time, note and show.
fn id_of(commit: &Commit) -> String {
    let fields = [
        commit.parents.join(","),
        commit.author.clone(),
        commit.key.clone(),
        commit.time.clone(),
        commit.note.clone(),
        commit.show.clone(),
    ];
    sha(fields.join("\n").as_bytes())
}

/// Hex of the right length, so an id can name a file safely.
fn is_valid_id(id: &str) -> bool {
    id.len() == 64 && id.bytes().all(|byte| byte.is_ascii_hexdigit())
}

impl History {
    /// The history of the show `<dir>/<name>.zhow` (made when the first commit is added).
    #[must_use]
    pub fn of(dir: &Path, name: &str) -> Self {
        Self {
            dir: dir.join(format!("{name}.zhistory")),
        }
    }

    /// An unsigned commit of `text` on top of `parents` (nobody has a key yet).
    #[must_use]
    pub fn draft(text: &str, parents: &[String], time: &str, note: &str) -> Draft {
        Self::draft_for(text, parents, time, note, "", "")
    }

    /// A commit by `author` with public `key`: sign its id, then add it with the signature.
    #[must_use]
    pub fn draft_for(
        text: &str,
        parents: &[String],
        time: &str,
        note: &str,
        author: &str,
        key: &str,
    ) -> Draft {
        let mut commit = Commit {
            id: String::new(),
            parents: parents.to_vec(),
            author: author.to_owned(),
            key: key.to_owned(),
            time: time.to_owned(),
            note: note.to_owned(),
            sig: String::new(),
            show: sha(text.as_bytes()),
        };
        commit.id = id_of(&commit);
        Draft {
            commit,
            text: text.to_owned(),
        }
    }

    /// Adds a commit and its show. A commit already there is left as it is.
    ///
    /// # Errors
    /// The disk is full or read-only, or the draft does not hold together.
    pub fn add(&self, draft: Draft) -> Result<Commit, String> {
        let commit = draft.commit;
        if commit.id != id_of(&commit) || commit.show != sha(draft.text.as_bytes()) {
            return Err("this commit does not hold together".to_owned());
        }
        if self.log().iter().any(|old| old.id == commit.id) {
            return Ok(commit);
        }
        let shows = self.dir.join(SHOWS);
        std::fs::create_dir_all(&shows).map_err(|error| error.to_string())?;
        crate::write(&shows.join(format!("{}.zhow", commit.id)), &draft.text)
            .map_err(|error| error.to_string())?;
        let line = serde_json::to_string(&commit).map_err(|error| error.to_string())?;
        let mut log = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.dir.join(LOG))
            .map_err(|error| error.to_string())?;
        writeln!(log, "{line}").map_err(|error| error.to_string())?;
        log.sync_all().map_err(|error| error.to_string())?;
        Ok(commit)
    }

    /// Every commit, oldest first. A damaged line is left out.
    #[must_use]
    pub fn log(&self) -> Vec<Commit> {
        std::fs::read_to_string(self.dir.join(LOG))
            .unwrap_or_default()
            .lines()
            .filter_map(|line| serde_json::from_str::<Commit>(line).ok())
            .filter(|commit| is_valid_id(&commit.id) && commit.id == id_of(commit))
            .collect()
    }

    /// The show as it was in a commit.
    ///
    /// # Errors
    /// No such commit, or its show was changed after.
    pub fn show(&self, id: &str) -> Result<String, String> {
        let commit = self
            .log()
            .into_iter()
            .find(|commit| commit.id == id)
            .ok_or("no such commit")?;
        let text = std::fs::read_to_string(self.dir.join(SHOWS).join(format!("{id}.zhow")))
            .map_err(|error| error.to_string())?;
        if sha(text.as_bytes()) == commit.show {
            Ok(text)
        } else {
            Err("this show was changed after it was committed".to_owned())
        }
    }

    /// The commit added last: the next one builds on it.
    #[must_use]
    pub fn newest(&self) -> Option<Commit> {
        self.log().pop()
    }

    /// Brings in the commits of another copy's history (the stick's, another console's)
    /// that this one does not have yet; returns how many.
    ///
    /// # Errors
    /// The disk is full or read-only.
    pub fn bring_in(&self, other: &Self) -> Result<usize, String> {
        let have: BTreeSet<String> = self.log().into_iter().map(|commit| commit.id).collect();
        let mut added = 0;
        for commit in other.log() {
            if have.contains(&commit.id) {
                continue;
            }
            let Ok(text) = other.show(&commit.id) else {
                continue;
            };
            self.add(Draft { commit, text })?;
            added += 1;
        }
        Ok(added)
    }
}

#[cfg(test)]
#[path = "../tests/history.rs"]
mod tests;
