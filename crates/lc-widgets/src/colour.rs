//! One colour picker (D161): a round field where the way round is the colour and the way out
//! from the middle is the saturation, white in the middle. Tap or drag to set both at once.

use eframe::egui::{self, Color32, Mesh, Pos2, Sense, Stroke, Ui, Vec2, epaint::Vertex};
use lc_engine::{Engine, tr};
use lc_model::{Attribute, FixtureLook};

use crate::theme::{self, INK, LINE};

/// The colour of `hue` and `sat` at full.
pub fn of(hue: f64, sat: f64) -> Color32 {
    theme::light(
        &FixtureLook {
            dim: 100.0,
            hue,
            sat,
            ..FixtureLook::default()
        },
        1.0,
    )
}

/// The first selected fixture's colour: what the programmer holds, else what it shows.
pub fn now(engine: &Engine) -> Option<(f64, f64)> {
    let id = *engine.programmer.selection.first()?;
    let get = |attr: Attribute| {
        engine
            .programmer
            .values
            .get(&id)
            .and_then(|values| values.get(attr))
            .unwrap_or_else(|| {
                engine
                    .output
                    .fixtures
                    .get(&id)
                    .map_or(0.0, |look| look.get(attr))
            })
    };
    Some((get(Attribute::Hue), get(Attribute::Sat)))
}

/// Where on a field of radius `r` around `c` the colour `hue`, `sat` sits.
fn spot(centre: Pos2, radius: f32, hue: f64, sat: f64) -> Pos2 {
    let angle = hue.to_radians() as f32;
    centre + Vec2::angled(angle) * radius * (sat / 100.0) as f32
}

/// The colour at `p` on a field of radius `r` around `c`: (hue, saturation).
fn at(centre: Pos2, radius: f32, point: Pos2) -> (f64, f64) {
    let offset = point - centre;
    let hue = f64::from(offset.y.atan2(offset.x).to_degrees()).rem_euclid(360.0);
    let sat = f64::from((offset.length() / radius).min(1.0)) * 100.0;
    (hue.round(), sat.round())
}

/// The round colour field for the selection, `size` across.
pub fn picker(ui: &mut Ui, engine: &mut Engine, size: f32) {
    let ids = engine.programmer.selection.clone();
    if let Some((hue, sat)) = field(ui, now(engine), size)
        && !ids.is_empty()
    {
        engine.set_attr(&ids, Attribute::Hue, hue);
        engine.set_attr(&ids, Attribute::Sat, sat);
    }
}

/// The round colour field with a marker on `chosen` (hue, saturation). Gives the colour
/// picked now.
pub fn field(ui: &mut Ui, chosen: Option<(f64, f64)>, size: f32) -> Option<(f64, f64)> {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click_and_drag());
    let resp = resp.on_hover_text(tr("Colour: round for the colour, out for the saturation"));
    let centre = rect.center();
    let radius = size / 2.0 - 4.0;
    let mut mesh = Mesh::default();
    const RINGS: u32 = 8;
    const SEGS: u32 = 72;
    mesh.vertices.push(Vertex {
        pos: centre,
        uv: egui::epaint::WHITE_UV,
        color: of(0.0, 0.0),
    });
    for ring in 1..=RINGS {
        let sat = f64::from(ring) / f64::from(RINGS) * 100.0;
        for segment in 0..SEGS {
            let hue = f64::from(segment) / f64::from(SEGS) * 360.0;
            mesh.vertices.push(Vertex {
                pos: spot(centre, radius, hue, sat),
                uv: egui::epaint::WHITE_UV,
                color: of(hue, sat),
            });
        }
    }
    let vertex = |ring: u32, segment: u32| 1 + (ring - 1) * SEGS + segment % SEGS;
    for segment in 0..SEGS {
        mesh.add_triangle(0, vertex(1, segment), vertex(1, segment + 1));
        for ring in 1..RINGS {
            mesh.add_triangle(
                vertex(ring, segment),
                vertex(ring + 1, segment),
                vertex(ring + 1, segment + 1),
            );
            mesh.add_triangle(
                vertex(ring, segment),
                vertex(ring + 1, segment + 1),
                vertex(ring, segment + 1),
            );
        }
    }
    let painter = ui.painter();
    painter.add(mesh);
    painter.circle_stroke(centre, radius, Stroke::new(1.0, LINE));
    if let Some((hue, sat)) = chosen {
        let marker = spot(centre, radius, hue, sat);
        painter.circle(marker, 9.0, of(hue, sat), Stroke::new(3.0, INK));
        painter.circle_stroke(marker, 11.0, Stroke::new(1.5, Color32::BLACK));
    }
    resp.interact_pointer_pos()
        .filter(|_| resp.dragged() || resp.clicked())
        .map(|pos| at(centre, radius, pos))
}

#[cfg(test)]
#[path = "../tests/colour.rs"]
mod tests;
