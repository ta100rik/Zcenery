use super::*;

#[test]
fn lists_backups_newest_first_with_their_shows() {
    let root = std::env::temp_dir().join(format!("zcenery-restore-{}", std::process::id()));
    std::fs::remove_dir_all(&root).ok();
    for (backup, shows) in [
        ("2026-12-19 10.00.00", vec!["Club", "Podium"]),
        ("2026-12-20 09.00.00", vec!["Club"]),
        (".new", vec!["Half"]),
    ] {
        let dir = root.join("backups").join(backup);
        std::fs::create_dir_all(&dir).unwrap();
        for show in shows {
            std::fs::write(dir.join(format!("{show}.zhow")), "{}").unwrap();
        }
        std::fs::write(dir.join("notes.txt"), "not a show").unwrap();
    }
    let list = backups(&root);
    assert_eq!(list.len(), 2, "the half-made .new isn't offered");
    assert_eq!(list[0].name, "2026-12-20 09.00.00");
    let names: Vec<&str> = list[1]
        .shows
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(names, ["Club", "Podium"]);
    assert!(backups(&root.join("nothing")).is_empty());
    std::fs::remove_dir_all(&root).ok();
}
