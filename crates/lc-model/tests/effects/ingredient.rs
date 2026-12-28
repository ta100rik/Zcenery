use super::*;
use crate::{PartialLook, Shape, Step};

/// Bright, and pointing somewhere.
fn effect() -> Effect {
    let bright = PartialLook {
        dim: Some(100.0),
        ..PartialLook::default()
    };
    let step = Step {
        aims: vec![(90.0, 35.0)],
        ..Step::new(bright)
    };
    Effect {
        steps: vec![step.clone(), step],
        ..Effect::shaped(Attribute::Dim, Shape::Sine, 2.0, 0.0)
    }
}

#[test]
fn directions_count_as_movement_and_go_out_of_every_step() {
    let mut effect = effect();
    assert!(effect.has(Ingredient::Movement));
    effect.take_out(Ingredient::Movement);
    assert!(!effect.has(Ingredient::Movement));
    assert!(effect.has(Ingredient::Brightness));
}

#[test]
fn the_last_ingredient_stays() {
    let mut effect = effect();
    effect.take_out(Ingredient::Movement);
    let before = effect.clone();
    effect.take_out(Ingredient::Brightness);
    assert_eq!(effect, before);
}
