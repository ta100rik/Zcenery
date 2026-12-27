//! An artist (.zinger): their set, times and songs.

use lc_model::Artist;

use super::*;

mod own_rig;
mod settings;

/// What the row of buttons did this frame.
struct ButtonTaps {
    add_song: bool,
    taken_off: bool,
}

impl App {
    pub(crate) fn artist_detail(&mut self, ui: &mut Ui, engine: &mut Engine) -> bool {
        let artist_index = self.lineup.sel.artist;
        let Some(artist) = engine.show.lineup.artists.get(artist_index) else {
            return false;
        };
        title(
            ui,
            Some((Icon::Artist, BRAND)),
            &artist.name,
            tr("Their own fixtures and songs"),
        );
        let mut changed = settings::settings_row(ui, engine, artist_index);
        let taps = self.artist_buttons(ui, engine, artist_index);
        changed |= taps.taken_off;
        let Some(artist) = engine.show.lineup.artists.get(artist_index).cloned() else {
            return changed;
        };
        ui.add_space(6.0);
        own_rig::own_fixtures(ui, engine, artist_index, &artist);
        changed |= own_rig::merge_groups(ui, engine, artist_index, &artist);
        if taps.add_song {
            self.act(engine, Act::Song(artist_index));
        }
        changed
    }

    /// Add a song, save as a file, update from a file, take off the line-up.
    fn artist_buttons(
        &mut self,
        ui: &mut Ui,
        engine: &mut Engine,
        artist_index: usize,
    ) -> ButtonTaps {
        let mut taps = ButtonTaps {
            add_song: false,
            taken_off: false,
        };
        ui.horizontal_wrapped(|ui| {
            taps.add_song = icons::button(ui, Icon::Add, tr("Add a song"), false, BRAND).clicked();
            if icons::button(ui, Icon::Saved, tr("Save the artist as a file"), false, INK).clicked()
                && let Some(artist_file) = engine.artist_out(artist_index)
            {
                self.save_block(engine, &artist_file);
            }
            let update = tr("Update from file: keeps placement and merges");
            if icons::button(ui, Icon::Update, update, false, INK).clicked() {
                self.lineup.files = true;
                self.lineup.upd = true;
            }
            taps.taken_off = self.take_off_button(ui, engine, artist_index);
        });
        taps
    }

    /// Takes the artist off on the second tap, so one slip of a finger loses nothing.
    fn take_off_button(&mut self, ui: &mut Ui, engine: &mut Engine, artist_index: usize) -> bool {
        let key = format!("zdel{artist_index}");
        let sure = self.confirm.as_deref() == Some(key.as_str());
        let hint = if sure {
            tr("Sure? Tap again to take the artist off")
        } else {
            tr("Take off the line-up")
        };
        if !icons::button(ui, Icon::Delete, hint, sure, PROG).clicked() {
            return false;
        }
        if !sure {
            self.confirm = Some(key);
            return false;
        }
        engine.show.lineup.artists.remove(artist_index);
        engine.lineup.play = None;
        self.lineup.sel = FSel::default();
        self.confirm = None;
        true
    }
}
