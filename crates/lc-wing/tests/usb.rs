use super::*;
use crate::midi::{Command, Event, Kind, Module, Modules, Reader};
use crate::{MODULES, StripKey};

fn round_trip(bytes: &[u8]) -> ([u8; 64], usize) {
    let mut out = [0u8; 64];
    let mut n = 0;
    pack(bytes, |packet| {
        for byte in unpack(&packet) {
            out[n] = *byte;
            n += 1;
        }
    });
    (out, n)
}

#[test]
fn every_message_survives_the_usb_packets() {
    let mut list = [None; MODULES];
    list[0] = Some(Module {
        kind: Kind::Faders,
        id: 0x1234,
    });
    list[1] = Some(Module {
        kind: Kind::Faders,
        id: 0x5678,
    });
    let events = [
        Event::Fader {
            strip: 5,
            value: 12345,
        },
        Event::Key {
            strip: 2,
            key: StripKey::Back,
            down: true,
        },
        Event::Modules(Modules {
            version: 1,
            count: 2,
            list,
        }),
    ];
    for event in events {
        let mut bytes = [0u8; 64];
        let n = event.write(&mut bytes);
        let (back, m) = round_trip(&bytes[..n]);
        assert_eq!(&back[..m], &bytes[..n]);
        let mut reader = Reader::new();
        let heard = back[..m].iter().find_map(|byte| reader.event(*byte));
        assert_eq!(heard, Some(event));
    }
    let mut bytes = [0u8; 64];
    let n = Command::AskModules.write(&mut bytes);
    let mut packets = 0;
    pack(&bytes[..n], |packet| {
        packets += 1;
        assert_eq!(packet[0], if packets == 1 { 0x4 } else { 0x6 });
    });
    assert_eq!(packets, 2, "F0 7D 5A, then 02 F7");
}
