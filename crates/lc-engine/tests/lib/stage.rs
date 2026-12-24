//! Tests: scenery, the patch, the rig check and ready-made stages.

use super::*;

#[test]
fn scenery_and_patch() {
    let mut engine = Engine::new(crate::generic_example());
    let id = engine
        .add_fixture("spot", Place::Truss("p1".into()))
        .unwrap();
    let fixture = engine.show.fixture(id).unwrap().clone();
    assert!(
        engine
            .show
            .clash(
                Some(id),
                fixture.universe,
                fixture.addr,
                engine.show.footprint(&fixture)
            )
            .is_none()
    );
    assert!(!engine.patch(id, 1, 1), "overlaps spot 1");
    assert!(engine.patch_next_free(id));
    engine.delete_piece("p1");
    assert!(
        engine.show.piece("p1").is_some(),
        "truss with fixtures stays"
    );
    let piece_id = engine.add_piece(PieceKind::Deck, 1.1, 0.0);
    assert_eq!(engine.show.piece(&piece_id).unwrap().x, 1.0);
    engine.rotate_piece(&piece_id);
    engine.delete_piece(&piece_id);
    assert!(engine.show.piece(&piece_id).is_none());
    engine.delete_fixtures(&[id]);
    assert!(engine.show.fixture(id).is_none());
}

#[test]
fn rig_check_lights_one_fixture_at_a_time() {
    let mut engine = Engine::new(crate::generic_example());
    play(&mut engine);
    engine.programmer.selection = vec![201, 202];
    engine.check_start();
    engine.tick(1.0);
    assert_eq!(dim(&engine, 201), 100.0, "the first one is lit");
    assert_eq!(dim(&engine, 202), 0.0, "the rest is dark");
    engine.check_answer(false);
    engine.tick(2.0);
    assert_eq!(dim(&engine, 201), 0.0);
    assert_eq!(dim(&engine, 202), 100.0);
    engine.check_answer(true);
    assert!(
        engine.message_is_error && engine.message.contains("Not working: 201"),
        "{}",
        engine.message
    );
    engine.check_stop();
    engine.tick(3.0);
    assert!(dim(&engine, 201) > 0.0, "the scene is back");
    assert_eq!(engine.failed_fixtures, vec![201]);
}

/// D162: a hazer dragged under a truss stays on the floor; a piece's size and place can be
/// typed in metres, to the centimetre.
#[test]
fn a_floor_fixture_stays_down_and_sizes_are_typed() {
    let mut engine = Engine::new(crate::generic_example());
    let truss = engine
        .show
        .scenery
        .iter()
        .find(|part| part.kind == lc_model::PieceKind::Truss)
        .unwrap()
        .clone();
    let hazer = engine
        .show
        .fixtures
        .iter()
        .find(|fixture| {
            engine
                .show
                .fixture_type(&fixture.kind)
                .is_some_and(|kind_type| kind_type.floor)
        })
        .unwrap()
        .id;
    engine.move_fixture(hazer, truss.x, truss.z);
    assert!(engine.show.fixture(hazer).unwrap().truss.is_none());
    engine.set_piece_size(&truss.id, 0, 7.37);
    engine.place_piece(&truss.id, 1.234, 99.0);
    let part = engine.show.piece(&truss.id).unwrap();
    assert!((part.width - 7.37).abs() < 1e-9);
    assert!(
        (part.x - 1.23).abs() < 1e-9
            && (part.z + part.footprint()[1] / 2.0 - engine.show.room.depth / 2.0).abs() < 1e-9,
        "kept inside the room, against the front wall"
    );
    engine.set_piece_size(&truss.id, 2, 0.0);
    assert!((engine.show.piece(&truss.id).unwrap().height - 0.1).abs() < 1e-9);
}

