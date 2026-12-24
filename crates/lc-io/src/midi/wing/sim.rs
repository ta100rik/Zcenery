//! A wing in software: the programmer and fader modules of [`lc_wing`] on a perfect
//! bus, with faders that a motor moves and a hand can hold.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use lc_wing::bus::{KIND_FADERS, Msg};
use lc_wing::midi::{Command, Event, Reader};
use lc_wing::modules::module::{Module, Reply};
use lc_wing::modules::programmer::{Programmer, Route};
use lc_wing::update::{self, FlashError, Sink};
use lc_wing::{FADERS, StripKey, TOP};

use super::{Opener, Pipe};
use crate::lock;

/// A board's flash: the update area and what it runs.
#[derive(Default)]
struct Flash {
    area: Vec<u8>,
    running: Vec<u8>,
    broken: bool,
}

impl Sink for Flash {
    fn prepare(&mut self, size: u32) -> Result<(), FlashError> {
        self.area = vec![0xFF; size as usize];
        Ok(())
    }
    fn write(&mut self, offset: u32, data: &[u8]) -> Result<(), FlashError> {
        if self.broken {
            return Err(FlashError);
        }
        let at = offset as usize;
        self.area
            .get_mut(at..at + data.len())
            .ok_or(FlashError)?
            .copy_from_slice(data);
        Ok(())
    }
    fn install(&mut self) -> Result<(), FlashError> {
        // The board restarts into it and confirms it.
        self.running = std::mem::take(&mut self.area);
        Ok(())
    }
}

/// One fader module on the desk.
struct Desk {
    module: Module,
    faders: [u16; FADERS],
    touched: u8,
    keys: u16,
    receiver: Box<update::Receiver>,
    flash: Flash,
}

struct State {
    programmer: Programmer,
    receiver: Box<update::Receiver>,
    flash: Flash,
    /// From left to right as they sit on the desk.
    desk: Vec<Desk>,
    plugged: bool,
}

/// What a test (or a person) does with the simulated wing.
#[derive(Clone)]
pub struct SimWing {
    state: Arc<Mutex<State>>,
}

impl SimWing {
    /// Fader modules with these Pico serials, from left to right on the desk.
    #[must_use]
    pub fn new(serials: &[u64]) -> Self {
        let desk = serials
            .iter()
            .map(|serial| Desk {
                module: Module::new(*serial, KIND_FADERS),
                faders: [0; FADERS],
                touched: 0,
                keys: 0,
                receiver: Box::default(),
                flash: Flash::default(),
            })
            .collect();
        Self {
            state: Arc::new(Mutex::new(State {
                programmer: Programmer::new(),
                receiver: Box::default(),
                flash: Flash::default(),
                desk,
                plugged: true,
            })),
        }
    }

    /// Plugs it into the console: an opener for [`super::MidiWing::with`]. The wing
    /// runs a bus turn every millisecond while plugged in.
    #[must_use]
    pub fn opener(&self) -> Opener {
        let state = Arc::clone(&self.state);
        Box::new(move || {
            if !lock(&state).plugged {
                return Err(std::io::Error::other("unplugged"));
            }
            let (to_console, from_wing) = channel::<Vec<u8>>();
            let (to_wing, from_console) = channel::<Vec<u8>>();
            let state = Arc::clone(&state);
            std::thread::spawn(move || run(&state, &from_console, &to_console));
            let pipe: Pipe = (
                Box::new(ChanRead(from_wing, vec![])),
                Box::new(ChanWrite(to_wing)),
            );
            Ok(pipe)
        })
    }

    /// Pulls the USB cable (or puts it back).
    pub fn plug(&self, plugged: bool) {
        lock(&self.state).plugged = plugged;
    }

    /// Where fader `index` of desk module `module` is now.
    #[must_use]
    pub fn fader(&self, module: usize, index: usize) -> u16 {
        lock(&self.state).desk[module].faders[index]
    }

    /// A hand on fader `index` (it stays touched until [`Self::let_go`]) moves it.
    pub fn hold(&self, module: usize, index: usize, value: u16) {
        let mut state = lock(&self.state);
        let desk = &mut state.desk[module];
        desk.touched |= 1 << index;
        desk.faders[index] = value.min(TOP);
    }

    pub fn let_go(&self, module: usize, index: usize) {
        lock(&self.state).desk[module].touched &= !(1 << index);
    }

    /// Holds a key under fader `index` down (or lets it up).
    pub fn key(&self, module: usize, index: usize, key: StripKey, down: bool) {
        let bit = 1u16 << (index * 3 + usize::from(key.index()));
        let mut state = lock(&self.state);
        let keys = &mut state.desk[module].keys;
        *keys = if down { *keys | bit } else { *keys & !bit };
    }

