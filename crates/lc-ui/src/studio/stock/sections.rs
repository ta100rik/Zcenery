//! The folding sections of the library: My fixtures, real fixtures from the catalogue,
//! set pieces, and the built-in fixtures by kind.

use super::*;

/// The fixtures in the show now (Zyad, 24 Dec): a click selects one on the stage, Ctrl or
/// Shift+click adds one to the selection or takes it out, and the selected ones can be
/// deleted here, by right-click, or with the Delete key. Ctrl+Z brings them back.
pub(super) fn in_this_show(
    ui: &mut Ui,
    engine: &Engine,
    (find, types): (&str, &[(String, FixtureType)]),
    taps: &mut StockTaps,
) {
    let fixtures = &engine.show.fixtures;
    let selection = &engine.programmer.selection;
    let found: Vec<&lc_model::Fixture> = fixtures
        .iter()
        .filter(|fixture| matches(find, &format!("{} {}", fixture.name, fixture.kind)))
        .collect();
    section(
        ui,
        "stock-in-show",
        true,
        (Icon::Blinder, BRAND),
        tr("In this show"),
        Some(fixtures.len()),
        |ui| {
            if fixtures.is_empty() {
                ui.label(theme::dim(tr("The fixtures you add show up here.")));
            }
            for fixture in &found {
                fixture_row(ui, fixture, types, selection, taps);
            }
            if !selection.is_empty() {
                let tip = trf("Delete {} selected", &[&selection.len()]);
                if icons::delete_button(ui, &tip, selection.len()).clicked() {
                    taps.delete = selection.clone();
                }
            }
            if !found.is_empty() {
                ui.label(theme::dim(tr(
                    "Ctrl+click selects more. Delete or right-click deletes; Ctrl+Z brings it back.",
                )));
            }
        },
    );
}

/// One fixture of the show: its picture, name, type and address.
fn fixture_row(
    ui: &mut Ui,
    fixture: &lc_model::Fixture,
    types: &[(String, FixtureType)],
    selection: &[u32],
    taps: &mut StockTaps,
) {
    let kind = types.iter().find(|(key, _)| *key == fixture.kind);
    let look = kind.map_or(fixture.kind.as_str(), |(key, kind)| kind.look_key(key));
    let type_name = kind.map_or(fixture.kind.as_str(), |(_, kind)| kind.name.as_str());
    // Only the address beside the name, so a long name still fits; the type on hover.
    let note = format!("{}.{}", fixture.universe, fixture.addr);
    let is_selected = selection.contains(&fixture.id);
    // The ones a delete here takes: the whole selection when this row is part of it.
    let ids = if is_selected {
        selection.to_vec()
    } else {
        vec![fixture.id]
    };
    let delete_tip = if ids.len() > 1 {
        trf("Delete {} fixtures", &[&ids.len()])
    } else {
        tr("Delete").to_owned()
    };
    // The bin right after the address (Zyad, 24 Dec), then the name in what is left.
    let size = egui::vec2(ui.available_width(), 26.0);
    let right = egui::Layout::right_to_left(egui::Align::Center);
    let row = ui
        .allocate_ui_with_layout(size, right, |ui| {
            if icons::row_delete_button(ui, &delete_tip).clicked() {
                taps.delete = ids.clone();
            }
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                pic_row_response(ui, icons::fixture(look), &fixture.name, &note, is_selected)
                    .on_hover_text(type_name)
            })
            .inner
        })
        .inner;
    if row.clicked() {
        let adds = ui.input(|input| input.modifiers.command || input.modifiers.shift);
        taps.pick = Some((fixture.id, adds));
    }
    if row.double_clicked() {
        taps.rename = Some(fixture.id);
    }
    // The right-click menu works on the same fixtures as the bin.
    row.context_menu(|ui| {
        if icons::delete_item(ui, &delete_tip).clicked() {
            taps.delete = ids.clone();
            ui.close();
        }
    });
}

