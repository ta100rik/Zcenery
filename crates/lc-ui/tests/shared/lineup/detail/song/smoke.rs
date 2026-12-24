#[test]
fn a_timer_adds_up_per_hour_d227() {
    let smoke = lc_model::FogTimer {
        on: 10.0,
        off: 50.0,
        level: 100.0,
    };
    assert!((super::smoke_minutes(smoke) - 10.0).abs() < 1e-9);
    let half = lc_model::FogTimer {
        level: 50.0,
        ..smoke
    };
    assert!((super::smoke_minutes(half) - 5.0).abs() < 1e-9);
}
