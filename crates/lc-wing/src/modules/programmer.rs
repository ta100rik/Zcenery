//! What the programmer module does between the bus and USB MIDI, without the hardware: it
//! finds modules, gives them addresses, asks each in turn, turns what changed into MIDI
//! [`Event`]s for the console and the console's [`Command`]s into motor targets and lights.
//!
//! Strips are numbered by bus address: module `a` has strips `4a` to `4a + 3`. Bus order is
//! the order modules were found, not where they sit; the console learns where each sits
//! (a key press on each, left to right) and keeps that by the modules' ids.

use crate::bus::{FREE, KIND_FADERS, KIND_KEYS, Msg};
use crate::midi::{Command, Event, Kind, Module, Modules};
use crate::update::{Fail, Reply, Step, Target};
use crate::{FADERS, KEYS, MODULES, StripKey, VERSION};

/// A fader must move this far (of 16383) before the console hears of it.
pub const JITTER: u16 = 24;
/// Asks without an answer before a module counts as gone.
pub const GONE: u8 = 50;
/// Every this many asks, look for new modules.
pub const FIND_EVERY: u16 = 200;

#[derive(Clone, Copy, Debug)]
struct Slot {
    serial: u64,
    kind: u8,
    faders: [u16; FADERS],
    touched: u8,
    keys: u16,
    missed: u8,
    heard: bool,
}

/// Events for the console from one answer: at most every fader, touch and key once.
pub struct Out {
    pub events: [Option<Event>; 2 * FADERS + KEYS + 2],
    n: usize,
}

impl Out {
    const fn new() -> Self {
        Self {
            events: [None; 2 * FADERS + KEYS + 2],
            n: 0,
        }
    }
    fn push(&mut self, event: Event) {
        if let Some(place) = self.events.get_mut(self.n) {
            *place = Some(event);
            self.n += 1;
        }
    }
    pub fn iter(&self) -> impl Iterator<Item = Event> + '_ {
        self.events.iter().take(self.n).flatten().copied()
    }
}

/// Where a firmware update step goes (D193).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// To the programmer's own update.
    Here(Step),
    /// Over the bus to a module; its [`Msg::Updated`] comes back through [`Programmer::hear`].
    Bus(Msg),
    /// Answer the console right away.
    Answer(Reply),
}

/// The programmer.
pub struct Programmer {
    /// A firmware update in progress: None, the programmer itself (`None` inside), or a module.
    update: Option<Option<u8>>,
    slots: [Option<Slot>; MODULES],
    motors: [[u16; FADERS]; MODULES],
    lights: [[u8; KEYS]; MODULES],
    /// Addresses to hand out next (several modules can answer one Find).
    give: [Option<(u64, u8)>; MODULES],
    next: usize,
    asks: u16,
    round: u8,
    /// The module asked last, whose answer is awaited.
    waiting: Option<usize>,
}

impl Default for Programmer {
    fn default() -> Self {
        Self::new()
    }
}

