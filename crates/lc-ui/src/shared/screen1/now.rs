//! The Now panel, the command line and the check panel.

use super::*;

/// The Now panel: the grand master, the song and scene that play, effects, and the programmer.
pub(super) fn now(ui: &mut Ui, engine: &mut Engine) {
    heading(ui);
    ui.add_space(6.0);
    grand_master_warning(ui, engine);
    ui.separator();
    egui::ScrollArea::vertical().show(ui, |ui| {
        what_plays(ui, engine);
        running_effects(ui, engine);
        ui.separator();
        programmer_state(ui, engine);
    });
}

fn heading(ui: &mut Ui) {
    ui.horizontal(|ui| {
        let logo_place = egui::Rect::from_min_size(ui.cursor().min, Vec2::splat(22.0));
        icons::picture(ui, logo_place, icons::named("logo-mark"));
        ui.add_space(28.0);
        ui.label(RichText::new(tr("Now")).font(theme::head(20.0)).color(INK));
    });
}

/// Says in red when the grand master holds the output back.
fn grand_master_warning(ui: &mut Ui, engine: &Engine) {
    let grand_master = engine.output.grand_master;
    if grand_master >= 1.0 {
        return;
    }
    let text = if grand_master <= 0.0 {
        tr("BLACKOUT").to_owned()
    } else {
        format!("Grand master {:.0} %", grand_master * 100.0)
    };
    ui.label(RichText::new(text).font(theme::head(16.0)).color(PROG));
}

/// What the line-up plays (D119): the song and its scene, big; or the song that is ready.
fn what_plays(ui: &mut Ui, engine: &Engine) {
    match (&engine.lineup.play, engine.wing_song()) {
        (Some(play), _) => playing_song(ui, engine, play),
        (None, Some((artist_index, song_index))) => {
            let artist = &engine.show.lineup.artists[artist_index];
            let song = &artist.songs[song_index];
            ui.label(dim(format!("Ready: {} · {}", artist.name, song.name)));
        }
        (None, None) => {
            ui.label(dim(tr("Nothing plays. Pick a song in the line-up.")));
        }
    }
}

fn playing_song(ui: &mut Ui, engine: &Engine, play: &lc_engine::LineupPlay) {
    let Some(artist) = engine.show.lineup.artists.get(play.artist) else {
        return;
    };
    ui.label(RichText::new(&artist.name).color(DIM));
    let Some(song) = artist.songs.get(play.song) else {
        return;
    };
    ui.label(RichText::new(&song.name).font(theme::head(18.0)).color(INK));
    crate::console::live::song_notes(ui, &song.notes);
    let Some(scene_index) = play.scene else {
        return;
    };
    let Some(scene) = song.scenes.get(scene_index) else {
        return;
    };
    let title = format!("Scene {} {}", scene_index + 1, scene.name);
    ui.label(
        RichText::new(title)
            .font(theme::head(16.0))
            .color(theme::CUE),
    );
    // What is in it, as icons (D123).
    let summary = engine.scene_summary(play.artist, scene);
    let size = Vec2::new(ui.available_width(), 96.0);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    icons::scene_summary_in(ui, rect, &summary, 22.0, INK);
}

/// Effects run from anywhere: name them here with one way to stop them all (D99).
fn running_effects(ui: &mut Ui, engine: &mut Engine) {
    let effects = engine.effects_now();
    if effects.is_empty() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        let names: Vec<&str> = effects.iter().map(|effect| effect.name.as_str()).collect();
        icons::show(ui, Icon::Wave, theme::FX);
        ui.label(RichText::new(names.join(", ")).color(theme::FX));
        if theme::btn(ui, tr("All effects off"), false, PROG).clicked() {
            engine.all_effects_off();
        }
    });
}

/// How many fixtures the programmer holds, what is selected, and Blind.
fn programmer_state(ui: &mut Ui, engine: &Engine) {
    let fixture_count = engine.programmer.values.len();
    let colour = if fixture_count > 0 { PROG } else { DIM };
    ui.label(RichText::new(format!("Programmer: {fixture_count} fixtures")).color(colour));
    let selection = &engine.programmer.selection;
    if !selection.is_empty() {
        let selected = format!("Selected: {}", engine.fixtures_name(selection));
        ui.label(RichText::new(selected).color(theme::SEL));
    }
    // Blind (D126): the programmer is not on stage.
    if engine.output.blind {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(22.0), egui::Sense::hover());
            icons::paint(ui, rect.center(), 10.0, Icon::Blind, theme::AMBER);
            ui.label(RichText::new(tr("Blind")).color(theme::AMBER));
        });
    }
}

/// The command line; `message`: the app's message on the right too (Studio shows it in
/// its status bar instead, D181).
pub(super) fn cmd_line(ui: &mut Ui, engine: &Engine, message: bool) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(tr("Cmd")).color(BRAND).strong());
        ui.label(mono(format!("{}▌", engine.programmer.command_line), 15.0));
        if !message {
            return;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(&engine.message).color(if engine.message_is_error {
                    PROG
                } else {
                    DIM
                }),
            );
        });
    });
}

/// The rig check (D94): which fixture is lit, and the answer buttons.
pub(super) fn check_panel(ui: &mut Ui, engine: &mut Engine) {
    let Some(check) = engine.check.clone() else {
        return;
    };
    egui::Frame::new()
        .fill(theme::PANEL)
        .stroke(egui::Stroke::new(1.0, theme::CUE))
        .corner_radius(8.0)
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                match check.current() {
                    Some(id) => fixture_being_checked(ui, engine, &check, id),
                    None => check_result(ui, engine, &check),
                }
                if btn(ui, tr("Stop the check"), false, theme::INK).clicked() {
                    engine.check_stop();
                }
            });
        });
    ui.add_space(6.0);
}

/// The fixture that is lit now, and the buttons to say whether it works.
fn fixture_being_checked(ui: &mut Ui, engine: &mut Engine, check: &lc_engine::Check, id: u32) {
    let fixture = engine.show.fixture(id);
    let name = fixture.map_or(String::new(), |fixture| format!("{id} · {}", fixture.name));
    let what_to_see = fixture.map_or(String::new(), |fixture| {
        format!(
            "DMX {}.{:03} · it should be on, change colour and move",
            fixture.universe, fixture.addr
        )
    });
    ui.vertical(|ui| {
        let progress = format!("Rig check · {} of {}", check.at + 1, check.ids.len());
        ui.label(dim(progress));
        ui.label(RichText::new(name).size(22.0).strong());
        ui.label(dim(what_to_see));
    });
    ui.add_space(16.0);
    if btn(ui, tr("✓  It works"), false, theme::CUE).clicked() {
        engine.check_answer(true);
    }
    if btn(ui, tr("✗  Doesn't work"), false, PROG).clicked() {
        engine.check_answer(false);
    }
    if check.at > 0 && btn(ui, tr("Back"), false, theme::INK).clicked() {
        engine.check_back();
    }
}

/// After the last fixture: all work, or which ones do not.
fn check_result(ui: &mut Ui, engine: &mut Engine, check: &lc_engine::Check) {
    let (text, colour) = if check.bad.is_empty() {
        (format!("All {} fixtures work", check.ids.len()), theme::CUE)
    } else {
        (format!("Not working: {}", engine.check_list()), PROG)
    };
    ui.label(RichText::new(text).size(20.0).color(colour));
    ui.add_space(16.0);
    if btn(ui, tr("Back"), false, theme::INK).clicked() {
        engine.check_back();
    }
}
