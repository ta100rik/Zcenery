//! One round of the effect from left to right. On top the steps as blocks: tap one to open
//! it, drag it to another place, drag its edge to make it longer. Below them how bright and
//! which colour the light is, to draw in with a finger, and every light where it is now.

use eframe::egui::{
    self, Color32, CursorIcon, Mesh, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui,
    Vec2,
};
use lc_engine::{Engine, look_at, tr};
use lc_model::{Effect, FixtureLook, Ingredient};
use lc_widgets::theme::{self, BG, FX, INK, LINE};

use super::{Grab, Maker, steps};

const HEIGHT: f32 = 126.0;
/// How high the blocks of the steps are.
const BLOCKS: f32 = 36.0;
/// How close to an edge a finger takes the edge, not the block.
const EDGE_REACH: f32 = 14.0;
/// Room around the curve for the points on it.
const AROUND: f32 = 10.0;
/// How many slices the curve is drawn in.
const SLICES: u32 = 240;

/// Where everything is on screen.
#[derive(Clone, Copy)]
struct Area {
    blocks: Rect,
    curve: Rect,
}

impl Area {
    fn new(rect: Rect) -> Self {
        let inside = rect.shrink2(Vec2::new(AROUND, 0.0));
        let blocks = Rect::from_min_size(inside.min, Vec2::new(inside.width(), BLOCKS));
        let curve = Rect::from_min_max(
            Pos2::new(inside.left(), blocks.bottom() + AROUND),
            inside.max - Vec2::new(0.0, AROUND),
        );
        Self { blocks, curve }
    }

    fn x(&self, share: f64) -> f32 {
        egui::lerp(self.blocks.x_range(), share as f32)
    }

    fn share(&self, x: f32) -> f64 {
        f64::from((x - self.blocks.left()) / self.blocks.width()).clamp(0.0, 1.0)
    }

    fn y(&self, dim: f64) -> f32 {
        egui::lerp(self.curve.bottom()..=self.curve.top(), dim as f32 / 100.0)
    }

    fn dim(&self, y: f32) -> f64 {
        let share = (self.curve.bottom() - y) / self.curve.height();
        (f64::from(share.clamp(0.0, 1.0)) * 20.0).round() * 5.0
    }
}

