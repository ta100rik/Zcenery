//! Tests for the fader wing on the engine.

use super::*;
use lc_model::Show;
use lc_wing::StripKey;
use lc_wing::midi::{Command, Event, Module, PAGE_UP};

fn modules(ids: &[(u64, Kind)]) -> Modules {
    let mut out = Modules {
        version: lc_wing::VERSION,
        count: 0,
        list: [None; lc_wing::MODULES],
    };
    for (slot, (id, kind)) in ids.iter().enumerate() {
        out.list[slot] = Some(Module {
            kind: *kind,
            id: *id,
        });
    }
    out.count = ids.len() as u8;
    out
}

/// The example show with its first song picked and given 24 scenes (three pages).
fn engine() -> Engine {
    let mut show = Show::example();
    let scenes = &mut show.lineup.artists[0].songs[0].scenes;
    let first = scenes[0].clone();
    scenes.resize(24, first);
    let mut engine = Engine::new(show);
    engine.cue_song(0, 0);
    engine
}

#[test]
fn the_console_learns_which_module_sits_where() {
    let mut engine = engine();
    let mut wing = WingLink::default();
    // Bus order: B then A; on the desk A sits left of B.
    wing.handle(
        &mut engine,
        Event::Modules(modules(&[(0xB, Kind::Faders), (0xA, Kind::Faders)])),
    );
    assert_eq!(wing.learning(), Some((0, 2)));
    assert!(
        wing.feedback(&mut engine).is_empty(),
        "nothing moves while learning"
    );
    // Go on A (bus slot 1, its strip 4), then on B (slot 0).
    wing.handle(
        &mut engine,
        Event::Key {
            strip: 4,
            key: StripKey::Go,
            down: true,
        },
    );
    wing.handle(
        &mut engine,
        Event::Key {
            strip: 0,
            key: StripKey::Go,
            down: true,
        },
    );
    assert_eq!(wing.learning(), None);
    assert_eq!(wing.order(), [0xA, 0xB]);
    // The leftmost fader is A's first: scene 1. The last of B is the master.
    assert_eq!(wing.strip(&engine, 4), Strip::Scene(0));
    assert_eq!(wing.strip(&engine, 0), Strip::Scene(4));
    assert_eq!(wing.strip(&engine, 3), Strip::Master);
}

#[test]
fn an_x_touch_plays_like_a_wing_without_placing_modules_d238() {
    let mut engine = engine();
    let mut wing = WingLink::default();
    // An X-Touch: 8 faders and the main fader, no modules to place.
    wing.set_fixed(Some(9));
    assert_eq!(wing.learning(), None);
    assert_eq!(wing.strip(&engine, 0), Strip::Scene(0));
    assert_eq!(wing.strip(&engine, 7), Strip::Scene(7));
    assert_eq!(wing.strip(&engine, 8), Strip::Master);
    assert_eq!(wing.strip(&engine, 9), Strip::Empty);
    wing.handle(
        &mut engine,
        Event::Fader {
            strip: 2,
            value: TOP,
        },
    );
    assert!((engine.scene_level(2) - 1.0).abs() < 1e-9);
    // Every fader gets its motor sent, and only those nine.
    let commands = wing.feedback(&mut engine);
    let motors: Vec<u8> = commands
        .iter()
        .filter_map(|command| match command {
            Command::Motor { strip, .. } => Some(*strip),
            _ => None,
        })
        .collect();
    assert_eq!(motors, (0..9).collect::<Vec<u8>>());
    // BANK ▶ (the page-up key): the faders are the next page of scenes.
    wing.handle(
        &mut engine,
        Event::Pad {
            key: PAGE_UP,
            down: true,
        },
    );
    assert_eq!(engine.wing.page, 1);
    assert_eq!(wing.strip(&engine, 0), Strip::Scene(STRIPS));
    // Unplugged: back to the wing's modules (none here).
    wing.set_fixed(None);
    assert_eq!(wing.strip(&engine, 0), Strip::Empty);
}

