//! Tests: the pace of the pictures on screen, and when Studio rests.

use super::*;

const fn ms(milliseconds: u64) -> Duration {
    Duration::from_millis(milliseconds)
}

#[test]
fn work_on_a_picture_does_not_slow_the_next_one_down() {
    let last_due = Instant::now();
    let (due, wait) = next_picture(last_due, last_due + ms(10), PACE);
    assert_eq!((due, wait), (last_due + ms(33), ms(23)));
}

#[test]
fn after_a_slow_picture_the_next_comes_at_once_without_catching_up() {
    let last_due = Instant::now();
    let now = last_due + ms(200);
    assert_eq!(next_picture(last_due, now, PACE), (now, Duration::ZERO));
}

#[test]
fn an_early_picture_is_followed_within_one_pace() {
    let now = Instant::now();
    assert_eq!(next_picture(now + ms(30), now, PACE).1, ms(33));
}

#[test]
fn a_screen_that_may_not_rest_keeps_the_full_pace() {
    let start = Instant::now();
    let mut pace = Pace::starting(start);
    let later = start + SETTLE * 10;
    assert_eq!(pace.wait(later, false, false), Duration::ZERO);
    assert_eq!(pace.wait(later, false, false), PACE);
}

#[test]
fn a_still_screen_rests_once_it_has_settled() {
    let start = Instant::now();
    let mut pace = Pace::starting(start);
    assert_eq!(pace.wait(start, false, true), PACE);
    let settled = start + PACE + SETTLE;
    assert_eq!(pace.wait(settled, false, true), Duration::ZERO);
    assert_eq!(pace.wait(settled, false, true), REST_PACE);
}

#[test]
fn movement_brings_the_full_pace_back() {
    let start = Instant::now();
    let mut pace = Pace::starting(start);
    let rested = start + SETTLE * 3;
    pace.wait(rested, false, true);
    assert_eq!(pace.wait(rested, true, true), PACE);
    assert_eq!(pace.wait(rested + PACE, false, true), PACE);
}

#[test]
fn a_changed_stage_is_movement_once() {
    let mut engine = Engine::example();
    let mut pace = Pace::starting(Instant::now());
    engine.tick(0.0);
    assert!(pace.sees_movement(&engine));
    assert!(!pace.sees_movement(&engine));
    engine.set_grand_master(0.5);
    engine.tick(1.0);
    assert!(pace.sees_movement(&engine));
}

#[test]
fn a_message_is_movement() {
    let mut engine = Engine::example();
    let mut pace = Pace::starting(Instant::now());
    pace.sees_movement(&engine);
    engine.say("Saved");
    assert!(pace.sees_movement(&engine));
}

#[test]
fn a_playing_song_keeps_moving() {
    let mut engine = Engine::example();
    let mut pace = Pace::starting(Instant::now());
    engine.song_start(0, 0);
    pace.sees_movement(&engine);
    assert!(pace.sees_movement(&engine));
}
