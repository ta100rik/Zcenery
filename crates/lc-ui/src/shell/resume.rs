//! Resume after a power cut or crash (D200): the console writes where the show stands to a
//! small file every second; when it starts and the file is there and fresh, it comes back
//! there. A clean quit, restart or shut down removes the file.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use lc_engine::Engine;
use lc_engine::resume::Resume;

use crate::App;
use crate::shell::log;

/// Older than this, the console starts fresh: the show is over or the night has moved on.
const FRESH: Duration = Duration::from_secs(30 * 60);
/// How often it is written (only when something changed).
const EVERY: Duration = Duration::from_secs(1);

fn path(root: &Path) -> PathBuf {
    root.join("resume.json")
}

/// The point to come back to, if there is a fresh one.
#[must_use]
pub fn read(root: &Path) -> Option<Resume> {
    let path = path(root);
    let age = std::fs::metadata(&path)
        .ok()?
        .modified()
        .ok()?
        .elapsed()
        .ok()?;
    if age > FRESH {
        return None;
    }
    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

/// Writes it so that a power cut halfway leaves the old file, never half a file.
fn write(root: &Path, point: &Resume) -> std::io::Result<()> {
    let text = serde_json::to_string(point).map_err(std::io::Error::other)?;
    std::fs::create_dir_all(root)?;
    let path = path(root);
    let part = path.with_extension("part");
    let mut file = std::fs::File::create(&part)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    std::fs::rename(part, path)
}

/// Removes it: the console was closed on purpose.
pub fn forget(root: &Path) {
    let _ = std::fs::remove_file(path(root));
}

/// Brings the engine back where the show was, if the file says so. Returns whether a song
/// was playing (the console then opens in Live).
pub fn bring_back(root: &Path, engine: &mut Engine) -> Option<bool> {
    let point = read(root)?;
    let said = engine.resume(&point)?;
    log::line(&format!("resumed after a power cut or crash: {said}"));
    Some(point.playing.is_some())
}

impl App {
    /// Keeps the resume file up to date (the console only), at most once a second.
    pub(crate) fn keep_resume(&mut self, engine: &Engine) {
        if self.studio || self.resume.0.elapsed() < EVERY {
            return;
        }
        self.resume.0 = Instant::now();
        let point = engine.resume_point();
        if self.resume.1.as_ref() == Some(&point) {
            return;
        }
        // Once per change, also when it fails: the log gets one line, not one a second.
        if let Err(err) = write(self.store.root(), &point) {
            log::line(&format!("resume file: {err}"));
        }
        self.resume.1 = Some(point);
    }

    /// The console closes on purpose: next time it starts fresh.
    pub(crate) fn forget_resume(&mut self) {
        if !self.studio {
            forget(self.store.root());
            // Quitting, restarting or shutting down: fog and haze stop first (D227), and the
            // DMX output gets a few frames to say so before the program ends.
            lc_core::lock(&self.eng).smoke_stop();
            std::thread::sleep(std::time::Duration::from_millis(150));
        }
    }
}

#[cfg(test)]
#[path = "../../tests/shell/resume.rs"]
mod tests;
