//! DMX: how full each universe is, and what is wrong in it.

use super::*;

pub(super) fn universes(ui: &mut Ui, engine: &Engine) {
    ui.label(RichText::new(tr("DMX")).font(theme::head(20.0)).color(INK));
    egui::Grid::new("universes")
        .striped(true)
        .spacing([16.0, 8.0])
        .show(ui, |ui| {
            let headings = [
                tr("Universe"),
                tr("Fixtures"),
                tr("Channels"),
                tr("Last address"),
                tr("Check"),
            ];
            for heading in headings {
                ui.label(dim(heading));
            }
            ui.end_row();
            for universe in engine.dmx_plan() {
                universe_cells(ui, &universe);
                ui.end_row();
            }
        });
    ui.label(dim(tr(
        "One DMX line carries 32 fixtures; past that, put a splitter in the line.",
    )));
}

fn universe_cells(ui: &mut Ui, universe: &UniverseUse) {
    ui.label(RichText::new(universe.universe.to_string()).strong());
    ui.label(universe.fixtures.to_string());
    ui.horizontal(|ui| {
        let share = f64::from(universe.used) / 512.0;
        bar(ui, share, 140.0);
        ui.label(format!("{} / 512", universe.used));
    });
    ui.label(universe.highest.to_string());
    let problems = problems_in(universe);
    if problems.is_empty() {
        ui.label(RichText::new(tr("OK")).color(CUE));
    } else {
        ui.label(RichText::new(problems.join(" · ")).color(PROG));
    }
}

/// Fixtures that share channels, that run past channel 512, or too many on one line.
fn problems_in(universe: &UniverseUse) -> Vec<String> {
    let mut problems = Vec::new();
    for (one, other) in &universe.overlaps {
        problems.push(trf("{} and {} share channels", &[one, other]));
    }
    if !universe.beyond.is_empty() {
        let ids: Vec<String> = universe.beyond.iter().map(ToString::to_string).collect();
        problems.push(trf("past channel 512: {}", &[&ids.join(", ")]));
    }
    if universe.fixtures > DEVICES_PER_LINE {
        problems.push(trf(
            "{} fixtures: more than 32 on one line needs a DMX splitter",
            &[&universe.fixtures],
        ));
    }
    problems
}
