//! Screen 2 in Scenery mode: the room, the pieces, the fixture library and the patch.

use super::patch_card::{mode_row, real_row, tag_row, tilt_stepper, turn_stepper};
use super::*;

impl App {
    /// Building the stage in three steps (D163): the room, then trusses and scenery, then
    /// the fixtures. What is tapped on the stage shows its card in every step.
    pub(super) fn scenery(&mut self, ui: &mut Ui, engine: &mut Engine) {
        ui.horizontal(|ui| {
            for (step, icon, name, colour) in [
                (SceneryStep::Room, Icon::Room, tr("Room"), SEL),
                (
                    SceneryStep::Pieces,
                    Icon::Truss,
                    tr("Trusses & scenery"),
                    GRP,
                ),
                (SceneryStep::Fixtures, Icon::Lights, tr("Fixtures"), BRAND),
            ] {
                if icons::tab(ui, icon, name, self.scenery_step == step, colour).clicked() {
                    self.scenery_step = step;
                }
            }
            // Every change to the stage can be taken back (D166).
            if icons::button(ui, Icon::Undo, tr("Undo (Ctrl Z)"), false, BRAND).clicked() {
                engine.undo();
            }
        });
        self.stage_warnings(ui, engine);
        ui.add_space(4.0);
        // A name or notes still being typed for a fixture that is no longer alone in the
        // selection: keep them.
        if engine.programmer.selection.len() != 1 || self.stage.piece.is_some() {
            self.save_fixture_text(engine);
            self.fixture_text = None;
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            if let Some(piece) = self
                .stage
                .piece
                .clone()
                .and_then(|id| engine.show.piece(&id).cloned())
            {
                self.piece_card(ui, engine, &piece);
            } else if engine.programmer.selection.len() == 1 {
                self.patch_card(ui, engine, engine.programmer.selection[0]);
            } else if !engine.programmer.selection.is_empty() {
                card(ui, |ui| {
                    ui.heading(format!(
                        "{} fixtures selected",
                        engine.programmer.selection.len()
                    ));
                    let ids = engine.programmer.selection.clone();
                    let tag = engine.show.fixture(ids[0]).and_then(|fixture| fixture.tag);
                    tag_row(ui, engine, &ids, tag);
                    mode_row(ui, engine, &ids);
                    let _ = real_row(ui, engine, &ids);
                    // Turned and tilted show the first one; a tap turns or tilts them all.
                    if let Some(first) = engine.show.fixture(ids[0]).cloned() {
                        turn_stepper(ui, engine, &first);
                        tilt_stepper(ui, engine, &first);
                    }
                    ui.horizontal_wrapped(|ui| {
                        let ids = engine.programmer.selection.clone();
                        if btn(ui, tr("Spread evenly"), false, GRP).clicked() {
                            engine.spread_evenly(&ids);
                        }
                        if btn(ui, tr("Mirror"), false, GRP)
                            .on_hover_text(tr("A copy on the other side of the stage"))
                            .clicked()
                        {
                            let copies = engine.mirror_fixtures(&ids);
                            engine.select(copies);
                        }
                        let tip = lc_engine::trf("Delete {} fixtures", &[&ids.len()]);
                        if lc_widgets::icons::delete_button(ui, &tip, ids.len()).clicked() {
                            engine.delete_fixtures(&ids);
                        }
                    });
                });
            }
            ui.add_space(6.0);
            match self.scenery_step {
                SceneryStep::Room => room_card(ui, engine),
                SceneryStep::Pieces => {
                    ready_stages(ui, engine, &mut self.stage.piece);
                    section(ui, GRP, tr("Scenery"));
                    ui.horizontal_wrapped(|ui| {
                        for kind in PieceKind::ALL {
                            if pic_tile(ui, kind.name(), icons::piece(kind)).clicked() {
                                self.stage.piece = Some(engine.add_piece(kind, 0.0, 1.5));
                            }
                        }
                    });
                }
                SceneryStep::Fixtures => self.fixture_library(ui, engine),
            }
            ui.add_space(8.0);
            if self.scenery_step != SceneryStep::Fixtures {
                let next = if self.scenery_step == SceneryStep::Room {
                    SceneryStep::Pieces
                } else {
                    SceneryStep::Fixtures
                };
                if btn(ui, tr("Next →"), false, BRAND).clicked() {
                    self.scenery_step = next;
                }
            }
        });
    }

    /// What can't be right on the stage (D166), in red; a tap selects what it is about.
    pub(super) fn stage_warnings(&mut self, ui: &mut Ui, engine: &mut Engine) {
        for warning in engine.stage_warnings().into_iter().take(4) {
            let text = RichText::new(&warning.text).color(PROG);
            if ui.add(egui::Button::new(text).frame(false)).clicked() {
                if let Some(id) = warning.fixture {
                    self.stage.piece = None;
                    engine.select(vec![id]);
                } else {
                    self.stage.piece = warning.piece;
                }
            }
        }
    }
}

/// A length in metres: drag it, or tap it and type (D162). True when it changed.
pub(super) fn metres(
    ui: &mut Ui,
    label: &str,
    value: &mut f64,
    range: std::ops::RangeInclusive<f64>,
) -> bool {
    if !label.is_empty() {
        ui.label(dim(label));
    }
    ui.add(
        egui::DragValue::new(value)
            .speed(0.01)
            .range(range)
            .fixed_decimals(2)
            .suffix(" m"),
    )
    .on_hover_text(tr("Tap to type the size in metres"))
    .number_field()
    .changed()
}

/// The three steps of building the stage (D163).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum SceneryStep {
    #[default]
    Room,
    Pieces,
    Fixtures,
}

/// Step 1: the room's width, depth and height in metres, or a ready-made size (D163).
pub(super) fn room_card(ui: &mut Ui, engine: &mut Engine) {
    card(ui, |ui| {
        ui.heading(tr("Room"));
        let room = engine.show.room;
        let mut size = [room.width, room.depth, room.height];
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            for (axis, label) in [tr("Width"), tr("Depth"), tr("Height")]
                .into_iter()
                .enumerate()
            {
                ui.label(dim(label));
                let range = lc_model::Room::MIN[axis]..=lc_model::Room::MAX[axis];
                changed |= metres(ui, "", &mut size[axis], range);
                ui.add_space(8.0);
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (name, preset) in [
                (tr("Small"), [10.0, 6.0, 4.0]),
                (tr("Hall"), [18.0, 10.0, 8.0]),
                (tr("Big"), [30.0, 20.0, 12.0]),
            ] {
                let label = format!("{name} {}×{}×{} m", preset[0], preset[1], preset[2]);
                if btn(ui, label, size == preset, SEL).clicked() {
                    size = preset;
                    changed = true;
                }
            }
        });
        if changed {
            engine.set_room(size[0], size[1], size[2]);
        }
    });
}

/// Ready-made stages to start from (D166): tap one, the room and scenery are replaced
/// (Undo brings them back).
pub(super) fn ready_stages(ui: &mut Ui, engine: &mut Engine, tapped: &mut Option<String>) {
    section(ui, SEL, tr("Ready-made stages"));
    ui.horizontal_wrapped(|ui| {
        for (index, stage) in lc_model::READY_STAGES.iter().enumerate() {
            let room = stage.room;
            let name = lc_engine::ready_stage_name(index);
            if btn(ui, name, false, SEL)
                .on_hover_text(format!(
                    "{} × {} × {} m",
                    room.width, room.depth, room.height
                ))
                .clicked()
            {
                engine.use_ready_stage(index);
                *tapped = None;
            }
        }
    });
}
