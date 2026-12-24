//! Palettes on screen 1 in Live (D214): big touch buttons for colours and positions, the
//! built-in ones and the operator's own, to change the look live without a scene. With
//! nothing selected they go to every fixture. Everything works by touch (D235): big group
//! buttons on top (the groups named in Studio first, D233) and your own colours and
//! positions stored from the same page, named for you.

use eframe::egui::{self, Color32, RichText, Sense, Stroke, Ui, Vec2};

use lc_engine::{Block, COLOURS, Engine, Key, POSITIONS, tr};
use lc_model::FixtureLook;
use lc_widgets::theme::{self, AMBER, BRAND, INK, LINE, PROG, btn, dim};

use crate::App;

/// One big button: a colour swatch (or none) and its name.
fn pad(ui: &mut Ui, name: &str, swatch: Option<Color32>) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(132.0, 86.0), Sense::click());
    let painter = ui.painter();
    let fill = if resp.is_pointer_button_down_on() {
        theme::KEYHI
    } else {
        theme::KEY
    };
    painter.rect(
        rect,
        10.0,
        fill,
        Stroke::new(1.0, LINE),
        egui::StrokeKind::Inside,
    );
    if let Some(colour) = swatch {
        painter.rect_filled(
            egui::Rect::from_min_size(rect.min + Vec2::new(8.0, 8.0), Vec2::new(116.0, 40.0)),
            6.0,
            colour,
        );
    }
    painter.text(
        rect.center_bottom() - Vec2::new(0.0, 18.0),
        egui::Align2::CENTER_CENTER,
        name,
        theme::head(16.0),
        INK,
    );
    resp
}

/// One big group button: its name and how many fixtures, lit while it is the selection.
fn group_pad(ui: &mut Ui, name: &str, count: usize, on: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(150.0, 58.0), Sense::click());
    let painter = ui.painter();
    let fill = if on || resp.is_pointer_button_down_on() {
        theme::KEYHI
    } else {
        theme::KEY
    };
    let edge = if on {
        Stroke::new(3.0, theme::SEL)
    } else {
        Stroke::new(1.0, LINE)
    };
    painter.rect(rect, 10.0, fill, edge, egui::StrokeKind::Inside);
    let name = if name.chars().count() > 16 {
        format!("{}…", name.chars().take(15).collect::<String>())
    } else {
        name.to_owned()
    };
    painter.text(
        rect.center() - Vec2::new(0.0, 8.0),
        egui::Align2::CENTER_CENTER,
        name,
        theme::head(16.0),
        INK,
    );
    painter.text(
        rect.center() + Vec2::new(0.0, 14.0),
        egui::Align2::CENTER_CENTER,
        if count == 1 {
            tr("1 fixture").to_owned()
        } else {
            lc_engine::trf("{} fixtures", &[&count])
        },
        egui::FontId::proportional(12.0),
        theme::DIM,
    );
    resp
}

fn heading(ui: &mut Ui, colour: Color32, text: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(text).font(theme::head(17.0)).color(colour));
    ui.add_space(2.0);
}

