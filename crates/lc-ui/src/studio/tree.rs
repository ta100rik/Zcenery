//! The project tree on the left of Zcenery Studio (D181): the show's scenery, fixtures,
//! groups and line-up in one list, like the project view of a programming tool. A click
//! goes there.

use eframe::egui::{self, RichText, Sense, Ui, collapsing_header::CollapsingState};
use lc_engine::{Engine, Named, tr, trf};

use super::problems::Target;
use crate::shared::lineup::{FSel, Lv};
use crate::{App, Mode, View};
use lc_widgets::icons::{self, Icon};
use lc_widgets::theme::{self, BRAND, CUE, DIM, FX, GRP, INK, KEYHI, SEL};

/// A row of the tree: its icon in `col`, the text, and a small note on the right; `on`
/// marks what is selected now (filled), a hover lights it.
fn row(ui: &mut Ui, icon: Icon, col: egui::Color32, text: &str, note: &str, on: bool) -> bool {
    icon_row(ui, icon, col, text, note, on).clicked()
}

/// A [`row`] whose response is kept, to tell a click from a double-click.
fn icon_row(
    ui: &mut Ui,
    icon: Icon,
    col: egui::Color32,
    text: &str,
    note: &str,
    on: bool,
) -> egui::Response {
    drawn_row(ui, text, note, on, |ui, at| {
        icons::paint(ui, at, 6.5, icon, col);
    })
}

/// What the rows of the tree ask for: go somewhere, or rename something.
#[derive(Default)]
struct TreeTaps {
    go: Option<Target>,
    rename: Option<Named>,
}

impl TreeTaps {
    /// A click on a row goes to `target`; a double-click renames `named` (Zyad, 24 Dec:
    /// double-click renames everywhere in Studio).
    fn row(&mut self, response: &egui::Response, target: Target, named: Named) {
        if response.double_clicked() {
            self.rename = Some(named);
        } else if response.clicked() {
            self.go = Some(target);
        }
    }
}

/// A row of the library: its picture, the name and a note (Zyad, 21 Dec).
pub(super) fn pic_row(
    ui: &mut Ui,
    pic: egui::ImageSource<'static>,
    text: &str,
    note: &str,
    on: bool,
) -> bool {
    pic_row_response(ui, pic, text, note, on).clicked()
}

/// A [`pic_row`] whose response is kept, for a right-click menu or a Ctrl+click.
pub(super) fn pic_row_response(
    ui: &mut Ui,
    pic: egui::ImageSource<'static>,
    text: &str,
    note: &str,
    on: bool,
) -> egui::Response {
    drawn_row(ui, text, note, on, |ui, at| {
        let rect = egui::Rect::from_center_size(at, egui::vec2(20.0, 20.0));
        egui::Image::new(pic).paint_at(ui, rect);
    })
}