#[test]
fn the_room_has_a_size_and_pieces_copy_and_line_up() {
    let mut engine = Engine::new(crate::generic_example());
    // A smaller room pulls everything inside it and under its roof.
    engine.set_room(8.0, 6.0, 3.0);
    let room = engine.show.room;
    for piece in &engine.show.scenery {
        let (x_from, x_to, z_from, z_to) = room.piece_area(piece.footprint());
        assert!(piece.x >= x_from && piece.x <= x_to && piece.z >= z_from && piece.z <= z_to);
        assert!(piece.height <= room.height);
    }
    engine.set_room(f64::NAN, 1000.0, 0.0);
    assert_eq!(
        [
            engine.show.room.width,
            engine.show.room.depth,
            engine.show.room.height
        ],
        [
            lc_model::Room::MIN[0],
            lc_model::Room::MAX[1],
            lc_model::Room::MIN[2]
        ]
    );
    engine.set_room(18.0, 10.0, 8.0);

    // A copy stands beside the original, with its size (on an empty stage: the shrunk
    // pieces from above would be lines to snap to).
    engine.show.scenery.clear();
    engine.show.fixtures.clear();
    let deck = engine.add_piece(lc_model::PieceKind::Deck, 0.0, 0.0);
    engine.set_piece_size(&deck, 0, 2.0);
    let copy = engine.duplicate_piece(&deck).unwrap();
    let (original, duplicate) = (
        engine.show.piece(&deck).unwrap().clone(),
        engine.show.piece(&copy).unwrap().clone(),
    );
    assert_ne!(copy, deck);
    assert!(
        (duplicate.width - 2.0).abs() < 1e-9 && (duplicate.depth - original.depth).abs() < 1e-9
    );
    assert!(
        (duplicate.x - original.x).abs() >= 2.0 - 1e-9,
        "beside it, not on it"
    );

    // Dragged near the original, its edge snaps onto the original's edge.
    let near = original.x + 2.0 + 0.2;
    let (x, _, guides) = engine.edge_snap(&copy, near, original.z);
    assert!((x - (original.x + 2.0)).abs() < 1e-9, "edges touch: {x}");
    assert!(!guides.is_empty());
}

