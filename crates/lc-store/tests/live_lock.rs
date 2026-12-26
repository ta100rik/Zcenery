use super::*;

fn data_folder(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("zcenery-{name}-{}", std::process::id()))
}

#[test]
fn studio_sees_live_while_it_runs_and_not_after() {
    let root = data_folder("live-lock");
    assert!(!is_live_running(&root), "never started here");
    let live = LiveLock::take(&root).unwrap();
    assert!(live.is_some() && is_live_running(&root));
    drop(live);
    assert!(!is_live_running(&root));
    std::fs::remove_dir_all(root).ok();
}

#[test]
fn a_second_live_does_not_get_the_lock() {
    let root = data_folder("live-lock-twice");
    let _first = LiveLock::take(&root).unwrap().unwrap();
    assert!(LiveLock::take(&root).unwrap().is_none());
    std::fs::remove_dir_all(root).ok();
}
