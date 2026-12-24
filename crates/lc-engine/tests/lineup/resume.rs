use super::*;
use lc_model::Show;

#[test]
fn the_console_comes_back_where_the_show_was() {
    let mut engine = Engine::new(crate::generic_example());
    engine.song_start(0, 1);
    engine.scene_go(1);
    engine.scene_fader(0, 0.4);
    engine.scene_fader(1, 0.7);
    engine.set_grand_master(0.6);
    let point = engine.resume_point();
    let text = serde_json::to_string(&point).unwrap_or_default();

    // The power goes; the console starts again with the same show.
    let mut again = Engine::new(crate::generic_example());
    let point: Resume = serde_json::from_str(&text).unwrap_or_default();
    assert!(again.resume(&point).is_some());
    assert_eq!(again.playing(), Some((0, 1, 1)));
    assert!((again.scene_level(0) - 0.4).abs() < 1e-9);
    assert!(
        (again.scene_level(1) - 0.7).abs() < 1e-9,
        "the playing scene's own level"
    );
    assert!((again.output.grand_master - 0.6).abs() < 1e-9);
    assert_eq!(again.resume_point(), engine.resume_point());

    // Another show: nothing to bring back.
    let mut other = Engine::new(Show::new("Other"));
    assert!(other.resume(&point).is_none());
}