#[test]
fn a_fader_plays_its_scene_and_the_motors_follow_the_engine() {
    let mut engine = engine();
    let mut wing = WingLink::new(vec![0xA]);
    wing.handle(&mut engine, Event::Modules(modules(&[(0xA, Kind::Faders)])));
    assert_eq!(wing.learning(), None, "a known module needs no learning");
    wing.handle(
        &mut engine,
        Event::Fader {
            strip: 0,
            value: TOP,
        },
    );
    assert!((engine.scene_level(0) - 1.0).abs() < 1e-9);
    wing.handle(
        &mut engine,
        Event::Fader {
            strip: 3,
            value: TOP / 2,
        },
    );
    assert!(
        (engine.output.grand_master - 0.5).abs() < 0.01,
        "the last fader is the master"
    );
    // Go on scene 2: it plays and lights green.
    wing.handle(
        &mut engine,
        Event::Key {
            strip: 1,
            key: StripKey::Go,
            down: true,
        },
    );
    let commands = wing.feedback(&mut engine);
    assert!(commands.contains(&Command::Light {
        strip: 1,
        key: StripKey::Go,
        colour: colour::PLAYING
    }));
    // Scene 2 plays at full, so its motor goes up; strip 0 is already where the hand left it.
    assert!(commands.contains(&Command::Motor {
        strip: 1,
        value: TOP
    }));
    assert!(
        wing.feedback(&mut engine).is_empty(),
        "nothing new, nothing sent"
    );
    // Back takes it down; a touched fader is never driven.
    wing.handle(&mut engine, Event::Touch { strip: 1, on: true });
    wing.handle(
        &mut engine,
        Event::Key {
            strip: 1,
            key: StripKey::Back,
            down: true,
        },
    );
    assert!(
        !wing
            .feedback(&mut engine)
            .iter()
            .any(|c| matches!(c, Command::Motor { strip: 1, .. }))
    );
}

#[test]
fn a_fader_the_motor_moves_does_not_play_on_its_own() {
    let mut engine = engine();
    let mut wing = WingLink::new(vec![0xA]);
    wing.handle(&mut engine, Event::Modules(modules(&[(0xA, Kind::Faders)])));
    wing.handle(
        &mut engine,
        Event::Key {
            strip: 1,
            key: StripKey::Go,
            down: true,
        },
    );
    engine.tick(10.0);
    assert!(wing.feedback(&mut engine).contains(&Command::Motor {
        strip: 1,
        value: TOP
    }));
    // On its way up the fader reports where it is; that must not pull the scene down.
    wing.handle(
        &mut engine,
        Event::Fader {
            strip: 1,
            value: 3000,
        },
    );
    assert!((engine.scene_level(1) - 1.0).abs() < 1e-9);
    wing.handle(
        &mut engine,
        Event::Fader {
            strip: 1,
            value: TOP - 10,
        },
    );
    // There: a hand on it sets it again.
    wing.handle(&mut engine, Event::Touch { strip: 1, on: true });
    wing.handle(
        &mut engine,
        Event::Fader {
            strip: 1,
            value: TOP / 2,
        },
    );
    assert!((engine.scene_level(1) - 0.5).abs() < 0.01);
}

#[test]
fn a_fader_whose_motor_is_stuck_waits_for_a_hand() {
    let mut engine = engine();
    let mut wing = WingLink::new(vec![0xA]);
    wing.handle(&mut engine, Event::Modules(modules(&[(0xA, Kind::Faders)])));
    // The fader sits at the bottom.
    wing.handle(&mut engine, Event::Fader { strip: 1, value: 0 });
    wing.feedback(&mut engine);
    wing.handle(
        &mut engine,
        Event::Key {
            strip: 1,
            key: StripKey::Go,
            down: true,
        },
    );
    engine.tick(10.0);
    assert!(wing.feedback(&mut engine).contains(&Command::Motor {
        strip: 1,
        value: TOP
    }));
    // The motor never moves.
    engine.tick(12.0);
    wing.feedback(&mut engine);
    assert!(wing.waits(1));
    assert!(
        engine.message.contains("motor didn't move"),
        "{}",
        engine.message
    );
    // A hand moves it, still below the level: the scene stays at full.
    wing.handle(&mut engine, Event::Touch { strip: 1, on: true });
    wing.handle(
        &mut engine,
        Event::Fader {
            strip: 1,
            value: 3000,
        },
    );
    assert!((engine.scene_level(1) - 1.0).abs() < 1e-9);
    // At the level it takes over, and plays from there.
    wing.handle(
        &mut engine,
        Event::Fader {
            strip: 1,
            value: TOP - 10,
        },
    );
    assert!(!wing.waits(1));
    wing.handle(
        &mut engine,
        Event::Fader {
            strip: 1,
            value: TOP / 2,
        },
    );
    assert!((engine.scene_level(1) - 0.5).abs() < 0.01);
}

