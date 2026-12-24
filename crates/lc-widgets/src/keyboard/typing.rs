//! What a tap on the on-screen keyboard types (D164), as the text field's own key events:
//! the shift and caps lock, a capital at the start of a sentence, two spaces for a full
//! stop.

use eframe::egui::{Event, Key, Modifiers};

/// Two taps on shift within this many seconds lock the capitals.
const DOUBLE_TAP: f64 = 0.4;

/// The shift key: off, one capital, or caps lock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shift {
    #[default]
    Off,
    Once,
    Locked,
}

#[derive(Debug, Default)]
pub struct Typist {
    shift: Shift,
    /// The next letter starts a sentence (the field was empty, or after ". ").
    sentence_start: bool,
    /// The last key was a letter or digit: a space now ends a word.
    in_word: bool,
    /// The last key was a space after a word, at this time (two spaces type ". ").
    space_after_word_at: Option<f64>,
    shift_tapped_at: Option<f64>,
}

impl Typist {
    /// A new text field got the keyboard. `empty`: its cursor stands at the very start.
    pub fn start(&mut self, empty: bool) {
        *self = Self {
            sentence_start: empty,
            ..Self::default()
        };
    }

    /// The letters show and type as capitals.
    #[must_use]
    pub fn capitals(&self) -> bool {
        self.shift != Shift::Off || self.sentence_start
    }

    #[must_use]
    pub const fn shift(&self) -> Shift {
        self.shift
    }

    /// A tap on shift: one capital; a quick second tap locks; a tap when on turns it off.
    pub fn tap_shift(&mut self, now: f64) {
        let quick = self
            .shift_tapped_at
            .is_some_and(|tapped| now - tapped < DOUBLE_TAP);
        self.shift = match self.shift {
            Shift::Once if quick => Shift::Locked,
            Shift::Off if !self.sentence_start => Shift::Once,
            _ => Shift::Off,
        };
        self.sentence_start = false;
        self.shift_tapped_at = Some(now);
    }

    /// A letter, digit or sign.
    pub fn type_text(&mut self, text: &str) -> Vec<Event> {
        let text = if self.capitals() {
            text.to_uppercase()
        } else {
            text.to_owned()
        };
        if self.shift == Shift::Once {
            self.shift = Shift::Off;
        }
        self.sentence_start = false;
        self.space_after_word_at = None;
        self.in_word = text.chars().all(char::is_alphanumeric);
        vec![Event::Text(text)]
    }

    /// The space bar. A second space right after a word types a full stop instead.
    pub fn type_space(&mut self, now: f64) -> Vec<Event> {
        let ended_word = std::mem::take(&mut self.in_word);
        if let Some(at) = self.space_after_word_at.take()
            && now - at < 1.5
        {
            self.sentence_start = true;
            return vec![press(Key::Backspace), Event::Text(". ".into())];
        }
        if ended_word {
            self.space_after_word_at = Some(now);
        }
        vec![Event::Text(" ".into())]
    }

    pub fn backspace(&mut self) -> Vec<Event> {
        self.space_after_word_at = None;
        vec![press(Key::Backspace)]
    }

    pub fn enter(&mut self) -> Vec<Event> {
        self.in_word = false;
        self.space_after_word_at = None;
        vec![press(Key::Enter)]
    }

    /// The cursor moves (a swipe on the space bar): what stands before it is unknown now.
    pub fn move_cursor(&mut self, key: Key) -> Vec<Event> {
        self.in_word = false;
        self.space_after_word_at = None;
        self.sentence_start = false;
        vec![press(key)]
    }
}

fn press(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

#[cfg(test)]
#[path = "../../tests/keyboard/typing.rs"]
mod tests;
