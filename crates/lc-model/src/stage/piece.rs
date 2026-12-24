//! Scenery pieces: trusses, risers, walls and the rest, and what stands on what.

use serde::{Deserialize, Serialize};

use crate::Show;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PieceKind {
    Deck,
    Truss,
    Wall,
    Stairs,
    Speaker,
    Person,
    /// The venue around the stage (D147): drapes, the audience's seats, the bar and so on.
    Curtain,
    Chairs,
    Bar,
    Table,
    Desk,
    Pillar,
}

impl PieceKind {
    pub const ALL: [Self; 12] = [
        Self::Deck,
        Self::Truss,
        Self::Wall,
        Self::Stairs,
        Self::Speaker,
        Self::Person,
        Self::Curtain,
        Self::Chairs,
        Self::Bar,
        Self::Table,
        Self::Desk,
        Self::Pillar,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Deck => "Stage deck",
            Self::Truss => "Truss",
            Self::Wall => "LED wall",
            Self::Stairs => "Stairs",
            Self::Speaker => "Speaker stack",
            Self::Person => "Performer",
            Self::Curtain => "Curtain",
            Self::Chairs => "Chairs",
            Self::Bar => "Bar",
            Self::Table => "Table",
            Self::Desk => "FOH desk",
            Self::Pillar => "Pillar",
        }
    }

    /// Default width, depth, height in metres.
    #[must_use]
    pub const fn size(self) -> [f64; 3] {
        match self {
            Self::Deck => [4.0, 2.0, 0.5],
            Self::Truss => [6.0, 0.3, 5.0],
            Self::Wall => [6.0, 0.2, 3.5],
            Self::Stairs => [1.5, 1.2, 0.6],
            Self::Speaker => [0.8, 0.8, 2.0],
            Self::Person => [0.6, 0.6, 1.7],
            Self::Curtain => [6.0, 0.15, 5.0],
            Self::Chairs => [6.0, 4.0, 0.9],
            Self::Bar => [4.0, 0.8, 1.1],
            Self::Table => [1.6, 0.8, 0.75],
            Self::Desk => [2.5, 1.2, 1.1],
            Self::Pillar => [0.5, 0.5, 4.0],
        }
    }
}

/// A piece of scenery. x/z is its centre on the floor in metres; rot is any angle in degrees
/// (was 0, 90, 180 or 270 before 21 Dec 2026; Zyad: every piece faces any way). It stands on
/// the floor, or on a stage deck under it ([`Show::base`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Piece {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: PieceKind,
    pub x: f64,
    pub z: f64,
    #[serde(default)]
    pub rot: f64,
    #[serde(rename = "w")]
    pub width: f64,
    #[serde(rename = "d")]
    pub depth: f64,
    #[serde(rename = "h")]
    pub height: f64,
    #[serde(default, with = "crate::fixture_types::flag")]
    pub legs: bool,
    /// The operator's own name for it ("Front truss"); empty = its kind and number.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Parts a newer Zcenery wrote that this one doesn't know: kept as they are, so
    /// saving here doesn't lose them.
    #[serde(flatten)]
    pub extra: crate::Extra,
}

impl Piece {
    /// Direction along the piece (a truss's length) on the floor, the same for a turn and
    /// that turn plus 180° (so fixtures stay where they were on a truss turned 0/90/180/270).
    #[must_use]
    pub fn axis(&self) -> [f64; 2] {
        let turn = self.rot.rem_euclid(180.0);
        if turn.abs() < 1e-9 {
            [1.0, 0.0]
        } else if (turn - 90.0).abs() < 1e-9 {
            [0.0, 1.0]
        } else {
            let (sin, cos) = turn.to_radians().sin_cos();
            [cos, sin]
        }
    }

    /// Its own directions on the floor: along its width, and along its depth (the way a row
    /// of chairs faces away from: their backs are on the + side). Turn 0: x and z.
    #[must_use]
    pub fn frame(&self) -> ([f64; 2], [f64; 2]) {
        let (sin, cos) = self.rot.to_radians().sin_cos();
        let round = |v: f64| if v.abs() < 1e-12 { 0.0 } else { v };
        ([round(cos), round(sin)], [round(-sin), round(cos)])
    }

    /// Width and depth on the floor after rotation: the box around it, square to the room.
    #[must_use]
    pub fn footprint(&self) -> [f64; 2] {
        let ([ux, uz], _) = self.frame();
        [
            self.width * ux.abs() + self.depth * uz.abs(),
            self.width * uz.abs() + self.depth * ux.abs(),
        ]
    }

    /// Whether a point on the floor is under it (turned with it).
    #[must_use]
    pub fn contains(&self, x: f64, z: f64) -> bool {
        let (u, v) = self.frame();
        let (dx, dz) = (x - self.x, z - self.z);
        let along = dx * u[0] + dz * u[1];
        let across = dx * v[0] + dz * v[1];
        along.abs() <= self.width / 2.0 + 1e-9 && across.abs() <= self.depth / 2.0 + 1e-9
    }
}

impl Show {
    #[must_use]
    pub fn piece(&self, id: &str) -> Option<&Piece> {
        self.scenery.iter().find(|piece| piece.id == id)
    }

    /// Adds a scenery piece with the default size; returns its id.
    pub fn add_piece(&mut self, kind: PieceKind, x: f64, z: f64) -> String {
        let n = self
            .scenery
            .iter()
            .filter_map(|piece| piece.id.strip_prefix('p')?.parse::<u32>().ok())
            .max()
            .unwrap_or(0)
            + 1;
        let [w, depth, height] = kind.size();
        let id = format!("p{n}");
        self.scenery.push(Piece {
            extra: Default::default(),
            id: id.clone(),
            kind,
            x,
            z,
            rot: 0.0,
            width: w,
            depth,
            height,
            legs: kind == PieceKind::Truss,
            name: String::new(),
        });
        id
    }

    /// Height of the floor (a deck or stairs) at a point.
    #[must_use]
    pub fn ground_at(&self, x: f64, z: f64) -> f64 {
        self.ground_under(x, z, None, 3)
    }

    /// The floor at a point for `me` (left out): the highest deck or stairs top there, each
    /// on its own floor. A deck only stands on a bigger deck, so two never stand on each other.
    fn ground_under(&self, x: f64, z: f64, me: Option<&Piece>, depth: u8) -> f64 {
        if depth == 0 {
            return 0.0;
        }
        self.scenery
            .iter()
            .filter(|piece| matches!(piece.kind, PieceKind::Deck | PieceKind::Stairs))
            .filter(|piece| me.is_none_or(|me| me.id != piece.id))
            .filter(|piece| {
                me.is_none_or(|me| {
                    me.kind != PieceKind::Deck || piece.width * piece.depth > me.width * me.depth
                })
            })
            .filter(|piece| piece.contains(x, z))
            .map(|piece| self.ground_under(piece.x, piece.z, Some(piece), depth - 1) + piece.height)
            .fold(0.0, f64::max)
    }

    /// Where a piece stands: on the floor (0), or on top of the stage deck under its middle
    /// (Zyad, 21 Dec: a chair on the stage). Trusses and the venue's walls stay on the floor.
    #[must_use]
    pub fn base(&self, piece: &Piece) -> f64 {
        match piece.kind {
            PieceKind::Truss | PieceKind::Curtain | PieceKind::Pillar => 0.0,
            _ => self.ground_under(piece.x, piece.z, Some(piece), 3),
        }
    }
}