pub(super) fn show(ui: &mut Ui, engine: &Engine, effect: &mut Effect, maker: &mut Maker) {
    let size = Vec2::new(ui.available_width(), HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let area = Area::new(rect);
    change(&response, area, effect, maker);
    show_what_a_finger_takes(ui, &response, area, effect);
    paint(ui, rect, area, engine, effect, maker);
    response.on_hover_text(tr(
        "Draw how bright each step is. Drag a step to move it, or its edge to make it longer",
    ));
}

/// Changes the effect with what is tapped or dragged.
fn change(response: &Response, area: Area, effect: &mut Effect, maker: &mut Maker) {
    let Some(at) = response.interact_pointer_pos() else {
        return;
    };
    if response.drag_started() || response.clicked() {
        let pressed = response.ctx.input(|input| input.pointer.press_origin());
        maker.grab = grab_at(area, effect, pressed.unwrap_or(at));
    }
    match maker.grab {
        Grab::Edge(index) => effect.move_edge(index, area.share(at.x)),
        Grab::Block => {
            let to = step_at(effect, area.share(at.x));
            if response.drag_started() || response.clicked() {
                let pressed = response.ctx.input(|input| input.pointer.press_origin());
                maker.step = step_at(effect, area.share(pressed.unwrap_or(at).x));
            } else if fits_after_moving(effect, maker.step, to, area.share(at.x)) {
                effect.move_step(maker.step, to);
                maker.step = to;
            }
        }
        Grab::Curve => {
            maker.step = nearest_point(area, effect, at.x);
            if effect.has(Ingredient::Brightness) {
                effect.steps[maker.step].look.dim = Some(area.dim(at.y));
            }
        }
        _ => {}
    }
    if response.drag_stopped() || response.clicked() {
        maker.grab = Grab::Nothing;
    }
}

fn grab_at(area: Area, effect: &Effect, at: Pos2) -> Grab {
    if at.y > area.blocks.bottom() {
        return Grab::Curve;
    }
    edge_at(area, effect, at.x).map_or(Grab::Block, Grab::Edge)
}

/// The edge between two steps under a finger; the ends of the round are none.
fn edge_at(area: Area, effect: &Effect, x: f32) -> Option<usize> {
    let edges = effect.step_edges();
    let between = &edges[1..edges.len() - 1];
    between
        .iter()
        .position(|edge| (area.x(*edge) - x).abs() < EDGE_REACH)
}

/// The step at `share` of the round.
fn step_at(effect: &Effect, share: f64) -> usize {
    let edges = effect.step_edges();
    let last = effect.steps.len() - 1;
    let ended = edges[1..].iter().filter(|end| **end <= share).count();
    ended.min(last)
}

/// True when step `from`, put at `to`, is under the finger: a long and a short step then don't
/// keep changing places.
fn fits_after_moving(effect: &Effect, from: usize, to: usize, share: f64) -> bool {
    let mut moved = effect.clone();
    moved.move_step(from, to);
    from != to && step_at(&moved, share) == to
}

/// Where each step has its own brightness: the middle of the part where it holds.
fn points(effect: &Effect) -> Vec<f64> {
    let edges = effect.step_edges();
    let middle = |edge: &[f64]| (edge[1] - edge[0]).mul_add((1.0 + effect.fade) / 2.0, edge[0]);
    edges.windows(2).map(middle).collect()
}

fn nearest_point(area: Area, effect: &Effect, x: f32) -> usize {
    let away = |point: &f64| (area.x(*point) - x).abs();
    let points = points(effect);
    let nearest = points
        .iter()
        .enumerate()
        .min_by(|(_, one), (_, other)| away(one).total_cmp(&away(other)));
    nearest.map_or(0, |(index, _)| index)
}

fn show_what_a_finger_takes(ui: &Ui, response: &Response, area: Area, effect: &Effect) {
    let Some(at) = response.hover_pos() else {
        return;
    };
    let cursor = match grab_at(area, effect, at) {
        Grab::Edge(_) => CursorIcon::ResizeHorizontal,
        Grab::Block => CursorIcon::Grab,
        _ => CursorIcon::ResizeVertical,
    };
    ui.ctx().set_cursor_icon(cursor);
}

fn paint(ui: &Ui, rect: Rect, area: Area, engine: &Engine, effect: &Effect, maker: &Maker) {
    let own = steps::own_look(engine, effect);
    let painter = ui.painter_at(rect);
    let thin = Stroke::new(1.0, LINE);
    painter.rect(rect, 10.0, BG, thin, StrokeKind::Inside);
    let beats = effect.beats_per_cycle();
    for beat in 0..=(beats.min(64.0) as u32) {
        painter.vline(area.x(f64::from(beat) / beats), area.curve.y_range(), thin);
    }
    painter.add(Shape::mesh(light_curve(area, effect, own)));
    paint_blocks(&painter, area, effect, own, maker.step);
    paint_lights(&painter, area, engine, effect, own);
    if effect.has(Ingredient::Brightness) {
        paint_points(&painter, area, effect, maker.step);
    }
}

/// How bright and which colour the light is, all along the round.
fn light_curve(area: Area, effect: &Effect, own: FixtureLook) -> Mesh {
    let mut mesh = Mesh::default();
    for slice in 0..=SLICES {
        // The last slice is the end of the round, not the start of the next one.
        let share = (f64::from(slice) / f64::from(SLICES)).min(0.9999);
        let look = look_at(effect, own, share);
        let colour = lc_widgets::colour::of(look.hue, look.sat);
        let x = area.x(share);
        let top = area.y(look.dim) - 2.0;
        mesh.colored_vertex(Pos2::new(x, top), colour);
        mesh.colored_vertex(Pos2::new(x, area.curve.bottom()), faded(colour));
        if slice > 0 {
            let now = slice * 2;
            mesh.add_triangle(now - 2, now - 1, now);
            mesh.add_triangle(now - 1, now, now + 1);
        }
    }
    mesh
}

fn faded(colour: Color32) -> Color32 {
    colour.gamma_multiply(0.35)
}

fn paint_blocks(
    painter: &egui::Painter,
    area: Area,
    effect: &Effect,
    own: FixtureLook,
    open: usize,
) {
    let edges = effect.step_edges();
    for (index, step) in effect.steps.iter().enumerate() {
        let block = Rect::from_x_y_ranges(
            area.x(edges[index])..=area.x(edges[index + 1]),
            area.blocks.y_range(),
        );
        let block = block.shrink2(Vec2::new(2.0, 4.0));
        let look = steps::look_of(step, own);
        let fill = theme::light(&look, 0.25);
        let edge = if index == open {
            Stroke::new(3.0, INK)
        } else {
            Stroke::new(1.0, LINE)
        };
        painter.rect(block, 8.0, fill, edge, StrokeKind::Inside);
        let number = format!("{}", index + 1);
        let centre = egui::Align2::CENTER_CENTER;
        let ink = theme::ink_on(fill);
        painter.text(block.center(), centre, number, theme::head(15.0), ink);
    }
}

/// Every light where it is in the round now: they run after each other as on stage.
fn paint_lights(
    painter: &egui::Painter,
    area: Area,
    engine: &Engine,
    effect: &Effect,
    own: FixtureLook,
) {
    for (index, phase) in engine.phases_now(effect).into_iter().enumerate() {
        let look = look_at(effect, own, phase);
        let at = Pos2::new(area.x(phase), area.y(look.dim));
        if index == 0 {
            painter.vline(at.x, area.curve.y_range(), Stroke::new(1.5, FX));
        }
        painter.circle(at, 5.0, theme::light(&look, 0.3), Stroke::new(1.5, INK));
    }
}

fn paint_points(painter: &egui::Painter, area: Area, effect: &Effect, open: usize) {
    for (index, share) in points(effect).into_iter().enumerate() {
        let dim = effect.steps[index].look.dim.unwrap_or(100.0);
        let at = Pos2::new(area.x(share), area.y(dim));
        let (radius, fill) = if index == open {
            (10.0, INK)
        } else {
            (8.0, FX)
        };
        painter.circle(at, radius, fill, Stroke::new(2.0, BG));
    }
}

#[cfg(test)]
#[path = "../../../../tests/shared/tools/maker/timeline.rs"]
mod tests;
