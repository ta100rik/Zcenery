//! Tests: opening, saving and the example shows.

use super::*;

#[test]
fn the_example_opens_dark_with_its_line_up() {
    let mut engine = Engine::new(crate::generic_example());
    assert!(
        engine.output.walk && only_walk_in(&engine),
        "nothing plays yet, the walk-in lamps are on"
    );
    let z = &engine.show.lineup.artists[0];
    assert_eq!(z.songs[0].name, "Warm front");
    play(&mut engine);
    assert!(dim(&engine, 201) > 0.0, "washes are on");
}

#[test]
fn opened_shows_start_dark() {
    let mut engine = Engine::new(crate::generic_example());
    engine.load(crate::generic_example());
    assert!(only_walk_in(&engine));
}

#[test]
fn a_show_opens_with_nothing_playing() {
    let mut other_engine = Engine::new(crate::generic_example());
    other_engine.set_grand_master(0.4);
    other_engine.load(crate::generic_example());
    assert!(
        (other_engine.output.grand_master - 0.4).abs() < 1e-9,
        "the grand master stays"
    );
    other_engine.tick(10.0);
    assert!(only_walk_in(&other_engine));
    // Broken values are left out, not trusted.
    let json_text = crate::generic_example().to_json().replacen(
        "\"scenery\"",
        "\"playback\":{\"gm\":9},\"scenery\"",
        1,
    );
    let pb = Show::open(&json_text).unwrap().playback.unwrap();
    assert!((pb.grand_master - 1.0).abs() < 1e-9);
}

#[test]
fn programmer_and_selection_are_saved_haze_stays_off() {
    let mut engine = Engine::new(crate::generic_example());
    let id = engine.show.fixtures[0].id;
    engine.programmer.selection = vec![id];
    engine
        .programmer
        .values
        .entry(id)
        .or_default()
        .set(Attribute::Dim, 0.5);
    engine.output.haze = true;
    engine.show.setup = Some(serde_json::json!({"outputs": {"artnet": true}}));
    let back = Show::open(&engine.show_json()).unwrap();
    assert!(back.setup.is_some());
    let reopened = Engine::new(back);
    assert_eq!(reopened.programmer.selection, vec![id]);
    assert_eq!(reopened.programmer.values, engine.programmer.values);
    // Fog and haze never come back on by themselves (D227).
    assert!(!reopened.output.haze);
}

#[test]
fn swapping_fixtures_keeps_the_scenes() {
    let mut engine = Engine::new(crate::generic_example());
    let washes = engine.show.all_groups()[2].1.clone();
    let before = engine.show.lineup.clone();
    engine.swap_type(&washes, "spot");
    assert!(!engine.message_is_error, "{}", engine.message);
    for id in &washes {
        let fixture = engine.show.fixture(*id).unwrap();
        assert_eq!(fixture.kind, "spot");
        assert!(fixture.name.starts_with("Spot "), "{}", fixture.name);
        let n = engine.show.footprint(fixture);
        assert!(
            engine
                .show
                .clash(Some(*id), fixture.universe, fixture.addr, n)
                .is_none()
        );
    }
    // Scenes are untouched: same fixture numbers, same values.
    assert_eq!(engine.show.lineup, before);
    engine.undo();
    assert_eq!(engine.show.fixture(washes[0]).unwrap().kind, "wash");
    // A hazer can't hang on a truss.
    engine.swap_type(&washes, "hazer");
    assert!(engine.message_is_error);
}

/// The third example venue on one universe, as it goes to a DMX USB Pro: every patch
/// address from the fixture report lands on its channel, and the three Eurospots share
/// dimmer channel 501 (a multipatch) without one at 0 blacking out another.
#[test]
fn the_school_hall_patch_reaches_the_usb_stick() {
    let show = Show::examples().last().cloned().expect("the venue");
    assert_eq!(show.name, "Schoolzaal-Oost");
    let mut engine = Engine::new(show);
    engine.set_attr(&[11], Attribute::Dim, 100.0);
    engine.set_attr(&[12, 13], Attribute::Dim, 0.0);
    engine.set_attr(&[21, 51, 61, 31, 43], Attribute::Dim, 50.0);
    engine.tick(0.0);
    let (values, lab) = engine.dmx(1);
    assert_eq!(
        values[500], 255,
        "Eurospot 1 at full drives the shared channel"
    );
    for (addr, name) in [(301, "Ledpar 1"), (401, "Fresnel 1"), (145, "Front spot")] {
        assert_eq!(
            (values[addr - 1], lab[addr - 1]),
            (128, "Dim"),
            "{name} at {addr}"
        );
    }
    let dim_at = |id: u32| {
        let fixture = engine.show.fixture(id).unwrap();
        let slot = usize::from(fixture.addr) - 1;
        slot + lab[slot..slot + usize::from(engine.show.footprint(fixture))]
            .iter()
            .position(|line| *line == "Dim")
            .unwrap()
    };
    assert_eq!(values[dim_at(31)], 128, "pixel bar 1 from 201");
    assert_eq!(values[dim_at(43)], 128, "spot mid left from 1");
    engine.set_attr(&[11], Attribute::Dim, 0.0);
    engine.tick(0.1);
    assert_eq!(engine.dmx(1).0[500], 0);
}