/// A row with whatever `icon` draws around the point it is given on the left.
fn drawn_row(
    ui: &mut Ui,
    text: &str,
    note: &str,
    on: bool,
    icon: impl FnOnce(&Ui, egui::Pos2),
) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 26.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, text));
    let painter = ui.painter();
    if on {
        painter.rect_filled(rect, 6.0, SEL.gamma_multiply(0.22));
        painter.rect_filled(
            egui::Rect::from_min_size(rect.min, egui::vec2(3.0, rect.height())),
            2.0,
            SEL,
        );
    } else if response.hovered() {
        painter.rect_filled(rect, 6.0, KEYHI);
    }
    icon(ui, rect.left_center() + egui::vec2(14.0, 0.0));
    let note_width = if note.is_empty() {
        0.0
    } else {
        let galley = painter.layout_no_wrap(note.to_owned(), egui::FontId::proportional(12.0), DIM);
        let width = galley.size().x;
        painter.galley(
            rect.right_center() - egui::vec2(8.0 + width, galley.size().y / 2.0),
            galley,
            DIM,
        );
        width + 12.0
    };
    let room = (rect.width() - 32.0 - note_width).max(10.0);
    let galley = painter.layout(
        text.to_owned(),
        egui::FontId::proportional(14.0),
        if on {
            INK
        } else {
            theme::INK.gamma_multiply(0.92)
        },
        f32::INFINITY,
    );
    let clip = egui::Rect::from_min_size(
        rect.left_top() + egui::vec2(28.0, 0.0),
        egui::vec2(room, rect.height()),
    );
    painter.with_clip_rect(clip).galley(
        rect.left_center() + egui::vec2(28.0, -galley.size().y / 2.0),
        galley,
        INK,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A section of the tree with its icon, title, count and fold arrow. Gives its title row,
/// for a section that is something to pick itself.
pub(super) fn section(
    ui: &mut Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    open: bool,
    (icon, col): (Icon, egui::Color32),
    title: &str,
    count: Option<usize>,
    body: impl FnOnce(&mut Ui),
) -> egui::Response {
    let id = ui.make_persistent_id(id);
    let (_, title_row, _) = CollapsingState::load_with_default_open(ui.ctx(), id, open)
        .show_header(ui, |ui| {
            icons::show(ui, icon, col);
            ui.label(RichText::new(title).font(theme::head(15.0)).color(INK));
            if let Some(count) = count {
                ui.label(
                    RichText::new(count.to_string())
                        .small()
                        .color(col)
                        .background_color(col.gamma_multiply(0.15)),
                );
            }
        })
        .body(body);
    // On top of the title, so a click on the words counts too.
    ui.interact(
        title_row.response.rect,
        id.with("title"),
        egui::Sense::click(),
    )
}

/// What was tapped in the groups of the tree.
#[derive(Default)]
struct GroupTaps {
    /// Select these fixtures.
    select: Option<Vec<u32>>,
    /// Name, refill or delete the group with this index.
    rename: Option<usize>,
    group_the_selection: bool,
}

impl App {
    pub(crate) fn project_tree(&mut self, ui: &mut Ui, engine: &mut Engine) {
        ui.label(RichText::new(tr("Project")).small().color(DIM));
        ui.label(
            RichText::new(&engine.show.name)
                .font(theme::head(16.0))
                .color(BRAND),
        );
        ui.add_space(6.0);
        ui.separator();
        let mut taps = TreeTaps::default();
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // A mouse list, not touch keys: tighter rows than the console.
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.spacing_mut().interact_size.y = 28.0;
                scenery_branch(ui, engine, &mut taps);
                ui.add_space(4.0);
                let group_taps = groups_branch(ui, engine);
                if let Some(named) = self.apply_group_taps(engine, group_taps) {
                    taps.rename = Some(named);
                }
                ui.add_space(4.0);
                let picked_song = self.picked_song_in_view();
                let open_artist = self.lineup.sel.artist;
                lineup_branch(ui, engine, open_artist, picked_song, &mut taps);
            });
        if let Some(named) = taps.rename {
            self.open_rename(named, engine);
        }
        if let Some(target) = taps.go {
            if matches!(target, Target::Song(..) | Target::Artist(_)) && self.mode == Mode::Scenery
            {
                self.set_mode(Mode::Build, engine);
            }
            self.go(engine, target);
        }
    }

    /// The song (or a scene in it) that is picked in the line-up, while the line-up shows.
    fn picked_song_in_view(&self) -> Option<FSel> {
        let shows = self.view == View::Lineup || self.lineup_has_its_own_strip();
        let picks_a_song = matches!(self.lineup.sel.level, Lv::Song | Lv::Scene);
        (shows && picks_a_song).then_some(self.lineup.sel)
    }

    /// Selects a group's fixtures, or makes a group of the selection. Gives back the group
    /// to name: the one that was right-clicked, or the new one.
    fn apply_group_taps(&mut self, engine: &mut Engine, taps: GroupTaps) -> Option<Named> {
        if let Some(ids) = taps.select {
            engine.select(ids);
            self.view = View::Stage;
        }
        if !taps.group_the_selection {
            return taps.rename.map(Named::Group);
        }
        let new_index = engine.show.groups.len();
        engine.store_group(0);
        let was_made = engine.show.groups.len() > new_index;
        if was_made {
            Some(Named::Group(new_index))
        } else {
            taps.rename.map(Named::Group)
        }
    }
}

