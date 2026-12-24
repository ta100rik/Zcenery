//! The Outputs tab: where each DMX universe goes and what it sends.

use lc_io::{Outputs, Status};

use super::*;

impl App {
    pub(super) fn outputs(&mut self, ui: &mut Ui, engine: &Engine) {
        let statuses = lc_io::lock(&self.io).status.clone();
        let outputs = &self.settings.outputs;
        outputs_table(ui, outputs, &statuses);
        if outputs.usb.is_empty() && !outputs.artnet && !outputs.sacn {
            ui.label(RichText::new(tr("No outputs: open Settings › DMX to find a USB interface, or turn on Art-Net or sACN.")).color(PROG));
        }
        ui.add_space(8.0);
        self.universe_picker(ui, engine);
        let (values, labels) = engine.dmx(self.out_u);
        egui::ScrollArea::vertical().show(ui, |ui| dmx_values(ui, &values, &labels));
    }

    /// Which universe's DMX values show below.
    fn universe_picker(&mut self, ui: &mut Ui, engine: &Engine) {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(tr("DMX values")).strong());
            let mut universes = engine.show.universes();
            if universes.is_empty() {
                universes.push(1);
            }
            for universe in universes {
                let name = format!("Universe {universe}");
                if btn(ui, name, self.out_u == universe, SKY).clicked() {
                    self.out_u = universe;
                }
            }
        });
    }
}

/// One row per USB interface and per network protocol that is on, each with its status.
fn outputs_table(ui: &mut Ui, outputs: &Outputs, statuses: &[Status]) {
    egui::Grid::new("outs")
        .striped(true)
        .min_col_width((ui.available_width() - 60.0) / 4.0)
        .spacing([18.0, 8.0])
        .show(ui, |ui| {
            let headings = [
                tr("Universe"),
                tr("Sends to"),
                tr("Connection"),
                tr("Status"),
            ];
            for heading in headings {
                ui.label(dim(heading));
            }
            ui.end_row();
            for usb in &outputs.usb {
                ui.label(usb.universe.to_string());
                ui.label(usb.kind.name());
                ui.label(mono(&usb.port, 13.0));
                status_cell(ui, statuses, &format!("DMX {}", usb.universe));
                ui.end_row();
            }
            for (is_on, name) in [(outputs.artnet, "Art-Net"), (outputs.sacn, "sACN")] {
                if !is_on {
                    continue;
                }
                ui.label(tr("all"));
                ui.label(name);
                ui.label(tr("Network"));
                status_cell(ui, statuses, name);
                ui.end_row();
            }
        });
}

/// Green while the output sends, its problem in red, or "starting" before it reports.
fn status_cell(ui: &mut Ui, statuses: &[Status], output_name: &str) {
    match statuses.iter().find(|status| status.name == output_name) {
        Some(status) if status.ok => ui.label(RichText::new(tr("● 40 frames/s")).color(CUE)),
        Some(status) => ui.label(RichText::new(&status.note).color(PROG)),
        None => ui.label(dim(tr("starting"))),
    };
}

/// Every channel in use as a small tile: its number and what it does, its value, and a bar.
fn dmx_values(ui: &mut Ui, values: &[u8; 512], labels: &[&str]) {
    let tile = Vec2::new(68.0, 44.0);
    let gap = 4.0;
    let columns = (((ui.available_width() + gap) / (tile.x + gap)) as usize).max(1);
    let rows = labels.len().div_ceil(columns);
    let size = Vec2::new(ui.available_width(), (tile.y + gap) * rows as f32);
    let (area, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    for (channel, label) in labels.iter().enumerate() {
        let column = (channel % columns) as f32;
        let row = (channel / columns) as f32;
        let corner = area.min + Vec2::new(column * (tile.x + gap), row * (tile.y + gap));
        let rect = egui::Rect::from_min_size(corner, tile);
        paint_channel(
            ui,
            rect,
            &format!("{} {label}", channel + 1),
            values[channel],
        );
    }
}

fn paint_channel(ui: &Ui, rect: egui::Rect, title: &str, value: u8) {
    let painter = ui.painter();
    painter.rect_filled(rect, 5.0, theme::PANEL2);
    painter.text(
        rect.min + Vec2::new(5.0, 4.0),
        egui::Align2::LEFT_TOP,
        title,
        egui::FontId::proportional(11.0),
        DIM,
    );
    painter.text(
        rect.min + Vec2::new(5.0, 20.0),
        egui::Align2::LEFT_TOP,
        value.to_string(),
        egui::FontId::monospace(14.0),
        theme::INK,
    );
    let level = rect.width() * f32::from(value) / 255.0;
    let bar = egui::Rect::from_min_size(
        egui::pos2(rect.left(), rect.bottom() - 3.0),
        Vec2::new(level, 3.0),
    );
    painter.rect_filled(bar, 1.0, BRAND);
}
