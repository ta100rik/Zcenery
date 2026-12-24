//! Tests: effects, the beat, tap tempo and specials.

use super::*;

#[test]
fn new_effects_circle_and_twinkle() {
    let lib = lc_model::effect_library();
    let get = |n: &str| lib.iter().find(|(index, _)| *index == n).unwrap().1.clone();
    let mut engine = Engine::new(crate::generic_example());
    engine.programmer_effect("Circle", &get("Circle"), &[101]);
    let mut pans = vec![];
    let mut tilts = vec![];
    for index in 0..12 {
        engine.tick(f64::from(index) * 0.3);
        pans.push(engine.output.fixtures[&101].pan.round());
        tilts.push(engine.output.fixtures[&101].tilt.round());
    }
    pans.dedup();
    tilts.dedup();
    assert!(
        pans.len() > 3 && tilts.len() > 3,
        "a circle moves pan and tilt"
    );
    let mut engine = Engine::new(crate::generic_example());
    engine.programmer_effect("Twinkle", &get("Twinkle"), &[201, 202, 203]);
    engine.tick(10.0);
    let dims: Vec<f64> = [201, 202, 203].map(|id| dim(&engine, id)).to_vec();
    assert!(dims.iter().all(|value| (0.0..=100.0).contains(value)));
    assert!(
        dims[0] != dims[1] || dims[1] != dims[2],
        "twinkle differs per fixture"
    );
}

/// Dimming to 0 from the top bar is a light out (D135): a running effect does not lift it.
#[test]
fn dim_to_zero_is_a_light_out_even_with_an_effect() {
    let lib = lc_model::effect_library();
    let (_, fx) = lib
        .iter()
        .find(|(index, _)| *index == "Twinkle")
        .unwrap()
        .clone();
    let mut engine = Engine::new(crate::generic_example());
    let ids = [201, 202, 203];
    engine.programmer_effect("Twinkle", &fx, &ids);
    engine.tick(10.0);
    assert!(
        ids.iter().any(|id| dim(&engine, *id) > 0.0),
        "the effect lights them"
    );
    engine.set_attr(&ids, Attribute::Dim, 0.0);
    for index in 0..10 {
        engine.tick(10.0 + f64::from(index) * 0.37);
        assert!(
            ids.iter().all(|id| dim(&engine, *id) == 0.0),
            "dark at step {index}"
        );
    }
    engine.set_attr(&ids, Attribute::Dim, 50.0);
    engine.tick(20.0);
    assert!(
        ids.iter().all(|id| dim(&engine, *id) >= 50.0),
        "up again, the effect too"
    );
}

#[test]
fn effect_presets_by_kind() {
    use lc_model::{EffectKind, effect_library};
    let mut engine = Engine::new(crate::generic_example());
    // Every kind has presets to pick from.
    for index in EffectKind::ALL {
        assert!(
            effect_library()
                .iter()
                .any(|(_, fixture)| fixture.kind() == index),
            "{index:?}"
        );
    }
    // A movement effect fits only fixtures that can move.
    let fixed: Vec<u32> = engine
        .show
        .fixtures
        .iter()
        .filter(|fixture| {
            engine
                .show
                .fixture_type(&fixture.kind)
                .is_some_and(|kind_type| !kind_type.pan_tilt)
        })
        .map(|fixture| fixture.id)
        .collect();
    let (_, sweep) = effect_library()
        .into_iter()
        .find(|(_, fixture)| fixture.kind() == EffectKind::Movement)
        .unwrap();
    assert_eq!(engine.effect_fits(&sweep, &fixed), 0);
    let spots = engine.show.all_groups()[1].1.clone();
    assert_eq!(engine.effect_fits(&sweep, &spots), spots.len());
    engine.show.presets.push(lc_model::Preset {
        name: "Mine".into(),
        fx: sweep,
    });
    engine.delete_preset(0);
    assert!(engine.show.presets.is_empty());
}

