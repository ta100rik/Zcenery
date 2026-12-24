//! The strips of the on-screen wing (scenes, specials, master) and its keypad.

use super::*;

/// One scene of the current song on a strip: its name, fader, Go and Flash. With Store
/// pressed first, Go stores the programmer in that scene.
pub(super) fn scene_strip(ui: &mut Ui, engine: &mut Engine, scene_index: usize) {
    let name = engine
        .wing_scenes()
        .get(scene_index)
        .map(|scene| scene.name.clone());
    let playing = engine.lineup.play.as_ref().and_then(|play| play.scene) == Some(scene_index)
        && engine
            .lineup
            .play
            .as_ref()
            .map(|play| (play.artist, play.song))
            == engine.wing_song();
    let lv = engine.scene_level(scene_index);
    ui.vertical(|ui| {
        ui.set_width(56.0);
        let (bar, _) = ui.allocate_exact_size(Vec2::new(52.0, 3.0), Sense::hover());
        ui.painter()
            .rect_filled(bar, 1.5, if name.is_some() { CUE } else { LINE });
        let full = name.clone().map_or_else(
            || format!("{} —", scene_index + 1),
            |n| format!("{} {n}", scene_index + 1),
        );
        ui.add(
            egui::Label::new(
                RichText::new(&full)
                    .small()
                    .color(if playing { CUE } else { DIM }),
            )
            .truncate(),
        )
        .on_hover_text(&full);
        ui.label(RichText::new(format!("{:.0}%", lv * 100.0)).font(theme::head(14.0)));
        let Some(_) = name else {
            ui.add_enabled_ui(false, |ui| {
                fader(ui, 0.0, LINE);
            });
            return;
        };
        if let Some(level) = fader(ui, lv, CUE) {
            engine.scene_fader(scene_index, level);
        }
        if key(
            ui,
            Icon::Go,
            tr("Go: play this scene"),
            playing.then_some(CUE),
            false,
        )
        .clicked()
        {
            match engine.programmer.armed.take() {
                Some(lc_engine::Arm::Store) => {
                    if let Some((artist, song)) = engine.wing_song() {
                        engine.scene_update(artist, song, scene_index);
                    }
                }
                Some(lc_engine::Arm::Delete) => engine.warn(tr("Delete a scene in the line-up")),
                None => engine.scene_go(scene_index),
            }
        }
        let fl = key(ui, Icon::Flash, tr("Flash: full while held"), None, true);
        let down = fl.is_pointer_button_down_on();
        if down != engine.scene_flashing(scene_index) {
            engine.scene_flash(scene_index, down);
        }
    });
}

/// Special `i` of the playing scene on strip `k` (D160): its fader runs it round and round
/// at that level, Go plays it once, Flash holds it at full.
pub(super) fn special_strip(ui: &mut Ui, engine: &mut Engine, i: usize, strip: usize) {
    let Some(sp) = engine.wing_specials().get(i).cloned() else {
        return;
    };
    let lv = engine.special_level(i);
    ui.vertical(|ui| {
        ui.set_width(56.0);
        let (bar, _) = ui.allocate_exact_size(Vec2::new(52.0, 3.0), Sense::hover());
        ui.painter().rect_filled(bar, 1.5, FX);
        // Its number and icon, as high as a scene strip's name.
        let full = format!("{} {}", strip + 1, lc_engine::special_label(&sp));
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(52.0, 14.0), Sense::hover());
        resp.on_hover_text(format!(
            "{full}: {}",
            crate::shared::tools::beat::special_where(&sp)
        ));
        ui.painter().text(
            rect.left_center(),
            egui::Align2::LEFT_CENTER,
            (strip + 1).to_string(),
            egui::FontId::proportional(11.0),
            FX,
        );
        icons::paint(
            ui,
            rect.center() + Vec2::new(8.0, 0.0),
            7.0,
            Icon::of(sp.kind),
            FX,
        );
        ui.label(RichText::new(format!("{:.0}%", lv * 100.0)).font(theme::head(14.0)));
        if let Some(level) = fader(ui, lv, FX) {
            engine.special_fader(i, level);
        }
        let go_tip = if sp.is_look() {
            tr("Go: on / off")
        } else {
            tr("Go: play it once")
        };
        if key(ui, Icon::Go, go_tip, None, false).clicked() {
            engine.special_shot(i);
        }
        let fl = key(ui, Icon::Flash, tr("Flash: full while held"), None, true);
        let down = fl.is_pointer_button_down_on();
        if down != engine.special_flashing(i) {
            engine.special_flash(i, down);
        }
    });
}

