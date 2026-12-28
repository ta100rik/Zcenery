use super::*;

#[test]
fn it_counts_beats_at_its_own_tempo() {
    let beat = OwnBeat::new(90.0, 4.0, 10.0);
    assert!((beat.beats(10.0) - 4.0).abs() < 1e-9);
    assert!((beat.beats(12.0) - 7.0).abs() < 1e-9);
}

#[test]
fn the_file_keeps_only_the_tempo() {
    let json = serde_json::to_string(&OwnBeat::new(90.0, 4.0, 10.0)).unwrap();
    assert_eq!(json, r#"{"bpm":90.0}"#);
}

#[test]
fn a_damaged_tempo_stays_playable() {
    let beat: OwnBeat = serde_json::from_str(r#"{"bpm":0}"#).unwrap();
    assert!((beat.bpm() - 30.0).abs() < 1e-9);
}
