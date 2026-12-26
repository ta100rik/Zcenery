//! The scenery pieces as realistic models.

use lc_model::Piece;
use lc_stage3d::{Frame, Made, Mat4, Model, Shape, Thing, Vec3};

use super::{as_light, dark, point};
use crate::stage::{BRAND, Engine, PieceKind, Stage};

/// From the top of a truss to the middle of its bar, and to the top of its legs.
const TRUSS_MIDDLE: f64 = 0.15;
const TRUSS_BELOW: f64 = 0.33;

/// The light of an LED wall that shows nothing in particular: a dim blue.
const LED_WALL: Vec3 = Vec3::new(0.004, 0.022, 0.036);

pub(super) fn add(frame: &mut Frame, stage: &Stage, engine: &Engine) {
    let mut performers = [Model::Singer, Model::Guitarist, Model::Bassist]
        .into_iter()
        .cycle();
    for piece in &engine.show.scenery {
        let set = Set {
            piece,
            place: standing(piece, engine.show.base(piece)),
            outline: outline(stage, piece),
        };
        match piece.kind {
            PieceKind::Truss => set.truss(frame),
            PieceKind::Chairs => set.chairs(frame),
            PieceKind::Speaker => set.speaker(frame),
            PieceKind::Wall => set.led_wall(frame),
            PieceKind::Desk => set.desk(frame),
            PieceKind::Person => {
                let performer = performers.next().unwrap_or(Model::Singer);
                set.performer(frame, performer);
            }
            PieceKind::Deck => set.made(frame, Made::deck),
            PieceKind::Stairs => set.made(frame, Made::stairs),
            PieceKind::Curtain => set.made(frame, Made::curtain),
            PieceKind::Pillar => set.made(frame, Made::pillar),
            PieceKind::Table => set.made(frame, Made::table),
            PieceKind::Bar => set.made(frame, Made::bar),
        }
    }
}

/// The selected piece in the brand colour, the one under the pointer fainter.
fn outline(stage: &Stage, piece: &Piece) -> Option<Vec3> {
    let is = |id: &Option<String>| id.as_deref() == Some(piece.id.as_str());
    if is(&stage.piece) {
        Some(as_light(BRAND))
    } else if is(&stage.hot) {
        Some(as_light(BRAND) * 0.3)
    } else {
        None
    }
}

/// From a piece's own directions (across, up, to its front) to the room.
fn standing(piece: &Piece, base: f64) -> Mat4 {
    let ([ux, uz], [vx, vz]) = piece.frame();
    Mat4::from_cols(
        point([ux, 0.0, uz]).extend(0.0),
        Vec3::Y.extend(0.0),
        point([vx, 0.0, vz]).extend(0.0),
        point([piece.x, base, piece.z]).extend(1.0),
    )
}

fn moved(x: f64, y: f64, z: f64) -> Mat4 {
    Mat4::from_translation(point([x, y, z]))
}

fn resized(x: f64, y: f64, z: f64) -> Mat4 {
    Mat4::from_scale(point([x, y, z]))
}

/// A piece and where its parts go.
struct Set<'a> {
    piece: &'a Piece,
    place: Mat4,
    outline: Option<Vec3>,
}

