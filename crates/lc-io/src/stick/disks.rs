//! The USB sticks and SD cards plugged into this computer, as Linux, macOS and Windows list them.

use std::process::Command;

/// A USB stick (or other removable disk) that can be written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Disk {
    /// What to write to: `/dev/sdb`, `/dev/disk4`, or the disk number on Windows.
    pub path: String,
    /// What the person sees: the maker's name and the size.
    pub name: String,
    pub bytes: u64,
}

impl Disk {
    /// "SanDisk Ultra · 32.0 GB".
    #[must_use]
    pub fn label(&self) -> String {
        format!("{} · {}", self.name, size_text(self.bytes))
    }

    /// The short name of the disk, typed to confirm: `sdb`, `disk4`, `PhysicalDrive2`.
    #[must_use]
    pub fn short(&self) -> String {
        if cfg!(windows) || self.path.chars().all(|c| c.is_ascii_digit()) {
            format!("PhysicalDrive{}", self.path)
        } else {
            self.path
                .rsplit('/')
                .next()
                .unwrap_or(&self.path)
                .to_owned()
        }
    }
}

/// 32 000 000 000 bytes as "32.0 GB".
#[must_use]
pub fn size_text(bytes: u64) -> String {
    #[expect(clippy::cast_precision_loss, reason = "a size on screen")]
    let gb = bytes as f64 / 1e9;
    if gb >= 1.0 {
        format!("{gb:.1} GB")
    } else {
        format!("{:.0} MB", gb * 1000.0)
    }
}

/// The disks of `lsblk -J -b -d -o PATH,SIZE,MODEL,TRAN,RM,TYPE` that are USB or removable,
/// or an SD card in the computer's own card slot (`sd_card(path)`, for a Raspberry Pi's
/// card), never the one the computer runs from (`root`).
#[must_use]
pub fn parse_lsblk(json: &str, root: Option<&str>, sd_card: &dyn Fn(&str) -> bool) -> Vec<Disk> {
    let value: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    let text = |device: &serde_json::Value, key: &str| match &device[key] {
        serde_json::Value::String(text) => text.trim().to_owned(),
        serde_json::Value::Number(number) => number.to_string(),
        serde_json::Value::Bool(yes) => if *yes { "1" } else { "0" }.to_owned(),
        _ => String::new(),
    };
    value["blockdevices"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|device| text(device, "type") == "disk")
        .filter(|device| {
            text(device, "tran") == "usb"
                || text(device, "rm") == "1"
                || sd_card(&text(device, "path"))
        })
        .filter(|device| Some(text(device, "path").as_str()) != root)
        .filter_map(|device| {
            let bytes = text(device, "size")
                .parse()
                .ok()
                .filter(|bytes| *bytes > 0)?;
            let model = text(device, "model");
            let path = text(device, "path");
            Some(Disk {
                name: if model.is_empty() && sd_card(&path) {
                    "SD card".into()
                } else if model.is_empty() {
                    "USB stick".into()
                } else {
                    model
                },
                path,
                bytes,
            })
        })
        .collect()
}

/// An SD card in a Linux computer's own card slot: an `mmcblk` disk whose card says "SD"
/// (never built-in eMMC storage).
fn linux_sd_card(path: &str) -> bool {
    path.strip_prefix("/dev/")
        .filter(|name| name.starts_with("mmcblk"))
        .and_then(|name| std::fs::read_to_string(format!("/sys/block/{name}/device/type")).ok())
        .is_some_and(|kind| kind.trim() == "SD")
}

/// The disks in the text of `diskutil list external physical` (macOS): each one's
/// `/dev/diskN` and its size from the line of the whole disk (`0:`).
#[must_use]
pub fn parse_diskutil(text: &str) -> Vec<Disk> {
    let mut out: Vec<Disk> = vec![];
    for line in text.lines() {
        if let Some(path) = line
            .split_whitespace()
            .next()
            .filter(|word| word.starts_with("/dev/disk"))
        {
            out.push(Disk {
                path: path.to_owned(),
                name: "USB stick".into(),
                bytes: 0,
            });
        } else if line.trim_start().starts_with("0:")
            && let Some(disk) = out.last_mut()
            && let Some(star) = line.find('*')
        {
            let mut words = line[star + 1..].split_whitespace();
            let number: f64 = words
                .next()
                .and_then(|word| word.parse().ok())
                .unwrap_or(0.0);
            let unit = match words.next() {
                Some("TB") => 1e12,
                Some("GB") => 1e9,
                Some("MB") => 1e6,
                _ => 0.0,
            };
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a disk size"
            )]
            {
                disk.bytes = (number * unit) as u64;
            }
        }
    }
    out.retain(|disk| disk.bytes > 0);
    out
}

/// The disks in PowerShell's `Get-Disk` (USB, SD and MMC, never the boot or system disk) `| Select-Object
/// Number,FriendlyName,Size | ConvertTo-Json` (one disk is an object, more an array).
#[must_use]
pub fn parse_windows(json: &str) -> Vec<Disk> {
    let value: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    let list = match value {
        serde_json::Value::Array(list) => list,
        serde_json::Value::Object(_) => vec![value],
        _ => vec![],
    };
    list.iter()
        .filter_map(|disk| {
            Some(Disk {
                path: disk["Number"].as_u64()?.to_string(),
                name: disk["FriendlyName"]
                    .as_str()
                    .unwrap_or("USB stick")
                    .trim()
                    .to_owned(),
                bytes: disk["Size"].as_u64().filter(|bytes| *bytes > 0)?,
            })
        })
        .collect()
}

/// A command that opens no console window on Windows (Zyad, 21 Dec: writing a stick opened
/// a PowerShell window; it all happens in Studio's own window now). Elsewhere as it is.
#[must_use]
pub fn quiet(program: &str) -> Command {
    #[allow(unused_mut)]
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        /// `CREATE_NO_WINDOW`: a console program gets no window.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

pub(crate) fn output(program: &str, args: &[&str]) -> String {
    quiet(program)
        .args(args)
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).into_owned())
        .unwrap_or_default()
}

/// The USB sticks plugged in now.
#[must_use]
pub fn list() -> Vec<Disk> {
    if cfg!(target_os = "macos") {
        parse_diskutil(&output("diskutil", &["list", "external", "physical"]))
    } else if cfg!(windows) {
        parse_windows(&output(
            "powershell",
            &[
                "-NoProfile",
                "-Command",
                "Get-Disk | Where-Object { $_.BusType -in 'USB','SD','MMC' -and -not $_.IsBoot -and -not $_.IsSystem } | Select-Object Number,FriendlyName,Size | ConvertTo-Json",
            ],
        ))
    } else {
        let root_source = output("findmnt", &["-no", "SOURCE", "/"]);
        let root = output("lsblk", &["-no", "PKNAME", root_source.trim()]);
        let root = root.trim();
        let root = (!root.is_empty()).then(|| format!("/dev/{root}"));
        parse_lsblk(
            &output(
                "lsblk",
                &["-J", "-b", "-d", "-o", "PATH,SIZE,MODEL,TRAN,RM,TYPE"],
            ),
            root.as_deref(),
            &linux_sd_card,
        )
    }
}

#[cfg(test)]
#[path = "../../tests/stick/disks.rs"]
mod tests;
