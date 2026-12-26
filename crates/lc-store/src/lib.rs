//! The file adapter for [`lc_core::ShowStore`]: shows, their versions and the console
//! settings on disk.
//!
//! Internal: `$XDG_DATA_HOME/zcenery` (or `~/.local/share/zcenery`). Zcenery Studio on a Mac
//! keeps it in `~/Library/Application Support/Zcenery`, on Windows in `%APPDATA%\Zcenery`
//! (D175), or in `%USERPROFILE%\Zcenery Studio` when it came from the Microsoft Store, because
//! Windows deletes a Store app's `%APPDATA%` files with the app. USB stick: a `Zcenery` folder
//! on the first mounted stick under /media or /run/media.

pub mod history;
pub mod live_lock;

use std::path::{Path, PathBuf};

use lc_core::{Place, ShowStore};
use lc_engine::tr;

/// The data folder of Studio from the Microsoft Store: outside `%APPDATA%`, so the shows
/// stay when Studio is uninstalled, as they do with the setup program. Not named "Zcenery":
/// that is what a clone of the source code is called.
fn msix_data_root(env: impl Fn(&str) -> Option<std::ffi::OsString>) -> Option<PathBuf> {
    env("USERPROFILE").map(|home| PathBuf::from(home).join("Zcenery Studio"))
}

/// Where this system keeps an app's own data, by the system's own rules (D175).
fn data_root(os: &str, env: impl Fn(&str) -> Option<std::ffi::OsString>) -> Option<PathBuf> {
    match os {
        "windows" => env("APPDATA").map(|dir| PathBuf::from(dir).join("Zcenery")),
        "macos" => {
            env("HOME").map(|home| PathBuf::from(home).join("Library/Application Support/Zcenery"))
        }
        _ => env("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| env("HOME").map(|home| PathBuf::from(home).join(".local/share")))
            .map(|dir| dir.join("zcenery")),
    }
}

/// How many auto-saved versions a show keeps.
pub const VERSIONS: usize = 20;
const EXT: &str = "zhow";
/// Shows saved before the line-up (D103) were `.zcene`; they still open. A `.zcene` is now
/// a scene, so only one whose text says it is a show counts as a show.
const OLD: &str = "zcene";
/// The line-up's building blocks (D103): an artist, a song (or mini .zong), a scene.
pub const BLOCKS: [&str; 3] = ["zinger", "zong", "zcene"];

/// Shows and settings as files in a folder.
#[derive(Clone)]
pub struct FileStore {
    root: PathBuf,
}

fn write(path: &Path, text: &str) -> std::io::Result<()> {
    write_bytes(path, text.as_bytes())
}

fn write_bytes(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    // Write next to it, then rename: a power cut never leaves half a show.
    // sync_all: on the USB stick the show is really on it before we say it is saved.
    let tmp = path.with_extension("tmp");
    let mut file = std::fs::File::create(&tmp)?;
    std::io::Write::write_all(&mut file, bytes)?;
    file.sync_all()?;
    std::fs::rename(tmp, path)
}

/// A `.zcene` file that holds a show (from before D103), not a scene.
fn old_show(place: &Path) -> bool {
    let mut head = [0u8; 64];
    let n = std::fs::File::open(place)
        .and_then(|mut file| std::io::Read::read(&mut file, &mut head))
        .unwrap_or(0);
    String::from_utf8_lossy(&head[..n]).contains("zcenery-show")
}

fn ext(place: &Path) -> String {
    place
        .extension()
        .map(|x| x.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

/// Downloads that Studio fetches again when it needs them, too big to copy along.
const DOWNLOADS: [&str; 2] = ["live", "updates"];

/// Copies the data of a Studio from the setup program to a Store Studio's folder, the first
/// time only: `to` is made at the end, from a finished copy.
fn copy_data_once(from: &Path, to: &Path) -> std::io::Result<()> {
    if to.exists() || !from.is_dir() {
        return Ok(());
    }
    let unfinished = to.with_extension("copying");
    std::fs::remove_dir_all(&unfinished).ok();
    copy_folder(from, &unfinished, &DOWNLOADS)?;
    std::fs::rename(unfinished, to)
}

fn copy_folder(from: &Path, to: &Path, skip: &[&str]) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        if skip.iter().any(|skipped| name == *skipped) {
            continue;
        }
        if entry.file_type()?.is_dir() {
            copy_folder(&entry.path(), &to.join(name), &[])?;
        } else {
            std::fs::copy(entry.path(), to.join(name))?;
        }
    }
    Ok(())
}

/// Files in a folder that `keep` likes, by name.
fn files(dir: &Path, keep: impl Fn(&Path) -> bool) -> Vec<PathBuf> {
    let mut list: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|dir| {
            dir.flatten()
                .map(|entry| entry.path())
                .filter(|place| keep(place))
                .collect()
        })
        .unwrap_or_default();
    list.sort();
    list
}

