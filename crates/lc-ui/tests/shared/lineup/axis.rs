use super::TimeView;

/// A view of 1000 points that starts at the start of the night.
fn view() -> TimeView {
    let mut view = TimeView::default();
    view.drawn(1000.0, 0.0);
    view
}

fn is_near(left: f32, right: f32) -> bool {
    (left - right).abs() < 0.5
}

#[test]
fn a_block_that_fits_fills_the_view() {
    let mut view = view();
    view.fit((3600.0, 4200.0));
    let left = view.jump_now().expect("it scrolls to the block");
    assert!(is_near(view.x(3600.0) - left, 10.0));
    assert!(is_near(view.x(4200.0) - left, 990.0));
}

#[test]
fn zooming_keeps_the_time_under_the_pointer_in_place() {
    let mut view = view();
    view.drawn(1000.0, 500.0);
    let time = view.time_at(500.0 + 300.0);
    view.zoom_by(2.0, 300.0);
    let left = view.jump_now().expect("it scrolls along");
    assert!(is_near(view.x(time) - left, 300.0));
}

#[test]
fn only_a_block_out_of_view_scrolls_into_view() {
    let mut view = view();
    view.reveal((60.0, 120.0));
    assert_eq!(view.jump_now(), None);
    view.reveal((36_000.0, 36_600.0));
    let left = view.jump_now().expect("it scrolls to the block");
    assert!(is_near(view.x(36_000.0) - left, 100.0));
}

#[test]
fn labels_never_stand_too_close_together() {
    let mut view = view();
    for _ in 0..12 {
        let mut ticks = view.ticks(0.0, 1000.0);
        let (first, second) = (ticks.next(), ticks.next());
        let gap = view.x(second.expect("two labels")) - view.x(first.expect("a label"));
        assert!(gap >= 60.0, "{gap} points between two labels");
        view.zoom_by(0.7, 0.0);
    }
}
