//! Making a Zcenery USB stick from Studio (D186): find the USB sticks, write the OS image
//! onto one and check it, and keep the shows that were on it.
//!
//! Writing a whole disk needs the system's administrator rights, so Studio starts itself
//! again as `zcenery --write-stick …` with them (pkexec on Linux, the macOS password
//! dialog, Windows' "run as administrator"); that copy does [`write_stick`] and reports its
//! progress in a small file that Studio reads.

use super::disks::{Disk, list, output, quiet, size_text};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Copies `image` onto `device` from its first byte, then reads it back to check every
/// byte. `progress(done, total)`: the bytes written and then checked (twice the image).
///
/// # Errors
/// The image can't be read, the device can't be written, or it reads back different.
pub fn copy_and_check(
    image: &Path,
    device: &Path,
    mut progress: impl FnMut(u64, u64),
) -> std::io::Result<()> {
    const CHUNK: usize = 4 << 20;
    let total = std::fs::metadata(image)?.len();
    let mut from = std::fs::File::open(image)?;
    let mut to = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(device)?;
    let mut buffer = vec![0u8; CHUNK];
    let mut done = 0u64;
    loop {
        let n = read_full(&mut from, &mut buffer)?;
        if n == 0 {
            break;
        }
        // Whole sectors: a disk takes no half one (the image is whole sectors anyway).
        let size = n.div_ceil(512) * 512;
        buffer[n..size].fill(0);
        to.write_all(&buffer[..size])?;
        done += n as u64;
        progress(done, total * 2);
    }
    to.flush()?;
    to.sync_all()?;
    from.seek(SeekFrom::Start(0))?;
    to.seek(SeekFrom::Start(0))?;
    let mut back = vec![0u8; CHUNK];
    let mut checked = 0u64;
    loop {
        let n = read_full(&mut from, &mut buffer)?;
        if n == 0 {
            break;
        }
        let size = n.div_ceil(512) * 512;
        to.read_exact(&mut back[..size])?;
        if back[..n] != buffer[..n] {
            return Err(std::io::Error::other(format!(
                "the stick reads back different at byte {checked}: it may be broken"
            )));
        }
        checked += n as u64;
        progress(total + checked, total * 2);
    }
    Ok(())
}

/// Reads until `buffer` is full or the file ends.
fn read_full(file: &mut std::fs::File, buffer: &mut [u8]) -> std::io::Result<usize> {
    let mut n = 0;
    while n < buffer.len() {
        match file.read(&mut buffer[n..])? {
            0 => break,
            read => n += read,
        }
    }
    Ok(n)
}

/// What unmounts a drive we mounted ourselves.
type Undo = Box<dyn FnOnce()>;

/// The Zcenery drive (the FAT part with the `shows` folder, D79) of `disk`, mounted, and
/// what undoes the mount. Run with administrator rights.
fn zcenery_drive(disk: &Disk) -> Option<(PathBuf, Option<Undo>)> {
    if cfg!(target_os = "macos") {
        output("diskutil", &["mountDisk", &disk.path]);
        let whole = disk.short();
        ["/Volumes/Zcenery", "/Volumes/ZCENERY"]
            .into_iter()
            .find(|volume| {
                Path::new(volume).is_dir()
                    && output("diskutil", &["info", volume]).lines().any(|line| {
                        line.contains("Part of Whole:") && line.trim_end().ends_with(&whole)
                    })
            })
            .map(|volume| (PathBuf::from(volume), None))
    } else if cfg!(windows) {
        let script = format!(
            "Update-HostStorageCache; (Get-Partition -DiskNumber {} | Get-Volume | Where-Object FileSystemLabel -in 'Zcenery','ZCENERY').DriveLetter",
            disk.path
        );
        let letter = output("powershell", &["-NoProfile", "-Command", &script]);
        let letter = letter.trim().chars().next()?;
        Some((PathBuf::from(format!("{letter}:\\")), None))
    } else {
        output("partprobe", &[&disk.path]);
        output("udevadm", &["settle"]);
        let part = output("lsblk", &["-lnpo", "NAME,LABEL", &disk.path])
            .lines()
            .find_map(|line| {
                let (name, label) = line.split_once(' ')?;
                matches!(label.trim(), "Zcenery" | "ZCENERY").then(|| name.to_owned())
            })?;
        let mounted = output("findmnt", &["-no", "TARGET", &part]);
        if let Some(target) = mounted.lines().next().filter(|line| !line.is_empty()) {
            return Some((PathBuf::from(target), None));
        }
        let dir = std::env::temp_dir().join(format!("zcenery-stick-{}", std::process::id()));
        std::fs::create_dir_all(&dir).ok()?;
        let owner = std::env::var("PKEXEC_UID")
            .or_else(|_| std::env::var("SUDO_UID"))
            .map(|uid| format!("uid={uid}"))
            .unwrap_or_default();
        let ok = Command::new("mount")
            .args(["-o", &owner, &part])
            .arg(&dir)
            .status()
            .is_ok_and(|status| status.success());
        if !ok {
            return None;
        }
        let undo = dir.clone();
        Some((
            dir,
            Some(Box::new(move || {
                Command::new("umount").arg(&undo).status().ok();
                std::fs::remove_dir(&undo).ok();
            })),
        ))
    }
}

