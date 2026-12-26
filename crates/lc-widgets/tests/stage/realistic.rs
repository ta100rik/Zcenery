use super::*;
use lc_stage3d::Model;

fn example_frame(stage: &Stage, engine: &Engine) -> Frame {
    let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(1600.0, 900.0));
    frame(stage, &Cam::new(stage, rect), engine, rect)
}

fn count(frame: &Frame, model: Model) -> usize {
    let is_model = |thing: &&Thing| thing.shape == Shape::Model(model);
    frame.things.iter().filter(is_model).count()
}

#[test]
fn every_fixture_and_performer_of_the_show_is_there() {
    let engine = Engine::example();
    let frame = example_frame(&Stage::default(), &engine);
    let heads = |fixture: &&lc_model::Fixture| {
        let fixture_type = engine.show.fixture_type(&fixture.kind);
        fixture_type.is_some_and(|fixture_type| fixture_type.pan_tilt)
    };
    let moving = engine.show.fixtures.iter().filter(heads).count();
    assert_eq!(count(&frame, Model::Head), moving);
    assert_eq!(count(&frame, Model::Singer), 1);
}

#[test]
fn the_selected_piece_has_an_outline() {
    let engine = Engine::example();
    let outlined = |stage: &Stage| {
        let frame = example_frame(stage, &engine);
        frame
            .things
            .iter()
            .filter(|thing| thing.outline.is_some())
            .count()
    };
    assert_eq!(outlined(&Stage::default()), 0);
    let selected = Stage {
        piece: Some(engine.show.scenery[0].id.clone()),
        ..Stage::default()
    };
    assert!(outlined(&selected) > 0);
}
