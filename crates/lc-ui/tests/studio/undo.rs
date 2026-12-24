#[test]
fn times_read_as_seconds_minutes_or_hours_d194() {
    assert_eq!(super::ago(12.4), "12 s ago");
    assert_eq!(super::ago(185.0), "3 min ago");
    assert_eq!(super::ago(7300.0), "2 h ago");
}