/// Copies everything in `from` into `to`, folders too.
/// Puts a show's history (`<name>.zhistory`: `log.jsonl` and `shows/`) onto `to`, keeping
/// what `to` already has: the saved shows are named by their hash, and the log gets the
/// lines it lacks.
fn join_history(from: &Path, to: &Path) -> std::io::Result<()> {
    copy_tree(&from.join("shows"), &to.join("shows"), &[])?;
    let log = "log.jsonl";
    let theirs = std::fs::read_to_string(to.join(log)).unwrap_or_default();
    let mut lines: Vec<&str> = theirs.lines().filter(|line| !line.is_empty()).collect();
    let ours = std::fs::read_to_string(from.join(log)).unwrap_or_default();
    for line in ours.lines().filter(|line| !line.is_empty()) {
        if !lines.contains(&line) {
            lines.push(line);
        }
    }
    let mut text = lines.join("\n");
    text.push('\n');
    std::fs::write(to.join(log), text)
}

fn copy_tree(from: &Path, to: &Path, skip: &[&str]) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)?.flatten() {
        let name = entry.file_name();
        let text = name.to_string_lossy();
        // A computer's own hidden folders (.Spotlight-V100, .Trashes) aren't Zcenery's.
        if text.starts_with('.') || skip.contains(&text.as_ref()) {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            copy_tree(&path, &to.join(&name), skip)?;
        } else {
            std::fs::copy(&path, to.join(&name))?;
        }
    }
    Ok(())
}

/// Lets go of every part of the disk, so nothing else writes to it while we do.
fn release(disk: &Disk) {
    if cfg!(target_os = "macos") {
        output("diskutil", &["unmountDisk", &disk.path]);
    } else if cfg!(windows) {
        let script = format!(
            "Clear-Disk -Number {} -RemoveData -RemoveOEM -Confirm:$false -ErrorAction SilentlyContinue",
            disk.path
        );
        output("powershell", &["-NoProfile", "-Command", &script]);
    } else {
        for part in output("lsblk", &["-lnpo", "NAME", &disk.path]).lines() {
            output("umount", &[part.trim()]);
        }
    }
}

/// The device file to write: `/dev/sdb`, `/dev/rdisk4` (the fast one on a Mac),
/// `\\.\PhysicalDrive2`.
#[must_use]
pub fn device_file(disk: &Disk) -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(format!(r"\\.\PhysicalDrive{}", disk.path))
    } else if cfg!(target_os = "macos") {
        PathBuf::from(disk.path.replace("/dev/disk", "/dev/rdisk"))
    } else {
        PathBuf::from(&disk.path)
    }
}

/// What to do: the image, the stick, where the old shows go, the show to put on it.
#[derive(Clone, Debug)]
pub struct Job {
    pub image: PathBuf,
    pub disk: Disk,
    /// Where the shows that are on the stick now are kept first.
    pub backup: PathBuf,
    /// Show files to put in the new stick's `shows` folder.
    pub shows: Vec<PathBuf>,
    /// Progress for Studio: "done total", then "ok" or "error: …".
    pub progress: PathBuf,
}

impl Job {
    /// The arguments of `zcenery --write-stick`.
    #[must_use]
    pub fn args(&self) -> Vec<String> {
        let mut args = vec![
            "--write-stick".to_owned(),
            self.image.display().to_string(),
            self.disk.path.clone(),
            self.disk.bytes.to_string(),
            self.backup.display().to_string(),
            self.progress.display().to_string(),
        ];
        args.extend(self.shows.iter().map(|show| show.display().to_string()));
        args
    }

    /// The job from `zcenery --write-stick …`'s arguments (after `--write-stick`).
    #[must_use]
    pub fn from_args(args: &[String]) -> Option<Self> {
        let [image, path, bytes, backup, progress, shows @ ..] = args else {
            return None;
        };
        Some(Self {
            image: image.into(),
            disk: Disk {
                path: path.clone(),
                name: String::new(),
                bytes: bytes.parse().ok()?,
            },
            backup: backup.into(),
            shows: shows.iter().map(PathBuf::from).collect(),
            progress: progress.into(),
        })
    }
}

