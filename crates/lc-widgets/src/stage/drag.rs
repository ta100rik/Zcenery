//! Dragging on the 3D stage: what a drag takes, moving it, the selection box, and the
//! handles that turn, move and size a fixture or a piece.

use super::input::ground_hit;
use super::*;

/// A press on the stage in one view.
struct Press<'a> {
    cam: &'a Cam,
    engine: &'a Engine,
    view: View,
    at: Pos2,
}

impl Press<'_> {
    /// The plane a thing at `point` moves in: level in 3D and from above, upright from the
    /// front (it moves across) or the side (it moves to the back or the front).
    fn plane(&self, point: V3) -> (usize, f64) {
        match self.view {
            View::Front => (2, point[2]),
            View::Side => (0, point[0]),
            _ => (1, point[1]),
        }
    }

    /// The selected fixture's handle under the press: a ring to turn it, arrows to move it.
    fn fixture_handle(&self) -> Option<Grab> {
        let gizmo = gizmo::Gizmo::of(self.cam, self.engine)?;
        let handle = gizmo.hit(self.at)?;
        let fixture = self.engine.show.fixture(gizmo.id)?;
        let start = match handle {
            gizmo::Handle::Ring => [fixture.rot, 0.0],
            gizmo::Handle::Arrow(gizmo::Axis::X | gizmo::Axis::Z) => [fixture.x, fixture.z],
            gizmo::Handle::Arrow(gizmo::Axis::Along) => [fixture.along_truss, 0.0],
            gizmo::Handle::Arrow(gizmo::Axis::Up) => [fixture.y, 0.0],
        };
        Some(Grab::Handle {
            id: gizmo.id,
            handle,
            start,
            from: gizmo::angle_around(self.cam, self.at, gizmo.pos).unwrap_or(0.0),
            total: 0.0,
        })
    }

    /// The selected piece's handle under the press: its ring turns it, its dots size it.
    fn piece_handle(&self, selected_piece: Option<&str>) -> Option<Grab> {
        let gizmo = gizmo::PieceGizmo::of(self.cam, self.engine, selected_piece)?;
        let handle = gizmo.hit(self.at)?;
        let piece = self.engine.show.piece(&gizmo.id)?;
        Some(Grab::PieceHandle {
            id: gizmo.id.clone(),
            handle,
            start: [
                piece.width,
                piece.depth,
                piece.height,
                piece.rot,
                piece.x,
                piece.z,
            ],
            from: gizmo::angle_around(self.cam, self.at, gizmo.pos).unwrap_or(0.0),
            total: 0.0,
        })
    }

    /// Takes a fixture by the point under the press, in the plane it moves in.
    fn fixture(&self, id: u32) -> Option<Grab> {
        let fixture = self.engine.show.fixture(id)?;
        let position = self.engine.show.position(fixture);
        let (axis, at) = self.plane(position);
        let (x, z) = self.cam.plane(self.at, axis, at)?;
        let carried = Carried {
            axis,
            at,
            dx: position[0] - x,
            dz: position[2] - z,
        };
        Some(Grab::Fixture { id, carried })
    }

    /// Takes a piece by the point under the press. From the front or the side a truss is
    /// also lifted by the drag.
    fn piece(&self, piece: &lc_model::Piece) -> Option<Grab> {
        let (axis, at) = self.plane([piece.x, 0.0, piece.z]);
        let truss_height = (piece.kind == PieceKind::Truss && axis != 1).then_some(piece.height);
        let point = self.piece_point((axis, at), &piece.id)?;
        let carried = Carried {
            axis,
            at,
            dx: piece.x - point[0],
            dz: piece.z - point[2],
        };
        Some(Grab::Piece {
            id: piece.id.clone(),
            carried,
            lift: truss_height.map(|height| height - point[1]),
        })
    }

    /// Where the pointer is for a piece that moves in the plane `axis` = `at`. Level: where
    /// it meets the floor or a deck's top (a chair on the stage follows the pointer on the
    /// stage).
    fn piece_point(&self, (axis, at): (usize, f64), piece_id: &str) -> Option<V3> {
        if axis == 1 {
            ground_hit(self.cam, self.engine, self.at, Some(piece_id)).map(|(x, z)| [x, 0.0, z])
        } else {
            self.cam.hit(self.at, axis, at)
        }
    }
}

/// Where the finger went down, not where the drag was noticed a few pixels on.
pub(super) fn press_point(ui: &Ui, resp: &Response) -> Pos2 {
    ui.input(|input| input.pointer.press_origin())
        .or_else(|| resp.interact_pointer_pos())
        .or(resp.hover_pos())
        .unwrap_or_default()
}

