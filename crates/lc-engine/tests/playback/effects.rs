use super::*;

#[test]
fn a_chase_lights_one_at_a_time_and_a_fan_keeps_its_middle_d224() {
    let chase = Effect::shaped(Attribute::Dim, Shape::Chase, 4.0, 100.0);
    // Four beats a cycle at 120 BPM: two seconds of the effect clock.
    assert!((chase.cycles_per_sec() - 0.5).abs() < 1e-9);
    for step in 0..8 {
        let sec = f64::from(step) * 0.25 + 0.01;
        let on: Vec<usize> = (0..8)
            .filter(|index| wave(&chase, *index, 8, sec, 0.0) > 0.5)
            .collect();
        assert_eq!(on.len(), 1, "one at a time at {sec}");
    }
    let fan = Effect::shaped(Attribute::Pan, Shape::Fan, 2.0, 60.0);
    let mut look = FixtureLook::default();
    apply_effect(&mut look, &fan, 2, 5, 0.25, 1.0);
    assert!(look.pan.abs() < 1e-9, "the middle stays");
    let (mut left, mut right) = (FixtureLook::default(), FixtureLook::default());
    apply_effect(&mut left, &fan, 0, 5, 0.25, 1.0);
    apply_effect(&mut right, &fan, 4, 5, 0.25, 1.0);
    assert!(
        left.pan < -10.0 && right.pan > 10.0,
        "{} {}",
        left.pan,
        right.pan
    );
    assert!((left.pan + right.pan).abs() < 1e-9, "evenly to both sides");
}
