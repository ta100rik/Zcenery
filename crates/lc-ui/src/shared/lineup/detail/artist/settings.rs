//! The first row of an artist: name, start time, how the next song starts and what plays
//! between songs.

use super::*;

pub(super) fn settings_row(ui: &mut Ui, engine: &mut Engine, artist_index: usize) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        let lineup = &mut engine.show.lineup;
        let artist = &mut lineup.artists[artist_index];
        changed |= name_field(ui, artist);
        changed |= start_time_field(ui, artist);
        changed |= next_song_buttons(ui, artist);
        changed |= default_interlude_picker(ui, artist, &lineup.interludes);
    });
    changed
}

fn name_field(ui: &mut Ui, artist: &mut Artist) -> bool {
    ui.add(
        egui::TextEdit::singleline(&mut artist.name)
            .desired_width(170.0)
            .char_limit(30),
    )
    .changed()
}

/// The clock time the set starts, with a hint while it does not read as hh:mm.
fn start_time_field(ui: &mut Ui, artist: &mut Artist) -> bool {
    ui.label(dim(tr("starts")));
    let changed = ui
        .add(
            egui::TextEdit::singleline(&mut artist.slot)
                .desired_width(54.0)
                .hint_text(tr("21:30")),
        )
        .changed();
    if !artist.slot.is_empty() && parse_clock(&artist.slot).is_none() {
        ui.label(RichText::new(tr("hh:mm")).color(PROG));
    }
    changed
}

/// The next song starts on a tap, or by itself.
fn next_song_buttons(ui: &mut Ui, artist: &mut Artist) -> bool {
    ui.label(dim(tr("Next song")));
    let on_a_tap = tr("Next song on a tap");
    let by_itself = tr("Next song automatically");
    let mut tapped = false;
    if icons::button(ui, Icon::Flash, on_a_tap, !artist.auto, BRAND).clicked() {
        artist.auto = false;
        tapped = true;
    }
    if icons::button(ui, Icon::Update, by_itself, artist.auto, BRAND).clicked() {
        artist.auto = true;
        tapped = true;
    }
    tapped
}

/// What plays between this artist's songs unless a song has its own.
fn default_interlude_picker(ui: &mut Ui, artist: &mut Artist, library: &[Interlude]) -> bool {
    ui.label(dim(tr("Between songs by default")));
    let current = library
        .iter()
        .find(|interlude| interlude.id.is_some() && interlude.id == artist.interlude_id)
        .map_or(tr("straight on"), |interlude| interlude.name.as_str());
    let mut changed = false;
    egui::ComboBox::from_id_salt("ztrans")
        .selected_text(current)
        .show_ui(ui, |ui| {
            changed |= ui
                .selectable_value(&mut artist.interlude_id, None, tr("straight on"))
                .changed();
            for interlude in library {
                let Some(id) = interlude.id else { continue };
                changed |= ui
                    .selectable_value(&mut artist.interlude_id, Some(id), &interlude.name)
                    .changed();
            }
        });
    changed
}