/// The master strip: the grand master's fader, next song and the song before.
pub(super) fn master_strip(ui: &mut Ui, engine: &mut Engine) {
    let gm = engine.output.grand_master;
    ui.vertical(|ui| {
        ui.set_width(56.0);
        let (bar, _) = ui.allocate_exact_size(Vec2::new(52.0, 3.0), Sense::hover());
        ui.painter().rect_filled(bar, 1.5, PROG);
        ui.label(RichText::new(tr("Master")).small().color(DIM));
        ui.label(RichText::new(format!("{:.0}%", gm * 100.0)).font(theme::head(14.0)));
        if let Some(level) = fader(ui, gm, PROG) {
            engine.set_grand_master(level);
        }
        if key(ui, Icon::Next, tr("Next song"), None, false).clicked() {
            engine.wing_next();
        }
        if key(ui, Icon::Prev, tr("Song before"), None, false).clicked() {
            engine.wing_prev();
        }
    });
}

pub(super) const PAD: [[(&str, Key); 4]; 6] = [
    [
        ("7", Key::Digit(7)),
        ("8", Key::Digit(8)),
        ("9", Key::Digit(9)),
        (tx("Thru"), Key::Thru),
    ],
    [
        ("4", Key::Digit(4)),
        ("5", Key::Digit(5)),
        ("6", Key::Digit(6)),
        ("@", Key::At),
    ],
    [
        ("1", Key::Digit(1)),
        ("2", Key::Digit(2)),
        ("3", Key::Digit(3)),
        (tx("Full"), Key::Full),
    ],
    [
        ("0", Key::Digit(0)),
        ("+", Key::Plus),
        (tx("Group"), Key::Group),
        (tx("Store"), Key::Store),
    ],
    [
        (tx("Update"), Key::Update),
        (tx("Delete"), Key::Delete),
        (tx("High"), Key::Highlight),
        (tx("Undo"), Key::Undo),
    ],
    [
        (tx("Clear"), Key::Clear),
        ("", Key::Prev),
        ("", Key::Next),
        (tx("Enter"), Key::Enter),
    ],
];

pub(super) fn pad(ui: &mut Ui, engine: &mut Engine) {
    egui::Grid::new("pad").spacing([5.0, 5.0]).show(ui, |ui| {
        for row in PAD {
            for (n, key) in row {
                let n = tr(n);
                let armed = matches!(
                    (key, engine.programmer.armed),
                    (Key::Store, Some(lc_engine::Arm::Store))
                        | (Key::Delete, Some(lc_engine::Arm::Delete))
                ) || (key == Key::Highlight && engine.programmer.highlight);
                let col = if armed { PROG } else { INK };
                let pic = icons::key(key);
                let text = if pic.is_some() {
                    RichText::new("")
                } else {
                    RichText::new(n).font(theme::head(16.0)).color(col)
                };
                let resp = ui
                    .add(egui::Button::new(text).min_size(Vec2::new(46.0, 40.0)))
                    .on_hover_text(n);
                match (key, pic) {
                    (Key::Prev, _) => icons::paint(ui, resp.rect.center(), 9.0, Icon::FixPrev, INK),
                    (Key::Next, _) => icons::paint(ui, resp.rect.center(), 9.0, Icon::FixNext, INK),
                    (_, Some(src)) => {
                        let rect =
                            egui::Rect::from_center_size(resp.rect.center(), Vec2::splat(18.0));
                        icons::draw(ui, rect, src, col);
                    }
                    _ => {}
                }
                if resp.clicked() {
                    engine.key(key);
                }
            }
            ui.end_row();
        }
    });
}
