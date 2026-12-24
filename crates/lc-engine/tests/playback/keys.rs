use super::*;

#[test]
fn parses_the_command_line() {
    assert_eq!(
        parse("101 thru 103 @ 50"),
        Some(Cmd::Select(vec![101, 102, 103], Some(50.0)))
    );
    assert_eq!(
        parse("103 thru 101"),
        Some(Cmd::Select(vec![101, 102, 103], None))
    );
    assert_eq!(
        parse("101 + 201 @ full"),
        Some(Cmd::Select(vec![101, 201], Some(100.0)))
    );
    assert_eq!(parse("@ 0"), Some(Cmd::Select(vec![], Some(0.0))));
    assert_eq!(parse("group 3"), Some(Cmd::Group(2)));
    assert_eq!(parse("store 4"), Some(Cmd::Store(3)));
    assert_eq!(parse("store group"), Some(Cmd::StoreGroup(0)));
    assert_eq!(parse("store group 8"), Some(Cmd::StoreGroup(8)));
    assert_eq!(parse("delete 2"), Some(Cmd::Delete(1)));
    for bad in ["hello", "101 thru", "@ x", "group 0", "store 0"] {
        assert_eq!(parse(bad), None, "{bad}");
    }
}

#[test]
fn keys_build_the_command() {
    let mut engine = Engine::new(crate::generic_example());
    for key in [
        Key::Digit(1),
        Key::Digit(0),
        Key::Digit(1),
        Key::Thru,
        Key::Digit(1),
        Key::Digit(0),
        Key::Digit(3),
        Key::At,
    ] {
        engine.key(key);
    }
    assert_eq!(engine.programmer.command_line, "101 thru 103 @ ");
    engine.key(Key::Digit(5));
    engine.key(Key::Digit(0));
    engine.key(Key::Enter);
    assert_eq!(engine.programmer.selection, [101, 102, 103]);
    assert_eq!(engine.programmer.values[&102].dim, Some(50.0));
    engine.key(Key::Full);
    assert_eq!(engine.programmer.values[&102].dim, Some(100.0));
}

#[test]
fn backspace_takes_whole_words() {
    let mut engine = Engine::new(crate::generic_example());
    for key in [
        Key::Digit(1),
        Key::Thru,
        Key::Digit(2),
        Key::Backspace,
        Key::Backspace,
    ] {
        engine.key(key);
    }
    assert_eq!(engine.programmer.command_line, "1");
    engine.key(Key::Store);
    engine.key(Key::Group);
    assert_eq!(engine.programmer.command_line, "store group ");
    engine.key(Key::Backspace);
    assert_eq!(engine.programmer.command_line, "store ");
}
