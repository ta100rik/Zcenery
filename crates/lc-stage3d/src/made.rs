//! Pieces made to the size they have in the show: decks, stairs, drapes, tables and the room.
//! Each stands with the middle of its bottom at the origin and looks towards +z.

use glam::Vec3;

use crate::materials::Material;
use crate::shapes::Mesh;

const MILLIMETRES: f64 = 1000.0;
const EDGE: f32 = 0.008;

/// A piece and its width, height and depth in millimetres.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Made {
    piece: Piece,
    size: [u32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Piece {
    Deck,
    Stairs,
    Curtain,
    Pillar,
    LedFront,
    Plate,
    Table,
    Bar,
    Room,
}

/// The constructors take width, height and depth in metres.
impl Made {
    fn new(piece: Piece, size: [f64; 3]) -> Self {
        Self {
            piece,
            size: size.map(|side| (side * MILLIMETRES).round() as u32),
        }
    }

    /// A stage deck with a metal rim and black cloth around it.
    #[must_use]
    pub fn deck(size: [f64; 3]) -> Self {
        Self::new(Piece::Deck, size)
    }

    /// Steps that go up away from the audience.
    #[must_use]
    pub fn stairs(size: [f64; 3]) -> Self {
        Self::new(Piece::Stairs, size)
    }

    #[must_use]
    pub fn curtain(size: [f64; 3]) -> Self {
        Self::new(Piece::Curtain, size)
    }

    #[must_use]
    pub fn pillar(size: [f64; 3]) -> Self {
        Self::new(Piece::Pillar, size)
    }

    /// The lit side of an LED wall.
    #[must_use]
    pub fn led_front(size: [f64; 3]) -> Self {
        Self::new(Piece::LedFront, size)
    }

    /// A flat metal plate, such as the foot of a truss.
    #[must_use]
    pub fn plate(size: [f64; 3]) -> Self {
        Self::new(Piece::Plate, size)
    }

    #[must_use]
    pub fn table(size: [f64; 3]) -> Self {
        Self::new(Piece::Table, size)
    }

    #[must_use]
    pub fn bar(size: [f64; 3]) -> Self {
        Self::new(Piece::Bar, size)
    }

    /// The venue: its floor, walls and roof, seen from inside.
    pub(crate) fn room(size: [f32; 3]) -> Self {
        Self::new(Piece::Room, size.map(f64::from))
    }

    pub(crate) fn mesh(self) -> Mesh {
        let [width, height, depth] = self.size.map(|side| side.max(1) as f32 / 1000.0);
        let size = Vec3::new(width, height, depth);
        match self.piece {
            Piece::Deck => deck(size),
            Piece::Stairs => stairs(size),
            Piece::Curtain => curtain(size),
            Piece::Pillar => pillar(size),
            Piece::LedFront => led_front(size),
            Piece::Plate => plate(size),
            Piece::Table => table(size),
            Piece::Bar => bar(size),
            Piece::Room => room(size),
        }
    }
}

fn deck(size: Vec3) -> Mesh {
    const PLATE: f32 = 0.02;
    const RIM: f32 = 0.1;
    let mut mesh = Mesh::default();
    let rim = RIM.min(size.y - PLATE).max(0.01);
    let below = (size.y - PLATE - rim).max(0.0);
    if below > 0.02 {
        skirt(&mut mesh, size, below);
    }
    let rim_size = Vec3::new(size.x, rim, size.z);
    mesh.block(Vec3::Y * below, rim_size, EDGE, Material::Metal);
    let plate = Vec3::new(size.x - 0.02, PLATE, size.z - 0.02);
    mesh.block(Vec3::Y * (size.y - PLATE), plate, 0.003, Material::Deck);
    mesh
}

/// Pleated cloth on all four sides, just behind the rim.
fn skirt(mesh: &mut Mesh, size: Vec3, height: f32) {
    let mut hung = Mesh::default();
    let inset = Vec3::new(size.x / 2.0 - 0.05, 0.0, size.z / 2.0 - 0.05);
    for (out, half) in [
        (Vec3::Z, inset.x),
        (Vec3::NEG_Z, inset.x),
        (Vec3::X, inset.z),
        (Vec3::NEG_X, inset.z),
    ] {
        let folds = Folds {
            middle: out * inset.dot(out.abs()),
            along: Vec3::Y.cross(out),
            out,
            half_width: half,
            height,
            deep: 0.012,
            apart: 0.16,
        };
        folds.hang(&mut hung, Material::Cloth);
    }
    hung.shade_towards_floor(height);
    mesh.add(&hung, glam::Mat4::IDENTITY);
}

/// Cloth that hangs in folds, from the floor up.
struct Folds {
    middle: Vec3,
    along: Vec3,
    out: Vec3,
    half_width: f32,
    height: f32,
    /// How far a fold comes forward, and how far folds are apart.
    deep: f32,
    apart: f32,
}

impl Folds {
    const STEPS_PER_FOLD: f32 = 8.0;

    fn hang(&self, mesh: &mut Mesh, material: Material) {
        let width = self.half_width * 2.0;
        let steps = (width / self.apart * Self::STEPS_PER_FOLD).ceil().max(1.0) as u16;
        let point = |step: u16| self.point(f32::from(step) / f32::from(steps) * width);
        for step in 0..steps {
            let ((one, one_normal), (next, next_normal)) = (point(step), point(step + 1));
            let up = Vec3::Y * self.height;
            mesh.smooth_face(
                [
                    (one, one_normal),
                    (next, next_normal),
                    (next + up, next_normal),
                    (one + up, one_normal),
                ],
                material,
            );
        }
    }

    /// The cloth's place on the floor and the way it faces, `at` metres from its left end.
    fn point(&self, at: f32) -> (Vec3, Vec3) {
        let turns = std::f32::consts::TAU / self.apart;
        // A slow second wave, so no two folds are the same.
        let (fast, slow) = (at * turns, at * turns * 0.37);
        let forward = self.deep * (fast.sin() + 0.4 * slow.sin());
        let slope = self.deep * turns * (fast.cos() + 0.4 * 0.37 * slow.cos());
        let place = self.middle + self.along * (at - self.half_width) + self.out * forward;
        (place, (self.out - self.along * slope).normalize())
    }
}

fn stairs(size: Vec3) -> Mesh {
    const STEP: f32 = 0.2;
    let mut mesh = Mesh::default();
    let steps = (size.y / STEP).round().max(1.0);
    let (rise, run) = (size.y / steps, size.z / steps);
    for step in 0..steps as u16 {
        let number = f32::from(step);
        let top = rise * (number + 1.0);
        let middle = size.z / 2.0 - run * (number + 0.5);
        let riser = Vec3::new(size.x - 0.06, top - 0.03, run);
        mesh.block(Vec3::Z * middle, riser, 0.004, Material::Dark);
        let tread = Vec3::new(size.x - 0.04, 0.03, run + 0.015);
        mesh.block(
            Vec3::new(0.0, top - 0.03, middle),
            tread,
            0.004,
            Material::Deck,
        );
        let nosing = Vec3::new(size.x - 0.04, 0.034, 0.03);
        let front = Vec3::new(0.0, top - 0.033, middle + run / 2.0);
        mesh.block(front, nosing, 0.006, Material::Metal);
    }
    mesh
}

fn curtain(size: Vec3) -> Mesh {
    const PIPE: f32 = 0.024;
    let mut mesh = Mesh::default();
    let folds = Folds {
        middle: Vec3::ZERO,
        along: Vec3::X,
        out: Vec3::Z,
        half_width: size.x / 2.0,
        height: size.y - PIPE,
        deep: (size.z * 0.35).clamp(0.02, 0.12),
        apart: 0.26,
    };
    folds.hang(&mut mesh, Material::Drape);
    mesh.shade_towards_floor(size.y);
    let end = Vec3::new(size.x / 2.0, size.y - PIPE, 0.0);
    let start = Vec3::new(-end.x, end.y, 0.0);
    mesh.tube(start, end, PIPE, Material::Metal);
    mesh
}

fn pillar(size: Vec3) -> Mesh {
    const FOOT: f32 = 0.12;
    let mut mesh = Mesh::default();
    mesh.block(Vec3::ZERO, size, 0.02, Material::Concrete);
    let foot = Vec3::new(size.x + 0.04, FOOT.min(size.y), size.z + 0.04);
    mesh.block(Vec3::ZERO, foot, 0.01, Material::Dark);
    mesh
}

/// Cabinets of half a metre with thin seams between them.
fn led_front(size: Vec3) -> Mesh {
    const CABINET: f32 = 0.5;
    const SEAM: f32 = 0.004;
    let mut mesh = Mesh::default();
    let columns = (size.x / CABINET).round().max(1.0);
    let rows = (size.y / CABINET).round().max(1.0);
    let cabinet = Vec3::new(size.x / columns, size.y / rows, size.z);
    for column in 0..columns as u16 {
        for row in 0..rows as u16 {
            let foot = Vec3::new(
                (f32::from(column) + 0.5) * cabinet.x - size.x / 2.0,
                f32::from(row) * cabinet.y,
                0.0,
            );
            let lit = cabinet - Vec3::new(SEAM, SEAM, 0.0);
            mesh.block(foot, lit, 0.002, Material::Led);
        }
    }
    mesh
}

fn plate(size: Vec3) -> Mesh {
    let mut mesh = Mesh::default();
    mesh.block(Vec3::ZERO, size, EDGE, Material::Metal);
    mesh
}

fn table(size: Vec3) -> Mesh {
    const TOP: f32 = 0.035;
    const LEG: f32 = 0.018;
    let mut mesh = Mesh::default();
    let under = size.y - TOP;
    let top = Vec3::new(size.x, TOP, size.z);
    mesh.block(Vec3::Y * under, top, 0.01, Material::Counter);
    let (across, deep) = (size.x / 2.0 - 0.12, size.z / 2.0 - 0.08);
    for side in [-across, across] {
        for end in [-deep, deep] {
            let foot = Vec3::new(side, 0.0, end);
            mesh.tube(foot, foot + Vec3::Y * under, LEG, Material::Metal);
        }
        let brace = Vec3::new(side, 0.15, deep);
        mesh.tube(brace, Vec3::new(side, 0.15, -deep), 0.012, Material::Metal);
    }
    let rail = under - 0.03;
    for end in [-deep, deep] {
        let start = Vec3::new(-across, rail, end);
        mesh.tube(start, Vec3::new(across, rail, end), 0.012, Material::Metal);
    }
    mesh
}

/// A bar: a panelled front, a thick top that sticks out, and a foot rail.
fn bar(size: Vec3) -> Mesh {
    const TOP: f32 = 0.05;
    const PANEL: f32 = 0.6;
    let mut mesh = Mesh::default();
    let body = Vec3::new(size.x, size.y - TOP, size.z);
    mesh.block(Vec3::ZERO, body, EDGE, Material::Counter);
    let panels = (size.x / PANEL).round().max(1.0);
    let wide = size.x / panels;
    for panel in 0..panels as u16 {
        let x = (f32::from(panel) + 0.5) * wide - size.x / 2.0;
        let foot = Vec3::new(x, 0.18, size.z / 2.0);
        let board = Vec3::new(wide - 0.09, body.y - 0.28, 0.03);
        mesh.block(foot, board, 0.012, Material::Counter);
    }
    let top = Vec3::new(size.x + 0.1, TOP, size.z + 0.1);
    mesh.block(Vec3::Y * body.y, top, 0.015, Material::Dark);
    let rail = Vec3::new(size.x / 2.0 - 0.05, 0.16, size.z / 2.0 + 0.12);
    let start = Vec3::new(-rail.x, rail.y, rail.z);
    mesh.tube(start, rail, 0.02, Material::Metal);
    mesh
}

fn room(size: Vec3) -> Mesh {
    let mut mesh = Mesh::default();
    let (x, y, z) = (size.x / 2.0, size.y, size.z / 2.0);
    let floor = [(-x, z), (x, z), (x, -z), (-x, -z)].map(|(x, z)| Vec3::new(x, 0.0, z));
    let roof = floor.map(|corner| corner + Vec3::Y * y);
    mesh.face(floor, Material::Floor);
    mesh.face([roof[3], roof[2], roof[1], roof[0]], Material::Wall);
    for side in 0..4 {
        let next = (side + 1) % 4;
        mesh.face(
            [floor[next], floor[side], roof[side], roof[next]],
            Material::Wall,
        );
    }
    mesh
}

#[cfg(test)]
#[path = "../tests/made.rs"]
mod tests;