/// Show files in a folder (`.zhow`, and old `.zcene` shows), by name.
fn list(dir: &Path) -> Vec<PathBuf> {
    files(dir, |place| {
        let x = ext(place);
        x == EXT || x == OLD && old_show(place)
    })
}

fn stem(place: &Path) -> String {
    place
        .file_stem()
        .map(|store| store.to_string_lossy().into_owned())
        .unwrap_or_default()
}

impl FileStore {
    /// The console's own storage.
    #[must_use]
    pub fn new() -> Self {
        let env = |name: &str| std::env::var_os(name);
        let usual = data_root(std::env::consts::OS, env)
            .unwrap_or_else(|| std::env::temp_dir().join("zcenery"));
        if !lc_core::app_package::is_msix() {
            return Self { root: usual };
        }
        let Some(root) = msix_data_root(env) else {
            return Self { root: usual };
        };
        // Best effort: when copying fails Studio starts empty and the old folder is untouched.
        copy_data_once(&usual, &root).ok();
        Self { root }
    }

    /// Storage in a folder of your choice (tests, a second data folder).
    #[must_use]
    pub const fn at(root: PathBuf) -> Self {
        Self { root }
    }

    /// The show file of a name: `.zhow`, else an old `.zcene`.
    fn show_path(&self, place: Place, name: &str) -> Result<PathBuf, String> {
        let dir = self.dir(place).ok_or(tr("No USB stick found"))?;
        let new = dir.join(format!("{name}.{EXT}"));
        let old = dir.join(format!("{name}.{OLD}"));
        Ok(if !new.exists() && old.exists() {
            old
        } else {
            new
        })
    }

    fn versions_dir(&self, name: &str) -> PathBuf {
        self.root.join("versions").join(name)
    }
}

impl Default for FileStore {
    fn default() -> Self {
        Self::new()
    }
}

impl ShowStore for FileStore {
    /// On the live USB stick the console's storage is the stick's Zcenery partition (D63,
    /// D100), so it says so.
    fn place_name(&self, place: Place) -> String {
        let mounted = std::fs::read_to_string("/proc/mounts").is_ok_and(|mount| {
            mount
                .lines()
                .any(|line| line.split(' ').nth(1) == Some(self.root.to_string_lossy().as_ref()))
        });
        if place == Place::Internal && mounted {
            "This USB stick (Zcenery)".into()
        } else {
            place.name().into()
        }
    }

    fn root(&self) -> &Path {
        &self.root
    }

    /// On a stick it is its Zcenery folder, or the top of the stick when it has none: where
    /// a file copied on a Mac or PC usually lands (D84).
    fn dir(&self, place: Place) -> Option<PathBuf> {
        match place {
            Place::Internal => Some(self.root.join("shows")),
            Place::Usb => usb_root().map(|root| {
                let z = root.join("Zcenery");
                if z.is_dir() { z } else { root }
            }),
        }
    }

    fn shows(&self, place: Place) -> Vec<String> {
        let mut list: Vec<String> = self
            .dir(place)
            .map(|dir| list(&dir).iter().map(|file| stem(file)).collect())
            .unwrap_or_default();
        list.dedup();
        list
    }

