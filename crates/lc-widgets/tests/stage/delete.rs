use super::*;

/// Delete takes the selected fixtures first, else the selected piece; one undo each.
#[test]
fn delete_takes_the_selected_fixtures_else_the_selected_piece() {
    let mut engine = Engine::example();
    let mut stage = Stage::default();
    assert!(!stage.can_delete(&engine), "nothing selected");

    let two: Vec<u32> = engine.show.fixtures.iter().take(2).map(|f| f.id).collect();
    engine.select(two.clone());
    stage.delete_selected(&mut engine);
    assert!(two.iter().all(|id| engine.show.fixture(*id).is_none()));
    assert!(engine.programmer.selection.is_empty());
    engine.undo();
    assert!(two.iter().all(|id| engine.show.fixture(*id).is_some()));

    engine.now += 2.0;
    engine.programmer.selection.clear();
    let empty = engine
        .show
        .scenery
        .iter()
        .find(|piece| {
            !engine
                .show
                .fixtures
                .iter()
                .any(|f| f.truss.as_ref() == Some(&piece.id))
        })
        .map(|piece| piece.id.clone())
        .expect("a piece without fixtures");
    stage.piece = Some(empty.clone());
    stage.delete_selected(&mut engine);
    assert!(engine.show.piece(&empty).is_none());
    assert!(stage.piece.is_none());
}
