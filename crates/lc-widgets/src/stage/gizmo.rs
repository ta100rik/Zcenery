//! Handles on the selected fixture, like a 3D editor's (Zyad, 20 Dec): a ring around it to
//! turn it, and arrows to move it: red and blue across the floor, red along its truss, green
//! up a truss leg. Snaps to 15° (hold Shift for any angle).

use super::*;

/// Which handle a drag holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Handle {
    Ring,
    Arrow(Axis),
}

/// Which way an arrow moves the fixture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Axis {
    /// Across the floor, left and right.
    X,
    /// Across the floor, to the back and the front.
    Z,
    /// Along its truss.
    Along,
    /// Up and down a truss leg.
    Up,
}

/// The ring's size and the arrows' length, in metres.
const RING: f64 = 0.55;
const ARROW: f64 = 0.85;
const SNAP: f64 = 15.0;

/// The handles of the one selected fixture, on screen.
pub(super) struct Gizmo {
    pub(super) id: u32,
    pub(super) pos: V3,
    ring: Vec<Pos2>,
    arrows: Vec<(Axis, Pos2, Pos2)>,
}

fn colour(handle: Handle) -> Color32 {
    match handle {
        Handle::Ring => Color32::from_rgb(0xD4, 0xE1, 0x57),
        Handle::Arrow(Axis::X | Axis::Along) => Color32::from_rgb(0xEF, 0x44, 0x44),
        Handle::Arrow(Axis::Z) => Color32::from_rgb(0x3B, 0x82, 0xF6),
        Handle::Arrow(Axis::Up) => Color32::from_rgb(0x4A, 0xDE, 0x80),
    }
}

/// How far `at` is from the line from `from` to `to`, in points.
fn off_line(at: Pos2, from: Pos2, to: Pos2) -> f32 {
    let line = to - from;
    let share = ((at - from).dot(line) / line.length_sq().max(1e-3)).clamp(0.0, 1.0);
    (from + line * share).distance(at)
}

/// The angle of a point around the fixture, seen from above: degrees clockwise from the
/// audience, like a fixture's `rot`.
pub(super) fn angle_around(cam: &Cam, at: Pos2, pos: V3) -> Option<f64> {
    let (x, z) = cam.plane(at, 1, pos[1])?;
    Some((x - pos[0]).atan2(z - pos[2]).to_degrees())
}

/// A turn to the nearest 15°, or any angle with Shift.
pub(super) fn snap(degrees: f64, free: bool) -> f64 {
    if free {
        degrees
    } else {
        (degrees / SNAP).round() * SNAP
    }
}

impl Gizmo {
    /// The handles when exactly one fixture is selected and in view.
    pub(super) fn of(cam: &Cam, engine: &Engine) -> Option<Self> {
        let [id] = engine.programmer.selection[..] else {
            return None;
        };
        let fixture = engine.show.fixture(id)?;
        let pos = engine.show.position(fixture);
        let centre = cam.project(pos)?.0;
        let ring: Vec<Pos2> = (0..=48)
            .filter_map(|n| {
                let angle = f64::from(n) / 48.0 * std::f64::consts::TAU;
                cam.project(add(pos, [angle.sin() * RING, 0.0, angle.cos() * RING]))
                    .map(|(screen, _)| screen)
            })
            .collect();
        let ways: Vec<(Axis, V3)> = match (&fixture.truss, fixture.side.is_under()) {
            (None, _) => vec![(Axis::X, [1.0, 0.0, 0.0]), (Axis::Z, [0.0, 0.0, 1.0])],
            (Some(truss), true) => {
                let axis = engine
                    .show
                    .piece(truss)
                    .map_or([1.0, 0.0], lc_model::Piece::axis);
                vec![(Axis::Along, [axis[0], 0.0, axis[1]])]
            }
            (Some(_), false) => vec![(Axis::Up, [0.0, 1.0, 0.0])],
        };
        let arrows = ways
            .into_iter()
            .filter_map(|(axis, way)| {
                let tip = cam.project(add(pos, mul(way, ARROW)))?.0;
                Some((axis, centre, tip))
            })
            .collect();
        Some(Self {
            id,
            pos,
            ring,
            arrows,
        })
    }

    /// The handle under `at`: an arrow first, then the ring.
    pub(super) fn hit(&self, at: Pos2) -> Option<Handle> {
        if let Some((axis, _, _)) = self
            .arrows
            .iter()
            .find(|(_, from, to)| off_line(at, *from, *to) < 9.0 && from.distance(at) > 6.0)
        {
            return Some(Handle::Arrow(*axis));
        }
        self.ring
            .windows(2)
            .any(|pair| off_line(at, pair[0], pair[1]) < 7.0)
            .then_some(Handle::Ring)
    }

    /// How many metres along an arrow a drag of `delta` on screen is.
    pub(super) fn metres(&self, axis: Axis, delta: Vec2) -> f64 {
        self.arrows
            .iter()
            .find(|(one, _, _)| *one == axis)
            .map_or(0.0, |(_, from, to)| {
                let line = *to - *from;
                f64::from(delta.dot(line) / line.length_sq().max(1.0)) * ARROW
            })
    }

    pub(super) fn draw(&self, painter: &egui::Painter, hot: Option<Handle>) {
        let width = |handle: Handle| if hot == Some(handle) { 3.5 } else { 2.0 };
        painter.add(egui::Shape::line(
            self.ring.clone(),
            Stroke::new(width(Handle::Ring), colour(Handle::Ring)),
        ));
        for (axis, from, to) in &self.arrows {
            let handle = Handle::Arrow(*axis);
            let paint = colour(handle);
            painter.line_segment([*from, *to], Stroke::new(width(handle), paint));
            // The arrow's tip: a triangle pointing on.
            let way = (*to - *from).normalized();
            let side = Vec2::new(-way.y, way.x);
            let size = if hot == Some(handle) { 11.0 } else { 9.0 };
            painter.add(egui::Shape::convex_polygon(
                vec![
                    *to + way * size,
                    *to + side * size * 0.55,
                    *to - side * size * 0.55,
                ],
                paint,
                Stroke::NONE,
            ));
        }
    }
}

