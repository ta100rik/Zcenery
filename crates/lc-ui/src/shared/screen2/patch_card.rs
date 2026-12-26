//! Screen 2 in Scenery: the card of the selected fixtures: patch, type, colour tag, notes.

use lc_model::Fixture;

use super::*;

impl App {
    pub(super) fn patch_card(&mut self, ui: &mut Ui, engine: &mut Engine, id: u32) {
        let Some(fixture) = engine.show.fixture(id).cloned() else {
            return;
        };
        card(ui, |ui| {
            heading(ui, engine, &fixture);
            mode_row(ui, engine, &with_the_selection(engine, id));
            if real_row(ui, engine, &with_the_selection(engine, id)) {
                // The name field shows the new name the swap gave.
                self.fixture_text = None;
            }
            self.personality(ui, engine, &fixture);
            turn_stepper(ui, engine, &fixture);
            tilt_stepper(ui, engine, &fixture);
            if fixture.truss.is_some() {
                place_on_truss_stepper(ui, engine, &fixture);
                hang_side_row(ui, engine, &fixture);
            }
            address_steppers(ui, engine, &fixture);
            buttons(ui, engine, id);
        });
    }
}

/// This fixture, or every selected fixture when it is one of them.
fn with_the_selection(engine: &Engine, id: u32) -> Vec<u32> {
    let selection = &engine.programmer.selection;
    if selection.contains(&id) {
        selection.clone()
    } else {
        vec![id]
    }
}

/// Its colour tag and name, then its type, channels and what it hangs or stands on.
fn heading(ui: &mut Ui, engine: &Engine, fixture: &Fixture) {
    let type_name = engine
        .show
        .fixture_type(&fixture.kind)
        .map(|fixture_type| fixture_type.name.clone())
        .unwrap_or_default();
    ui.horizontal(|ui| {
        if let Some([r, g, b]) = fixture.tag {
            ui.label(RichText::new("●").color(egui::Color32::from_rgb(r, g, b)));
        }
        ui.heading(&fixture.name);
        ui.label(dim(format!(
            "{type_name}, {} ch · on {}",
            engine.show.footprint(fixture),
            lc_widgets::stage::on_what(engine, fixture)
        )));
    });
}

/// The DMX mode of a real fixture with more than one (Zyad, 24 Dec), for every fixture in
/// `ids` of the same type as the first. Shown only when there is a choice.
pub(super) fn mode_row(ui: &mut Ui, engine: &mut Engine, ids: &[u32]) {
    let Some(kind) = ids
        .first()
        .and_then(|id| engine.show.fixture(*id))
        .map(|fixture| fixture.kind.clone())
    else {
        return;
    };
    let Some(kind_type) = engine.show.fixture_type(&kind) else {
        return;
    };
    if kind_type.modes.len() < 2 {
        return;
    }
    let same: Vec<u32> = ids
        .iter()
        .copied()
        .filter(|id| engine.show.fixture(*id).is_some_and(|f| f.kind == kind))
        .collect();
    let now = kind_type.mode.clone().unwrap_or_default();
    let mut picked = None;
    ui.horizontal(|ui| {
        ui.label(dim(tr("DMX mode")));
        egui::ComboBox::from_id_salt(("dmx-mode", &kind))
            .selected_text(mode_text(&now, kind_type.footprint()))
            .show_ui(ui, |ui| {
                for mode in &kind_type.modes {
                    let text = mode_text(&mode.0, mode.1);
                    if ui.selectable_label(mode.0 == now, text).clicked() && mode.0 != now {
                        picked = Some(mode.0.clone());
                    }
                }
            });
    });
    if let Some(mode) = picked {
        engine.set_mode(&same, &mode);
    }
}

/// A generic fixture can become a real one of the same kind (Zyad, 24 Dec), with every
/// fixture in `ids` of the same type as the first. Shown only for a generic type that a
/// real fixture of the library looks like. Says whether they became real.
pub(super) fn real_row(ui: &mut Ui, engine: &mut Engine, ids: &[u32]) -> bool {
    let Some(kind) = ids
        .first()
        .and_then(|id| engine.show.fixture(*id))
        .map(|fixture| fixture.kind.clone())
    else {
        return false;
    };
    let Some(kind_type) = engine.show.fixture_type(&kind) else {
        return false;
    };
    let look = kind_type.look_key(&kind).to_owned();
    let alike: Vec<lc_model::Starter> = lc_model::starters()
        .into_iter()
        .filter(|starter| starter.fixture.look == look)
        .collect();
    if kind_type.ofl || alike.is_empty() {
        return false;
    }
    let same: Vec<u32> = ids
        .iter()
        .copied()
        .filter(|id| engine.show.fixture(*id).is_some_and(|f| f.kind == kind))
        .collect();
    let mut picked = None;
    ui.horizontal(|ui| {
        ui.label(dim(tr("Real fixture")));
        egui::ComboBox::from_id_salt(("make-real", &kind))
            .selected_text(tr("Generic: pick the real one…"))
            .show_ui(ui, |ui| {
                for starter in &alike {
                    let real = starter.fixture;
                    if ui
                        .selectable_label(false, format!("{} {}", real.brand, real.model))
                        .clicked()
                    {
                        picked = Some(*starter);
                    }
                }
            });
    });
    let Some(starter) = picked else {
        return false;
    };
    engine.make_real(&same, starter.fixture, starter.mode);
    true
}

