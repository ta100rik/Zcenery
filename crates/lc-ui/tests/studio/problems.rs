use super::*;

#[test]
fn an_overloaded_circuit_is_a_problem_scrum_53() {
    // Koningsdag's back truss on one circuit: 21.7 A on 16 A.
    let mut show = Show::example();
    show.power.circuits.clear();
    let power: Vec<_> = problems(&show)
        .into_iter()
        .filter(|problem| problem.target == Target::Power)
        .collect();
    assert_eq!(power.len(), 1, "{power:?}");
    assert!(power[0].text.contains("Back truss") && power[0].text.contains("trips"));
    assert!(
        !power[0].error,
        "a warning: the plan is every fixture at full"
    );
    // Close to tripping: a 25 A breaker carries it at 87 %.
    show.power.breakers.insert("Back truss".into(), 25.0);
    let close = problems(&show);
    assert!(
        close
            .iter()
            .any(|problem| problem.text.contains("over 80 %"))
    );
    show.power.breakers.insert("Back truss".into(), 32.0);
    assert!(
        problems(&show)
            .iter()
            .all(|problem| problem.target != Target::Power)
    );
}

#[test]
fn the_examples_keep_every_circuit_under_80_percent_scrum_53() {
    for show in Show::examples() {
        let power: Vec<_> = problems(show)
            .into_iter()
            .filter(|problem| problem.target == Target::Power)
            .map(|problem| problem.text)
            .collect();
        assert!(power.is_empty(), "{}: {power:?}", show.name);
    }
}

#[test]
fn an_empty_show_says_where_to_start_d181() {
    let mut show = Show::example();
    show.fixtures.clear();
    show.lineup.artists.clear();
    let list = problems(&show);
    let targets: Vec<_> = list.iter().map(|problem| problem.target).collect();
    assert_eq!(targets, [Target::Scenery, Target::Lineup]);
    assert!(list.iter().all(|problem| !problem.error));
}

#[test]
fn a_dmx_clash_is_an_error_and_named_once_d181() {
    let mut show = Show::example();
    assert!(
        problems(&show).iter().all(|problem| !problem.error),
        "the example has no errors"
    );
    let (first, second) = (show.fixtures[0].clone(), show.fixtures[1].id);
    let moved = show
        .fixtures
        .iter_mut()
        .find(|fixture| fixture.id == second)
        .expect("second fixture");
    moved.universe = first.universe;
    moved.addr = first.addr;
    moved.kind = first.kind;
    let errors: Vec<_> = problems(&show)
        .into_iter()
        .filter(|problem| problem.error)
        .collect();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].text.contains("share DMX channels"));
}

#[test]
fn past_channel_512_is_an_error_d181() {
    let mut show = Show::example();
    show.fixtures[0].addr = 512;
    let footprint = show.footprint(&show.fixtures[0]);
    let errors = problems(&show)
        .into_iter()
        .filter(|problem| problem.error && problem.text.contains("past channel 512"))
        .count();
    assert_eq!(errors, usize::from(footprint > 1));
}

#[test]
fn a_song_without_scenes_points_to_that_song_d181() {
    let mut show = Show::example();
    show.lineup.artists[0].songs[0].scenes.clear();
    assert!(
        problems(&show)
            .iter()
            .any(|problem| problem.target == Target::Song(0, 0))
    );
}
