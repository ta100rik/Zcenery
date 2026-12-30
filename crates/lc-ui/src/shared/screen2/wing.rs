//! The on-screen wing (D44, D52): one strip per scene, then the master, with its faders and keys.

use super::*;

/// The room between the parts of the wing: with more, the last keys of the keypad (Thru, @,
/// Full, Store, Undo, Enter) fall off a 1920 px screen.
const BETWEEN_PARTS: f32 = 4.0;

/// The faders and keys (D119): one strip per scene of the current song, then the master.
pub(super) fn wing(ui: &mut Ui, engine: &mut Engine) {
    let pages = engine.wing_pages();
    if engine.wing.page >= pages {
        engine.wing.page = 0;
    }
    // A new scene plays: the faders turn to its page (D123).
    let now = engine
        .playing()
        .filter(|n| Some((n.0, n.1)) == engine.wing_song());
    if theme::changed(ui, "wing", now)
        && let Some((_, _, scene_index)) = now
    {
        engine.wing.page = scene_index / STRIPS;
    }
    // Everything starts at the top, as on the prototype's wing.
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = BETWEEN_PARTS;
        ui.vertical(|ui| {
            ui.label(dim(tr("Page")));
            for page in 0..pages {
                if btn(ui, (page + 1).to_string(), page == engine.wing.page, BRAND).clicked() {
                    engine.wing.page = page;
                }
            }
            // The hazer on and off, on every page (D84).
            if engine.has_haze() {
                ui.add_space(8.0);
                if btn(ui, tr("Haze"), engine.output.haze, SKY).clicked() {
                    engine.set_haze(!engine.output.haze);
                }
            }
            // Walk-in lamps (D138): on from start-up; the + makes the selection the lamps.
            // It stands under the lamps: beside them it pushed the keypad off a 1920 px screen.
            ui.add_space(8.0);
            if !engine.show.walk.is_empty()
                && icons::button(
                    ui,
                    Icon::WalkInLights,
                    tr("Walk-in lamps: on from start-up"),
                    engine.output.walk,
                    theme::AMBER,
                )
                .clicked()
            {
                engine.set_walk(!engine.output.walk);
            }
            if !engine.programmer.selection.is_empty()
                && icons::button(
                    ui,
                    Icon::Add,
                    tr("Walk-in lamps: the selection"),
                    false,
                    theme::AMBER,
                )
                .clicked()
            {
                engine.store_walk();
            }
        });
        ui.separator();
        let n = engine.wing_scenes().len();
        for strip in engine.wing.page * STRIPS..(engine.wing.page + 1) * STRIPS {
            if strip >= n && strip - n < engine.wing_specials().len() {
                special_strip(ui, engine, strip - n, strip);
            } else {
                scene_strip(ui, engine, strip);
            }
        }
        ui.separator();
        master_strip(ui, engine);
        // Tap tempo (D157), big and next to the master.
        ui.vertical(|ui| {
            ui.add_space(22.0);
            crate::shared::tools::beat::tap(ui, engine, Vec2::new(84.0, 150.0));
        });
        ui.separator();
        encoders(ui, engine);
        ui.separator();
        ui.vertical(|ui| {
            pad(ui, engine);
            // Stepping through the selection (D130): where you are, and All to get it back.
            if let Some((step, n)) = engine.step_at() {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{step}/{n}"))
                            .font(theme::head(16.0))
                            .color(PROG),
                    );
                    if ui.button(tr("All")).clicked() {
                        engine.step_all();
                    }
                });
            }
        });
    });
}

/// A fader: drag the cap, tap to jump, or turn the wheel / ↑ ↓ over it (D156). Gives the new
/// level when it moved.
pub(super) fn fader(ui: &mut Ui, lv: f64, colour: Color32) -> Option<f64> {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(48.0, 150.0), Sense::click_and_drag());
    let painter = ui.painter();
    painter.rect_filled(
        egui::Rect::from_center_size(rect.center(), Vec2::new(4.0, rect.height() - 12.0)),
        2.0,
        Color32::BLACK,
    );
    let y = rect.bottom() - 12.0 - (rect.height() - 24.0) * lv as f32;
    let cap = egui::Rect::from_center_size(egui::pos2(rect.center().x, y), Vec2::new(44.0, 24.0));
    painter.rect_filled(cap, 4.0, Color32::from_rgb(0xb5, 0xbe, 0xc4));
    painter.line_segment(
        [
            cap.left_center() + Vec2::new(4.0, 0.0),
            cap.right_center() - Vec2::new(4.0, 0.0),
        ],
        Stroke::new(2.0, colour),
    );
    let turned = crate::shell::keys::turn(ui, &resp);
    resp.interact_pointer_pos()
        .filter(|_| resp.dragged() || resp.clicked())
        .map(|pos| {
            f64::from((rect.bottom() - 12.0 - pos.y) / (rect.height() - 24.0)).clamp(0.0, 1.0)
        })
        .or_else(|| (turned != 0.0).then(|| (lv + turned * 0.05).clamp(0.0, 1.0)))
}

/// A key under a fader with an icon; `hold` makes it a key that works while pressed.
pub(super) fn key(
    ui: &mut Ui,
    icon: Icon,
    tip: &str,
    on: Option<Color32>,
    hold: bool,
) -> egui::Response {
    let button = egui::Button::new("")
        .min_size(Vec2::new(52.0, 40.0))
        .stroke(Stroke::new(
            if on.is_some() { 2.0 } else { 1.0 },
            on.unwrap_or(LINE),
        ));
    let resp = ui
        .add(if hold {
            button.sense(Sense::click_and_drag())
        } else {
            button
        })
        .on_hover_text(tip);
    icons::paint(ui, resp.rect.center(), 9.0, icon, INK);
    resp
}
