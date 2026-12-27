//! What plays now, above the line-up: the song, how far it is, and what comes next.

use super::*;
use eframe::egui::{Rect, Sense, Vec2};
use lc_engine::{LineupPlay, Phase, trf};
use lc_widgets::theme::{CUE, FX, INK, LINE, dim, mono};

/// The line above the console's play buttons.
pub(super) fn show(ui: &mut Ui, engine: &Engine) {
    let Some(play) = &engine.lineup.play else {
        ui.label(dim(tr(
            "Nothing plays · pick a song and tap Go, or tap Next song to start the night",
        )));
        return;
    };
    match &play.phase {
        Phase::Interlude {
            interlude, next, ..
        } => transition(ui, &interlude.name, song_name(engine, *next)),
        Phase::Song => playing_song(ui, engine, play),
    }
}

fn song_name(engine: &Engine, (artist, song): (usize, usize)) -> &str {
    let artists = &engine.show.lineup.artists;
    artists
        .get(artist)
        .and_then(|artist| artist.songs.get(song))
        .map_or("", |song| &song.name)
}

fn transition(ui: &mut Ui, name: &str, next: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().interact_size.y = TEXT_ROW;
        ui.label(dim(tr("Transition")));
        ui.label(head(name).color(FX));
        ui.label(dim(format!("→ {next}")));
    });
}

fn playing_song(ui: &mut Ui, engine: &Engine, play: &LineupPlay) {
    let artist = &engine.show.lineup.artists[play.artist];
    let song = &artist.songs[play.song];
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().interact_size.y = TEXT_ROW;
        let time = format!("{} / {}", mss(play.sec), mss(song.len));
        ui.label(mono(time, 16.0).color(CUE));
        ui.label(head(&song.name).color(INK));
        ui.label(dim(&artist.name));
        ui.label(dim(where_in_song(engine, play, song)));
    });
    progress_line(ui, (play.sec / song.len.max(1.0)) as f32);
}

/// "bar 2 · 120 BPM · scene 1 of 3 · next on Go"
fn where_in_song(engine: &Engine, play: &LineupPlay, song: &lc_model::Song) -> String {
    let tempo = if song.live && engine.tempo.tap_bpm > 0.0 {
        trf("{} BPM tapped", &[&engine.tempo.tap_bpm])
    } else {
        format!("{} BPM", song.bpm)
    };
    let scenes_played = play.scene.map_or(0, |index| index + 1);
    let mut text = trf(
        "bar {} · {} · scene {} of {}",
        &[&play.bar, &tempo, &scenes_played, &song.scenes.len()],
    );
    if let Some(next) = song.scenes.get(scenes_played) {
        text += &trf(" · next: {} {}", &[&next.name, &trig_text(next)]);
    }
    text
}

/// A thin line that fills while the song plays.
fn progress_line(ui: &mut Ui, played: f32) {
    let (line, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 4.0), Sense::hover());
    let filled = Vec2::new(line.width() * played.clamp(0.0, 1.0), line.height());
    ui.painter().rect_filled(line, 2.0, LINE);
    ui.painter()
        .rect_filled(Rect::from_min_size(line.min, filled), 2.0, CUE);
}
