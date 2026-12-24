//! Wing keys and the command line (`101 thru 106 @ 50`, `group 3`, `store 4` …).

use crate::tr;
use crate::trf;
use lc_model::Attribute;

use crate::{Arm, Engine};

/// A key on the wing or the on-screen wing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Digit(u8),
    Dot,
    Thru,
    Plus,
    At,
    Full,
    Group,
    Enter,
    Backspace,
    Store,
    Update,
    Delete,
    Clear,
    Undo,
    Highlight,
    Next,
    Prev,
    PageUp,
    PageDown,
}

/// What the command line asks for.
#[derive(Debug, PartialEq)]
enum Cmd {
    Select(Vec<u32>, Option<f64>),
    Group(usize),
    StoreGroup(usize),
    Store(usize),
    Delete(usize),
}

fn parse(text: &str) -> Option<Cmd> {
    let typed = text.trim().to_lowercase();
    let words: Vec<&str> = typed.split_whitespace().collect();
    let num = |word: &str| word.parse::<usize>().ok();
    match words.as_slice() {
        ["store", "group"] => Some(Cmd::StoreGroup(0)),
        ["store", "group", n] => num(n).filter(|number| *number > 0).map(Cmd::StoreGroup),
        ["group", n] => num(n)
            .filter(|number| *number > 0)
            .map(|number| Cmd::Group(number - 1)),
        ["store", n] => num(n)
            .filter(|number| *number > 0)
            .map(|number| Cmd::Store(number - 1)),
        ["delete", n] => num(n)
            .filter(|number| *number > 0)
            .map(|number| Cmd::Delete(number - 1)),
        _ => {
            let (sel, val) = typed
                .split_once('@')
                .map_or((typed.as_str(), None), |(first, rest)| {
                    (first, Some(rest.trim()))
                });
            let val = match val {
                None => None,
                Some("full") => Some(100.0),
                Some(value) => Some(value.parse::<f64>().ok()?),
            };
            let mut ids = vec![];
            for part in sel.split('+') {
                let part = part.trim();
                if part.is_empty() {
                    continue;
                }
                if let Some((first, rest)) = part.split_once("thru") {
                    let (first, last): (u32, u32) =
                        (first.trim().parse().ok()?, rest.trim().parse().ok()?);
                    let (low, high) = (first.min(last), first.max(last));
                    ids.extend(low..=high);
                } else {
                    ids.push(part.parse().ok()?);
                }
            }
            (!ids.is_empty() || val.is_some()).then_some(Cmd::Select(ids, val))
        }
    }
}

impl Engine {
    /// One key press.
    pub fn key(&mut self, key: Key) {
        match key {
            Key::Digit(digit) => self
                .programmer
                .command_line
                .push(char::from(b'0' + digit.min(9))),
            Key::Dot => self.programmer.command_line.push('.'),
            Key::Thru => self.programmer.command_line.push_str(" thru "),
            Key::At => self.programmer.command_line.push_str(" @ "),
            Key::Plus => self.programmer.command_line.push_str(" + "),
            Key::Full => {
                self.programmer.command_line.push_str(" @ 100");
                self.enter();
            }
            Key::Group => {
                self.programmer.command_line = if self.programmer.armed == Some(Arm::Store) {
                    "store group ".into()
                } else {
                    "group ".into()
                };
            }
            Key::Backspace => {
                let typed = self.programmer.command_line.trim_end();
                let cut = ["thru", "group", "store", "delete", "@", "+"]
                    .iter()
                    .find(|word| typed.ends_with(*word))
                    .map_or_else(
                        || typed.char_indices().last().map_or(0, |(i, _)| i),
                        |word| typed.len() - word.len(),
                    );
                self.programmer.command_line.truncate(cut);
                let length = self.programmer.command_line.trim_end().len();
                self.programmer.command_line.truncate(length);
                if !self.programmer.command_line.is_empty()
                    && !self
                        .programmer
                        .command_line
                        .ends_with(|letter: char| letter.is_ascii_digit())
                {
                    self.programmer.command_line.push(' ');
                }
                if self.programmer.command_line.is_empty() {
                    self.programmer.armed = None;
                }
            }
            Key::Enter => self.enter(),
            Key::Store => {
                self.programmer.armed = Some(Arm::Store);
                self.programmer.command_line = "store ".into();
                self.say(tr("Store: press a scene's Go key, or type its number and Enter (Enter alone: a new scene)"));
            }
            Key::Delete => {
                self.programmer.armed = Some(Arm::Delete);
                self.programmer.command_line = "delete ".into();
                self.warn(tr("Delete: type the scene's number and Enter"));
            }
            Key::Update => self.scene_update_now(),
            Key::Clear => self.clear(),
            Key::Undo => self.undo(),
            Key::Highlight => {
                self.programmer.highlight = !self.programmer.highlight;
                let message = if self.programmer.highlight {
                    "Highlight on: selected fixtures in open white"
                } else {
                    "Highlight off"
                };
                self.say(message);
            }
            Key::Next => self.step(1),
            Key::Prev => self.step(-1),
            Key::PageUp => self.wing_turn(1),
            Key::PageDown => self.wing_turn(-1),
        }
    }

    /// Runs the command line.
    pub fn enter(&mut self) {
        let text = std::mem::take(&mut self.programmer.command_line);
        let arm = self.programmer.armed.take();
        let text = match (arm, text.trim()) {
            // Store, Enter: the programmer as a new scene of the current song (D119).
            (Some(Arm::Store), "store") => return self.scene_store_at(usize::MAX),
            (Some(Arm::Delete), "delete") => {
                return self.say(tr("Command cleared"));
            }
            (_, other) => other.to_owned(),
        };
        if text.is_empty() {
            return;
        }
        match parse(&text) {
            Some(Cmd::Group(group)) => self.group(group),
            Some(Cmd::StoreGroup(n)) => self.store_group(n),
            // The faders hold the current song's scenes (D119): numbers are scenes.
            Some(Cmd::Store(i)) => self.scene_store_at(i),
            Some(Cmd::Delete(i)) => self.scene_delete(i),
            Some(Cmd::Select(ids, val)) => {
                let known: Vec<u32> = ids
                    .into_iter()
                    .filter(|id| self.show.fixture(*id).is_some())
                    .collect();
                if !known.is_empty() {
                    self.programmer.selection = known;
                } else if self.programmer.selection.is_empty() || val.is_none() {
                    return self.warn(&trf("No fixture with that number: {}", &[&text]));
                }
                let count = self.programmer.selection.len();
                if let Some(value) = val {
                    self.undo_push();
                    let ids = self.programmer.selection.clone();
                    self.set_attr(&ids, Attribute::Dim, value);
                    self.say(&trf("{} fixtures at {} %", &[&count, &value]));
                } else {
                    self.say(&trf("{} fixtures selected", &[&count]));
                }
            }
            None => self.warn(&trf(
                "Don't understand \"{}\". Try 101 thru 106 @ 50",
                &[&text],
            )),
        }
    }
}

#[cfg(test)]
#[path = "../../tests/playback/keys.rs"]
mod tests;
