//! The Fixtures tab: the rig as a list, search, and the groups.

use lc_model::Fixture;

use super::*;

mod real_search;

impl App {
    pub(super) fn fixtures(&mut self, ui: &mut Ui, engine: &mut Engine) {
        if self.mode == Mode::Scenery {
            self.rig_tools_row(ui, engine);
            self.real_search(ui, engine);
        }
        check_panel(ui, engine);
        egui::ScrollArea::both().show(ui, |ui| fixture_table(ui, engine));
    }

    /// Scenery only: pick a fixture type and add it, swap the selection for it, check the rig.
    fn rig_tools_row(&mut self, ui: &mut Ui, engine: &mut Engine) {
        ui.horizontal(|ui| {
            self.fixture_type_picker(ui, engine);
            if btn(ui, tr("+ Add fixture"), false, BRAND).clicked() {
                let place = self.place_for_new_fixtures(engine);
                engine.add_fixture(&self.add_type, place);
            }
            if btn(ui, tr("Swap the selected for this type"), false, theme::INK)
                .on_hover_text(tr(
                    "Same numbers and places, so every scene still works (D93)",
                ))
                .clicked()
            {
                let ids = engine.programmer.selection.clone();
                engine.swap_type(&ids, &self.add_type);
            }
            if btn(ui, tr("Check the rig"), false, theme::CUE)
                .on_hover_text(tr(
                    "Lights one fixture at a time; you say if it works (D94)",
                ))
                .clicked()
            {
                engine.check_start();
            }
            icons::dot(ui, PROG);
            ui.label(dim(tr("red = in the programmer")));
        });
    }

    fn fixture_type_picker(&mut self, ui: &mut Ui, engine: &Engine) {
        let types = engine.show.all_types();
        let current = types
            .iter()
            .find(|(key, _)| *key == self.add_type)
            .map_or_else(
                || tr("Fixture type").to_owned(),
                |(_, fixture_type)| fixture_type.label(),
            );
        egui::ComboBox::from_id_salt("fxtype")
            .selected_text(current)
            .width(200.0)
            .show_ui(ui, |ui| {
                for (key, fixture_type) in &types {
                    ui.selectable_value(&mut self.add_type, key.clone(), fixture_type.label());
                }
            });
    }

    /// The groups bar (D111): pick a category, then its groups in one row that scrolls
    /// sideways, so the 3D stage keeps its room however many trusses there are.
    pub(super) fn groups(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let all = engine.show.all_groups();
        let used: Vec<usize> = (0..GROUP_CATS.len())
            .filter(|category| (0..all.len()).any(|i| engine.show.group_category(i) == *category))
            .collect();
        if !used.contains(&self.gcat) {
            self.gcat = 0;
        }
        ui.horizontal(|ui| {
            for category in used {
                if chip(ui, GROUP_CATS[category], self.gcat == category, INK).clicked() {
                    self.gcat = category;
                }
            }
            ui.separator();
            if chip(ui, "+", false, INK)
                .on_hover_text(tr("Make a group of the selection"))
                .clicked()
            {
                engine.store_group(0);
                self.gcat = 1;
            }
            egui::ScrollArea::horizontal()
                .id_salt("groups")
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for (i, (name, _)) in all.iter().enumerate() {
                            if engine.show.group_category(i) == self.gcat
                                && chip(ui, format!("{} {name}", i + 1), false, GRP).clicked()
                            {
                                engine.group(i);
                            }
                        }
                    });
                });
        });
    }
}

/// The rig as a table: number, name, DMX address and the value of every attribute now.
fn fixture_table(ui: &mut Ui, engine: &mut Engine) {
    let mut ids = engine.order();
    ids.retain(|id| engine.show.fixture(*id).is_some());
    egui::Grid::new("fixtures")
        .striped(true)
        .min_row_height(30.0)
        .spacing([16.0, 2.0])
        .show(ui, |ui| {
            for heading in ["#", tr("Name"), tr("Patch")] {
                ui.label(dim(heading));
            }
            for attr in ATTRIBUTES {
                ui.label(dim(attr.name));
            }
            ui.end_row();
            for id in ids {
                let Some(fixture) = engine.show.fixture(id).cloned() else {
                    continue;
                };
                number_cell(ui, engine, id);
                name_cell(ui, engine, &fixture);
                address_cell(ui, engine, &fixture);
                value_cells(ui, engine, &fixture);
                ui.end_row();
            }
        });
}

/// The fixture's number: a tap selects it, a double tap selects only it.
fn number_cell(ui: &mut Ui, engine: &mut Engine, id: u32) {
    let is_selected = engine.programmer.selection.contains(&id);
    let response = ui.selectable_label(is_selected, id.to_string());
    if response.clicked() {
        engine.tap(id, response.double_clicked());
    }
}

/// The name, with what the rig check says about it.
fn name_cell(ui: &mut Ui, engine: &Engine, fixture: &Fixture) {
    let being_checked = engine.check.as_ref().and_then(lc_engine::Check::current);
    if engine.check_failed(fixture.id) {
        let text = format!("{} · not working", fixture.name);
        ui.label(RichText::new(text).color(PROG));
    } else if being_checked == Some(fixture.id) {
        let text = format!("{} · checking", fixture.name);
        ui.label(RichText::new(text).color(theme::CUE));
    } else {
        ui.label(&fixture.name);
    }
}

/// Universe and address, in red when it shares channels with another fixture.
fn address_cell(ui: &mut Ui, engine: &Engine, fixture: &Fixture) {
    let show = &engine.show;
    let channels = show.footprint(fixture);
    let clashes = show
        .clash(Some(fixture.id), fixture.universe, fixture.addr, channels)
        .is_some();
    let address = format!("{}.{:03}", fixture.universe, fixture.addr);
    let colour = if clashes { PROG } else { theme::INK };
    ui.label(mono(address, 14.0).color(colour));
}

/// One cell per attribute: its value on the output now, red when it is in the programmer,
/// and a dot when the fixture does not have it.
fn value_cells(ui: &mut Ui, engine: &Engine, fixture: &Fixture) {
    let id = fixture.id;
    let fixture_type = engine.show.fixture_type(&fixture.kind);
    let output = engine.output.fixtures.get(&id).copied().unwrap_or_default();
    let in_programmer = engine
        .programmer
        .values
        .get(&id)
        .copied()
        .unwrap_or_default();
    for attr in ATTRIBUTES {
        let has_it = fixture_type
            .as_ref()
            .is_some_and(|fixture_type| fixture_type.has(attr.attr));
        if !has_it {
            ui.label(dim(tr("·")));
            continue;
        }
        let value = output.get(attr.attr);
        let text = if attr.attr == Attribute::Hue {
            format!("{value:.0}")
        } else {
            format!("{value:.0}{}", attr.unit)
        };
        let colour = if in_programmer.get(attr.attr).is_some() {
            PROG
        } else {
            theme::INK
        };
        ui.label(RichText::new(text).color(colour));
    }
}
