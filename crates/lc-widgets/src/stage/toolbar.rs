//! The 3D stage's tools: the Blender-like keys and the toolbar.

use super::*;

impl Stage {
    pub(super) fn keys(&mut self, ui: &Ui, engine: &mut Engine) {
        let (select, grab, rotate, delete, add, esc, shift, measure) = ui.input(|i| {
            (
                i.key_pressed(Key::Q),
                i.key_pressed(Key::G),
                i.key_pressed(Key::R),
                i.key_pressed(Key::X),
                i.key_pressed(Key::A),
                i.key_pressed(Key::Escape),
                i.modifiers.shift,
                i.key_pressed(Key::M),
            )
        });
        if measure {
            self.tool = Tool::Measure;
            self.measure.clear();
        }
        if select {
            self.tool = Tool::Select;
        }
        if grab {
            self.tool = Tool::Move;
        }
        if rotate {
            if let Some(id) = self.piece.clone() {
                engine.rotate_piece(&id);
            } else if !engine.programmer.selection.is_empty() {
                let ids = engine.programmer.selection.clone();
                engine.turn_fixtures(&ids, if shift { -45.0 } else { 45.0 });
            }
        }
        if delete {
            if !engine.programmer.selection.is_empty() {
                let ids = engine.programmer.selection.clone();
                engine.delete_fixtures(&ids);
            } else if let Some(id) = self.piece.take() {
                engine.delete_piece(&id);
            }
        }
        if add && shift {
            self.add_menu = !self.add_menu;
        }
        if esc {
            self.adding = None;
            self.add_menu = false;
        }
    }

    pub(super) fn toolbar(&mut self, ui: &mut Ui, rect: Rect, engine: &mut Engine) {
        let mut y = rect.top() + 8.0;
        for (tool, icon, name) in TOOLS {
            let name = tr(name);
            let slot = Rect::from_min_size(Pos2::new(rect.left() + 8.0, y), Vec2::splat(42.0));
            let on = self.tool == tool && self.adding.is_none();
            let button = ui
                .put(slot, egui::Button::new("").selected(on))
                .on_hover_text(name);
            icons::paint(
                ui,
                slot.center(),
                10.0,
                icon,
                if on { theme::BG } else { theme::INK },
            );
            if button.clicked() {
                self.tool = tool;
                if tool == Tool::Rotate
                    && let Some(id) = self.piece.clone()
                {
                    engine.rotate_piece(&id);
                }
            }
            y += 46.0;
        }
        let slot = Rect::from_min_size(Pos2::new(rect.left() + 8.0, y), Vec2::splat(42.0));
        let on = self.add_menu || self.adding.is_some();
        let button = ui
            .put(slot, egui::Button::new("").selected(on))
            .on_hover_text(tr("Add (Shift+A)"));
        icons::paint(
            ui,
            slot.center(),
            10.0,
            Icon::Add,
            if on { theme::BG } else { theme::INK },
        );
        if button.clicked() {
            self.add_menu = !self.add_menu;
            self.adding = None;
        }
        if !self.add_menu {
            return;
        }
        let area = add_menu_area(rect);
        let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(area));
        theme::card(&mut ui, |ui| {
            egui::ScrollArea::vertical()
                .max_height(area.height() - 24.0)
                .show(ui, |ui| {
                    ui.label(theme::dim(tr("Scenery")));
                    for kind in PieceKind::ALL {
                        if ui
                            .add_sized([180.0, 34.0], egui::Button::new(kind.name()))
                            .clicked()
                        {
                            self.adding = Some(Adding::Piece(kind));
                            self.add_menu = false;
                        }
                    }
                    ui.label(theme::dim(tr("Fixtures")));
                    for (key, fixture_type) in engine.show.all_types() {
                        if ui
                            .add_sized([180.0, 34.0], egui::Button::new(&fixture_type.name))
                            .clicked()
                        {
                            self.adding = Some(Adding::Fixture(key));
                            self.add_menu = false;
                        }
                    }
                    // Not here? Studio finds the real one online (Zyad, 21 Dec).
                    if self.online_button
                        && ui
                            .add_sized(
                                [180.0, 34.0],
                                egui::Button::new(
                                    egui::RichText::new(tr("Find more fixtures online…"))
                                        .color(theme::CUE),
                                ),
                            )
                            .clicked()
                    {
                        self.want_online = true;
                        self.add_menu = false;
                    }
                });
        });
    }
}

/// Where the add list sits over the stage.
pub(super) fn add_menu_area(rect: Rect) -> Rect {
    Rect::from_min_size(
        Pos2::new(rect.left() + 58.0, rect.top() + 8.0),
        Vec2::new(210.0, rect.height() - 16.0),
    )
}
