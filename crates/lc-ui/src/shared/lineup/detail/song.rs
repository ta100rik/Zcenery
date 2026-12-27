//! A song (.zong): its settings, its buttons and its scenes in order.

use lc_model::{Scene, Song};

use super::*;

mod scenes;
mod settings;
mod smoke;

impl SongPlace {
    fn song(self, engine: &Engine) -> Option<&Song> {
        let artist = engine.show.lineup.artists.get(self.artist)?;
        artist.songs.get(self.song)
    }

    fn song_mut(self, engine: &mut Engine) -> Option<&mut Song> {
        let artist = engine.show.lineup.artists.get_mut(self.artist)?;
        artist.songs.get_mut(self.song)
    }
}

impl App {
    pub(crate) fn song_detail(&mut self, ui: &mut Ui, engine: &mut Engine) -> bool {
        let place = SongPlace::of(self.lineup.sel);
        let Some(song) = place.song(engine) else {
            return false;
        };
        title(
            ui,
            Some((Icon::Song, GRP)),
            &song.name,
            tr("Everything this song needs"),
        );
        let mut changed = settings::settings_row(ui, engine, place);
        if self.studio {
            changed |= notes_for_the_operator(ui, engine, place);
            changed |= smoke::smoke_row(ui, engine, place);
            self.suggest_row(ui, engine, place);
        }
        self.song_buttons(ui, engine, place);
        let Some(song) = place.song(engine) else {
            // The song was deleted just now.
            return true;
        };
        let scene_count = song.scenes.len();
        changed |= self.scene_list(ui, engine, scene_count);
        changed
    }

    /// Play, save as a file, load a scene file, delete.
    fn song_buttons(&mut self, ui: &mut Ui, engine: &mut Engine, place: SongPlace) {
        ui.horizontal_wrapped(|ui| {
            if icons::button(ui, Icon::Go, tr("Play this song"), false, CUE).clicked() {
                engine.song_start(place.artist, place.song);
            }
            if icons::button(ui, Icon::Saved, tr("Save the song as a file"), false, INK).clicked()
                && let Some(song) = place.song(engine)
            {
                let block = LineupFile::Song(song.clone());
                self.save_block(engine, &block);
            }
            let load = tr("Load a scene file into this song");
            if icons::button(ui, Icon::Folder, load, false, INK).clicked() {
                self.lineup.files = true;
                self.lineup.upd = false;
            }
            self.delete_song_button(ui, engine, place);
        });
    }

    /// Deletes on the second tap, so one slip of a finger loses nothing.
    fn delete_song_button(&mut self, ui: &mut Ui, engine: &mut Engine, place: SongPlace) {
        let key = format!("sdel{}.{}", place.artist, place.song);
        let sure = self.confirm.as_deref() == Some(key.as_str());
        let hint = if sure {
            tr("Sure? Tap again to delete the song")
        } else {
            tr("Delete song")
        };
        if !icons::button(ui, Icon::Delete, hint, sure, PROG).clicked() {
            return;
        }
        if !sure {
            self.confirm = Some(key);
            return;
        }
        engine.show.lineup.artists[place.artist]
            .songs
            .remove(place.song);
        engine.lineup.play = None;
        self.lineup.sel = FSel {
            level: Lv::Artist,
            artist: place.artist,
            song: 0,
            scene: 0,
        };
        self.confirm = None;
    }

    /// Studio: a suggested starting scene from the song's BPM and energy (D215).
    fn suggest_row(&mut self, ui: &mut Ui, engine: &mut Engine, place: SongPlace) {
        let Some(bpm) = place.song(engine).map(|song| song.bpm) else {
            return;
        };
        let at = (place.artist, place.song);
        let from_bpm = lc_engine::Energy::of_bpm(bpm);
        let energy = match self.sui.energy {
            Some((picked_at, energy)) if picked_at == at => energy,
            _ => from_bpm,
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(dim(tr("Suggest a starting scene, energy")));
            for each in lc_engine::Energy::ALL {
                let mut name = each.name().to_owned();
                if each == from_bpm {
                    name = lc_engine::trf("{} (from {} BPM)", &[&name, &format!("{bpm:.0}")]);
                }
                if theme::btn(ui, name, each == energy, CUE).clicked() {
                    self.sui.energy = Some((at, each));
                }
            }
            let add =
                tr("Add the suggested scene: keep it, change it with the pencil, or take it out");
            if icons::button(ui, Icon::Add, add, false, BRAND).clicked()
                && let Some(scene) = engine.add_suggested(place.artist, place.song, energy)
            {
                self.lineup.sel = place.picked(Lv::Scene, scene);
            }
        });
    }
}

/// Studio: notes for the operator (D212), shown on the console when the song starts.
fn notes_for_the_operator(ui: &mut Ui, engine: &mut Engine, place: SongPlace) -> bool {
    let Some(song) = place.song_mut(engine) else {
        return false;
    };
    ui.label(dim(tr(
        "Notes for the operator, shown on the console when the song starts",
    )));
    ui.add(
        egui::TextEdit::multiline(&mut song.notes)
            .hint_text(tr(
                "Like: blinders on the drop, strobe only in the last chorus",
            ))
            .desired_rows(2)
            .char_limit(500)
            .desired_width(f32::INFINITY),
    )
    .changed()
}
