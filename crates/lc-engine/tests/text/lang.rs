use super::*;

/// Every `tr("…")` with a word in it, in the engine and the screens.
fn used() -> Vec<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut out = vec![];
    // Every .rs file, in sub-folders too.
    let mut dirs = vec![
        root.join("src"),
        root.join("../lc-ui/src"),
        root.join("../lc-core/src"),
        root.join("../lc-store/src"),
        root.join("../lc-widgets/src"),
        root.join("../lc-io/src"),
    ];
    let mut files = vec![];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir).expect("source folder").flatten() {
            let path = entry.path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                files.push(path);
            }
        }
    }
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        // This file's own tests are not text on screen.
        let text = text.split("#[cfg(test)]").next().unwrap_or_default();
        for (i, _) in text
            .match_indices("tr(")
            .chain(text.match_indices("tx("))
            .chain(text.match_indices("trf("))
        {
            // `tr(` itself, not the end of `push_str(`; the text may be on the next line.
            let word = text[..i]
                .chars()
                .next_back()
                .is_some_and(|next| next.is_alphanumeric() || next == '_');
            let open = text[i..].find('(').unwrap_or(0) + 1;
            let rest = text[i + open..].trim_start();
            if let Some(literal_text) = rest.strip_prefix('"').and_then(literal)
                && !word
                && literal_text.chars().any(char::is_alphabetic)
            {
                out.push(literal_text);
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// The string literal at the start of `t` (after its opening quote), unescaped.
fn literal(token: &str) -> Option<String> {
    let mut out = String::new();
    let mut chars = token.chars();
    while let Some(char) = chars.next() {
        match char {
            '"' => return Some(out),
            '\\' => out.push(chars.next()?),
            other => out.push(other),
        }
    }
    None
}

#[test]
fn every_text_on_screen_has_dutch_and_no_line_is_left_over() {
    let dutch = table(include_str!("../../lang/nl.tsv"));
    let used = used();
    let missing: Vec<_> = used
        .iter()
        .filter(|text| !dutch.contains_key(text.as_str()))
        .collect();
    assert!(missing.is_empty(), "no Dutch yet for: {missing:#?}");
    let left: Vec<_> = dutch
        .keys()
        .filter(|key| !used.iter().any(|used_key| used_key == *key))
        .collect();
    assert!(
        left.is_empty(),
        "Dutch for text no longer on screen: {left:#?}"
    );
}

#[test]
fn dutch_from_the_table_and_unknown_text_stays_english() {
    let dutch = index("nl");
    assert_eq!(translate_in(dutch, "Settings"), "Instellingen");
    assert_eq!(translate_in(dutch, "Not in the table"), "Not in the table");
    assert_eq!(index("xx"), 0, "an unknown language is English");
    assert_eq!(translate_in(0, "Settings"), "Settings");
    assert_eq!(trf("{} of {} work", &[&2, &"5"]), "2 of 5 work");
}
