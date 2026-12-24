use super::*;

#[test]
fn other_peoples_files_can_be_reported() {
    let file = json!({ "owners": ["mia"] });
    assert!(can_report(&file, Some("sam")));
    assert!(can_report(&file, None));
}

#[test]
fn your_own_files_and_the_examples_cannot_be_reported() {
    assert!(!can_report(
        &json!({ "owners": ["mia", "sam"] }),
        Some("sam")
    ));
    assert!(!can_report(&json!({ "seed": true, "owners": [] }), None));
}

#[test]
fn the_rules_open_in_studios_language() {
    let server = "https://zcenery.nl";
    assert_eq!(
        rules_address(server, "nl"),
        "https://zcenery.nl/nl/legal/library-rules.html"
    );
    assert_eq!(
        rules_address(server, "en"),
        "https://zcenery.nl/legal/library-rules.html"
    );
}
