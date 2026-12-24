use super::*;
use crate::VERSION;

fn events(bytes: &[u8]) -> ([Option<Event>; 8], usize) {
    let mut reader = Reader::new();
    let mut out = [None; 8];
    let mut n = 0;
    for byte in bytes {
        if let Some(event) = reader.event(*byte) {
            out[n] = Some(event);
            n += 1;
        }
    }
    (out, n)
}

fn round(event: Event) {
    let mut out = [0; 64];
    let n = event.write(&mut out);
    let (got, count) = events(&out[..n]);
    assert_eq!((count, got[0]), (1, Some(event)), "{event:?}");
}

#[test]
fn every_event_comes_back_as_it_went() {
    round(Event::Fader { strip: 0, value: 0 });
    round(Event::Fader {
        strip: 23,
        value: TOP,
    });
    round(Event::Fader {
        strip: 5,
        value: 8191,
    });
    round(Event::Touch { strip: 7, on: true });
    round(Event::Touch {
        strip: 7,
        on: false,
    });
    for key in StripKey::ALL {
        round(Event::Key {
            strip: 23,
            key,
            down: true,
        });
        round(Event::Key {
            strip: 0,
            key,
            down: false,
        });
    }
    round(Event::Pad {
        key: 25,
        down: true,
    });
    round(Event::Encoder {
        encoder: 5,
        steps: -3,
    });
    round(Event::Encoder {
        encoder: 0,
        steps: 12,
    });
    let mut list = [None; MODULES];
    list[0] = Some(Module {
        kind: Kind::Faders,
        id: 0x7_1234_5678,
    });
    list[1] = Some(Module {
        kind: Kind::Keys,
        id: 1,
    });
    round(Event::Modules(Modules {
        version: VERSION,
        count: 2,
        list,
    }));
}

#[test]
fn every_command_comes_back_as_it_went() {
    let commands = [
        Command::Motor {
            strip: 11,
            value: 12345,
        },
        Command::Light {
            strip: 3,
            key: StripKey::Flash,
            colour: 42,
        },
        Command::Light {
            strip: 3,
            key: StripKey::Go,
            colour: 0,
        },
        Command::PadLight { key: 4, colour: 9 },
        Command::PadLight { key: 4, colour: 0 },
        Command::AskModules,
    ];
    for command in commands {
        let mut out = [0; 64];
        let n = command.write(&mut out);
        let mut reader = Reader::new();
        let got: [Option<Command>; 6] =
            core::array::from_fn(|at| out[..n].get(at).and_then(|byte| reader.command(*byte)));
        assert_eq!(got.iter().flatten().next(), Some(&command), "{command:?}");
    }
}

#[test]
fn running_status_clock_bytes_and_noise_are_handled() {
    // Two faders with one status byte, a MIDI clock in the middle, a stray data byte
    // before anything, and someone else's SysEx.
    let bytes = [
        0x05, 0xB0, 0, 10, 0xF8, 32, 5, 1, 20, 33, 7, 0xF0, 0x43, 1, 2, 0xF7, 0x90, 6, 100,
    ];
    let (got, n) = events(&bytes);
    assert_eq!(n, 3);
    assert_eq!(
        got[0],
        Some(Event::Fader {
            strip: 0,
            value: 10 * 128 + 5
        })
    );
    assert_eq!(
        got[1],
        Some(Event::Fader {
            strip: 1,
            value: 20 * 128 + 7
        })
    );
    assert_eq!(
        got[2],
        Some(Event::Key {
            strip: 2,
            key: StripKey::Go,
            down: true
        })
    );
}

#[test]
fn a_low_half_without_its_high_half_is_dropped() {
    let (_, n) = events(&[0xB0, 33, 7]);
    assert_eq!(n, 0);
}