#[test]
fn a_stuck_fader_also_takes_over_when_it_passes_the_level() {
    let mut engine = engine();
    let mut wing = WingLink::new(vec![0xA]);
    wing.handle(&mut engine, Event::Modules(modules(&[(0xA, Kind::Faders)])));
    // A hand left the fader at the top, then the screen took the scene to half; the
    // motor should follow, but it is off.
    wing.handle(&mut engine, Event::Touch { strip: 0, on: true });
    wing.handle(
        &mut engine,
        Event::Fader {
            strip: 0,
            value: TOP,
        },
    );
    wing.handle(
        &mut engine,
        Event::Touch {
            strip: 0,
            on: false,
        },
    );
    engine.scene_fader(0, 0.5);
    engine.tick(1.0);
    wing.feedback(&mut engine);
    engine.tick(3.0);
    wing.feedback(&mut engine);
    assert!(wing.waits(0));
    wing.handle(
        &mut engine,
        Event::Fader {
            strip: 0,
            value: TOP / 4 * 3,
        },
    );
    assert!(
        (engine.scene_level(0) - 0.5).abs() < 0.01,
        "still above: no jump"
    );
    // A fast hand jumps past the level between two reports.
    wing.handle(
        &mut engine,
        Event::Fader {
            strip: 0,
            value: TOP / 5,
        },
    );
    assert!(!wing.waits(0));
    assert!((engine.scene_level(0) - 0.2).abs() < 0.01);
}

#[test]
fn the_wing_test_shows_everything_and_plays_nothing() {
    let mut engine = engine();
    let mut wing = WingLink::new(vec![0xA]);
    wing.handle(&mut engine, Event::Modules(modules(&[(0xA, Kind::Faders)])));
    wing.feedback(&mut engine);
    wing.start_test();
    let before = engine.scene_level(0);
    wing.handle(
        &mut engine,
        Event::Fader {
            strip: 0,
            value: TOP,
        },
    );
    wing.handle(
        &mut engine,
        Event::Key {
            strip: 2,
            key: StripKey::Flash,
            down: true,
        },
    );
    wing.handle(&mut engine, Event::Touch { strip: 3, on: true });
    assert!(
        (engine.scene_level(0) - before).abs() < 1e-9,
        "the show doesn't play"
    );
    let test = wing.test().cloned().unwrap_or_default();
    assert_eq!(test.faders.get(&0), Some(&TOP));
    assert!(test.down.contains(&(2, 1)) && test.touched.contains(&3));
    // The held key lights; the motors go where the test sends them.
    wing.test_motors(TOP / 2);
    let commands = wing.feedback(&mut engine);
    assert!(commands.contains(&Command::Light {
        strip: 2,
        key: StripKey::Flash,
        colour: colour::PLAYING
    }));
    assert_eq!(
        commands
            .iter()
            .filter(|c| matches!(c, Command::Motor { value, .. } if *value == TOP / 2))
            .count(),
        4
    );
    wing.test_next_colour();
    assert!(wing.feedback(&mut engine).contains(&Command::Light {
        strip: 0,
        key: StripKey::Go,
        colour: colour::PLAYING
    }));
    // Done: the motors follow the show again.
    wing.stop_test();
    assert!(
        wing.feedback(&mut engine)
            .iter()
            .any(|c| matches!(c, Command::Motor { strip: 0, .. }))
    );
}

#[test]
fn a_new_page_moves_every_motor() {
    let mut engine = engine();
    let mut wing = WingLink::new(vec![0xA, 0xB, 0xC]);
    wing.handle(
        &mut engine,
        Event::Modules(modules(&[
            (0xA, Kind::Faders),
            (0xB, Kind::Faders),
            (0xC, Kind::Faders),
        ])),
    );
    wing.feedback(&mut engine);
    // The modules report where their faders are: all at the bottom, where they should be.
    for strip in 0..12 {
        wing.handle(&mut engine, Event::Fader { strip, value: 0 });
    }
    wing.handle(&mut engine, Event::Touch { strip: 0, on: true });
    wing.handle(
        &mut engine,
        Event::Fader {
            strip: 0,
            value: TOP,
        },
    );
    wing.handle(
        &mut engine,
        Event::Touch {
            strip: 0,
            on: false,
        },
    );
    wing.feedback(&mut engine);
    engine.wing_turn(1);
    let moved = wing.feedback(&mut engine);
    assert!(
        moved.contains(&Command::Motor { strip: 0, value: 0 }),
        "{moved:?}"
    );
}
