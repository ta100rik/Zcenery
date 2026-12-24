//! A line of simulated fixtures, for tests and trying the screens without hardware.

use super::controller::Line;
use super::packet::{
    ACK, BROADCAST, DEVICE_INFO, DEVICE_LABEL, DEVICE_MODEL_DESCRIPTION, DISC_MUTE, DISC_UN_MUTE,
    DISCOVERY, DMX_START_ADDRESS, GET, LAMP_HOURS, MANUFACTURER_LABEL, NACK, Packet,
    SENSOR_DEFINITION, SENSOR_VALUE, SET, STATUS_MESSAGES, branch_answer, uid_of,
};

#[derive(Clone, Debug)]
pub struct Fixture {
    pub uid: u64,
    pub maker: String,
    pub model: String,
    pub label: String,
    pub footprint: u16,
    pub address: u16,
    pub muted: bool,
    /// Its temperature sensor (°C) and the highest normal value, if it has one (D226).
    pub temp: Option<(i16, i16)>,
    pub lamp_hours: Option<u32>,
    /// Status messages it has queued: (type, message id, data 1, data 2).
    pub status: Vec<(u8, u16, i16, i16)>,
    /// Health questions it still answers; at 0 it is gone from the line (unplugged).
    pub answers_left: Option<u32>,
}

impl Fixture {
    #[must_use]
    pub fn new(uid: u64, maker: &str, model: &str, footprint: u16, address: u16) -> Self {
        Self {
            uid,
            maker: maker.into(),
            model: model.into(),
            label: String::new(),
            footprint,
            address,
            muted: false,
            temp: None,
            lamp_hours: None,
            status: vec![],
            answers_left: None,
        }
    }
}

/// Fixtures on a line; discovery answers collide as on a real line.
#[derive(Clone, Debug, Default)]
pub struct SimLine {
    pub fixtures: Vec<Fixture>,
    /// Messages that crossed the line.
    pub sent: usize,
}

fn reply(fixture: &Fixture, ask: &Packet, data: Vec<u8>) -> Vec<u8> {
    Packet {
        to: ask.from,
        from: fixture.uid,
        tn: ask.tn,
        port: ACK,
        sub_device: 0,
        class: ask.class + 1,
        pid: ask.pid,
        data,
    }
    .bytes()
}

impl Line for SimLine {
    fn request(&mut self, bytes: &[u8]) -> Option<Vec<u8>> {
        self.sent += 1;
        let ask = Packet::parse(bytes)?;
        if ask.to == BROADCAST {
            for fixture in &mut self.fixtures {
                match ask.pid {
                    DISC_UN_MUTE => fixture.muted = false,
                    DISC_MUTE => fixture.muted = true,
                    _ => {}
                }
            }
            return None;
        }
        let fixture = self.fixtures.iter_mut().find(|f| f.uid == ask.to)?;
        if fixture.answers_left == Some(0) {
            return None;
        }
        if matches!(ask.pid, STATUS_MESSAGES | SENSOR_VALUE | LAMP_HOURS)
            && let Some(left) = &mut fixture.answers_left
        {
            *left -= 1;
        }
        let nack = |fixture: &Fixture| {
            let mut answer = Packet::parse(&reply(fixture, &ask, vec![0, 0]))?;
            answer.port = NACK;
            Some(answer.bytes())
        };
        let data = match (ask.class, ask.pid) {
            (DISCOVERY, DISC_MUTE) => {
                fixture.muted = true;
                vec![0, 0]
            }
            (DISCOVERY, DISC_UN_MUTE) => {
                fixture.muted = false;
                vec![0, 0]
            }
            (GET, DEVICE_INFO) => {
                let mut info = vec![1, 0, 0, 1, 1, 0, 0, 0, 0, 1];
                info.extend_from_slice(&fixture.footprint.to_be_bytes());
                info.extend_from_slice(&[1, 1]);
                info.extend_from_slice(&fixture.address.to_be_bytes());
                info.extend_from_slice(&[0, 0, u8::from(fixture.temp.is_some())]);
                info
            }
            (GET, SENSOR_DEFINITION) => {
                let Some((_, normal_max)) = fixture.temp else {
                    return nack(fixture);
                };
                // Sensor 0: temperature in °C, range 0..150, normal 0..max.
                let mut def = vec![0, 0x00, 0x01, 0x00, 0, 0, 0, 150, 0, 0];
                def.extend_from_slice(&normal_max.to_be_bytes());
                def.push(0);
                def.extend_from_slice(b"Base");
                def
            }
            (GET, SENSOR_VALUE) => {
                let Some((now, _)) = fixture.temp else {
                    return nack(fixture);
                };
                let mut value = vec![0];
                for _ in 0..4 {
                    value.extend_from_slice(&now.to_be_bytes());
                }
                value
            }
            (GET, LAMP_HOURS) => match fixture.lamp_hours {
                Some(hours) => hours.to_be_bytes().to_vec(),
                None => return nack(fixture),
            },
            (GET, STATUS_MESSAGES) => {
                let mut out = vec![];
                for (kind, id, one, two) in fixture.status.drain(..) {
                    out.extend_from_slice(&[0, 0, kind]);
                    out.extend_from_slice(&id.to_be_bytes());
                    out.extend_from_slice(&one.to_be_bytes());
                    out.extend_from_slice(&two.to_be_bytes());
                }
                out
            }
            (GET, MANUFACTURER_LABEL) => fixture.maker.clone().into_bytes(),
            (GET, DEVICE_MODEL_DESCRIPTION) => fixture.model.clone().into_bytes(),
            (GET, DEVICE_LABEL) => fixture.label.clone().into_bytes(),
            (SET, DMX_START_ADDRESS) => {
                fixture.address = u16::from_be_bytes([*ask.data.first()?, *ask.data.get(1)?]);
                vec![]
            }
            _ => return None,
        };
        Some(reply(fixture, &ask, data))
    }

    fn branch(&mut self, bytes: &[u8]) -> Option<Vec<u8>> {
        self.sent += 1;
        let ask = Packet::parse(bytes)?;
        let (low, high) = (uid_of(&ask.data[..6]), uid_of(&ask.data[6..12]));
        let answers: Vec<Vec<u8>> = self
            .fixtures
            .iter()
            .filter(|f| !f.muted && f.answers_left != Some(0) && (low..=high).contains(&f.uid))
            .map(|f| branch_answer(f.uid))
            .collect();
        match answers.len() {
            0 => None,
            1 => answers.into_iter().next(),
            // On the wire the answers pile up: the bits AND together (open drain).
            _ => Some(
                answers
                    .iter()
                    .skip(1)
                    .fold(answers[0].clone(), |acc, next| {
                        acc.iter().zip(next).map(|(a, b)| a & b).collect()
                    }),
            ),
        }
    }
}
