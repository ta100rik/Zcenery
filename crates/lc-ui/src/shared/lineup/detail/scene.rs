//! A scene (.zcene) on its own.

use lc_model::Scene;

use super::song::scenes::scene_picture;
use super::*;

/// How big the scene's picture is on its own panel.
const PICTURE: egui::Vec2 = egui::vec2(200.0, 96.0);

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
                ui.label(dim(what_is_in(&scene)));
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

/// What the scene sets, in words: "Washes: Dimmer 80, Hue 30 · effects on Spots".
fn what_is_in(scene: &Scene) -> String {
    let mut parts: Vec<String> = scene
        .group_values
        .iter()
        .map(|(group, values)| {
            let values: Vec<String> = values
                .iter()
                .map(|(attr, value)| format!("{} {value:.0}", attr.info().name))
                .collect();
            format!("{group}: {}", values.join(", "))
        })
        .collect();
    if !scene.fixture_values.is_empty() {
        parts.push(format!("{} single fixtures", scene.fixture_values.len()));
    }
    if !scene.fx.is_empty() {
        let on: Vec<String> = scene
            .fx
            .iter()
            .map(|effect| {
                effect
                    .grp
                    .clone()
                    .unwrap_or_else(|| format!("{} fixtures", effect.ids.len()))
            })
            .collect();
        parts.push(format!("effects on {}", on.join(", ")));
    }
    parts.join(" · ")
}
