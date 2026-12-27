//! A scene (.zcene) on its own.

use lc_model::Scene;

use super::song::scenes::scene_picture;
use super::*;
use crate::shared::screen2::picture_of;

/// How big the scene's picture is on its own panel.
const PICTURE: egui::Vec2 = egui::vec2(200.0, 96.0);

/// How big the picture of a kind of light is before its line.
const PART_PICTURE: egui::Vec2 = egui::vec2(24.0, 20.0);

impl App {
    pub(crate) fn scene_detail(&mut self, ui: &mut Ui, engine: &mut Engine) -> bool {
        let picked = self.lineup.sel;
        let Some(scene) = engine
            .scene(picked.artist, picked.song, picked.scene)
            .cloned()
        else {
            return false;
        };
        title(
            ui,
            Some((Icon::Scene, CUE)),
            &scene.name,
            tr("Stored per group, so it works on any venue"),
        );
        let changed = ui
            .horizontal_wrapped(|ui| self.scene_row(ui, engine, picked.scene))
            .inner;
        ui.horizontal(|ui| {
            let place = SongPlace::of(picked);
            if scene_picture(ui, engine, place, picked.scene, PICTURE).clicked() {
                self.edit_scene(engine, picked.artist, picked.song, Some(picked.scene));
            }
            ui.vertical(|ui| {
                self.scene_buttons(ui, engine, &scene);
                lights_in(ui, engine, SongPlace::of(picked), &scene);
            });
        });
        crate::shared::tools::beat::specials_sum(ui, &scene.specials);
        changed
    }

    /// Edit, save as a file, take out.
    fn scene_buttons(&mut self, ui: &mut Ui, engine: &mut Engine, scene: &Scene) {
        let picked = self.lineup.sel;
        ui.horizontal(|ui| {
            if icons::tab(ui, Icon::Edit, tr("Edit this scene"), true, BRAND).clicked() {
                self.edit_scene(engine, picked.artist, picked.song, Some(picked.scene));
            }
            if icons::button(ui, Icon::Saved, tr("Save the scene as a file"), false, INK).clicked()
            {
                self.save_block(engine, &LineupFile::Scene(scene.clone()));
            }
            if icons::button(ui, Icon::Delete, tr("Take out"), false, PROG).clicked() {
                engine.show.lineup.artists[picked.artist].songs[picked.song]
                    .scenes
                    .remove(picked.scene);
                self.lineup.sel.level = Lv::Song;
                engine.changed();
            }
        });
    }
}

/// Which lights the scene uses and what they do: "6 Spots · brightness · colour".
fn lights_in(ui: &mut Ui, engine: &Engine, place: SongPlace, scene: &Scene) {
    // Lines to read, not to tap: no need for the touch height.
    ui.spacing_mut().interact_size.y = PART_PICTURE.y;
    let artist = engine.show.lineup.artists.get(place.artist);
    for part in engine.scene_part_views(scene, artist) {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(PART_PICTURE, egui::Sense::hover());
            icons::picture(ui, rect, picture_of(engine, &part.ids));
            ui.label(dim(format!("{} · {}", part.name, part.what)));
        });
    }
}