#[test]
fn ready_stages_mirror_spread_warnings_and_stage_undo() {
    let mut engine = Engine::new(crate::generic_example());
    engine.now = 100.0;
    let hanging_before = engine
        .show
        .fixtures
        .iter()
        .filter(|fixture| fixture.truss.is_some())
        .count();
    let pieces_before = engine.show.scenery.clone();

    // A ready-made stage: its room and pieces; the hanging fixtures stay on a truss.
    engine.use_ready_stage(0);
    let club = &lc_model::READY_STAGES[0];
    assert_eq!(engine.show.room, club.room);
    assert_eq!(engine.show.scenery.len(), club.pieces.len());
    let rehung = engine
        .show
        .fixtures
        .iter()
        .filter(|fixture| {
            fixture
                .truss
                .as_deref()
                .is_some_and(|id| engine.show.piece(id).is_some())
        })
        .count();
    assert_eq!(
        rehung, hanging_before,
        "every hanging fixture on a new truss"
    );
    assert!(
        engine.stage_warnings().is_empty(),
        "{:?}",
        engine.stage_warnings()
    );

    // Undo brings the old stage back.
    engine.undo();
    assert_eq!(engine.show.scenery, pieces_before);
    engine.now = 102.0;

    // Spread: the fixtures under one truss, evenly from end to end.
    let truss = engine
        .show
        .scenery
        .iter()
        .find(|piece| piece.kind == lc_model::PieceKind::Truss)
        .unwrap()
        .clone();
    let under: Vec<u32> = engine
        .show
        .fixtures
        .iter()
        .filter(|fixture| {
            fixture.truss.as_deref() == Some(truss.id.as_str()) && fixture.side.is_under()
        })
        .map(|fixture| fixture.id)
        .collect();
    assert!(under.len() >= 2);
    engine.spread_evenly(&under);
    let mut spots: Vec<f64> = under
        .iter()
        .map(|id| engine.show.fixture(*id).unwrap().along_truss)
        .collect();
    spots.sort_by(f64::total_cmp);
    let gaps: Vec<f64> = spots.windows(2).map(|pair| pair[1] - pair[0]).collect();
    assert!(
        gaps.iter().all(|gap| (gap - gaps[0]).abs() < 0.02),
        "{spots:?}"
    );
    assert!(
        (spots[0] + spots[spots.len() - 1]).abs() < 0.02,
        "centred: {spots:?}"
    );

    // Mirror: a piece off-centre gets its twin at -x; a fixture on the floor too.
    engine.now = 104.0;
    let side = engine.add_piece(lc_model::PieceKind::Speaker, 4.0, 1.0);
    let twin = engine.mirror_piece(&side).unwrap();
    assert!((engine.show.piece(&twin).unwrap().x + 4.0).abs() < 1e-9);
    let floor_fixture = engine
        .show
        .fixtures
        .iter()
        .find(|fixture| fixture.truss.is_none())
        .unwrap()
        .clone();
    let copies = engine.mirror_fixtures(&[floor_fixture.id]);
    let copy = engine.show.fixture(copies[0]).unwrap();
    assert!((copy.x + floor_fixture.x).abs() < 0.3 && copy.kind == floor_fixture.kind);

    // Warnings: a piece through the roof, a fixture whose truss is gone.
    engine
        .show
        .scenery
        .iter_mut()
        .find(|piece| piece.id == side)
        .unwrap()
        .height = 99.0;
    engine.show.fixtures[0].truss = Some("gone".into());
    let warnings = engine.stage_warnings();
    assert!(
        warnings
            .iter()
            .any(|warning| warning.piece.as_deref() == Some(side.as_str()))
    );
    assert!(
        warnings
            .iter()
            .any(|warning| warning.fixture == Some(engine.show.fixtures[0].id))
    );
}

#[test]
fn eight_of_one_fixture_hang_evenly_with_addresses_in_a_row() {
    let mut engine = Engine::new(crate::generic_example());
    let truss = engine.add_piece(lc_model::PieceKind::Truss, 0.0, 2.0);
    let groups = engine.show.groups.len();
    let fixtures = engine.show.fixtures.len();
    let ids = engine.add_fixtures("par", Place::Truss(truss.clone()), 8, true);
    assert_eq!(ids.len(), 8);
    let lamps: Vec<_> = ids
        .iter()
        .map(|id| engine.show.fixture(*id).unwrap().clone())
        .collect();
    let along: Vec<f64> = lamps.iter().map(|lamp| lamp.along_truss).collect();
    let step = along[1] - along[0];
    assert!(step > 0.3, "spread out: {along:?}");
    for pair in along.windows(2) {
        assert!((pair[1] - pair[0] - step).abs() < 0.06, "even: {along:?}");
    }
    assert!((along[0] + along[7]).abs() < 0.06, "centred: {along:?}");
    assert!(
        lamps
            .iter()
            .all(|lamp| lamp.truss.as_deref() == Some(truss.as_str()))
    );
    let width = engine.show.footprint(&lamps[0]);
    for pair in lamps.windows(2) {
        assert_eq!(pair[1].universe, pair[0].universe);
        assert_eq!(
            pair[1].addr,
            pair[0].addr + width,
            "addresses follow each other"
        );
    }
    assert_eq!(engine.show.groups.len(), groups + 1);
    assert_eq!(engine.show.groups[groups].ids, ids);
    assert_eq!(engine.programmer.selection, ids);
    engine.undo();
    assert_eq!(
        engine.show.fixtures.len(),
        fixtures,
        "one undo takes all 8 away"
    );
    assert_eq!(engine.show.groups.len(), groups, "and their group");
}

