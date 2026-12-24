use super::*;

fn commit(id: &str, key: &str) -> Commit {
    Commit {
        id: id.into(),
        parents: vec![],
        author: String::new(),
        key: key.into(),
        time: "2026-12-20T11:20:00Z".into(),
        note: "Save".into(),
        sig: String::new(),
        show: String::new(),
    }
}

#[test]
fn a_version_shows_when_it_was_saved_and_whether_it_is_signed_d175() {
    assert_eq!(when("2026-12-20T11:20:00Z"), "2026-12-20 11:20");
    assert_eq!(signed(&commit("a", "")), Signed::No);
}

#[test]
fn a_version_without_an_author_says_nobody() {
    let unsigned = commit("a", "");
    assert_eq!(author_name(&unsigned), "Nobody (no key)");
    let by_dana = Commit {
        author: "Dana".into(),
        ..commit("b", "key")
    };
    assert_eq!(author_name(&by_dana), "Dana");
}

#[test]
fn the_history_on_a_stick_is_in_its_shows_folder_when_it_is_there() {
    let usb = std::env::temp_dir().join(format!("zcenery-stick-{}", std::process::id()));
    let shows = usb.join("shows");
    std::fs::create_dir_all(&shows).unwrap();
    assert!(!stick_has(&shows, "Gala"));
    std::fs::create_dir_all(shows.join("Gala.zhistory")).unwrap();
    assert!(stick_has(&shows, "Gala"));
    std::fs::remove_dir_all(&usb).unwrap();
}
