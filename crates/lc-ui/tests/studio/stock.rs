use super::*;

#[test]
fn the_search_finds_every_word_in_any_case() {
    assert!(matches("", "Moving head spot"));
    assert!(matches("spot", "Moving head Spot"));
    assert!(matches("head SPOT", "Moving head spot"));
    assert!(!matches("wash spot", "Moving head spot"));
}
