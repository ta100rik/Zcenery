//! Zcenery Live, the console software on the stick: Studio downloads the newest image itself
//! when it writes a stick (the owner chose this, 20 Dec 2026), from the public releases'
//! latest download, and checks it against that release's `SHA256SUMS`. A checked image is
//! kept, so the next stick needs no download until a newer one is out.
//!
//! Two kinds (Zyad, 21 Dec 2026: Studio is the only way to set up Zcenery Live): the ISO
//! for a computer's USB stick, and the Raspberry Pi 5 image for an SD card. The Pi image is
//! released gzipped and unpacked once it is checked.

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::online::update::{copy_hashing, url_ok};

/// The newest release's files.
pub const LATEST: &str = "https://github.com/ta100rik/zcenery-releases/releases/latest/download";

/// The computer image's name in every release.
pub const IMAGE: &str = "zcenery-live-amd64.iso";

/// What Zcenery Live runs on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    /// A computer that starts from the USB stick.
    #[default]
    Pc,
    /// A Raspberry Pi 5 that starts from the SD card.
    Pi5,
}

impl Kind {
    /// The file in the release.
    #[must_use]
    pub fn asset(self) -> &'static str {
        match self {
            Self::Pc => IMAGE,
            Self::Pi5 => "zcenery-live-pi5-arm64.img.gz",
        }
    }

    /// The image that is written, once downloaded (and unpacked).
    #[must_use]
    pub fn image(self) -> &'static str {
        match self {
            Self::Pc => IMAGE,
            Self::Pi5 => "zcenery-live-pi5-arm64.img",
        }
    }
}

/// Where the downloads come from: `ZCENERY_LIVE` (a test server), else [`LATEST`].
fn base() -> String {
    std::env::var("ZCENERY_LIVE").unwrap_or_else(|_| LATEST.to_owned())
}

/// The SHA-256 that `SHA256SUMS` gives for `name` (lines of "hash  name", or "hash *name").
#[must_use]
pub fn sum_for(sums: &str, name: &str) -> Option<String> {
    sums.lines().find_map(|line| {
        let (hash, file) = line.trim().split_once(char::is_whitespace)?;
        let file = file.trim().trim_start_matches('*');
        (file == name && hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()))
            .then(|| hash.to_lowercase())
    })
}

/// The checked image in `dir` if it is the one with this SHA-256 (its hash is kept next to
/// it, written only after the download was checked).
#[must_use]
pub fn cached(dir: &Path, kind: Kind, sha256: &str) -> Option<PathBuf> {
    let path = dir.join(kind.image());
    let kept = std::fs::read_to_string(dir.join(format!("{}.sha256", kind.image()))).ok()?;
    (kept.trim() == sha256 && path.is_file()).then_some(path)
}

/// The newest image's SHA-256, from the latest release's `SHA256SUMS`.
///
/// # Errors
/// Offline, or the release has no image.
pub fn newest_sum(kind: Kind) -> Result<String, String> {
    let url = format!("{}/SHA256SUMS", base().trim_end_matches('/'));
    if !url_ok(&url) {
        return Err(format!("downloads need https: {url}"));
    }
    let mut response = crate::online::profile::agent(Some(Duration::from_secs(20)))
        .get(&url)
        .call()
        .map_err(|error| format!("could not reach the downloads: {error}"))?;
    if !response.status().is_success() {
        return Err(format!("the downloads answered {}", response.status()));
    }
    let text = response
        .body_mut()
        .with_config()
        .limit(64 * 1024)
        .read_to_string()
        .map_err(|error| error.to_string())?;
    sum_for(&text, kind.asset()).ok_or_else(|| match kind {
        Kind::Pc => "the newest release has no Zcenery Live image".to_owned(),
        Kind::Pi5 => "the newest release has no Raspberry Pi image yet".to_owned(),
    })
}

/// Gets the newest image into `dir` (or keeps the one there when it is already the newest)
/// and checks it. `progress` gets the bytes so far and the size (0 while unknown).
///
/// # Errors
/// Offline, the disk is full, or the download is not the one in `SHA256SUMS` (then it is
/// deleted).
pub fn fetch(
    dir: &Path,
    kind: Kind,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<PathBuf, String> {
    let sha256 = newest_sum(kind)?;
    if let Some(path) = cached(dir, kind, &sha256) {
        return Ok(path);
    }
    let url = format!("{}/{}", base().trim_end_matches('/'), kind.asset());
    let mut response = crate::online::profile::agent(None)
        .get(&url)
        .call()
        .map_err(|error| format!("could not download Zcenery Live: {error}"))?;
    if !response.status().is_success() {
        return Err(format!("the download answered {}", response.status()));
    }
    let total = response
        .headers()
        .get("content-length")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    std::fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    let part = dir.join(format!("{}.part", kind.asset()));
    let mut out = std::fs::File::create(&part).map_err(|error| error.to_string())?;
    let mut body = response.body_mut().with_config().limit(u64::MAX).reader();
    let hash = copy_hashing(&mut body, &mut out, &mut |done| progress(done, total))
        .map_err(|error| error.to_string());
    out.sync_all().ok();
    drop(out);
    let hash = hash.inspect_err(|_| {
        std::fs::remove_file(&part).ok();
    })?;
    if hash != sha256 {
        std::fs::remove_file(&part).ok();
        return Err("the download is not the one Zcenery released: it was deleted".to_owned());
    }
    let path = dir.join(kind.image());
    if kind.asset() == kind.image() {
        std::fs::rename(&part, &path).map_err(|error| error.to_string())?;
    } else {
        // Checked, so now unpacked; the packed file goes.
        let unpacked = unpack(&part, &path);
        std::fs::remove_file(&part).ok();
        unpacked?;
    }
    std::fs::write(dir.join(format!("{}.sha256", kind.image())), &sha256)
        .map_err(|error| error.to_string())?;
    Ok(path)
}

/// Unpacks the gzipped `packed` into `path` (through a `.part` file, so a half one is
/// never taken for the image).
fn unpack(packed: &Path, path: &Path) -> Result<(), String> {
    let part = path.with_extension("img.part");
    let file = std::fs::File::open(packed).map_err(|error| error.to_string())?;
    let mut read = flate2::read::GzDecoder::new(std::io::BufReader::new(file));
    let result = std::fs::File::create(&part).and_then(|mut out| {
        std::io::copy(&mut read, &mut out)?;
        out.sync_all()
    });
    if let Err(error) = result {
        std::fs::remove_file(&part).ok();
        return Err(format!("the Raspberry Pi image can't be unpacked: {error}"));
    }
    std::fs::rename(&part, path).map_err(|error| error.to_string())
}

#[cfg(test)]
#[path = "../../tests/online/live.rs"]
mod tests;