    fn blocks(&self, place: Place) -> Vec<(String, String)> {
        self.dir(place)
            .map(|dir| {
                files(&dir, |file| {
                    let x = ext(file);
                    BLOCKS.contains(&x.as_str()) && !(x == OLD && old_show(file))
                })
                .iter()
                .map(|file| (stem(file), ext(file)))
                .collect()
            })
            .unwrap_or_default()
    }

    fn save_paperwork(&self, place: Place, name: &str, pdf: &[u8]) -> Result<PathBuf, String> {
        let dir = self.dir(place).ok_or(tr("No USB stick found"))?;
        let path = dir.join(format!("{name} paperwork.pdf"));
        write_bytes(&path, pdf).map_err(|error| error.to_string())?;
        Ok(path)
    }

    fn save_block(&self, place: Place, name: &str, ext: &str, text: &str) -> Result<(), String> {
        let dir = self.dir(place).ok_or(tr("No USB stick found"))?;
        write(&dir.join(format!("{name}.{ext}")), text).map_err(|error| error.to_string())
    }

    fn load_block(&self, place: Place, name: &str, ext: &str) -> Result<String, String> {
        let dir = self.dir(place).ok_or(tr("No USB stick found"))?;
        std::fs::read_to_string(dir.join(format!("{name}.{ext}")))
            .map_err(|error| error.to_string())
    }

    fn save(&self, place: Place, name: &str, text: &str) -> Result<(), String> {
        let dir = self.dir(place).ok_or(tr("No USB stick found"))?;
        write(&dir.join(format!("{name}.{EXT}")), text).map_err(|error| error.to_string())
    }

    fn load(&self, place: Place, name: &str) -> Result<String, String> {
        std::fs::read_to_string(self.show_path(place, name)?).map_err(|error| error.to_string())
    }

    fn delete(&self, place: Place, name: &str) -> Result<(), String> {
        std::fs::remove_file(self.show_path(place, name)?).map_err(|error| error.to_string())
    }

    /// Old versions beyond [`VERSIONS`] go.
    fn autosave(&self, name: &str, stamp: &str, text: &str) -> Result<(), String> {
        self.save(Place::Internal, name, text)?;
        let dir = self.versions_dir(name);
        let file = stamp.replace(':', "-");
        write(&dir.join(format!("{file}.{EXT}")), text).map_err(|error| error.to_string())?;
        let all = list(&dir);
        for old in all.iter().take(all.len().saturating_sub(VERSIONS)) {
            std::fs::remove_file(old).ok();
        }
        Ok(())
    }

    fn versions(&self, name: &str) -> Vec<(String, PathBuf)> {
        let mut list: Vec<(String, PathBuf)> = list(&self.versions_dir(name))
            .into_iter()
            .map(|place| {
                let store = stem(&place);
                let shown = store.get(..10).map_or_else(
                    || store.clone(),
                    |dir| {
                        format!(
                            "{dir} {}",
                            store.get(11..19).unwrap_or("").replace('-', ":")
                        )
                    },
                );
                (shown, place)
            })
            .collect();
        list.reverse();
        list
    }

    fn settings_text(&self) -> Option<String> {
        std::fs::read_to_string(self.root.join("settings.json")).ok()
    }

    fn save_settings_text(&self, text: &str) {
        write(&self.root.join("settings.json"), text).ok();
    }
}

/// The first mounted USB stick: a folder in /media/<user>/, /run/media/<user>/ or /media/.
#[must_use]
pub fn usb_root() -> Option<PathBuf> {
    let mounts = std::fs::read_to_string("/proc/mounts").unwrap_or_default();
    mounts
        .lines()
        .filter_map(|line| line.split_whitespace().nth(1))
        .map(|mount| PathBuf::from(mount.replace("\\040", " ")))
        .find(|mount| mount.starts_with("/media") || mount.starts_with("/run/media"))
}

#[cfg(test)]
#[path = "../tests/lib.rs"]
mod tests;
