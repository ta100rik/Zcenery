//! Live › Effects (D224): pick a group, a shape, a speed in beats and a size, then Run.
//! The effect goes in the programmer, so Store keeps it in the scene.

use eframe::egui::{RichText, Ui};
use lc_engine::{Engine, tr, trf};
use lc_model::{Attribute, Effect, SHAPES, Shape};
use lc_widgets::theme::{self, FX, PROG, SEL, btn, chip};

/// What the operator picked on the Effects tab; kept while the console runs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pick {
    pub(crate) shape: Shape,
    pub(crate) attr: Attribute,
    pub(crate) beats: f64,
    /// Share of the attribute's full swing, 0.25 to 1.
    pub(crate) size: f64,
}

impl Default for Pick {
    fn default() -> Self {
        Self {
            shape: Shape::Chase,
            attr: Attribute::Dim,
            beats: 1.0,
            size: 1.0,
        }
    }
}

/// What a shape can move, with the full swing in the attribute's units.
const ATTRS: [(Attribute, f64); 3] = [
    (Attribute::Dim, 100.0),
    (Attribute::Hue, 180.0),
    (Attribute::Pan, 90.0),
];

fn attr_name(attr: Attribute) -> &'static str {
    match attr {
        Attribute::Hue => tr("Colour"),
        Attribute::Pan | Attribute::Tilt => tr("Movement"),
        _ => tr("Brightness"),
    }
}

/// The shape's name on screen (the names of `lc_model::SHAPES`, in the language).
fn shape_name(shape: Shape) -> &'static str {
    match shape {
        Shape::Chase => tr("Chase"),
        Shape::Fan => tr("Fan"),
        Shape::Random => tr("Random"),
        _ => tr("Sine wave"),
    }
}

/// Speeds in beats per cycle.
const BEATS: [(f64, &str); 6] = [
    (0.5, "½"),
    (1.0, "1"),
    (2.0, "2"),
    (4.0, "4"),
    (8.0, "8"),
    (16.0, "16"),
];

const SIZES: [f64; 4] = [0.25, 0.5, 0.75, 1.0];

impl Pick {
    /// The effect this pick makes, and its name on screen ("Chase · Brightness · 1 beat").
    #[must_use]
    pub(crate) fn effect(&self) -> (String, Effect) {
        let full = ATTRS
            .iter()
            .find(|(attr, _)| *attr == self.attr)
            .map_or(100.0, |(_, full)| *full);
        let beats = BEATS
            .iter()
            .find(|(beats, _)| (*beats - self.beats).abs() < 1e-9)
            .map_or_else(|| self.beats.to_string(), |(_, label)| (*label).to_owned());
        let speed = if (self.beats - 1.0).abs() < 1e-9 {
            tr("1 beat").to_owned()
        } else {
            trf("{} beats", &[&beats])
        };
        let name = format!(
            "{} · {} · {speed}",
            shape_name(self.shape),
            attr_name(self.attr)
        );
        (
            name,
            Effect::shaped(self.attr, self.shape, self.beats, full * self.size),
        )
    }
}

/// The Effects tab on screen 2 in Live.
pub(crate) fn tab(ui: &mut Ui, engine: &mut Engine, pick: &mut Pick) {
    editor(ui, engine, pick, false);
}

