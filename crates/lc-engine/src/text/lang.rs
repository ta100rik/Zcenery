//! Text on screen in the console's language (D134). English is the key; each other language
//! is one table, `lang/<code>.tsv`: the English text, a tab, the translation. Text with no
//! translation yet stays English.

use std::collections::HashMap;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The languages, as (code, name in that language). English first.
pub const LANGS: [(&str, &str); 2] = [("en", "English"), ("nl", "Nederlands")];

static TABLES: LazyLock<[HashMap<&'static str, &'static str>; 2]> =
    LazyLock::new(|| [HashMap::new(), table(include_str!("../../lang/nl.tsv"))]);
static NOW: AtomicUsize = AtomicUsize::new(0);

/// A table file: one `English<TAB>translation` per line; `#` starts a note.
#[must_use]
pub fn table(text: &'static str) -> HashMap<&'static str, &'static str> {
    text.lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once('\t'))
        .collect()
}

/// Shows text in language `code` from now on; an unknown code means English.
pub fn set_lang(code: &str) {
    NOW.store(index(code), Ordering::Relaxed);
}

/// Where language `code` is in [`LANGS`]; English for an unknown code.
fn index(code: &str) -> usize {
    LANGS
        .iter()
        .position(|(lang_code, _)| *lang_code == code)
        .unwrap_or(0)
}

/// The language text is shown in now.
#[must_use]
pub fn lang() -> &'static str {
    LANGS[NOW.load(Ordering::Relaxed)].0
}

/// Marks text in a `const` list as text on screen: the list keeps the English, and the
/// place that shows it calls [`tr`].
#[must_use]
pub const fn tx(text: &'static str) -> &'static str {
    text
}

/// `s` in the language of the console.
#[must_use]
pub fn tr(text: &'static str) -> &'static str {
    translate_in(NOW.load(Ordering::Relaxed), text)
}

/// `s` with values (D134): each `{}` in the text (English and translated alike) takes the next
/// of `args`, in order.
#[must_use]
pub fn trf(text: &'static str, args: &[&dyn std::fmt::Display]) -> String {
    let mut out = String::new();
    let mut args = args.iter();
    let mut parts = tr(text).split("{}");
    out.push_str(parts.next().unwrap_or_default());
    for part in parts {
        if let Some(arg) = args.next() {
            out.push_str(&arg.to_string());
        }
        out.push_str(part);
    }
    out
}

/// "1 fixture" or "5 fixtures", in the language of the console.
#[must_use]
pub fn fixtures(count: usize) -> String {
    if count == 1 {
        tr("1 fixture").to_owned()
    } else {
        trf("{} fixtures", &[&count])
    }
}

fn translate_in(language: usize, text: &'static str) -> &'static str {
    TABLES[language].get(text).copied().unwrap_or(text)
}

#[cfg(test)]
#[path = "../../tests/text/lang.rs"]
mod tests;
