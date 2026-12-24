//! The wing test (D203): every fader, touch, key and light of the wing on one screen, so a
//! builder can check the wiring. The show doesn't play while it is open.

use eframe::egui::{self, Color32, RichText, Sense, Stroke, Ui, vec2};
use lc_engine::{tr, trf};
use lc_io::lock;
use lc_widgets::theme::{AMBER, BRAND, CUE, INK, KEY, LINE, btn, chip, dim};
use lc_wing::colour;
use lc_wing::modules::motor::NEAR;
use lc_wing::{FADERS, StripKey, TOP};

use crate::App;
use crate::shell::views::Dialog;

/// The key colours the test cycles through, as the screen shows them.
fn key_colour(number: u8) -> &'static str {
    match number {
        colour::OFF => tr("off"),
        colour::DIM => tr("dim"),
        colour::PLAYING => tr("green"),
        colour::STORE => tr("red"),
        _ => tr("purple"),
    }
}

impl App {
    /// Ends the wing test if it runs (its window was closed).
    pub(crate) fn stop_wing_test(&mut self) {
        if let Some(link) = &self.wing {
            let mut link = lock(link);
            if link.test().is_some() {
                link.stop_test();
            }
        }
    }

    pub(crate) fn wing_test_ui(&mut self, ui: &mut Ui) {
        let Some(link) = self.wing.clone() else {
            self.head(ui, tr("Test the wing"));
            ui.label(dim(tr("No wing found: it is on screen 2")));
            return;
        };
        let (test, strips, fixed) = {
            let link = lock(&link);
            (link.test().cloned(), link.test_strips(), link.fixed())
        };
        // A Behringer X-Touch instead of the wing (D238).
        let xtouch = fixed.is_some();
        self.head(
            ui,
            if xtouch {
                tr("Test the X-Touch")
            } else {
                tr("Test the wing")
            },
        );
        let Some(test) = test else {
            lock(&link).start_test();
            return;
        };
        ui.label(dim(tr(
            "Move each fader, touch it and press each key. The show doesn't play while this is open.",
        )));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr("Motors")).strong());
            for (name, value) in [("0%", 0), ("50%", TOP / 2), ("100%", TOP)] {
                if chip(ui, name, test.motors == Some(value), BRAND).clicked() {
                    lock(&link).test_motors(value);
                }
            }
            ui.add_space(16.0);
            ui.label(RichText::new(tr("Key lights")).strong());
            if chip(ui, key_colour(test.colour), false, BRAND)
                .on_hover_text(tr("Every key to the next colour"))
                .clicked()
            {
                lock(&link).test_next_colour();
            }
        });
        ui.add_space(10.0);
        egui::ScrollArea::horizontal().show(ui, |ui| {
            ui.horizontal_top(|ui| {
                for (left, strip) in strips.iter().enumerate() {
                    // A gap between the wing's modules; on an X-Touch before its main fader.
                    let gap = if xtouch {
                        left + 1 == strips.len()
                    } else {
                        left > 0 && left % FADERS == 0
                    };
                    if gap {
                        ui.add_space(14.0);
                    }
                    strip_ui(ui, left, *strip, &test);
                }
            });
        });
        ui.add_space(8.0);
        // The X-Touch's main fader has two keys (◀◀ ▶▶ as Back and Go), no Flash.
        let keys = strips.len() * StripKey::ALL.len() - usize::from(xtouch);
        let pressed = test.pressed.len();
        let moved = test.motors.map(|goal| {
            strips
                .iter()
                .filter(|s| {
                    test.faders
                        .get(s)
                        .is_some_and(|at| at.abs_diff(goal) <= NEAR)
                })
                .count()
        });
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(trf("{} of {} keys pressed", &[&pressed, &keys]))
                    .color(if pressed == keys { CUE } else { INK }),
            );
            if let Some(moved) = moved {
                ui.label(
                    RichText::new(trf("{} of {} motors got there", &[&moved, &strips.len()]))
                        .color(if moved == strips.len() { CUE } else { AMBER }),
                );
            }
        });
        ui.add_space(8.0);
        if btn(ui, tr("Done"), false, BRAND).clicked() {
            self.open_dialog(Dialog::Settings);
        }
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(30));
    }
}

/// One fader: its number, the fader with the motor goal, its value, touch and three keys.
fn strip_ui(ui: &mut Ui, left: usize, strip: u8, test: &lc_core::WingTest) {
    ui.vertical(|ui| {
        ui.set_width(40.0);
        let value = test.faders.get(&strip).copied();
        let touched = test.touched.contains(&strip);
        ui.label(RichText::new(format!("{}", left + 1)).strong());
        let (rect, _) = ui.allocate_exact_size(vec2(40.0, 140.0), Sense::hover());
        let painter = ui.painter();
        let track = egui::Rect::from_center_size(rect.center(), vec2(6.0, rect.height() - 16.0));
        painter.rect_filled(track, 3.0, LINE);
        let y = |v: u16| track.bottom() - track.height() * f32::from(v) / f32::from(TOP);
        if let Some(goal) = test.motors {
            painter.line_segment(
                [
                    egui::pos2(rect.left() + 2.0, y(goal)),
                    egui::pos2(rect.right() - 2.0, y(goal)),
                ],
                Stroke::new(2.0, AMBER),
            );
        }
        if let Some(value) = value {
            let knob = egui::Rect::from_center_size(
                egui::pos2(rect.center().x, y(value)),
                vec2(30.0, 14.0),
            );
            painter.rect_filled(knob, 3.0, if touched { CUE } else { INK });
        }
        ui.label(
            RichText::new(value.map_or_else(
                || "–".to_owned(),
                |v| format!("{:.0}%", f32::from(v) * 100.0 / f32::from(TOP)),
            ))
            .size(12.0),
        );
        ui.label(
            RichText::new(if touched { tr("touch") } else { " " })
                .size(11.0)
                .color(CUE),
        );
        for key in StripKey::ALL {
            let at = (strip, key.index());
            let (rect, _) = ui.allocate_exact_size(vec2(34.0, 22.0), Sense::hover());
            let fill = if test.down.contains(&at) { CUE } else { KEY };
            let painter = ui.painter();
            painter.rect_filled(rect, 4.0, fill);
            if test.pressed.contains(&at) {
                painter.rect_stroke(rect, 4.0, Stroke::new(1.5, BRAND), egui::StrokeKind::Inside);
            }
            let name = match key {
                StripKey::Go => tr("Go"),
                StripKey::Flash => tr("Flash"),
                StripKey::Back => tr("Back"),
            };
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                name,
                egui::FontId::proportional(10.0),
                if test.down.contains(&at) {
                    Color32::BLACK
                } else {
                    INK
                },
            );
        }
    });
}