#[test]
fn a_fixture_keeps_its_own_colour_and_notes() {
    let mut engine = Engine::new(crate::generic_example());
    let id = engine.show.fixtures[0].id;
    let other = engine.show.fixtures[1].id;
    engine.tag_fixtures(&[id, other], Some([239, 68, 68]));
    engine.set_fixture_notes(id, "  Gobo wheel sticks; spare lamp in case 3 ");
    engine.rename_fixture(id, "Spot DJ left");
    let show = lc_model::Show::open(&engine.show.to_json()).unwrap();
    let fixture = show.fixture(id).unwrap();
    assert_eq!(fixture.tag, Some([239, 68, 68]));
    assert_eq!(fixture.notes, "Gobo wheel sticks; spare lamp in case 3");
    assert_eq!(fixture.name, "Spot DJ left");
    assert_eq!(show.fixture(other).unwrap().tag, Some([239, 68, 68]));
    engine.undo();
    engine.undo();
    engine.undo();
    assert_eq!(
        engine.show.fixture(id).unwrap().tag,
        None,
        "undo takes the colour back"
    );
}

/// Drags piece `id` to `x`, `z` the way the 3D stage does: the 25 cm grid, then the snap.
fn drag_piece(engine: &mut Engine, id: &str, x: f64, z: f64) {
    let on_grid = |metres: f64| (metres / 0.25).round() * 0.25;
    let (x, z, _) = engine.edge_snap(id, on_grid(x), on_grid(z));
    engine.place_piece(id, x, z);
}

#[test]
fn a_piece_dragged_to_a_wall_stands_flush_against_it_and_never_sticks_out() {
    let mut engine = Engine::new(crate::generic_example());
    engine.show.scenery.clear();
    engine.show.fixtures.clear();
    engine.set_room(12.0, 8.0, 6.0);
    let (half_width, half_depth) = (6.0, 4.0);
    for kind in [lc_model::PieceKind::Deck, lc_model::PieceKind::Truss] {
        let id = engine.add_piece(kind, 0.0, 0.0);
        // Each wall, and a little past it, and a corner.
        for (x, z) in [
            (5.9, 0.0),
            (9.0, 0.0),
            (-5.8, 0.0),
            (0.0, -3.9),
            (0.0, 3.9),
            (9.0, 9.0),
        ] {
            drag_piece(&mut engine, &id, x, z);
            let piece = engine.show.piece(&id).unwrap();
            let [width, depth] = piece.footprint();
            let warnings: Vec<String> = engine
                .stage_warnings()
                .into_iter()
                .map(|w| w.text)
                .collect();
            assert!(warnings.is_empty(), "{kind:?} to {x}, {z}: {warnings:?}");
            let side_gap = half_width - (piece.x.abs() + width / 2.0);
            let end_gap = half_depth - (piece.z.abs() + depth / 2.0);
            let touches = if x == 0.0 {
                end_gap
            } else if z == 0.0 {
                side_gap
            } else {
                side_gap.max(end_gap)
            };
            assert!(
                touches.abs() < 1e-9,
                "{kind:?} to {x}, {z}: {touches} m from the wall"
            );
        }
        engine.delete_piece(&id);
    }
}

#[test]
fn a_quarter_metre_step_on_the_truss_height_adds_exactly_a_quarter_metre() {
    let mut engine = Engine::new(crate::generic_example());
    let truss = engine.add_piece(lc_model::PieceKind::Truss, 0.0, 0.0);
    engine.set_piece_size(&truss, 2, 5.2);
    engine.size_piece(&truss, 2, 0.25);
    engine.size_piece(&truss, 2, 0.25);
    let height = engine.show.piece(&truss).unwrap().height;
    assert!(
        (height - 5.7).abs() < 1e-9,
        "5.20 m + 2 × 0.25 m is {height} m"
    );
}

