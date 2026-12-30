//! The live 3D stage on screen 1, and the magic sheet (top view) on screen 2.
//!
//! With a graphics card the 3D view is realistic (`lc-stage3d`, fed by `realistic`). Everything
//! else is drawn with egui's painter and a small perspective camera, so the stage also runs on
//! the software renderer (`VirtualBox`, D57). x runs across the stage, y up, z towards the audience.

use eframe::egui::{
    self, Color32, Key, Mesh, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, Vec2,
    epaint::Vertex,
};
use lc_engine::tr;
use lc_engine::tx;
use lc_engine::{Engine, Place};
use lc_model::{Aim, Fixture, FixtureLook, PieceKind};

use crate::icons::{self, Icon};
use crate::theme::{self, BRAND, DIM, LINE, SEL};

mod aiming;
mod camera;
mod controls;
mod delete;
mod drag;
mod gizmo;
mod input;
mod magic;
mod models;
mod paint;
mod pick;
mod realistic;
mod rig;
mod room;
mod toolbar;

pub use aiming::{Aiming, Company};
use camera::*;
use controls::blind_frame;
pub use magic::{magic, on_what};
use paint::*;
use rig::fixtures;
use room::{Spill, air, room_lines, seg, sky};

impl Stage {
    /// Draws the stage and handles taps, drags and the 3D tools. `scenery` = editing allowed:
    /// then four views at once unless turned off (D163).
    pub fn show(&mut self, ui: &mut Ui, engine: &mut Engine, scenery: bool) {
        let size = ui.available_size().max(Vec2::new(200.0, 200.0));
        let (full, _) = ui.allocate_exact_size(size, Sense::hover());
        if self.grab.is_none() && !ui.rect_contains_pointer(full) {
            self.hot = None;
        }
        if scenery && self.quad && self.flat_views {
            if let Some(alone) = self.alone {
                self.view(ui, full, engine, scenery, alone);
            } else {
                // Four views of the same size.
                let (top, bottom) = full.split_top_bottom_at_fraction(0.5);
                let (top_left, top_right) = top.split_left_right_at_fraction(0.5);
                let (bottom_left, bottom_right) = bottom.split_left_right_at_fraction(0.5);
                let quarters = [top_left, top_right, bottom_left, bottom_right];
                let views = [View::Persp, View::Top, View::Front, View::Side];
                for (quarter, view) in quarters.into_iter().zip(views) {
                    self.view(ui, quarter.shrink(1.0), engine, scenery, view);
                }
            }
        } else {
            self.view(ui, full, engine, scenery, View::Persp);
        }
    }

    /// One view of the stage in `rect`.
    fn view(&mut self, ui: &mut Ui, rect: Rect, engine: &mut Engine, scenery: bool, view: View) {
        let resp = ui.interact(
            rect,
            ui.scope_id().with(("stage-view", view)),
            Sense::click_and_drag(),
        );
        let painter = ui.painter_at(rect);
        let cam = if view == View::Persp {
            Cam::new(self, rect)
        } else {
            Cam::fixed(view, &engine.show.room, rect)
        };
        match self.viewer.as_ref().filter(|viewer| viewer.is_ready()) {
            // The flat views stay plain drawings: they show where things are (D163).
            Some(viewer) if view == View::Persp => {
                let picture = realistic::frame(self, &cam, engine, rect);
                viewer.paint(&painter, rect, resp.id.value(), picture);
            }
            _ => {
                sky(&painter, rect);
                self.paint_rig(&painter, &cam, engine, view);
            }
        }
        // Fixture numbers, in the 3D view; in the flat ones they would overlap.
        if view == View::Persp {
            fixture_numbers(&painter, &cam, engine);
        }
        self.paint_guides(&painter, &cam);
        let is_aiming = view == View::Persp && self.aim_lights(ui, &resp, &cam, engine);
        if !is_aiming {
            self.input(ui, &resp, &cam, engine, scenery, view);
        }
        if scenery {
            self.paint_handles(&painter, &cam, engine, resp.hover_pos());
        }
        let is_one_of_four = scenery && self.quad && self.flat_views;
        if is_one_of_four {
            self.view_name(ui, rect, view);
        }
        if view != View::Persp {
            Self::marks(&painter, &cam, &engine.show.room, view);
            painter.rect_stroke(
                rect,
                0.0,
                Stroke::new(1.0, theme::LINE),
                egui::StrokeKind::Inside,
            );
            return;
        }
        if scenery {
            self.toolbar(ui, rect, engine);
        }
        if scenery && self.flat_views {
            self.quad_button(ui, rect);
        }
        // Blind (D126): an amber frame and an eye struck through say the stage doesn't see this.
        if engine.output.blind {
            blind_frame(ui, rect, engine);
        }
        self.buttons_and_hint(ui, &painter, rect, engine, scenery);
    }

