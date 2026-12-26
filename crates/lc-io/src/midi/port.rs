//! Opens a USB MIDI device by its name, as a reading and a writing end.

use std::io;

use crate::midi::wing::Pipe;

/// Opens the first MIDI device whose name `is_wanted`.
///
/// # Errors
/// No such device is plugged in, or another program has it.
pub fn open(is_wanted: fn(&str) -> bool) -> io::Result<Pipe> {
    system::open(is_wanted)
}

fn not_plugged_in() -> io::Error {
    io::Error::new(io::ErrorKind::NotFound, "not plugged in")
}

/// The card number of the first sound card whose line `is_wanted`, from the text of
/// `/proc/asound/cards` (lines like ` 1 [Zcenery ]: USB-Audio - Zcenery Wing`).
#[cfg(any(target_os = "linux", test))]
pub fn card(cards: &str, is_wanted: fn(&str) -> bool) -> Option<u32> {
    cards
        .lines()
        .filter(|line| is_wanted(line))
        .find_map(|line| line.split_whitespace().next()?.parse().ok())
}

/// Linux: the device is a file (`/dev/snd/midiC*D0`), so the console needs no MIDI library.
#[cfg(target_os = "linux")]
mod system {
    use super::{Pipe, card, io, not_plugged_in};

    pub fn open(is_wanted: fn(&str) -> bool) -> io::Result<Pipe> {
        let cards = std::fs::read_to_string("/proc/asound/cards")?;
        let card = card(&cards, is_wanted).ok_or_else(not_plugged_in)?;
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(format!("/dev/snd/midiC{card}D0"))?;
        Ok((Box::new(file.try_clone()?), Box::new(file)))
    }
}

/// Windows and macOS: through the system's own MIDI service.
#[cfg(not(target_os = "linux"))]
mod system {
    use std::io::{self, Read, Write};
    use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
    use std::time::Duration;

    use midir::{Ignore, MidiIO, MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection};

    use super::{Pipe, not_plugged_in};
    use crate::midi::messages::Messages;

    /// Our name in the system's list of MIDI programs.
    const CLIENT: &str = "Zcenery Live";
    /// How often a silent device is looked for: the system doesn't say when it is unplugged.
    const STILL_THERE: Duration = Duration::from_secs(1);

    pub fn open(is_wanted: fn(&str) -> bool) -> io::Result<Pipe> {
        Ok((
            Box::new(Input::open(is_wanted)?),
            Box::new(Output::open(is_wanted)?),
        ))
    }

    /// The first port whose name `is_wanted`.
    fn find<Client: MidiIO>(client: &Client, is_wanted: fn(&str) -> bool) -> Option<Client::Port> {
        client
            .ports()
            .into_iter()
            .find(|port| client.port_name(port).is_ok_and(|name| is_wanted(&name)))
    }

    fn is_plugged_in(is_wanted: fn(&str) -> bool) -> bool {
        MidiInput::new(CLIENT).is_ok_and(|client| find(&client, is_wanted).is_some())
    }

    struct Input {
        messages: Receiver<Vec<u8>>,
        /// Received, but not read yet.
        waiting: Vec<u8>,
        is_wanted: fn(&str) -> bool,
        _connection: MidiInputConnection<()>,
    }

    impl Input {
        fn open(is_wanted: fn(&str) -> bool) -> io::Result<Self> {
            let mut client = MidiInput::new(CLIENT).map_err(io::Error::other)?;
            client.ignore(Ignore::TimeAndActiveSense);
            let port = find(&client, is_wanted).ok_or_else(not_plugged_in)?;
            let (send, messages) = channel();
            let connection = client
                .connect(
                    &port,
                    CLIENT,
                    move |_, message, ()| {
                        send.send(message.to_vec()).ok();
                    },
                    (),
                )
                .map_err(|err| io::Error::other(err.to_string()))?;
            Ok(Self {
                messages,
                waiting: Vec::new(),
                is_wanted,
                _connection: connection,
            })
        }

        /// Waits for the next message; None once the device is gone.
        fn next_message(&self) -> Option<Vec<u8>> {
            loop {
                match self.messages.recv_timeout(STILL_THERE) {
                    Ok(message) => return Some(message),
                    Err(RecvTimeoutError::Timeout) if is_plugged_in(self.is_wanted) => {}
                    Err(_) => return None,
                }
            }
        }
    }

    impl Read for Input {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.waiting.is_empty() {
                let Some(message) = self.next_message() else {
                    return Ok(0);
                };
                self.waiting = message;
            }
            let count = self.waiting.len().min(buf.len());
            buf[..count].copy_from_slice(&self.waiting[..count]);
            self.waiting.drain(..count);
            Ok(count)
        }
    }

    struct Output {
        connection: MidiOutputConnection,
        messages: Messages,
    }

    impl Output {
        fn open(is_wanted: fn(&str) -> bool) -> io::Result<Self> {
            let client = MidiOutput::new(CLIENT).map_err(io::Error::other)?;
            let port = find(&client, is_wanted).ok_or_else(not_plugged_in)?;
            let connection = client
                .connect(&port, CLIENT)
                .map_err(|err| io::Error::other(err.to_string()))?;
            Ok(Self {
                connection,
                messages: Messages::default(),
            })
        }
    }

    impl Write for Output {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            for message in self.messages.feed(bytes) {
                self.connection.send(&message).map_err(io::Error::other)?;
            }
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
}

#[cfg(test)]
#[path = "../../tests/midi/port.rs"]
mod tests;