/// Makes the stick (with administrator rights): keeps its shows, writes and checks the
/// image, puts the shows back and the new ones in. Its progress goes to `job.progress`.
///
/// # Errors
/// What went wrong, in words.
pub fn write_stick(job: &Job) -> Result<String, String> {
    let say = |text: &str| {
        std::fs::write(&job.progress, text).ok();
    };
    // Only a USB stick that is still the same one we were shown.
    let now = list();
    if !now
        .iter()
        .any(|disk| disk.path == job.disk.path && disk.bytes == job.disk.bytes)
    {
        return Err("That USB stick is gone or changed: nothing written".into());
    }
    let image_bytes = std::fs::metadata(&job.image)
        .map_err(|err| format!("The image can't be read: {err}"))?
        .len();
    if image_bytes > job.disk.bytes {
        return Err(format!(
            "The image ({}) doesn't fit on this stick ({})",
            size_text(image_bytes),
            size_text(job.disk.bytes)
        ));
    }
    let mut note = String::new();
    // 1. The shows and logs on the stick now are kept on the computer.
    if let Some((drive, undo)) = zcenery_drive(&job.disk) {
        if copy_tree(&drive, &job.backup, &[]).is_ok() {
            note = format!("The stick's old shows are kept in {}", job.backup.display());
        }
        if let Some(undo) = undo {
            undo();
        }
    }
    // 2. Write and check.
    release(&job.disk);
    copy_and_check(&job.image, &device_file(&job.disk), |done, total| {
        say(&format!("{done} {total}"));
    })
    .map_err(|err| format!("Writing the stick failed: {err}"))?;
    // 3. The kept shows (not the old logs) and the new show onto the new Zcenery drive.
    if let Some((drive, undo)) = zcenery_drive(&job.disk) {
        if job.backup.is_dir() {
            copy_tree(&job.backup, &drive, &["logs"]).ok();
        }
        let shows = drive.join("shows");
        std::fs::create_dir_all(&shows).ok();
        for show in &job.shows {
            if let Some(name) = show.file_name() {
                if show.is_dir() {
                    // A show's history (D175): the stick may hold commits made on the
                    // console since, so the logs are joined, never replaced.
                    join_history(show, &shows.join(name)).ok();
                } else {
                    std::fs::copy(show, shows.join(name)).ok();
                }
            }
        }
        if let Some(undo) = undo {
            undo();
        }
    } else if !job.shows.is_empty() {
        note.push_str(
            " · The stick's Zcenery drive didn't appear: copy the show into its shows folder",
        );
    }
    // A Linux backup made as administrator goes back to the person.
    if let Ok(uid) = std::env::var("PKEXEC_UID") {
        Command::new("chown")
            .args(["-R", &format!("{uid}:{uid}")])
            .arg(&job.backup)
            .status()
            .ok();
    }
    if cfg!(target_os = "macos") {
        output("diskutil", &["eject", &job.disk.path]);
    }
    Ok(note.trim_start_matches(" · ").to_owned())
}

/// The command that runs `exe` with `args` as administrator, asking the system's own way.
#[must_use]
pub fn elevated(exe: &Path, args: &[String]) -> Command {
    let quote = |text: &str| format!("'{}'", text.replace('\'', r"'\''"));
    if cfg!(target_os = "macos") {
        let line = std::iter::once(exe.display().to_string())
            .chain(args.iter().cloned())
            .map(|word| quote(&word))
            .collect::<Vec<_>>()
            .join(" ");
        let script = format!(
            "do shell script \"{}\" with administrator privileges",
            line.replace('\\', "\\\\").replace('"', "\\\"")
        );
        let mut command = Command::new("osascript");
        command.args(["-e", &script]);
        command
    } else if cfg!(windows) {
        let list = args
            .iter()
            .map(|arg| format!("'\"{}\"'", arg.replace('\'', "''")))
            .collect::<Vec<_>>()
            .join(",");
        let script = format!(
            "Start-Process -FilePath '{}' -ArgumentList {list} -Verb RunAs -Wait -WindowStyle Hidden",
            exe.display().to_string().replace('\'', "''")
        );
        let mut command = quiet("powershell");
        command.args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &script,
        ]);
        command
    } else {
        let mut command = Command::new("pkexec");
        command.arg(exe).args(args);
        command
    }
}

#[cfg(test)]
#[path = "../../tests/stick/stick_maker.rs"]
mod tests;