/// Your own fixtures: imported from a file or found online.
pub(super) fn my_fixtures(ui: &mut Ui, engine: &Engine, find: &str, taps: &mut StockTaps) {
    let own_types = &engine.show.types;
    let found: Vec<(&String, &FixtureType)> = own_types
        .iter()
        .filter(|(_, kind)| matches(find, &name_and_maker(kind)))
        .collect();
    section(
        ui,
        "stock-own",
        !own_types.is_empty(),
        (Icon::Saved, SEL),
        tr("My fixtures"),
        Some(found.len()),
        |ui| {
            if found.is_empty() {
                ui.label(theme::dim(tr(
                    "Fixtures you import or find online show up here.",
                )));
            }
            for (key, kind) in &found {
                let note = kind
                    .maker
                    .clone()
                    .unwrap_or_else(|| format!("{} ch", kind.footprint()));
                let picture = icons::fixture(kind.look_key(key));
                let row = pic_row_response(ui, picture, &kind.name, &note, false);
                if row.clicked() {
                    taps.fixture = Some((*key).clone());
                }
                remove_type_menu(&row, engine, key, taps);
            }
            if !found.is_empty() {
                ui.label(theme::dim(tr("Right-click one to remove it.")));
            }
            ui.label(theme::dim(tr(
                "Or drop a .gdtf or Open Fixture Library .json file anywhere on Studio.",
            )));
            ui.horizontal_wrapped(|ui| {
                taps.import_a_file |= ui.small_button(tr("Import a file…")).clicked();
                taps.my_files |= ui.small_button(tr("My files")).clicked();
            });
        },
    );
}

/// Right-click on one of My fixtures: take it out of the library. Not while fixtures in
/// the show still use it: those have to go first.
fn remove_type_menu(row: &egui::Response, engine: &Engine, key: &str, taps: &mut StockTaps) {
    row.context_menu(|ui| {
        let used = engine.fixtures_of_type(key);
        let item = ui
            .add_enabled_ui(used == 0, |ui| {
                icons::delete_item(ui, tr("Remove from My fixtures"))
            })
            .inner
            .on_disabled_hover_text(trf(
                "{} fixtures in the show use this type. Delete them first",
                &[&used],
            ));
        if item.clicked() {
            taps.remove_type = Some(key.to_owned());
            ui.close();
        }
    });
}

fn name_and_maker(kind: &FixtureType) -> String {
    format!(
        "{} {}",
        kind.name,
        kind.maker.as_deref().unwrap_or_default()
    )
}

/// Real fixtures with their own channels, from the library that comes with Studio (Open
/// Fixture Library, and our own), as soon as something is typed. True when it found some.
pub(super) fn real_fixtures(ui: &mut Ui, find: &str, taps: &mut StockTaps) -> bool {
    if find.is_empty() {
        return false;
    }
    let found = lc_model::open_fixture_library::search(find, 12);
    if found.is_empty() {
        return false;
    }
    section(
        ui,
        "stock-real",
        true,
        (Icon::Find, CUE),
        tr("Real fixtures"),
        Some(found.len()),
        |ui| {
            for real in &found {
                let channels = real.modes.first().map_or(0, |mode| mode.1);
                let name = format!("{} {}", real.brand, real.model);
                let note = format!("{channels} ch");
                if pic_row(ui, icons::fixture(&real.look), &name, &note, false) {
                    taps.real_fixture = Some(((*real).clone(), 0));
                }
            }
        },
    );
    true
}

/// Nothing of that here: say where to look, right where the list was.
pub(super) fn nothing_found_hint(ui: &mut Ui, find: &str, types: &[(String, FixtureType)]) {
    if find.is_empty()
        || PieceKind::ALL
            .into_iter()
            .any(|kind| piece_matches(find, kind))
    {
        return;
    }
    let a_type_matches = types.iter().any(|(_, kind)| {
        let words = format!("{} {}", name_and_maker(kind), kind.category);
        matches(find, &words)
    });
    if a_type_matches {
        return;
    }
    ui.add_space(6.0);
    let nothing = trf("Nothing called “{}” in your library yet.", &[&find]);
    ui.label(RichText::new(nothing).color(DIM));
    ui.label(theme::dim(tr(
        "Search online above: the real fixture, with its channels, lands in My fixtures.",
    )));
}

