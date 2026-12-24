//! The buttons on the 3D view: the view's name in four views, one or four views, Blind,
//! work light, audience view, what a drag does, and the hint at the bottom.

use super::*;

impl Stage {
    /// Its name: tap it to see this view alone, again for all four.
    pub(super) fn view_name(&mut self, ui: &mut Ui, rect: Rect, view: View) {
        let name = match view {
            View::Persp => "3D",
            View::Top => tr("Top"),
            View::Front => tr("Front"),
            View::Side => tr("Side"),
        };
        // Top right, clear of the metre marks on the left; the 3D view's tools are there.
        let at = if view == View::Persp {
            rect.right_bottom() - Vec2::new(110.0, 44.0)
        } else {
            rect.right_top() + Vec2::new(-106.0, 6.0)
        };
        let plate = Rect::from_min_size(at, Vec2::new(100.0, 36.0));
        if ui
            .put(
                plate,
                egui::Button::new(name).selected(self.alone.is_some()),
            )
            .on_hover_text(tr("This view alone, or all four"))
            .clicked()
        {
            self.alone = if self.alone.is_some() {
                None
            } else {
                Some(view)
            };
        }
    }

    /// One view or four (D163).
    pub(super) fn quad_button(&mut self, ui: &mut Ui, rect: Rect) {
        let qr = Rect::from_min_size(
            rect.right_top() + Vec2::new(-298.0, 8.0),
            Vec2::new(40.0, 36.0),
        );
        let qb = ui
            .put(qr, egui::Button::new("").selected(self.quad))
            .on_hover_text(tr("Four views: 3D, top, front and side"));
        let centre = qb.rect.center();
        for (dx, dy) in [(-5.0, -5.0), (5.0, -5.0), (-5.0, 5.0), (5.0, 5.0)] {
            ui.painter().rect_stroke(
                Rect::from_center_size(centre + Vec2::new(dx, dy), Vec2::splat(8.0)),
                1.0,
                Stroke::new(1.5, theme::INK),
                egui::StrokeKind::Middle,
            );
        }
        if qb.clicked() {
            self.quad = !self.quad;
        }
    }

    pub(super) fn buttons_and_hint(
        &mut self,
        ui: &mut Ui,
        painter: &egui::Painter,
        rect: Rect,
        engine: &Engine,
        scenery: bool,
    ) {
        let wl = Rect::from_min_size(
            rect.right_top() + Vec2::new(-126.0, 8.0),
            Vec2::new(118.0, 36.0),
        );
        if ui
            .put(wl, egui::Button::new(tr("Work light")).selected(self.work))
            .clicked()
        {
            self.work = !self.work;
        }
        // See the stage as the audience does (D166).
        let audience = Rect::from_min_size(
            rect.right_top() + Vec2::new(-126.0, 50.0),
            Vec2::new(118.0, 36.0),
        );
        if ui
            .put(
                audience,
                egui::Button::new(tr("Audience")).selected(self.before_audience.is_some()),
            )
            .on_hover_text(tr("See the stage from the audience"))
            .clicked()
        {
            self.toggle_audience_view(&engine.show.room);
        }
        // What a drag on empty space does: a selection box, or turn the view (D122).
        let bx = Rect::from_min_size(
            rect.right_top() + Vec2::new(-252.0, 8.0),
            Vec2::new(118.0, 36.0),
        );
        if ui
            .put(
                bx,
                egui::Button::new(if self.boxes {
                    tr("Drag: select")
                } else {
                    tr("Drag: turn")
                })
                .selected(self.boxes),
            )
            .on_hover_text(tr(
                "What a drag on empty space does: draw a box to select, or turn the view",
            ))
            .clicked()
        {
            self.boxes = !self.boxes;
        }
        let hint = match (&self.adding, scenery, self.boxes) {
            (Some(_), _, _) => tr("Tap the stage to place it · Esc cancels"),
            (None, true, true) => tr("Drag: move · drag empty floor: box select · scroll: zoom"),
            (None, true, false) => tr("Drag: move · drag empty floor: orbit · scroll: zoom"),
            (None, false, true) => {
                tr("Tap or draw a box to select · right-drag: orbit · scroll: zoom")
            }
            (None, false, false) => tr("Tap fixtures to select · drag: orbit · scroll: zoom"),
        };
        // Not in a quarter of the screen, where the tools need the room.
        if rect.height() > 480.0 {
            painter.text(
                rect.left_bottom() + Vec2::new(10.0, -8.0),
                egui::Align2::LEFT_BOTTOM,
                hint,
                egui::FontId::proportional(13.0),
                DIM,
            );
        }
    }

    /// The 3D camera in the audience, at eye height, looking at the stage (D166); tapped
    /// again, back to where it was.
    pub(super) fn toggle_audience_view(&mut self, room: &lc_model::Room) {
        if let Some((yaw, pitch, dist, target)) = self.before_audience.take() {
            (self.yaw, self.pitch, self.dist, self.target) = (yaw, pitch, dist, target);
            return;
        }
        self.before_audience = Some((self.yaw, self.pitch, self.dist, self.target));
        self.target = [0.0, 1.7, -room.depth / 4.0];
        self.yaw = 0.0;
        self.pitch = 0.04;
        self.dist = (room.depth * 0.75 - 2.0).max(4.0);
    }
}

/// Blind (D126): an amber frame and an eye struck through say the stage doesn't see this.
pub(super) fn blind_frame(ui: &mut Ui, rect: Rect, engine: &Engine) {
    ui.painter().rect_stroke(
        rect.shrink(1.0),
        0.0,
        egui::Stroke::new(3.0, theme::AMBER),
        egui::StrokeKind::Inside,
    );
    icons::paint(
        ui,
        rect.left_top() + Vec2::new(26.0, 26.0),
        12.0,
        Icon::Blind,
        theme::AMBER,
    );
    // What the audience sees (D129), bottom left, framed like the 3D view.
    let w = (rect.width() * 0.28).clamp(160.0, 320.0);
    let inset = Rect::from_min_size(
        rect.left_bottom() + Vec2::new(12.0, -32.0 - w * 0.5),
        Vec2::new(w, w * 0.5),
    );
    icons::stage_map(ui, inset, &engine.stage_rig());
    ui.painter().rect_stroke(
        inset,
        3.0,
        egui::Stroke::new(1.5, theme::AMBER),
        egui::StrokeKind::Outside,
    );
    icons::paint(
        ui,
        inset.left_top() + Vec2::new(12.0, 12.0),
        8.0,
        Icon::Eye,
        theme::AMBER,
    );
}
