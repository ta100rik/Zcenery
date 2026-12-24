//! Studio updates (D175, SCRUM-26), as the owner chose: Studio checks for a newer version,
//! shows what's new and installs only after a yes.
//!
//! A release is a small list (`studio.json`): the version, what's new, and for each kind of
//! computer the installer's address, size and SHA-256. The list is signed with the release
//! key (Ed25519, made and kept like an author key, see `keys`), and Studio trusts only the
//! public keys in [`RELEASE_KEYS`]. A download is used only when its SHA-256 matches the
//! signed list, so neither a changed list nor a changed installer gets through.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::stick::keys::{self, AuthorKey};

/// Where Studio looks for the newest release list; `ZCENERY_UPDATES` overrides it (tests, a
/// local server).
pub const LIST: &str =
    "https://github.com/ta100rik/zcenery-releases/releases/latest/download/studio.json";

/// The release keys Studio and console updates (D208) trust (64 hex digits each): Zyad's
/// release key, made on 20 Dec 2026 on his build PC (`--release-key`), where it stays.
pub const RELEASE_KEYS: &[&str] =
    &["16040ae6a670cae64ba6cd32e780f34095d185541b0b81a8e291f4c2b0917ccd"];

/// One installer in a release.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct File {
    /// Which computers: `linux-x86_64`, `linux-aarch64`, `windows-x86_64`, `macos-aarch64`,
    /// `macos-x86_64`.
    pub target: String,
    pub url: String,
    pub sha256: String,
    pub bytes: u64,
}

/// A release list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Release {
    /// Like "0.2.0".
    pub version: String,
    /// Like "2026-12-21".
    pub date: String,
    /// What's new, a line each.
    pub notes: Vec<String>,
    pub files: Vec<File>,
    /// The release key's public half and its signature of the list without `sig`.
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub sig: String,
}

impl Release {
    /// What is signed: the list as JSON without its signature.
    fn signed_text(&self) -> String {
        let mut bare = self.clone();
        bare.sig.clear();
        serde_json::to_string(&bare).unwrap_or_default()
    }

    /// Whether one of `trusted` signed this list.
    #[must_use]
    pub fn signed_by(&self, trusted: &[&str]) -> bool {
        trusted.contains(&self.key.as_str())
            && keys::check(&self.key, self.signed_text().as_bytes(), &self.sig)
    }

    /// Signs the list with the release key.
    pub fn sign(&mut self, key: &AuthorKey) {
        self.key = key.public();
        self.sig = key.sign(self.signed_text().as_bytes());
    }

    /// The installer for this computer.
    #[must_use]
    pub fn file_for(&self, target: &str) -> Option<&File> {
        self.files.iter().find(|file| file.target == target)
    }
}

/// This computer's kind, as the release list names it.
#[must_use]
pub fn this_target() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}

/// "0.10.2" as numbers, so 0.10 is newer than 0.9. A part that isn't a number counts 0.
fn numbers(version: &str) -> Vec<u64> {
    version
        .trim()
        .trim_start_matches('v')
        .split(['.', '-', '+'])
        .take(3)
        .map(|part| part.parse().unwrap_or(0))
        .collect()
}

/// Whether `offered` is newer than `running`.
#[must_use]
pub fn newer(offered: &str, running: &str) -> bool {
    numbers(offered) > numbers(running)
}

/// What a check found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// This version is the newest.
    UpToDate,
    /// A newer, signed release with an installer for this computer.
    Newer(Release),
    /// Updates can't be trusted yet: no release key is built in.
    NotSetUp,
    /// Studio came from the Microsoft Store, which updates it.
    ByMicrosoftStore,
}

/// Reads a release list's text and decides, for `running` on `target`.
///
/// # Errors
/// The list is damaged or not signed by a trusted key.
pub fn judge(text: &str, running: &str, target: &str, trusted: &[&str]) -> Result<Found, String> {
    if trusted.is_empty() {
        return Ok(Found::NotSetUp);
    }
    let release: Release =
        serde_json::from_str(text).map_err(|_| "the release list is damaged".to_owned())?;
    if !release.signed_by(trusted) {
        return Err("the release list is not signed by Zcenery: it was not used".to_owned());
    }
    if !newer(&release.version, running) || release.file_for(target).is_none() {
        return Ok(Found::UpToDate);
    }
    Ok(Found::Newer(release))
}

fn list_url() -> String {
    std::env::var("ZCENERY_UPDATES").unwrap_or_else(|_| LIST.to_owned())
}

