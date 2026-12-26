//! The app's lines in the one log (D63): stderr goes to the system journal (tag "zcenery"),
//! which `zcenery-log` keeps on the USB stick as `logs/log.txt`. Crashes print there too.
//! Windows has no such journal, so on a desktop the app keeps the lines itself.

use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::sync::OnceLock;

use super::run::Program;

static KEPT: OnceLock<File> = OnceLock::new();

/// Adds one line to the log.
pub fn line(text: &str) {
    eprintln!("zcenery: {text}");
    if let Some(mut file) = KEPT.get() {
        writeln!(file, "{} {text}", lc_model::iso_now()).ok();
    }
}

/// Also writes the lines of this start to `logs/live-log.txt` or `logs/studio-log.txt` in
/// the data folder.
pub fn keep(root: &Path, program: Program) {
    let dir = root.join("logs");
    let name = match program {
        Program::Console => "live-log.txt",
        Program::Studio => "studio-log.txt",
    };
    std::fs::create_dir_all(&dir).ok();
    if let Ok(file) = File::create(dir.join(name)) {
        KEPT.set(file).ok();
    }
}

/// Also keeps a crash in `logs/crash.txt` in the data folder, written to disk at once: the
/// system log on the stick can lose its last seconds when the power goes off right after.
pub fn on_crash(root: &Path) {
    let dir = root.join("logs");
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let text = format!(
            "{} crashed: {info}\n{}\n",
            crate::version(),
            std::backtrace::Backtrace::force_capture()
        );
        line(&text);
        std::fs::create_dir_all(&dir).ok();
        if let Ok(mut file) = File::create(dir.join("crash.txt")) {
            file.write_all(text.as_bytes()).ok();
            file.sync_all().ok();
        }
        prev(info);
    }));
}

#[cfg(test)]
#[path = "../../tests/shell/log.rs"]
mod tests;
