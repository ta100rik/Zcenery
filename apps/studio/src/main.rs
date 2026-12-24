//! `zcenery-studio`: Zcenery Studio, the desktop program for preparing a show (D175, D181).
//! The console itself is `apps/console`.

// No extra console window next to Studio on Windows (release builds; debug keeps the log window).
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() -> std::process::ExitCode {
    // Studio's own copy that writes a USB stick as administrator (D186).
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--write-stick") {
        return lc_ui::write_stick_cli(&args[2..]);
    }
    // The release key and signed release list, on the owner's computer (SCRUM-26).
    if let Some(code) = lc_io::update::release_cli(&args[1..]) {
        return code;
    }
    match lc_ui::run(lc_ui::Program::Studio) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("zcenery-studio: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}
