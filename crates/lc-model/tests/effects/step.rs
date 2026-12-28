use super::*;
use crate::effect_library;

fn from_the_library(name: &str) -> Effect {
    let found = effect_library().into_iter().find(|(n, _)| *n == name);
    found.expect("in the library").1
}

fn dims(effect: &Effect) -> Vec<f64> {
    effect
        .steps
        .iter()
        .filter_map(|step| step.look.dim)
        .collect()
}

#[test]
fn a_wave_and_a_chase_open_as_steps() {
    let wave = from_the_library("Wave").in_steps(6).unwrap();
    assert_eq!(dims(&wave), [100.0, 0.0]);
    assert!((wave.fade - 1.0).abs() < 1e-9);
    assert!((wave.beats_per_cycle() - 4.0).abs() < 1e-9, "as fast");
    let chase = Effect::shaped(Attribute::Dim, Shape::Chase, 1.0, 100.0);
    let chase = chase.in_steps(6).unwrap();
    let lengths: Vec<f64> = chase.steps.iter().map(|step| step.length).collect();
    assert_eq!(lengths, [1.0, 5.0], "one of six at a time");
}

#[test]
fn a_circle_opens_as_four_points_and_random_does_not_open() {
    let circle = from_the_library("Circle").in_steps(6).unwrap();
    assert_eq!(circle.attributes(), [Attribute::Pan, Attribute::Tilt]);
    assert_eq!(circle.steps.len(), 4);
    assert!(from_the_library("Twinkle").in_steps(6).is_none());
}

#[test]
fn every_library_effect_with_steps_changes_something() {
    for (name, effect) in effect_library() {
        let Some(steps) = effect.in_steps(6) else {
            continue;
        };
        let first = steps.steps[0].look;
        assert!(steps.steps.iter().any(|step| step.look != first), "{name}");
    }
}

#[test]
fn it_goes_from_step_to_step_and_round_again() {
    let mut effect = from_the_library("Wave").in_steps(6).unwrap();
    effect.fade = 0.5;
    let at = |phase: f64| effect.between(phase).unwrap();
    assert_eq!((at(0.0).from, at(0.0).to), (1, 0));
    assert!((at(0.125).done - 0.5).abs() < 1e-9, "half of the fade");
    assert!((at(0.4).done - 1.0).abs() < 1e-9, "then it holds");
    assert_eq!((at(0.6).from, at(0.6).to), (0, 1));
}

#[test]
fn steps_come_and_go_without_changing_the_time_of_the_others() {
    let mut effect = from_the_library("Wave").in_steps(6).unwrap();
    effect.copy_step(0);
    assert_eq!(dims(&effect), [100.0, 100.0, 0.0]);
    assert!((effect.beats_per_cycle() - 6.0).abs() < 1e-9);
    effect.remove_step(1);
    effect.remove_step(0);
    assert_eq!(effect.steps.len(), 2, "never fewer than two");
}

#[test]
fn a_figure_adds_the_steps_it_needs() {
    let mut effect = from_the_library("Wave").in_steps(6).unwrap();
    effect.follow(Figure::Circle, 30.0);
    let points: Vec<_> = effect
        .steps
        .iter()
        .map(|step| (step.look.pan.unwrap(), step.look.tilt.unwrap()))
        .collect();
    assert_eq!(
        points,
        [(30.0, 0.0), (0.0, 30.0), (-30.0, 0.0), (0.0, -30.0)]
    );
    effect.follow(Figure::Eight, 30.0);
    assert_eq!(effect.steps.len(), 8);
}

#[test]
fn the_file_keeps_steps_and_stays_playable() {
    let mut effect = from_the_library("Wave").in_steps(6).unwrap();
    let json = serde_json::to_string(&effect).unwrap();
    assert_eq!(serde_json::from_str::<Effect>(&json).unwrap(), effect);
    effect.steps[0].length = 0.0;
    assert!(effect.cleaned().steps[0].length > 0.0);
    let plain = serde_json::to_string(&from_the_library("Wave")).unwrap();
    assert!(
        !plain.contains("steps") && !plain.contains("order"),
        "{plain}"
    );
}
