//! Console updates from a USB stick (D208), as the owner chose: an update brings a new app and
//! the wing's firmware (never the OS), signed with the release key Studio's updates use too.
//!
//! On the stick an update is a folder `zcenery-update` with `console.json`, a release list
//! ([`Release`]) whose files are the app for each kind of console (`console-x86_64`,
//! `console-aarch64`) and the wing's firmware (`wing-programmer`, `wing-fader-module`), each
//! named by its file name next to the list. The console takes it only when a key in
//! [`RELEASE_KEYS`] signed the list and every file matches its SHA-256 in it.
//!
//! Installing unpacks it into `system/app` in the console's data folder (on the stick's Zcenery
//! partition), keeps the app before it in `system/previous` and marks it `trial 0` in
//! `system/state`. `/usr/bin/zcenery` (os/config) starts it on trial and goes back to the app
//! before it when it doesn't run a minute in 3 starts.

use std::path::{Path, PathBuf};

use crate::online::update::{File, RELEASE_KEYS, Release};
use crate::stick::keys;

/// The folder an update sits in, at the top of a USB stick.
pub const FOLDER: &str = "zcenery-update";
/// The release list in it.
pub const LIST: &str = "console.json";

/// This console's app, as the release list names it.
#[must_use]
pub fn target() -> String {
    format!("console-{}", std::env::consts::ARCH)
}

/// The wing firmware files of a release: (file in the list, name in `wing/`).
fn wing_files(release: &Release) -> impl Iterator<Item = (&File, String)> {
    release.files.iter().filter_map(|file| {
        file.target
            .strip_prefix("wing-")
            .map(|board| (file, format!("{board}.bin")))
    })
}

/// A file's name next to the list: only the last part of its `url`, so a list can't point
/// anywhere else.
fn local_name(file: &File) -> Option<&str> {
    file.url
        .rsplit(['/', '\\'])
        .next()
        .filter(|name| !name.is_empty() && !name.starts_with('.') && !name.contains(':'))
}

/// An update found on a stick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub release: Release,
    /// The `zcenery-update` folder.
    pub dir: PathBuf,
}

/// Reads and checks the update in `dir` (a `zcenery-update` folder) for this console.
///
/// # Errors
/// Updates aren't set up yet (no release key built in), the list is damaged, not signed by
/// Zcenery, or has no app for this console.
pub fn read(dir: &Path, trusted: &[&str]) -> Result<Offer, String> {
    if trusted.is_empty() {
        return Err("updates aren't set up on this console yet (no release key)".to_owned());
    }
    let text = std::fs::read_to_string(dir.join(LIST))
        .map_err(|error| format!("{LIST} can't be read: {error}"))?;
    let release: Release =
        serde_json::from_str(&text).map_err(|_| "the update is damaged".to_owned())?;
    if !release.signed_by(trusted) {
        return Err("the update is not signed by Zcenery: it can't be installed".to_owned());
    }
    if release.file_for(&target()).is_none() {
        return Err(format!(
            "the update has no app for this console ({})",
            target()
        ));
    }
    Ok(Offer {
        release,
        dir: dir.to_owned(),
    })
}

/// The first update on any of the sticks mounted in `roots`' folders (`/media/sdb1`, …) or
/// in `own` (the console's own stick): None when there is none.
#[must_use]
pub fn find(roots: &[PathBuf], own: &Path) -> Option<Result<Offer, String>> {
    let mut places = vec![own.join(FOLDER)];
    for root in roots {
        if let Ok(entries) = std::fs::read_dir(root) {
            let mut sticks: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
            sticks.sort();
            places.extend(sticks.into_iter().map(|stick| stick.join(FOLDER)));
        }
    }
    places
        .into_iter()
        .find(|dir| dir.join(LIST).is_file())
        .map(|dir| read(&dir, RELEASE_KEYS))
}

/// Copies `from` to `to` and checks it against the list.
fn copy_checked(from: &Path, to: &Path, file: &File) -> Result<(), String> {
    let mut read =
        std::fs::File::open(from).map_err(|error| format!("{}: {error}", from.display()))?;
    let mut out = std::fs::File::create(to).map_err(|error| error.to_string())?;
    let hash = crate::online::update::copy_hashing(&mut read, &mut out, &mut |_| ())
        .map_err(|error| error.to_string())?;
    out.sync_all().ok();
    if hash != file.sha256.to_lowercase() {
        return Err(format!(
            "{} is not the file Zcenery released: the update was not installed",
            from.file_name().unwrap_or_default().to_string_lossy()
        ));
    }
    Ok(())
}

/// Writes `text` to `path` in one go (a power cut leaves the old or the new text).
fn write_whole(path: &Path, text: &str) -> std::io::Result<()> {
    let new = path.with_extension("new");
    std::fs::write(&new, text)?;
    std::fs::File::open(&new)?.sync_all().ok();
    std::fs::rename(&new, path)
}