/// The stage and its fixtures; a fixture's row is lit when it alone is selected.
fn scenery_branch(ui: &mut Ui, engine: &Engine, taps: &mut TreeTaps) {
    let show = &engine.show;
    let scenery = (Icon::Scene, GRP);
    section(
        ui,
        "tree-scenery",
        true,
        scenery,
        tr("Scenery"),
        None,
        |ui| {
            let pieces = trf("Stage: {} pieces", &[&show.scenery.len()]);
            if row(ui, Icon::Measure, GRP, &pieces, "", false) {
                taps.go = Some(Target::Scenery);
            }
            let fixtures = lc_engine::fixtures(show.fixtures.len());
            let select = (Icon::Select, BRAND);
            section(ui, "tree-fixtures", false, select, &fixtures, None, |ui| {
                for fixture in &show.fixtures {
                    let address = format!("{}.{:03}", fixture.universe, fixture.addr);
                    let is_selected = engine.programmer.selection == [fixture.id];
                    let response =
                        icon_row(ui, Icon::Flash, BRAND, &fixture.name, &address, is_selected);
                    let id = fixture.id;
                    taps.row(&response, Target::Fixture(id), Named::Fixture(id));
                }
            });
        },
    );
}

/// Your own groups, made here with a real keyboard for the console (Zyad, 21 Dec): a click
/// selects, a right-click names or refills.
fn groups_branch(ui: &mut Ui, engine: &Engine) -> GroupTaps {
    let mut taps = GroupTaps::default();
    let groups = &engine.show.groups;
    let select = (Icon::Select, SEL);
    let count = Some(groups.len());
    section(
        ui,
        "tree-groups",
        false,
        select,
        tr("Groups"),
        count,
        |ui| {
            for (index, group) in groups.iter().enumerate() {
                let is_selected = !group.ids.is_empty() && engine.programmer.selection == group.ids;
                let size = group.ids.len().to_string();
                let response = drawn_row(ui, &group.name, &size, is_selected, |ui, at| {
                    icons::paint(ui, at, 6.5, Icon::Select, SEL);
                })
                .on_hover_text(tr(
                    "Double-click to rename; right-click to rename, refill or delete",
                ));
                if response.clicked() {
                    taps.select = Some(group.ids.clone());
                }
                // Double-click renames, as everywhere in Studio (Zyad, 24 Dec).
                if response.secondary_clicked() || response.double_clicked() {
                    taps.rename = Some(index);
                }
            }
            taps.group_the_selection =
                row(ui, Icon::Add, SEL, tr("Group the selection"), "", false);
        },
    );
    taps
}

/// The artists with their songs. The artist of `open_artist` starts open, and the song of
/// `picked_song` is lit.
fn lineup_branch(
    ui: &mut Ui,
    engine: &Engine,
    open_artist: usize,
    picked_song: Option<FSel>,
    taps: &mut TreeTaps,
) {
    let artists = &engine.show.lineup.artists;
    let artist_mark = (Icon::Artist, CUE);
    let count = Some(artists.len());
    section(
        ui,
        "tree-lineup",
        true,
        artist_mark,
        tr("Line-up"),
        count,
        |ui| {
            if artists.is_empty() && row(ui, Icon::Add, CUE, tr("Add the first artist"), "", false)
            {
                taps.go = Some(Target::Lineup);
            }
            for (artist_index, artist) in artists.iter().enumerate() {
                let id = ("tree-artist", artist_index);
                let title = format!("{}  {}", artist.slot, artist.name);
                let starts_open = artist_index == open_artist;
                let title_row = section(ui, id, starts_open, artist_mark, &title, None, |ui| {
                    for (song_index, song) in artist.songs.iter().enumerate() {
                        let is_picked = picked_song.is_some_and(|sel| {
                            sel.artist == artist_index && sel.song == song_index
                        });
                        let scenes = trf("{} scenes", &[&song.scenes.len()]);
                        let response = icon_row(ui, Icon::Song, FX, &song.name, &scenes, is_picked);
                        let at = (artist_index, song_index);
                        taps.row(&response, Target::Song(at.0, at.1), Named::Song(at.0, at.1));
                    }
                });
                let title_row = title_row.on_hover_cursor(egui::CursorIcon::PointingHand);
                taps.row(
                    &title_row,
                    Target::Artist(artist_index),
                    Named::Artist(artist_index),
                );
            }
        },
    );
}