/// A set piece is found by its English name and by its name in the language of the screen.
fn piece_matches(find: &str, kind: PieceKind) -> bool {
    matches(find, &format!("{} {}", kind.name(), tr(kind.name())))
}

/// Stage decks, trusses and the like; the one being placed is lit.
pub(super) fn set_pieces(ui: &mut Ui, find: &str, adding: Option<&Adding>, taps: &mut StockTaps) {
    let found: Vec<PieceKind> = PieceKind::ALL
        .into_iter()
        .filter(|kind| piece_matches(find, *kind))
        .collect();
    if found.is_empty() {
        return;
    }
    section(
        ui,
        "stock-pieces",
        true,
        (Icon::Measure, GRP),
        tr("Set pieces"),
        Some(found.len()),
        |ui| {
            for kind in found {
                let [width, depth, _] = kind.size();
                let size = format!("{width}×{depth} m");
                let being_placed = adding == Some(&Adding::Piece(kind));
                if pic_row(ui, icons::piece(kind), tr(kind.name()), &size, being_placed) {
                    taps.piece = Some(kind);
                }
            }
        },
    );
}

/// The fixtures that come with Zcenery, one section per kind, in the order of the list.
/// Real fixtures first, by kind (Zyad, 24 Dec: real ones instead of the generic ones): a
/// click hangs one in the mode it is listed in; the fixture card changes the mode.
pub(super) fn starter_fixtures(ui: &mut Ui, find: &str, taps: &mut StockTaps) {
    let found: Vec<lc_model::Starter> = lc_model::starters()
        .into_iter()
        .filter(|starter| {
            let real = starter.fixture;
            let words = format!("{} {} {}", real.brand, real.model, starter.category);
            matches(find, &format!("{words} {}", tr(starter.category)))
        })
        .collect();
    let mut seen = std::collections::HashSet::new();
    let categories: Vec<&str> = found
        .iter()
        .map(|starter| starter.category)
        .filter(|category| seen.insert(*category))
        .collect();
    for category in categories {
        let of_this_kind: Vec<_> = found
            .iter()
            .filter(|starter| starter.category == category)
            .collect();
        section(
            ui,
            ("stock-real", category),
            true,
            (Icon::Select, BRAND),
            tr(category),
            Some(of_this_kind.len()),
            |ui| {
                for starter in of_this_kind {
                    let real = starter.fixture;
                    let name = format!("{} {}", real.brand, real.model);
                    let channels = real.modes.get(starter.mode).map_or(0, |mode| mode.1);
                    let note = format!("{channels} ch");
                    let mode = real
                        .modes
                        .get(starter.mode)
                        .map_or("", |mode| mode.0.as_str());
                    let row = pic_row_response(ui, icons::fixture(&real.look), &name, &note, false)
                        .on_hover_text(trf("{} in DMX mode {}", &[&name, &mode]));
                    if row.clicked() {
                        taps.real_fixture = Some((real.clone(), starter.mode));
                    }
                }
            },
        );
    }
}

/// The generic fixtures, folded away under "Generic" now that real ones come first: for a
/// fixture that is not in the library, or a quick sketch.
pub(super) fn builtin_fixtures(
    ui: &mut Ui,
    engine: &Engine,
    (find, types): (&str, &[(String, FixtureType)]),
    taps: &mut StockTaps,
) {
    let found: Vec<&(String, FixtureType)> = types
        .iter()
        .filter(|(key, _)| !engine.show.types.contains_key(key))
        .filter(|(_, kind)| {
            let words = format!("{} {} {}", kind.name, kind.category, tr("Generic"));
            matches(find, &words)
        })
        .collect();
    if found.is_empty() {
        return;
    }
    // Open while searching (its own fold state then), so a typed "hazer" shows it.
    section(
        ui,
        ("stock-generic", find.is_empty()),
        !find.is_empty(),
        (Icon::Select, DIM),
        tr("Generic"),
        Some(found.len()),
        |ui| {
            for (key, kind) in found {
                let picture = icons::fixture(kind.look_key(key));
                let note = format!("{} ch", kind.footprint());
                if pic_row(ui, picture, &kind.name, &note, false) {
                    taps.fixture = Some(key.clone());
                }
            }
        },
    );
}
