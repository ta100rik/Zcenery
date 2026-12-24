//! The library on the left of Zcenery Studio in Scenery (Zyad, 21 Dec 2026): in Scenery the
//! line-up isn't needed, so the left column shows what can go on the stage. A search box,
//! your own fixtures (imported or found online) first, the set pieces, then the built-in
//! fixtures by kind, each with its picture and name. A set piece is placed with a click on
//! the stage; a fixture hangs on the selected truss, or where there is room.

use eframe::egui::{self, RichText, Ui};
use lc_engine::{Engine, tr, trf};
use lc_model::open_fixture_library::CatalogueFixture;
use lc_model::{FixtureType, PieceKind};
use lc_widgets::icons::{self, Icon};
use lc_widgets::stage::Adding;
use lc_widgets::theme::{self, BRAND, CUE, DIM, GRP, SEL};

use super::library::LibTab;
use super::tree::{pic_row, pic_row_response, section};
use crate::App;
use crate::shared::screen2::SceneryStep;

/// Whether `text` matches what is typed in the search (every word, any case).
pub(crate) fn matches(find: &str, text: &str) -> bool {
    let text = text.to_lowercase();
    find.split_whitespace()
        .all(|word| text.contains(&word.to_lowercase()))
}

/// What was tapped in the library this frame.
#[derive(Default)]
struct StockTaps {
    /// The key of a fixture type to hang.
    fixture: Option<String>,
    /// A real fixture from the catalogue, in this DMX mode: it becomes one of My fixtures
    /// first.
    real_fixture: Option<(CatalogueFixture, usize)>,
    piece: Option<PieceKind>,
    import_a_file: bool,
    my_files: bool,
    /// A fixture in the show was clicked: select it, or with Ctrl/Shift add or take it out.
    pick: Option<(u32, bool)>,
    /// Fixtures to delete from the show.
    delete: Vec<u32>,
    /// One of My fixtures to take out of the library.
    remove_type: Option<String>,
    /// A fixture in the show was double-clicked: rename it.
    rename: Option<u32>,
}

impl App {
    pub(crate) fn stock_column(&mut self, ui: &mut Ui, engine: &mut Engine) {
        heading(ui);
        self.search_and_mode(ui);
        let find = self.sui.stock_find.trim().to_owned();
        if self.sui.stock_online {
            ui.separator();
            let now = std::mem::take(&mut self.sui.stock_search_now);
            self.online_column(ui, engine, &find, now);
            return;
        }
        if search_online_button(ui, &find) {
            self.sui.stock_online = true;
            self.sui.stock_search_now = true;
        }
        self.count_row(ui);
        let adding = self.stage.adding.clone();
        placing_hint(ui, adding.as_ref());
        ui.separator();
        let mut taps = StockTaps::default();
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                let types = engine.show.all_types();
                sections::in_this_show(ui, engine, (&find, &types), &mut taps);
                sections::my_fixtures(ui, engine, &find, &mut taps);
                let found_real_fixtures = sections::real_fixtures(ui, &find, &mut taps);
                if !found_real_fixtures {
                    sections::nothing_found_hint(ui, &find, &types);
                }
                sections::set_pieces(ui, &find, adding.as_ref(), &mut taps);
                sections::starter_fixtures(ui, &find, &mut taps);
                sections::builtin_fixtures(ui, engine, (&find, &types), &mut taps);
            });
        self.apply_stock_taps(engine, taps);
    }

    /// The search box, and the switch between what is here and what is online.
    fn search_and_mode(&mut self, ui: &mut Ui) {
        ui.add(
            egui::TextEdit::singleline(&mut self.sui.stock_find)
                .hint_text(tr("Search fixtures and pieces…"))
                .desired_width(f32::INFINITY),
        );
        ui.add_space(4.0);
        // Built in (real and generic fixtures, and your own) or Online (Zyad, 21 Dec).
        let modes = [(false, tr("Built in"), BRAND), (true, tr("Online"), CUE)];
        if let Some(online) = theme::segmented(ui, &modes, self.sui.stock_online) {
            self.sui.stock_online = online;
        }
        ui.add_space(4.0);
    }

    /// A set piece waits for a click on the stage; a fixture hangs on the selected truss,
    /// or where there is room.
    fn apply_stock_taps(&mut self, engine: &mut Engine, taps: StockTaps) {
        if let Some((id, adds)) = taps.pick {
            self.stage.piece = None;
            if adds {
                engine.toggle(id);
            } else {
                engine.select(vec![id]);
            }
        }
        if !taps.delete.is_empty() {
            engine.delete_fixtures(&taps.delete);
            engine.programmer.selection.clear();
        }
        if let Some(key) = taps.remove_type {
            engine.remove_type(&key);
        }
        if let Some(id) = taps.rename {
            self.open_rename(lc_engine::Named::Fixture(id), engine);
        }
        if taps.import_a_file {
            self.scenery_step = SceneryStep::Fixtures;
        }
        if taps.my_files {
            self.open_library(LibTab::Mine);
        }
        if let Some(kind) = taps.piece {
            self.stage.adding = Some(Adding::Piece(kind));
        }
        let fixture = match taps.real_fixture {
            Some((real, mode)) => Some(engine.add_real(&real, mode)),
            None => taps.fixture,
        };
        if let Some(key) = fixture {
            let place = self.place_for_new_fixtures(engine);
            self.add_fixtures(engine, &key, place);
        }
    }
}

fn heading(ui: &mut Ui) {
    ui.label(RichText::new(tr("Library")).small().color(DIM));
    ui.label(
        RichText::new(tr("Add to the stage"))
            .font(theme::head(16.0))
            .color(BRAND),
    );
    ui.add_space(6.0);
}

/// Not in the list? The same words, online (Open Fixture Library, GDTF Share).
fn search_online_button(ui: &mut Ui, find: &str) -> bool {
    let label = if find.is_empty() {
        tr("Find fixtures online…").to_owned()
    } else {
        trf("Search online for “{}”", &[&find])
    };
    let button = egui::Button::new(RichText::new(label).color(CUE).strong()).truncate();
    ui.add_sized([ui.available_width(), 30.0], button)
        .on_hover_text(tr(
            "Open Fixture Library and GDTF Share: real channels, added to My fixtures",
        ))
        .clicked()
}

/// While a set piece is picked: where to click to place it.
fn placing_hint(ui: &mut Ui, adding: Option<&Adding>) {
    if let Some(Adding::Piece(kind)) = adding {
        let hint = trf("Click on the stage to place: {}", &[&tr(kind.name())]);
        ui.label(RichText::new(hint).color(CUE));
    }
}

mod sections;

#[cfg(test)]
#[path = "../../tests/studio/stock.rs"]
mod tests;
