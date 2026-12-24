//! Tests: the programmer, faders, groups, palettes and DMX out.

use super::*;

#[test]
fn grand_master_and_blackout() {
    let mut engine = Engine::new(crate::generic_example());
    play(&mut engine);
    assert!(dim(&engine, 201) > 0.0);
    engine.set_grand_master(0.0);
    engine.tick(101.0);
    assert!(engine.output.fixtures.values().all(|look| look.dim == 0.0));
    engine.set_grand_master(1.0);
    engine.tick(102.0);
    assert!(dim(&engine, 201) > 0.0);
}

/// A scene raised on the wing adds to the line-up: the highest brightness wins (HTP).
#[test]
fn scene_faders_add_highest_wins() {
    let mut engine = Engine::new(crate::generic_example());
    play(&mut engine);
    let full = dim(&engine, 201);
    // Low glow is less on the washes: on top of Amber wash it lowers nothing.
    engine.scene_fader(2, 1.0);
    engine.tick(200.0);
    assert!((dim(&engine, 201) - full).abs() < 1e-9);
}

#[test]
fn the_haze_button_runs_the_hazer_but_a_blackout_stops_it_d227() {
    let mut engine = Engine::new(crate::generic_example());
    assert!(engine.has_haze());
    play(&mut engine);
    engine.set_haze(true);
    engine.tick(101.5);
    assert_eq!(dim(&engine, 1101), 100.0);
    // A blackout is a safety stop for fog and haze too (D227; D84 kept it going).
    engine.set_grand_master(0.0);
    engine.tick(102.0);
    assert_eq!(dim(&engine, 1101), 0.0);
    assert_eq!(dim(&engine, 201), 0.0);
    engine.set_grand_master(1.0);
    engine.tick(102.5);
    assert_eq!(dim(&engine, 1101), 100.0);
    // Off: the hazer does what the scene says again.
    engine.set_haze(false);
    engine.tick(103.0);
    assert!(dim(&engine, 1101) < 100.0);
}

#[test]
fn programmer_wins_and_store_makes_a_scene() {
    let mut engine = Engine::new(crate::generic_example());
    engine.cue_song(0, 0);
    engine.programmer.selection = vec![101];
    engine.set_attr(&[101], Attribute::Pan, 45.0);
    engine.tick(1.0);
    assert_eq!(engine.output.fixtures[&101].pan, 45.0);
    engine.key(Key::Clear); // selection
    engine.key(Key::Clear); // programmer
    assert!(engine.programmer.values.is_empty());
    engine.key(Key::Undo);
    assert!(!engine.programmer.values.is_empty());
    let n = engine.wing_scenes().len();
    engine.key(Key::Store);
    engine.key(Key::Enter);
    assert_eq!(engine.wing_scenes().len(), n + 1, "{}", engine.message);
    assert!(
        engine.programmer.values.is_empty(),
        "stored, the programmer is empty"
    );
}

/// Clear all (D136) empties the programmer in one tap; Undo brings it back.
#[test]
fn clear_all_empties_the_programmer_and_undo_brings_it_back() {
    let mut engine = Engine::new(crate::generic_example());
    engine.programmer.selection = vec![201, 202];
    engine.set_attr(&[201, 202], Attribute::Dim, 80.0);
    engine.clear_all();
    assert!(
        engine.programmer.selection.is_empty()
            && engine.programmer.values.is_empty()
            && engine.programmer.parts.is_empty()
    );
    engine.key(Key::Undo);
    assert_eq!(engine.programmer.values.len(), 2);
}

#[test]
fn dmx_maps_values() {
    let mut engine = Engine::new(crate::generic_example());
    engine.programmer.selection = vec![101];
    engine.set_attr(&[101], Attribute::Dim, 100.0);
    engine.set_attr(&[101], Attribute::Pan, 90.0);
    engine.tick(0.0);
    let fixture = engine.show.fixture(101).unwrap().clone();
    let (values, lab) = engine.dmx(fixture.universe);
    let slot = usize::from(fixture.addr) - 1;
    assert_eq!(values[slot], 255);
    assert_eq!(values[slot + 1], 255);
    assert_eq!(lab[slot], "Dim");
}

#[test]
fn blocks_go_into_the_programmer() {
    let mut engine = Engine::new(crate::generic_example());
    engine.apply_block(Block::Colour(5), &[201]);
    assert_eq!(engine.programmer.values[&201].hue, Some(225.0));
    engine.apply_block(Block::Intensity(2), &[201]);
    assert_eq!(engine.programmer.values[&201].dim, Some(100.0));
}

