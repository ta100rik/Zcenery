//! Tests: the steps to a finished show in Studio's toolbar.

use super::*;

#[test]
fn the_steps_end_with_the_check_d185() {
    assert_eq!(STEPS.last(), Some(&Step::Check));
}

#[test]
fn a_new_show_starts_at_the_stage_and_the_example_is_done_d185() {
    assert_eq!(Progress::of(&Show::new("New")).next(), Some(Step::Stage));
    assert_eq!(Progress::of(&Show::example()).next(), None);
}

#[test]
fn the_check_waits_for_the_steps_before_it_d185() {
    let new = Show::new("New");
    let has_errors = problems(&new).iter().any(|problem| problem.error);
    assert!(!has_errors, "no errors in an empty show");
    let is_checked = |show| Progress::of(show).is_done(Step::Check);
    assert!(!is_checked(&new), "but the stage is still empty");
    assert!(is_checked(&Show::example()));
}

#[test]
fn a_song_without_scenes_is_the_next_step_d185() {
    let mut show = Show::example();
    show.lineup.artists[0].songs[0].scenes.clear();
    assert_eq!(Progress::of(&show).next(), Some(Step::Scenes));
}

#[test]
fn old_settings_with_a_role_still_load() {
    let settings: crate::shell::store::Settings =
        serde_json::from_str(r#"{"role": "Venue", "lang": "nl"}"#).unwrap();
    assert_eq!(settings.lang, "nl");
}

#[test]
fn the_check_opens_the_problems_in_the_calm_workspace() {
    let data = std::env::temp_dir().join(format!("zcenery-check-{}", std::process::id()));
    let engine = std::sync::Arc::new(std::sync::Mutex::new(Engine::new(Show::example())));
    let mut app = App::new(
        std::sync::Arc::clone(&engine),
        lc_io::Link::default(),
        crate::shell::store::Store::with(lc_store::FileStore::at(data)),
        crate::shell::store::Settings::default(),
        true,
        None,
    );
    assert!(app.calm_on(), "a new Studio is calm");
    for _ in 0..2 {
        app.go_step(&mut lc_io::lock(&engine), Step::Check);
        assert!(app.sui.bottom_open, "and stays open on a second click");
    }
}
