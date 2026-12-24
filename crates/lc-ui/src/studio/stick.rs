//! Zcenery Live › Make a USB stick (D186), or Set up a Raspberry Pi (an SD card, Zyad
//! 21 Dec: Studio is the only way to set up Zcenery Live): the only way to get a Zcenery
//! stick or card. The show is checked first (errors stop it), then the OS image and the stick are
//! picked, the stick's name is typed to confirm, and Studio writes the image with the
//! system's administrator rights, checks every byte, and puts the show on the stick. The
//! shows that were on the stick are kept on the computer first.

use std::path::{Path, PathBuf};
use std::process::Child;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use eframe::egui::{self, RichText, Ui};
use lc_engine::diff::changes;
use lc_engine::{Engine, tr, trf};
use lc_io::live::Kind;
use lc_io::stick::{self, Disk, Job};

use crate::App;
use crate::shell::store::Place;
use lc_widgets::theme::{self, BRAND, CUE, DIM};

mod screens;

/// The stick maker's state while its window is open.
#[derive(Default)]
pub(crate) struct StickUi {
    /// What Zcenery Live runs on: a computer (USB stick) or a Raspberry Pi 5 (SD card).
    pub kind: Kind,
    /// The OS image (.iso, or .img for the Pi) to write.
    pub image: String,
    pub disks: Vec<Disk>,
    /// The disk picked, by its path.
    pub pick: Option<String>,
    /// The disk's short name, typed to confirm.
    pub confirm: String,
    looked: Option<Instant>,
    running: Option<Running>,
    /// The last result: done, and what to say.
    pub result: Option<(bool, String)>,
    /// The show to compare with (what is on the stick, or the last one Studio wrote), and
    /// where it came from.
    before: Option<(String, lc_model::Show)>,
    /// The show being written, kept as "the last stick" once writing succeeds.
    writing: Option<(String, String)>,
    /// Zcenery Live being downloaded.
    fetch: Option<Fetch>,
    /// Why the last download failed.
    fetch_error: Option<String>,
}

/// A download of the newest Zcenery Live: bytes so far, the size, and the answer.
struct Fetch {
    done: Arc<AtomicU64>,
    total: Arc<AtomicU64>,
    answer: Receiver<Result<PathBuf, String>>,
}

/// The show a stick holds now, else the copy kept when Studio last wrote one; None the first
/// time.
fn stick_before(root: &Path, name: &str) -> Option<(String, lc_model::Show)> {
    let file = format!("{name}.zhow");
    let on_stick = lc_store::usb_root().and_then(|stick| {
        [stick.join("Zcenery").join(&file), stick.join(&file)]
            .into_iter()
            .find(|path| path.is_file())
    });
    let (from, path) = match on_stick {
        Some(path) => (tr("the show on the USB stick"), path),
        None => (
            tr("the last stick Studio wrote"),
            root.join("sticks").join(&file),
        ),
    };
    let text = std::fs::read_to_string(path).ok()?;
    lc_model::Show::open(&text)
        .ok()
        .map(|show| (from.to_owned(), show))
}

struct Running {
    child: Child,
    progress: PathBuf,
}

impl super::StudioUi {
    /// A stick is being written: its window stays open.
    pub(crate) fn stick_busy(&self) -> bool {
        self.stick.running.is_some() || self.stick.fetch.is_some()
    }
}

/// Whether a file name is an image of this kind: `zcenery-live*.iso` for a computer,
/// `zcenery*pi5*.img` for the Pi (also the build PC's `zcenery-pi5-arm64.img`).
fn image_of(kind: Kind, name: &str) -> bool {
    match kind {
        Kind::Pc => name.starts_with("zcenery-live") && name.ends_with(".iso"),
        Kind::Pi5 => name.starts_with("zcenery") && name.contains("pi5") && name.ends_with(".img"),
    }
}

/// The newest image of this kind in these folders.
fn newest_image(kind: Kind, dirs: &[PathBuf]) -> Option<PathBuf> {
    dirs.iter()
        .filter_map(|dir| std::fs::read_dir(dir).ok())
        .flat_map(|entries| entries.flatten())
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| image_of(kind, name))
        })
        .max_by_key(|path| path.metadata().and_then(|meta| meta.modified()).ok())
}