#[test]
fn groups() {
    let mut engine = Engine::new(crate::generic_example());
    engine.group(1);
    assert!(
        engine
            .programmer
            .selection
            .iter()
            .all(|id| engine.show.fixture(*id).unwrap().kind == "spot")
    );
    engine.store_group(0);
    assert_eq!(engine.show.groups.len(), 1);
    engine.key(Key::Clear);
    engine.group(6);
    assert!(!engine.programmer.selection.is_empty());
}

#[test]
fn own_groups_are_named_refilled_and_deleted() {
    use crate::Named;
    let mut engine = Engine::new(crate::generic_example());
    engine.select(vec![201, 202]);
    engine.store_group(0);
    let all = engine.show.all_groups();
    let at = all
        .iter()
        .position(|(_, ids)| ids == &vec![201, 202])
        .unwrap();
    assert_eq!(engine.own_group(at), Some(0));
    assert_eq!(engine.own_group(0), None, "All fills itself");
    engine.rename(Named::Group(0), " Front wash ");
    assert_eq!(engine.show.groups[0].name, "Front wash");
    engine.select(vec![203, 201]);
    engine.refill_group(0);
    assert_eq!(engine.show.groups[0].ids, vec![201, 203]);
    engine.delete_group(0);
    assert!(engine.show.groups.is_empty());
}

#[test]
fn own_palettes_and_rename() {
    use crate::Named;
    let mut engine = Engine::new(crate::generic_example());
    engine.select(vec![201, 202]);
    engine.store_palette(true);
    assert!(engine.message_is_error, "nothing to store yet");
    engine.apply_block(Block::Colour(5), &[201, 202]);
    engine.store_palette(true);
    assert!(!engine.message_is_error, "{}", engine.message);
    assert_eq!(engine.show.palettes.len(), 1);
    assert!(engine.show.palettes[0].is_colour());
    engine.rename(Named::Palette(0), "  Deep blue ");
    assert_eq!(engine.name_of(Named::Palette(0)), "Deep blue");
    // Used on other fixtures.
    engine.clear();
    engine.apply_block(Block::Palette(0), &[203]);
    assert_eq!(engine.programmer.values[&203].hue, Some(225.0));
    // Empty names are refused.
    engine.rename(Named::Palette(0), "   ");
    assert!(engine.message_is_error);
    let back = Show::open(&engine.show.to_json()).unwrap();
    assert_eq!(back.palettes, engine.show.palettes);
    engine.delete_palette(0);
    assert!(engine.show.palettes.is_empty());
}

/// D83: a scene is made of parts. Spots get a colour and a position; washes an effect and
/// a position; a fixture is in one part only, and the scene's effect plays with it.
#[test]
fn a_scene_is_made_of_parts() {
    let mut engine = Engine::new(crate::generic_example());
    let (wave, fx) = lc_model::effect_library()
        .into_iter()
        .find(|(n, _)| *n == "Wave")
        .unwrap();
    engine.select(vec![101, 102, 103]);
    engine.apply_block(Block::Colour(0), &[101, 102, 103]);
    engine.apply_block(Block::Position(0), &[101, 102, 103]);
    engine.programmer_effect(wave, &fx, &[201, 202]);
    engine.apply_block(Block::Position(1), &[201, 202]);
    assert_eq!(
        engine.programmer.parts.len(),
        2,
        "two parts: {:?}",
        engine.programmer.parts
    );
    assert_eq!(engine.programmer.parts[1].effect, "Wave");
    // 103 moves to a new part with 203: it leaves the spots.
    engine.apply_block(Block::Colour(5), &[103, 203]);
    assert_eq!(engine.programmer.parts[0].ids, vec![101, 102]);
    assert_eq!(engine.programmer.parts.len(), 3);

    engine.cue_song(0, 0);
    engine.scene_store_at(usize::MAX);
    let index = engine.wing_scenes().len() - 1;
    assert!(
        engine.programmer.parts.is_empty(),
        "stored, the programmer's parts are empty"
    );
    assert_eq!(
        engine.wing_scenes()[index].fx.len(),
        1,
        "the wave is in the scene"
    );

    // Saved and opened again, the scene keeps it.
    let back = Show::open(&engine.show.to_json()).unwrap();
    assert_eq!(back.lineup.artists[0].songs[0].scenes[index].fx.len(), 1);

    // Playing the scene plays its effect: the washes' brightness moves.
    engine.scene_go(index);
    engine.tick(10.0);
    let level = dim(&engine, 201);
    engine.tick(10.7);
    assert!(
        (dim(&engine, 201) - level).abs() > 1.0,
        "the wave moves the washes"
    );
}

/// D83: a part is named by what is in it, counted by type.
#[test]
fn parts_are_named_by_their_fixtures() {
    let engine = Engine::new(crate::generic_example());
    assert_eq!(engine.fixture_kinds_name(&[101, 102, 103]), "3 Spots");
    assert_eq!(
        engine.fixture_kinds_name(&[101, 201, 202]),
        "1 Spot · 2 Washes"
    );
    assert_eq!(
        engine.fixture_kinds_name(&[301, 302, 1101]),
        "2 Beams · 1 Hazer"
    );
}

