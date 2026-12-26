use super::*;

#[test]
fn a_file_that_is_no_model_is_refused() {
    assert!(read(b"").is_none());
    assert!(read(b"glTF").is_none());
    assert!(read(b"not a model file, but long enough to look at").is_none());
}

#[test]
fn a_file_that_stops_halfway_is_refused() {
    let whole = include_bytes!("../assets/gear.glb");
    assert!(read(whole).is_some());
    assert!(read(&whole[..whole.len() / 2]).is_none());
}