    /// The room, the scenery pieces and the fixtures with their light, back to front.
    fn paint_rig(&self, painter: &egui::Painter, cam: &Cam, engine: &Engine, view: View) {
        let mut scene = Scene {
            items: vec![],
            floor: vec![],
        };
        let work: f32 = if self.work { 1.0 } else { 0.55 };
        room_lines(painter, cam, &engine.show.room, self.work);
        let air = air(engine);
        let spill = Spill::of(engine);
        self.pieces(&mut scene, cam, engine, work, &spill);
        fixtures(&mut scene, cam, engine, work, air, view);
        painter.extend(std::mem::take(&mut scene.floor));
        scene.items.sort_by(|lhs, rhs| rhs.0.total_cmp(&lhs.0));
        painter.extend(scene.items.into_iter().map(|(_, shape)| shape));
    }

    /// The edges a dragged piece lines up with (D163), and the measuring line.
    fn paint_guides(&self, painter: &egui::Painter, cam: &Cam) {
        for guide in &self.guides {
            seg(
                painter,
                cam,
                guide[0],
                guide[1],
                Stroke::new(1.5, theme::CUE),
            );
        }
        if self.tool == Tool::Measure {
            self.draw_measure(painter, cam);
        }
    }

    /// The selected fixture's ring and arrows and the selected piece's ring and dots (Zyad,
    /// 21 Dec), brighter under the pointer or while held.
    fn paint_handles(
        &self,
        painter: &egui::Painter,
        cam: &Cam,
        engine: &Engine,
        hover: Option<Pos2>,
    ) {
        if let Some(gizmo) = gizmo::Gizmo::of(cam, engine) {
            let hot = match &self.grab {
                Some(Grab::Handle { handle, .. }) => Some(*handle),
                _ => hover.and_then(|at| gizmo.hit(at)),
            };
            gizmo.draw(painter, hot);
        }
        if let Some(gizmo) = gizmo::PieceGizmo::of(cam, engine, self.piece.as_deref()) {
            let hot = match &self.grab {
                Some(Grab::PieceHandle { handle, .. }) => Some(*handle),
                _ => hover.and_then(|at| gizmo.hit(at)),
            };
            gizmo.draw(painter, hot);
        }
    }
}

/// Each fixture's number above it: in the selection colour, in your own colour for it where
/// you gave it one (fixture personalities), else dim.
fn fixture_numbers(painter: &egui::Painter, cam: &Cam, engine: &Engine) {
    let selection = &engine.programmer.selection;
    for fixture in &engine.show.fixtures {
        let Some((screen, _)) = cam.project(engine.show.position(fixture)) else {
            continue;
        };
        let colour = match (selection.contains(&fixture.id), fixture.tag) {
            (true, _) => SEL,
            (false, Some([r, g, b])) => egui::Color32::from_rgb(r, g, b),
            (false, None) => DIM,
        };
        painter.text(
            screen + Vec2::new(0.0, -16.0),
            egui::Align2::CENTER_BOTTOM,
            fixture.id.to_string(),
            egui::FontId::proportional(11.0),
            colour,
        );
    }
}

/// Tools in Scenery mode, like Blender: hover the stage and press Q, G, R, X or Shift+A.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Select,
    Move,
    Rotate,
    Delete,
    /// Tap two points: the distance between them (D166).
    Measure,
}

pub const TOOLS: [(Tool, Icon, &str); 5] = [
    (Tool::Select, Icon::Select, tx("Select (Q)")),
    (Tool::Move, Icon::Move, tx("Move (G)")),
    (
        Tool::Rotate,
        Icon::Rotate,
        tx("Rotate (R): a piece 90°, a fixture 45°"),
    ),
    (Tool::Delete, Icon::Delete, tx("Delete (X)")),
    (Tool::Measure, Icon::Measure, tx("Measure (M)")),
];

/// One of the stage's views (D163): the 3D view you turn, and three fixed ones from above,
/// the front (the audience) and the side, so you see at once whether something stands on the
/// floor, hangs from the roof or sits at the side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum View {
    Persp,
    Top,
    Front,
    Side,
}

/// What a tap on the stage adds, after picking it in the Add menu.
#[derive(Clone, Debug, PartialEq)]
pub enum Adding {
    Piece(PieceKind),
    Fixture(String),
}

