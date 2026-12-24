//! The first row of a song: name, tempo, length and what plays after it.

use super::*;

pub(super) fn settings_row(ui: &mut Ui, engine: &mut Engine, place: SongPlace) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        let Some(song) = place.song_mut(engine) else {
            return;
        };
        changed |= name_field(ui, song);
        changed |= tempo_field(ui, song);
        changed |= length_field(ui, song);
        changed |= live_tempo_button(ui, song);
        changed |= what_plays_after(ui, engine, place);
    });
    changed
}

fn name_field(ui: &mut Ui, song: &mut Song) -> bool {
    ui.add(
        egui::TextEdit::singleline(&mut song.name)
            .desired_width(170.0)
            .char_limit(40),
    )
    .changed()
}

fn tempo_field(ui: &mut Ui, song: &mut Song) -> bool {
    ui.label(dim(tr("BPM")));
    ui.add(
        egui::DragValue::new(&mut song.bpm)
            .range(30.0..=300.0)
            .speed(0.5),
    )
    .number_field()
    .changed()
}

fn length_field(ui: &mut Ui, song: &mut Song) -> bool {
    ui.label(dim(tr("length")));
    ui.add(
        egui::DragValue::new(&mut song.len)
            .range(10.0..=3600.0)
            .speed(1.0)
            .custom_formatter(|seconds, _| mss(seconds))
            .custom_parser(minutes_and_seconds),
    )
    .number_field()
    .changed()
}

/// "3:20" or plain seconds, as seconds.
fn minutes_and_seconds(text: &str) -> Option<f64> {
    text.split_once(':')
        .and_then(|(minutes, seconds)| {
            Some(minutes.parse::<f64>().ok()? * 60.0 + seconds.parse::<f64>().ok()?)
        })
        .or_else(|| text.parse().ok())
}

fn live_tempo_button(ui: &mut Ui, song: &mut Song) -> bool {
    let hint = tr("Live tempo: bars follow the tempo you tap");
    let tapped = icons::button(ui, Icon::Beat, hint, song.live, BRAND).clicked();
    if tapped {
        song.live = !song.live;
    }
    tapped
}

/// What the picker for "then" can be set to.
enum After {
    ArtistDefault,
    CopyOf(u32),
}

/// The interlude after the song: the artist's default, or its own copy of a library one.
fn what_plays_after(ui: &mut Ui, engine: &mut Engine, place: SongPlace) -> bool {
    ui.label(dim(tr("then")));
    let Some(picked) = pick_what_plays_after(ui, engine, place) else {
        return false;
    };
    let own_copy = match picked {
        After::ArtistDefault => None,
        After::CopyOf(id) => engine.interlude(InterludeAt::Lib(id)).map(Interlude::copy),
    };
    if let Some(song) = place.song_mut(engine) {
        song.out = own_copy;
    }
    true
}

fn pick_what_plays_after(ui: &mut Ui, engine: &Engine, place: SongPlace) -> Option<After> {
    let own = &place.song(engine)?.out;
    let current = own.as_ref().map_or_else(
        || tr("Artist default").to_owned(),
        |interlude| format!("Own: {}", interlude.name),
    );
    let mut picked = None;
    egui::ComboBox::from_id_salt("zout")
        .selected_text(current)
        .show_ui(ui, |ui| {
            if ui
                .selectable_label(own.is_none(), tr("Artist default"))
                .clicked()
            {
                picked = Some(After::ArtistDefault);
            }
            for interlude in &engine.show.lineup.interludes {
                let Some(id) = interlude.id else { continue };
                let label = format!("Copy of {}", interlude.name);
                if ui.selectable_label(false, label).clicked() {
                    picked = Some(After::CopyOf(id));
                }
            }
        });
    picked
}
