//! Screen 2 (above the faders): encoders, the libraries of blocks, the scene tiles and the
//! magic sheet, and the on-screen wing when no wing is connected (D44, D52).

use eframe::egui::{self, Color32, Frame, Margin, RichText, Sense, Stroke, Ui, Vec2};
use lc_engine::tr;
use lc_engine::tx;
use lc_engine::{Block, COLOURS, Engine, INTENSITIES, Key, POSITIONS, Place, STRIPS};
use lc_model::{ATTRIBUTES, Attribute, FixtureLook, PieceKind};
use lc_widgets::keyboard::NumberField;

use crate::{App, BTab, Mode};
use lc_widgets::icons::{self, Icon};
use lc_widgets::theme::{
    self, BRAND, CUE, DIM, FX, GRP, INK, LINE, PROG, SEL, SKY, btn, card, dim,
};

mod add_fixture;
mod build;
mod lights;
mod patch_card;
mod piece_card;
mod scene_editor;
mod scenery;
mod selection;
mod wing;
mod wing_strips;

pub(crate) use build::colours;
pub(crate) use lights::{groups, picture_of};
use selection::*;
use wing::*;
use wing_strips::*;

pub(crate) use scenery::SceneryStep;

impl App {
    pub(crate) fn screen2(&mut self, ui: &mut Ui, engine: &mut Engine) {
        // Studio's calm layout: the selection bar only once fixtures are picked or a
        // scene is edited; the strip under the stage stays quiet until then.
        let quiet = self.calm_on()
            && (self.is_making_an_effect(engine)
                || engine.programmer.selection.is_empty() && engine.lineup.editing.is_none());
        if !quiet {
            self.selection_bar(ui, engine);
        }
        if let Some(pad) = self.pad {
            egui::Panel::top("pad")
                .frame(
                    Frame::new()
                        .fill(theme::PANEL2)
                        .inner_margin(Margin::symmetric(12, 8))
                        .stroke(Stroke::new(1.0, LINE)),
                )
                .show(ui, |ui| {
                    if pad == Pad::Effect {
                        self.effect_pad(ui, engine);
                    } else if top_pad(ui, engine, pad) {
                        self.pad = None;
                    }
                });
        }
        if self.faders_shown() {
            egui::Panel::bottom("wing")
                .frame(
                    Frame::new()
                        .fill(theme::BG)
                        .inner_margin(8)
                        .stroke(Stroke::new(1.0, LINE)),
                )
                .show(ui, |ui| wing(ui, engine));
        }
        egui::CentralPanel::default()
            .frame(Frame::new().fill(theme::PANEL).inner_margin(10))
            .show(ui, |ui| match self.mode {
                Mode::Scenery => self.scenery(ui, engine),
                Mode::Build => self.blocks(ui, engine),
                Mode::Live => self.live(ui, engine),
            });
    }

    /// The faders on screen 2: folded away in Build unless asked for (D81).
    /// The bar on top: the selection and its encoders (dimmer, pan, tilt…).
    fn selection_bar(&mut self, ui: &mut Ui, engine: &mut Engine) {
        egui::Panel::top("enc")
            .frame(
                Frame::new()
                    .fill(Color32::BLACK)
                    .inner_margin(Margin::symmetric(10, 6)),
            )
            .show(ui, |ui| {
                // Gear first, so it always fits; the cells share what is left.
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Studio's workspace: the gear is in the toolbar; no Blind or faders,
                    // nothing plays there (D181).
                    if !self.workspace_on() {
                        self.gear(ui);
                        // Blind (D126): change things without the stage seeing it.
                        if icons::button(
                            ui,
                            Icon::Blind,
                            if engine.output.blind {
                                tr("Blind off")
                            } else {
                                tr("Blind")
                            },
                            engine.output.blind,
                            theme::AMBER,
                        )
                        .clicked()
                        {
                            engine.set_blind(!engine.output.blind);
                        }
                        // Faders always one tap away: hide them for room, show them again.
                        let shown = self.faders_shown();
                        if btn(ui, tr("Faders"), shown, BRAND)
                            .on_hover_text(if shown {
                                tr("Hide the faders")
                            } else {
                                tr("Show the faders")
                            })
                            .clicked()
                        {
                            if self.mode == Mode::Build {
                                self.settings.build_faders = !shown;
                            } else {
                                self.settings.hide_faders = shown;
                            }
                            self.store.save_settings(&self.settings);
                        }
                    }
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        if let Some(picked) = selection(ui, engine, self.pad) {
                            // A second tap on the same cell closes it again.
                            self.pad = (self.pad != Some(picked)).then_some(picked);
                        }
                    });
                });
            });
    }

    fn faders_shown(&self) -> bool {
        if self.workspace_on() {
            return false;
        }
        if self.mode == Mode::Build {
            self.settings.build_faders
        } else {
            !self.settings.hide_faders
        }
    }
}

