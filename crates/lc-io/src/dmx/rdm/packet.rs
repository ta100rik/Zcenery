//! RDM packets: the protocol's codes, building and reading a packet with its checksum,
//! and the answer a fixture gives to a discovery branch.

/// The console's own RDM id: the prototype manufacturer range 7FF0, "ZCNY".
pub const CONSOLE_UID: u64 = 0x7FF0_5A43_4E59;

pub(crate) const BROADCAST: u64 = 0xFFFF_FFFF_FFFF;

pub(crate) const LAST: u64 = 0xFFFF_FFFF_FFFE;

pub(crate) const START: u8 = 0xCC;

pub(crate) const SUB_START: u8 = 0x01;

pub(crate) const DISCOVERY: u8 = 0x10;

pub(crate) const GET: u8 = 0x20;

pub(crate) const SET: u8 = 0x30;

pub(crate) const DISC_UNIQUE_BRANCH: u16 = 0x0001;

pub(crate) const DISC_MUTE: u16 = 0x0002;

pub(crate) const DISC_UN_MUTE: u16 = 0x0003;

pub(crate) const DEVICE_INFO: u16 = 0x0060;

pub(crate) const DEVICE_MODEL_DESCRIPTION: u16 = 0x0080;

pub(crate) const MANUFACTURER_LABEL: u16 = 0x0081;

pub(crate) const DEVICE_LABEL: u16 = 0x0082;

pub(crate) const DMX_START_ADDRESS: u16 = 0x00F0;

pub(crate) const STATUS_MESSAGES: u16 = 0x0030;

pub(crate) const SENSOR_DEFINITION: u16 = 0x0200;

pub(crate) const SENSOR_VALUE: u16 = 0x0201;

pub(crate) const LAMP_HOURS: u16 = 0x0401;

pub(crate) const ACK: u8 = 0x00;

pub(crate) const NACK: u8 = 0x02;

/// An RDM message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Packet {
    pub to: u64,
    pub from: u64,
    pub tn: u8,
    /// Port id in a request, response type in a reply.
    pub port: u8,
    pub sub_device: u16,
    pub class: u8,
    pub pid: u16,
    pub data: Vec<u8>,
}

pub(crate) fn uid_bytes(uid: u64) -> [u8; 6] {
    let b = uid.to_be_bytes();
    [b[2], b[3], b[4], b[5], b[6], b[7]]
}

pub(crate) fn uid_of(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .take(6)
        .fold(0, |acc, byte| (acc << 8) | u64::from(*byte))
}

impl Packet {
    pub(crate) fn request(to: u64, tn: u8, class: u8, pid: u16, data: Vec<u8>) -> Self {
        Self {
            to,
            from: CONSOLE_UID,
            tn,
            port: 1,
            sub_device: 0,
            class,
            pid,
            data,
        }
    }

    /// The bytes on the line, from the start code to the checksum.
    #[must_use]
    pub fn bytes(&self) -> Vec<u8> {
        let len = u8::try_from(24 + self.data.len()).unwrap_or(u8::MAX);
        let mut out = vec![START, SUB_START, len];
        out.extend_from_slice(&uid_bytes(self.to));
        out.extend_from_slice(&uid_bytes(self.from));
        out.extend_from_slice(&[self.tn, self.port, 0]);
        out.extend_from_slice(&self.sub_device.to_be_bytes());
        out.push(self.class);
        out.extend_from_slice(&self.pid.to_be_bytes());
        out.push(u8::try_from(self.data.len()).unwrap_or(u8::MAX));
        out.extend_from_slice(&self.data);
        let sum = out
            .iter()
            .fold(0u16, |acc, byte| acc.wrapping_add(u16::from(*byte)));
        out.extend_from_slice(&sum.to_be_bytes());
        out
    }

    /// A message read off the line (None: broken or not RDM).
    #[must_use]
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < 26 || bytes[0] != START || bytes[1] != SUB_START {
            return None;
        }
        let len = usize::from(bytes[2]);
        if len < 24 || bytes.len() < len + 2 || usize::from(bytes[23]) != len - 24 {
            return None;
        }
        let sum = bytes[..len]
            .iter()
            .fold(0u16, |acc, byte| acc.wrapping_add(u16::from(*byte)));
        if sum.to_be_bytes() != [bytes[len], bytes[len + 1]] {
            return None;
        }
        Some(Self {
            to: uid_of(&bytes[3..9]),
            from: uid_of(&bytes[9..15]),
            tn: bytes[15],
            port: bytes[16],
            sub_device: u16::from_be_bytes([bytes[18], bytes[19]]),
            class: bytes[20],
            pid: u16::from_be_bytes([bytes[21], bytes[22]]),
            data: bytes[24..len].to_vec(),
        })
    }
}

/// A fixture's answer to a discovery branch: preamble, separator, the id twice-encoded and
/// its checksum (E1.20 7.5).
#[must_use]
pub fn branch_answer(uid: u64) -> Vec<u8> {
    let mut out = vec![0xFE; 7];
    out.push(0xAA);
    let mut encoded = vec![];
    for byte in uid_bytes(uid) {
        encoded.extend_from_slice(&[byte | 0xAA, byte | 0x55]);
    }
    let sum = encoded
        .iter()
        .fold(0u16, |acc, byte| acc.wrapping_add(u16::from(*byte)));
    out.extend_from_slice(&encoded);
    for byte in sum.to_be_bytes() {
        out.extend_from_slice(&[byte | 0xAA, byte | 0x55]);
    }
    out
}

/// The id in a discovery answer; None when two or more answered at once (a collision).
#[must_use]
pub fn read_branch(bytes: &[u8]) -> Option<u64> {
    let start = bytes.iter().position(|byte| *byte == 0xAA)?;
    if bytes[..start].iter().any(|byte| *byte != 0xFE) || start > 7 {
        return None;
    }
    let body = bytes.get(start + 1..start + 17)?;
    let sum = body[..12]
        .iter()
        .fold(0u16, |acc, byte| acc.wrapping_add(u16::from(*byte)));
    let got = u16::from_be_bytes([body[12] & body[13], body[14] & body[15]]);
    if sum != got {
        return None;
    }
    let mut uid = [0u8; 6];
    for (at, pair) in body[..12].chunks(2).enumerate() {
        uid[at] = pair[0] & pair[1];
    }
    Some(uid_of(&uid))
}