/// What `system/state` says.
#[must_use]
pub fn state(system: &Path) -> Option<String> {
    std::fs::read_to_string(system.join("state"))
        .ok()
        .map(|text| text.trim().to_owned())
}

/// The build of the update the console runs, if it runs one.
#[must_use]
pub fn installed(system: &Path) -> Option<String> {
    if !system.join("app/zcenery").is_file() {
        return None;
    }
    std::fs::read_to_string(system.join("app/build"))
        .ok()
        .map(|text| text.trim().to_owned())
}

/// Installs `offer` into `system` (the `system` folder in the console's data folder), to start
/// on trial at the next start of the app.
///
/// # Errors
/// A file is missing or not the one in the signed list, or the stick is full.
pub fn install(offer: &Offer, system: &Path) -> Result<(), String> {
    let io = |error: std::io::Error| error.to_string();
    let new = system.join("new");
    std::fs::remove_dir_all(&new).ok();
    std::fs::create_dir_all(new.join("wing")).map_err(io)?;
    let app = offer
        .release
        .file_for(&target())
        .ok_or_else(|| "the update has no app for this console".to_owned())?;
    let mut files = vec![(app, "zcenery".to_owned())];
    files.extend(wing_files(&offer.release).map(|(file, name)| (file, format!("wing/{name}"))));
    for (file, name) in files {
        let from = local_name(file)
            .map(|local| offer.dir.join(local))
            .ok_or_else(|| "the update is damaged".to_owned())?;
        if let Err(error) = copy_checked(&from, &new.join(&name), file) {
            std::fs::remove_dir_all(&new).ok();
            return Err(error);
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(new.join("zcenery"), std::fs::Permissions::from_mode(0o755)).ok();
    }
    std::fs::write(new.join("build"), &offer.release.version).map_err(io)?;
    // The app before stays as the way back, if it ran well; else the stick's own app is.
    let (app_dir, previous) = (system.join("app"), system.join("previous"));
    if app_dir.join("zcenery").is_file() {
        std::fs::remove_dir_all(&previous).ok();
        if state(system).as_deref() == Some("good") {
            std::fs::rename(&app_dir, &previous).map_err(io)?;
        } else {
            std::fs::remove_dir_all(&app_dir).map_err(io)?;
        }
    }
    std::fs::rename(&new, &app_dir).map_err(io)?;
    write_whole(&system.join("state"), "trial 0\n").map_err(io)
}

/// `--console-update VERSION NOTES_FILE OUT_DIR TARGET=FILE …`, on the owner's computer
/// (`make update` runs it): a signed `console.json` in OUT_DIR with the files copied next to it.
/// None when `args` is no such command.
#[must_use]
pub fn cli(args: &[String]) -> Option<std::process::ExitCode> {
    let [flag, version, notes, out, files @ ..] = args else {
        return None;
    };
    if flag != "--console-update" {
        return None;
    }
    let fail = |error: String| {
        eprintln!("zcenery: {error}");
        Some(std::process::ExitCode::FAILURE)
    };
    let dir = crate::online::update::release_dir();
    let Some(key) = keys::mine(&dir) else {
        return fail(format!(
            "no release key in {}: make it once with zcenery-studio --release-key \"Your name\"",
            dir.display()
        ));
    };
    let notes: Vec<String> = std::fs::read_to_string(notes)
        .unwrap_or_default()
        .lines()
        .map(|line| {
            line.trim()
                .trim_start_matches(['-', '*', '•'])
                .trim()
                .to_owned()
        })
        .filter(|line| !line.is_empty())
        .collect();
    let out = PathBuf::from(out);
    if let Err(error) = std::fs::create_dir_all(&out) {
        return fail(error.to_string());
    }
    let mut pairs = vec![];
    for pair in files {
        let Some((target, path)) = pair.split_once('=') else {
            return fail(format!("{pair}: give TARGET=FILE"));
        };
        let path = PathBuf::from(path);
        let name = path.file_name().unwrap_or_default();
        if let Err(error) = std::fs::copy(&path, out.join(name)) {
            return fail(format!("{}: {error}", path.display()));
        }
        pairs.push((target.to_owned(), out.join(name)));
    }
    let now = lc_model::iso_now();
    let date = now.get(..10).unwrap_or(&now);
    let mut list =
        match crate::online::update::release_list(&key, version, date, &notes, ".", &pairs) {
            Ok(list) => list,
            Err(error) => return fail(error),
        };
    for file in &mut list.files {
        file.url = file.url.trim_start_matches("./").to_owned();
    }
    list.sign(&key);
    match serde_json::to_string_pretty(&list)
        .map_err(|error| error.to_string())
        .and_then(|text| std::fs::write(out.join(LIST), text).map_err(|e| e.to_string()))
    {
        Ok(()) => {
            println!("Signed {version} in {}", out.display());
            Some(std::process::ExitCode::SUCCESS)
        }
        Err(error) => fail(error),
    }
}

#[cfg(test)]
#[path = "../../tests/stick/console_update.rs"]
mod tests;
