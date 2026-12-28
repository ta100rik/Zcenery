//! Where the lights go: the path through the steps, with a point per step to drag, and
//! ready-made figures or a path drawn by hand.

use eframe::egui::{self, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};
use lc_engine::{Engine, path_of, tr, tx};
use lc_model::{Effect, Figure};
use lc_widgets::theme::{self, AMBER, BG, FX, GRP, INK, LINE, chip};

use super::{Grab, Maker};

/// How wide the pad and the colour field are.
pub(super) const PAD: f32 = 160.0;
/// Degrees from the middle of the pad to its edge.
const REACH: f64 = 90.0;
/// How close to a point a finger takes it.
const POINT_REACH: f32 = 20.0;

const FIGURES: [(Figure, &str); 3] = [
    (Figure::Line, tx("Line")),
    (Figure::Circle, tx("Circle")),
    (Figure::Eight, "8"),
];

/// The pad, with the figures beside it.
pub(super) fn movement(ui: &mut Ui, engine: &Engine, effect: &mut Effect, maker: &mut Maker) {
    pad(ui, engine, effect, maker);
    ui.vertical(|ui| {
        for (figure, name) in FIGURES {
            if chip(ui, tr(name), false, GRP).clicked() {
                effect.follow(figure, swing(effect));
            }
        }
        if chip(ui, tr("Draw"), maker.is_drawing, AMBER)
            .on_hover_text(tr("Draw the path with your finger"))
            .clicked()
        {
            maker.is_drawing = !maker.is_drawing;
        }
    });
}

/// How far the effect goes to its farthest side now, to keep that for a new figure.
fn swing(effect: &Effect) -> f64 {
    let looks = effect.steps.iter().map(|step| step.look);
    let farthest = looks
        .flat_map(|look| [look.pan, look.tilt])
        .flatten()
        .fold(0.0, |far: f64, degrees| far.max(degrees.abs()));
    if farthest < 1.0 { 30.0 } else { farthest }
}

fn pad(ui: &mut Ui, engine: &Engine, effect: &mut Effect, maker: &mut Maker) {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(PAD), Sense::click_and_drag());
    change(&response, rect, effect, maker);
    paint(ui, rect, engine, effect, maker);
    let tip = if maker.is_drawing {
        tr("Draw the path with your finger")
    } else {
        tr("Drag a point, or drag beside the points to grow and turn the whole path")
    };
    response.on_hover_text(tip);
}

/// Changes the path with what is tapped or dragged.
fn change(response: &Response, rect: Rect, effect: &mut Effect, maker: &mut Maker) {
    let Some(at) = response.interact_pointer_pos() else {
        return;
    };
    if response.drag_started() || response.clicked() {
        let pressed = response.ctx.input(|input| input.pointer.press_origin());
        maker.grab = grab_at(rect, effect, maker, pressed.unwrap_or(at));
    }
    match &mut maker.grab {
        Grab::Point(index) => {
            maker.step = *index;
            if response.dragged() {
                let (pan, tilt) = degrees_at(rect, at);
                effect.steps[*index].look.pan = Some(pan);
                effect.steps[*index].look.tilt = Some(tilt);
            }
        }
        Grab::WholePath => grow_and_turn(effect, rect, at - response.drag_delta(), at),
        Grab::Drawing(drawn) => drawn.push(degrees_at(rect, at)),
        _ => {}
    }
    if response.drag_stopped() || response.clicked() {
        if let Grab::Drawing(drawn) = std::mem::take(&mut maker.grab)
            && drawn.len() > 2
        {
            effect.follow_drawn(&drawn);
            maker.is_drawing = false;
        }
        maker.grab = Grab::Nothing;
    }
}