/// Metres on the 25 cm grid.
fn on_grid(metres: f64) -> f64 {
    (metres / 0.25).round() * 0.25
}

/// A dragged fixture's place for the tag next to the finger.
fn fixture_place(fixture: &Fixture) -> String {
    match &fixture.truss {
        Some(truss) => format!("{truss} · {:+.2} m", fixture.along_truss),
        None => format!("{:.2}, {:.2} m", fixture.x, fixture.z),
    }
}

/// A dragged piece's place for the tag next to the finger, with its height while it is lifted.
fn piece_place(piece: &lc_model::Piece, is_lifted: bool) -> String {
    if is_lifted {
        format!("{:.2}, {:.2} m · ↑ {:.2} m", piece.x, piece.z, piece.height)
    } else {
        format!("{:.2}, {:.2} m", piece.x, piece.z)
    }
}

impl Stage {
    /// A drag begins: decides what it takes (a handle, a fixture, a piece, a selection box or
    /// the view). True when a handle took it and nothing else should happen this frame.
    pub(super) fn drag_start(
        &mut self,
        ui: &Ui,
        resp: &Response,
        cam: &Cam,
        engine: &mut Engine,
        scenery: bool,
        view: View,
    ) -> bool {
        let press = Press {
            cam,
            engine,
            view,
            at: press_point(ui, resp),
        };
        let is_main_button = ui.input(|input| input.pointer.primary_down());
        // The selected fixture's handles come first, then the selected piece's.
        if scenery
            && is_main_button
            && let Some(handle) = press
                .fixture_handle()
                .or_else(|| press.piece_handle(self.piece.as_deref()))
        {
            self.grab = Some(handle);
            return true;
        }
        // Only the main button moves things; the right or middle one always turns the view.
        let can_move = scenery && is_main_button && self.tool == Tool::Move;
        let taken = if can_move {
            self.take_what_is_under(&press)
        } else {
            None
        };
        let nothing_taken = if self.boxes && is_main_button {
            Grab::Box(press.at, press.at)
        } else {
            Grab::Orbit
        };
        self.grab = Some(taken.unwrap_or(nothing_taken));
        false
    }

    /// The fixture under the press, else the piece, which is then also the selected piece.
    fn take_what_is_under(&mut self, press: &Press) -> Option<Grab> {
        if let Some(id) = Self::pick_fixture(press.cam, press.engine, press.at) {
            return press.fixture(id);
        }
        let index = Self::pick_piece(press.cam, press.engine, press.at)?;
        let piece = press.engine.show.scenery.get(index)?;
        self.piece = Some(piece.id.clone());
        press.piece(piece)
    }

    /// While dragging: moves what was taken, with its place shown next to the finger.
    pub(super) fn drag(
        &mut self,
        ui: &Ui,
        resp: &Response,
        cam: &Cam,
        engine: &mut Engine,
        view: View,
    ) {
        let delta = resp.drag_delta();
        let pos = resp.interact_pointer_pos();
        match self.grab.clone() {
            Some(Grab::Handle {
                id,
                handle,
                start,
                from,
                total,
            }) => self.drag_handle(
                ui,
                cam,
                engine,
                (id, handle, start, from, total),
                delta,
                pos,
            ),
            Some(Grab::PieceHandle {
                id,
                handle,
                start,
                from,
                total,
            }) => self.drag_piece_handle(
                ui,
                cam,
                engine,
                (id, handle, start, from, total),
                delta,
                pos,
            ),
            Some(Grab::Fixture { id, carried }) => {
                let Some(at) = pos else {
                    return;
                };
                if let Some((x, z)) = cam.plane(at, carried.axis, carried.at) {
                    engine.move_fixture(id, x + carried.dx, z + carried.dz);
                    engine.select(vec![id]);
                }
                if let Some(fixture) = engine.show.fixture(id) {
                    tag(ui, at, &fixture_place(fixture));
                }
            }
            Some(Grab::Piece { id, carried, lift }) => {
                let Some(at) = pos else {
                    return;
                };
                let press = Press {
                    cam,
                    engine,
                    view,
                    at,
                };
                if let Some(point) = press.piece_point((carried.axis, carried.at), &id) {
                    let height = lift.map(|lift| point[1] + lift);
                    self.carry_piece(engine, &id, carried.place(point), height);
                }
                if let Some(piece) = engine.show.piece(&id) {
                    tag(ui, at, &piece_place(piece, lift.is_some()));
                }
            }
            Some(Grab::Box(start, _)) => {
                let now = resp.interact_pointer_pos().unwrap_or(start);
                self.grab = Some(Grab::Box(start, now));
            }
            _ if view != View::Persp => {}
            _ => {
                self.yaw -= f64::from(delta.x) * 0.008;
                self.pitch = (self.pitch + f64::from(delta.y) * 0.006).clamp(0.05, 1.45);
            }
        }
    }

