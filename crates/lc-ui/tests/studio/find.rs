use super::*;

#[test]
fn finds_songs_scenes_and_actions_d189() {
    let show = Show::example();
    let song = &show.lineup.artists[0].songs[0].name;
    let hits = search(&show, &song.to_lowercase(), 50);
    assert!(
        hits.iter()
            .any(|hit| hit.jump == Jump::Go(Target::Song(0, 0)))
    );
    let layout = search(&show, "side by side", 5);
    assert_eq!(layout[0].jump, Jump::Layout(Layout::SideBySide));
    assert!(search(&show, "   ", 5).is_empty());
    assert!(search(&show, "zzzz-nothing", 5).is_empty());
}

#[test]
fn what_starts_with_it_comes_first_d189() {
    let show = Show::example();
    let hits = search(&show, "sc", 50);
    let first_later = hits
        .iter()
        .position(|hit| !hit.label.to_lowercase().starts_with("sc"));
    let last_first = hits
        .iter()
        .rposition(|hit| hit.label.to_lowercase().starts_with("sc"));
    if let (Some(later), Some(first)) = (first_later, last_first) {
        assert!(first < later, "{hits:?}");
    }
    assert!(search(&show, "sc", 3).len() <= 3);
}

#[test]
fn finds_a_fixture_by_name_d189() {
    let show = Show::example();
    let name = show.fixtures[0].name.clone();
    let hits = search(&show, &name, 50);
    assert!(
        hits.iter()
            .any(|hit| hit.jump == Jump::Go(Target::Fixture(show.fixtures[0].id)))
    );
}
