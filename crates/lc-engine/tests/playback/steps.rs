use super::*;
use lc_model::{Figure, Order, Shape};

fn look(dim: f64, hue: f64, sat: f64) -> PartialLook {
    PartialLook {
        dim: Some(dim),
        hue: Some(hue),
        sat: Some(sat),
        ..PartialLook::default()
    }
}

fn effect(steps: &[PartialLook], fade: f64) -> Effect {
    Effect {
        steps: steps.iter().copied().map(Step::new).collect(),
        fade,
        ..Effect::shaped(Attribute::Dim, Shape::Sine, 2.0, 0.0)
    }
}

fn at(effect: &Effect, phase: f64) -> FixtureLook {
    let mut look = FixtureLook {
        dim: 100.0,
        ..FixtureLook::default()
    };
    apply_steps(&mut look, effect, (phase, 1.0), 1.0);
    look
}

#[test]
fn brightness_and_colour_change_together() {
    let red_then_blue = effect(&[look(100.0, 0.0, 100.0), look(20.0, 240.0, 100.0)], 0.0);
    let (first, second) = (at(&red_then_blue, 0.1), at(&red_then_blue, 0.6));
    assert!((first.dim - 100.0).abs() < 1e-9 && first.hue.abs() < 1e-9);
    assert!((second.dim - 20.0).abs() < 1e-9, "darker than the scene");
    assert!((second.hue - 240.0).abs() < 1e-9);
}

#[test]
fn colours_fade_the_short_way_and_white_has_no_colour_of_its_own() {
    let red_pink = effect(&[look(100.0, 10.0, 100.0), look(100.0, 350.0, 100.0)], 1.0);
    let halfway = at(&red_pink, 0.25).hue;
    assert!(!(1.0..=359.0).contains(&halfway), "{halfway}");
    let blue_white = effect(&[look(100.0, 240.0, 100.0), look(100.0, 30.0, 0.0)], 1.0);
    let halfway = at(&blue_white, 0.75);
    assert!((halfway.hue - 240.0).abs() < 1e-9, "a lighter blue");
    assert!((halfway.sat - 50.0).abs() < 1e-9);
}

#[test]
fn a_circle_is_round_and_its_mirror_turns_the_other_way() {
    let mut circle = effect(&[look(100.0, 0.0, 0.0), look(100.0, 0.0, 0.0)], 1.0);
    circle.follow(Figure::Circle, 30.0);
    for step in 0..40 {
        let look = at(&circle, f64::from(step) / 40.0);
        let distance = look.pan.hypot(look.tilt);
        assert!((26.0..=30.5).contains(&distance), "{distance}");
    }
    let mut mirrored = FixtureLook::default();
    apply_steps(&mut mirrored, &circle, (0.1, -1.0), 1.0);
    let plain = at(&circle, 0.1);
    assert!((mirrored.pan + plain.pan).abs() < 1e-9);
    assert!((mirrored.tilt - plain.tilt).abs() < 1e-9);
}

#[test]
fn the_effect_built_plays_is_undone_and_kept_as_a_preset() {
    let mut engine = Engine::new(crate::generic_example());
    engine.scene_edit(0, 0, None);
    engine.select(engine.group_fixture_ids("Spots", None));
    engine.tick(10.0);
    let part = engine.new_effect().expect("an effect on the spots");
    let made = engine.effect_of(part).unwrap().clone();
    engine.tick(20.0);
    let with_order = Effect {
        order: Order {
            together: 2,
            ..Order::default()
        },
        ..made.clone()
    };
    engine.change_effect(part, with_order.clone());
    engine.tick(20.3);
    engine.change_effect(
        part,
        Effect {
            fade: 0.2,
            ..with_order
        },
    );
    let preset = engine.keep_effect(part).expect("kept");
    let kept = &engine.show.presets[preset].fx;
    assert!(kept.ids.is_empty() && kept.steps.len() == 2);
    engine.undo();
    assert_eq!(
        engine.effect_of(part),
        Some(&made),
        "one drag, one step back"
    );
}

/// A light at full hides a brightness wave, which only lifts; so the wave takes over.
#[test]
fn a_brightness_effect_shows_on_lights_that_are_full() {
    let mut engine = Engine::new(crate::generic_example());
    let spots = engine.group_fixture_ids("Spots", None);
    engine.scene_edit(0, 0, None);
    engine.set_attr(&spots, Attribute::Hue, 225.0);
    engine.light_coloured(&spots);
    let wave = Effect::shaped(Attribute::Dim, Shape::Sine, 1.0, 100.0);
    engine.programmer_effect("Wave", &wave, &spots);
    engine.light_coloured(&spots);
    let mut darkest = 100.0f64;
    for tick in 0..20 {
        engine.tick(f64::from(tick).mul_add(0.05, 5.0));
        darkest = darkest.min(engine.output.fixtures[&spots[0]].dim);
    }
    assert!(darkest < 20.0, "{darkest}");
    engine.stop_effect(0);
    engine.tick(7.0);
    assert!(engine.output.fixtures[&spots[0]].dim > 99.0, "lit again");
}

#[test]
fn a_library_effect_starts_again_on_the_same_lights() {
    let mut engine = Engine::new(crate::generic_example());
    engine.scene_edit(0, 0, None);
    engine.select(engine.group_fixture_ids("Spots", None));
    engine.tick(10.0);
    let part = engine.new_effect().expect("an effect on the spots");
    let lights = engine.effect_of(part).unwrap().ids.clone();
    let circle = lc_model::effect_library()
        .into_iter()
        .find(|(name, _)| *name == "Circle")
        .expect("in the library");
    engine.start_from(part, &circle.1);
    let now = engine.effect_of(part).unwrap();
    assert_eq!(now.ids, lights);
    assert!(now.has(Ingredient::Movement) && !now.has(Ingredient::Brightness));
    let phases = engine.phases_now(now);
    assert_eq!(phases.len(), lights.len());
    assert!(phases.iter().all(|phase| (0.0..1.0).contains(phase)));
    let washes = engine.group_fixture_ids("Front pars", None);
    assert!(
        !engine
            .ingredients_of(&washes)
            .contains(&Ingredient::Movement)
    );
}