#[test]
fn a_real_fixture_gets_dmx_in_its_own_layout() {
    let mut engine = Engine::new(crate::generic_example());
    let real = lc_model::open_fixture_library::catalogue()
        .iter()
        .find(|real| real.key == "robe/robin-600e-spot")
        .expect("in the catalogue");
    let index = engine.add_real(real, 1);
    let id = engine.order()[0];
    engine.swap_type(&[id], &index);
    let fixture = engine.show.fixture(id).cloned().expect("fixture");
    engine.programmer.values.insert(id, {
        let mut look = lc_model::PartialLook::default();
        look.set(Attribute::Dim, 100.0);
        look.set(Attribute::Pan, 0.0);
        look
    });
    engine.tick(1.0);
    let (dims, lab) = engine.dmx(fixture.universe);
    let at = usize::from(fixture.addr) - 1;
    // 25ch: Pan Pan-fine Tilt Tilt-fine … Shutter Dimmer
    assert_eq!(&lab[at..at + 2], &["Pan", "Fine"]);
    assert_eq!(dims[at], 128, "pan in the middle of 540°");
    assert_eq!(dims[at + 23], 32, "the shutter is open");
    assert_eq!(dims[at + 24], 255, "the dimmer is full");
}

/// In a blackout the shutter closes, so a light whose only dimmer is a combined
/// dimmer/strobe channel (held "open" while on) goes dark too.
#[test]
fn a_real_fixture_closes_its_shutter_when_it_is_off() {
    let mut engine = Engine::new(crate::generic_example());
    let real = lc_model::open_fixture_library::catalogue()
        .iter()
        .find(|real| real.key == "robe/robin-600e-spot")
        .expect("in the catalogue");
    let index = engine.add_real(real, 1);
    let id = engine.order()[0];
    engine.swap_type(&[id], &index);
    let fixture = engine.show.fixture(id).cloned().expect("fixture");
    engine.programmer.values.insert(id, {
        let mut look = lc_model::PartialLook::default();
        look.set(Attribute::Dim, 0.0);
        look
    });
    engine.tick(1.0);
    let (dims, _) = engine.dmx(fixture.universe);
    let at = usize::from(fixture.addr) - 1;
    assert_eq!(dims[at + 23], 0, "the shutter is closed");
    assert_eq!(dims[at + 24], 0, "the dimmer is off");
}

/// A colour wheel (D159) turns to the colour asked for: open for white, else the nearest.
#[test]
fn a_colour_wheel_turns_to_the_nearest_colour() {
    let mut engine = Engine::new(crate::generic_example());
    let real = lc_model::open_fixture_library::catalogue()
        .iter()
        .find(|real| {
            !real.wheel.is_empty()
                && real.modes[0].2.contains('K')
                && !real.modes[0].2.contains('R')
        })
        .expect("a fixture with a colour wheel");
    let index = engine.add_real(real, 0);
    let id = engine.order()[0];
    engine.swap_type(&[id], &index);
    let fixture = engine.show.fixture(id).cloned().expect("fixture");
    let at = usize::from(fixture.addr) - 1 + real.modes[0].2.find('K').unwrap();
    let mut wheel = |hue: f64, sat: f64| {
        let mut look = lc_model::PartialLook::default();
        look.set(Attribute::Dim, 100.0);
        look.set(Attribute::Hue, hue);
        look.set(Attribute::Sat, sat);
        engine.programmer.values.insert(id, look);
        engine.tick(engine.now + 1.0);
        let (dims, lab) = engine.dmx(fixture.universe);
        assert_eq!(lab[at], "Colour wheel");
        u16::from(dims[at])
    };
    let slot = |value: u16| {
        real.wheel
            .iter()
            .min_by_key(|x| x[0].abs_diff(value))
            .copied()
            .unwrap()
    };
    assert_eq!(
        slot(wheel(0.0, 0.0))[2],
        0,
        "white is the open slot ({})",
        real.key
    );
    let red = slot(wheel(0.0, 100.0));
    let blue = slot(wheel(240.0, 100.0));
    assert!(red[2] > 0 && blue[2] > 0, "{red:?} {blue:?}");
    assert_ne!(
        red[1], blue[1],
        "red and blue are different colours on {}",
        real.key
    );
}

