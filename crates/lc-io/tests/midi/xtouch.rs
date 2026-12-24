use super::*;

fn events(bytes: &[u8]) -> Vec<Event> {
    let mut decoder = Decoder::default();
    bytes
        .iter()
        .filter_map(|byte| decoder.feed(*byte))
        .collect()
}

#[test]
fn finds_both_models_in_the_sound_cards() {
    let cards = " 0 [PCH            ]: HDA-Intel - HDA Intel PCH\n \
                 1 [XTouch         ]: USB-Audio - X-Touch\n";
    assert_eq!(card(cards), Some(1));
    assert_eq!(
        card(" 2 [COMPACT ]: USB-Audio - X-TOUCH COMPACT\n"),
        Some(2)
    );
    assert_eq!(card(" 0 [Zcenery ]: USB-Audio - Zcenery\n"), None);
}

#[test]
fn mackie_control_in_becomes_the_wings_events() {
    // Fader 3 at the top, then (running status) at the bottom; the main fader halfway.
    assert_eq!(
        events(&[0xE2, 0x7F, 0x7F, 0x00, 0x00, 0xE8, 0x00, 0x40]),
        vec![
            Event::Fader {
                strip: 2,
                value: TOP
            },
            Event::Fader { strip: 2, value: 0 },
            Event::Fader {
                strip: MAIN,
                value: 8192
            },
        ]
    );
    // SELECT 1 down and up (velocity 0), SOLO 2, MUTE 8, a touch, the transport, bank.
    assert_eq!(
        events(&[
            0x90, 24, 127, 0x90, 24, 0, 0x90, 9, 127, 0x80, 23, 0, 0x90, 105, 127, 0x90, 92, 127,
            0x90, 91, 127, 0x90, 47, 127,
        ]),
        vec![
            Event::Key {
                strip: 0,
                key: StripKey::Go,
                down: true
            },
            Event::Key {
                strip: 0,
                key: StripKey::Go,
                down: false
            },
            Event::Key {
                strip: 1,
                key: StripKey::Flash,
                down: true
            },
            Event::Key {
                strip: 7,
                key: StripKey::Back,
                down: false
            },
            Event::Touch { strip: 1, on: true },
            Event::Key {
                strip: MAIN,
                key: StripKey::Go,
                down: true
            },
            Event::Key {
                strip: MAIN,
                key: StripKey::Back,
                down: true
            },
            Event::Pad {
                key: PAGE_UP,
                down: true
            },
        ]
    );
    // A clock byte in the middle and keys Zcenery doesn't use change nothing.
    assert_eq!(
        events(&[0xE0, 0xF8, 0x10, 0x20, 0x90, 0x5E, 127]),
        vec![Event::Fader {
            strip: 0,
            value: 0x20 << 7 | 0x10
        }]
    );
}

#[test]
fn motors_and_lights_go_out_as_mackie_control() {
    assert_eq!(
        encode(&Command::Motor {
            strip: MAIN,
            value: TOP
        }),
        vec![0xE8, 0x7F, 0x7F]
    );
    let light = |strip, key, colour| encode(&Command::Light { strip, key, colour });
    assert_eq!(light(2, StripKey::Go, colour::PLAYING), vec![0x90, 26, 127]);
    assert_eq!(light(0, StripKey::Go, colour::STORE), vec![0x90, 24, 1]);
    assert_eq!(light(7, StripKey::Flash, colour::DIM), vec![0x90, 15, 0]);
    // No keys under the main fader, and no tenth fader.
    assert!(light(MAIN, StripKey::Go, colour::PLAYING).is_empty());
    assert!(encode(&Command::Motor { strip: 9, value: 0 }).is_empty());
}

#[test]
fn the_simulated_x_touch_plays_through_the_port() {
    let (opener, hand, heard) = sim::xtouch();
    let mut port = XTouch::with(opener, Duration::from_millis(10));
    let wait = || std::thread::sleep(Duration::from_millis(50));
    wait();
    assert!(port.connected());
    assert_eq!(port.faders(), Some(FADERS));
    hand.send(vec![0x90, 24, 127]).ok();
    wait();
    assert_eq!(
        port.events(),
        vec![Event::Key {
            strip: 0,
            key: StripKey::Go,
            down: true
        }]
    );
    // A motor goes to the top: the X-Touch heard it, and its fader says it got there.
    port.send(&[Command::Motor {
        strip: 4,
        value: TOP,
    }]);
    wait();
    assert_eq!(*lock(&heard), vec![0xE4, 0x7F, 0x7F]);
    assert_eq!(
        port.events(),
        vec![Event::Fader {
            strip: 4,
            value: TOP
        }]
    );
}
