use super::*;

fn texts(events: &[Event]) -> String {
    events
        .iter()
        .map(|event| match event {
            Event::Text(text) => text.clone(),
            Event::Key {
                key: Key::Backspace,
                ..
            } => "<".into(),
            _ => "?".into(),
        })
        .collect()
}

#[test]
fn a_sentence_starts_with_a_capital_and_two_spaces_end_it() {
    let mut typist = Typist::default();
    typist.start(true);
    assert!(typist.capitals());
    assert_eq!(texts(&typist.type_text("f")), "F");
    assert!(!typist.capitals());
    assert_eq!(texts(&typist.type_text("x")), "x");
    assert_eq!(texts(&typist.type_space(1.0)), " ");
    assert_eq!(texts(&typist.type_space(1.2)), "<. ");
    assert!(typist.capitals());
}

#[test]
fn shift_once_locks_on_a_double_tap() {
    let mut typist = Typist::default();
    typist.start(false);
    typist.tap_shift(0.0);
    assert_eq!(typist.shift(), Shift::Once);
    assert_eq!(texts(&typist.type_text("a")), "A");
    assert_eq!(typist.shift(), Shift::Off);
    typist.tap_shift(1.0);
    typist.tap_shift(1.2);
    assert_eq!(typist.shift(), Shift::Locked);
    assert_eq!(texts(&typist.type_text("b")), "B");
    assert_eq!(texts(&typist.type_text("c")), "C");
    typist.tap_shift(3.0);
    assert_eq!(typist.shift(), Shift::Off);
}

#[test]
fn two_spaces_after_moving_the_cursor_stay_two_spaces() {
    let mut typist = Typist::default();
    typist.start(false);
    typist.type_text("a");
    typist.move_cursor(Key::ArrowLeft);
    assert_eq!(texts(&typist.type_space(1.0)), " ");
    assert_eq!(texts(&typist.type_space(1.2)), " ");
}
