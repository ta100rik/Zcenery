use super::*;

#[test]
fn a_step_for_three_lights_fits_five() {
    let fan = [(90.0, -40.0), (90.0, 0.0), (90.0, 40.0)];
    let tilts: Vec<f64> = (0..5)
        .filter_map(|index| aim_of(&fan, index, 5))
        .map(|aim| aim.1)
        .collect();
    assert_eq!(tilts, [-40.0, -20.0, 0.0, 20.0, 40.0]);
    assert_eq!(aim_of(&[(10.0, 20.0)], 3, 4), Some((10.0, 20.0)));
    assert_eq!(aim_of(&fan, 0, 1), Some((90.0, -40.0)));
    assert_eq!(aim_of(&[], 0, 4), None);
}

#[test]
fn a_lean_gives_its_direction_back() {
    for (right, front) in [(35.0, 0.0), (-35.0, 0.0), (0.0, 45.0), (-20.0, -30.0)] {
        let back = lean(leaning(right, front));
        assert!((back.0 - right).abs() < 0.02 && (back.1 - front).abs() < 0.02);
    }
}

#[test]
fn left_and_right_only_differ_in_tilt() {
    let (left, right) = (leaning(-35.0, 0.0), leaning(35.0, 0.0));
    assert!((left.0 - right.0).abs() < 1e-9 && (left.1 + right.1).abs() < 1e-9);
}