pub(crate) fn section(ui: &mut Ui, colour: Color32, name: &str) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(4.0, 16.0), Sense::hover());
        ui.painter().rect_filled(rect, 2.0, colour);
        ui.label(RichText::new(name).color(DIM));
    });
}

/// A library block: a tile with a picture (or look) and a word.
/// A library tile as in the prototype: the picture, its name below.
fn pic_tile(ui: &mut Ui, name: &str, src: egui::ImageSource<'static>) -> egui::Response {
    // One widget, so a tap anywhere on the tile counts (the picture and name don't take it).
    let galley = ui
        .painter()
        .layout(name.to_owned(), egui::FontId::proportional(11.0), DIM, 58.0);
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(66.0, 47.0 + galley.size().y), Sense::click());
    let painter = ui.painter();
    let fill = if resp.hovered() {
        theme::KEYHI
    } else {
        theme::PANEL2
    };
    painter.rect(
        rect,
        8.0,
        fill,
        Stroke::new(1.0, LINE),
        egui::StrokeKind::Inside,
    );
    let pic = egui::Rect::from_center_size(
        egui::pos2(rect.center().x, rect.top() + 4.0 + 16.5),
        Vec2::new(40.0, 33.0),
    );
    icons::picture(ui, pic, src);
    let at = egui::pos2(rect.center().x - galley.size().x / 2.0, pic.bottom() + 4.0);
    ui.painter().galley(at, galley, DIM);
    resp.on_hover_text(name)
}

