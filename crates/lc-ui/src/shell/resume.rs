//! Resume after a power cut or crash (D200): the console writes where the show stands to a
//! small file; when it starts and the file is there and fresh, it comes back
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
/// How often the console looks whether something changed, and then writes it.
const EVERY: Duration = Duration::from_secs(1);
/// How often it is written when nothing changed. A playing song needs no more: the file's own
/// time says how much further the song is by now.
const REFRESH: Duration = Duration::from_secs(60);

/// The resume file as it was last written, and when the console last looked (D200).
pub struct Kept {
    looked: Instant,
    written: Option<(Instant, Resume)>,
}

impl Kept {
    #[must_use]
    pub fn new() -> Self {
        Self {
            looked: Instant::now(),
            written: None,
        }
    }

    /// Whether the file still says where the show stands, so it needs no writing.
    fn still_holds(&self, point: &Resume) -> bool {
        self.written.as_ref().is_some_and(|(at, written)| {
            let passed = at.elapsed();
            passed < REFRESH && point.follows(written, passed)
        })
    }
}

fn path(root: &Path) -> PathBuf {
    root.join("resume.json")
}

/// The point to come back to and how long ago it was written, if there is a fresh one.
fn read(root: &Path) -> Option<(Resume, Duration)> {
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
    let point = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    Some((point, age))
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
    let (point, away) = read(root)?;
    let said = engine.resume(&point, away)?;
    log::line(&format!("resumed after a power cut or crash: {said}"));
    Some(point.playing.is_some())
}

impl App {
    /// Keeps the resume file up to date (the console only), at most once a second.
    pub(crate) fn keep_resume(&mut self, engine: &Engine) {
        if self.studio || self.resume.looked.elapsed() < EVERY {
            return;
        }
        self.resume.looked = Instant::now();
        let point = engine.resume_point();
        if self.resume.still_holds(&point) {
            return;
        }
        // Once per change, also when it fails: the log gets one line, not one a second.
        if let Err(err) = write(self.store.root(), &point) {
            log::line(&format!("resume file: {err}"));
        }
        self.resume.written = Some((Instant::now(), point));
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
