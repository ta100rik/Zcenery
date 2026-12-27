use super::*;

#[test]
fn f2_to_f6_are_screen_1s_tabs_in_their_order() {
    let tabs: Vec<View> = crate::shared::screen1::VIEWS
        .iter()
        .map(|(view, _, _)| *view)
        .collect();
    let keys: Vec<View> = VIEW_KEYS.iter().map(|(_, view)| *view).collect();
    // Power & DMX (D183) and Live's Palettes (D214) come after them, without a key: F7
    // on turns the fader pages.
    assert_eq!(tabs[..keys.len()], keys);
    assert_eq!(tabs[keys.len()..], [View::Plan, View::Palettes]);
}

/// One frame with a 100×100 knob at the top left and the mouse at `at`; gives its steps.
fn frame(ctx: &egui::Context, at: egui::Pos2, events: Vec<egui::Event>) -> f64 {
    let mut ev = vec![egui::Event::PointerMoved(at)];
    ev.extend(events);
    let input = egui::RawInput {
        events: ev,
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            Vec2::new(400.0, 300.0),
        )),
        ..Default::default()
    };
    let mut got = 0.0;
    let mut out = ctx.run_ui(input, |ui| {
        let (_, response) = ui.allocate_exact_size(Vec2::splat(100.0), egui::Sense::drag());
        got = turn(ui, &response);
    });
    out.textures_delta.clear();
    got
}

fn wheel(y: f32) -> egui::Event {
    egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: Vec2::new(0.0, y),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: Modifiers::NONE,
    }
}

fn key(key: K) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn the_wheel_and_arrows_turn_what_is_under_the_mouse() {
    let ctx = egui::Context::default();
    let on = egui::pos2(50.0, 50.0);
    frame(&ctx, on, vec![]); // the mouse arrives
    assert_eq!(
        frame(&ctx, on, vec![wheel(1.0)]),
        1.0,
        "a notch up is a step up"
    );
    assert_eq!(frame(&ctx, on, vec![wheel(-1.0), wheel(-1.0)]), -2.0);
    assert_eq!(frame(&ctx, on, vec![key(K::ArrowUp)]), 1.0, "↑ over it");
    assert_eq!(frame(&ctx, on, vec![key(K::ArrowDown)]), -1.0, "↓ over it");
    let off = egui::pos2(300.0, 250.0);
    frame(&ctx, off, vec![]);
    assert_eq!(
        frame(&ctx, off, vec![wheel(1.0), key(K::ArrowUp)]),
        0.0,
        "not under the mouse"
    );
}

#[test]
fn the_key_map_names_every_group_once() {
    let mut groups: Vec<&str> = MAP.iter().map(|(group, _)| *group).collect();
    groups.dedup();
    assert_eq!(groups.len(), MAP.len());
    assert!(MAP.iter().all(|(_, rows)| !rows.is_empty()));
}