/// What a block shows above its name.
pub(crate) enum Pic<'a> {
    /// Light dots: what it looks like.
    Look(&'a [FixtureLook]),
    /// Beams from the top: (across 0..1, angle in degrees); none = straight at you.
    Beams(&'a [(f32, f32)]),
    /// A colour swatch.
    Colour(Color32),
}

/// The pictures of the position blocks, in the order of POSITIONS (as on the prototype).
pub(crate) const BEAMS: [&[(f32, f32)]; 6] = [
    &[(0.5, 0.0)],
    &[],
    &[(0.5, -35.0)],
    &[(0.5, 35.0)],
    &[(0.25, 30.0), (0.75, -30.0)],
    &[
        (0.15, -40.0),
        (0.32, -20.0),
        (0.5, 0.0),
        (0.68, 20.0),
        (0.85, 40.0),
    ],
];

fn block(ui: &mut Ui, name: &str, pic: Pic<'_>) -> egui::Response {
    // One widget, so a tap anywhere on the block counts.
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(104.0, 64.0), Sense::click());
    let painter = ui.painter();
    let fill = if resp.hovered() {
        theme::KEYHI
    } else {
        theme::PANEL2
    };
    painter.rect(
        rect,
        8.0,
        fill,
        Stroke::new(1.0, LINE),
        egui::StrokeKind::Inside,
    );
    let warm = Color32::from_rgba_unmultiplied(255, 226, 168, 140);
    match pic {
        Pic::Look(look) => {
            let w = theme::mini_width(look, 9.0);
            theme::mini_at(
                painter,
                egui::pos2(rect.center().x - w / 2.0, rect.top() + 14.0),
                look,
                9.0,
            );
        }
        Pic::Colour(colour) => {
            let sw = egui::Rect::from_min_max(
                rect.min + Vec2::new(6.0, 6.0),
                egui::pos2(rect.right() - 6.0, rect.top() + 30.0),
            );
            painter.rect_filled(sw, 5.0, colour);
        }
        Pic::Beams([]) => {
            // Front: the beam comes straight at you.
            painter.circle_filled(
                egui::pos2(rect.center().x, rect.top() + 18.0),
                11.0,
                warm.gamma_multiply(0.5),
            );
            painter.circle_filled(egui::pos2(rect.center().x, rect.top() + 18.0), 6.0, warm);
        }
        Pic::Beams(beams) => {
            let (top, len, half) = (rect.top() + 5.0, 24.0, 4.0);
            for &(x, deg) in beams {
                let x = rect.left() + 14.0 + x * (rect.width() - 28.0);
                let (sin, cos) = deg.to_radians().sin_cos();
                let end = egui::pos2(x + sin * len, top + cos * len);
                let side = Vec2::new(cos, -sin) * half;
                painter.add(egui::Shape::convex_polygon(
                    vec![egui::pos2(x, top), end + side, end - side],
                    warm,
                    Stroke::NONE,
                ));
                painter.rect_filled(
                    egui::Rect::from_center_size(egui::pos2(x, top), Vec2::new(7.0, 5.0)),
                    2.0,
                    theme::DIM,
                );
            }
        }
    }
    painter.text(
        egui::pos2(rect.center().x, rect.top() + 34.0),
        egui::Align2::CENTER_TOP,
        name,
        egui::FontId::proportional(13.0),
        INK,
    );
    resp
}

/// A [`block`] with a ring around it while the picked lights have what it sets.
pub(crate) fn choice(ui: &mut Ui, name: &str, pic: Pic<'_>, chosen: bool) -> egui::Response {
    let response = block(ui, name, pic);
    if chosen {
        let ring = Stroke::new(2.0, INK);
        ui.painter()
            .rect_stroke(response.rect, 8.0, ring, egui::StrokeKind::Inside);
    }
    response
}

/// What the programmer holds for the first picked light.
fn held(engine: &Engine, attribute: Attribute) -> Option<f64> {
    let first = engine.programmer.selection.first()?;
    engine.programmer.values.get(first)?.get(attribute)
}

/// The value of an attribute for the first selected fixture, and whether the programmer holds it.
fn value(engine: &Engine, attr: &lc_model::AttributeInfo) -> (Option<f64>, bool) {
    let first = engine.programmer.selection.first().copied();
    let shown = first.map(|id| {
        engine
            .programmer
            .values
            .get(&id)
            .and_then(|held| held.get(attr.attr))
            .unwrap_or_else(|| {
                engine
                    .output
                    .fixtures
                    .get(&id)
                    .map_or(0.0, |out| out.get(attr.attr))
            })
    });
    let prog = first.is_some_and(|id| {
        engine
            .programmer
            .values
            .get(&id)
            .is_some_and(|held| held.get(attr.attr).is_some())
    });
    (shown, prog)
}

fn value_text(attr: &lc_model::AttributeInfo, value: Option<f64>) -> String {
    value.map_or_else(
        || "–".to_owned(),
        |value| format!("{value:.0}{}", attr.unit),
    )
}

/// What a tap on the top bar opens (D82).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Pad {
    /// Pick fixtures: groups, or fixtures by type.
    Sel,
    /// Set one attribute (index in ATTRIBUTES) with a big slider.
    Attribute(usize),
    /// Turn effects on and off on the selection (D120).
    Effect,
}
