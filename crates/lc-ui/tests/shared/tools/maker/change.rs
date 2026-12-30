use super::*;
use lc_model::{Attribute, Shape as Wave};

#[test]
fn a_change_gets_the_nearest_name() {
    assert_eq!(name_of(0.0), "Snap");
    assert_eq!(name_of(0.45), "Halfway");
    assert_eq!(name_of(0.9), "Smooth");
}

#[test]
fn one_change_goes_to_every_step() {
    let wave = Effect::shaped(Attribute::Dim, Wave::Sine, 2.0, 100.0);
    let mut effect = wave.in_steps(6).expect("a wave has steps");
    effect.steps[1].fade = Some(0.25);
    effect.set_step_beats(1, 4.0);
    same_everywhere(&mut effect, 1);
    for index in 0..2 {
        assert!((effect.fade_to(index) - 0.25).abs() < 1e-9);
        assert!((effect.step_beats(index) - 4.0).abs() < 1e-9);
    }
}
