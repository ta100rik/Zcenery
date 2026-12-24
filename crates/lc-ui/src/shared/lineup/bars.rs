//! The bars above the line-up: play and edit buttons, find, and the bar a
//! dragged file is dropped on.

use super::*;
use crate::App;
use eframe::egui::{self, RichText, Ui};
use lc_engine::tr;
use lc_engine::{Engine, Phase};
use lc_model::Trigger;
use lc_model::lineup::clock_text;
use lc_widgets::icons::{self, Icon};
use lc_widgets::theme::{self, BRAND, CUE, INK};

impl App {
    /// What plays, and the keys that play it.
    pub(super) fn lineup_bar(&mut self, ui: &mut Ui, engine: &mut Engine) {
        // Studio: no playing; only zoom, store and find (D181).
        if self.studio {
            ui.horizontal_wrapped(|ui| self.lineup_edit_bar(ui, engine));
            return;
        }
        let lineup = &engine.show.lineup;
        let text = match &engine.lineup.play {
            None => {
                tr("Nothing plays · pick a song and tap Go, or tap Next song to start the night")
                    .to_owned()
            }
            Some(play) => match &play.phase {
                Phase::Interlude {
                    interlude, next, ..
                } => format!(
                    "Transition: {} → {}",
                    interlude.name,
                    lineup
                        .artists
                        .get(next.0)
                        .and_then(|z| z.songs.get(next.1))
                        .map_or("", |song| &song.name)
                ),
                Phase::Song => {
                    let z = &lineup.artists[play.artist];
                    let song = &z.songs[play.song];
                    let bpm = if song.live && engine.tempo.tap_bpm > 0.0 {
                        format!("{} BPM tapped", engine.tempo.tap_bpm)
                    } else {
                        format!("{} BPM", song.bpm)
                    };
                    let next = play.scene.map_or(0, |index| index + 1);
                    format!(
                        "{} · {} {} · {} / {} · bar {} · {bpm} · scene {} of {}{}",
                        z.name,
                        play.song + 1,
                        song.name,
                        mss(play.sec),
                        mss(song.len),
                        play.bar,
                        play.scene.map_or(0, |index| index + 1),
                        song.scenes.len(),
                        song.scenes.get(next).map_or(String::new(), |scene| format!(
                            " · next {}",
                            trig_text(scene)
                        ))
                    )
                }
            },
        };
        ui.label(RichText::new(text).color(if engine.lineup.play.is_some() {
            CUE
        } else {
            theme::DIM
        }));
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
        if icons::button(ui, Icon::ZoomIn, tr("Zoom in"), false, INK).clicked() {
            self.act(engine, Act::Zoom(true));
        }
        ui.add_space(8.0);
        if icons::button(
            ui,
            Icon::Store,
            tr("Store scene: the programmer becomes a scene in the picked song, stored per group"),
            false,
            BRAND,
        )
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
            egui::TextEdit::singleline(&mut self.lineup.find)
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

/// A bar was dragged `dt` seconds: an artist's start time (on 5 minutes), or a scene's time
/// or bar in its song.
pub(super) fn drop_bar(engine: &mut Engine, drag: Drag, dt: f64) {
    if dt.abs() < 1.0 {
        return;
    }
    match drag {
        Drag::Artist(artist) => {
            let Some(z) = engine.show.lineup.artists.get_mut(artist) else {
                return;
            };
            let time = ((z.start() + dt) / 300.0).round() * 300.0;
            z.slot = clock_text(time);
            let message = format!("{} starts at {}", z.name, z.slot);
            engine.say(&message);
        }
        Drag::Scene(artist, song_index, scene) => {
            let Some(song) = engine
                .show
                .lineup
                .artists
                .get(artist)
                .and_then(|z| z.songs.get(song_index))
            else {
                return;
            };
            let start = Engine::cue_times(song).get(scene).map_or(0.0, |x| x.0);
            let sec = (start + dt).clamp(0.0, song.len);
            let bpm = song.bpm;
            let Some(sc) = engine.show.lineup.artists[artist].songs[song_index]
                .scenes
                .get_mut(scene)
            else {
                return;
            };
            sc.at = if sc.trig == Trigger::Time {
                sec.round()
            } else {
                ((sec * bpm / 240.0).round() + 1.0).max(1.0)
            };
            let message = format!("{} {}", sc.name, trig_text(sc));
            engine.say(&message);
        }
    }
    engine.changed();
}