/// The shape editor: the console's Live Effects tab, and Studio's scene editor (page 4,
/// `studio`), where Run is "Add to scene" and Save keeps it.
pub(crate) fn editor(ui: &mut Ui, engine: &mut Engine, pick: &mut Pick, studio: bool) {
    let ids = engine.programmer.selection.clone();
    // Run first, so it stays in reach when the faders take half the screen.
    ui.horizontal(|ui| {
        let (name, effect) = pick.effect();
        let run = if studio {
            format!("+ {}", tr("Add to scene"))
        } else {
            format!("▶ {}", tr("Run"))
        };
        if btn(ui, run, false, PROG).clicked() {
            engine.programmer_effect(&name, &effect, &ids);
        }
        // Studio's scene editor lists the scene's effects, each with its own stop.
        if !studio && btn(ui, tr("Stop all effects"), false, PROG).clicked() {
            engine.all_effects_off();
        }
        ui.label(RichText::new(name).font(theme::head(16.0)).color(FX));
    });
    let mut sel = ids.clone();
    sel.sort_unstable();
    if studio {
        // Studio's editor panel is short: the groups go in a list instead of chips.
        group_list(ui, engine, &sel);
    } else {
        group_chips(ui, engine, &sel);
    }
    ui.horizontal_wrapped(|ui| {
        label(ui, tr("Shape"));
        for (shape, _) in SHAPES {
            if chip(ui, shape_name(shape), pick.shape == shape, FX).clicked() {
                pick.shape = shape;
            }
        }
        ui.add_space(12.0);
        label(ui, tr("Moves"));
        for (attr, _) in ATTRS {
            if chip(ui, attr_name(attr), pick.attr == attr, FX).clicked() {
                pick.attr = attr;
            }
        }
    });
    ui.horizontal_wrapped(|ui| {
        label(ui, tr("Beats"));
        for (beats, text) in BEATS {
            if chip(ui, text, (pick.beats - beats).abs() < 1e-9, FX).clicked() {
                pick.beats = beats;
            }
        }
        ui.add(
            eframe::egui::Label::new(
                RichText::new(trf("at {} BPM", &[&format!("{:.0}", engine.bpm())]))
                    .color(theme::DIM),
            )
            .wrap_mode(eframe::egui::TextWrapMode::Extend),
        );
        if !studio {
            ui.add_space(12.0);
            sizes(ui, pick);
        }
    });
    if studio {
        ui.horizontal_wrapped(|ui| sizes(ui, pick));
    }
    let now = engine.effects_now();
    if !studio && !now.is_empty() {
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            label(ui, tr("Running now"));
            for running in now {
                if chip(
                    ui,
                    format!("■ {} · {}", running.name, running.on),
                    true,
                    PROG,
                )
                .on_hover_text(tr("Stop"))
                .clicked()
                {
                    engine.stop_effect(running.part_index);
                }
            }
            ui.label(RichText::new(tr("Store keeps them in the scene")).color(theme::DIM));
        });
    }
}

/// The groups as chips (the console's touch screen).
fn group_chips(ui: &mut Ui, engine: &mut Engine, sel: &[u32]) {
    ui.horizontal_wrapped(|ui| {
        label(ui, tr("Group"));
        for (index, (name, group)) in engine.show.all_groups().into_iter().enumerate() {
            let mut group = group;
            group.sort_unstable();
            let on = !group.is_empty() && group == *sel;
            if chip(ui, format!("{name} ({})", group.len()), on, SEL).clicked() {
                engine.group(index);
            }
        }
    });
}

/// The groups in a drop-down list (Studio).
fn group_list(ui: &mut Ui, engine: &mut Engine, sel: &[u32]) {
    let groups = engine.show.all_groups();
    let mut picked = None;
    let now = groups
        .iter()
        .find(|(_, group)| {
            let mut group = group.clone();
            group.sort_unstable();
            !group.is_empty() && group == sel
        })
        .map_or_else(
            || tr("Pick a group").to_owned(),
            |(name, group)| format!("{name} ({})", group.len()),
        );
    ui.horizontal(|ui| {
        label(ui, tr("Group"));
        eframe::egui::ComboBox::from_id_salt("shape-group")
            .selected_text(now)
            .width(240.0)
            .show_ui(ui, |ui| {
                for (index, (name, group)) in groups.iter().enumerate() {
                    if ui
                        .selectable_label(false, format!("{name} ({})", group.len()))
                        .clicked()
                    {
                        picked = Some(index);
                    }
                }
            });
    });
    if let Some(index) = picked {
        engine.group(index);
    }
}

/// The size chips.
fn sizes(ui: &mut Ui, pick: &mut Pick) {
    label(ui, tr("Size"));
    for size in SIZES {
        let on = (pick.size - size).abs() < 1e-9;
        if chip(ui, format!("{:.0} %", size * 100.0), on, FX).clicked() {
            pick.size = size;
        }
    }
}

/// A row's name, in a fixed width so the chips line up.
fn label(ui: &mut Ui, text: &str) {
    ui.add_sized(
        [92.0, 28.0],
        eframe::egui::Label::new(RichText::new(text).color(theme::DIM)),
    );
}

#[cfg(test)]
#[path = "../../tests/console/shapes.rs"]
mod tests;