#[test]
fn blind_keeps_the_programmer_off_stage() {
    let mut engine = Engine::new(crate::generic_example());
    play(&mut engine);
    let washes = engine.group_fixture_ids("Washes", None);
    let w = washes[0];
    let on_stage = |engine: &Engine| engine.on_stage()[&w].dim;
    assert!((on_stage(&engine) - 80.0).abs() < 1e-6, "Amber wash plays");
    engine.set_blind(true);
    engine.set_attr(&[w], Attribute::Dim, 10.0);
    engine.tick(engine.now + 10.0);
    assert!(
        (dim(&engine, w) - 10.0).abs() < 1e-6,
        "the screens show the programmer"
    );
    assert!(
        (on_stage(&engine) - 80.0).abs() < 1e-6,
        "the stage does not"
    );
    let wi = engine
        .show
        .fixtures
        .iter()
        .position(|fixture| fixture.id == w)
        .expect("the wash");
    assert!(
        engine.stage_rig()[wi].lit.is_some(),
        "the audience picture shows the stage"
    );
    // Editing a scene while blind keeps the show going.
    engine.scene_edit(0, 0, Some(1));
    engine.tick(engine.now + 10.0);
    assert!(engine.lineup.play.is_some(), "the line-up still plays");
    assert!(on_stage(&engine) > 0.0);
    engine.scene_done(false);
    engine.set_blind(false);
    engine.set_attr(&[w], Attribute::Dim, 10.0);
    engine.tick(engine.now + 10.0);
    assert!(
        (on_stage(&engine) - 10.0).abs() < 1e-6,
        "blind off: on stage"
    );
}

#[test]
fn a_tap_picks_one_a_double_press_adds_or_removes() {
    let mut engine = Engine::new(crate::generic_example());
    engine.select(vec![1, 2]);
    engine.tap(5, false);
    assert_eq!(
        engine.programmer.selection,
        vec![5],
        "one tap: only this fixture"
    );
    engine.tap(5, true);
    assert_eq!(
        engine.programmer.selection,
        vec![1, 2, 5],
        "double-press: added to the selection before"
    );
    engine.tap(2, false);
    engine.tap(2, true);
    assert_eq!(
        engine.programmer.selection,
        vec![1, 5],
        "double-press on a selected fixture takes it out"
    );
}

#[test]
fn next_steps_through_the_selection_and_all_brings_it_back() {
    let mut engine = Engine::new(crate::generic_example());
    engine.select(vec![5, 2, 9]);
    engine.step(1);
    assert_eq!(
        (engine.programmer.selection.clone(), engine.step_at()),
        (vec![5], Some((1, 3)))
    );
    engine.step(1);
    engine.step(1);
    assert_eq!(engine.programmer.selection, vec![9]);
    engine.step(1);
    assert_eq!(engine.programmer.selection, vec![5], "wraps round");
    engine.step(-1);
    assert_eq!(engine.programmer.selection, vec![9]);
    engine.key(Key::Clear);
    assert_eq!(
        engine.programmer.selection,
        vec![5, 2, 9],
        "Clear: the whole selection again"
    );
    assert_eq!(engine.step_at(), None);
    // With one fixture selected, Next goes through every fixture as before.
    engine.select(vec![engine.order()[0]]);
    engine.step(1);
    assert_eq!(engine.programmer.selection, vec![engine.order()[1]]);
    assert!(engine.programmer.stepping.is_empty());
}

#[test]
fn the_playing_scenes_fader_takes_it_down_to_0() {
    let mut engine = Engine::new(crate::generic_example());
    play(&mut engine);
    engine.tick(150.0);
    let index = engine
        .lineup
        .play
        .as_ref()
        .and_then(|part| part.scene)
        .unwrap();
    assert!((engine.scene_level(index) - 1.0).abs() < 1e-9);
    let lit = |engine: &Engine| {
        engine
            .show
            .fixtures
            .iter()
            .filter(|fixture| dim(engine, fixture.id) > 0.0)
            .count()
    };
    assert!(lit(&engine) > 0);
    engine.set_walk(false);
    engine.scene_fader(index, 0.0);
    engine.tick(151.0);
    assert_eq!(engine.scene_level(index), 0.0);
    assert_eq!(lit(&engine), 0);
    engine.scene_go(index);
    engine.tick(160.0);
    assert!((engine.scene_level(index) - 1.0).abs() < 1e-9);
}

#[test]
fn clear_all_while_editing_goes_back_to_the_stored_scene() {
    let mut engine = Engine::new(crate::generic_example());
    engine.scene_edit(0, 0, Some(0));
    let stored = engine.programmer.values.clone();
    assert!(!stored.is_empty());
    let id = *stored.keys().next().unwrap();
    engine.set_attr(&[id], Attribute::Dim, 7.0);
    engine.clear_all();
    assert_eq!(engine.programmer.values, stored);
    engine.undo();
    assert_eq!(engine.programmer.values[&id].dim, Some(7.0));
    engine.scene_done(false);
    engine.clear_all();
    assert!(engine.programmer.values.is_empty());
}
