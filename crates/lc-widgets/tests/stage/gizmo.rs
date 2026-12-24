use super::*;

#[test]
fn turns_snap_to_fifteen_degrees_unless_shift_is_held() {
    assert!((snap(52.0, false) - 45.0).abs() < 1e-9);
    assert!((snap(53.0, false) - 60.0).abs() < 1e-9);
    assert!((snap(53.0, true) - 53.0).abs() < 1e-9);
}

#[test]
fn a_point_off_a_line_is_measured_to_its_nearest_spot() {
    let (from, to) = (Pos2::new(0.0, 0.0), Pos2::new(10.0, 0.0));
    assert!((off_line(Pos2::new(5.0, 3.0), from, to) - 3.0).abs() < 1e-4);
    assert!((off_line(Pos2::new(14.0, 3.0), from, to) - 5.0).abs() < 1e-4);
}
