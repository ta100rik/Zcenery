use super::*;
use lc_model::{Show, Song};

#[test]
fn energy_follows_the_bpm() {
    assert_eq!(Energy::of_bpm(90.0), Energy::Calm);
    assert_eq!(Energy::of_bpm(120.0), Energy::Medium);
    assert_eq!(Energy::of_bpm(128.0), Energy::High);
}

#[test]
fn a_starter_scene_lights_every_group_once_d215() {
    let engine = Engine::new(crate::generic_example());
    let scene = engine.suggest_scene(0, 0, Energy::High).unwrap();
    assert_eq!(scene.trig, Trigger::Go);
    assert!(!scene.group_values.is_empty());
    // No fixture is in two groups of the scene.
    let mut seen = Vec::new();
    for name in scene.group_values.keys() {
        for id in engine.group_fixture_ids(name, engine.artist(0)) {
            assert!(!seen.contains(&id), "{id} twice");
            seen.push(id);
        }
    }
    // Lasers stay off.
    let polderpop = Engine::new(Show::examples()[1].clone());
    let scene = polderpop.suggest_scene(0, 1, Energy::Medium).unwrap();
    assert!(
        scene
            .group_values
            .keys()
            .all(|name| !name.to_lowercase().contains("laser")),
        "{:?}",
        scene.group_values.keys()
    );
    let scene = engine.suggest_scene(0, 0, Energy::High).unwrap();
    // Movers move and sweep at high energy; the front light stays warm.
    assert!(
        scene
            .group_values
            .values()
            .any(|look| look.tilt == Some(45.0))
    );
    assert_eq!(scene.fx.len(), 1);
    let calm = engine.suggest_scene(0, 0, Energy::Calm).unwrap();
    assert!(calm.fx.is_empty());
    assert!(
        calm.group_values
            .values()
            .all(|look| look.dim <= Some(55.0))
    );
}

#[test]
fn songs_without_scenes_get_one_and_undo_takes_them_back_d215() {
    let mut engine = Engine::new(crate::generic_example());
    engine.show.lineup.artists[0].songs.push(Song::new("Empty"));
    let before = engine.show.lineup.clone();
    assert_eq!(engine.suggest_missing(), 1);
    let last = engine.show.lineup.artists[0].songs.last().unwrap();
    assert_eq!(last.scenes.len(), 1);
    engine.undo();
    assert_eq!(engine.show.lineup, before);
    let n = engine.show.lineup.artists[0].songs.len() - 1;
    assert_eq!(engine.add_suggested(0, n, Energy::Calm), Some(0));
}