impl App {
    pub(crate) fn palettes(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let selected = engine.programmer.selection.clone();
        let ids: Vec<u32> = if selected.is_empty() {
            engine
                .show
                .fixtures
                .iter()
                .map(|fixture| fixture.id)
                .collect()
        } else {
            selected.clone()
        };
        ui.horizontal(|ui| {
            ui.label(dim(if selected.is_empty() {
                tr("Nothing selected: a tap changes every fixture. Pick a group above for fewer.")
                    .to_owned()
            } else {
                lc_engine::trf("{} fixtures selected", &[&selected.len()])
            }));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if btn(ui, tr("Release all"), false, PROG)
                    .on_hover_text(tr("Gives every fixture back to the scenes"))
                    .clicked()
                {
                    for _ in 0..3 {
                        engine.key(Key::Clear);
                    }
                }
            });
        });
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(10.0);
            Self::group_pads(ui, engine, &selected);
            heading(ui, AMBER, tr("Colours"));
            ui.horizontal_wrapped(|ui| {
                for (index, (hue, sat, name)) in COLOURS.iter().enumerate() {
                    let colour = theme::light(
                        &FixtureLook {
                            dim: 100.0,
                            hue: *hue,
                            sat: *sat,
                            ..FixtureLook::default()
                        },
                        1.0,
                    );
                    if pad(ui, tr(name), Some(colour)).clicked() {
                        engine.apply_block(Block::Colour(index), &ids);
                    }
                }
                self.own_pads(ui, engine, &ids, true);
                store_pad(ui, engine, true, !selected.is_empty());
            });
            heading(ui, BRAND, tr("Positions"));
            ui.horizontal_wrapped(|ui| {
                for (index, name) in POSITIONS.iter().enumerate() {
                    if pad(ui, tr(name), None).clicked() {
                        engine.apply_block(Block::Position(index), &ids);
                    }
                }
                self.own_pads(ui, engine, &ids, false);
                store_pad(ui, engine, false, !selected.is_empty());
            });
        });
    }

    /// The groups as big buttons (D235): the ones named in Studio first, then the built-in
    /// ones and the trusses. A tap selects the group; a tap on the selected one selects
    /// nothing again, so the pads go to every fixture.
    fn group_pads(ui: &mut Ui, engine: &mut Engine, selected: &[u32]) {
        let all = engine.show.all_groups();
        let mut sel = selected.to_vec();
        sel.sort_unstable();
        let mut order: Vec<usize> = (0..all.len())
            .filter(|i| engine.show.group_category(*i) == 1)
            .collect();
        order.extend((0..all.len()).filter(|i| engine.show.group_category(*i) != 1));
        heading(ui, theme::SEL, tr("Groups"));
        ui.horizontal_wrapped(|ui| {
            for index in order {
                let (name, ids) = &all[index];
                if ids.is_empty() {
                    continue;
                }
                let mut sorted = ids.clone();
                sorted.sort_unstable();
                let on = sorted == sel;
                if group_pad(ui, &group_name(name), ids.len(), on).clicked() {
                    if on {
                        engine.select(Vec::new());
                    } else {
                        engine.group(index);
                    }
                }
            }
        });
    }

    /// The operator's own colours or positions (stored in Build), as pads.
    fn own_pads(&mut self, ui: &mut Ui, engine: &mut Engine, ids: &[u32], colour: bool) {
        let mine: Vec<(usize, lc_model::Palette)> = engine
            .show
            .palettes
            .iter()
            .cloned()
            .enumerate()
            .filter(|(_, palette)| palette.is_colour() == colour)
            .collect();
        for (index, palette) in mine {
            let swatch = colour.then(|| {
                let mut look = FixtureLook {
                    dim: 100.0,
                    ..FixtureLook::default()
                };
                look.apply(&palette.values);
                theme::light(&look, 1.0)
            });
            if pad(ui, &palette.name, swatch).clicked() {
                engine.apply_block(Block::Palette(index), ids);
            }
        }
    }
}

/// The built-in group names translated; the ones named in Studio stay as they are.
fn group_name(name: &str) -> String {
    match name {
        "All" => tr("All").to_owned(),
        "Spots" => tr("Spots").to_owned(),
        "Washes" => tr("Washes").to_owned(),
        "Front pars" => tr("Front pars").to_owned(),
        "Odd" => tr("Odd").to_owned(),
        "Even" => tr("Even").to_owned(),
        other => other.to_owned(),
    }
}

/// "+ Store": keeps the selection's colour or position as an own pad, named for you
/// ("My colour 3"), so nothing needs typing (D235).
fn store_pad(ui: &mut Ui, engine: &mut Engine, colour: bool, any: bool) {
    let text = if colour {
        tr("+ Store colour")
    } else {
        tr("+ Store position")
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(132.0, 86.0), Sense::click());
    let painter = ui.painter();
    let edge = if any { BRAND } else { LINE };
    painter.rect(
        rect,
        10.0,
        if resp.is_pointer_button_down_on() {
            theme::KEYHI
        } else {
            Color32::TRANSPARENT
        },
        Stroke::new(1.5, edge),
        egui::StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        theme::head(15.0),
        if any { BRAND } else { theme::DIM },
    );
    let resp = resp.on_hover_text(tr(
        "Keeps the colour or position of the selection as your own block",
    ));
    if resp.clicked() {
        if any {
            engine.store_palette(colour);
        } else {
            engine.warn(tr(
                "Pick a group first, then set its colour or position and store it",
            ));
        }
    }
}
