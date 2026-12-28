use super::beats_text;

#[test]
fn a_cycle_reads_as_beats() {
    assert_eq!(beats_text(1.0), "1 beat");
    assert_eq!(beats_text(0.5), "½ beats");
    assert_eq!(beats_text(4.0), "4 beats");
    assert_eq!(beats_text(4.0 / 3.0), "1.33 beats");
}
