//! The big Tap button (D157) and the editor for a scene's specials (D160).

use eframe::egui::{self, Color32, Response, Sense, Stroke, Ui, Vec2};
use lc_engine::{BeatNow, BeatOf, Engine, special_name, tr, trf};
use lc_model::{SPECIALS, Special};

use super::rhythm::{follow_button, own_tap};
use lc_widgets::icons::{self, Icon};
use lc_widgets::theme::{self, AMBER, BG, DIM, FX, INK, KEY};

/// Tap on the beat of the show; the tempo is under the word.
pub(crate) fn tap(ui: &mut Ui, engine: &mut Engine, size: Vec2) -> Response {
    let beat = BeatNow {
        bpm: engine.bpm(),
        phase: engine.beat_phase(),
        own: engine.tempo.tap_bpm > 0.0,
    };
    let tip = tr("Tap on the beat: the tempo for effects and specials (/)");
    let (tapped, response) = tap_pad(ui, size, beat, tip);
    if tapped {
        engine.tap_beat();
    }
    response
}

/// A pad to tap `beat` on. It counts on the press, not the release, so it is on time. Its
/// light flashes on every beat once one is tapped (`beat.own`). True when it was tapped.
pub(crate) fn tap_pad(ui: &mut Ui, size: Vec2, beat: BeatNow, tip: &str) -> (bool, Response) {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let response = response.on_hover_text(tip);
    let tapped = response.contains_pointer() && ui.input(|i| i.pointer.primary_pressed());
    let glow = if beat.own {
        ui.ctx().request_repaint();
        (1.0 - beat.phase as f32).powi(3)
    } else {
        0.0
    };
    let edge = Stroke::new(2.0, AMBER);
    let fill = lerp(KEY, AMBER, glow);
    ui.painter()
        .rect(rect, 8.0, fill, edge, egui::StrokeKind::Inside);
    tap_text(ui, rect, beat, if glow > 0.5 { BG } else { INK });
    (tapped, response)
}

/// The icon, the word Tap and the tempo.
fn tap_text(ui: &Ui, rect: egui::Rect, beat: BeatNow, ink: Color32) {
    let big = (rect.height() * 0.3).clamp(14.0, 30.0);
    let line = Vec2::new(0.0, big * 0.95);
    let centre = rect.center();
    icons::paint(ui, centre - line, big * 0.35, Icon::Beat, ink);
    ui.painter().text(
        centre,
        egui::Align2::CENTER_CENTER,
        tr("Tap"),
        theme::head(big),
        ink,
    );
    ui.painter().text(
        centre + line,
        egui::Align2::CENTER_CENTER,
        format!("{:.0} BPM", beat.bpm),
        egui::FontId::proportional((big * 0.5).max(10.0)),
        if beat.own { ink } else { DIM },
    );
}

fn lerp(from: Color32, to: Color32, amount: f32) -> Color32 {
    let mix = |x: u8, y: u8| (f32::from(y) - f32::from(x)).mul_add(amount, f32::from(x)) as u8;
    Color32::from_rgb(
        mix(from.r(), to.r()),
        mix(from.g(), to.g()),
        mix(from.b(), to.b()),
    )
}

/// Where a special plays: its group, its fixtures, or every lamp.
pub(crate) fn special_where(sp: &Special) -> String {
    if sp.is_look() {
        return trf("{} fixtures", &[&sp.look.len()]);
    }
    sp.grp.clone().unwrap_or_else(|| {
        if sp.ids.is_empty() {
            tr("Every lamp").to_owned()
        } else {
            trf("{} fixtures", &[&sp.ids.len()])
        }
    })
}

/// The specials of the scene being edited (D160): tap a kind to add one on the selection
/// (nothing selected: every lamp). Each row: its fixtures (tap to select them), beats, also
/// on the scene's Go, and delete. Every change shows on stage at once.
pub(crate) fn specials_editor(ui: &mut Ui, engine: &mut Engine) {
    ui.horizontal_wrapped(|ui| {
        icons::show(ui, Icon::Special, FX);
        ui.label(egui::RichText::new(tr("Specials")).color(FX).strong());
        icons::show(ui, Icon::Add, DIM);
        let on = if engine.programmer.selection.is_empty() {
            tr("Every lamp").to_owned()
        } else {
            trf("{} fixtures", &[&engine.programmer.selection.len()])
        };
        ui.label(egui::RichText::new(on).color(DIM));
        for kind in SPECIALS {
            if icons::button(ui, Icon::of(kind), special_name(kind), false, FX).clicked() {
                engine.special_add(kind);
            }
        }
        // D173: a small scene of its own, from what the programmer holds for the selection.
        if icons::button(
            ui,
            Icon::Scene,
            tr("Special scene: what the programmer holds for the selection, over the playing scene"),
            false,
            FX,
        )
        .clicked()
        {
            engine.special_add_look();
        }
        // D176: everything dark over the scene, except the selection (the door).
        if icons::button(
            ui,
            Icon::BlackoutDoor,
            tr("Blackout special: everything dark, except the fixtures selected (the door)"),
            false,
            FX,
        )
        .clicked()
        {
            engine.special_add_blackout();
        }
    });
    for (i, sp) in engine
        .specials_being_edited()
        .to_vec()
        .into_iter()
        .enumerate()
    {
        ui.horizontal(|ui| {
            if !sp.is_look() {
                own_tap(ui, engine, BeatOf::Special(i));
            }
            icons::show(ui, Icon::of(sp.kind), FX);
            ui.label(egui::RichText::new(lc_engine::special_label(&sp)).color(INK));
            if ui
                .button(special_where(&sp))
                .on_hover_text(tr("Select its fixtures"))
                .clicked()
            {
                engine.special_pick(i);
            }
            let step = if sp.is_look() {
                0
            } else {
                theme::stepper(ui, tr("Beats"), &sp.beats.to_string())
            };
            if step != 0 {
                let beats = sp.beats.saturating_add_signed(step).clamp(1, 32);
                engine.special_set(
                    i,
                    Some(Special {
                        beats,
                        ..sp.clone()
                    }),
                );
            }
            if !sp.is_look() {
                follow_button(ui, engine, BeatOf::Special(i));
            }
            if icons::button(ui, Icon::Go, tr("Also on the scene's Go"), sp.go, FX).clicked() {
                engine.special_set(
                    i,
                    Some(Special {
                        go: !sp.go,
                        ..sp.clone()
                    }),
                );
            }
            if icons::button(ui, Icon::Delete, tr("Delete"), false, FX).clicked() {
                engine.special_delete(i);
            }
        });
    }
}

/// A scene's specials as icons, the ones on Go with a Go icon after them (D160).
pub(crate) fn specials_sum(ui: &mut Ui, specials: &[Special]) {
    if specials.is_empty() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        icons::show(ui, Icon::Special, FX);
        for sp in specials {
            icons::show(ui, Icon::of(sp.kind), FX).on_hover_text(format!(
                "{}: {}",
                lc_engine::special_label(sp),
                special_where(sp)
            ));
            if sp.go {
                icons::show(ui, Icon::Go, DIM).on_hover_text(tr("Also on the scene's Go"));
            }
        }
    });
}
