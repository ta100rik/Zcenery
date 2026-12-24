//! Screen 2 in Scenery: the card of the selected stage piece (size, place, turn, legs).

use super::scenery::metres;
use lc_model::Piece;

use super::*;

impl App {
    /// The card of the piece tapped on the stage: where it stands and its real size, typed
    /// in metres (D162), turn, copy and delete.
    pub(super) fn piece_card(&mut self, ui: &mut Ui, engine: &mut Engine, piece: &Piece) {
        card(ui, |ui| {
            ui.heading(piece_title(piece));
            place_row(ui, engine, piece);
            for size in sizes_to_set(piece.kind) {
                size_row(ui, engine, piece, size);
            }
            if piece.kind == PieceKind::Truss {
                legs_row(ui, engine, piece);
            }
            turn_row(ui, engine, piece);
            self.piece_buttons(ui, engine, piece);
        });
    }

    /// Rotate, copy (with the fixtures hanging on it), mirror and delete; a copy becomes
    /// the picked piece.
    fn piece_buttons(&mut self, ui: &mut Ui, engine: &mut Engine, piece: &Piece) {
        ui.horizontal(|ui| {
            if btn(ui, tr("Rotate 90°"), false, BRAND).clicked() {
                engine.rotate_piece(&piece.id);
            }
            if icons::button(ui, Icon::Copy, tr("Copy beside it"), false, BRAND).clicked()
                && let Some(copy) = engine.copy_piece_with_fixtures(&piece.id)
            {
                self.stage.piece = Some(copy);
            }
            if btn(ui, tr("Mirror"), false, BRAND)
                .on_hover_text(tr("A copy on the other side of the stage"))
                .clicked()
                && let Some(copy) = engine.mirror_piece(&piece.id)
            {
                self.stage.piece = Some(copy);
            }
            if lc_widgets::icons::delete_button(ui, tr("Delete"), 1).clicked() {
                engine.delete_piece(&piece.id);
                if engine.show.piece(&piece.id).is_none() {
                    self.stage.piece = None;
                }
            }
        });
    }
}

/// One size of a piece that can be set: width, depth or height.
struct SizeToSet {
    /// 0 is the width, 1 the depth, 2 the height.
    axis: usize,
    label: &'static str,
    /// How much one tap on − or + changes it, in metres.
    step: f64,
}

/// The sizes that make sense for a kind of piece, each with its step.
fn sizes_to_set(kind: PieceKind) -> Vec<SizeToSet> {
    let width = |step| SizeToSet {
        axis: 0,
        label: tr("Width"),
        step,
    };
    let depth = |step| SizeToSet {
        axis: 1,
        label: tr("Depth"),
        step,
    };
    let height = |step| SizeToSet {
        axis: 2,
        label: tr("Height"),
        step,
    };
    let length = SizeToSet {
        axis: 0,
        label: tr("Length"),
        step: 0.5,
    };
    match kind {
        PieceKind::Deck => vec![width(0.5), depth(0.5), height(0.1)],
        PieceKind::Truss => vec![length, height(0.25)],
        PieceKind::Wall | PieceKind::Curtain => vec![width(0.5), height(0.25)],
        PieceKind::Stairs => vec![width(0.25), height(0.1)],
        PieceKind::Speaker => vec![height(0.25)],
        PieceKind::Person => vec![],
        PieceKind::Chairs | PieceKind::Bar => vec![width(0.5), depth(0.5)],
        PieceKind::Table => vec![width(0.2), depth(0.2)],
        PieceKind::Desk => vec![width(0.25), depth(0.25)],
        PieceKind::Pillar => vec![width(0.1), height(0.25)],
    }
}

/// Where it stands in the room, in metres.
fn place_row(ui: &mut Ui, engine: &mut Engine, piece: &Piece) {
    ui.horizontal(|ui| {
        let (x_from, x_to, z_from, z_to) = engine.show.room.piece_area(piece.footprint());
        let (mut x, mut z) = (piece.x, piece.z);
        let moved_x = metres(ui, "X", &mut x, x_from..=x_to);
        let moved_z = metres(ui, "Z", &mut z, z_from..=z_to);
        if moved_x || moved_z {
            engine.place_piece(&piece.id, x, z);
        }
    });
}

/// Its real size: − and + in steps, or tap the number and type it (D162).
fn size_row(ui: &mut Ui, engine: &mut Engine, piece: &Piece, size: SizeToSet) {
    let mut metres_now = [piece.width, piece.depth, piece.height][size.axis];
    ui.horizontal(|ui| {
        ui.label(dim(size.label));
        if btn(ui, tr("−"), false, BRAND).clicked() {
            engine.size_piece(&piece.id, size.axis, -size.step);
        }
        if metres(ui, "", &mut metres_now, 0.1..=30.0) {
            engine.set_piece_size(&piece.id, size.axis, metres_now);
        }
        if btn(ui, tr("+"), false, BRAND).clicked() {
            engine.size_piece(&piece.id, size.axis, size.step);
        }
    });
}

/// A truss: legs on or off, and how many fixtures hang on it.
fn legs_row(ui: &mut Ui, engine: &mut Engine, piece: &Piece) {
    ui.horizontal(|ui| {
        ui.label(dim(tr("Legs")));
        let on_or_off = if piece.legs { tr("On") } else { tr("Off") };
        if ui.button(on_or_off).clicked() {
            engine.toggle_legs(&piece.id);
        }
        ui.label(dim(format!(
            "· {} fixtures hanging here",
            engine.on_truss(&piece.id).len()
        )));
    });
}

/// Any way it should face (Zyad, 21 Dec): type the degrees, or drag the ring.
fn turn_row(ui: &mut Ui, engine: &mut Engine, piece: &Piece) {
    ui.horizontal(|ui| {
        ui.label(dim(tr("Turn")));
        let mut degrees = piece.rot;
        let field = egui::DragValue::new(&mut degrees)
            .range(-360.0..=720.0)
            .speed(1.0)
            .suffix("°");
        if ui.add(field).changed() {
            engine.turn_piece(&piece.id, degrees);
        }
    });
}

/// What a piece is called on its card: the operator's own name, else its kind.
fn piece_title(piece: &Piece) -> String {
    if piece.name.is_empty() {
        tr(piece.kind.name()).to_owned()
    } else {
        piece.name.clone()
    }
}
