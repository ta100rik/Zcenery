//! A mini (a short run of scenes between songs) and its steps.

use super::*;

impl App {
    pub(crate) fn interlude_detail(&mut self, ui: &mut Ui, engine: &mut Engine) -> bool {
        let FSel {
            artist: artist_index,
            song: song_index,
            ..
        } = self.lineup.sel;
        let mut ch = false;
        let song = engine.show.lineup.artists[artist_index].songs[song_index]
            .name
            .clone();
        let own = engine.show.lineup.artists[artist_index].songs[song_index]
            .out
            .is_some();
        let interlude = engine.show.lineup.out_of(artist_index, song_index).cloned();
        ui.label(head(&format!(
            "{}: plays after {song}, into the next song",
            interlude
                .as_ref()
                .map_or(tr("Nothing"), |interlude| interlude.name.as_str())
        )));
        if own {
            let at = InterludeAt::Song(artist_index, song_index);
            ui.horizontal_wrapped(|ui| {
                if let Some(interlude) = engine.interlude_mut(at) {
                    ch |= ui
                        .add(
                            egui::TextEdit::singleline(&mut interlude.name)
                                .desired_width(170.0)
                                .char_limit(30),
                        )
                        .changed();
                }
                if icons::button(
                    ui,
                    Icon::Store,
                    tr("Add a scene from the programmer"),
                    false,
                    BRAND,
                )
                .clicked()
                {
                    engine.interlude_add(at);
                }
                if icons::button(
                    ui,
                    Icon::Saved,
                    tr("Save the transition as a file"),
                    false,
                    INK,
                )
                .clicked()
                    && let Some(interlude) = engine.interlude(at).cloned()
                {
                    self.save_block(engine, &LineupFile::Interlude(interlude));
                }
                if icons::button(ui, Icon::Folder, tr("Load a transition file"), false, INK)
                    .clicked()
                {
                    self.lineup.files = true;
                    self.lineup.upd = false;
                }
                if icons::button(ui, Icon::Undo, tr("Use the artist default"), false, INK).clicked()
                {
                    engine.show.lineup.artists[artist_index].songs[song_index].out = None;
                    ch = true;
                }
            });
            ui.horizontal_wrapped(|ui| ch |= interlude_steps(ui, engine, at));
        } else {
            ui.label(dim(interlude.map_or_else(
                || tr("Straight into the next song.").to_owned(),
                |interlude| {
                    format!(
                        "This song uses the artist default: {} ({} scenes).",
                        interlude.name,
                        interlude.scenes.len()
                    )
                },
            )));
            if icons::button(
                ui,
                Icon::Add,
                tr("Make an own copy for this song"),
                false,
                BRAND,
            )
            .clicked()
            {
                engine.interlude_own(artist_index, song_index);
            }
        }
        ch
    }
}

/// The scenes of a mini .zong: name, fade + hold (the hold can be changed), and a way to take each out.
pub(super) fn interlude_steps(ui: &mut Ui, engine: &mut Engine, at: InterludeAt) -> bool {
    let mut ch = false;
    let mut out = None;
    let Some(interlude) = engine.interlude_mut(at) else {
        return false;
    };
    if interlude.scenes.is_empty() {
        ui.label(dim(tr("straight into the next song")));
    }
    for (j, n) in interlude.scenes.iter_mut().enumerate() {
        if j > 0 {
            ui.label(dim(tr("→")));
        }
        ui.label(format!("{} {}s +", n.name, n.fade));
        ch |= ui
            .add(
                egui::DragValue::new(&mut n.hold)
                    .range(0.0..=600.0)
                    .speed(0.1)
                    .suffix(" s"),
            )
            .on_hover_text(tr("Hold: how long it stays before the next scene"))
            .number_field()
            .changed();
        if icons::button(ui, Icon::Close, tr("Take this scene out"), false, PROG).clicked() {
            out = Some(j);
        }
    }
    if let Some(j) = out {
        interlude.scenes.remove(j);
        ch = true;
    }
    ch
}
