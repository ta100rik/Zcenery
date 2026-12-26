//! What an artist brings: their own fixtures to place, and their groups to merge with the
//! venue's.

use super::*;

/// Their fixtures in a table; one that is not on the stage yet gets a button to place it.
pub(super) fn own_fixtures(ui: &mut Ui, engine: &mut Engine, artist_index: usize, artist: &Artist) {
    ui.label(
        RichText::new(tr(
            "Their own fixtures: on top of the venue's, you place them",
        ))
        .font(theme::head(15.0)),
    );
    if artist.fixtures.is_empty() {
        ui.label(dim(tr("No own fixtures: they play on the venue's rig.")));
    }
    egui::Grid::new("own").striped(true).show(ui, |ui| {
        for (fixture_index, own) in artist.fixtures.iter().enumerate() {
            ui.label(&own.name);
            let type_name = engine
                .show
                .fixture_type(&own.kind)
                .map_or(own.kind.clone(), |fixture_type| fixture_type.name.clone());
            ui.label(dim(type_name));
            ui.label(dim(&own.group));
            match own.id.and_then(|id| engine.show.fixture(id)) {
                Some(placed) => {
                    ui.label(dim(format!(
                        "placed as {} · {}.{}",
                        placed.id, placed.universe, placed.addr
                    )));
                }
                None => {
                    let place = tr("Place on the stage");
                    if icons::button(ui, Icon::Move, place, false, BRAND).clicked() {
                        engine.place_own(artist_index, fixture_index);
                    }
                }
            }
            ui.end_row();
        }
    });
}

/// Per group of the artist: the venue group it plays with, or its own fixtures only.
pub(super) fn merge_groups(
    ui: &mut Ui,
    engine: &mut Engine,
    artist_index: usize,
    artist: &Artist,
) -> bool {
    if artist.groups.is_empty() {
        return false;
    }
    ui.label(RichText::new(tr("Merge their groups with the venue's")).font(theme::head(15.0)));
    let venue_groups: Vec<String> = engine
        .show
        .all_groups()
        .into_iter()
        .map(|group| group.0)
        .collect();
    let mut changed = false;
    for (group_index, group) in artist.groups.iter().enumerate() {
        ui.horizontal(|ui| {
            ui.label(RichText::new(&group.name).strong());
            ui.label(dim(tr("plays with")));
            let picked = pick_venue_group(ui, group_index, &group.merge, &venue_groups);
            if picked != group.merge {
                engine.show.lineup.artists[artist_index].groups[group_index].merge = picked;
                changed = true;
            }
        });
    }
    changed
}

fn pick_venue_group(
    ui: &mut Ui,
    group_index: usize,
    current: &Option<String>,
    venue_groups: &[String],
) -> Option<String> {
    let own_only = tr("its own fixtures only");
    let mut picked = current.clone();
    egui::ComboBox::from_id_salt(("gm", group_index))
        .selected_text(current.clone().unwrap_or_else(|| own_only.into()))
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut picked, None, own_only);
            for venue_group in venue_groups {
                ui.selectable_value(&mut picked, Some(venue_group.clone()), venue_group);
            }
        });
    picked
}
