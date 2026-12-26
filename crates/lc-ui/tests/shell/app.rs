//! Tests: the pace of the pictures on screen.

use super::*;

const fn ms(milliseconds: u64) -> Duration {
    Duration::from_millis(milliseconds)
}

#[test]
fn work_on_a_picture_does_not_slow_the_next_one_down() {
    let last_due = Instant::now();
    let (due, wait) = next_picture(last_due, last_due + ms(10));
    assert_eq!((due, wait), (last_due + ms(33), ms(23)));
}

#[test]
fn after_a_slow_picture_the_next_comes_at_once_without_catching_up() {
    let last_due = Instant::now();
    let now = last_due + ms(200);
    assert_eq!(next_picture(last_due, now), (now, Duration::ZERO));
}

#[test]
fn an_early_picture_is_followed_within_one_pace() {
    let now = Instant::now();
    assert_eq!(next_picture(now + ms(30), now).1, ms(33));
}
