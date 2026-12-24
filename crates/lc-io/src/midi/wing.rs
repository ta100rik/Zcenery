//! The fader wing over USB MIDI (M9, D19, D24): the console side of [`lc_wing::midi`], as
//! the engine loop's [`WingPort`].
//!
//! The wing's programmer shows up as a class-compliant USB MIDI device named "Zcenery", so
//! no driver is needed: the port is read and written as a file (`/dev/snd/midiC*D0`).
//! A thread reads it; when the wing is unplugged it looks again every
//! two seconds. [`sim`] is a whole wing in software, running the very code of the
//! firmware, for the tests and for trying the console without the hardware.

use std::collections::VecDeque;
use std::io::{self, Read, Write};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use lc_core::WingPort;
use lc_engine::tx;
use lc_wing::midi::{Command, Event, Reader};
use lc_wing::update::{CHUNK, Fail, Reply, Step, Target, crc32};

use crate::lock;

/// What the wing's USB name contains.
pub const NAME: &str = "Zcenery";

/// How the reading thread reaches the wing: a reading and a writing end.
pub type Pipe = (Box<dyn Read + Send>, Box<dyn Write + Send>);
/// Opens the wing, or says why not.
pub type Opener = Box<dyn FnMut() -> io::Result<Pipe> + Send>;

#[derive(Default)]
struct Shared {
    events: VecDeque<Event>,
    /// Answers to firmware update steps (D193), for [`MidiWing::update`].
    replies: VecDeque<Reply>,
    writer: Option<Box<dyn Write + Send>>,
}

/// Why a firmware update stopped. The wing keeps its old firmware in every case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateError {
    /// No wing on the USB cable.
    NoWing,
    /// The wing stopped answering.
    NoAnswer,
    /// The wing said no.
    Failed(Fail),
}

impl UpdateError {
    /// In English; the screens translate it.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::NoWing => tx("No wing found"),
            Self::NoAnswer => tx("The wing stopped answering"),
            Self::Failed(Fail::TooBig) => tx("The firmware is too big"),
            Self::Failed(Fail::Order) => tx("The update got out of step"),
            Self::Failed(Fail::Flash) => tx("Writing the flash failed"),
            Self::Failed(Fail::Crc) => tx("The firmware arrived damaged"),
            Self::Failed(Fail::NoModule) => tx("That module is not on the wing"),
            Self::Failed(Fail::NoAnswer) => tx("The module stopped answering"),
        }
    }
}

impl std::fmt::Display for UpdateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.text())
    }
}

/// The wing as the engine's [`WingPort`].
#[derive(Clone, Default)]
pub struct MidiWing {
    shared: Arc<Mutex<Shared>>,
}

impl MidiWing {
    /// Looks for the real wing (USB MIDI "Zcenery") and keeps looking while it is not there.
    #[must_use]
    pub fn start() -> Self {
        Self::with(Box::new(open_alsa), Duration::from_secs(2))
    }

    /// The wing behind `open`, tried again `every` while it fails.
    #[must_use]
    pub fn with(mut open: Opener, every: Duration) -> Self {
        let wing = Self::default();
        let shared = Arc::clone(&wing.shared);
        std::thread::spawn(move || {
            loop {
                if let Ok((mut read, mut write)) = open() {
                    let mut ask = [0u8; 64];
                    let n = Command::AskModules.write(&mut ask);
                    if write
                        .write_all(&ask[..n])
                        .and_then(|()| write.flush())
                        .is_ok()
                    {
                        lock(&shared).writer = Some(write);
                        listen(&mut *read, &shared);
                    }
                    let mut shared = lock(&shared);
                    shared.writer = None;
                    // Gone: the console forgets every module.
                    shared
                        .events
                        .push_back(Event::Modules(lc_wing::midi::Modules::default()));
                }
                // Nobody holds the wing any more: the thread ends with the console.
                if Arc::strong_count(&shared) == 1 {
                    return;
                }
                std::thread::sleep(every);
            }
        });
        wing
    }
}

fn listen(read: &mut dyn Read, shared: &Mutex<Shared>) {
    let mut reader = Reader::new();
    let mut buf = [0u8; 256];
    while let Ok(count) = read.read(&mut buf) {
        if count == 0 {
            return;
        }
        let mut shared = lock(shared);
        for byte in &buf[..count] {
            match reader.event(*byte) {
                Some(Event::Update(reply)) => shared.replies.push_back(reply),
                Some(event) => shared.events.push_back(event),
                None => {}
            }
        }
    }
}

impl MidiWing {
    fn write(&self, commands: &[Command]) -> bool {
        let mut bytes = Vec::with_capacity(commands.len() * 6);
        let mut buf = [0u8; 64];
        for command in commands {
            let n = command.write(&mut buf);
            bytes.extend_from_slice(&buf[..n]);
        }
        let mut shared = lock(&self.shared);
        let Some(writer) = shared.writer.as_mut() else {
            return false;
        };
        if writer
            .write_all(&bytes)
            .and_then(|()| writer.flush())
            .is_err()
        {
            shared.writer = None;
            return false;
        }
        true
    }