#[test]
fn every_running_effect_can_be_stopped() {
    let mut engine = Engine::new(crate::generic_example());
    let (wave, fx) = lc_model::effect_library()
        .into_iter()
        .find(|(n, _)| *n == "Wave")
        .unwrap();
    // A tapped preset goes into the scene being made: it must show as running.
    engine.programmer_effect(wave, &fx, &[201, 202]);
    let now = engine.effects_now();
    assert_eq!(now.len(), 1, "{now:?}");
    assert_eq!(now[0].part_index, 0);
    engine.stop_effect(now[0].part_index);
    assert!(engine.effects_now().is_empty());
    engine.undo();
    assert_eq!(engine.effects_now().len(), 1, "undo brings it back");
    engine.all_effects_off();
    assert!(engine.effects_now().is_empty());
}

/// Tap tempo (D157): the average of the taps, a long gap starts over. Every running effect
/// follows it and keeps its own speed (D169): one stored for 1 wave a second at 120 BPM
/// makes 2 a second at 240 BPM, without a jump when the tempo changes.
#[test]
fn tapping_sets_the_tempo_and_the_effects_follow() {
    let lib = lc_model::effect_library();
    let mut engine = Engine::new(crate::generic_example());
    engine.programmer_effect("Circle", &lib[0].1, &[101]);
    let rate = engine
        .programmer
        .parts
        .iter()
        .find_map(|part| part.fx.as_ref())
        .unwrap()
        .rate;
    for kind_type in [10.0, 10.5, 11.0, 11.5] {
        engine.tick(kind_type);
        engine.tap_beat();
    }
    assert!(
        (engine.tempo.tap_bpm - 120.0).abs() < 0.5,
        "{}",
        engine.tempo.tap_bpm
    );
    assert!(engine.message.contains("120"), "{}", engine.message);
    // The effect keeps its own speed setting.
    let kept = engine
        .programmer
        .parts
        .iter()
        .find_map(|part| part.fx.as_ref())
        .unwrap()
        .rate;
    assert!((kept - rate).abs() < 1e-9);
    // The waves start on the tap: the effects' clock is on a beat.
    assert!(
        (engine.tempo.effects_clock / 0.5 - (engine.tempo.effects_clock / 0.5).round()).abs()
            < 1e-9,
        "{}",
        engine.tempo.effects_clock
    );
    // A gap of more than two seconds starts a new count.
    for kind_type in [20.0, 20.25, 20.5] {
        engine.tick(kind_type);
        engine.tap_beat();
    }
    assert!(
        (engine.tempo.tap_bpm - 240.0).abs() < 0.5,
        "{}",
        engine.tempo.tap_bpm
    );
    assert!((engine.bpm() - 240.0).abs() < 0.5);
    // At 240 BPM the effects' clock runs twice as fast, smoothly.
    let level = engine.tempo.effects_clock;
    engine.tick(21.0);
    assert!(
        (engine.tempo.effects_clock - level - 1.0).abs() < 1e-9,
        "{}",
        engine.tempo.effects_clock - level
    );
    assert!(engine.beat_phase() < 0.01 || engine.beat_phase() > 0.99);
}

/// Effects stored in a scene follow the tap too (D169), not only the programmer's.
#[test]
fn a_scenes_effects_follow_the_tap() {
    let mut engine = Engine::new(crate::generic_example());
    engine.tick(1.0);
    let before = engine.tempo.effects_clock;
    engine.tick(2.0);
    assert!((engine.tempo.effects_clock - before - 1.0).abs() < 1e-9);
    for kind_type in [3.0, 3.25, 3.5] {
        engine.tick(kind_type);
        engine.tap_beat();
    }
    let before = engine.tempo.effects_clock;
    engine.tick(4.5);
    assert!(
        (engine.tempo.effects_clock - before - 2.0).abs() < 1e-9,
        "{}",
        engine.tempo.effects_clock - before
    );
}