/// Walk-in lamps (D138) are on from start-up in their own look, saved with the show, under
/// the scenes, and the operator turns them off.
#[test]
fn walk_in_lamps_are_on_from_start_up() {
    let mut engine = Engine::new(crate::generic_example());
    engine.programmer.selection = vec![201, 202];
    engine.store_walk();
    let text = engine.show.to_json();
    let mut engine = Engine::new(Show::open(&text).unwrap());
    assert!(engine.output.walk, "on as it starts");
    engine.tick(1.0);
    assert!((dim(&engine, 201) - 60.0).abs() < 1e-9 && dim(&engine, 203) == 0.0);
    engine.set_grand_master(0.0);
    engine.tick(2.0);
    assert_eq!(dim(&engine, 201), 0.0, "dimming everything is a light out");
    engine.set_grand_master(1.0);
    engine.set_walk(false);
    engine.tick(3.0);
    assert_eq!(dim(&engine, 201), 0.0);
    engine.delete_fixtures(&[202]);
    assert_eq!(engine.show.walk.ids, vec![201]);
}

/// Every scene of every example plays (D139): something lights up, the effects get their
/// fixtures, and nothing is out of range.
#[test]
fn every_scene_of_every_example_plays() {
    for show in Show::examples() {
        let mut engine = Engine::new(show.clone());
        let lineup = engine.show.lineup.clone();
        for (artist_index, z) in lineup.artists.iter().enumerate() {
            for (song_index, song) in z.songs.iter().enumerate() {
                for (scene, sc) in song.scenes.iter().enumerate() {
                    engine.cue_song(artist_index, song_index);
                    engine.scene_go(scene);
                    let kind_type = engine.now + 30.0;
                    engine.tick(kind_type);
                    let lit = engine
                        .output
                        .fixtures
                        .values()
                        .filter(|look| look.dim > 0.0)
                        .count();
                    assert!(
                        lit > engine.show.walk.ids.len(),
                        "{} {} {}",
                        engine.show.name,
                        song.name,
                        sc.name
                    );
                    let fx = engine.scene_effects(sc, Some(z));
                    assert_eq!(
                        fx.len(),
                        sc.fx.len(),
                        "{} {}: effect without fixtures",
                        song.name,
                        sc.name
                    );
                    assert!(
                        engine
                            .output
                            .fixtures
                            .values()
                            .all(|look| (0.0..=100.0).contains(&look.dim))
                    );
                }
            }
        }
    }
}

#[test]
fn the_example_shows_hang_real_fixtures_without_overlapping_addresses() {
    // Zyad, 24 Dec: real lights in the example shows too; only a hazer, fog machine,
    // laser or fresnel may still be generic (the built-in library has none that works).
    let still_generic = ["hazer", "fog", "laser", "fresnel"];
    for show in &Show::examples()[..2] {
        for fixture in &show.fixtures {
            let kind = show.fixture_type(&fixture.kind).unwrap();
            assert!(
                kind.ofl || still_generic.contains(&fixture.kind.as_str()),
                "{}: {} is generic",
                show.name,
                fixture.name
            );
            let footprint = show.footprint(fixture);
            let clash = show.clash(Some(fixture.id), fixture.universe, fixture.addr, footprint);
            assert!(clash.is_none(), "{}: {} overlaps", show.name, fixture.name);
        }
    }
}

#[test]
fn a_scene_uses_the_operators_own_group_name_over_an_automatic_one() {
    // Website tutorial, 24 Dec: the pars were grouped as "Back pars", yet the scene said
    // "Front pars" (the automatic group with the same fixtures).
    let mut engine = Engine::new(crate::generic_example());
    let pars = engine.show.all_groups()[3].1.clone();
    engine.select(pars.clone());
    engine.store_group(0);
    let own = engine.show.groups.len() - 1;
    engine.rename(crate::Named::Group(own), "Back pars");
    assert_eq!(engine.fixtures_name(&pars), "Back pars");
    let scene = engine
        .suggest_scene(0, 0, crate::studio::suggest::Energy::Medium)
        .unwrap();
    assert!(
        scene.group_values.contains_key("Back pars"),
        "{:?}",
        scene.group_values.keys()
    );
    assert!(!scene.group_values.contains_key("Front pars"));
}

#[test]
fn a_stored_scene_uses_the_operators_own_group_name() {
    let mut engine = Engine::new(crate::generic_example());
    let pars = engine.show.all_groups()[3].1.clone();
    engine.select(pars.clone());
    engine.store_group(0);
    let own = engine.show.groups.len() - 1;
    engine.rename(crate::Named::Group(own), "Back pars");
    engine.set_attr(&pars, lc_model::Attribute::Dim, 100.0);
    let scene = engine.scene_of(None, "Test");
    assert!(
        scene.group_values.contains_key("Back pars"),
        "{:?}",
        scene.group_values.keys()
    );
    assert!(!scene.group_values.contains_key("Front pars"));
}