    /// The firmware a desk module runs (empty: the one it came with).
    #[must_use]
    pub fn firmware(&self, module: usize) -> Vec<u8> {
        lock(&self.state).desk[module].flash.running.clone()
    }

    /// The firmware the programmer runs.
    #[must_use]
    pub fn programmer_firmware(&self) -> Vec<u8> {
        lock(&self.state).flash.running.clone()
    }

    /// A desk module whose flash can't be written.
    pub fn break_flash(&self, module: usize) {
        lock(&self.state).desk[module].flash.broken = true;
    }

    /// The light a module shows under fader `index`.
    #[must_use]
    pub fn light(&self, module: usize, index: usize, key: StripKey) -> u8 {
        lock(&self.state).desk[module].module.lights[index * 3 + usize::from(key.index())]
    }
}

fn run(state: &Mutex<State>, from_console: &Receiver<Vec<u8>>, to_console: &Sender<Vec<u8>>) {
    let mut reader = Reader::new();
    let mut buf = [0u8; 64];
    loop {
        let mut out = vec![];
        {
            let mut state = lock(state);
            if !state.plugged {
                return;
            }
            let mut send = |event: Event, out: &mut Vec<u8>| {
                let n = event.write(&mut buf);
                out.extend_from_slice(&buf[..n]);
            };
            while let Ok(bytes) = from_console.try_recv() {
                for byte in bytes {
                    match reader.command(byte) {
                        Some(Command::Update(step)) => {
                            for event in update(&mut state, step) {
                                send(event, &mut out);
                            }
                        }
                        Some(command) => {
                            if let Some(event) = state.programmer.command(&command) {
                                send(event, &mut out);
                            }
                        }
                        None => {}
                    }
                }
            }
            for event in turn(&mut state) {
                send(event, &mut out);
            }
            physics(&mut state);
        }
        if !out.is_empty() && to_console.send(out).is_err() {
            return;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// A firmware step, as the programmer's firmware handles it.
fn update(state: &mut State, step: update::Step) -> Vec<Event> {
    match state.programmer.route(step) {
        Route::Answer(reply) => vec![Event::Update(reply)],
        Route::Here(step) => {
            let State {
                receiver, flash, ..
            } = state;
            vec![Event::Update(receiver.step(flash, &step))]
        }
        Route::Bus(msg) => {
            let answer = state.desk.iter_mut().find_map(|desk| {
                let step = desk.module.update_step(&msg)?;
                let reply = desk.receiver.step(&mut desk.flash, &step);
                Some(Msg::Updated {
                    address: desk.module.address()?,
                    reply,
                })
            });
            match answer {
                Some(answer) => state.programmer.hear(&answer).iter().collect(),
                None => vec![state.programmer.update_missed()],
            }
        }
    }
}

/// One bus turn: the programmer's message, the modules' answers in slot order.
fn turn(state: &mut State) -> Vec<Event> {
    let State {
        programmer, desk, ..
    } = state;
    let msg = programmer.next_msg();
    let mut replies: Vec<Reply> = desk
        .iter_mut()
        .filter_map(|d| d.module.hear(&msg))
        .collect();
    replies.sort_by_key(|reply| reply.slot);
    // Two answers in the same Find slot collide: nobody is heard this round.
    let collision = replies
        .windows(2)
        .any(|pair| pair[0].slot == pair[1].slot && pair[0].slot > 0);
    let mut events = vec![];
    if !collision {
        for reply in &replies {
            events.extend(programmer.hear(&reply.msg).iter());
        }
    }
    if replies.is_empty()
        && matches!(msg, Msg::Ask { .. })
        && let Some(event) = programmer.missed()
    {
        events.push(event);
    }
    events
}

/// A millisecond of the hardware: the motors push the faders a hand isn't on.
fn physics(state: &mut State) {
    for desk in &mut state.desk {
        desk.module.sense(desk.faders, desk.touched, desk.keys);
        let power = desk.module.drive(1);
        for (at, power) in power.iter().enumerate() {
            if desk.touched & (1 << at) == 0 {
                let moved = i32::from(desk.faders[at]) + i32::from(*power) / 4;
                desk.faders[at] = u16::try_from(moved.clamp(0, i32::from(TOP))).unwrap_or(0);
            }
        }
    }
}

struct ChanRead(Receiver<Vec<u8>>, Vec<u8>);

impl std::io::Read for ChanRead {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.1.is_empty() {
            match self.0.recv() {
                Ok(bytes) => self.1 = bytes,
                Err(_) => return Ok(0),
            }
        }
        let n = buf.len().min(self.1.len());
        buf[..n].copy_from_slice(&self.1[..n]);
        self.1.drain(..n);
        Ok(n)
    }
}

struct ChanWrite(Sender<Vec<u8>>);

impl std::io::Write for ChanWrite {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0
            .send(buf.to_vec())
            .map_err(|_| std::io::Error::from(std::io::ErrorKind::BrokenPipe))?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
