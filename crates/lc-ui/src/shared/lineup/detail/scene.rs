//! A scene (.zcene) on its own.

use super::*;

impl App {
    pub(crate) fn scene_detail(&mut self, ui: &mut Ui, engine: &mut Engine) -> bool {
        let FSel {
            artist: artist_index,
            song: song_index,
            scene: scene_index,
            ..
        } = self.lineup.sel;
        let Some(sc) = engine.scene(artist_index, song_index, scene_index).cloned() else {
            return false;
        };
        title(
            ui,
            Some((Icon::Scene, CUE)),
            &sc.name,
            tr("Stored per group, so it works on any venue"),
        );
        let ch = ui
            .horizontal_wrapped(|ui| self.scene_row(ui, engine, scene_index))
            .inner;
        let mut what: Vec<String> = sc
            .group_values
            .iter()
            .map(|(n, values)| {
                let vals: Vec<String> = values
                    .iter()
                    .map(|(attr, x)| format!("{} {x:.0}", attr.info().name))
                    .collect();
                format!("{n}: {}", vals.join(", "))
            })
            .collect();
        if !sc.fixture_values.is_empty() {
            what.push(format!("{} single fixtures", sc.fixture_values.len()));
        }
        if !sc.fx.is_empty() {
            let fx: Vec<String> = sc
                .fx
                .iter()
                .map(|x| {
                    x.grp
                        .clone()
                        .unwrap_or_else(|| format!("{} fixtures", x.ids.len()))
                })
                .collect();
            what.push(format!("effects on {}", fx.join(", ")));
        }
        ui.label(dim(what.join(" · ")));
        crate::shared::tools::beat::specials_sum(ui, &sc.specials);
        ui.horizontal_wrapped(|ui| {
            if icons::button(
                ui,
                Icon::Edit,
                &format!(
                    "Edit {}: build it with 1 Groups, 2 Colour, 3 Position, 4 Effects",
                    sc.name
                ),
                false,
                BRAND,
            )
            .clicked()
            {
                self.edit_scene(engine, artist_index, song_index, Some(scene_index));
            }
            if icons::button(ui, Icon::Saved, tr("Save the scene as a file"), false, INK).clicked()
            {
                self.save_block(engine, &LineupFile::Scene(sc.clone()));
            }
            if icons::button(ui, Icon::Delete, tr("Take out"), false, PROG).clicked() {
                engine.show.lineup.artists[artist_index].songs[song_index]
                    .scenes
                    .remove(scene_index);
                self.lineup.sel.level = Lv::Song;
                engine.changed();
            }
        });
        ch
    }
}
