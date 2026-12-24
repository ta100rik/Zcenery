//! The folding sections of the library: My fixtures, real fixtures from the catalogue,
//! set pieces, and the built-in fixtures by kind.

use super::*;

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
                if pic_row(ui, picture, &kind.name, &note, false) {
                    taps.fixture = Some((*key).clone());
                }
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
                    taps.real_fixture = Some((*real).clone());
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
pub(super) fn builtin_fixtures(
    ui: &mut Ui,
    engine: &Engine,
    (find, types): (&str, &[(String, FixtureType)]),
    taps: &mut StockTaps,
) {
    let found: Vec<&(String, FixtureType)> = types
        .iter()
        .filter(|(key, _)| !engine.show.types.contains_key(key))
        .filter(|(_, kind)| matches(find, &format!("{} {}", kind.name, kind.category)))
        .collect();
    for category in categories_in_order(&found) {
        let of_this_kind: Vec<_> = found
            .iter()
            .filter(|(_, kind)| kind.category == category)
            .collect();
        section(
            ui,
            ("stock", category),
            true,
            (Icon::Select, BRAND),
            category,
            Some(of_this_kind.len()),
            |ui| {
                for (key, kind) in of_this_kind {
                    let picture = icons::fixture(kind.look_key(key));
                    let note = format!("{} ch", kind.footprint());
                    if pic_row(ui, picture, &kind.name, &note, false) {
                        taps.fixture = Some(key.clone());
                    }
                }
            },
        );
    }
}

/// Every category once, in the order it first shows up.
fn categories_in_order<'a>(types: &[&'a (String, FixtureType)]) -> Vec<&'a str> {
    let mut seen = std::collections::HashSet::new();
    types
        .iter()
        .map(|(_, kind)| kind.category.as_str())
        .filter(|category| seen.insert(*category))
        .collect()
}