    /// Sends one step and waits up to `wait` for its answer.
    fn ask(&self, step: Step, wait: Duration) -> Result<Reply, UpdateError> {
        self.ask_for(step, wait, |_| true)
    }

    /// Like [`Self::ask`], skipping answers `fits` says are not for this step (a late
    /// answer to a chunk that was sent again).
    fn ask_for(
        &self,
        step: Step,
        wait: Duration,
        fits: impl Fn(&Reply) -> bool,
    ) -> Result<Reply, UpdateError> {
        lock(&self.shared).replies.clear();
        if !self.write(&[Command::Update(step)]) {
            return Err(UpdateError::NoWing);
        }
        let start = std::time::Instant::now();
        while start.elapsed() < wait {
            if let Some(reply) = lock(&self.shared).replies.pop_front()
                && fits(&reply)
            {
                return Ok(reply);
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        Err(UpdateError::NoAnswer)
    }

    /// Puts new firmware on the programmer or one fader module (D193). `progress` hears
    /// how many bytes are there of how many. Blocks until the board installed it (it
    /// restarts into it and confirms itself; if it can't, it goes back to the old one) or
    /// the update failed (the old firmware stays).
    ///
    /// # Errors
    ///
    /// When there is no wing, it stops answering, or it refuses the image.
    pub fn update(
        &self,
        target: Target,
        image: &[u8],
        progress: &mut dyn FnMut(usize, usize),
    ) -> Result<(), UpdateError> {
        let result = self.send_image(target, image, progress);
        if result.is_err() {
            let _ = self.ask(Step::Abort, Duration::from_millis(500));
        }
        result
    }

    fn send_image(
        &self,
        target: Target,
        image: &[u8],
        progress: &mut dyn FnMut(usize, usize),
    ) -> Result<(), UpdateError> {
        let size = u32::try_from(image.len()).map_err(|_| UpdateError::Failed(Fail::TooBig))?;
        let begin = Step::Begin {
            target,
            size,
            crc: crc32(0, image),
        };
        // Erasing the update area takes a few seconds.
        match self.ask(begin, Duration::from_secs(15))? {
            Reply::Ready { next: 0 } => {}
            Reply::Failed(fail) => return Err(UpdateError::Failed(fail)),
            _ => return Err(UpdateError::Failed(Fail::Order)),
        }
        let mut offset = 0;
        while offset < image.len() {
            let part = &image[offset..image.len().min(offset + CHUNK)];
            let mut data = [0u8; CHUNK];
            data[..part.len()].copy_from_slice(part);
            let step = Step::Chunk {
                offset: offset as u32,
                len: part.len() as u8,
                data,
            };
            let mut tries = 0;
            let reply = loop {
                // An answer for a chunk before this one is a late one: not this chunk's.
                let fits = |reply: &Reply| !matches!(reply, Reply::Ready { next } if (*next as usize) <= offset);
                match self.ask_for(step, Duration::from_secs(2), fits) {
                    Err(UpdateError::NoAnswer) if tries < 3 => tries += 1,
                    other => break other?,
                }
            };
            match reply {
                Reply::Ready { next } if next as usize == offset + part.len() => {
                    offset += part.len();
                }
                Reply::Failed(fail) => return Err(UpdateError::Failed(fail)),
                _ => return Err(UpdateError::Failed(Fail::Order)),
            }
            progress(offset, image.len());
        }
        match self.ask(Step::End, Duration::from_secs(10))? {
            Reply::Done => Ok(()),
            Reply::Failed(fail) => Err(UpdateError::Failed(fail)),
            Reply::Ready { .. } => Err(UpdateError::Failed(Fail::Order)),
        }
    }
}

impl WingPort for MidiWing {
    fn connected(&self) -> bool {
        lock(&self.shared).writer.is_some()
    }

    fn events(&mut self) -> Vec<Event> {
        lock(&self.shared).events.drain(..).collect()
    }

    fn send(&mut self, commands: &[Command]) {
        let mut bytes = Vec::with_capacity(commands.len() * 6);
        let mut buf = [0u8; 64];
        for command in commands {
            let n = command.write(&mut buf);
            bytes.extend_from_slice(&buf[..n]);
        }
        let mut shared = lock(&self.shared);
        if let Some(writer) = shared.writer.as_mut()
            && writer
                .write_all(&bytes)
                .and_then(|()| writer.flush())
                .is_err()
        {
            shared.writer = None;
        }
    }
}

/// The card number of the first sound card whose name has [`NAME`] in it, from the text
/// of `/proc/asound/cards` (lines like ` 1 [Zcenery ]: USB-Audio - Zcenery Wing`).
#[must_use]
pub fn card(cards: &str) -> Option<u32> {
    cards
        .lines()
        .filter(|line| line.contains(NAME))
        .find_map(|line| line.split_whitespace().next()?.parse().ok())
}

fn open_alsa() -> io::Result<Pipe> {
    let cards = std::fs::read_to_string("/proc/asound/cards")?;
    let card = card(&cards).ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no wing"))?;
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(format!("/dev/snd/midiC{card}D0"))?;
    Ok((Box::new(file.try_clone()?), Box::new(file)))
}

pub mod sim;

#[cfg(test)]
#[path = "../../tests/midi/wing.rs"]
mod tests;
