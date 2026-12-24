use super::*;

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("zcenery-history-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn every_save_is_a_commit_with_its_show_d175() {
    let dir = folder("save");
    let history = History::of(&dir, "Gig");
    assert!(history.newest().is_none());
    let first = history
        .add(History::draft("{\"v\":1}", &[], "10:00", "Save"))
        .unwrap();
    let second = history
        .add(
            History::draft_for(
                "{\"v\":2}",
                std::slice::from_ref(&first.id),
                "10:05",
                "Store",
                "Lisa",
                &"ab".repeat(32),
            )
            .sig("sig"),
        )
        .unwrap();
    assert_eq!(history.log().len(), 2);
    assert_eq!(history.newest().as_ref(), Some(&second));
    assert_eq!(history.show(&first.id).unwrap(), "{\"v\":1}");
    assert_eq!(second.author, "Lisa");
    assert_ne!(
        second.id,
        History::draft(
            "{\"v\":2}",
            std::slice::from_ref(&first.id),
            "10:05",
            "Store"
        )
        .id()
        .to_owned(),
        "the author is part of the id"
    );
    // A show changed after it was committed shows.
    std::fs::write(
        dir.join("Gig.zhistory/shows")
            .join(format!("{}.zhow", first.id)),
        "{\"v\":9}",
    )
    .unwrap();
    assert!(history.show(&first.id).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn two_copies_edited_apart_keep_both_versions_d175() {
    let (stick, console) = (folder("stick"), folder("console"));
    let on_stick = History::of(&stick, "Gig");
    let start = on_stick
        .add(History::draft("base", &[], "09:00", "Save"))
        .unwrap();
    let on_console = History::of(&console, "Gig");
    assert_eq!(on_console.bring_in(&on_stick).unwrap(), 1);
    let here = on_console
        .add(History::draft(
            "console edit",
            std::slice::from_ref(&start.id),
            "10:00",
            "Store",
        ))
        .unwrap();
    let there = on_stick
        .add(History::draft(
            "studio edit",
            std::slice::from_ref(&start.id),
            "10:30",
            "Save",
        ))
        .unwrap();
    assert_eq!(on_console.bring_in(&on_stick).unwrap(), 1);
    assert_eq!(on_console.bring_in(&on_stick).unwrap(), 0, "only once");
    let ids: Vec<String> = on_console
        .log()
        .into_iter()
        .map(|commit| commit.id)
        .collect();
    assert_eq!(ids, [start.id, here.id, there.id.clone()]);
    assert_eq!(on_console.newest().unwrap().id, there.id);
    let _ = std::fs::remove_dir_all(&stick);
    let _ = std::fs::remove_dir_all(&console);
}

#[test]
fn an_authors_key_signs_the_commit_and_anyone_can_check_it_d175() {
    let dir = folder("signed");
    let key = lc_io::keys::make(&dir.join("data"), "Lisa").unwrap();
    let draft = History::draft_for("show", &[], "12:00", "Save", &key.name, &key.public());
    let signature = key.sign(draft.id().as_bytes());
    let commit = History::of(&dir, "Gig").add(draft.sig(&signature)).unwrap();
    assert!(lc_io::keys::check(
        &commit.key,
        commit.id.as_bytes(),
        &commit.sig
    ));
    let mut forged = commit.clone();
    forged.author = "Sam".to_owned();
    forged.id = id_of(&forged);
    assert!(!lc_io::keys::check(
        &forged.key,
        forged.id.as_bytes(),
        &forged.sig
    ));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_forged_or_damaged_line_is_left_out_d175() {
    let dir = folder("forged");
    let history = History::of(&dir, "Gig");
    let real = history
        .add(History::draft("x", &[], "09:00", "Save"))
        .unwrap();
    let mut forged = real.clone();
    forged.author = "Someone else".to_owned();
    let mut log = std::fs::OpenOptions::new()
        .append(true)
        .open(dir.join("Gig.zhistory").join(LOG))
        .unwrap();
    writeln!(log, "{}", serde_json::to_string(&forged).unwrap()).unwrap();
    writeln!(log, "not json").unwrap();
    assert_eq!(history.log(), [real]);
    let _ = std::fs::remove_dir_all(&dir);
}
