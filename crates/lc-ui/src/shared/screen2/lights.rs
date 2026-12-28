//! Which lights: the groups, and every fixture by its type.

use super::*;
use eframe::egui::ImageSource;

/// The kinds of group, as [`lc_model::GROUP_CATS`], on screen.
const CATS: [&str; 3] = [tx("Basics"), tx("Own"), tx("Trusses")];

/// The Groups page: tap a group to select it, tap fixtures to add or take them out.
pub(crate) fn groups(ui: &mut Ui, engine: &mut Engine) {
    let _ = groups_named(ui, engine, false);
}

/// The Groups page, and the own group to name: one held (or right-clicked), or in Studio
/// the one just made, so it gets its name with a real keyboard (Zyad, 21 Dec).
pub(super) fn groups_named(
    ui: &mut Ui,
    engine: &mut Engine,
    studio: bool,
) -> Option<lc_engine::Named> {
    let to_name = group_sections(ui, engine, studio);
    fixtures_by_type(ui, engine);
    to_name
}

/// The groups under their categories, and a new one of the selection; gives the one to name.
pub(super) fn group_sections(
    ui: &mut Ui,
    engine: &mut Engine,
    studio: bool,
) -> Option<lc_engine::Named> {
    let selected = sorted_selection(engine);
    let mut to_name = None;
    // Sorted in the categories of the groups bar (D111).
    let all = engine.show.all_groups();
    for (category, title) in CATS.iter().enumerate() {
        let here: Vec<usize> = (0..all.len())
            .filter(|group| engine.show.group_category(*group) == category)
            .collect();
        if here.is_empty() {
            continue;
        }
        section(ui, SEL, tr(title));
        ui.horizontal_wrapped(|ui| {
            for group in here {
                let (name, ids) = &all[group];
                to_name = group_button(ui, engine, (group, name, ids), &selected).or(to_name);
            }
        });
    }
    let made = group_of_the_selection(ui, engine).filter(|_| studio);
    made.or(to_name)
}

fn sorted_selection(engine: &Engine) -> Vec<u32> {
    let mut selected = engine.programmer.selection.clone();
    selected.sort_unstable();
    selected
}

/// One group; gives it back to be named when it is held or right-clicked.
fn group_button(
    ui: &mut Ui,
    engine: &mut Engine,
    (group, name, ids): (usize, &str, &[u32]),
    selected: &[u32],
) -> Option<lc_engine::Named> {
    let mut sorted = ids.to_vec();
    sorted.sort_unstable();
    let on = !sorted.is_empty() && sorted == selected;
    let own = engine.own_group(group);
    let text = format!("{name}  {}", ids.len());
    let mut tap = icons::picture_tab(ui, picture_of(engine, ids), &text, on, SEL);
    if own.is_some() {
        tap = tap.on_hover_text(tr(
            "Tap and hold (or right-click) to rename, refill or delete",
        ));
    }
    if tap.clicked() {
        engine.group(group);
    }
    let held = tap.secondary_clicked() || tap.long_touched();
    own.filter(|_| held).map(lc_engine::Named::Group)
}

/// Makes a group of the selected fixtures; gives the new one.
fn group_of_the_selection(ui: &mut Ui, engine: &mut Engine) -> Option<lc_engine::Named> {
    let text = tr("Group of the selection");
    if !icons::tab(ui, Icon::Add, text, false, BRAND).clicked() {
        return None;
    }
    let new_index = engine.show.groups.len();
    engine.store_group(0);
    (engine.show.groups.len() > new_index).then_some(lc_engine::Named::Group(new_index))
}

/// Every fixture under its type, numbered as on the stage; tap to add or take out.
pub(super) fn fixtures_by_type(ui: &mut Ui, engine: &mut Engine) {
    let selected = sorted_selection(engine);
    let mut fixtures: Vec<(String, u32, String)> = engine
        .show
        .fixtures
        .iter()
        .map(|fixture| (fixture.kind.clone(), fixture.id, fixture.name.clone()))
        .collect();
    fixtures.sort_unstable_by_key(|(_, id, _)| *id);
    let mut kinds: Vec<String> = Vec::new();
    for (kind, _, _) in &fixtures {
        if !kinds.contains(kind) {
            kinds.push(kind.clone());
        }
    }
    for kind in kinds {
        let type_name = engine
            .show
            .fixture_type(&kind)
            .map_or_else(|| kind.clone(), |found| found.name.clone());
        section(ui, SEL, &type_name);
        ui.horizontal_wrapped(|ui| {
            for (_, id, name) in fixtures.iter().filter(|(of, _, _)| *of == kind) {
                let on = selected.binary_search(id).is_ok();
                if btn(ui, format!("{id} {name}"), on, SEL).clicked() {
                    add_or_take_out(engine, *id);
                }
            }
        });
    }
}

fn add_or_take_out(engine: &mut Engine, id: u32) {
    let mut selection = engine.programmer.selection.clone();
    if selection.contains(&id) {
        selection.retain(|picked| *picked != id);
    } else {
        selection.push(id);
    }
    engine.select(selection);
}

/// The picture of these fixtures: that of the first one.
pub(crate) fn picture_of(engine: &Engine, ids: &[u32]) -> ImageSource<'static> {
    let first = ids.first().and_then(|id| engine.show.fixture(*id));
    let look = first.and_then(|fixture| {
        let kind = engine.show.fixture_type(&fixture.kind)?;
        Some(kind.look_key(&fixture.kind).to_owned())
    });
    icons::fixture(look.as_deref().unwrap_or_default())
}