    /// Puts a dragged piece on the 25 cm grid, then onto a nearby piece's edge (D163), and
    /// lifts a truss to `height` when it is dragged up.
    fn carry_piece(
        &mut self,
        engine: &mut Engine,
        id: &str,
        (x, z): (f64, f64),
        height: Option<f64>,
    ) {
        let (x, z, guides) = engine.edge_snap(id, on_grid(x), on_grid(z));
        engine.place_piece(id, x, z);
        self.guides = guides;
        if let Some(height) = height {
            let roof = engine.show.room.height;
            engine.set_piece_size(id, 2, on_grid(height).clamp(0.5, roof));
        }
    }

    /// Draws the selection box, and when the drag ends selects what is inside it.
    pub(super) fn drag_end(&mut self, ui: &Ui, resp: &Response, cam: &Cam, engine: &mut Engine) {
        if let Some(Grab::Box(start, end)) = self.grab {
            let bounds = Rect::from_two_pos(start, end);
            ui.painter()
                .rect_filled(bounds, 2.0, theme::SEL.gamma_multiply(0.12));
            ui.painter().rect_stroke(
                bounds,
                2.0,
                Stroke::new(1.5, theme::SEL),
                egui::StrokeKind::Middle,
            );
        }
        if resp.drag_stopped() {
            if let Some(Grab::Box(start, end)) = self.grab {
                // Every fixture inside the box; with Shift added to what was selected.
                let bounds = Rect::from_two_pos(start, end);
                let mut ids: Vec<u32> = engine
                    .show
                    .fixtures
                    .iter()
                    .filter(|fixture| {
                        cam.project(engine.show.position(fixture))
                            .is_some_and(|(screen, _)| bounds.contains(screen))
                    })
                    .map(|fixture| fixture.id)
                    .collect();
                if ui.input(|i| i.modifiers.shift) {
                    let mut all = engine.programmer.selection.clone();
                    all.extend(
                        ids.into_iter()
                            .filter(|id| !engine.programmer.selection.contains(id)),
                    );
                    ids = all;
                }
                if !ids.is_empty() || bounds.width() > 8.0 {
                    engine.select(ids);
                }
            }
            self.grab = None;
            self.guides.clear();
        }
    }

    /// A drag on one of the selected piece's handles (Zyad, 21 Dec): the ring turns it any
    /// way (15° steps, Shift for any angle), a side's dot pulls that side while the other
    /// stays, the top dot sets its height (5 cm steps, Shift for any size).
    fn drag_piece_handle(
        &mut self,
        ui: &Ui,
        cam: &Cam,
        engine: &mut Engine,
        (id, handle, start, from, total): (String, gizmo::PieceHandle, [f64; 6], f64, f64),
        delta: Vec2,
        pos: Option<Pos2>,
    ) {
        let Some(gizmo) = gizmo::PieceGizmo::of(cam, engine, Some(&id)) else {
            return;
        };
        let free = ui.input(|i| i.modifiers.shift);
        let [width, depth, height, rot, x, z] = start;
        let (mut from, mut total) = (from, total);
        let label = match handle {
            gizmo::PieceHandle::Ring => {
                let Some(now) = pos.and_then(|at| gizmo::angle_around(cam, at, gizmo.pos)) else {
                    return;
                };
                // Past ±180° the angle jumps; the smallest step between the two is the turn.
                total += (now - from + 540.0).rem_euclid(360.0) - 180.0;
                from = now;
                // The ring's angle runs the other way round from a piece's turn.
                let want = gizmo::snap(rot - total, free).rem_euclid(360.0);
                engine.turn_piece(&id, want);
                format!("{want:.0}°")
            }
            gizmo::PieceHandle::Side(what, plus) => {
                total += gizmo.metres(handle, delta);
                let step = |metres: f64| {
                    if free {
                        metres
                    } else {
                        (metres / 0.05).round() * 0.05
                    }
                };
                let was = if what == 0 { width } else { depth };
                let size = step(was + total).max(0.2);
                let grown = size - was;
                // The other side stays: the middle moves half the way out.
                let piece = engine.show.piece(&id).cloned();
                if let Some(piece) = piece {
                    let (u, v) = piece.frame();
                    let way = if what == 0 { u } else { v };
                    let sign = if plus { 0.5 } else { -0.5 };
                    engine.set_piece_size(&id, what, size);
                    engine.place_piece(&id, x + way[0] * grown * sign, z + way[1] * grown * sign);
                }
                format!("{size:.2} m")
            }
            gizmo::PieceHandle::Top => {
                total += gizmo.metres(handle, delta);
                let roof = engine.show.room.height;
                let size = if free {
                    height + total
                } else {
                    ((height + total) / 0.05).round() * 0.05
                }
                .clamp(0.1, roof);
                engine.set_piece_size(&id, 2, size);
                format!("↑ {size:.2} m")
            }
        };
        self.grab = Some(Grab::PieceHandle {
            id,
            handle,
            start,
            from,
            total,
        });
        if let Some(at) = pos {
            tag(ui, at, &label);
        }
    }

