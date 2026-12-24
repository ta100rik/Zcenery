use super::*;

/// A fader that moves in proportion to its power: full travel in about 160 ms at full power.
fn run(motor: &mut Motor, mut at: u16, touch_at: Option<u32>) -> (u16, u32) {
    let mut ms = 0;
    while motor.target().is_some() && ms < 2000 {
        let duty = motor.step(at, touch_at.is_some_and(|t| ms >= t), 1);
        at = (i32::from(at) + i32::from(duty) / 10).clamp(0, i32::from(TOP)) as u16;
        ms += 1;
    }
    (at, ms)
}

#[test]
fn a_fader_gets_there_and_stops() {
    let mut motor = Motor::default();
    motor.go_to(Some(12000));
    let (at, ms) = run(&mut motor, 0, None);
    assert!(at.abs_diff(12000) <= NEAR, "{at}");
    assert!(ms < 500, "{ms} ms");
    assert_eq!(motor.step(at, false, 1), 0);
}

#[test]
fn a_hand_wins_and_the_target_is_forgotten() {
    let mut motor = Motor::default();
    motor.go_to(Some(TOP));
    let (_, ms) = run(&mut motor, 0, Some(20));
    assert_eq!(ms, 21);
    assert_eq!(motor.target(), None);
    assert_eq!(
        motor.step(100, false, 1),
        0,
        "no snapping back after the hand lets go"
    );
}

#[test]
fn a_stuck_fader_gives_up() {
    let mut motor = Motor::default();
    motor.go_to(Some(TOP));
    let mut ms = 0;
    while motor.step(0, false, 10) != 0 {
        ms += 10;
    }
    assert!((GIVE_UP_MS..GIVE_UP_MS + 20).contains(&ms), "{ms}");
}
