use super::*;

#[test]
fn bigger_text_zooms_studio_d181() {
    let mut layout = StudioLayout::default();
    assert!((zoom(&layout) - 1.0).abs() < f32::EPSILON);
    layout.big = true;
    assert!(zoom(&layout) > 1.0);
}
