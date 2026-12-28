use super::*;

#[test]
fn a_face_seen_edge_on_is_left_out() {
    let face = |height: f32| {
        [(0.0, 0.0), (10.0, 0.0), (10.0, height), (0.0, height)].map(|(x, y)| Pos2::new(x, y))
    };
    assert!(is_seen_edge_on(&face(0.05)));
    assert!(!is_seen_edge_on(&face(1.0)), "a thin tube still shows");
}
