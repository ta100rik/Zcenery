//! Deleting on the stage (Zyad, 24 Dec: "there is no way to delete a fixture"): the
//! Delete or Backspace key, X over the stage, the Edit menu or a right-click take away the
//! selected fixtures, else the selected piece. Ctrl+Z brings them back.

use super::*;

impl Stage {
    /// Something on the stage is selected that Delete would take away.
    pub fn can_delete(&self, engine: &Engine) -> bool {
        !engine.programmer.selection.is_empty() || self.piece.is_some()
    }

    /// Deletes the selected fixtures, else the selected piece, with one undo step.
    pub fn delete_selected(&mut self, engine: &mut Engine) {
        if !engine.programmer.selection.is_empty() {
            let ids = engine.programmer.selection.clone();
            engine.delete_fixtures(&ids);
            engine.programmer.selection.clear();
        } else if let Some(id) = self.piece.take() {
            engine.delete_piece(&id);
            // A truss that still holds fixtures stays: keep it selected.
            if engine.show.piece(&id).is_some() {
                self.piece = Some(id);
            }
        }
    }

    /// A right-click selects what is under the pointer (unless it is already part of the
    /// selection), so the menu that opens works on what was clicked.
    pub(super) fn select_under(&mut self, cam: &Cam, engine: &mut Engine, at: Pos2) {
        if let Some(id) = Self::pick_fixture(cam, engine, at) {
            if !engine.programmer.selection.contains(&id) {
                engine.select(vec![id]);
            }
            self.piece = None;
        } else if let Some(i) = Self::pick_piece(cam, engine, at) {
            self.piece = Some(engine.show.scenery[i].id.clone());
            engine.programmer.selection.clear();
        }
    }

    /// The right-click menu on the stage: delete what is selected.
    pub(super) fn right_click_menu(&mut self, resp: &Response, engine: &mut Engine) {
        resp.context_menu(|ui| {
            let label = self.delete_label(engine);
            let item = ui
                .add_enabled_ui(self.can_delete(engine), |ui| {
                    crate::icons::delete_item(ui, &label)
                })
                .inner;
            if item.clicked() {
                self.delete_selected(engine);
                ui.close();
            }
        });
    }

    /// "Delete", or for several fixtures how many.
    fn delete_label(&self, engine: &Engine) -> String {
        match engine.programmer.selection.len() {
            0 | 1 => tr("Delete").to_owned(),
            count => lc_engine::trf("Delete {} fixtures", &[&count]),
        }
    }
}

#[cfg(test)]
#[path = "../../tests/stage/delete.rs"]
mod tests;
