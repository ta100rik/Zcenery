//! Screen 2 in Live mode: the scene tiles, busking and the special pads.

use crate::shared::screen2::*;
use crate::{App, S2Tab};
use eframe::egui::{self, Color32, RichText, Sense, Stroke, Ui, Vec2};
use lc_engine::{Engine, Key};
use lc_engine::{tr, trf};
use lc_widgets::icons::{self, Icon};
use lc_widgets::theme::{self, BRAND, CUE, DIM, FX, INK, LINE, PROG, btn};

impl App {
    pub(crate) fn live(&mut self, ui: &mut Ui, engine: &mut Engine) {
        ui.horizontal(|ui| {
            for (tab, n) in [
                (S2Tab::Exec, tr("Scenes")),
                (S2Tab::Look, tr("Select & colour")),
                (S2Tab::Magic, tr("Magic sheet")),
                (S2Tab::Effects, tr("Effects")),
            ] {
                if btn(ui, n, self.s2tab == tab, BRAND).clicked() {
                    self.s2tab = tab;
                }
            }
        });
        ui.add_space(4.0);
        match self.s2tab {
            S2Tab::Magic => lc_widgets::stage::magic(ui, engine),
            S2Tab::Look => busk(ui, engine),
            S2Tab::Exec => scene_tiles(ui, engine),
            S2Tab::Effects => {
                egui::ScrollArea::vertical().show(ui, |ui| self.effects_tab(ui, engine));
            }
        }
    }
}

impl App {
    /// The Effects tab: shapes on a group, or the effect that is being made.
    fn effects_tab(&mut self, ui: &mut Ui, engine: &mut Engine) {
        if self.effect_maker(ui, engine) {
            return;
        }
        self.make_effect_button(ui, engine);
        let to_change = super::shapes::editor(ui, engine, &mut self.shape_pick, false);
        self.change_effect(to_change, engine);
    }
}

/// The current song's scenes as big tiles (D119): tap one to play it; the song's name with
/// the song before and the next song.
pub(crate) fn scene_tiles(ui: &mut Ui, engine: &mut Engine) {
    show_clock(ui, engine);
    smoke_line(ui, engine);
    if let Some((artist, song)) = engine.wing_song() {
        let notes = engine.show.lineup.artists[artist].songs[song].notes.clone();
        song_notes(ui, &notes);
    }
    song_bar(ui, engine);
    ui.add_space(6.0);
    special_pads(ui, engine);
    let playing_scene = playing_scene_of_the_wing_song(engine);
    let tiles = SceneTile::of_the_wing_song(engine);
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(8.0);
            for (scene_index, tile) in tiles.iter().enumerate() {
                let is_playing = playing_scene == Some(scene_index);
                let response = tile.show(ui, scene_index, is_playing);
                let is_in_view = ui.clip_rect().contains(response.rect.center());
                if is_playing && theme::follow(ui, "tiles", engine.playing(), is_in_view) {
                    response.scroll_to_me(Some(egui::Align::Center));
                }
                if response.clicked() {
                    engine.scene_go(scene_index);
                }
            }
        });
    });
}

/// The song's name between the song before and the next song, with tap tempo on the right.
fn song_bar(ui: &mut Ui, engine: &mut Engine) {
    let song = engine.wing_song().map(|(artist_index, song_index)| {
        let artist = &engine.show.lineup.artists[artist_index];
        format!("{} · {}", artist.name, artist.songs[song_index].name)
    });
    ui.horizontal(|ui| {
        if icons::button(ui, Icon::Prev, tr("Song before"), false, BRAND).clicked() {
            engine.wing_prev();
        }
        let title = song
            .as_deref()
            .unwrap_or(tr("No song picked: tap one in the line-up"));
        ui.label(RichText::new(title).font(theme::head(20.0)));
        if icons::button(ui, Icon::Next, tr("Next song"), false, BRAND).clicked() {
            engine.wing_next();
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            crate::shared::tools::beat::tap(ui, engine, Vec2::new(150.0, 64.0));
        });
    });
}

/// The scene that plays now, when the line-up plays the song the tiles show.
fn playing_scene_of_the_wing_song(engine: &Engine) -> Option<usize> {
    let play = engine.lineup.play.as_ref()?;
    let plays_the_wing_song = Some((play.artist, play.song)) == engine.wing_song();
    play.scene.filter(|_| plays_the_wing_song)
}

/// What one tile shows of its scene.
struct SceneTile {
    name: String,
    summary: lc_engine::SceneSummary,
    specials: Vec<lc_model::SpecialKind>,
}

impl SceneTile {
    fn of_the_wing_song(engine: &Engine) -> Vec<Self> {
        let scenes = engine.wing_scenes();
        scenes
            .iter()
            .enumerate()
            .map(|(scene_index, scene)| Self {
                name: scene.name.clone(),
                summary: engine.wing_scene_summary(scene_index).unwrap_or_default(),
                specials: scene.specials.iter().map(|special| special.kind).collect(),
            })
            .collect()
    }

