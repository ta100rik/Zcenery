//! Ctrl+K, Find anything (D189): one box that finds any fixture, group, artist, song or
//! scene of the show and any menu action, and goes there. Like Find Action in Android Studio.

use super::library::LibTab;
use eframe::egui::{self, Key, RichText};
use lc_engine::{Engine, tr};
use lc_model::Show;

use super::problems::Target;
use crate::shell::store::{Layout, StudioLayout};
use crate::{App, Dialog, Mode, View};
use lc_widgets::theme::{self, BRAND, DIM};

/// What a hit does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Jump {
    Go(Target),
    Group(Vec<u32>),
    Mode(Mode),
    View(View),
    Layout(Layout),
    Dialog(Dialog),
    FullScreen,
    Stick,
    Pi,
    PlayLive,
    Library(super::library::LibTab),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Hit {
    /// What kind of thing it is: Fixture, Song, Action…
    pub kind: &'static str,
    pub label: String,
    pub jump: Jump,
}

/// The menu actions that can be found.
fn actions() -> Vec<Hit> {
    let action = |label: &str, jump| Hit {
        kind: tr("Action"),
        label: label.to_owned(),
        jump,
    };
    let mut out = vec![
        action(tr("1 Scenery"), Jump::Mode(Mode::Scenery)),
        action(tr("2 Build"), Jump::Mode(Mode::Build)),
        action(tr("New show or example…"), Jump::Dialog(Dialog::Welcome)),
        action(tr("Open…"), Jump::Dialog(Dialog::Files)),
        action(tr("Settings…"), Jump::Dialog(Dialog::Settings)),
        action(tr("Keyboard and mouse"), Jump::Dialog(Dialog::Keys)),
        action(tr("Full screen"), Jump::FullScreen),
        action(tr("Play live on this computer"), Jump::PlayLive),
        action(tr("Make a USB stick…"), Jump::Stick),
        action(tr("Set up a Raspberry Pi…"), Jump::Pi),
        action(tr("Save as venue template…"), Jump::Dialog(Dialog::Venue)),
        action(tr("History and author key…"), Jump::Dialog(Dialog::History)),
        action(tr("Check for updates…"), Jump::Dialog(Dialog::Updates)),
        action(tr("Find in the library…"), Jump::Library(LibTab::Find)),
        action(
            tr("Share this show or an artist…"),
            Jump::Library(LibTab::Share),
        ),
        action(tr("My shared files…"), Jump::Library(LibTab::Mine)),
        action(tr("Find fixtures online…"), Jump::Dialog(Dialog::Online)),
    ];
    for (view, text, _) in crate::shared::screen1::VIEWS {
        out.push(action(tr(text), Jump::View(view)));
    }
    for (layout, text, _) in super::menu::LAYOUTS {
        out.push(action(tr(text), Jump::Layout(layout)));
    }
    out
}

/// Everything in `show` and the actions whose name has `query` in it, the ones that
/// start with it first; at most `max`.
pub(crate) fn search(show: &Show, query: &str, max: usize) -> Vec<Hit> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return vec![];
    }
    let mut all = actions();
    for fixture in &show.fixtures {
        all.push(Hit {
            kind: tr("Fixture"),
            label: format!("{}  {}.{:03}", fixture.name, fixture.universe, fixture.addr),
            jump: Jump::Go(Target::Fixture(fixture.id)),
        });
    }
    for group in &show.groups {
        all.push(Hit {
            kind: tr("Group"),
            label: group.name.clone(),
            jump: Jump::Group(group.ids.clone()),
        });
    }
    for (artist_index, artist) in show.lineup.artists.iter().enumerate() {
        all.push(Hit {
            kind: tr("Artist"),
            label: artist.name.clone(),
            jump: Jump::Go(Target::Artist(artist_index)),
        });
        for (song_index, song) in artist.songs.iter().enumerate() {
            all.push(Hit {
                kind: tr("Song"),
                label: format!("{} · {}", song.name, artist.name),
                jump: Jump::Go(Target::Song(artist_index, song_index)),
            });
            for (scene_index, scene) in song.scenes.iter().enumerate() {
                all.push(Hit {
                    kind: tr("Scene"),
                    label: format!("{} · {}", scene.name, song.name),
                    jump: Jump::Go(Target::Scene(artist_index, song_index, scene_index)),
                });
            }
        }
    }
    let mut hits: Vec<(bool, Hit)> = all
        .into_iter()
        .filter_map(|hit| {
            let label = hit.label.to_lowercase();
            label
                .contains(&query)
                .then(|| (!label.starts_with(&query), hit))
        })
        .collect();
    // Stable: the ones that start with it first, the rest in show order.
    hits.sort_by_key(|(later, _)| *later);
    hits.into_iter().take(max).map(|(_, hit)| hit).collect()
}

