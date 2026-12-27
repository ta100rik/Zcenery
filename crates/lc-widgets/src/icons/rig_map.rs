//! A scene at a glance: what it sets as small icons, and the small map of the rig with
//! every fixture as a dot, lit in the colours of the scene.

use super::icon::Icon;
use super::pictures::attr;
use super::shapes::paint;
use super::widgets::draw;
use eframe::egui::{self, Color32, ImageSource, Rect, Ui, Vec2};

/// What is in a scene, drawn in `rect` (D123, D125): its colours, a move or zoom arrow,
/// the effect wave, and a picture of the stage (lit fixtures throw beams in their colour,
/// the rest are faint dots). With room for it the picture is a band under the icons, else it sits
/// in the row, three icons wide. Icons are `d` points high; what does not fit is left out.
pub fn scene_summary_in(
    ui: &Ui,
    rect: Rect,
    sum: &lc_engine::SceneSummary,
    dot: f32,
    col: Color32,
) {
    enum It {
        Map,
        Dot(Color32),
        Tint(ImageSource<'static>),
        Wave,
    }
    let colour = beam;
    let gap = (dot / 6.0).max(2.0);
    let lit = sum.rig.iter().any(|fixture| fixture.lit.is_some());
    let band = lit && rect.height() >= dot * 2.5;
    let mut items = vec![];
    if lit && !band {
        items.push(It::Map);
    }
    items.extend(
        sum.colours
            .iter()
            .map(|&(hue, sat)| It::Dot(colour(hue, sat))),
    );
    if sum.moves {
        items.push(It::Tint(attr(lc_model::Attribute::Pan)));
    }
    if sum.zoom {
        items.push(It::Tint(attr(lc_model::Attribute::Zoom)));
    }
    if sum.fx > 0 {
        items.push(It::Wave);
    }
    let mut at = rect.min;
    for it in items {
        let w = if matches!(it, It::Map) {
            dot * 3.0
        } else {
            dot
        };
        if at.x + w > rect.right() + 0.5 {
            break;
        }
        let rect = Rect::from_min_size(at, Vec2::new(w, dot));
        match it {
            It::Map => rig_map(ui, rect, &sum.rig, &colour),
            It::Dot(colour) => {
                ui.painter()
                    .circle_filled(rect.center(), dot * 0.38, colour);
            }
            It::Tint(src) => draw(ui, rect.shrink(1.0), src, col),
            It::Wave => paint(ui, rect.center(), dot * 0.42, Icon::Wave, col),
        }
        at.x += w + gap;
    }
    if band {
        let top = rect.top() + dot + gap;
        rig_map(
            ui,
            Rect::from_min_max(egui::pos2(rect.left(), top), rect.max),
            &sum.rig,
            &colour,
        );
    }
}

/// The colour of a beam at full: `hue`, `sat` as on the console.
#[must_use]
pub fn beam(hue: f64, sat: f64) -> Color32 {
    crate::theme::light(
        &lc_model::FixtureLook {
            dim: 100.0,
            hue,
            sat,
            ..lc_model::FixtureLook::default()
        },
        1.0,
    )
}

/// What the audience sees, in `r` (D129): the stage picture of [`lc_engine::Engine::stage_rig`].
pub fn stage_map(ui: &Ui, rect: Rect, rig: &[lc_engine::RigDot]) {
    rig_map(ui, rect, rig, &beam);
}

/// The stage seen from the audience in `r` (D125): every lit fixture throws a soft beam in
/// its colour onto the floor (floor units shine up), beams add up where they cross, and the
/// unused fixtures are faint dots that show the shape of the rig.
fn rig_map(ui: &Ui, rect: Rect, rig: &[lc_engine::RigDot], colour: &dyn Fn(f64, f64) -> Color32) {
    let painter = ui.painter();
    painter.rect_filled(rect, 3.0, Color32::from_rgb(10, 12, 18));
    let floor = rect.bottom() - rect.height() * 0.14;
    painter.rect_filled(
        Rect::from_min_max(egui::pos2(rect.left(), floor), rect.max),
        3.0,
        Color32::from_white_alpha(10),
    );
    let (mut x0, mut x1, mut top) = (f64::MAX, f64::MIN, 1.0_f64);
    for fixture in rig {
        (x0, x1, top) = (x0.min(fixture.x), x1.max(fixture.x), top.max(fixture.y));
    }
    let inner = rect.shrink2(Vec2::new(rect.width() * 0.08, 0.0));
    let sky = rect.top() + rect.height() * 0.14;
    let at = |fixture: &lc_engine::RigDot| {
        let tx = if x1 - x0 < 0.1 {
            0.5
        } else {
            ((fixture.x - x0) / (x1 - x0)) as f32
        };
        let ty = (fixture.y / top).clamp(0.0, 1.0) as f32;
        egui::pos2(
            inner.lerp_inside(Vec2::new(tx, 0.0)).x,
            floor - (floor - sky) * ty,
        )
    };
    // Light adds up: premultiplied colour with no alpha.
    let glow = |colour: Color32, scale: f32| {
        let scaled = |value: u8| (f32::from(value) * scale) as u8;
        Color32::from_rgba_premultiplied(
            scaled(colour.r()),
            scaled(colour.g()),
            scaled(colour.b()),
            0,
        )
    };
    let mut lit: Vec<_> = rig
        .iter()
        .filter_map(|fixture| fixture.lit.map(|lit_colour| (fixture, lit_colour)))
        .collect();
    lit.sort_by(|first, second| first.0.z.total_cmp(&second.0.z));
    // Many beams would burn out to one blob: dim each as more add up.
    let dim = (8.0 / lit.len().max(8) as f32).sqrt();
    let glow = |colour: Color32, scale: f32| glow(colour, scale * dim);
    let mut mesh = egui::Mesh::default();
    for &(fixture, (hue, sat)) in &lit {
        let (colour, src) = (colour(hue, sat), at(fixture));
        let up = src.y > floor - (floor - sky) * 0.25;
        let end = if up { rect.top() } else { floor };
        let half = (end - src.y).abs() * 0.22;
        let to = src.x + (rect.center().x - src.x) * 0.12;
        let i = mesh.vertices.len() as u32;
        mesh.colored_vertex(src + Vec2::new(-0.6, 0.0), glow(colour, 0.55));
        mesh.colored_vertex(src + Vec2::new(0.6, 0.0), glow(colour, 0.55));
        mesh.colored_vertex(egui::pos2(to + half, end), glow(colour, 0.06));
        mesh.colored_vertex(egui::pos2(to - half, end), glow(colour, 0.06));
        mesh.add_triangle(i, i + 1, i + 2);
        mesh.add_triangle(i, i + 2, i + 3);
        if !up {
            painter.add(egui::Shape::ellipse_filled(
                egui::pos2(to, floor),
                Vec2::new(half, (half * 0.25).max(1.0)),
                glow(colour, 0.35),
            ));
        }
    }
    painter.add(egui::Shape::mesh(mesh));
    let rad = (rect.height() / 24.0).clamp(0.8, 1.8);
    for fixture in rig.iter().filter(|fixture| fixture.lit.is_none()) {
        painter.circle_filled(at(fixture), rad * 0.6, Color32::from_white_alpha(40));
    }
    for &(fixture, (hue, sat)) in &lit {
        painter.circle_filled(at(fixture), rad, colour(hue, sat));
    }
}
