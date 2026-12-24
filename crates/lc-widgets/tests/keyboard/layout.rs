use super::*;

#[test]
fn every_page_has_rows_and_a_way_back() {
    for page in [
        Page::Letters,
        Page::Symbols,
        Page::MoreSymbols,
        Page::Numbers,
    ] {
        let rows = page.rows();
        assert!(rows.len() >= 4, "{page:?}");
        let keys: Vec<KeyAction> = rows.iter().flatten().map(|key| key.action).collect();
        assert!(keys.contains(&KeyAction::Backspace), "{page:?}");
        let other_page = keys
            .iter()
            .any(|action| matches!(action, KeyAction::Page(to) if *to != page));
        assert!(other_page, "{page:?}");
    }
    let top: Vec<&str> = Page::Letters.rows()[0]
        .iter()
        .map(|key| key.more[0])
        .collect();
    assert_eq!(top.concat(), "1234567890");
}