/// The nearest point under the finger, else the whole path.
fn grab_at(rect: Rect, effect: &Effect, maker: &Maker, at: Pos2) -> Grab {
    if maker.is_drawing {
        return Grab::Drawing(vec![]);
    }
    let away = |index: &usize| point_of(rect, effect, *index).distance(at);
    let nearest = (0..effect.steps.len()).min_by(|one, other| {
        // The open point lies on top.
        let is_under = |index: &usize| *index != maker.step;
        let nearer = away(one).total_cmp(&away(other));
        nearer.then(is_under(one).cmp(&is_under(other)))
    });
    match nearest {
        Some(index) if away(&index) < POINT_REACH => Grab::Point(index),
        _ => Grab::WholePath,
    }
}

/// The path follows a finger that goes from `before` to `now` around the middle of the pad.
fn grow_and_turn(effect: &mut Effect, rect: Rect, before: Pos2, now: Pos2) {
    let (before, now) = (before - rect.center(), now - rect.center());
    if before.length() < POINT_REACH || now.length() < POINT_REACH {
        return;
    }
    let times = f64::from(now.length() / before.length());
    // Up on the pad is a higher tilt, so the angles run the other way round.
    let angle = f64::from(before.angle() - now.angle());
    effect.grow_and_turn(times, angle);
}

/// Where step `index` is on the pad.
fn point_of(rect: Rect, effect: &Effect, index: usize) -> Pos2 {
    let look = effect.steps[index].look;
    spot(rect, (look.pan.unwrap_or(0.0), look.tilt.unwrap_or(0.0)))
}

fn paint(ui: &Ui, rect: Rect, engine: &Engine, effect: &Effect, maker: &Maker) {
    let painter = ui.painter_at(rect);
    let thin = Stroke::new(1.0, LINE);
    painter.rect(rect, 8.0, BG, thin, StrokeKind::Inside);
    painter.hline(rect.x_range(), rect.center().y, thin);
    painter.vline(rect.center().x, rect.y_range(), thin);
    let mut path = path_of(effect, 96);
    path.extend(path.first().copied());
    let points = path.into_iter().map(|at| spot(rect, at)).collect();
    painter.add(egui::Shape::line(points, Stroke::new(2.0, GRP)));
    for look in engine.effect_look_now(&without_base(effect)) {
        let at = spot(rect, (look.pan, look.tilt));
        painter.circle_filled(at, 4.0, theme::light(&look, 0.3));
    }
    if let Grab::Drawing(drawn) = &maker.grab {
        let drawn = drawn.iter().map(|at| spot(rect, *at)).collect();
        painter.add(egui::Shape::line(drawn, Stroke::new(3.0, AMBER)));
        return;
    }
    // The open step last, on top of the others.
    let others = (0..effect.steps.len()).filter(|index| *index != maker.step);
    for index in others.chain([maker.step]) {
        let fill = if index == maker.step { INK } else { FX };
        let at = point_of(rect, effect, index);
        painter.circle_filled(at, 10.0, fill);
        let number = format!("{}", index + 1);
        painter.text(
            at,
            egui::Align2::CENTER_CENTER,
            number,
            theme::head(13.0),
            BG,
        );
    }
}

/// The effect around the middle, not around the position it brings along.
fn without_base(effect: &Effect) -> Effect {
    Effect {
        base: None,
        ..effect.clone()
    }
}

/// Where these degrees are on the pad: up is a higher tilt.
fn spot(pad: Rect, (pan, tilt): (f64, f64)) -> Pos2 {
    let share = Vec2::new((pan / REACH) as f32, (-tilt / REACH) as f32);
    pad.center() + share * pad.size() / 2.0
}

/// The degrees at a place on the pad, never past its edge.
fn degrees_at(pad: Rect, at: Pos2) -> (f64, f64) {
    let share = (at - pad.center()) / (pad.size() / 2.0);
    let degrees = |share: f32| (f64::from(share.clamp(-1.0, 1.0)) * REACH).round();
    (degrees(share.x), degrees(-share.y))
}

#[cfg(test)]
#[path = "../../../../tests/shared/tools/maker/path.rs"]
mod tests;