/// A scene's specials (D160): programmed while editing, each on its own fixtures; on Go
/// for its beats, and on the wing's faders after the scenes.
#[test]
fn a_scenes_specials_play_on_go_and_on_their_faders() {
    use lc_model::SpecialKind;
    let mut engine = Engine::new(crate::generic_example());
    play(&mut engine);
    // The lamps that are on; the hazer keeps hazing.
    let haze = |id: &u32| {
        let fixture = engine.show.fixture(*id).unwrap();
        engine.show.fixture_type(&fixture.kind).unwrap().haze
    };
    let lit: Vec<u32> = engine
        .output
        .fixtures
        .iter()
        .filter(|(id, look)| look.dim > 0.0 && !haze(id))
        .map(|(id, _)| *id)
        .collect();
    assert!(lit.len() > 2);
    let (some, rest) = lit.split_at(1);
    // Edit: a blackout on one fixture on Go, then a strobe on every lamp for its fader.
    engine.scene_edit(0, 0, Some(0));
    engine.select(some.to_vec());
    engine.special_add(SpecialKind::Blackout);
    let mut sp = engine.specials_being_edited()[0].clone();
    assert_eq!(sp.ids, some);
    sp.go = true;
    sp.beats = 2;
    engine.special_set(0, Some(sp));
    engine.select(vec![]);
    engine.special_add(SpecialKind::Strobe);
    engine.special_add(SpecialKind::Chase);
    engine.special_delete(2);
    assert_eq!(engine.specials_being_edited().len(), 2);
    engine.scene_done(true);
    let scene = &engine.show.lineup.artists[0].songs[0].scenes[0];
    assert_eq!(scene.specials.len(), 2);
    assert!(scene.specials[0].go && !scene.specials[1].go);
    // Go: the blackout on its fixture, the rest as the scene.
    engine.scene_go(0);
    engine.tick(engine.now + 0.1);
    assert_eq!(engine.special_now(), [SpecialKind::Blackout]);
    assert!(dim(&engine, some[0]) == 0.0, "blackout on Go");
    assert!(
        rest.iter().all(|id| dim(&engine, *id) > 0.0),
        "only on its fixtures"
    );
    // Two beats later (at most 2 s), the scene is back.
    engine.tick(engine.now + 100.0);
    assert!(engine.special_now().is_empty());
    assert!(
        lit.iter().all(|id| dim(&engine, *id) > 0.0),
        "the scene again"
    );
    // On the wing after the scenes: the strobe's fader runs it round and round.
    assert_eq!(engine.wing_specials().len(), 2);
    engine.special_fader(1, 1.0);
    let t0 = engine.now + 60.0;
    let dims: Vec<f64> = (0..8)
        .map(|index| {
            engine.tick(t0 + f64::from(index) * 0.06);
            dim(&engine, rest[0])
        })
        .collect();
    assert!(dims.contains(&100.0) && dims.contains(&0.0), "{dims:?}");
    engine.special_fader(1, 0.0);
    engine.tick(engine.now + 0.1);
    assert!(engine.special_now().is_empty());
    // Flash holds the blackout; Go on its strip plays it once.
    engine.special_flash(0, true);
    engine.tick(engine.now + 10.0);
    assert!(dim(&engine, some[0]) == 0.0 && engine.special_flashing(0));
    engine.special_flash(0, false);
    engine.tick(engine.now + 0.1);
    assert!(dim(&engine, some[0]) > 0.0);
    engine.special_shot(0);
    engine.tick(engine.now + 0.1);
    assert!(dim(&engine, some[0]) == 0.0);
    // Saved with the scene; a scene without specials leaves them out of the file.
    let json = serde_json::to_string(&engine.show.lineup.artists[0].songs[0].scenes[0]).unwrap();
    assert!(
        json.contains(r#""specials":[{"kind":"blackout","beats":2,"ids":["#),
        "{json}"
    );
    assert!(json.contains(r#""go":true}"#), "{json}");
    let json = serde_json::to_string(&engine.show.lineup.artists[0].songs[0].scenes[1]).unwrap();
    assert!(!json.contains("special"));
}

/// A special scene (D173): a small scene of its own on a few fixtures, made from the
/// programmer while editing. On, those fixtures take its look over the playing scene and the
/// rest keep the scene; tap again and the scene is back. The scene itself stays as it was.
#[test]
fn a_special_scene_overlays_only_its_fixtures() {
    let mut engine = Engine::new(crate::generic_example());
    play(&mut engine);
    let lit: Vec<u32> = engine
        .output
        .fixtures
        .iter()
        .filter(|(_, look)| look.dim > 0.0)
        .map(|(id, _)| *id)
        .collect();
    let (performer, rest) = lit.split_at(1);
    let before: Vec<f64> = rest.iter().map(|id| dim(&engine, *id)).collect();
    let scene_before = engine.show.lineup.artists[0].songs[0].scenes[0].clone();
    engine.scene_edit(0, 0, Some(0));
    // Nothing selected: refused with a hint.
    engine.select(vec![]);
    engine.special_add_look();
    assert!(engine.specials_being_edited().is_empty() && engine.message_is_error);
    // The performer's lamp full white, kept as the special.
    engine.select(performer.to_vec());
    engine.set_attr(performer, Attribute::Dim, 100.0);
    engine.set_attr(performer, Attribute::Sat, 0.0);
    engine.special_add_look();
    let special = engine.specials_being_edited()[0].clone();
    assert!(special.is_look());
    assert_eq!(special.look.keys().copied().collect::<Vec<_>>(), performer);
    assert_eq!(special.look[&performer[0]].dim, Some(100.0));
    engine.scene_done(true);
    let scene = engine.show.lineup.artists[0].songs[0].scenes[0].clone();
    assert_eq!(scene.specials.len(), 1);
    let artist = engine.show.lineup.artists.first().cloned();
    assert_eq!(
        engine.scene_values(&scene, artist.as_ref()),
        engine.scene_values(&scene_before, artist.as_ref()),
        "the scene keeps its own look"
    );
    // Live: tap it on, the performer is lit, the rest keep the scene.
    engine.scene_go(0);
    engine.tick(engine.now + 10.0);
    engine.special_shot(0);
    engine.tick(engine.now + 0.1);
    assert_eq!(
        dim(&engine, performer[0]),
        100.0 * engine.output.grand_master
    );
    assert!((engine.output.fixtures[&performer[0]].sat).abs() < 1e-9);
    let now: Vec<f64> = rest.iter().map(|id| dim(&engine, *id)).collect();
    assert_eq!(now, before, "the rest of the show goes on");
    // It stays on (no beats) until tapped again.
    engine.tick(engine.now + 60.0);
    assert_eq!(
        dim(&engine, performer[0]),
        100.0 * engine.output.grand_master
    );
    engine.special_shot(0);
    engine.tick(engine.now + 0.1);
    assert_eq!(engine.special_level(0), 0.0);
    // Saved with the scene, and read back.
    let json = serde_json::to_string(&engine.show.lineup.artists[0].songs[0].scenes[0]).unwrap();
    assert!(
        json.contains(r#""kind":"look""#) && json.contains(r#""look":{"#),
        "{json}"
    );
    let back: lc_model::Scene = serde_json::from_str(&json).unwrap();
    assert_eq!(back.specials[0].look, special.look);
}

#[test]
fn a_blackout_special_leaves_only_the_door_lit_d176() {
    let mut engine = Engine::new(crate::generic_example());
    play(&mut engine);
    let lit: Vec<u32> = engine
        .output
        .fixtures
        .iter()
        .filter(|(_, look)| look.dim > 0.0)
        .map(|(id, _)| *id)
        .collect();
    assert!(lit.len() > 2);
    let door = lit[0];
    let door_before = dim(&engine, door);
    engine.scene_edit(0, 0, Some(0));
    engine.select(vec![door]);
    engine.special_add_blackout();
    let special = engine.specials_being_edited()[0].clone();
    assert!(special.is_look() && special.name.starts_with("Blackout except"));
    assert!(
        !special.look.contains_key(&door),
        "the door stays as the scene has it"
    );
    assert_eq!(special.look.len(), engine.show.fixtures.len() - 1);
    engine.scene_done(true);
    engine.scene_go(0);
    engine.tick(engine.now + 10.0);
    engine.special_shot(0);
    engine.tick(engine.now + 0.1);
    for id in &lit[1..] {
        assert_eq!(dim(&engine, *id), 0.0, "fixture {id} goes dark");
    }
    assert_eq!(dim(&engine, door), door_before, "the door stays lit");
    // Tapped again: the show comes back.
    engine.special_shot(0);
    engine.tick(engine.now + 0.1);
    assert!(lit[1..].iter().all(|id| dim(&engine, *id) > 0.0));
}