    /// A big button with the scene's number and name, what is in it as icons, and its
    /// specials (D160) down the right side. The scene that plays is filled.
    fn show(&self, ui: &mut Ui, scene_index: usize, is_playing: bool) -> egui::Response {
        let (fill, outline) = if is_playing {
            (CUE, CUE)
        } else {
            (theme::KEY, LINE)
        };
        let button = egui::Button::new("")
            .min_size(Vec2::new(170.0, 112.0))
            .fill(fill)
            .stroke(Stroke::new(1.0, outline));
        let response = ui.add(button);
        let inside = response.rect.shrink2(Vec2::new(10.0, 8.0));
        let ink = if is_playing { Color32::BLACK } else { INK };
        if is_playing {
            let corner = inside.right_top() + Vec2::new(-8.0, 8.0);
            icons::paint(ui, corner, 7.0, Icon::Go, ink);
        }
        ui.painter().text(
            inside.left_top(),
            egui::Align2::LEFT_TOP,
            format!("{}  {}", scene_index + 1, self.name),
            theme::head(17.0),
            ink,
        );
        let under_the_name = egui::Rect::from_min_max(
            inside.left_top() + Vec2::new(0.0, 28.0),
            inside.right_bottom(),
        );
        let summary_ink = if is_playing { Color32::BLACK } else { DIM };
        icons::scene_summary_in(ui, under_the_name, &self.summary, 20.0, summary_ink);
        let special_ink = if is_playing { Color32::BLACK } else { FX };
        for (row, kind) in self.specials.iter().take(3).enumerate() {
            let place = inside.right_top() + Vec2::new(-10.0, 38.0 + 22.0 * row as f32);
            icons::paint(ui, place, 9.0, Icon::of(*kind), special_ink);
        }
        response
    }
}

/// Busking: pick fixtures, then colour and saturation, on top of the show.
pub(crate) fn busk(ui: &mut Ui, engine: &mut Engine) {
    let ids = engine.programmer.selection.clone();
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.horizontal(|ui| {
            if !ids.is_empty() && btn(ui, tr("Clear"), false, PROG).clicked() {
                engine.select(Vec::new());
            }
            if btn(ui, tr("Release all"), false, PROG)
                .on_hover_text(tr("Gives every fixture back to the scenes"))
                .clicked()
            {
                // Command, then selection, then the programmer.
                for _ in 0..3 {
                    engine.key(Key::Clear);
                }
            }
        });
        groups(ui, engine);
        section(ui, theme::AMBER, tr("Colour"));
        ui.horizontal_top(|ui| {
            lc_widgets::colour::picker(ui, engine, 200.0);
            ui.vertical(|ui| colours(ui, engine, &ids));
        });
    });
}

/// The playing scene's specials as pads on the Live screen (D160): tap plays one once, hold
/// keeps it going at full; the bar is its fader on the wing.
pub(crate) fn special_pads(ui: &mut Ui, engine: &mut Engine) {
    let sps = engine.wing_specials().to_vec();
    if sps.is_empty() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(8.0);
        icons::show(ui, Icon::Special, FX).on_hover_text(tr("Specials"));
        for (i, sp) in sps.iter().enumerate() {
            let lv = engine.special_level(i);
            let (rect, resp) =
                ui.allocate_exact_size(Vec2::new(150.0, 56.0), Sense::click_and_drag());
            let resp = resp.on_hover_text(format!(
                "{}: {} · {}",
                lc_engine::special_label(sp),
                crate::shared::tools::beat::special_where(sp),
                if sp.is_look() {
                    tr("tap: on / off, hold: on")
                } else {
                    tr("tap: once, hold: on")
                }
            ));
            let held = resp.is_pointer_button_down_on();
            let on = held || lv > 0.0;
            let painter = ui.painter();
            painter.rect(
                rect,
                8.0,
                if on { FX } else { theme::KEY },
                Stroke::new(2.0, FX),
                egui::StrokeKind::Inside,
            );
            let w = rect.width() * lv as f32;
            painter.rect_filled(
                egui::Rect::from_min_size(
                    rect.left_bottom() - Vec2::new(0.0, 5.0),
                    Vec2::new(w, 5.0),
                ),
                2.0,
                INK,
            );
            let ink = if on { Color32::BLACK } else { INK };
            icons::paint(
                ui,
                rect.left_center() + Vec2::new(24.0, 0.0),
                12.0,
                Icon::of(sp.kind),
                ink,
            );
            ui.painter().text(
                rect.left_center() + Vec2::new(46.0, 0.0),
                egui::Align2::LEFT_CENTER,
                lc_engine::special_label(sp),
                theme::head(16.0),
                ink,
            );
            if sp.go {
                icons::paint(
                    ui,
                    rect.right_top() + Vec2::new(-12.0, 12.0),
                    6.0,
                    Icon::Go,
                    ink,
                );
            }
            if resp.clicked() {
                engine.special_shot(i);
            }
            // Held past a tap: on at full while held, as its Flash key.
            let hold = held && resp.dragged();
            if hold != engine.special_flashing(i) {
                engine.special_flash(i, hold);
            }
        }
    });
    ui.add_space(6.0);
}

