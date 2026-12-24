//! Using the 3D stage: zoom, hover, and what a tap or click does.

use super::toolbar::add_menu_area;
use super::*;
use lc_engine::Named;

impl Stage {
    pub(super) fn input(
        &mut self,
        ui: &Ui,
        resp: &Response,
        cam: &Cam,
        engine: &mut Engine,
        scenery: bool,
        view: View,
    ) {
        let hover = resp.hover_pos();
        // Not while the wheel scrolls the add list over the stage (Zyad, 21 Dec).
        let over_menu =
            self.add_menu && hover.is_some_and(|at| add_menu_area(resp.rect).contains(at));
        if resp.hovered() && view == View::Persp && !over_menu {
            let (scroll, zoom) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
            self.dist =
                (self.dist * f64::from(zoom).recip() - f64::from(scroll) * 0.02).clamp(2.5, 45.0);
        }
        if resp.hovered() && scenery {
            self.keys(ui, engine);
        }
        // What a drag would take: outlined, with a hand for a pointer (D162).
        let movable = scenery && self.tool == Tool::Move && self.adding.is_none();
        if resp.hovered() || self.grab.is_some() {
            self.hot = match (movable, self.grab.as_ref(), hover) {
                (true, None, Some(at)) if Self::pick_fixture(cam, engine, at).is_none() => {
                    Self::pick_piece(cam, engine, at).map(|i| engine.show.scenery[i].id.clone())
                }
                (_, Some(Grab::Piece { id, .. }), _) => Some(id.clone()),
                _ => None,
            };
        }
        if movable && resp.hovered() {
            let over_fixture =
                hover.is_some_and(|at| Self::pick_fixture(cam, engine, at).is_some());
            match &self.grab {
                Some(Grab::Piece { .. } | Grab::Fixture { .. }) => {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                }
                None if self.hot.is_some() || over_fixture => {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                }
                _ => {}
            }
        }
        if scenery
            && resp.secondary_clicked()
            && let Some(at) = resp.interact_pointer_pos()
        {
            self.select_under(cam, engine, at);
        }
        if scenery {
            self.right_click_menu(resp, engine);
        }
        if resp.clicked() && self.click(ui, resp, cam, engine, scenery, view) {
            return;
        }
        if resp.drag_started() && self.drag_start(ui, resp, cam, engine, scenery, view) {
            return;
        }
        if resp.dragged() {
            self.drag(ui, resp, cam, engine, view);
        }
        self.drag_end(ui, resp, cam, engine);
    }

    /// A tap or click: places what is being added, sets a measuring point, or selects, turns
    /// or deletes what is under the finger. True when nothing else should happen this frame.
    fn click(
        &mut self,
        ui: &Ui,
        resp: &Response,
        cam: &Cam,
        engine: &mut Engine,
        scenery: bool,
        view: View,
    ) -> bool {
        let Some(at) = resp.interact_pointer_pos() else {
            return true;
        };
        if let Some(adding) = self.adding.take() {
            let (x, z) = match view {
                View::Front => cam.plane(at, 2, 0.0),
                View::Side => cam.plane(at, 0, 0.0),
                _ => ground_hit(cam, engine, at, None),
            }
            .unwrap_or((0.0, 0.0));
            match adding {
                Adding::Piece(piece_kind) => self.piece = Some(engine.add_piece(piece_kind, x, z)),
                Adding::Fixture(kind) => {
                    let floor = engine
                        .show
                        .fixture_type(&kind)
                        .is_some_and(|fixture_type| fixture_type.floor);
                    let place = match engine.near_truss(x, z).filter(|_| !floor) {
                        Some((truss, along)) => Place::On(truss, along),
                        None => Place::Floor(x, z),
                    };
                    engine.add_fixture(&kind, place);
                }
            }
            return true;
        }
        if self.tool == Tool::Measure {
            // On the floor in 3D and from above, upright from the front or side.
            let point = match view {
                View::Front => cam.hit(at, 2, 0.0),
                View::Side => cam.hit(at, 0, 0.0),
                _ => cam.hit(at, 1, 0.0),
            };
            if let Some(point) = point {
                if self.measure.len() == 2 {
                    self.measure.clear();
                }
                self.measure
                    .push(point.map(|metres| (metres / 0.05).round() * 0.05));
            }
            return true;
        }
        let fx = Self::pick_fixture(cam, engine, at);
        let pc = if fx.is_none() && scenery {
            Self::pick_piece(cam, engine, at)
        } else {
            None
        };
        match (scenery, self.tool, fx, pc) {
            (true, Tool::Delete, Some(id), _) => engine.delete_fixtures(&[id]),
            (true, Tool::Delete, None, Some(i)) => {
                let id = engine.show.scenery[i].id.clone();
                engine.delete_piece(&id);
                self.piece = None;
            }
            (true, Tool::Rotate, None, Some(i)) => {
                let id = engine.show.scenery[i].id.clone();
                engine.rotate_piece(&id);
                self.piece = Some(id);
            }
            // The rotate tool turns a fixture 45° (with Shift back), and every selected
            // one with it when it is selected.
            (true, Tool::Rotate, Some(id), _) => {
                let ids = if engine.programmer.selection.contains(&id) {
                    engine.programmer.selection.clone()
                } else {
                    engine.select(vec![id]);
                    vec![id]
                };
                let back = ui.input(|i| i.modifiers.shift);
                engine.turn_fixtures(&ids, if back { -45.0 } else { 45.0 });
                self.piece = None;
            }
            (_, _, Some(id), _) => {
                self.piece = None;
                // Ctrl+click (Zyad, 24 Dec) or Shift+click adds to the selection or takes
                // a fixture out of it.
                if ui.input(|i| i.modifiers.shift || i.modifiers.command) {
                    engine.toggle(id);
                } else {
                    self.fixture_tapped(engine, id, resp.double_clicked());
                }
            }
            (true, _, None, Some(i)) => {
                self.piece = Some(engine.show.scenery[i].id.clone());
                engine.programmer.selection.clear();
                if resp.double_clicked() && self.rename_on_double_click {
                    self.want_rename = Some(Named::Piece(i));
                }
            }
            (_, _, None, _) => self.piece = None,
        }
        false
    }
}

impl Stage {
    /// A plain tap on a fixture picks it; a double tap renames it in Studio, and on the
    /// console adds it to the selection.
    fn fixture_tapped(&mut self, engine: &mut Engine, id: u32, double: bool) {
        if double && self.rename_on_double_click {
            engine.select(vec![id]);
            self.want_rename = Some(Named::Fixture(id));
        } else {
            engine.tap(id, double);
        }
    }
}

/// Where a screen point meets what one stands on, seen from above or in 3D: the top of the
/// highest stage deck under it (not `except`, the piece being moved), else the floor.
pub(super) fn ground_hit(
    cam: &Cam,
    engine: &Engine,
    at: Pos2,
    except: Option<&str>,
) -> Option<(f64, f64)> {
    let mut decks: Vec<(f64, &lc_model::Piece)> = engine
        .show
        .scenery
        .iter()
        .filter(|piece| piece.kind == PieceKind::Deck && Some(piece.id.as_str()) != except)
        .map(|piece| (engine.show.base(piece) + piece.height, piece))
        .collect();
    decks.sort_by(|a, b| b.0.total_cmp(&a.0));
    decks
        .into_iter()
        .find_map(|(top, deck)| cam.floor(at, top).filter(|&(x, z)| deck.contains(x, z)))
        .or_else(|| cam.floor(at, 0.0))
}