/// "14ch (14 ch)" reads double: a mode's name, and its channels only when the name
/// doesn't say them.
fn mode_text(name: &str, channels: u16) -> String {
    let count = channels.to_string();
    if name.contains(&count) {
        name.to_owned()
    } else {
        format!("{name} ({channels} ch)")
    }
}

/// Which way it is turned (Zyad, 20 Dec): 15° a tap, every selected fixture with it.
pub(super) fn turn_stepper(ui: &mut Ui, engine: &mut Engine, fixture: &Fixture) {
    let taps = theme::stepper(ui, tr("Turned"), &format!("{:.0}°", fixture.rot));
    if taps != 0 {
        let ids = with_the_selection(engine, fixture.id);
        engine.turn_fixtures(&ids, f64::from(taps) * 15.0);
    }
}

/// How far a light without motors is tilted by hand (Zyad, 24 Dec: in Scenery, not by
/// DMX): 5° a tap, every selected fixture with it. A moving head is aimed in scenes.
pub(super) fn tilt_stepper(ui: &mut Ui, engine: &mut Engine, fixture: &Fixture) {
    let is_fixed = engine
        .show
        .fixture_type(&fixture.kind)
        .is_some_and(|kind_type| !kind_type.pan_tilt && !kind_type.haze);
    if !is_fixed {
        return;
    }
    let tilt = engine.show.fixed_tilt(fixture);
    let taps = theme::stepper(ui, tr("Tilted"), &format!("{tilt:.0}°"));
    if taps != 0 {
        let ids = with_the_selection(engine, fixture.id);
        engine.tilt_fixtures(&ids, f64::from(taps) * 5.0);
    }
}

/// A quarter of a metre a tap: along the truss, or up and down its leg.
fn place_on_truss_stepper(ui: &mut Ui, engine: &mut Engine, fixture: &Fixture) {
    if fixture.side.is_under() {
        let along = format!("{:.2} m", fixture.along_truss);
        let taps = theme::stepper(ui, tr("Along the truss"), &along);
        if taps != 0 {
            engine.slide_fixture(fixture.id, f64::from(taps) * 0.25);
        }
    } else {
        let height = format!("{:.2} m", fixture.y);
        let taps = theme::stepper(ui, tr("Height on the leg"), &height);
        if taps != 0 {
            engine.raise_fixture(fixture.id, f64::from(taps) * 0.25);
        }
    }
}

/// Under, on a side or on top; for every selected fixture when this one is selected.
fn hang_side_row(ui: &mut Ui, engine: &mut Engine, fixture: &Fixture) {
    let ids = with_the_selection(engine, fixture.id);
    ui.horizontal_wrapped(|ui| {
        ui.label(dim(if ids.len() > 1 {
            format!("Hangs ({} selected)", ids.len())
        } else {
            tr("Hangs").to_owned()
        }));
        for side in lc_model::TrussSide::ALL {
            if btn(ui, side.name(), fixture.side == side, GRP).clicked() {
                engine.set_side(&ids, side);
            }
        }
    });
}

/// Universe and DMX address, one a tap, with a warning when it overlaps another fixture.
fn address_steppers(ui: &mut Ui, engine: &mut Engine, fixture: &Fixture) {
    let id = fixture.id;
    let channels = engine.show.footprint(fixture);
    let taps = theme::stepper(ui, tr("Universe"), &fixture.universe.to_string());
    if taps != 0 {
        let universe = u16::try_from(i32::from(fixture.universe) + taps).unwrap_or(1);
        engine.patch(id, universe, fixture.addr);
    }
    let range = if channels > 1 {
        format!("{}–{}", fixture.addr, fixture.addr + channels - 1)
    } else {
        fixture.addr.to_string()
    };
    let taps = theme::stepper(ui, tr("DMX address"), &range);
    if taps != 0 {
        let addr = u16::try_from(i32::from(fixture.addr) + taps).unwrap_or(1);
        engine.patch(id, fixture.universe, addr);
    }
    let overlapped = engine
        .show
        .clash(Some(id), fixture.universe, fixture.addr, channels);
    if let Some(other) = overlapped {
        let warning = format!(
            "Overlaps {} ({}.{})",
            other.name, other.universe, other.addr
        );
        ui.label(RichText::new(warning).color(PROG));
    }
}

