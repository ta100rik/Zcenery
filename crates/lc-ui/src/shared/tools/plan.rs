//! The Power & DMX tab (D183): every circuit and phase with the rig at full, the supply it
//! needs, the watts of each fixture type, and how full each DMX universe is.

use eframe::egui::{self, Color32, RichText, Ui, Vec2};
use lc_engine::{
    CircuitLoad, DEVICES_PER_LINE, Engine, PowerPlan, SAFE, Supply, UniverseUse, tr, trf,
};

use crate::App;
use lc_widgets::theme::{self, AMBER, BRAND, CUE, INK, KEY, PROG, btn, dim};

/// Green below the safe line, amber up to the limit, red past it.
fn load_colour(share: f64) -> Color32 {
    if share > 1.0 {
        PROG
    } else if share > SAFE {
        AMBER
    } else {
        CUE
    }
}

/// A bar of how full something is, with the safe line on it.
fn bar(ui: &mut Ui, share: f64, width: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 14.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 3.0, KEY);
    let filled = rect.width() * share.clamp(0.0, 1.0) as f32;
    let mut full = rect;
    full.set_width(filled);
    ui.painter().rect_filled(full, 3.0, load_colour(share));
    let line = rect.left() + rect.width() * SAFE as f32;
    ui.painter().line_segment(
        [
            egui::pos2(line, rect.top()),
            egui::pos2(line, rect.bottom()),
        ],
        egui::Stroke::new(1.0, INK),
    );
}

/// Whole numbers with a thin space every three digits: 12 345.
fn thousands(value: f64) -> String {
    let whole = value.round() as i64;
    let text = whole.abs().to_string();
    let mut out = String::new();
    for (index, digit) in text.chars().enumerate() {
        if index > 0 && (text.len() - index).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(digit);
    }
    if whole < 0 { format!("-{out}") } else { out }
}

impl App {
    pub(crate) fn plan(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let plan = engine.power_plan();
        egui::ScrollArea::vertical().show(ui, |ui| {
            power::heading(ui, engine, &plan);
            power::supply_summary(ui, &plan);
            ui.add_space(10.0);
            power::circuits_table(ui, engine, &plan);
            ui.add_space(6.0);
            power::move_selection_row(ui, engine, &plan);
            power::estimated_warning(ui, &plan);
            ui.add_space(10.0);
            power::watts_per_type(ui, engine);
            ui.add_space(14.0);
            dmx::universes(ui, engine);
        });
    }
}

mod dmx;
mod power;

#[cfg(test)]
#[path = "../../../tests/shared/tools/plan.rs"]
mod tests;
