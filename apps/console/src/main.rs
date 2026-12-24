//! The `zcenery` program the console boots into (Zcenery Studio is `apps/studio`).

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
