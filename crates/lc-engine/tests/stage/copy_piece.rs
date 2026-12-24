//! Tests: copying a truss with the fixtures hanging on it.

use crate::{Engine, Key};
use lc_model::{PieceKind, TrussSide};

/// The example show's truss "p1", with one of its fixtures on a leg, turned and coloured.
fn truss_with_fixtures() -> Engine {
    let mut engine = Engine::new(crate::generic_example());
    let first = engine
        .show
        .fixtures
        .iter_mut()
        .find(|fixture| fixture.truss.as_deref() == Some("p1"))
        .expect("the example's truss p1 has fixtures");
    first.side = TrussSide::Left;
    first.y = 1.5;
    first.rot = 90.0;
    first.tag = Some([255, 0, 0]);
    engine
}

fn on_piece(engine: &Engine, piece_id: &str) -> Vec<lc_model::Fixture> {
    engine
        .show
        .fixtures
        .iter()
        .filter(|fixture| fixture.truss.as_deref() == Some(piece_id))
        .cloned()
        .collect()
}

#[test]
fn a_copied_truss_brings_its_fixtures_in_the_same_spots() {
    let mut engine = truss_with_fixtures();
    let originals = on_piece(&engine, "p1");
    let copy = engine.copy_piece_with_fixtures("p1").unwrap();
    let copies = on_piece(&engine, &copy);
    assert_eq!(engine.show.piece(&copy).unwrap().kind, PieceKind::Truss);
    assert_eq!(copies.len(), originals.len());
    for (original, copied) in originals.iter().zip(&copies) {
        assert_eq!(copied.kind, original.kind);
        assert!((copied.along_truss - original.along_truss).abs() < 1e-9);
        assert_eq!(copied.side, original.side);
        assert!((copied.y - original.y).abs() < 1e-9);
        assert!((copied.rot - original.rot).abs() < 1e-9);
        assert_eq!(copied.tag, original.tag);
    }
}

#[test]
fn copied_fixtures_get_free_addresses_and_are_selected() {
    let mut engine = truss_with_fixtures();
    let copy = engine.copy_piece_with_fixtures("p1").unwrap();
    let copies = on_piece(&engine, &copy);
    for fixture in &copies {
        let footprint = engine.show.footprint(fixture);
        let clash = engine
            .show
            .clash(Some(fixture.id), fixture.universe, fixture.addr, footprint);
        assert!(clash.is_none(), "{} overlaps another fixture", fixture.name);
    }
    let ids: Vec<u32> = copies.iter().map(|fixture| fixture.id).collect();
    assert_eq!(engine.programmer.selection, ids);
}

#[test]
fn one_undo_takes_the_whole_copy_away() {
    let mut engine = truss_with_fixtures();
    let (pieces, fixture_count) = (engine.show.scenery.len(), engine.show.fixtures.len());
    engine.copy_piece_with_fixtures("p1").unwrap();
    engine.key(Key::Undo);
    assert_eq!(engine.show.scenery.len(), pieces);
    assert_eq!(engine.show.fixtures.len(), fixture_count);
}

#[test]
fn a_piece_without_fixtures_is_copied_alone() {
    let mut engine = Engine::new(crate::generic_example());
    let deck = engine.add_piece(PieceKind::Deck, 0.0, 0.0);
    let fixture_count = engine.show.fixtures.len();
    let copy = engine.copy_piece_with_fixtures(&deck).unwrap();
    assert_ne!(copy, deck);
    assert_eq!(engine.show.fixtures.len(), fixture_count);
    assert!(engine.copy_piece_with_fixtures("not there").is_none());
}

#[test]
fn a_copied_truss_stands_a_metre_away_not_on_top() {
    let mut engine = Engine::new(crate::generic_example());
    let original = engine.show.piece("p1").unwrap().clone();
    let copy = engine.copy_piece_with_fixtures("p1").unwrap();
    let copied = engine.show.piece(&copy).unwrap();
    let apart = (copied.x - original.x).hypot(copied.z - original.z);
    assert!(apart >= 1.0 - 1e-9, "only {apart} m apart");
}

#[test]
fn pasting_again_never_puts_a_truss_on_top_of_another() {
    let mut engine = Engine::new(crate::generic_example());
    let mut last = "p1".to_owned();
    for _ in 0..3 {
        last = engine.copy_piece_with_fixtures(&last).unwrap();
    }
    let trusses: Vec<&lc_model::Piece> = engine
        .show
        .scenery
        .iter()
        .filter(|piece| piece.kind == PieceKind::Truss)
        .collect();
    for (index, first) in trusses.iter().enumerate() {
        for second in &trusses[index + 1..] {
            let apart = (first.x - second.x).hypot(first.z - second.z);
            assert!(
                apart >= 0.5,
                "{} and {} stand on one spot",
                first.id,
                second.id
            );
        }
    }
}