/// Plain http only for this computer (tests, a local server).
pub(crate) fn url_ok(url: &str) -> bool {
    url.starts_with("https://")
        || url.starts_with("http://127.0.0.1")
        || url.starts_with("http://localhost")
}

/// Asks for the newest release (blocks: run it off the UI thread).
///
/// # Errors
/// Offline, or the list is damaged or unsigned.
pub fn check(running: &str) -> Result<Found, String> {
    if lc_core::app_package::is_msix() {
        return Ok(Found::ByMicrosoftStore);
    }
    if RELEASE_KEYS.is_empty() {
        return Ok(Found::NotSetUp);
    }
    let url = list_url();
    if !url_ok(&url) {
        return Err(format!("updates need https: {url}"));
    }
    let mut response = crate::online::profile::agent(Some(Duration::from_secs(20)))
        .get(&url)
        .call()
        .map_err(|error| format!("could not reach the updates: {error}"))?;
    if response.status().as_u16() == 404 {
        return Ok(Found::UpToDate);
    }
    if !response.status().is_success() {
        return Err(format!("the updates answered {}", response.status()));
    }
    let text = response
        .body_mut()
        .with_config()
        .limit(1024 * 1024)
        .read_to_string()
        .map_err(|error| error.to_string())?;
    judge(&text, running, &this_target(), RELEASE_KEYS)
}

/// The SHA-256 of what `read` gives, while copying it to `out`; `progress` gets the bytes so far.
pub(crate) fn copy_hashing(
    read: &mut dyn Read,
    out: &mut dyn Write,
    progress: &mut dyn FnMut(u64),
) -> std::io::Result<String> {
    let mut hash = Sha256::new();
    let mut buffer = vec![0; 256 * 1024];
    let mut done = 0;
    loop {
        let n = read.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
        out.write_all(&buffer[..n])?;
        done += n as u64;
        progress(done);
    }
    Ok(hash
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

/// Downloads `file` into `dir` and checks it against the signed list; the path of the
/// installer. A download that doesn't match is deleted.
///
/// # Errors
/// Offline, the disk is full, or the download is not the one the release list names.
pub fn download(file: &File, dir: &Path, progress: &mut dyn FnMut(u64)) -> Result<PathBuf, String> {
    if !url_ok(&file.url) {
        return Err(format!("updates need https: {}", file.url));
    }
    let name = file
        .url
        .rsplit('/')
        .next()
        .filter(|name| !name.is_empty() && !name.contains(['\\', ':']) && !name.starts_with('.'))
        .unwrap_or("zcenery-studio-update");
    std::fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    let path = dir.join(name);
    let mut response = crate::online::profile::agent(None)
        .get(&file.url)
        .call()
        .map_err(|error| format!("could not download the update: {error}"))?;
    if !response.status().is_success() {
        return Err(format!("the download answered {}", response.status()));
    }
    let mut out = std::fs::File::create(&path).map_err(|error| error.to_string())?;
    let mut body = response.body_mut().as_reader();
    let hash = copy_hashing(&mut body, &mut out, progress).map_err(|error| error.to_string())?;
    out.sync_all().ok();
    if hash != file.sha256.to_lowercase() {
        std::fs::remove_file(&path).ok();
        return Err("the download is not the one Zcenery released: it was deleted".to_owned());
    }
    Ok(path)
}

/// Hands the checked installer to the computer: Windows runs it, a Mac opens the disk image,
/// Linux opens the package in its software installer.
///
/// # Errors
/// The installer could not be started.
pub fn open_installer(path: &Path) -> Result<(), String> {
    let mut command = if cfg!(target_os = "windows") {
        let mut command = crate::stick::disks::quiet("cmd");
        command.args(["/C", "start", ""]).arg(path);
        command
    } else if cfg!(target_os = "macos") {
        let mut command = std::process::Command::new("open");
        command.arg(path);
        command
    } else {
        let mut command = std::process::Command::new("xdg-open");
        command.arg(path);
        command
    };
    command
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("could not start the installer: {error}"))
}

/// The release key's folder on the owner's computer: `ZCENERY_RELEASE_DIR`, else
/// `.zcenery-release` in the home folder. Never on a stick, never in the repo.
pub(crate) fn release_dir() -> PathBuf {
    std::env::var_os("ZCENERY_RELEASE_DIR").map_or_else(
        || {
            std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map_or_else(|| PathBuf::from("."), PathBuf::from)
                .join(".zcenery-release")
        },
        PathBuf::from,
    )
}

/// The SHA-256 and size of a file.
fn file_hash(path: &Path) -> std::io::Result<(String, u64)> {
    let mut file = std::fs::File::open(path)?;
    let mut size = 0;
    let hash = copy_hashing(&mut file, &mut std::io::sink(), &mut |n| size = n)?;
    Ok((hash, size))
}

/// A signed release list for the installers in `files` (target, path), to be put at
/// `base_url` with the list next to them.
///
/// # Errors
/// An installer can't be read.
pub fn release_list(
    key: &AuthorKey,
    version: &str,
    date: &str,
    notes: &[String],
    base_url: &str,
    files: &[(String, PathBuf)],
) -> Result<Release, String> {
    let mut list = Release {
        version: version.to_owned(),
        date: date.to_owned(),
        notes: notes.to_vec(),
        files: vec![],
        key: String::new(),
        sig: String::new(),
    };
    for (target, path) in files {
        let (sha256, bytes) =
            file_hash(path).map_err(|error| format!("{}: {error}", path.display()))?;
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        list.files.push(File {
            target: target.clone(),
            url: format!("{}/{name}", base_url.trim_end_matches('/')),
            sha256,
            bytes,
        });
    }
    list.sign(key);
    Ok(list)
}

fn ask(question: &str) -> String {
    eprint!("{question} ");
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).ok();
    line.trim().to_owned()
}

