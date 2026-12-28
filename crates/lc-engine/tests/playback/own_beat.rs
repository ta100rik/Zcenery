use super::*;
use lc_model::{Attribute, Shape, SpecialKind};

/// A wave on the Spots and a chase on the Washes: parts 0 and 1.
fn two_effects() -> Engine {
    let mut engine = Engine::new(crate::generic_example());
    let spots = engine.group_fixture_ids("Spots", None);
    let washes = engine.group_fixture_ids("Washes", None);
    let effect = |shape| Effect::shaped(Attribute::Dim, shape, 1.0, 100.0);
    engine.scene_edit(0, 0, None);
    engine.programmer_effect("Wave", &effect(Shape::Sine), &spots);
    engine.programmer_effect("Chase", &effect(Shape::Chase), &washes);
    engine
}

fn tap_every(engine: &mut Engine, of: BeatOf, from: f64, gap: f64) {
    for tap in 0..4 {
        engine.tick(f64::from(tap).mul_add(gap, from));
        engine.tap_own_beat(of);
    }
}

#[test]
fn a_tap_on_one_effect_leaves_the_others_and_the_show_alone() {
    let mut engine = two_effects();
    tap_every(&mut engine, BeatOf::Effect(0), 10.0, 0.4);
    let wave = engine.beat_of(BeatOf::Effect(0));
    assert!(wave.own && (wave.bpm - 150.0).abs() < 1e-9, "{wave:?}");
    let chase = engine.beat_of(BeatOf::Effect(1));
    assert!(!chase.own && (chase.bpm - engine.bpm()).abs() < 1e-9);
    assert!(engine.tempo.tap_bpm.abs() < 1e-9, "the show has no tap");
}

#[test]
fn taps_on_two_effects_are_counted_apart() {
    let mut engine = two_effects();
    tap_every(&mut engine, BeatOf::Effect(0), 10.0, 0.4);
    tap_every(&mut engine, BeatOf::Effect(1), 11.5, 0.5);
    assert!((engine.beat_of(BeatOf::Effect(0)).bpm - 150.0).abs() < 1e-9);
    assert!((engine.beat_of(BeatOf::Effect(1)).bpm - 120.0).abs() < 1e-9);
}

#[test]
fn an_effect_with_its_own_beat_ignores_the_tap_of_the_show() {
    let mut engine = two_effects();
    tap_every(&mut engine, BeatOf::Effect(0), 10.0, 0.5);
    for at in [20.0, 20.25, 20.5] {
        engine.tick(at);
        engine.tap_beat();
    }
    let clocks = |engine: &Engine| {
        [0, 1].map(|part| engine.clock_of(engine.programmer.parts[part].fx.as_ref().unwrap()))
    };
    let before = clocks(&engine);
    engine.tick(21.5);
    let after = clocks(&engine);
    assert!((after[0] - before[0] - 1.0).abs() < 1e-9, "its own 120 BPM");
    assert!((after[1] - before[1] - 2.0).abs() < 1e-9, "the show's 240");
}

#[test]
fn a_stored_scene_keeps_each_beat() {
    let mut engine = two_effects();
    tap_every(&mut engine, BeatOf::Effect(0), 10.0, 0.4);
    engine.special_add(SpecialKind::Strobe);
    tap_every(&mut engine, BeatOf::Special(0), 20.0, 0.6);
    let index = engine.scene_done(true).expect("stored");
    engine.scene_edit(0, 0, Some(index));
    let tapped: Vec<f64> = [0, 1]
        .map(|part| engine.beat_of(BeatOf::Effect(part)))
        .into_iter()
        .filter(|beat| beat.own)
        .map(|beat| beat.bpm)
        .collect();
    assert_eq!(tapped, [150.0]);
    let strobe = engine.beat_of(BeatOf::Special(0));
    assert!(strobe.own && (strobe.bpm - 100.0).abs() < 1e-9);
    assert!(engine.effects_now().iter().all(|fx| !fx.name.is_empty()));
}

#[test]
fn a_special_with_its_own_beat_lasts_its_beats_at_that_tempo() {
    let mut engine = two_effects();
    engine.special_add(SpecialKind::Strobe);
    // Four beats at 60 BPM last 4 seconds, at the show's 120 only 2.
    tap_every(&mut engine, BeatOf::Special(0), 10.0, 1.0);
    engine.tick(16.5);
    assert_eq!(engine.special_now(), [SpecialKind::Strobe]);
    engine.tick(17.5);
    assert!(engine.special_now().is_empty());
}

#[test]
fn it_can_follow_the_show_again_and_change_speed() {
    let mut engine = two_effects();
    tap_every(&mut engine, BeatOf::Effect(0), 10.0, 0.4);
    engine.follow_the_beat(BeatOf::Effect(0));
    assert!(!engine.beat_of(BeatOf::Effect(0)).own);
    engine.effect_slower(0, true);
    assert_eq!(engine.effect_beats(0), Some(2.0));
    for _ in 0..9 {
        engine.effect_slower(0, false);
    }
    assert_eq!(engine.effect_beats(0), Some(0.25), "no faster than ¼ beat");
}
