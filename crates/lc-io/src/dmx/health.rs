//! The fixture health watch (D226): during the show the console asks the fixtures it found
//! with RDM how they are doing (status messages, temperature, lamp hours), one short
//! question at a time between DMX frames, and notices the ones that stop answering. It only
//! warns: nothing it finds changes what goes to the stage.

use std::collections::BTreeMap;
use std::time::Duration;

use crate::dmx::rdm::controller::Line;
use crate::dmx::rdm::packet::{
    ACK, DEVICE_INFO, GET, LAMP_HOURS, NACK, Packet, SENSOR_DEFINITION, SENSOR_VALUE,
    STATUS_MESSAGES,
};

/// One question every this long, over all watched fixtures: about 1 % of the line's time.
pub const EVERY: Duration = Duration::from_millis(250);
/// How long a question waits for its answer before the next DMX frame goes out.
pub const WAIT: Duration = Duration::from_millis(30);
/// Questions in a row without an answer before a fixture counts as lost.
pub const LOST: u8 = 3;
/// Temperature sensors asked per fixture, at most.
const SENSORS: u8 = 4;

/// Something a fixture reported (an RDM status message).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub error: bool,
    pub text: String,
}

/// What the watch knows about one fixture.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Health {
    /// It answered at least once.
    pub answered: bool,
    /// Questions in a row it didn't answer.
    pub misses: u8,
    /// Its warnings and errors, kept until the operator clears them.
    pub notes: Vec<Note>,
    /// Its hottest temperature sensor now, in °C, with the sensor's highest normal value.
    pub temp: Option<(f64, Option<f64>)>,
    pub lamp_hours: Option<u32>,
    /// Temperature sensors: number and highest normal value.
    sensors: Vec<(u8, Option<f64>)>,
    /// Hottest reading this round, per sensor.
    readings: BTreeMap<u8, f64>,
    /// What to ask next; refilled when empty.
    queue: Vec<Ask>,
    /// What it said it doesn't know (a NACK): not asked again.
    unknown: Vec<u16>,
    known: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ask {
    Info,
    Definition(u8),
    Status,
    Sensor(u8),
    Lamp,
}

impl Ask {
    fn packet(self, uid: u64, tn: u8) -> Packet {
        let (pid, data) = match self {
            Self::Info => (DEVICE_INFO, vec![]),
            Self::Definition(sensor) => (SENSOR_DEFINITION, vec![sensor]),
            // Warnings and errors (status type 3 and up).
            Self::Status => (STATUS_MESSAGES, vec![0x03]),
            Self::Sensor(sensor) => (SENSOR_VALUE, vec![sensor]),
            Self::Lamp => (LAMP_HOURS, vec![]),
        };
        Packet::request(uid, tn, GET, pid, data)
    }
}

fn be16(data: &[u8], at: usize) -> Option<i16> {
    Some(i16::from_be_bytes([*data.get(at)?, *data.get(at + 1)?]))
}

/// The text of an RDM status message (E1.20 table B-2), in the console's language.
fn status_text(id: u16, one: i16, two: i16) -> String {
    use lc_engine::{trf, tx};
    match id {
        0x0021 => trf("Too hot: {} °C", &[&two]),
        0x0022 => trf("Too cold: {} °C", &[&two]),
        0x0011 => tx("The lamp went out").to_owned(),
        0x0012 => tx("The lamp didn't strike").to_owned(),
        0x0013 => tx("The lamp cover is open").to_owned(),
        0x0031 | 0x0032 => tx("Mains voltage out of range").to_owned(),
        0x0033 => tx("Draws too much current").to_owned(),
        0x0042 => tx("A breaker tripped").to_owned(),
        0x0044 | 0x0046 => tx("Dimmer or load failure").to_owned(),
        0x0001 => tx("Calibration failed").to_owned(),
        0x0002 | 0x0023 => trf("Sensor {} out of range", &[&one]),
        _ => trf("Status message {}", &[&format!("{id:04X}")]),
    }
}

impl Health {
    #[must_use]
    pub const fn lost(&self) -> bool {
        self.misses >= LOST
    }

    /// Hotter than its sensor's highest normal value.
    #[must_use]
    pub fn hot(&self) -> bool {
        matches!(self.temp, Some((now, Some(max))) if now > max)
    }

    /// The one line to warn with, or None when it is fine.
    #[must_use]
    pub fn warning(&self) -> Option<String> {
        if self.lost() {
            return Some(lc_engine::tx("Not answering: unplugged or off?").to_owned());
        }
        if let Some(note) = self.notes.iter().find(|note| note.error) {
            return Some(note.text.clone());
        }
        if self.hot() {
            let now = self.temp.map_or(0.0, |(now, _)| now);
            return Some(lc_engine::trf(
                "Running hot: {} °C",
                &[&format!("{now:.0}")],
            ));
        }
        self.notes.first().map(|note| note.text.clone())
    }

    /// Forgets the warnings and errors it reported (the operator has seen them).
    pub fn clear_notes(&mut self) {
        self.notes.clear();
    }

