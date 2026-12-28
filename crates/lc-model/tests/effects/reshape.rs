use super::*;
use crate::{Attribute, PartialLook, Shape, Step};

/// Steps with these brightnesses, one beat each.
fn effect(dims: &[f64]) -> Effect {
    let step = |dim: &f64| {
        Step::new(PartialLook {
            dim: Some(*dim),
            ..PartialLook::default()
        })
    };
    Effect {
        steps: dims.iter().map(step).collect(),
        ..Effect::shaped(Attribute::Dim, Shape::Sine, dims.len() as f64, 0.0)
    }
}

fn dims(effect: &Effect) -> Vec<f64> {
    let dims = effect.steps.iter().filter_map(|step| step.look.dim);
    dims.collect()
}

fn points(effect: &Effect) -> Vec<(f64, f64)> {
    let points = effect.steps.iter().map(|step| step.look);
    points.filter_map(|look| look.pan.zip(look.tilt)).collect()
}

#[test]
fn an_edge_moves_in_sixteenths_and_never_past_its_neighbours() {
    let mut four = effect(&[1.0, 2.0, 3.0, 4.0]);
    four.move_edge(1, 0.63);
    assert_eq!(four.step_edges(), [0.0, 0.25, 0.625, 0.75, 1.0]);
    four.move_edge(1, 0.0);
    assert_eq!(four.step_edges(), [0.0, 0.25, 0.3125, 0.75, 1.0]);
    four.move_edge(3, 0.5);
    assert_eq!(four.step_edges().last(), Some(&1.0), "the end stays");
}

#[test]
fn a_step_goes_to_another_place() {
    let mut four = effect(&[1.0, 2.0, 3.0, 4.0]);
    four.move_step(0, 2);
    assert_eq!(dims(&four), [2.0, 3.0, 1.0, 4.0]);
}

#[test]
fn stretching_spreads_the_looks_and_keeps_the_time_of_a_step() {
    let mut two = effect(&[100.0, 0.0]);
    two.stretch_to(4);
    assert_eq!(dims(&two), [100.0, 100.0, 0.0, 0.0]);
    assert!((two.beats_per_cycle() - 4.0).abs() < 1e-9);
}

#[test]
fn a_drawn_square_becomes_eight_even_points() {
    let mut drawn = effect(&[100.0, 0.0]);
    drawn.follow_drawn(&[(-40.0, -40.0), (40.0, -40.0), (40.0, 40.0), (-40.0, 40.0)]);
    let expected = [
        (-40.0, -40.0),
        (0.0, -40.0),
        (40.0, -40.0),
        (40.0, 0.0),
        (40.0, 40.0),
        (0.0, 40.0),
        (-40.0, 40.0),
        (-40.0, 0.0),
    ];
    assert_eq!(points(&drawn), expected);
}

#[test]
fn a_path_grows_and_turns_but_not_too_far() {
    let mut line = effect(&[100.0, 0.0]);
    line.follow(Figure::Line, 30.0);
    line.grow_and_turn(2.0, std::f64::consts::FRAC_PI_2);
    let (pan, tilt) = points(&line)[0];
    assert!(pan.abs() < 1e-9 && (tilt - 60.0).abs() < 1e-9);
    let before = line.clone();
    line.grow_and_turn(2.0, 0.0);
    assert_eq!(line, before);
}

#[test]
fn a_new_step_differs_from_the_one_before_it() {
    let mut line = effect(&[100.0, 0.0]);
    line.follow(Figure::Line, 30.0);
    line.steps[0].look.hue = Some(330.0);
    line.add_step_after(0);
    let new = line.steps[1].look;
    assert_eq!(
        (new.hue, new.pan, new.dim),
        (Some(30.0), Some(0.0), Some(100.0))
    );
    let mut full = effect(&[0.0; MAX_STEPS]);
    full.add_step_after(3);
    assert_eq!(full.steps.len(), MAX_STEPS, "no more than fit");
}