/// The plane a fixture or a piece moves in while it is dragged, and how far its own point is
/// from where it was taken, so it follows the finger without jumping (D162).
#[derive(Clone, Copy)]
struct Carried {
    /// The axis the plane is square to: 0 = x (upright, front to back), 1 = y (level),
    /// 2 = z (upright, across the stage).
    axis: usize,
    /// Where the plane is on that axis, in metres.
    at: f64,
    dx: f64,
    dz: f64,
}

impl Carried {
    /// Where the thing goes when the pointer is at `point` in the plane.
    fn place(self, point: V3) -> (f64, f64) {
        (point[0] + self.dx, point[2] + self.dz)
    }
}

/// What a drag holds. A fixture or piece keeps the spot where the finger took it (`dx`,
/// `dz` from that point to it) on a plane through it (`axis` = `at`: level in 3D and from
/// above, upright from the front or side), so it follows the finger without jumping (D162).
#[derive(Clone)]
enum Grab {
    Orbit,
    /// The spot of a light that is being aimed.
    Spot(aiming::Held),
    Fixture {
        id: u32,
        carried: Carried,
    },
    Piece {
        id: String,
        carried: Carried,
        /// From the grab point up to a truss's height: from the front or side a truss is
        /// lifted by dragging it up (D163).
        lift: Option<f64>,
    },
    /// A selection box from this corner to where the finger is (D122).
    Box(Pos2, Pos2),
    /// A handle of the selected fixture: the ring turns it (`start[0]` its turn when the
    /// drag began, `from` the pointer's last angle around it), an arrow moves it (`start`
    /// where it was, `total` metres along the arrow so far).
    Handle {
        id: u32,
        handle: gizmo::Handle,
        start: [f64; 2],
        from: f64,
        total: f64,
    },
    /// A handle of the selected piece: `start` its width, depth, height, turn, x and z when
    /// the drag began, `from` the pointer's last angle around it, `total` metres or degrees.
    PieceHandle {
        id: String,
        handle: gizmo::PieceHandle,
        start: [f64; 6],
        from: f64,
        total: f64,
    },
}

pub struct Stage {
    /// Draws the 3D view realistically, on a computer with a graphics card that can. None: the
    /// simple drawing, which runs everywhere.
    pub viewer: Option<lc_stage3d::Viewer>,
    yaw: f64,
    pitch: f64,
    dist: f64,
    target: V3,
    pub tool: Tool,
    pub adding: Option<Adding>,
    pub add_menu: bool,
    pub piece: Option<String>,
    pub work: bool,
    /// The lights a drag on the stage points, while a position is being made.
    pub aiming: Option<Aiming>,
    /// Where that drag points them, for whoever makes the position to take.
    pub aimed: Option<Vec<Aim>>,
    grab: Option<Grab>,
    /// The points tapped with the measure tool, one or two (D166).
    measure: Vec<V3>,
    /// The camera before the audience view (D166), to go back to.
    before_audience: Option<(f64, f64, f64, V3)>,
    /// The piece under the pointer that a drag would move: outlined (D162).
    hot: Option<String>,
    /// A drag on empty space draws a selection box; off, it turns the view (D122).
    pub boxes: bool,
    /// Scenery mode shows four views at once (D163); off, only the 3D view.
    pub quad: bool,
    /// One of the four views on its own, after a tap on its name (D166); None: all four,
    /// each the same size.
    alone: Option<View>,
    /// The step of building where the four views make sense: trusses and scenery (D163).
    pub flat_views: bool,
    /// Edge lines a dragged piece snapped to (D163), drawn while it moves.
    guides: Vec<[V3; 2]>,
    /// The add list offers "Find more fixtures online…" (Studio only: the console stays
    /// offline); a tap sets `want_online` for the app to open the search.
    pub online_button: bool,
    pub want_online: bool,
    /// A double-click on a fixture asks to rename it (Studio, Zyad 24 Dec) instead of
    /// adding it to the selection (the console keeps that); the fixture waits in
    /// `want_rename` for the app to open the Rename window.
    pub rename_on_double_click: bool,
    pub want_rename: Option<lc_engine::Named>,
}

impl Default for Stage {
    fn default() -> Self {
        Self {
            viewer: None,
            yaw: 0.0,
            pitch: 0.32,
            dist: 19.0,
            target: [0.0, 2.2, 0.0],
            tool: Tool::Move,
            measure: vec![],
            before_audience: None,
            adding: None,
            add_menu: false,
            online_button: false,
            want_online: false,
            rename_on_double_click: false,
            want_rename: None,
            piece: None,
            work: false,
            aiming: None,
            aimed: None,
            grab: None,
            hot: None,
            boxes: true,
            quad: true,
            alone: None,
            flat_views: false,
            guides: vec![],
        }
    }
}
