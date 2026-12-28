//! The buttons above the line-up: play, zoom, store a scene, and find.

use super::*;
use crate::App;
use eframe::egui::{self, RichText, Ui};
use lc_engine::Engine;
use lc_engine::tr;
use lc_widgets::icons::{self, Icon};
use lc_widgets::theme::{self, CUE, INK};

impl App {
    /// What plays, and the keys that play it.
    pub(super) fn lineup_bar(&mut self, ui: &mut Ui, engine: &mut Engine) {
        // Studio: no playing; only zoom, store and find (D181).
        if self.studio {
            ui.horizontal_wrapped(|ui| self.lineup_edit_bar(ui, engine));
            return;
        }
        status::show(ui, engine);
        ui.horizontal_wrapped(|ui| {
            if icons::button(
                ui,
                Icon::Go,
                tr("Go (space): the next scene of the song, or play the picked song"),
                false,
                CUE,
            )
            .clicked()
            {
                self.act(engine, Act::Go);
            }
            if icons::button(ui, Icon::Skip, tr("Next song (N)"), false, CUE).clicked() {
                self.act(engine, Act::Next);
            }
            if icons::button(
                ui,
                Icon::Stop,
                tr("Stop: the line-up stops; the lights stay as they are"),
                false,
                INK,
            )
            .clicked()
            {
                self.act(engine, Act::Stop);
            }
            if icons::button(
                ui,
                Icon::Back,
                tr("Let go: the line-up's lights go; the rest of the stage stays"),
                false,
                INK,
            )
            .clicked()
            {
                self.act(engine, Act::Release);
            }
            ui.add_space(8.0);
            self.lineup_edit_bar(ui, engine);
        });
    }

    /// The line-up bar's buttons for making the show: zoom, store a scene, find.
    fn lineup_edit_bar(&mut self, ui: &mut Ui, engine: &mut Engine) {
        if icons::button(ui, Icon::ZoomOut, tr("Zoom out"), false, INK).clicked() {
            self.act(engine, Act::Zoom(false));
        }
        let fit = tr("Fit: what you picked fills the time line");
        if icons::button(ui, Icon::ZoomFit, fit, false, INK).clicked() {
            self.act(engine, Act::Fit);
        }
        if icons::button(ui, Icon::ZoomIn, tr("Zoom in"), false, INK).clicked() {
            self.act(engine, Act::Zoom(true));
        }
        ui.add_space(8.0);
        let new_scene = tr(
            "A new scene in the picked song: with what is lit in the programmer now, or empty to build it",
        );
        if icons::tab(ui, Icon::Add, tr("New scene"), false, CUE)
            .on_hover_text(new_scene)
            .clicked()
        {
            self.act(engine, Act::Store);
        }
        ui.add_space(8.0);
        self.find_bar(ui, engine);
    }

    /// Find in the line-up (D133): type a name, the first artist, song or scene with it is
    /// picked and opened; Enter goes to the next.
    fn find_bar(&mut self, ui: &mut Ui, engine: &Engine) {
        icons::show(ui, Icon::Find, INK);
        let search = ui.add(
            theme::text_field(&mut self.lineup.find)
                .hint_text(tr("Find"))
                .desired_width(140.0),
        );
        let hits = engine.show.lineup.find(&self.lineup.find);
        let next = search.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if search.changed() {
            self.lineup.hit = 0;
        } else if next && !hits.is_empty() {
            self.lineup.hit = (self.lineup.hit + 1) % hits.len();
            search.request_focus();
        }
        if hits.is_empty() {
            if !self.lineup.find.trim().is_empty() {
                ui.label(RichText::new(tr("0")).color(theme::DIM));
            }
            return;
        }
        let hit_index = self.lineup.hit.min(hits.len() - 1);
        ui.label(RichText::new(format!("{}/{}", hit_index + 1, hits.len())).color(theme::DIM));
        if search.changed() || next {
            let (artist, song, scene) = hits[hit_index];
            self.lineup.open.insert("f".into());
            self.lineup.open.insert(format!("a{artist}"));
            if let Some(song) = song {
                self.lineup.open.insert(format!("a{artist}s{song}"));
            }
            self.lineup.sel = FSel {
                level: match (song, scene) {
                    (None, _) => Lv::Artist,
                    (Some(_), None) => Lv::Song,
                    (Some(_), Some(_)) => Lv::Scene,
                },
                artist,
                song: song.unwrap_or(0),
                scene: scene.unwrap_or(0),
            };
        }
    }
}
