use std::time::Instant;

use lc_core::WingLink;
use lc_engine::Engine;
use lc_model::Show;
use lc_wing::{StripKey, TOP};

use super::sim::SimWing;
use super::*;
use lc_wing::update::{Fail, Target};

#[test]
fn the_wing_is_found_by_its_usb_name() {
    let cards = " 0 [PCH            ]: HDA-Intel - HDA Intel PCH\n                      HDA Intel PCH at 0xf\n 2 [Zcenery        ]: USB-Audio - Zcenery Wing\n                      Bites and Bytes Zcenery Wing at usb-0000";
    assert_eq!(card(cards), Some(2));
    assert_eq!(card(" 0 [PCH ]: HDA-Intel - HDA Intel PCH"), None);
}

/// Runs the console's side until `done` or a few seconds pass.
fn until(
    wing: &mut MidiWing,
    link: &mut WingLink,
    engine: &mut Engine,
    mut done: impl FnMut(&WingLink, &Engine) -> bool,
) -> bool {
    let start = Instant::now();
    let clock = engine.now;
    // Bounded but generous: a busy machine (a build next to the tests) may starve the
    // simulated wing's thread for a while; done() ends it as soon as it holds.
    while start.elapsed() < Duration::from_secs(30) {
        for event in wing.events() {
            link.handle(engine, event);
        }
        engine.tick(start.elapsed().as_secs_f64() + clock);
        let commands = link.feedback(engine);
        wing.send(&commands);
        if done(link, engine) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    false
}

#[test]
fn new_firmware_reaches_every_board_and_a_failed_flash_changes_nothing() {
    let desk = SimWing::new(&[0xA1, 0xB2]);
    let wing = MidiWing::with(desk.opener(), Duration::from_millis(20));
    let mut link = WingLink::default();
    let mut engine = engine();
    let mut port = wing.clone();
    assert!(until(&mut port, &mut link, &mut engine, |link, _| link
        .module_ids()
        .len()
        == 2));
    let image: Vec<u8> = (0..5000u32).map(|at| (at * 31 % 256) as u8).collect();
    let mut seen = 0;
    for id in link.module_ids() {
        wing.update(Target::Module(id), &image, &mut |done, _| seen = done)
            .unwrap();
    }
    assert_eq!(seen, image.len());
    assert_eq!(desk.firmware(0), image);
    assert_eq!(desk.firmware(1), image);
    wing.update(Target::Programmer, &image, &mut |_, _| {})
        .unwrap();
    assert_eq!(desk.programmer_firmware(), image);

    // A module whose flash fails keeps what it runs.
    desk.break_flash(1);
    let newer = vec![9u8; 9000];
    let ids = link.module_ids();
    let broken = ids.iter().copied().find(|id| {
        wing.update(Target::Module(*id), &newer, &mut |_, _| {})
            .is_err()
    });
    assert!(broken.is_some());
    assert_eq!(desk.firmware(1), image, "the old firmware stays");
    assert_eq!(
        wing.update(Target::Module(42), &newer, &mut |_, _| {}),
        Err(UpdateError::Failed(Fail::NoModule))
    );
}

fn engine() -> Engine {
    let mut show = Show::example();
    let scenes = &mut show.lineup.artists[0].songs[0].scenes;
    let first = scenes[0].clone();
    scenes.resize(12, first);
    let mut engine = Engine::new(show);
    engine.cue_song(0, 0);
    engine
}

#[test]
fn a_simulated_wing_is_learned_played_and_followed() {
    let desk = SimWing::new(&[0xA1, 0xB2]);
    let mut wing = MidiWing::with(desk.opener(), Duration::from_millis(20));
    let mut link = WingLink::default();
    let mut engine = engine();

    // New modules: the console asks for Go on each, left to right.
    assert!(until(&mut wing, &mut link, &mut engine, |link, _| link
        .learning()
        == Some((0, 2))));
    for module in 0..2 {
        desk.key(module, 0, StripKey::Go, true);
        assert!(until(&mut wing, &mut link, &mut engine, |link, _| {
            link.learning().is_none_or(|(done, _)| done > module)
        }));
        desk.key(module, 0, StripKey::Go, false);
    }
    assert_eq!(link.order(), [0xA1, 0xB2]);

    // A hand on the leftmost fader plays scene 1.
    desk.hold(0, 0, TOP);
    assert!(until(&mut wing, &mut link, &mut engine, |_, engine| engine
        .scene_level(0)
        > 0.99));
    desk.let_go(0, 0);

    // Go under fader 2 plays scene 2 at full: its motor brings the fader up and the key lights.
    desk.key(0, 1, StripKey::Go, true);
    let ok = until(&mut wing, &mut link, &mut engine, |_, _| {
        desk.fader(0, 1) > TOP - 200
    });
    assert!(
        ok,
        "fader {} scene {} {:?}",
        desk.fader(0, 1),
        engine.scene_level(1),
        link.strip(&engine, 1)
    );
    desk.key(0, 1, StripKey::Go, false);
    assert!(until(&mut wing, &mut link, &mut engine, |_, _| {
        desk.light(0, 1, StripKey::Go) == lc_core::wing::colour::PLAYING
    }));

    // Unplugged, the console forgets the modules; plugged back, it knows them again.
    desk.plug(false);
    let start = Instant::now();
    while wing.connected() && start.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(!wing.connected());
    assert!(until(&mut wing, &mut link, &mut engine, |link, engine| {
        (0..24).all(|strip| link.strip(engine, strip) == lc_core::wing::Strip::Empty)
    }));
    desk.plug(true);
    assert!(until(&mut wing, &mut link, &mut engine, |link, engine| {
        link.learning().is_none()
            && (0..24).any(|strip| link.strip(engine, strip) == lc_core::wing::Strip::Master)
    }));
    assert!(wing.connected());
}
