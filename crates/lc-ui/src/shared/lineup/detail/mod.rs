//! Under the chart: what the picked block holds, to change it, and the block files.

use lc_engine::tr;
use lc_widgets::keyboard::NumberField;

use eframe::egui::{self, RichText, Ui};
use lc_engine::{Engine, InterludeAt};
use lc_model::lineup::{LineupFile, parse_clock};
use lc_model::{Interlude, Trigger, clean_name};

use crate::App;
use crate::shell::store::Place;
use lc_widgets::icons::{self, Icon};
use lc_widgets::theme::{self, BRAND, CUE, FX, GRP, INK, PROG, chip, dim};

use super::*;

mod artist;
mod files;
mod interlude;
mod scene;
mod song;
mod zhow;

use interlude::interlude_steps;

impl App {
    /// What the picked block holds, to change it.
    pub(super) fn lineup_detail(&mut self, ui: &mut Ui, engine: &mut Engine) {
        if self.lineup.files {
            self.lineup_files(ui, engine);
            return;
        }
        let sl = self.lineup.sel;
        let lineup = &engine.show.lineup;
        let has = match sl.level {
            Lv::Zhow => true,
            Lv::Artist => lineup.artists.get(sl.artist).is_some(),
            Lv::Song | Lv::Interlude => lineup
                .artists
                .get(sl.artist)
                .and_then(|z| z.songs.get(sl.song))
                .is_some(),
            Lv::Scene => engine.scene(sl.artist, sl.song, sl.scene).is_some(),
        };
        if !has {
            self.lineup.sel = FSel::default();
        }
        let mut ch = false;
        match self.lineup.sel.level {
            Lv::Zhow => ch |= self.zhow_detail(ui, engine),
            Lv::Artist => ch |= self.artist_detail(ui, engine),
            Lv::Song => ch |= self.song_detail(ui, engine),
            Lv::Scene => ch |= self.scene_detail(ui, engine),
            Lv::Interlude => ch |= self.interlude_detail(ui, engine),
        }
        if ch {
            engine.changed();
        }
    }
}
