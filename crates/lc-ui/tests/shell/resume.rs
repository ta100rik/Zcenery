use super::*;
use lc_model::Show;

#[test]
fn a_power_cut_comes_back_and_a_clean_quit_does_not() {
    let root = std::env::temp_dir().join(format!("zcenery-resume-{}", std::process::id()));
    std::fs::create_dir_all(&root).ok();
    let mut engine = Engine::new(Show::example());
    engine.song_start(0, 0);
    engine.scene_go(2);
    write(&root, &engine.resume_point()).ok();
    assert!(!root.join("resume.part").exists());

    let mut again = Engine::new(Show::example());
    assert_eq!(bring_back(&root, &mut again), Some(true));
    assert_eq!(again.playing(), Some((0, 0, 2)));

    forget(&root);
    let mut fresh = Engine::new(Show::example());
    assert_eq!(bring_back(&root, &mut fresh), None);
    assert_eq!(fresh.playing(), None);
    std::fs::remove_dir_all(&root).ok();
}