#[test]
fn a_smaller_room_shrinks_the_stage_with_it_and_one_undo_brings_both_back() {
    let mut engine = Engine::new(crate::generic_example());
    let before = engine.show.clone();
    let room = before.room;
    // Half as wide, as deep as before.
    engine.set_room(room.width / 2.0, room.depth, room.height);
    for (old, new) in before.scenery.iter().zip(&engine.show.scenery) {
        let [old_width, _] = old.footprint();
        let [new_width, _] = new.footprint();
        assert!(
            (new_width - old_width / 2.0).abs() < 0.02,
            "{:?}: {old_width} m wide became {new_width} m",
            old.kind
        );
        assert!(
            (new.x - old.x / 2.0).abs() < 0.02,
            "{:?} keeps its place",
            old.kind
        );
    }
    assert!(
        engine.stage_warnings().is_empty(),
        "{:?}",
        engine.stage_warnings()
    );
    // Every fixture still hangs on its truss, now at half the distance from its middle.
    for (old, new) in before.fixtures.iter().zip(&engine.show.fixtures) {
        if old.truss.is_some() && old.side.is_under() {
            assert!((new.along_truss.abs() - old.along_truss.abs() / 2.0).abs() < 0.02);
        }
    }
    engine.undo();
    assert_eq!(engine.show.room, before.room);
    assert_eq!(
        engine.show.scenery, before.scenery,
        "one undo brings the stage back"
    );

    // A bigger room leaves the stage as it was.
    engine.now += 10.0;
    engine.set_room(30.0, 20.0, 12.0);
    assert_eq!(engine.show.scenery, before.scenery);
}

/// One of My fixtures can be taken out of the library, but only once no fixture in the
/// show uses it; one undo brings it back.
#[test]
fn a_type_still_in_use_stays_in_my_fixtures() {
    let mut engine = Engine::new(crate::generic_example());
    let real = lc_model::open_fixture_library::catalogue()
        .iter()
        .find(|real| real.key == "robe/robin-600e-spot")
        .expect("in the catalogue");
    let key = engine.add_real(real, 1);
    let id = engine.order()[0];
    engine.swap_type(&[id], &key);
    engine.remove_type(&key);
    assert!(
        engine.show.types.contains_key(&key),
        "a fixture still uses it"
    );
    engine.delete_fixtures(&[id]);
    engine.now += 2.0;
    engine.remove_type(&key);
    assert!(!engine.show.types.contains_key(&key));
    engine.undo();
    assert!(engine.show.types.contains_key(&key), "undo brings it back");
}

/// A real fixture's DMX mode can be changed for several at once: they get that mode's
/// channels, a fixture that would overlap moves to a free address, and scenes keep it.
#[test]
fn fixtures_change_to_another_dmx_mode_together() {
    let mut engine = Engine::new(crate::generic_example());
    let real = lc_model::open_fixture_library::catalogue()
        .iter()
        .find(|real| real.key == "robe/robin-600e-spot")
        .expect("in the catalogue");
    let key = engine.add_real(real, 0);
    let ids: Vec<u32> = engine.order()[..2].to_vec();
    engine.swap_type(&ids, &key);
    let wider = &real.modes[1];
    engine.now += 2.0;
    engine.set_mode(&ids, &wider.0);
    for id in &ids {
        let fixture = engine.show.fixture(*id).expect("still there");
        assert_eq!(engine.show.footprint(fixture), wider.1);
        assert!(fixture.kind != key, "a type for the new mode");
    }
    let [first, second] = [ids[0], ids[1]].map(|id| engine.show.fixture(id).cloned().unwrap());
    let overlap = first.universe == second.universe
        && first.addr < second.addr + wider.1
        && second.addr < first.addr + wider.1;
    assert!(!overlap, "moved to a free address");
}

