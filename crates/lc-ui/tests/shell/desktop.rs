use super::*;

#[test]
fn screen_2_takes_the_monitor_without_the_main_window() {
    let main_on = |main, count| Monitors { count, main }.second();
    assert_eq!(main_on(0, 2), Some(1));
    assert_eq!(main_on(1, 2), Some(0));
    assert_eq!(main_on(2, 3), Some(0));
    assert_eq!(
        main_on(0, 1),
        None,
        "one monitor: both screens in one window"
    );
}
