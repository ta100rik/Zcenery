use super::*;

#[test]
fn a_fan_spreads_and_crosses_around_the_middle() {
    let leans = |aims: Vec<Aim>| -> Vec<(f64, f64)> { aims.into_iter().map(lean).collect() };
    let fan = leans(fanned(&[(10.0, 20.0); 5], 40.0));
    assert!((fan_of(&fan) - 40.0).abs() < 0.02);
    assert!((fan[0].0 + 30.0).abs() < 0.02 && (fan[0].1 - 20.0).abs() < 0.02);
    let crossed = leans(fanned(&fan, -20.0));
    assert!((fan_of(&crossed) + 20.0).abs() < 0.02);
}

#[test]
fn a_new_position_replaces_a_figure() {
    let mut step = Step::new(lc_model::PartialLook {
        pan: Some(30.0),
        dim: Some(50.0),
        ..Default::default()
    });
    point(&mut step, vec![(90.0, 35.0)]);
    assert_eq!((step.look.pan, step.look.dim), (None, Some(50.0)));
}