/// A light without motors is tilted by hand, from where its type aims it, never past
/// level; a moving head is left alone (it is aimed by pan and tilt in scenes).
#[test]
fn a_fixed_light_is_tilted_by_hand_and_a_moving_head_is_not() {
    let mut engine = Engine::new(crate::generic_example());
    let par = engine
        .show
        .fixtures
        .iter()
        .find(|f| {
            f.truss.is_some()
                && engine
                    .show
                    .fixture_type(&f.kind)
                    .is_some_and(|t| !t.pan_tilt && !t.haze)
        })
        .map(|f| f.id)
        .expect("a hanging par");
    let before = engine.show.fixed_tilt(engine.show.fixture(par).unwrap());
    engine.tilt_fixtures(&[par], 10.0);
    let fixture = engine.show.fixture(par).unwrap();
    assert_eq!(fixture.tilt, Some(before + 10.0));
    engine.tilt_fixtures(&[par], 500.0);
    assert_eq!(
        engine.show.fixture(par).unwrap().tilt,
        Some(lc_model::MAX_TILT)
    );

    let head = engine
        .show
        .fixtures
        .iter()
        .find(|f| {
            engine
                .show
                .fixture_type(&f.kind)
                .is_some_and(|t| t.pan_tilt)
        })
        .map(|f| f.id)
        .expect("a moving head");
    engine.tilt_fixtures(&[head], 10.0);
    assert_eq!(engine.show.fixture(head).unwrap().tilt, None);
}

#[test]
fn fixtures_pieces_artists_and_songs_are_renamed_and_undo_brings_the_old_name_back() {
    use crate::Named;
    let mut engine = Engine::new(crate::generic_example());
    let first_piece = engine.show.scenery[0].kind;
    let cases = [
        Named::Fixture(201),
        Named::Piece(0),
        Named::Artist(0),
        Named::Song(0, 0),
    ];
    for named in cases {
        let before = engine.name_of(named);
        engine.rename(named, "  Front left ");
        assert_eq!(engine.name_of(named), "Front left", "{named:?}");
        engine.undo();
        assert_eq!(engine.name_of(named), before, "{named:?}");
    }
    // A piece's own name goes into the file; without one it is called by its kind.
    engine.rename(Named::Piece(0), "Main deck");
    let back = Show::open(&engine.show.to_json()).unwrap();
    assert_eq!(back.scenery[0].name, "Main deck");
    assert_eq!(back.scenery[0].kind, first_piece);
    engine.rename(Named::Song(9, 9), "Nowhere");
    assert!(engine.message_is_error, "no such song");
}

#[test]
fn generic_spots_become_real_ones_in_place_and_keep_their_scenes() {
    let mut engine = Engine::new(crate::generic_example());
    let spots: Vec<u32> = engine
        .show
        .fixtures
        .iter()
        .filter(|f| f.kind == "spot")
        .map(|f| f.id)
        .collect();
    let starter = lc_model::starters()
        .into_iter()
        .find(|s| s.fixture.look == "spot")
        .unwrap();
    let before = engine.show.fixture(spots[0]).unwrap().clone();
    engine.make_real(&spots, starter.fixture, starter.mode);
    let after = engine.show.fixture(spots[0]).unwrap();
    assert!(engine.show.fixture_type(&after.kind).unwrap().ofl);
    assert_eq!(
        (after.x, after.truss.clone()),
        (before.x, before.truss.clone())
    );
    assert_eq!(
        engine.show.all_groups()[1].1,
        spots,
        "still the Spots group"
    );
    for id in &spots {
        let fixture = engine.show.fixture(*id).unwrap();
        let footprint = engine.show.footprint(fixture);
        assert!(
            engine
                .show
                .clash(Some(*id), fixture.universe, fixture.addr, footprint)
                .is_none()
        );
    }
}

#[test]
fn a_new_fixture_never_takes_the_number_of_a_swapped_one() {
    // The example's pars (401-404) are real ones now; a generic par must not be 401 again.
    let mut engine = Engine::new(Show::example());
    engine.add_fixture("par", Place::Floor(0.0, 0.0));
    let mut ids: Vec<u32> = engine.show.fixtures.iter().map(|f| f.id).collect();
    let count = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), count, "two fixtures share a number");
}
