use super::*;

#[test]
fn bounces_are_ignored_and_a_steady_press_counts() {
    let mut keys = Debounce::default();
    for raw in [1, 0, 1, 0, 1, 1, 1, 1] {
        assert_eq!(keys.scan(raw), 0);
    }
    assert_eq!(keys.scan(1), 1);
    for _ in 0..4 {
        assert_eq!(keys.scan(0), 1);
    }
    assert_eq!(keys.scan(0), 0);
}
