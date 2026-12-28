use super::*;
use crate::{Attribute, MAX_STEPS, Shape};

fn surprise(seed: u64, can: &[Ingredient]) -> Effect {
    let mut effect = Effect::shaped(Attribute::Dim, Shape::Sine, 2.0, 0.0);
    effect.ids = vec![1, 2, 3];
    effect.surprise(seed, can);
    effect
}

#[test]
fn every_surprise_plays_and_changes_something() {
    for seed in 0..300 {
        let effect = surprise(seed, &Ingredient::ALL);
        assert!((2..=MAX_STEPS).contains(&effect.steps.len()));
        let first = effect.steps[0].look;
        assert_eq!(first.dim, Some(100.0));
        assert!(effect.steps.iter().any(|step| step.look != first), "{seed}");
        assert_eq!(effect.ids, [1, 2, 3], "on the same lights");
    }
}

#[test]
fn it_only_uses_what_the_lights_can_do() {
    for seed in 0..50 {
        let effect = surprise(seed, &[Ingredient::Brightness]);
        assert_eq!(effect.attributes(), [Attribute::Dim]);
    }
}

#[test]
fn another_seed_is_another_effect() {
    assert_eq!(surprise(7, &Ingredient::ALL), surprise(7, &Ingredient::ALL));
    assert_ne!(surprise(7, &Ingredient::ALL), surprise(8, &Ingredient::ALL));
}
