use super::*;

#[test]
fn every_role_ends_with_the_check_d185() {
    for (role, _, _) in ROLES {
        assert_eq!(steps(role).last(), Some(&Step::Check), "{role:?}");
    }
    assert!(
        !steps(Role::Dj).contains(&Step::Patch),
        "a DJ doesn't patch"
    );
    assert!(
        !steps(Role::Venue).contains(&Step::Scenes),
        "a venue makes no scenes"
    );
}

#[test]
fn a_new_show_starts_at_the_stage_and_the_example_is_done_d185() {
    let new = Show::new("New");
    for (role, _, _) in ROLES {
        assert_eq!(next_step(role, &new), Some(Step::Stage), "{role:?}");
        assert_eq!(next_step(role, &Show::example()), None, "{role:?}");
    }
}

#[test]
fn the_check_waits_for_the_steps_before_it_d185() {
    let new = Show::new("New");
    assert!(Step::Check.done(&new), "no errors in an empty show");
    assert!(
        !done_for(Role::Dj, Step::Check, &new),
        "but the stage is still empty"
    );
    assert!(done_for(Role::Dj, Step::Check, &Show::example()));
}

#[test]
fn a_song_without_scenes_is_the_next_step_d185() {
    let mut show = Show::example();
    show.lineup.artists[0].songs[0].scenes.clear();
    assert_eq!(next_step(Role::Dj, &show), Some(Step::Scenes));
    assert_eq!(next_step(Role::Venue, &show), None, "not a venue's step");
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
    );
    assert!(app.calm_on(), "a new Studio is calm");
    for _ in 0..2 {
        app.go_step(&mut lc_io::lock(&engine), Step::Check);
        assert!(app.sui.bottom_open, "and stays open on a second click");
    }
}
