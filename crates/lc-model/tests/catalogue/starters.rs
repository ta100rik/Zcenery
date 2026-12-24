//! Tests: the real fixtures the library shows first.

use super::*;

#[test]
fn every_pick_is_in_the_built_in_catalogue_in_a_mode_that_dims() {
    let found = starters();
    assert_eq!(
        found.len(),
        PICKS.len(),
        "a pick is missing from the catalogue"
    );
    for starter in found {
        let kind = starter.fixture.to_type(starter.mode);
        let layout = kind.map.unwrap_or_default();
        assert!(
            layout.contains('D'),
            "{} has no dimmer",
            starter.fixture.key
        );
        assert!(
            ["Moving heads", "Static", "Effects"].contains(&starter.category),
            "{}",
            starter.category
        );
        assert_eq!(kind.pan_tilt, starter.category == "Moving heads");
    }
}