/// Fog and haze now (D227): the song's timer, how much of the hour's limit is used, and
/// why they are stopped. Nothing when the show has no hazer or nothing drives it.
pub(crate) fn smoke_line(ui: &mut Ui, engine: &Engine) {
    if !engine.has_haze() {
        return;
    }
    let timer = engine.wing_song().and_then(|(artist, song)| {
        engine
            .show
            .lineup
            .artists
            .get(artist)?
            .songs
            .get(song)?
            .smoke
    });
    let (used, limit) = engine.smoke_used();
    if timer.is_none() && !engine.output.haze && used < 0.05 {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        let on = engine.smoke_on();
        ui.label(
            RichText::new(if on {
                tr("● Fog/haze on")
            } else {
                tr("○ Fog/haze")
            })
            .color(if on { theme::SKY } else { DIM }),
        );
        if let Some(smoke) = timer.map(lc_model::FogTimer::fitted) {
            ui.label(trf(
                "Timer: {} s on, {} s off, at {} %",
                &[
                    &format!("{:.0}", smoke.on),
                    &format!("{:.0}", smoke.off),
                    &format!("{:.0}", smoke.level),
                ],
            ));
        }
        ui.label(
            RichText::new(match limit {
                Some(limit) => trf(
                    "{} of {} min this hour",
                    &[&format!("{used:.1}"), &format!("{limit:.0}")],
                ),
                None => trf("{} min this hour, no limit", &[&format!("{used:.1}")]),
            })
            .color(if limit.is_some_and(|limit| used >= limit * 0.8) {
                PROG
            } else {
                DIM
            }),
        );
        let why = match engine.smoke.cut {
            Some(lc_engine::Cut::Limit) => Some(tr("Stopped: the hour's limit is reached")),
            Some(lc_engine::Cut::Blackout) => Some(tr("Stopped: blackout")),
            Some(lc_engine::Cut::ShowOver) => Some(tr("Stopped: the show is over")),
            Some(lc_engine::Cut::Quit) => Some(tr("Stopped: the console is quitting")),
            None => None,
        };
        if let Some(why) = why {
            ui.label(RichText::new(why).strong().color(PROG));
        }
    });
    ui.add_space(4.0);
}

/// The show clock (D213): the time, what is left of the song and of the artist's set, and
/// what comes next, big enough to read from the desk.
pub(crate) fn show_clock(ui: &mut Ui, engine: &Engine) {
    let count = engine.countdown();
    let next = count.next.and_then(|(artist, song)| {
        let z = engine.show.lineup.artists.get(artist)?;
        Some(format!("{} · {}", z.name, z.songs.get(song)?.name))
    });
    egui::Frame::new()
        .fill(Color32::BLACK)
        .corner_radius(8.0)
        .inner_margin(egui::Margin::symmetric(12, 6))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let big = |ui: &mut Ui, label: &str, value: String, colour: Color32| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(label).size(11.0).color(DIM));
                        ui.label(
                            RichText::new(value)
                                .font(egui::FontId::monospace(26.0))
                                .color(colour),
                        );
                    });
                    ui.add_space(18.0);
                };
                big(ui, tr("Time"), crate::clock_text(), INK);
                let dash = || "–:––".to_owned();
                let song = count.song_left;
                big(
                    ui,
                    tr("Song left"),
                    song.map_or_else(dash, lc_engine::minutes),
                    // The last half minute of a song: get ready.
                    if song.is_some_and(|left| left < 30.0) {
                        theme::AMBER
                    } else {
                        CUE
                    },
                );
                big(
                    ui,
                    tr("Set left"),
                    count.set_left.map_or_else(dash, lc_engine::minutes),
                    BRAND,
                );
                ui.vertical(|ui| {
                    ui.label(RichText::new(tr("Next")).size(11.0).color(DIM));
                    ui.label(
                        RichText::new(next.as_deref().unwrap_or(tr("End of the night")))
                            .font(theme::head(18.0))
                            .color(INK),
                    );
                });
            });
        });
    ui.add_space(6.0);
}

/// The song's notes for the operator (D212), written in Studio: an amber box, only when
/// there are any.
pub(crate) fn song_notes(ui: &mut Ui, notes: &str) {
    let notes = notes.trim();
    if notes.is_empty() {
        return;
    }
    egui::Frame::new()
        .fill(Color32::from_rgb(0x3A, 0x2A, 0x08))
        .stroke(Stroke::new(1.5, theme::AMBER))
        .corner_radius(8.0)
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(tr("Notes")).size(11.0).color(theme::AMBER));
            ui.label(RichText::new(notes).size(17.0).color(INK));
        });
    ui.add_space(6.0);
}
