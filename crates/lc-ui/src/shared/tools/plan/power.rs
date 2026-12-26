//! Power: the supply the rig needs, every circuit with its load, and the watts per
//! fixture type.

use super::*;

/// The title, and the switch between 230 and 120 volts.
pub(super) fn heading(ui: &mut Ui, engine: &mut Engine, plan: &PowerPlan) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(tr("Power"))
                .font(theme::head(20.0))
                .color(INK),
        );
        ui.add_space(12.0);
        ui.label(dim(tr("Mains")));
        for volts in [230.0, 120.0] {
            let is_picked = (plan.volts - volts).abs() < 1.0;
            if btn(ui, format!("{volts} V"), is_picked, BRAND).clicked() {
                engine.set_volts(volts);
            }
        }
    });
}

/// The whole rig at full, and the supply for it.
pub(super) fn supply_summary(ui: &mut Ui, plan: &PowerPlan) {
    let at_full = trf(
        "Everything at full: {} W, {} A",
        &[&thousands(plan.watts), &format!("{:.1}", plan.amps)],
    );
    ui.label(RichText::new(at_full).font(theme::head(16.0)).color(INK));
    ui.horizontal_wrapped(|ui| {
        ui.label(dim(tr("Supply needed:")));
        let colour = if matches!(plan.supply, Supply::TooMuch) {
            PROG
        } else {
            CUE
        };
        let supply = plan.supply.text(plan.volts);
        ui.label(RichText::new(supply).color(colour).strong());
        if is_three_phase(plan) {
            ui.label(dim(amps_per_phase(plan)));
        }
    });
    ui.label(dim(trf(
        "Amps at a power factor of 0.9, so the plan stays on the safe side. Keep every circuit under {} % of its breaker.",
        &[&format!("{:.0}", SAFE * 100.0)],
    )));
}

fn is_three_phase(plan: &PowerPlan) -> bool {
    matches!(plan.supply, Supply::Three(_))
}

/// "L1 12.0 A · L2 9.5 A · L3 11.2 A"
fn amps_per_phase(plan: &PowerPlan) -> String {
    let phases: Vec<String> = plan
        .phases
        .iter()
        .enumerate()
        .map(|(index, amps)| format!("L{} {amps:.1} A", index + 1))
        .collect();
    phases.join(" · ")
}

/// Every circuit: its fixtures, watts, amps, breaker and how full it is.
pub(super) fn circuits_table(ui: &mut Ui, engine: &mut Engine, plan: &PowerPlan) {
    let three_phase = is_three_phase(plan);
    egui::Grid::new("circuits")
        .striped(true)
        .spacing([16.0, 8.0])
        .show(ui, |ui| {
            let headings = [
                tr("Circuit"),
                tr("Fixtures"),
                tr("Watts"),
                tr("Amps"),
                tr("Breaker"),
                tr("Load"),
            ];
            for heading in headings {
                ui.label(dim(heading));
            }
            if three_phase {
                ui.label(dim(tr("Phase")));
            }
            ui.end_row();
            for circuit in &plan.circuits {
                circuit_cells(ui, engine, circuit);
                if three_phase {
                    ui.label(format!("L{}", circuit.phase + 1));
                }
                ui.end_row();
            }
        });
}

fn circuit_cells(ui: &mut Ui, engine: &mut Engine, circuit: &CircuitLoad) {
    ui.label(RichText::new(&circuit.name).strong());
    let ids: Vec<String> = circuit.fixtures.iter().map(ToString::to_string).collect();
    let ids = ids.join(", ");
    ui.label(dim(&ids)).on_hover_text(&ids);
    ui.label(thousands(circuit.watts));
    ui.label(format!("{:.1}", circuit.amps));
    ui.horizontal(|ui| {
        for amps in [10.0, 16.0, 32.0] {
            let is_picked = (circuit.breaker - amps).abs() < 0.1;
            if btn(ui, format!("{amps} A"), is_picked, BRAND).clicked() {
                engine.set_breaker(&circuit.name, amps);
            }
        }
    });
    ui.horizontal(|ui| {
        let share = circuit.share();
        bar(ui, share, 140.0);
        let percent = format!("{:.0} %", share * 100.0);
        ui.label(RichText::new(percent).color(load_colour(share)));
    });
}

/// Moving the selected fixtures to another circuit, or to a new one.
pub(super) fn move_selection_row(ui: &mut Ui, engine: &mut Engine, plan: &PowerPlan) {
    let selected: Vec<u32> = engine.programmer.selection.to_vec();
    ui.horizontal_wrapped(|ui| {
        if selected.is_empty() {
            ui.label(dim(tr(
                "Select fixtures (on the stage or with a group) to move them to another circuit.",
            )));
            return;
        }
        ui.label(trf("Put the {} selected fixtures on:", &[&selected.len()]));
        for name in circuits_and_a_new_one(plan) {
            if btn(ui, &name, false, BRAND).clicked() {
                for id in &selected {
                    engine.set_circuit(*id, &name);
                }
            }
        }
    });
}

/// The names of the circuits, and the first "Circuit N" that is still free.
fn circuits_and_a_new_one(plan: &PowerPlan) -> Vec<String> {
    let mut names: Vec<String> = plan
        .circuits
        .iter()
        .map(|circuit| circuit.name.clone())
        .collect();
    let mut number = 1;
    while names.contains(&trf("Circuit {}", &[&number])) {
        number += 1;
    }
    names.push(trf("Circuit {}", &[&number]));
    names
}

/// Says which fixture types have typical watts instead of their own data.
pub(super) fn estimated_warning(ui: &mut Ui, plan: &PowerPlan) {
    if plan.estimated.is_empty() {
        return;
    }
    ui.add_space(4.0);
    let warning = trf(
        "Typical watts, not the fixture's own data: {}. Type in the real figure below.",
        &[&plan.estimated.join(", ")],
    );
    ui.label(RichText::new(warning).color(AMBER));
}

/// The watts of every fixture type in the show, to type in the real figure.
pub(super) fn watts_per_type(ui: &mut Ui, engine: &mut Engine) {
    ui.label(
        RichText::new(tr("Watts per fixture type"))
            .font(theme::head(16.0))
            .color(INK),
    );
    egui::Grid::new("watts")
        .spacing([16.0, 6.0])
        .show(ui, |ui| {
            for key in type_keys_in_use(engine) {
                watts_cells(ui, engine, &key);
                ui.end_row();
            }
        });
}

fn type_keys_in_use(engine: &Engine) -> Vec<String> {
    let fixtures = &engine.show.fixtures;
    let mut keys: Vec<String> = fixtures
        .iter()
        .map(|fixture| fixture.kind.clone())
        .collect();
    keys.sort();
    keys.dedup();
    keys
}

fn watts_cells(ui: &mut Ui, engine: &mut Engine, key: &str) {
    let name = engine
        .show
        .fixture_type(key)
        .map_or_else(|| key.to_owned(), |kind| kind.name.clone());
    let (mut watts, is_typical) = engine.type_watts(key);
    let is_typed_in = engine.show.power.watts.contains_key(key);
    ui.label(name);
    let watts_field = egui::DragValue::new(&mut watts)
        .range(0.0..=50_000.0)
        .speed(5.0)
        .suffix(" W");
    if ui.add(watts_field).changed() {
        engine.set_type_watts(key, Some(watts));
    }
    ui.label(dim(if is_typed_in {
        tr("typed in")
    } else if is_typical {
        tr("typical")
    } else {
        tr("from its data")
    }));
    if is_typed_in && ui.button(tr("Back")).clicked() {
        engine.set_type_watts(key, None);
    }
}