impl App {
    /// The Find anything box, while open.
    pub(crate) fn find_box(&mut self, ctx: &egui::Context, engine: &mut Engine) {
        let Some(mut query) = self.sui.find.take() else {
            return;
        };
        let hits = search(&engine.show, &query, 12);
        let mut chosen = None;
        let mut keep = true;
        egui::Area::new(egui::Id::unique("studio-find"))
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 70.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_width(560.0);
                    let field = ui.add(
                        egui::TextEdit::singleline(&mut query)
                            .hint_text(tr("Find a fixture, song, scene or action…"))
                            .desired_width(f32::INFINITY),
                    );
                    field.request_focus();
                    if ui.input(|i| i.key_pressed(Key::Escape)) {
                        keep = false;
                    }
                    if ui.input(|i| i.key_pressed(Key::Enter)) {
                        chosen = hits.first().cloned();
                    }
                    if !query.trim().is_empty() && hits.is_empty() {
                        ui.label(theme::dim(tr("Nothing found")));
                    }
                    for hit in &hits {
                        let row = ui.horizontal(|ui| {
                            ui.add_sized(
                                [70.0, 18.0],
                                egui::Label::new(RichText::new(hit.kind).small().color(DIM)),
                            );
                            ui.add(
                                egui::Label::new(RichText::new(&hit.label).color(BRAND))
                                    .sense(egui::Sense::click()),
                            )
                        });
                        if row.inner.clicked() {
                            chosen = Some(hit.clone());
                        }
                    }
                });
            });
        if let Some(hit) = chosen {
            self.jump(ctx, engine, hit.jump);
        } else if keep {
            self.sui.find = Some(query);
        }
    }

    fn jump(&mut self, ctx: &egui::Context, engine: &mut Engine, jump: Jump) {
        crate::shell::log::line(&format!("find {jump:?}"));
        match jump {
            Jump::Go(target) => {
                if matches!(
                    target,
                    Target::Song(..) | Target::Artist(_) | Target::Scene(..)
                ) && self.mode == Mode::Scenery
                {
                    self.set_mode(Mode::Build, engine);
                }
                self.go(engine, target);
            }
            Jump::Group(ids) => {
                engine.select(ids);
                self.view = View::Stage;
            }
            Jump::Mode(mode) => self.set_mode(mode, engine),
            Jump::View(view) => {
                if view == View::Fixtures && self.mode != Mode::Scenery {
                    self.set_mode(Mode::Scenery, engine);
                }
                self.view = view;
            }
            Jump::Layout(layout) => self.set_layout(StudioLayout {
                layout,
                ..self.settings.studio
            }),
            Jump::Dialog(dialog) => self.open_dialog(dialog),
            Jump::FullScreen => self.set_full_screen(ctx, !self.full_screen),
            Jump::Stick => self.open_live_maker(lc_io::live::Kind::Pc),
            Jump::PlayLive => self.play_live(engine),
            Jump::Pi => self.open_live_maker(lc_io::live::Kind::Pi5),
            Jump::Library(tab) => self.open_library(tab),
        }
    }
}

#[cfg(test)]
#[path = "../../tests/studio/find.rs"]
mod tests;
