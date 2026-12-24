//! The pages of keys of the on-screen keyboard (D164): letters, two pages of signs
//! and a number pad for number fields. A key held down offers more: the digits on the
//! top row, accents on the vowels, signs on the full stop.

/// What a key does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyAction {
    /// Types this text (a capital when shift is on).
    Character(&'static str),
    Shift,
    Backspace,
    Space,
    Enter,
    /// Shows another page.
    Page(Page),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyCap {
    pub action: KeyAction,
    /// How wide, in normal keys.
    pub width: f32,
    /// What the key offers when held down; the first is picked when the finger stays put.
    pub more: &'static [&'static str],
}

impl KeyCap {
    const fn character(text: &'static str) -> Self {
        Self {
            action: KeyAction::Character(text),
            width: 1.0,
            more: more_for(text),
        }
    }

    const fn wide(action: KeyAction, width: f32) -> Self {
        Self {
            action,
            width,
            more: &[],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Letters,
    /// ?123: digits and the common signs.
    Symbols,
    /// =\<: the rarer signs.
    MoreSymbols,
    /// A number field: digits only, big.
    Numbers,
}

impl Page {
    /// The rows of keys of this page.
    #[must_use]
    pub fn rows(self) -> Vec<Vec<KeyCap>> {
        match self {
            Self::Letters => letter_rows(),
            Self::Symbols => sign_rows(
                ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"],
                ["@", "#", "€", "_", "&", "-", "+", "(", ")", "/"],
                ["*", "\"", "'", ":", ";", "!", "?"],
                Self::MoreSymbols,
            ),
            Self::MoreSymbols => sign_rows(
                ["~", "`", "|", "•", "√", "π", "÷", "×", "¶", "∆"],
                ["£", "$", "¥", "^", "°", "=", "{", "}", "\\", "%"],
                ["©", "®", "™", "[", "]", "<", ">"],
                Self::Symbols,
            ),
            Self::Numbers => number_rows(),
        }
    }
}

fn characters(texts: &[&'static str]) -> Vec<KeyCap> {
    texts.iter().map(|text| KeyCap::character(text)).collect()
}

fn letter_rows() -> Vec<Vec<KeyCap>> {
    let mut third = vec![KeyCap::wide(KeyAction::Shift, 1.5)];
    third.extend(characters(&["z", "x", "c", "v", "b", "n", "m"]));
    third.push(KeyCap::wide(KeyAction::Backspace, 1.5));
    vec![
        characters(&["q", "w", "e", "r", "t", "y", "u", "i", "o", "p"]),
        characters(&["a", "s", "d", "f", "g", "h", "j", "k", "l"]),
        third,
        bottom_row(),
    ]
}

/// A page of signs: two full rows, a third with a page key and backspace, the bottom row.
fn sign_rows(
    first: [&'static str; 10],
    second: [&'static str; 10],
    third: [&'static str; 7],
    other: Page,
) -> Vec<Vec<KeyCap>> {
    let mut third_row = vec![KeyCap::wide(KeyAction::Page(other), 1.5)];
    third_row.extend(characters(&third));
    third_row.push(KeyCap::wide(KeyAction::Backspace, 1.5));
    vec![
        characters(&first),
        characters(&second),
        third_row,
        letters_bottom_row(),
    ]
}

/// The bottom row with ABC in front, back to the letters.
fn letters_bottom_row() -> Vec<KeyCap> {
    let mut bottom = bottom_row();
    bottom[0] = KeyCap::wide(KeyAction::Page(Page::Letters), 1.5);
    bottom
}

/// ?123 (or ABC), comma, space, full stop, enter.
fn bottom_row() -> Vec<KeyCap> {
    vec![
        KeyCap::wide(KeyAction::Page(Page::Symbols), 1.5),
        KeyCap::character(","),
        KeyCap::wide(KeyAction::Space, 5.0),
        KeyCap::character("."),
        KeyCap::wide(KeyAction::Enter, 1.5),
    ]
}

fn number_rows() -> Vec<Vec<KeyCap>> {
    let mut first = characters(&["1", "2", "3"]);
    first.push(KeyCap::character("-"));
    let mut second = characters(&["4", "5", "6"]);
    second.push(KeyCap::character("."));
    let mut third = characters(&["7", "8", "9"]);
    third.push(KeyCap::wide(KeyAction::Backspace, 1.0));
    vec![
        first,
        second,
        third,
        vec![
            KeyCap::wide(KeyAction::Page(Page::Letters), 1.0),
            KeyCap::character("0"),
            KeyCap::wide(KeyAction::Enter, 2.0),
        ],
    ]
}

/// What a held key offers: its digit on the top row, accents, more signs.
const fn more_for(text: &str) -> &'static [&'static str] {
    match text.as_bytes() {
        b"q" => &["1"],
        b"w" => &["2"],
        b"e" => &["3", "é", "è", "ë", "ê", "€"],
        b"r" => &["4"],
        b"t" => &["5"],
        b"y" => &["6", "ij", "ý", "ÿ"],
        b"u" => &["7", "ü", "ú", "ù", "û"],
        b"i" => &["8", "ï", "í", "ì", "î"],
        b"o" => &["9", "ö", "ó", "ò", "ô", "ø"],
        b"p" => &["0"],
        b"a" => &["á", "à", "ä", "â", "å", "æ"],
        b"s" => &["ß", "$"],
        b"c" => &["ç"],
        b"n" => &["ñ"],
        b"." => &["?", "!", ":", ";", "'", "\"", "-", "@", "/"],
        b"," => &[";", "'"],
        b"-" => &["_", "–"],
        b"0" => &["°"],
        _ => &[],
    }
}

#[cfg(test)]
#[path = "../../tests/keyboard/layout.rs"]
mod tests;
