//! DMX outputs: Art-Net, sACN, Enttec DMX USB Pro and Open DMX USB (D6, D43).
//!
//! The engine hands over finished universes; a thread sends them about 40 times a second and
//! reports per output whether it works, for the lights in the status bar.

use crate::{UsbKind, artnet, sacn};

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::net::{Ipv4Addr, UdpSocket};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// One universe of DMX: 512 channel values.
pub type Frame = [u8; 512];

/// Console settings for the outputs (D50); not part of a show.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Outputs {
    /// Art-Net on; universe n goes out as Art-Net universe n-1.
    pub artnet: bool,
    /// Where Art-Net goes: a node's address, or broadcast.
    pub artnet_to: Ipv4Addr,
    /// sACN (E1.31) multicast on.
    pub sacn: bool,
    /// USB DMX interfaces: which universe each one sends.
    pub usb: Vec<UsbOut>,
}

impl Default for Outputs {
    fn default() -> Self {
        Self {
            artnet: false,
            artnet_to: Ipv4Addr::new(2, 255, 255, 255),
            sacn: true,
            usb: vec![],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsbOut {
    /// Serial port path, e.g. /dev/ttyUSB0 (the console's own port shows up the same way).
    pub port: String,
    pub kind: UsbKind,
    pub universe: u16,
}

/// How an output is doing, for the status bar and the Outputs tab.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Status {
    pub name: String,
    pub ok: bool,
    pub note: String,
}

/// Shared between the engine (writes frames and settings) and the output thread.
#[derive(Default)]
pub struct Shared {
    pub frames: BTreeMap<u16, Frame>,
    pub outputs: Outputs,
    pub status: Vec<Status>,
    /// USB ports lent to an RDM scan (D211): no DMX goes out on them meanwhile.
    pub lent: std::collections::BTreeSet<String>,
    /// The fixture health watch (D226): who to ask, and what they said.
    pub watch: crate::dmx::health::Watch,
}

pub type Link = Arc<Mutex<Shared>>;

/// Starts the output thread. It runs until the program ends.
#[must_use]
pub fn start(outputs: Outputs) -> Link {
    let link: Link = Arc::new(Mutex::new(Shared {
        outputs,
        ..Shared::default()
    }));
    let shared = Arc::clone(&link);
    std::thread::Builder::new()
        .name("dmx-out".into())
        .spawn(move || run(&shared))
        .ok();
    link
}

/// Locks shared state, also after a thread panicked while holding it (the data is still usable).
pub fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

const PERIOD: Duration = Duration::from_millis(25);
/// sACN source id; fixed so receivers see the same source after a restart.
const CID: [u8; 16] = *b"Zcenery-console1";

struct Net {
    sock: Option<UdpSocket>,
    seq: u8,
}

impl Net {
    fn new() -> Self {
        let sock = UdpSocket::bind("0.0.0.0:0").ok();
        if let Some(socket) = &sock {
            socket.set_broadcast(true).ok();
            socket.set_multicast_ttl_v4(8).ok();
        }
        Self { sock, seq: 0 }
    }
}

fn run(link: &Link) {
    let mut net = Net::new();
    let mut usb: BTreeMap<String, crate::dmx::usb::Open> = BTreeMap::new();
    let mut retry = Instant::now();
    let mut asked = Instant::now();
    let mut sim_line = std::env::var_os("ZCENERY_SIM_RDM").map(|_| crate::dmx::rdm::demo_line());
    loop {
        let started = Instant::now();
        let (frames, outputs) = {
            let shared = lock(link);
            (shared.frames.clone(), shared.outputs.clone())
        };
        let mut status = vec![];
        net.seq = net.seq.wrapping_add(1).max(1);

        if outputs.artnet || outputs.sacn {
            if net.sock.is_none() && retry <= started {
                net = Net::new();
                retry = started + Duration::from_secs(2);
            }
            // One light per protocol: green only when every universe went out.
            let mut net_status: BTreeMap<&str, Option<String>> = BTreeMap::new();
            let mut note = |name: &'static str, result: std::io::Result<usize>| {
                let status = net_status.entry(name).or_default();
                if let Err(err) = result {
                    *status = Some(err.to_string());
                }
            };
            match &net.sock {
                None => note("Network", Err(std::io::Error::other("no network"))),
                Some(sock) => {
                    for (universe, frame) in &frames {
                        if outputs.artnet {
                            let packet = artnet(net.seq, universe.saturating_sub(1), frame);
                            note("Art-Net", sock.send_to(&packet, (outputs.artnet_to, 6454)));
                        }
                        if outputs.sacn {
                            let packet = sacn(&CID, "Zcenery", net.seq, *universe, frame);
                            let [hi, lo] = universe.to_be_bytes();
                            note(
                                "sACN",
                                sock.send_to(&packet, (Ipv4Addr::new(239, 255, hi, lo), 5568)),
                            );
                        }
                    }
                }
            }
            status.extend(net_status.into_iter().map(|(name, err)| Status {
                name: name.into(),
                ok: err.is_none(),
                note: err.unwrap_or_default(),
            }));
        }

        let lent = lock(link).lent.clone();
        usb.retain(|port, _| {
            outputs.usb.iter().any(|output| &output.port == port) && !lent.contains(port)
        });
        for output in &outputs.usb {
            if lent.contains(&output.port) {
                status.push(Status {
                    name: format!("DMX {}", output.universe),
                    ok: true,
                    note: lc_engine::tx("Looking for fixtures (RDM)").to_owned(),
                });
                continue;
            }
            let frame = frames.get(&output.universe).copied().unwrap_or([0; 512]);
            let name = format!("DMX {}", output.universe);
            let port = usb
                .entry(output.port.clone())
                .or_insert_with(|| crate::dmx::usb::Open::new(&output.port, output.kind));
            let result = port.send(&frame);
            status.push(Status {
                name,
                ok: result.is_ok(),
                note: result.err().unwrap_or_default(),
            });
        }

        lock(link).status = status;
        if asked.elapsed() >= crate::dmx::health::EVERY {
            asked = Instant::now();
            watch(link, &outputs, &mut usb, sim_line.as_mut());
        }
        std::thread::sleep(PERIOD.saturating_sub(started.elapsed()));
    }
}

/// The health watch (D226): one short RDM question to one fixture, between two frames, on
/// a line that carries RDM (a DMX USB Pro that no scan has borrowed).
fn watch(
    link: &Link,
    outputs: &Outputs,
    usb: &mut BTreeMap<String, crate::dmx::usb::Open>,
    sim: Option<&mut crate::dmx::rdm::sim::SimLine>,
) {
    let lines: Vec<(u16, String)> = outputs
        .usb
        .iter()
        .filter(|output| output.kind == UsbKind::Pro)
        .map(|output| (output.universe, output.port.clone()))
        .collect();
    let universes: Vec<u16> = lines.iter().map(|(universe, _)| *universe).collect();
    let next = {
        let mut shared = lock(link);
        shared.watch.next(&universes).map(|(universe, uid)| {
            let health = shared.watch.health.get(&uid).cloned().unwrap_or_default();
            (universe, uid, health, shared.watch.tn())
        })
    };
    let Some((universe, uid, mut health, tn)) = next else {
        return;
    };
    if let Some(line) = sim {
        health.ask(line, uid, tn);
    } else if let Some(mut line) = lines
        .iter()
        .find(|(at, _)| *at == universe)
        .and_then(|(_, port)| usb.get_mut(port))
        .and_then(crate::dmx::usb::Open::rdm_line)
    {
        health.ask(&mut line, uid, tn);
    } else {
        // The line isn't open (unplugged, or a scan has it): nothing learned.
        return;
    }
    lock(link).watch.health.insert(uid, health);
}

#[cfg(test)]
#[path = "../../tests/dmx/outputs.rs"]
mod tests;
