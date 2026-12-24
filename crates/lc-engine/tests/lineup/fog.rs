use super::*;
use lc_model::{FogTimer, Show};

/// The example's rig (it has a hazer) with one song without scenes, on a timer: 10 s
/// on, 20 s off.
fn engine() -> (Engine, u32) {
    let mut engine = Engine::new(Show {
        lineup: lc_model::Lineup::default(),
        ..crate::generic_example()
    });
    let hazer = engine.smoke_fixtures()[0];
    engine.show.lineup.artists[0].songs[0].smoke = Some(FogTimer {
        on: 10.0,
        off: 20.0,
        level: 60.0,
    });
    (engine, hazer)
}

fn haze(engine: &Engine, id: u32) -> f64 {
    engine.on_stage().get(&id).map_or(0.0, |out| out.dim)
}

fn run(engine: &mut Engine, from: f64, to: f64) -> f64 {
    run_in_steps(engine, from, to, 0.1)
}

/// For the stretches of an hour: a tick every second keeps the test fast.
fn run_an_hour(engine: &mut Engine, from: f64, to: f64) -> f64 {
    run_in_steps(engine, from, to, 1.0)
}

fn run_in_steps(engine: &mut Engine, from: f64, to: f64, step: f64) -> f64 {
    let mut time = from;
    while time < to {
        time += step;
        engine.tick(time);
    }
    time
}

#[test]
fn a_song_runs_the_hazer_on_its_timer() {
    let (mut engine, hazer) = engine();
    engine.tick(0.0);
    assert!(haze(&engine, hazer) < 1e-9, "nothing plays: no haze");
    engine.song_start(0, 0);
    let time = run(&mut engine, 0.0, 5.0);
    assert!(
        (haze(&engine, hazer) - 60.0).abs() < 1e-9,
        "on, at its level"
    );
    let time = run(&mut engine, time, 15.0);
    assert!(haze(&engine, hazer) < 1e-9, "resting");
    run(&mut engine, time, 32.0);
    assert!(haze(&engine, hazer) > 0.0, "on again");
}

#[test]
fn blackout_the_end_of_the_show_and_quitting_stop_it() {
    let (mut engine, hazer) = engine();
    engine.song_start(0, 0);
    let time = run(&mut engine, 0.0, 2.0);
    engine.set_grand_master(0.0);
    let time = run(&mut engine, time, 3.0);
    assert!(haze(&engine, hazer) < 1e-9);
    assert_eq!(engine.smoke.cut, Some(Cut::Blackout));
    engine.set_grand_master(1.0);
    let time = run(&mut engine, time, 4.0);
    assert!(haze(&engine, hazer) > 0.0, "back with the lights");
    // The Haze button is on when the line-up stops: it goes off.
    engine.set_haze(true);
    engine.lineup_stop();
    let time = run(&mut engine, time, 5.0);
    assert!(!engine.output.haze && haze(&engine, hazer) < 1e-9);
    // Quitting: nothing brings it back.
    engine.smoke_stop();
    engine.set_haze(true);
    run(&mut engine, time, 6.0);
    assert!(haze(&engine, hazer) < 1e-9);
}

#[test]
fn without_a_limit_it_runs_the_whole_hour() {
    let (mut engine, hazer) = engine();
    assert_eq!(engine.smoke_used().1, None, "no limit by default");
    engine.set_haze(true);
    run_an_hour(&mut engine, 0.0, 3700.0);
    assert_eq!(engine.smoke.cut, None);
    assert!(haze(&engine, hazer) > 0.0);
}

#[test]
fn the_hour_limit_stops_it_and_lets_it_go_again() {
    let (mut engine, hazer) = engine();
    engine.show.smoke.per_hour = Some(2.0);
    engine.set_haze(true);
    // Two minutes at full fill the hour's limit.
    let time = run(&mut engine, 0.0, 121.0);
    assert_eq!(engine.smoke.cut, Some(Cut::Limit));
    assert!(engine.message_is_error);
    assert!(haze(&engine, hazer) < 1e-9);
    let (used, limit) = engine.smoke_used();
    assert!((used - 2.0).abs() < 0.05 && limit == Some(2.0));
    // An hour later the first minutes have gone out of the count.
    run_an_hour(&mut engine, time, 3610.0);
    assert_eq!(engine.smoke.cut, None);
    assert!(haze(&engine, hazer) > 0.0);
}
