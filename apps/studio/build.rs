//! Puts the Zcenery logo into the Windows program itself (Zyad, 21 Dec: Studio on Windows
//! had no icon). Windows shows a program's own icon in Explorer, on the taskbar, in the Start
//! menu and on desktop shortcuts; the window icon set in the app (shell/app.rs `icon()`) is
//! not enough for those. On Linux and macOS this does nothing.
//! winresource uses the Windows SDK's resource compiler.

fn main() {
    println!("cargo:rerun-if-changed=icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("icon.ico")
        .set("ProductName", "Zcenery Studio")
        .set("FileDescription", "Zcenery Studio");
    if let Err(err) = res.compile() {
        // A missing icon must never stop a build: say so and carry on without it.
        println!("cargo:warning=No Windows icon in the program: {err}");
    }
}
