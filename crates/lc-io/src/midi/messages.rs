//! Cuts a stream of MIDI bytes into whole messages. Linux takes the bytes as they come;
//! Windows and macOS want each message on its own.
#![cfg_attr(
    target_os = "linux",
    allow(dead_code, reason = "only the tests use it there")
)]

const SYSEX_START: u8 = 0xF0;
const SYSEX_END: u8 = 0xF7;

/// Collects bytes until a message is whole.
#[derive(Debug, Default)]
pub struct Messages {
    unfinished: Vec<u8>,
}

impl Messages {
    /// Adds bytes; gives the messages that are whole now. Bytes before the first status
    /// byte belong to no message and are dropped.
    pub fn feed(&mut self, bytes: &[u8]) -> Vec<Vec<u8>> {
        bytes.iter().filter_map(|byte| self.push(*byte)).collect()
    }

    fn push(&mut self, byte: u8) -> Option<Vec<u8>> {
        let starts_message = byte >= 0x80 && byte != SYSEX_END;
        if starts_message {
            self.unfinished.clear();
        } else if self.unfinished.is_empty() {
            return None;
        }
        self.unfinished.push(byte);
        self.is_whole()
            .then(|| std::mem::take(&mut self.unfinished))
    }

    fn is_whole(&self) -> bool {
        let status = self.unfinished[0];
        if status == SYSEX_START {
            return self.unfinished.last() == Some(&SYSEX_END);
        }
        self.unfinished.len() == length(status)
    }
}

/// How many bytes a message with this status byte has (SysEx has no fixed length).
const fn length(status: u8) -> usize {
    match status {
        0xC0..=0xDF | 0xF1 | 0xF3 => 2,
        0x80..=0xBF | 0xE0..=0xEF | 0xF2 => 3,
        _ => 1,
    }
}

#[cfg(test)]
#[path = "../../tests/midi/messages.rs"]
mod tests;