/// A handle of the selected scenery piece (Zyad, 21 Dec): the ring turns it any way, a
/// dot on a side pulls that side out or in (the other side stays), the dot on top sets
/// its height.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PieceHandle {
    Ring,
    /// Its width (0) or depth (1), from the side on the + (true) or the - side.
    Side(usize, bool),
    Top,
}

/// The handles of the selected piece, on screen.
pub(super) struct PieceGizmo {
    pub(super) id: String,
    /// Its middle on what it stands on: the ring turns around it.
    pub(super) pos: V3,
    ring: Vec<Pos2>,
    /// Each dot, and where a metre further out along its way lands on screen.
    dots: Vec<(PieceHandle, Pos2, Pos2)>,
}

fn piece_colour(handle: PieceHandle) -> Color32 {
    match handle {
        PieceHandle::Ring => colour(Handle::Ring),
        PieceHandle::Side(0, _) => colour(Handle::Arrow(Axis::X)),
        PieceHandle::Side(..) => colour(Handle::Arrow(Axis::Z)),
        PieceHandle::Top => colour(Handle::Arrow(Axis::Up)),
    }
}

impl PieceGizmo {
    pub(super) fn of(cam: &Cam, engine: &Engine, id: Option<&str>) -> Option<Self> {
        let piece = engine.show.piece(id?)?;
        let base = engine.show.base(piece);
        let pos = [piece.x, base, piece.z];
        let radius = piece.width.max(piece.depth) / 2.0 + 0.4;
        let ring: Vec<Pos2> = (0..=64)
            .filter_map(|n| {
                let angle = f64::from(n) / 64.0 * std::f64::consts::TAU;
                cam.project(add(pos, [angle.sin() * radius, 0.03, angle.cos() * radius]))
                    .map(|(screen, _)| screen)
            })
            .collect();
        let (u, v) = piece.frame();
        let (u, v) = ([u[0], 0.0, u[1]], [v[0], 0.0, v[1]]);
        let middle = add(pos, [0.0, piece.height / 2.0, 0.0]);
        let mut ways: Vec<(PieceHandle, V3, V3)> = vec![
            (
                PieceHandle::Side(0, true),
                add(middle, mul(u, piece.width / 2.0)),
                u,
            ),
            (
                PieceHandle::Side(0, false),
                add(middle, mul(u, -piece.width / 2.0)),
                mul(u, -1.0),
            ),
        ];
        // A truss is a bar: only its length, no depth.
        if piece.kind != lc_model::PieceKind::Truss {
            ways.push((
                PieceHandle::Side(1, true),
                add(middle, mul(v, piece.depth / 2.0)),
                v,
            ));
            ways.push((
                PieceHandle::Side(1, false),
                add(middle, mul(v, -piece.depth / 2.0)),
                mul(v, -1.0),
            ));
        }
        // Every piece shows its height dot, a truss too, so it is plain that it can be
        // dragged up and down (Zyad, 24 Dec: that wasn't clear).
        ways.push((
            PieceHandle::Top,
            add(pos, [0.0, piece.height, 0.0]),
            [0.0, 1.0, 0.0],
        ));
        let dots = ways
            .into_iter()
            .filter_map(|(handle, at, way)| {
                let dot = cam.project(at)?.0;
                let further = cam.project(add(at, way))?.0;
                Some((handle, dot, further))
            })
            .collect();
        Some(Self {
            id: piece.id.clone(),
            pos,
            ring,
            dots,
        })
    }

    /// The handle under `at`: a dot first, then the ring.
    pub(super) fn hit(&self, at: Pos2) -> Option<PieceHandle> {
        if let Some((handle, _, _)) = self
            .dots
            .iter()
            .filter(|(_, dot, _)| dot.distance(at) < 12.0)
            .min_by(|a, b| a.1.distance(at).total_cmp(&b.1.distance(at)))
        {
            return Some(*handle);
        }
        self.ring
            .windows(2)
            .any(|pair| off_line(at, pair[0], pair[1]) < 7.0)
            .then_some(PieceHandle::Ring)
    }

    /// How many metres out a drag of `delta` on screen pulls this dot.
    pub(super) fn metres(&self, handle: PieceHandle, delta: Vec2) -> f64 {
        self.dots
            .iter()
            .find(|(one, _, _)| *one == handle)
            .map_or(0.0, |(_, dot, further)| {
                let line = *further - *dot;
                f64::from(delta.dot(line) / line.length_sq().max(1.0))
            })
    }

    pub(super) fn draw(&self, painter: &egui::Painter, hot: Option<PieceHandle>) {
        let hot_one = |handle: PieceHandle| hot == Some(handle);
        painter.add(egui::Shape::line(
            self.ring.clone(),
            Stroke::new(
                if hot_one(PieceHandle::Ring) { 3.5 } else { 2.0 },
                piece_colour(PieceHandle::Ring),
            ),
        ));
        for (handle, dot, _) in &self.dots {
            let size = if hot_one(*handle) { 8.0 } else { 6.0 };
            painter.circle(
                *dot,
                size,
                piece_colour(*handle),
                Stroke::new(1.5, Color32::from_black_alpha(200)),
            );
        }
    }
}

#[cfg(test)]
#[path = "../../tests/stage/gizmo.rs"]
mod tests;