impl Set<'_> {
    fn put(&self, frame: &mut Frame, shape: Shape, place: Mat4) {
        frame
            .things
            .push(dark(shape, self.place * place, self.outline));
    }

    fn model(&self, frame: &mut Frame, model: Model, place: Mat4) {
        self.put(frame, Shape::Model(model), place);
    }

    /// The whole piece as one shape made to its size.
    fn made(&self, frame: &mut Frame, make: impl Fn([f64; 3]) -> Made) {
        let piece = self.piece;
        let shape = make([piece.width, piece.height, piece.depth]);
        self.put(frame, Shape::Made(shape), Mat4::IDENTITY);
    }

    fn truss(&self, frame: &mut Frame) {
        const FOOT: f64 = 0.04;
        let piece = self.piece;
        let bar = moved(0.0, piece.height - TRUSS_MIDDLE, 0.0);
        self.truss_run(frame, bar, piece.width);
        if !piece.legs {
            return;
        }
        let upright = Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2);
        let tall = (piece.height - TRUSS_BELOW - FOOT).max(0.1);
        for side in [-1.0, 1.0] {
            let x = side * (piece.width / 2.0 - TRUSS_MIDDLE);
            let leg = moved(x, FOOT + tall / 2.0, 0.0) * upright;
            self.truss_run(frame, leg, tall);
            let plate = Made::plate([0.6, FOOT, 0.6]);
            self.put(frame, Shape::Made(plate), moved(x, 0.0, 0.0));
        }
    }

    /// Truss segments of about a metre, end to end, `length` metres along x around `middle`.
    fn truss_run(&self, frame: &mut Frame, middle: Mat4, length: f64) {
        let segments = length.round().max(1.0);
        let one = length / segments;
        for segment in 0..segments as u32 {
            let x = (f64::from(segment) + 0.5) * one - length / 2.0;
            let place = middle * moved(x, 0.0, 0.0) * resized(one, 1.0, 1.0);
            self.model(frame, Model::Truss, place);
        }
    }

    /// Rows of seats, 0.55 m apart, a row every 0.9 m (D147).
    fn chairs(&self, frame: &mut Frame) {
        const TALL: f64 = 0.9;
        let piece = self.piece;
        let seats = (piece.width / 0.55).floor().max(1.0);
        let rows = (piece.depth / 0.9).floor().max(1.0);
        for row in 0..rows as u32 {
            for seat in 0..seats as u32 {
                let x = (f64::from(seat) + 0.5) * piece.width / seats - piece.width / 2.0;
                let z = (f64::from(row) + 0.5) * piece.depth / rows - piece.depth / 2.0;
                let place = moved(x, 0.0, z) * resized(1.0, piece.height / TALL, 1.0);
                self.model(frame, Model::Chair, place);
            }
        }
    }

    /// A stack on the ground; a tall one is a truss tower with a line array.
    fn speaker(&self, frame: &mut Frame) {
        const STACK: [f64; 3] = [1.1, 2.0, 0.8];
        const TALLEST_STACK: f64 = 3.5;
        let piece = self.piece;
        let [wide, tall, deep] = STACK;
        let (across, along) = (piece.width / wide, piece.depth / deep);
        if piece.height <= TALLEST_STACK {
            let size = resized(across, piece.height / tall, along);
            self.model(frame, Model::Speaker, size);
            return;
        }
        let even = across.min(along);
        let front = piece.depth * 0.1;
        self.model(
            frame,
            Model::Speaker,
            moved(0.0, 0.0, front) * resized(even, even, even),
        );
        let upright = Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2);
        let tower = moved(0.0, piece.height / 2.0, -piece.depth / 2.0 + 0.18);
        self.truss_run(frame, tower * upright, piece.height);
        // The array's rigging is 0.75 m high above its first speaker.
        let top = piece.height - 0.8 * even;
        let array = moved(0.0, top, front + 0.2) * resized(even, even, even);
        self.model(frame, Model::LineArray, array);
    }

    fn led_wall(&self, frame: &mut Frame) {
        let piece = self.piece;
        let half = piece.depth / 2.0;
        let front = Made::led_front([piece.width, piece.height, half]);
        frame.things.push(Thing {
            shape: Shape::Made(front),
            place: self.place * moved(0.0, 0.0, half / 2.0),
            glow: LED_WALL,
            outline: self.outline,
        });
        let (columns, rows) = (piece.width.round().max(1.0), piece.height.round().max(1.0));
        let (wide, tall) = (piece.width / columns, piece.height / rows);
        for column in 0..columns as u32 {
            for row in 0..rows as u32 {
                let x = (f64::from(column) + 0.5) * wide - piece.width / 2.0;
                let y = (f64::from(row) + 0.5) * tall;
                let place = moved(x, y, -half * 0.3) * resized(wide, tall, 1.0);
                self.model(frame, Model::WallBack, place);
            }
        }
    }

    /// The crew's desk: they stand on the audience's side and look at the stage.
    fn desk(&self, frame: &mut Frame) {
        const GEAR_WIDTH: f64 = 1.5;
        self.made(frame, Made::table);
        let size = (self.piece.width / GEAR_WIDTH).min(1.0);
        let towards_stage = Mat4::from_rotation_y(std::f32::consts::PI);
        let top = moved(0.0, self.piece.height, 0.0);
        self.model(
            frame,
            Model::DeskGear,
            top * towards_stage * resized(size, size, size),
        );
    }

    fn performer(&self, frame: &mut Frame, performer: Model) {
        const TALL: f64 = 1.7;
        let size = self.piece.height / TALL;
        let body = resized(size, size, size);
        self.model(frame, performer, body);
        if let Some((instrument, held)) = instrument(performer) {
            self.model(frame, instrument, body * held);
        }
    }
}

/// What a performer holds, and where.
fn instrument(performer: Model) -> Option<(Model, Mat4)> {
    let held = |instrument, at: [f64; 3], lean: [f32; 3]| {
        let [forward, around, aside] = lean.map(f32::to_radians);
        let turn = Mat4::from_rotation_y(around)
            * Mat4::from_rotation_x(forward)
            * Mat4::from_rotation_z(aside);
        Some((instrument, Mat4::from_translation(point(at)) * turn))
    };
    match performer {
        Model::Singer => held(Model::Microphone, [-0.02, 1.4, 0.2], [-60.0, 0.0, 0.0]),
        Model::Guitarist => held(Model::Guitar, [-0.05, 1.0, 0.2], [0.0, 0.0, -60.0]),
        Model::Bassist => held(Model::Bass, [-0.05, 1.0, 0.2], [0.0, 0.0, -60.0]),
        _ => None,
    }
}
