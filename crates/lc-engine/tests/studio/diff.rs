use super::*;

#[test]
fn every_kind_of_change_gets_a_line() {
    let before = crate::generic_example();
    let mut after = before.clone();
    assert!(changes(&before, &after).is_empty());
    after.fixtures[0].addr += 50;
    after.fixtures[1].rot = 90.0;
    let gone = after.fixtures.remove(2).name;
    after.room.width += 2.0;
    let artist = after.lineup.artists[0].name.clone();
    let song = after.lineup.artists[0].songs[0].name.clone();
    let scene = after.lineup.artists[0].songs[0].scenes[0].name.clone();
    after.lineup.artists[0].songs[0].scenes[0].fade += 1.0;
    let lines: Vec<String> = changes(&before, &after)
        .into_iter()
        .map(|change| change.text)
        .collect();
    let has = |text: &str| lines.iter().any(|line| line.contains(text));
    assert!(has("patch"), "{lines:?}");
    assert!(has("turned to 90°"), "{lines:?}");
    assert!(has(&format!("Removed {gone}")), "{lines:?}");
    assert!(has("Room is now"), "{lines:?}");
    assert!(
        has(&format!("{artist} › {song} › scene {scene} changed")),
        "{lines:?}"
    );
    assert_eq!(lines.len(), 5, "{lines:?}");
}