    /// A drag on one of the selected fixture's handles: the ring turns it, an arrow moves it.
    /// Small steps add up from where the drag began, so snapping never eats them.
    fn drag_handle(
        &mut self,
        ui: &Ui,
        cam: &Cam,
        engine: &mut Engine,
        (id, handle, start, from, total): (u32, gizmo::Handle, [f64; 2], f64, f64),
        delta: Vec2,
        pos: Option<Pos2>,
    ) {
        let Some(gizmo) = gizmo::Gizmo::of(cam, engine).filter(|gizmo| gizmo.id == id) else {
            return;
        };
        let free = ui.input(|i| i.modifiers.shift);
        let Some(fixture) = engine.show.fixture(id).cloned() else {
            return;
        };
        let label = match handle {
            gizmo::Handle::Ring => {
                let Some(now) = pos.and_then(|at| gizmo::angle_around(cam, at, gizmo.pos)) else {
                    return;
                };
                // Past ±180° the angle jumps; the smallest step between the two is the turn.
                let turned = (now - from + 540.0).rem_euclid(360.0) - 180.0;
                let total = total + turned;
                let want = gizmo::snap(start[0] + total, free).rem_euclid(360.0);
                let change = (want - fixture.rot + 540.0).rem_euclid(360.0) - 180.0;
                if change.abs() > 0.01 {
                    engine.turn_fixtures(&[id], change);
                }
                self.grab = Some(Grab::Handle {
                    id,
                    handle,
                    start,
                    from: now,
                    total,
                });
                format!(
                    "{:.0}°",
                    engine.show.fixture(id).map_or(want, |fixture| fixture.rot)
                )
            }
            gizmo::Handle::Arrow(axis) => {
                let total = total + gizmo.metres(axis, delta);
                let grid = |metres: f64| {
                    if free {
                        metres
                    } else {
                        (metres / 0.05).round() * 0.05
                    }
                };
                match axis {
                    gizmo::Axis::X => engine.move_fixture(id, grid(start[0] + total), fixture.z),
                    gizmo::Axis::Z => engine.move_fixture(id, fixture.x, grid(start[1] + total)),
                    gizmo::Axis::Along => {
                        engine.slide_fixture(id, grid(start[0] + total) - fixture.along_truss);
                    }
                    gizmo::Axis::Up => engine.raise_fixture(id, grid(start[0] + total) - fixture.y),
                }
                self.grab = Some(Grab::Handle {
                    id,
                    handle,
                    start,
                    from,
                    total,
                });
                engine
                    .show
                    .fixture(id)
                    .map_or_else(String::new, |fixture| match axis {
                        gizmo::Axis::X | gizmo::Axis::Z => {
                            format!("{:.2}, {:.2} m", fixture.x, fixture.z)
                        }
                        gizmo::Axis::Along => format!("{:+.2} m", fixture.along_truss),
                        gizmo::Axis::Up => format!("↑ {:.2} m", fixture.y),
                    })
            }
        };
        if let Some(at) = pos {
            tag(ui, at, &label);
        }
    }
}

pub(super) fn tag(ui: &Ui, at: Pos2, txt: &str) {
    let painter = ui.painter();
    let galley = painter.layout_no_wrap(
        txt.to_owned(),
        egui::FontId::proportional(14.0),
        Color32::WHITE,
    );
    let bounds = Rect::from_min_size(
        at + Vec2::new(18.0, -34.0),
        galley.size() + Vec2::new(12.0, 6.0),
    );
    painter.rect_filled(bounds, 4.0, Color32::from_black_alpha(200));
    painter.galley(bounds.min + Vec2::new(6.0, 3.0), galley, Color32::WHITE);
}
