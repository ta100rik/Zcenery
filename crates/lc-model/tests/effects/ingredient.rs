use super::*;
use crate::{PartialLook, Shape};

fn bright_and_dark() -> Effect {
    let step = |dim| {
        Step::new(PartialLook {
            dim: Some(dim),
            ..PartialLook::default()
        })
    };
    Effect {
        steps: vec![step(100.0), step(0.0)],
        ..Effect::shaped(Attribute::Dim, Shape::Sine, 2.0, 0.0)
    }
}

#[test]
fn each_ingredient_goes_in_and_out_of_every_step() {
    for ingredient in Ingredient::ALL {
        let mut effect = bright_and_dark();
        if ingredient == Ingredient::Brightness {
            effect.switch(Ingredient::Colour);
        } else {
            effect.switch(ingredient);
            let [first, second] = [effect.steps[0].look, effect.steps[1].look];
            let attr = ingredient.attributes()[0];
            assert_ne!(first.get(attr), second.get(attr), "shows at once");
        }
        assert!(effect.has(ingredient));
        effect.switch(ingredient);
        assert!(!effect.has(ingredient), "{ingredient:?}");
    }
}

#[test]
fn the_last_ingredient_stays() {
    let mut effect = bright_and_dark();
    effect.switch(Ingredient::Brightness);
    assert_eq!(effect, bright_and_dark());
}
