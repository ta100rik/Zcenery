//! The magic sheet: the stage from above on screen 2, to select fixtures by where they hang.

use super::*;

/// The magic sheet: a top view of the stage; tap fixtures to select them.
pub fn magic(ui: &mut Ui, engine: &mut Engine) {
    let size = ui.available_size().max(Vec2::new(200.0, 160.0));
    let (resp, painter) = ui.allocate_painter(size, Sense::click());
    let bounds = resp.rect;
    painter.rect_filled(bounds, 8.0, Color32::from_rgb(2, 3, 4));
    let at = |x: f64, z: f64| {
        Pos2::new(
            bounds.left() + ((x + 9.0) / 18.0) as f32 * bounds.width(),
            bounds.top() + ((z + 5.5) / 10.0) as f32 * bounds.height(),
        )
    };
    for pc in engine
        .show
        .scenery
        .iter()
        .filter(|piece| piece.kind != PieceKind::Person)
    {
        let [w, depth] = pc.footprint();
        let rr = Rect::from_two_pos(
            at(pc.x - w / 2.0, pc.z - depth / 2.0),
            at(pc.x + w / 2.0, pc.z + depth / 2.0),
        );
        painter.rect(
            rr,
            3.0,
            piece_colour(pc.kind),
            Stroke::new(1.0, LINE),
            StrokeKind::Inside,
        );
    }
    painter.text(
        bounds.center_bottom() + Vec2::new(0.0, -6.0),
        egui::Align2::CENTER_BOTTOM,
        tr("Top view · audience side"),
        egui::FontId::proportional(13.0),
        DIM,
    );
    let mut tap = None;
    for fixture in &engine.show.fixtures {
        let pos = engine.show.position(fixture);
        let centre = at(pos[0], pos[2]);
        let out = engine
            .output
            .fixtures
            .get(&fixture.id)
            .copied()
            .unwrap_or_default();
        let on = engine.programmer.selection.contains(&fixture.id);
        painter.circle(
            centre,
            15.0,
            theme::light(&out, 0.1),
            Stroke::new(if on { 3.0 } else { 1.0 }, if on { SEL } else { LINE }),
        );
        painter.text(
            centre,
            egui::Align2::CENTER_CENTER,
            fixture.id.to_string(),
            egui::FontId::proportional(11.0),
            Color32::WHITE,
        );
        if resp.clicked()
            && resp
                .interact_pointer_pos()
                .is_some_and(|pointer| pointer.distance(centre) < 16.0)
        {
            tap = Some(fixture.id);
        }
    }
    if let Some(id) = tap {
        engine.tap(id, resp.double_clicked());
    }
}

/// Where a fixture hangs, in words.
#[must_use]
pub fn on_what(engine: &Engine, fixture: &Fixture) -> String {
    fixture
        .truss
        .as_deref()
        .and_then(|id| engine.show.piece(id))
        .map_or_else(
            || tr("the floor").to_owned(),
            |piece| {
                // Its own name when it has one, else "truss 3".
                let called = if piece.name.is_empty() {
                    format!(
                        "{} {}",
                        piece.kind.name().to_lowercase(),
                        piece.id.trim_start_matches('p')
                    )
                } else {
                    piece.name.clone()
                };
                format!(
                    "{called}{}",
                    if fixture.side.is_under() {
                        String::new()
                    } else {
                        format!(" ({})", fixture.side.name().to_lowercase())
                    }
                )
            },
        )
}