/// The release commands, run on the owner's computer (the owner chose to keep the key there):
///
/// - `--release-key "Name"` makes the release key, writes a PIN-sealed backup next to it and
///   prints the public key to put in [`RELEASE_KEYS`].
/// - `--release VERSION BASE_URL NOTES_FILE TARGET=INSTALLER …` writes a signed `studio.json`.
///
/// None when `args` is no release command.
#[must_use]
pub fn release_cli(args: &[String]) -> Option<std::process::ExitCode> {
    let fail = |error: String| {
        eprintln!("zcenery-studio: {error}");
        Some(std::process::ExitCode::FAILURE)
    };
    let dir = release_dir();
    match args {
        [flag, name] if flag == "--release-key" => {
            let key = match keys::make(&dir, name) {
                Ok(key) => key,
                Err(error) => return fail(error),
            };
            let pin = ask("PIN for the backup (6 digits or more):");
            if ask("The PIN again:") != pin {
                return fail(
                    "the PINs differ: delete the key folder and run --release-key again".into(),
                );
            }
            match key.backup(&pin).and_then(|text| {
                let path = dir.join("release-key.zkey");
                std::fs::write(&path, text)
                    .map(|()| path)
                    .map_err(|error| error.to_string())
            }) {
                Ok(path) => {
                    println!("Release key made in {}", dir.display());
                    println!("Backup (sealed with your PIN): {}", path.display());
                    println!("Keep the backup somewhere safe, away from this computer.");
                    println!("Public key, for RELEASE_KEYS in crates/lc-io/src/update.rs:");
                    println!("{}", key.public());
                    Some(std::process::ExitCode::SUCCESS)
                }
                Err(error) => fail(error),
            }
        }
        [flag, version, base_url, notes, files @ ..] if flag == "--release" => {
            let Some(key) = keys::mine(&dir) else {
                return fail(format!(
                    "no release key in {}: run --release-key first",
                    dir.display()
                ));
            };
            let notes: Vec<String> = match std::fs::read_to_string(notes) {
                Ok(text) => text
                    .lines()
                    .map(|line| {
                        line.trim()
                            .trim_start_matches(['-', '*', '•'])
                            .trim()
                            .to_owned()
                    })
                    .filter(|line| !line.is_empty())
                    .collect(),
                Err(error) => return fail(format!("{notes}: {error}")),
            };
            let files: Vec<(String, PathBuf)> = files
                .iter()
                .filter_map(|pair| pair.split_once('='))
                .map(|(target, path)| (target.to_owned(), PathBuf::from(path)))
                .collect();
            if files.is_empty() {
                return fail(
                    "name at least one TARGET=INSTALLER, like linux-x86_64=zcenery.deb".into(),
                );
            }
            let now = lc_model::iso_now();
            let date = now.get(..10).unwrap_or(&now);
            match release_list(&key, version, date, &notes, base_url, &files)
                .and_then(|list| serde_json::to_string_pretty(&list).map_err(|e| e.to_string()))
                .and_then(|text| std::fs::write("studio.json", text).map_err(|e| e.to_string()))
            {
                Ok(()) => {
                    println!("Wrote studio.json, signed by {}", key.name);
                    println!("Upload it next to the installers at {base_url}");
                    Some(std::process::ExitCode::SUCCESS)
                }
                Err(error) => fail(error),
            }
        }
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../tests/online/update.rs"]
mod tests;