impl Programmer {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            update: None,
            slots: [None; MODULES],
            motors: [[FREE; FADERS]; MODULES],
            lights: [[0; KEYS]; MODULES],
            give: [None; MODULES],
            next: 0,
            asks: 0,
            round: 0,
            waiting: None,
        }
    }

    /// The modules as the console hears of them.
    #[must_use]
    pub fn modules(&self) -> Modules {
        let mut out = Modules {
            version: VERSION,
            count: 0,
            list: [None; MODULES],
        };
        // Gaps (a module unplugged) stay, so strip numbers don't shift.
        let last = self
            .slots
            .iter()
            .rposition(|slot| slot.is_some_and(|slot| slot.heard))
            .map_or(0, |at| at + 1);
        out.count = last as u8;
        // Only modules that answered at their address: before that an update or a motor
        // order for them would go nowhere.
        for (place, slot) in out.list.iter_mut().zip(&self.slots) {
            *place = slot.filter(|slot| slot.heard).map(|slot| Module {
                kind: if slot.kind == KIND_KEYS {
                    Kind::Keys
                } else {
                    Kind::Faders
                },
                id: slot.serial & ((1 << 35) - 1),
            });
        }
        out
    }

    /// The next message to send on the bus. If it is an [`Msg::Ask`], the module's answer
    /// (or [`Programmer::missed`]) comes next; after [`Msg::Find`], wait the slots out.
    pub fn next_msg(&mut self) -> Msg {
        if let Some((serial, address)) = self.give.iter_mut().find_map(Option::take) {
            return Msg::Address { serial, address };
        }
        self.asks = self.asks.wrapping_add(1);
        let known: usize = self.slots.iter().flatten().count();
        if known == 0 || self.asks.is_multiple_of(FIND_EVERY) {
            self.round = self.round.wrapping_add(1);
            return Msg::Find { round: self.round };
        }
        for _ in 0..MODULES {
            let at = self.next;
            self.next = (self.next + 1) % MODULES;
            if self.slots[at].is_some() {
                self.waiting = Some(at);
                return Msg::Ask {
                    address: at as u8,
                    motors: self.motors[at],
                    lights: self.lights[at],
                };
            }
        }
        Msg::Find { round: self.round }
    }

    /// The module asked last did not answer in time. Gives the new module list when it
    /// counts as gone.
    pub fn missed(&mut self) -> Option<Event> {
        let at = self.waiting.take()?;
        let slot = self.slots[at].as_mut()?;
        slot.missed += 1;
        if slot.missed < GONE {
            return None;
        }
        self.slots[at] = None;
        self.motors[at] = [FREE; FADERS];
        Some(Event::Modules(self.modules()))
    }

    /// An answer on the bus; gives what the console should hear.
    pub fn hear(&mut self, msg: &Msg) -> Out {
        let mut out = Out::new();
        match *msg {
            Msg::Here { serial, kind } => {
                if let Some(at) = self
                    .slots
                    .iter()
                    .position(|slot| slot.is_some_and(|s| s.serial == serial))
                {
                    // A module that restarted: give it its old address back.
                    self.queue(serial, at as u8);
                } else if let Some(at) = self.slots.iter().position(Option::is_none) {
                    self.slots[at] = Some(Slot {
                        serial,
                        kind,
                        faders: [0; FADERS],
                        touched: 0,
                        keys: 0,
                        missed: 0,
                        heard: false,
                    });
                    self.queue(serial, at as u8);
                    // The console hears of it once it answers at its address (below): an
                    // update sent before the address reached it would go nowhere.
                }
            }
            Msg::State {
                address,
                faders,
                touched,
                keys,
            } => {
                let at = usize::from(address);
                self.waiting = None;
                // Its first answer: it has its address, so now the console hears of it.
                let first = self
                    .slots
                    .get(at)
                    .copied()
                    .flatten()
                    .is_some_and(|s| !s.heard);
                if let Some(slot) = self.slots.get_mut(at).and_then(Option::as_mut) {
                    slot.heard = true;
                }
                if first {
                    out.push(Event::Modules(self.modules()));
                }
                let Some(slot) = self.slots.get_mut(at).and_then(Option::as_mut) else {
                    return out;
                };
                slot.missed = 0;
                slot.heard = true;
                let base = (at * FADERS) as u8;
                for (index, (&now, was)) in faders.iter().zip(slot.faders.iter_mut()).enumerate() {
                    let strip = base + index as u8;
                    let touch_bit = 1 << index;
                    if (touched ^ slot.touched) & touch_bit != 0 {
                        out.push(Event::Touch {
                            strip,
                            on: touched & touch_bit != 0,
                        });
                        // A hand on the fader: the console's target is let go.
                        if touched & touch_bit != 0 {
                            self.motors[at][index] = FREE;
                        }
                    }
                    if slot.kind == KIND_FADERS && (first || now.abs_diff(*was) >= JITTER) {
                        *was = now;
                        out.push(Event::Fader { strip, value: now });
                    }
                }
                slot.touched = touched;
                let changed = keys ^ slot.keys;
                for key in 0..KEYS {
                    if changed & (1 << key) != 0 {
                        let (strip, which) = (base + (key / 3) as u8, (key % 3) as u8);
                        if let Some(which) = StripKey::from_index(which) {
                            out.push(Event::Key {
                                strip,
                                key: which,
                                down: keys & (1 << key) != 0,
                            });
                        }
                    }
                }
                slot.keys = keys;
            }
            Msg::Updated { address, reply } if self.update == Some(Some(address)) => {
                if !matches!(reply, Reply::Ready { .. }) {
                    self.update = None;
                }
                out.push(Event::Update(reply));
            }
            _ => {}
        }
        out
    }

    /// A firmware update step from the console: for the programmer itself or a module.
    pub fn route(&mut self, step: Step) -> Route {
        if let Step::Begin { target, .. } = step {
            self.update =
                match target {
                    Target::Programmer => Some(None),
                    Target::Module(id) => {
                        let Some(at) = self.slots.iter().position(|slot| {
                            slot.is_some_and(|s| s.serial & ((1 << 35) - 1) == id)
                        }) else {
                            self.update = None;
                            return Route::Answer(Reply::Failed(Fail::NoModule));
                        };
                        Some(Some(at as u8))
                    }
                };
        }
        let to = self.update;
        if matches!(step, Step::End | Step::Abort) && to == Some(None) {
            self.update = None;
        }
        match to {
            Some(Some(address)) => Route::Bus(Msg::Update { address, step }),
            Some(None) => Route::Here(step),
            None => Route::Answer(Reply::Failed(Fail::Order)),
        }
    }

    /// A module's update didn't answer: the console hears it failed, and polling goes on.
    pub fn update_missed(&mut self) -> Event {
        self.update = None;
        Event::Update(Reply::Failed(Fail::NoAnswer))
    }

    /// A module is being updated: hold the normal polling, so its flash writes aren't
    /// counted as a module gone.
    #[must_use]
    pub fn updating_module(&self) -> bool {
        matches!(self.update, Some(Some(_)))
    }

    fn queue(&mut self, serial: u64, address: u8) {
        if let Some(place) = self.give.iter_mut().find(|give| give.is_none()) {
            *place = Some((serial, address));
        }
    }

    /// A command from the console; gives an answer for it when there is one.
    pub fn command(&mut self, command: &Command) -> Option<Event> {
        match *command {
            Command::Motor { strip, value } => {
                let (at, index) = (usize::from(strip) / FADERS, usize::from(strip) % FADERS);
                if let Some(motor) = self.motors.get_mut(at).map(|motors| &mut motors[index]) {
                    *motor = value;
                }
                None
            }
            Command::Light { strip, key, colour } => {
                let (at, index) = (usize::from(strip) / FADERS, usize::from(strip) % FADERS);
                if let Some(lights) = self.lights.get_mut(at) {
                    lights[index * 3 + usize::from(key.index())] = colour;
                }
                None
            }
            Command::PadLight { .. } => None,
            Command::AskModules => Some(Event::Modules(self.modules())),
            // Firmware steps go through [`Programmer::route`].
            Command::Update(_) => None,
        }
    }
}

#[cfg(test)]
#[path = "../../tests/modules/programmer.rs"]
mod tests;
