//! Puts the Zcenery logo and the name "Zcenery Live" into the Windows program itself, as
//! apps/studio/build.rs does for Studio. On Linux and macOS this does nothing.

fn main() {
    println!("cargo:rerun-if-changed=../studio/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../studio/icon.ico")
        .set("ProductName", "Zcenery Live")
        .set("FileDescription", "Zcenery Live");
    if let Err(err) = res.compile() {
        // A missing icon must never stop a build: say so and carry on without it.
        println!("cargo:warning=No Windows icon in the program: {err}");
    }
}
