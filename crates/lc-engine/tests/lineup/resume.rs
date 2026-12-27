use super::*;
use lc_model::Show;

#[test]
fn the_console_comes_back_where_the_show_was() {
    let mut engine = Engine::new(crate::generic_example());
    engine.song_start(0, 1);
    engine.scene_go(1);
    engine.scene_fader(0, 0.4);
    engine.scene_fader(1, 0.7);
    engine.set_grand_master(0.6);
    let point = engine.resume_point();
    let text = serde_json::to_string(&point).unwrap_or_default();

    // The power goes; the console starts again with the same show.
    let mut again = Engine::new(crate::generic_example());
    let point: Resume = serde_json::from_str(&text).unwrap_or_default();
    assert!(again.resume(&point, Duration::ZERO).is_some());
    assert_eq!(again.playing(), Some((0, 1, 1)));
    assert!((again.scene_level(0) - 0.4).abs() < 1e-9);
    assert!(
        (again.scene_level(1) - 0.7).abs() < 1e-9,
        "the playing scene's own level"
    );
    assert!((again.output.grand_master - 0.6).abs() < 1e-9);
    assert_eq!(again.resume_point(), engine.resume_point());

    // Another show: nothing to bring back.
    let mut other = Engine::new(Show::new("Other"));
    assert!(other.resume(&point, Duration::ZERO).is_none());
}

/// The example show with its first song playing: scene 2 starts at 10 s, scene 3 on bar 11 (at
/// 120 beats a minute that is at 20 s).
fn playing_until(sec: f64) -> Engine {
    let mut engine = Engine::new(crate::generic_example());
    let song = &mut engine.show.lineup.artists[0].songs[0];
    song.bpm = 120.0;
    song.len = 60.0;
    (song.scenes[1].trig, song.scenes[1].at) = (lc_model::Trigger::Time, 10.0);
    (song.scenes[2].trig, song.scenes[2].at) = (lc_model::Trigger::Bar, 11.0);
    engine.song_start(0, 0);
    engine.tick(sec);
    engine
}

/// The console again after a crash `away` seconds ago, one tick later.
fn back_after(engine: &Engine, away: f64) -> Engine {
    let mut again = Engine::new(engine.show.clone());
    let said = again.resume(&engine.resume_point(), Duration::from_secs_f64(away));
    assert!(said.is_some());
    again.tick(0.0);
    again
}

fn seconds_in(engine: &Engine) -> f64 {
    engine.lineup.play.as_ref().map_or(0.0, |play| play.sec)
}

#[test]
fn a_song_goes_on_where_the_music_is_by_now() {
    let again = back_after(&playing_until(5.0), 3.0);
    assert!((seconds_in(&again) - 8.0).abs() < 1e-9);
    assert_eq!(again.playing(), Some((0, 0, 0)));
}

#[test]
fn scenes_that_started_meanwhile_are_caught_up() {
    let on_time = back_after(&playing_until(5.0), 6.0);
    assert_eq!(on_time.playing(), Some((0, 0, 1)));
    let on_a_bar = back_after(&playing_until(5.0), 16.0);
    assert_eq!(on_a_bar.playing(), Some((0, 0, 2)));
}

#[test]
fn a_song_that_ended_meanwhile_is_over() {
    let again = back_after(&playing_until(5.0), 600.0);
    assert_eq!(again.countdown().song_left, Some(0.0));
}

#[test]
fn a_live_song_keeps_its_tapped_tempo() {
    let mut engine = playing_until(0.0);
    engine.show.lineup.artists[0].songs[0].live = true;
    engine.tempo.tap_bpm = 240.0;
    engine.tick(5.0);
    let again = back_after(&engine, 1.0);
    let bar = again.lineup.play.as_ref().map(|play| play.bar);
    assert_eq!(bar, Some(7), "24 beats are 6 whole bars");
}

#[test]
fn an_older_file_starts_the_song_again() {
    let mut point = playing_until(5.0).resume_point();
    point.position = None;
    let mut again = Engine::new(crate::generic_example());
    assert!(again.resume(&point, Duration::from_secs(3)).is_some());
    assert!(seconds_in(&again).abs() < 1e-9);
}

#[test]
fn only_a_change_needs_a_new_file() {
    let mut engine = playing_until(1.0);
    let written = engine.resume_point();
    engine.tick(5.0);
    let four_seconds = Duration::from_secs(4);
    assert!(engine.resume_point().follows(&written, four_seconds));

    engine.song_start(0, 0);
    assert!(!engine.resume_point().follows(&written, four_seconds));
}
