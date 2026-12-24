use super::*;

#[test]
fn opens_a_show_from_the_prototype() {
    let header = Header::read(r#"{"format":"zcenery-show","version":1,"name":"Gig","scenery":[]}"#);
    assert_eq!(header.map(|header| header.name), Ok("Gig".into()));
}

#[test]
fn refuses_a_newer_show() {
    let header = Header::read(r#"{"format":"zcenery-show","version":2}"#);
    assert_eq!(header, Err(OpenError::TooNew(2)));
}

#[test]
fn refuses_other_files() {
    for text in [
        r#"{"format":"other","version":1}"#,
        r#"{"version":1}"#,
        "[1,2]",
        r#"{"format":"zcenery-show","version":0}"#,
    ] {
        assert_eq!(Header::read(text), Err(OpenError::NotAShow), "{text}");
    }
}

#[test]
fn refuses_damaged_text() {
    assert_eq!(Header::read("{\"format\":"), Err(OpenError::NotJson));
}
