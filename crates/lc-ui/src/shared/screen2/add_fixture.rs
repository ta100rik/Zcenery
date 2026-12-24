//! Screen 2 in Scenery: adding fixtures, from the show's own types, the fixture library
//! or a fixture file.

use std::path::PathBuf;

use super::*;

impl App {
    /// Fixture files dropped on Studio go straight into My fixtures.
    pub(crate) fn fixtures_dropped(&mut self, ctx: &egui::Context, engine: &mut Engine) {
        let is_fixture_file = |path: &PathBuf| {
            path.extension().is_some_and(|ext| {
                ext.eq_ignore_ascii_case("gdtf") || ext.eq_ignore_ascii_case("json")
            })
        };
        let dropped: Vec<PathBuf> = ctx.input(|input| {
            let files = input.raw.dropped_files.iter();
            files
                .map(|file| file.path().to_path_buf())
                .filter(is_fixture_file)
                .collect()
        });
        for path in dropped {
            self.import_fixture_file(&path, engine);
        }
    }

    /// Imports a fixture file: a maker's `.gdtf` (its first DMX mode now; the others under
    /// Real fixtures) or an Open Fixture Library `.json`.
    pub(crate) fn import_fixture_file(&mut self, path: &std::path::Path, engine: &mut Engine) {
        let gdtf = path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("gdtf"));
        if !gdtf {
            match std::fs::read_to_string(path) {
                Ok(text) => {
                    engine.import_ofl(&text);
                }
                Err(err) => engine.warn(&format!("Can't read that file: {err}")),
            }
            return;
        }
        match std::fs::read(path)
            .map_err(|err| err.to_string())
            .and_then(|bytes| lc_model::gdtf::read(&bytes))
        {
            Ok(real) => self.add_real_fixture(engine, real),
            Err(err) => engine.warn(&format!("{}: {err}", path.display())),
        }
    }

    /// A real fixture from a file or from online: ready to add (its first DMX mode), and
    /// first under Real fixtures with all its modes.
    pub(crate) fn add_real_fixture(
        &mut self,
        engine: &mut Engine,
        real: lc_model::open_fixture_library::CatalogueFixture,
    ) {
        self.add_type = engine.add_real(&real, 0);
        self.more_reals.retain(|other| {
            (other.brand.as_str(), other.model.as_str())
                != (real.brand.as_str(), real.model.as_str())
        });
        self.more_reals.insert(0, real);
    }

    /// How many of a fixture one tap adds, and whether they become a group (Zyad, 21 Dec:
    /// "make it also possible to hang 8 of the same fixture at once").
    pub(crate) fn count_row(&mut self, ui: &mut Ui) {
        // − and + for a touch screen, the number to type or drag in Studio; kept narrow
        // so the library column doesn't grow.
        ui.horizontal(|ui| {
            ui.label(dim(tr("At once")));
            if ui
                .add_enabled(
                    self.add_count > 1,
                    egui::Button::new("−").min_size([30.0, 28.0].into()),
                )
                .clicked()
            {
                self.add_count -= 1;
            }
            ui.add(
                egui::DragValue::new(&mut self.add_count)
                    .range(1..=48)
                    .speed(0.1),
            );
            if ui
                .add_enabled(
                    self.add_count < 48,
                    egui::Button::new("+").min_size([30.0, 28.0].into()),
                )
                .clicked()
            {
                self.add_count += 1;
            }
        });
        if self.add_count > 1 {
            ui.checkbox(&mut self.add_group, tr("Make them a group"));
        }
    }

    /// Where a new fixture goes: on the selected truss, or where there is room.
    pub(crate) fn place_for_new_fixtures(&self, engine: &Engine) -> Place {
        let selected_truss = self.stage.piece.clone().filter(|id| {
            engine
                .show
                .piece(id)
                .is_some_and(|piece| piece.kind == PieceKind::Truss)
        });
        selected_truss.map_or(Place::Auto, Place::Truss)
    }

    /// Adds `add_count` fixtures of `key`: spread over the truss with addresses in a row,
    /// and as a group when asked. Studio asks for the group's name straight away.
    pub(crate) fn add_fixtures(&mut self, engine: &mut Engine, key: &str, place: Place) {
        let group = self.add_group && self.add_count > 1;
        let ids = engine.add_fixtures(key, place, self.add_count, group);
        if group && ids.len() > 1 && self.studio {
            let index = engine.show.groups.len() - 1;
            self.open_rename(lc_engine::Named::Group(index), engine);
        }
    }

    /// Step 3: the fixture library by category, and fixture files from the Open Fixture
    /// Library. A new fixture hangs on the truss that is tapped.
    pub(super) fn fixture_library(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let types = engine.show.all_types();
        let mut categories: Vec<String> = types
            .iter()
            .map(|(_, kind)| kind.category.clone())
            .collect();
        let mut seen = std::collections::HashSet::new();
        categories.retain(|category| seen.insert(category.clone()));
        self.count_row(ui);
        for category in categories {
            section(ui, BRAND, &category);
            ui.horizontal_wrapped(|ui| {
                for (key, kind) in types.iter().filter(|(_, kind)| kind.category == category) {
                    if pic_tile(ui, &kind.name, icons::fixture(kind.look_key(key))).clicked() {
                        let place = match self.stage.piece.clone() {
                            Some(id)
                                if engine
                                    .show
                                    .piece(&id)
                                    .is_some_and(|piece| piece.kind == PieceKind::Truss) =>
                            {
                                Place::Truss(id)
                            }
                            _ => Place::Auto,
                        };
                        self.add_fixtures(engine, key, place);
                    }
                }
            });
        }
        section(ui, BRAND, "GDTF · Open Fixture Library");
        ui.horizontal_wrapped(|ui| {
            ui.label(dim(tr(
                "Fixture file (.gdtf, or .json from open-fixture-library.org):",
            )));
            ui.add(
                egui::TextEdit::singleline(&mut self.ofl_path)
                    .hint_text(tr("/media/…/fixture.gdtf"))
                    .desired_width(320.0),
            );
            if btn(ui, tr("Import"), false, BRAND).clicked() {
                let path = std::path::PathBuf::from(self.ofl_path.trim());
                self.import_fixture_file(&path, engine);
            }
            if self.studio && btn(ui, tr("Find fixtures online…"), false, CUE).clicked() {
                self.open_dialog(crate::Dialog::Online);
            }
        });
    }
}
