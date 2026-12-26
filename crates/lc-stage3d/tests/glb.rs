use super::*;

const fn any(_: &str) -> bool {
    true
}

#[test]
fn a_file_that_is_no_model_is_refused() {
    assert!(read(b"", any).is_none());
    assert!(read(b"glTF", any).is_none());
    assert!(read(b"not a model file, but long enough to look at", any).is_none());
}

#[test]
fn a_file_that_stops_halfway_is_refused() {
    let whole = include_bytes!("../assets/gear.glb");
    assert!(read(whole, any).is_some());
    assert!(read(&whole[..whole.len() / 2], any).is_none());
}

#[test]
fn only_the_models_that_are_asked_for_are_read() {
    let gear = include_bytes!("../assets/gear.glb");
    let models = read(gear, |name| name == "par").expect("a model file");
    assert_eq!(models.keys().collect::<Vec<_>>(), ["par"]);
}
