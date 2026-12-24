use super::*;

fn wire(msg: Msg) -> ([u8; FRAME], usize) {
    let mut out = [0; FRAME];
    let n = msg.frame(&mut out);
    (out, n)
}

fn back(bytes: &[u8]) -> Option<Msg> {
    let mut deframer = Deframer::new();
    bytes.iter().find_map(|byte| deframer.push(*byte))
}

const ALL_KINDS: [Msg; 5] = [
    Msg::Find { round: 7 },
    Msg::Here {
        serial: 0xE660_5838_8B2F_1234,
        kind: KIND_FADERS,
    },
    Msg::Address {
        serial: 0,
        address: 3,
    },
    Msg::Ask {
        address: 2,
        motors: [0, 16383, FREE, 256],
        lights: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 0],
    },
    Msg::State {
        address: 1,
        faders: [0, 1, 0x100, 16383],
        touched: 0b0101,
        keys: 0x0800,
    },
];

#[test]
fn every_message_comes_through_the_wire() {
    for msg in ALL_KINDS {
        let (out, n) = wire(msg);
        assert_eq!(out[n - 1], 0, "ends with 0");
        assert!(!out[..n - 1].contains(&0), "no 0 inside: {msg:?}");
        assert_eq!(back(&out[..n]), Some(msg));
    }
}

#[test]
fn a_damaged_frame_is_dropped_and_the_next_one_is_read() {
    let (mut first, n) = wire(ALL_KINDS[3]);
    first[5] ^= 0x10;
    let (second, m) = wire(ALL_KINDS[4]);
    let mut deframer = Deframer::new();
    let got: [Option<Msg>; 2] = [
        first[..n].iter().find_map(|byte| deframer.push(*byte)),
        second[..m].iter().find_map(|byte| deframer.push(*byte)),
    ];
    assert_eq!(got, [None, Some(ALL_KINDS[4])]);
    // Joining halfway: the tail of a frame, then a whole one.
    let mut deframer = Deframer::new();
    let mid = second[3..m].iter().find_map(|byte| deframer.push(*byte));
    assert_eq!(mid, None);
    assert_eq!(
        second[..m].iter().find_map(|byte| deframer.push(*byte)),
        Some(ALL_KINDS[4])
    );
}

#[test]
fn slots_spread_and_change_each_round() {
    let serials = [
        0xE660_5838_8B2F_1234_u64,
        0xE660_5838_8B2F_1235,
        0xE660_5838_8B2F_1236,
    ];
    let first: [u8; 3] = core::array::from_fn(|at| slot(serials[at], 0));
    assert!(first.iter().all(|slot| *slot < SLOTS));
    let rounds_same = (0..20)
        .filter(|round| slot(serials[0], *round) == slot(serials[1], *round))
        .count();
    assert!(
        rounds_same < 5,
        "two modules rarely share a slot round after round"
    );
}
