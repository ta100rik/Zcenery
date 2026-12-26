//! `zcenery`: Zcenery Live. The console boots into it, and on Windows it is a program of its
//! own that comes with Zcenery Studio (`apps/studio`).

// No extra console window next to Live on Windows (release builds; debug keeps the log window).
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() -> std::process::ExitCode {
    // Makes a signed update for USB sticks, on the owner's computer (`make update`, D208).
    let args: Vec<String> = std::env::args().collect();
    if let Some(code) = lc_io::console_update::cli(&args[1..]) {
        return code;
    }
    match lc_ui::run(lc_ui::Program::Console) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("zcenery: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}