    fn next(&mut self) -> Ask {
        if self.queue.is_empty() {
            if self.known {
                let pids = [STATUS_MESSAGES, SENSOR_VALUE, LAMP_HOURS];
                let [status, sensor, lamp] = pids.map(|pid| !self.unknown.contains(&pid));
                if status {
                    self.queue.push(Ask::Status);
                }
                if sensor {
                    self.queue
                        .extend(self.sensors.iter().map(|(n, _)| Ask::Sensor(*n)));
                }
                if lamp {
                    self.queue.push(Ask::Lamp);
                }
                self.queue.reverse();
                // Nothing to ask but whether it is there.
                if self.queue.is_empty() {
                    self.queue.push(Ask::Info);
                }
            } else {
                self.queue.push(Ask::Info);
            }
        }
        self.queue.pop().unwrap_or(Ask::Info)
    }

    /// Asks fixture `uid` one question on `line` and takes in the answer.
    pub fn ask(&mut self, line: &mut impl Line, uid: u64, tn: u8) {
        let ask = self.next();
        let packet = ask.packet(uid, tn);
        let reply = line
            .request(&packet.bytes())
            .and_then(|bytes| Packet::parse(&bytes))
            .filter(|reply| reply.from == uid && reply.pid == packet.pid);
        let Some(reply) = reply else {
            self.misses = self.misses.saturating_add(1);
            return;
        };
        self.misses = 0;
        self.answered = true;
        if reply.port == NACK {
            self.unknown.push(packet.pid);
            if let Ask::Definition(sensor) = ask {
                self.sensors.retain(|(n, _)| *n != sensor);
            }
            return;
        }
        if reply.port != ACK {
            return;
        }
        let data = reply.data;
        match ask {
            Ask::Info => {
                if !self.known {
                    let count = data.get(18).copied().unwrap_or(0).min(SENSORS);
                    self.queue = (0..count).rev().map(Ask::Definition).collect();
                    self.known = true;
                }
            }
            Ask::Definition(sensor) => {
                // Type 0 is temperature; the unit 1 is °C. Prefix 1..3: tenths and smaller.
                if data.get(1) == Some(&0) && data.get(2) == Some(&1) {
                    let scale = 10f64.powi(-i32::from(data.get(3).copied().unwrap_or(0).min(3)));
                    let max = be16(&data, 10)
                        .filter(|max| *max > 0)
                        .map(|max| f64::from(max) * scale);
                    self.sensors.retain(|(n, _)| *n != sensor);
                    self.sensors.push((sensor, max));
                }
            }
            Ask::Sensor(sensor) => {
                if let Some(now) = be16(&data, 1) {
                    self.readings.insert(sensor, f64::from(now));
                    // The hottest sensor counts, measured against its own limit.
                    self.temp = self
                        .sensors
                        .iter()
                        .filter_map(|(n, max)| Some((*self.readings.get(n)?, *max)))
                        .max_by(|a, b| {
                            let over = |(now, max): &(f64, Option<f64>)| now - max.unwrap_or(1e9);
                            over(a).total_cmp(&over(b))
                        });
                }
            }
            Ask::Lamp => {
                if let [a, b, c, d, ..] = data[..] {
                    self.lamp_hours = Some(u32::from_be_bytes([a, b, c, d]));
                }
            }
            Ask::Status => {
                for message in data.as_chunks::<9>().0 {
                    let kind = message[2];
                    let id = u16::from_be_bytes([message[3], message[4]]);
                    let (one, two) = (be16(message, 5), be16(message, 7));
                    // Advisory (2) and the "cleared" kinds (0x12..) are left out.
                    if !matches!(kind, 3 | 4) {
                        continue;
                    }
                    let note = Note {
                        error: kind == 4,
                        text: status_text(id, one.unwrap_or(0), two.unwrap_or(0)),
                    };
                    if !self.notes.contains(&note) {
                        self.notes.push(note);
                    }
                }
            }
        }
    }
}

/// The watch over all lines: whose turn it is, and what each fixture said.
#[derive(Clone, Debug, Default)]
pub struct Watch {
    /// The fixtures to watch: RDM ids per universe (from the show).
    pub fixtures: BTreeMap<u16, Vec<u64>>,
    pub health: BTreeMap<u64, Health>,
    turn: usize,
    tn: u8,
}

impl Watch {
    /// The next fixture to ask, on one of `universes` (the ones with a line that carries RDM).
    pub(crate) fn next(&mut self, universes: &[u16]) -> Option<(u16, u64)> {
        let all: Vec<(u16, u64)> = self
            .fixtures
            .iter()
            .filter(|(universe, _)| universes.contains(universe))
            .flat_map(|(universe, uids)| uids.iter().map(|uid| (*universe, *uid)))
            .collect();
        if all.is_empty() {
            return None;
        }
        self.turn = (self.turn + 1) % all.len();
        Some(all[self.turn])
    }

    /// The next transaction number.
    pub(crate) const fn tn(&mut self) -> u8 {
        self.tn = self.tn.wrapping_add(1);
        self.tn
    }

    /// Asks `uid` its next question on `line`.
    #[cfg(test)]
    pub(crate) fn ask(&mut self, line: &mut impl Line, uid: u64) {
        let tn = self.tn();
        self.health.entry(uid).or_default().ask(line, uid, tn);
    }

    /// Fixtures that need a look, with the line to show: (RDM id, warning).
    #[must_use]
    pub fn warnings(&self) -> Vec<(u64, String)> {
        let watched: Vec<u64> = self.fixtures.values().flatten().copied().collect();
        watched
            .into_iter()
            .filter_map(|uid| Some((uid, self.health.get(&uid)?.warning()?)))
            .collect()
    }
}

#[cfg(test)]
#[path = "../../tests/dmx/health.rs"]
mod tests;
