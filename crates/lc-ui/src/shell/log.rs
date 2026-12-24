//! The app's lines in the one log (D63): stderr goes to the system journal (tag "zcenery"),
//! which `zcenery-log` keeps on the USB stick as `logs/log.txt`. Crashes print there too.

/// Adds one line to the log.
pub fn line(text: &str) {
    eprintln!("zcenery: {text}");
}

/// Also keeps a crash in `logs/crash.txt` in the data folder, written to disk at once: the
/// system log on the stick can lose its last seconds when the power goes off right after.
pub fn on_crash(root: &std::path::Path) {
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
        if let Ok(mut file) = std::fs::File::create(dir.join("crash.txt")) {
            std::io::Write::write_all(&mut file, text.as_bytes()).ok();
            file.sync_all().ok();
        }
        prev(info);
    }));
}

#[cfg(test)]
#[path = "../../tests/shell/log.rs"]
mod tests;
