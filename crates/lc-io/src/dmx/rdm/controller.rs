//! The RDM controller: discovery of every fixture on a line, asking each who it is, and
//! setting a start address. It talks through a `Line`, so it runs on hardware or the simulator.

use super::packet::{
    ACK, BROADCAST, DEVICE_INFO, DEVICE_LABEL, DEVICE_MODEL_DESCRIPTION, DISC_MUTE, DISC_UN_MUTE,
    DISC_UNIQUE_BRANCH, DISCOVERY, DMX_START_ADDRESS, GET, LAST, MANUFACTURER_LABEL, Packet, SET,
    read_branch, uid_bytes,
};
use lc_engine::rdm::Found;

/// At most this many fixtures on one line (a DMX line takes 32 loads, splitters more).
const MAX_FOUND: usize = 512;

/// What came back from a discovery branch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Branch {
    Nobody,
    One(u64),
    /// More than one answered (or the answer was broken).
    Many,
}

/// A DMX line that carries RDM.
pub trait Line {
    /// Sends a request; gives the reply's bytes (from the start code), if any came.
    fn request(&mut self, bytes: &[u8]) -> Option<Vec<u8>>;
    /// Sends a discovery branch; gives the raw answer bytes, if anything came.
    fn branch(&mut self, bytes: &[u8]) -> Option<Vec<u8>>;
}

/// Talks RDM over a [`Line`].
pub struct Rdm<L: Line> {
    pub line: L,
    tn: u8,
}

impl<L: Line> Rdm<L> {
    pub const fn new(line: L) -> Self {
        Self { line, tn: 0 }
    }

    fn next_tn(&mut self) -> u8 {
        self.tn = self.tn.wrapping_add(1);
        self.tn
    }

    /// A GET or SET to one fixture; the ACK's data (a few tries).
    fn ask(&mut self, to: u64, class: u8, pid: u16, data: &[u8]) -> Option<Vec<u8>> {
        for _ in 0..3 {
            let tn = self.next_tn();
            let packet = Packet::request(to, tn, class, pid, data.to_vec());
            let reply = self
                .line
                .request(&packet.bytes())
                .and_then(|bytes| Packet::parse(&bytes));
            if let Some(reply) = reply
                && reply.from == to
                && reply.pid == pid
                && reply.class == class + 1
            {
                return (reply.port == ACK).then_some(reply.data);
            }
        }
        None
    }

    fn broadcast(&mut self, pid: u16) {
        let tn = self.next_tn();
        let packet = Packet::request(BROADCAST, tn, DISCOVERY, pid, vec![]);
        self.line.request(&packet.bytes());
    }

    fn mute(&mut self, uid: u64) -> bool {
        self.ask(uid, DISCOVERY, DISC_MUTE, &[]).is_some()
    }

    fn branch(&mut self, low: u64, high: u64) -> Branch {
        let mut data = uid_bytes(low).to_vec();
        data.extend_from_slice(&uid_bytes(high));
        let tn = self.next_tn();
        let packet = Packet::request(BROADCAST, tn, DISCOVERY, DISC_UNIQUE_BRANCH, data);
        match self.line.branch(&packet.bytes()) {
            None => Branch::Nobody,
            Some(bytes) => read_branch(&bytes).map_or(Branch::Many, Branch::One),
        }
    }

    /// Every fixture's id on the line (E1.20 discovery: un-mute all, then halve the id
    /// range wherever more than one answers, muting each one found).
    pub fn discover(&mut self) -> Vec<u64> {
        self.broadcast(DISC_UN_MUTE);
        self.broadcast(DISC_UN_MUTE);
        let mut found = vec![];
        let mut ranges = vec![(0u64, LAST)];
        while let Some((low, high)) = ranges.pop() {
            if found.len() >= MAX_FOUND {
                break;
            }
            match self.branch(low, high) {
                Branch::Nobody => {}
                Branch::One(uid) => {
                    // Found (if it really mutes); the same range may hold more.
                    if (low..=high).contains(&uid) && self.mute(uid) && !found.contains(&uid) {
                        found.push(uid);
                        ranges.push((low, high));
                    } else if low < high {
                        let mid = low + (high - low) / 2;
                        ranges.extend([(mid + 1, high), (low, mid)]);
                    }
                }
                Branch::Many if low < high => {
                    let mid = low + (high - low) / 2;
                    ranges.extend([(mid + 1, high), (low, mid)]);
                }
                Branch::Many => {}
            }
        }
        found.sort_unstable();
        found
    }

    fn text(&mut self, uid: u64, pid: u16) -> String {
        self.ask(uid, GET, pid, &[])
            .map(|data| {
                String::from_utf8_lossy(&data)
                    .trim_end_matches('\0')
                    .trim()
                    .to_owned()
            })
            .unwrap_or_default()
    }

    /// Who a fixture is and where it listens.
    pub fn about(&mut self, uid: u64) -> Found {
        let info = self.ask(uid, GET, DEVICE_INFO, &[]).unwrap_or_default();
        let word = |at: usize| {
            info.get(at..at + 2)
                .map_or(0, |b| u16::from_be_bytes([b[0], b[1]]))
        };
        let address = word(14);
        Found {
            uid,
            maker: self.text(uid, MANUFACTURER_LABEL),
            model: self.text(uid, DEVICE_MODEL_DESCRIPTION),
            label: self.text(uid, DEVICE_LABEL),
            footprint: word(10),
            // 0xFFFF: it has no DMX address.
            address: if (1..=512).contains(&address) {
                address
            } else {
                0
            },
        }
    }

    /// Finds every fixture and asks each who it is. `progress` hears (done, of).
    pub fn scan(&mut self, progress: &mut dyn FnMut(usize, usize)) -> Vec<Found> {
        let uids = self.discover();
        let mut out = vec![];
        for (at, uid) in uids.iter().enumerate() {
            progress(at, uids.len());
            out.push(self.about(*uid));
        }
        progress(uids.len(), uids.len());
        out
    }

    /// Gives a fixture a new start address; true when it said yes.
    pub fn set_address(&mut self, uid: u64, address: u16) -> bool {
        self.ask(uid, SET, DMX_START_ADDRESS, &address.to_be_bytes())
            .is_some()
    }
}