/// Next free address, a mirrored copy, delete.
fn buttons(ui: &mut Ui, engine: &mut Engine, id: u32) {
    ui.horizontal(|ui| {
        if btn(ui, tr("Next free address"), false, BRAND).clicked() {
            engine.patch_next_free(id);
        }
        if btn(ui, tr("Mirror"), false, GRP)
            .on_hover_text(tr("A copy on the other side of the stage"))
            .clicked()
        {
            let copies = engine.mirror_fixtures(&[id]);
            engine.select(copies);
        }
        if lc_widgets::icons::delete_button(ui, tr("Delete"), 1).clicked() {
            engine.delete_fixtures(&[id]);
        }
    });
}

/// The colours a fixture can be given: easy to tell apart on a dark screen.
const TAGS: [[u8; 3]; 8] = [
    [239, 68, 68],
    [249, 145, 22],
    [234, 210, 30],
    [34, 197, 94],
    [34, 211, 238],
    [59, 130, 246],
    [168, 85, 247],
    [236, 72, 153],
];

/// Colour swatches for these fixtures, and “None”.
pub(super) fn tag_row(ui: &mut Ui, engine: &mut Engine, ids: &[u32], now: Option<[u8; 3]>) {
    let ink = ui.visuals().strong_text_color();
    ui.horizontal_wrapped(|ui| {
        ui.label(dim(tr("Colour")));
        for tag in TAGS {
            let [r, g, b] = tag;
            let on = now == Some(tag);
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::click());
            let painter = ui.painter();
            painter.circle_filled(rect.center(), 10.0, egui::Color32::from_rgb(r, g, b));
            if on {
                painter.circle_stroke(rect.center(), 13.0, egui::Stroke::new(2.0, ink));
            }
            if response.clicked() {
                engine.tag_fixtures(ids, Some(tag));
            }
        }
        if now.is_some() && ui.small_button(tr("None")).clicked() {
            engine.tag_fixtures(ids, None);
        }
    });
}

impl App {
    /// A fixture's own name, colour and notes (Zyad, 21 Dec: fixture personalities): set in
    /// Studio, shown on Zcenery Live. Name and notes are kept as typed and saved when the
    /// field is left, or when another fixture is picked.
    fn personality(&mut self, ui: &mut Ui, engine: &mut Engine, fixture: &Fixture) {
        let id = fixture.id;
        if self
            .fixture_text
            .as_ref()
            .is_none_or(|(at, _, _)| *at != id)
        {
            self.save_fixture_text(engine);
            self.fixture_text = Some((id, fixture.name.clone(), fixture.notes.clone()));
        }
        let ids = with_the_selection(engine, id);
        let Some((_, name, notes)) = self.fixture_text.as_mut() else {
            return;
        };
        let mut done = false;
        ui.horizontal(|ui| {
            ui.label(dim(tr("Name")));
            let field = ui.add(
                egui::TextEdit::singleline(name)
                    .char_limit(40)
                    .desired_width(220.0),
            );
            done |= field.lost_focus();
        });
        tag_row(ui, engine, &ids, fixture.tag);
        ui.label(dim(tr("Notes")));
        let field = ui.add(
            egui::TextEdit::multiline(notes)
                .char_limit(lc_model::MAX_NOTES)
                .desired_rows(2)
                .desired_width(f32::INFINITY)
                .hint_text(tr(
                    "What to watch for, who owns it, where the spare lamp is…",
                )),
        );
        done |= field.lost_focus();
        if done {
            self.save_fixture_text(engine);
        }
    }

    /// Saves the typed name and notes, where they changed.
    pub(crate) fn save_fixture_text(&mut self, engine: &mut Engine) {
        let Some((id, name, notes)) = self.fixture_text.clone() else {
            return;
        };
        let Some(fixture) = engine.show.fixture(id).cloned() else {
            self.fixture_text = None;
            return;
        };
        if name.trim() != fixture.name && !name.trim().is_empty() {
            engine.rename_fixture(id, &name);
        }
        engine.set_fixture_notes(id, &notes);
    }
}
