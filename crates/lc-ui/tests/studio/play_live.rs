use super::*;
use lc_store::live_lock::LiveLock;

/// Looks again without waiting a second.
fn look(watch: &mut LiveWatch, root: &std::path::Path) -> bool {
    watch.looked = None;
    watch.look(root)
}

#[test]
fn studio_waits_from_the_moment_live_runs_until_it_closes() {
    let root = std::env::temp_dir().join(format!("zcenery-watch-{}", std::process::id()));
    let mut watch = LiveWatch::default();
    assert!(!look(&mut watch, &root) && !watch.is_running());
    let live = LiveLock::take(&root).unwrap();
    assert!(look(&mut watch, &root) && watch.is_running());
    assert!(!look(&mut watch, &root), "nothing new");
    drop(live);
    assert!(look(&mut watch, &root) && !watch.is_running());
    std::fs::remove_dir_all(root).ok();
}

#[test]
fn nothing_goes_out_while_live_has_the_lights() {
    let outputs = silence();
    assert!(!outputs.artnet && !outputs.sacn && outputs.usb.is_empty());
}