/// Where an image may be: Downloads, the repository's `vm/` (`make iso`), the data folder.
fn image_places(data: &Path) -> Vec<PathBuf> {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    let mut out = vec![data.join("live"), data.to_path_buf()];
    if let Some(home) = home {
        out.push(home.join("Downloads"));
    }
    if let Ok(dir) = std::env::current_dir() {
        out.push(dir.join("vm"));
    }
    out
}

/// "done total" in the progress file: how far, from 0 to 1.
pub(crate) fn fraction(text: &str) -> Option<f32> {
    let mut words = text.split_whitespace();
    let done: f64 = words.next()?.parse().ok()?;
    let total: f64 = words.next()?.parse().ok()?;
    #[expect(clippy::cast_possible_truncation, reason = "a progress bar")]
    (total > 0.0).then(|| (done / total).clamp(0.0, 1.0) as f32)
}

/// Whether everything is there to write: no errors, an image, a stick, its name typed.
pub(crate) fn ready(errors: usize, image: &Path, disk: Option<&Disk>, typed: &str) -> bool {
    errors == 0 && image.is_file() && disk.is_some_and(|disk| typed.trim() == disk.short())
}

impl App {
    pub(crate) fn open_stick_maker(&mut self) {
        let stick = &mut self.sui.stick;
        stick.result = None;
        stick.confirm.clear();
        let name = self.file_name.clone();
        self.sui.stick.before = stick_before(self.store.root(), &name);
        let stick = &mut self.sui.stick;
        if stick.image.is_empty()
            && let Some(image) = newest_image(stick.kind, &image_places(self.store.root()))
        {
            stick.image = image.display().to_string();
        }
        self.open_dialog(crate::Dialog::Stick);
    }

    /// Zcenery Live › Make a USB stick or Set up a Raspberry Pi: the same maker.
    pub(crate) fn open_live_maker(&mut self, kind: Kind) {
        self.set_stick_kind(kind);
        self.open_stick_maker();
    }

    /// A computer or a Pi: the image found for that kind, and the disk picked again.
    fn set_stick_kind(&mut self, kind: Kind) {
        let stick = &mut self.sui.stick;
        if stick.kind == kind {
            return;
        }
        stick.kind = kind;
        stick.pick = None;
        stick.confirm.clear();
        stick.fetch_error = None;
        stick.image = newest_image(kind, &image_places(self.store.root()))
            .map(|image| image.display().to_string())
            .unwrap_or_default();
    }

