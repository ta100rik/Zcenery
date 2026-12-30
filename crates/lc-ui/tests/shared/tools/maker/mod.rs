use super::*;

fn maker() -> Maker {
    Maker {
        part_index: 0,
        step: 3,
        open: Open::Step,
        genre: Ingredient::Movement,
        company: Company::Together,
        is_playing: true,
    }
}

#[test]
fn an_open_step_stands_still_and_a_change_plays() {
    let mut maker = maker();
    maker.open_step(1);
    assert!(!maker.is_playing);
    maker.open_change_to(2);
    assert!(maker.is_playing && maker.step == 2);
    maker.open_order();
    assert!(maker.is_playing && maker.step == 2);
}

#[test]
fn lights_are_aimed_only_while_their_step_stands_still() {
    let mut maker = maker();
    assert!(!maker.is_making_a_position());
    maker.open_step(1);
    assert!(maker.is_making_a_position());
    maker.genre = Ingredient::Colour;
    assert!(!maker.is_making_a_position());
}

#[test]
fn what_is_open_is_always_a_step_there_is() {
    let mut maker = maker();
    maker.stay_within(4);
    assert_eq!(maker.step, 3);
    maker.stay_within(2);
    assert_eq!(maker.step, 1);
}
