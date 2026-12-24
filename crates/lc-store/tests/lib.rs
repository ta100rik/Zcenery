#[test]
fn studio_keeps_its_data_where_each_system_wants_it_d175() {
    let env = |name: &str| match name {
        "HOME" => Some("/home/dj".into()),
        "APPDATA" => Some("C:\\Users\\dj\\AppData\\Roaming".into()),
        _ => None,
    };
    assert_eq!(
        super::data_root("linux", env),
        Some("/home/dj/.local/share/zcenery".into())
    );
    assert_eq!(
        super::data_root("macos", env),
        Some("/home/dj/Library/Application Support/Zcenery".into())
    );
    assert_eq!(
        super::data_root("windows", env),
        Some(std::path::PathBuf::from("C:\\Users\\dj\\AppData\\Roaming").join("Zcenery"))
    );
    assert_eq!(super::data_root("windows", |_| None), None);
}

#[test]
fn a_store_studio_keeps_its_data_outside_appdata() {
    let env = |name: &str| (name == "USERPROFILE").then(|| "C:\\Users\\dj".into());
    assert_eq!(
        super::msix_data_root(env),
        Some(std::path::PathBuf::from("C:\\Users\\dj").join("Zcenery Studio"))
    );
}

#[test]
fn a_store_studio_takes_the_older_data_along_once() {
    let folder = tmp("msix-data").root;
    let (old, new) = (folder.join("old"), folder.join("Zcenery"));
    std::fs::create_dir_all(old.join("shows")).unwrap();
    std::fs::create_dir_all(old.join("live")).unwrap();
    std::fs::write(old.join("shows/Gig.zhow"), "first").unwrap();
    std::fs::write(old.join("live/zcenery-live.iso"), "big").unwrap();

    copy_data_once(&old, &new).unwrap();
    std::fs::write(old.join("shows/Gig.zhow"), "second").unwrap();
    copy_data_once(&old, &new).unwrap();

    let copied = std::fs::read_to_string(new.join("shows/Gig.zhow")).unwrap();
    assert_eq!(copied, "first");
    assert!(!new.join("live").exists());
    std::fs::remove_dir_all(folder).ok();
}

use super::*;

fn tmp(name: &str) -> FileStore {
    let dir = std::env::temp_dir().join(format!("zcenery-test-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    FileStore::at(dir)
}

#[test]
fn save_list_load_delete() {
    let store = tmp("files");
    store.save(Place::Internal, "Gig", "{}").unwrap();
    assert_eq!(store.shows(Place::Internal), ["Gig"]);
    assert_eq!(store.load(Place::Internal, "Gig").unwrap(), "{}");
    store.delete(Place::Internal, "Gig").unwrap();
    assert!(store.shows(Place::Internal).is_empty());
}

#[test]
fn old_scene_shows_still_open_and_blocks_are_apart() {
    let store = tmp("blocks");
    let dir = store.dir(Place::Internal).unwrap();
    std::fs::create_dir_all(&dir).unwrap();
    let old = r#"{"format":"zcenery-show","version":1,"name":"Old"}"#;
    std::fs::write(dir.join("Old.zcene"), old).unwrap();
    store
        .save_block(
            Place::Internal,
            "Warm wash",
            "zcene",
            r#"{"format":"zcenery-zcene"}"#,
        )
        .unwrap();
    store
        .save_block(Place::Internal, "The Openers", "zinger", "{}")
        .unwrap();
    store.save(Place::Internal, "Gig", "{}").unwrap();
    assert_eq!(store.shows(Place::Internal), ["Gig", "Old"]);
    assert_eq!(store.load(Place::Internal, "Old").unwrap(), old);
    assert_eq!(
        store.blocks(Place::Internal),
        [
            ("The Openers".into(), "zinger".into()),
            ("Warm wash".into(), "zcene".into())
        ]
    );
    assert!(dir.join("Gig.zhow").exists());
}

#[test]
fn keeps_the_newest_versions() {
    let store = tmp("versions");
    for i in 0..VERSIONS + 3 {
        store
            .autosave("Gig", &format!("2027-04-27T10:{i:02}:00Z"), &i.to_string())
            .unwrap();
    }
    let list = store.versions("Gig");
    assert_eq!(list.len(), VERSIONS);
    assert_eq!(list[0].0, "2027-04-27 10:22:00");
    assert_eq!(
        std::fs::read_to_string(&list[0].1).unwrap(),
        (VERSIONS + 2).to_string()
    );
}

#[test]
fn settings_text_round_trip() {
    let store = tmp("settings");
    assert_eq!(store.settings_text(), None);
    store.save_settings_text("{\"screens\":1}");
    assert_eq!(store.settings_text().as_deref(), Some("{\"screens\":1}"));
}