    fn start_stick(&mut self, engine: &mut Engine, image: PathBuf, disk: Disk) {
        // A Save first, so the show's history on the stick has this version (D175).
        self.save_commit(engine);
        let stamp = lc_model::iso_now().replace(':', "-");
        let work = std::env::temp_dir().join(format!("zcenery-stick-{stamp}"));
        let show = work.join(format!("{}.zhow", engine.show.name));
        let text = self.show_text(engine);
        self.sui.stick.writing = Some((engine.show.name.clone(), text.clone()));
        let written = std::fs::create_dir_all(&work).and_then(|()| std::fs::write(&show, text));
        if let Err(err) = written {
            self.sui.stick.result = Some((
                false,
                format!("{}: {err}", tr("Could not get the show ready")),
            ));
            return;
        }
        let job = Job {
            image,
            disk,
            backup: self.store.root().join("stick-backups").join(&stamp),
            // The show and its history; the stick's own history is joined, not replaced.
            shows: std::iter::once(show)
                .chain(
                    self.store
                        .dir(Place::Internal)
                        .map(|dir| dir.join(format!("{}.zhistory", engine.show.name)))
                        .filter(|history| history.is_dir()),
                )
                .collect(),
            progress: work.join("progress"),
        };
        let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("zcenery-studio"));
        crate::shell::log::line(&format!("stick: writing {}", job.disk.label()));
        match stick::elevated(&exe, &job.args()).spawn() {
            Ok(child) => {
                self.sui.stick.running = Some(Running {
                    child,
                    progress: job.progress,
                });
            }
            Err(err) => {
                self.sui.stick.result =
                    Some((false, format!("{}: {err}", tr("Could not start writing"))));
            }
        }
    }

    /// What changed since the stick (or the last stick written): fixtures, stage, line-up.
    fn stick_changes(&mut self, ui: &mut Ui, engine: &Engine) {
        let Some((from, before)) = &self.sui.stick.before else {
            ui.label(theme::dim(tr(
                "First stick with this show: all of it is new",
            )));
            return;
        };
        let mut now = engine.show.clone();
        now.setup = self.setup();
        let mut old = before.clone();
        // The name and when it was saved don't count as changes.
        old.name.clone_from(&now.name);
        let list = changes(&old, &now);
        if list.is_empty() {
            ui.label(RichText::new(trf("Same as {}", &[from])).color(CUE));
            return;
        }
        egui::CollapsingHeader::new(
            RichText::new(trf("{} changes since {}", &[&list.len(), from])).color(BRAND),
        )
        .id_salt("stick-changes")
        .default_open(true)
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .max_height(260.0)
                .show(ui, |ui| {
                    let mut area = None;
                    for change in &list {
                        if area != Some(change.area) {
                            area = Some(change.area);
                            ui.label(RichText::new(change.area.name()).strong().color(DIM));
                        }
                        ui.label(format!("   {}", change.text));
                    }
                });
        });
    }

    fn stick_progress(&mut self, ui: &mut Ui) {
        let Some(running) = &mut self.sui.stick.running else {
            return;
        };
        let text = std::fs::read_to_string(&running.progress).unwrap_or_default();
        let part = fraction(&text).unwrap_or(0.0);
        ui.add_space(12.0);
        ui.label(if part < 0.5 {
            tr("Writing the stick… keep it in")
        } else {
            tr("Checking every byte…")
        });
        ui.add(egui::ProgressBar::new(part).show_percentage());
        ui.label(RichText::new(tr("This takes a few minutes.")).color(DIM));
        ui.ctx().request_repaint_after(Duration::from_millis(250));
        let Ok(Some(status)) = running.child.try_wait() else {
            return;
        };
        let text = std::fs::read_to_string(&running.progress).unwrap_or_default();
        let result = if let Some(note) = text.strip_prefix("ok") {
            let note = note.trim();
            let done = tr("✓ Done: take the stick out and start the laptop from it.");
            (
                true,
                if note.is_empty() {
                    done.to_owned()
                } else {
                    format!("{done} {note}")
                },
            )
        } else if let Some(err) = text.strip_prefix("error:") {
            (false, err.trim().to_owned())
        } else if status.success() {
            (false, tr("Writing stopped without saying why").to_owned())
        } else {
            (
                false,
                tr("Not written: the password was not given, or writing was stopped").to_owned(),
            )
        };
        crate::shell::log::line(&format!("stick: {result:?}"));
        // Kept to compare with next time (only when it really went onto the stick).
        if let Some((name, text)) = self.sui.stick.writing.take()
            && result.0
        {
            let dir = self.store.root().join("sticks");
            if let Err(err) = std::fs::create_dir_all(&dir)
                .and_then(|()| std::fs::write(dir.join(format!("{name}.zhow")), text))
            {
                crate::shell::log::line(&format!("stick: keeping a copy: {err}"));
            }
        }
        self.sui.stick.result = Some(result);
        self.sui.stick.running = None;
        self.sui.stick.confirm.clear();
    }
}

/// `zcenery-studio --write-stick …`: the copy of Studio that runs as administrator (D186).
pub fn write_stick_cli(args: &[String]) -> std::process::ExitCode {
    let Some(job) = Job::from_args(args) else {
        eprintln!("zcenery-studio --write-stick: wrong arguments");
        return std::process::ExitCode::FAILURE;
    };
    let result = stick::write_stick(&job);
    let text = match &result {
        Ok(note) => format!("ok {note}"),
        Err(err) => format!("error: {err}"),
    };
    std::fs::write(&job.progress, &text).ok();
    eprintln!("{text}");
    if result.is_ok() {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    }
}

#[cfg(test)]
#[path = "../../tests/studio/stick.rs"]
mod tests;
