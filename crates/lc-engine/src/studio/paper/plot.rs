//! The light plot: the stage from above with every fixture, and a legend.

use super::page::{Page, fit};
use super::{BOTTOM, MARGIN, TOP, WIDTH, truss_name};
use crate::tr;
use lc_model::{Fixture, PieceKind, Show};

/// The width of the list of fixture types, on the right of the page.
const LEGEND: f64 = 190.0;

/// A piece of scenery on the floor plan, in metres: its corner (x, z), width and depth.
#[derive(Clone)]
struct FloorBox {
    area: [f64; 4],
    kind: PieceKind,
    /// A truss's name, to print next to it.
    name: String,
}

/// How metres on the floor become points on the page: x across, z towards the audience.
struct Scale {
    low: [f64; 2],
    offset: [f64; 2],
    per_metre: f64,
}

impl Scale {
    fn to_page(&self, x: f64, z: f64) -> [f64; 2] {
        [
            self.offset[0] + (x - self.low[0]) * self.per_metre,
            self.offset[1] + (z - self.low[1]) * self.per_metre,
        ]
    }
}

/// The stage from above, the audience at the bottom: scenery as boxes, every fixture as a
/// circle with its ID, a scale and a list of the types.
pub(super) fn plot(show: &Show) -> Page {
    let mut page = Page {
        title: tr("Lighting plot").into(),
        ..Page::default()
    };
    let drawing = [
        MARGIN,
        TOP,
        WIDTH - 2.0 * MARGIN - LEGEND,
        BOTTOM - TOP - 30.0,
    ];
    let boxes = floor_boxes(show);
    let spots = fixture_spots(show);
    let Some(scale) = scale_to_fit(&boxes, &spots, drawing) else {
        page.text(
            MARGIN,
            TOP + 10.0,
            11.0,
            false,
            tr("Nothing on the stage yet."),
        );
        return page;
    };
    draw_scenery(&mut page, &boxes, &scale);
    draw_fixtures(&mut page, &spots, &scale);
    draw_audience(&mut page, drawing);
    draw_ruler(&mut page, scale.per_metre);
    draw_legend(&mut page, show);
    page
}

/// Everything that stands or hangs, without the people.
fn floor_boxes(show: &Show) -> Vec<FloorBox> {
    show.scenery
        .iter()
        .filter(|piece| !matches!(piece.kind, PieceKind::Person))
        .map(|piece| {
            let [width, depth] = piece.footprint();
            FloorBox {
                area: [piece.x - width / 2.0, piece.z - depth / 2.0, width, depth],
                kind: piece.kind,
                name: if piece.kind == PieceKind::Truss {
                    truss_name(show, &piece.id)
                } else {
                    String::new()
                },
            }
        })
        .collect()
}

/// Every fixture with its place on the floor (x, z).
fn fixture_spots(show: &Show) -> Vec<(&Fixture, [f64; 2])> {
    show.fixtures
        .iter()
        .map(|fixture| {
            let at = show.position(fixture);
            (fixture, [at[0], at[2]])
        })
        .collect()
}

/// The scale that fits everything in the drawing area, centred; None for an empty stage.
fn scale_to_fit(
    boxes: &[FloorBox],
    spots: &[(&Fixture, [f64; 2])],
    drawing: [f64; 4],
) -> Option<Scale> {
    let mut low = [f64::MAX; 2];
    let mut high = [f64::MIN; 2];
    for FloorBox { area, .. } in boxes {
        low = [low[0].min(area[0]), low[1].min(area[1])];
        high = [
            high[0].max(area[0] + area[2]),
            high[1].max(area[1] + area[3]),
        ];
    }
    for (_, at) in spots {
        low = [low[0].min(at[0] - 0.5), low[1].min(at[1] - 0.5)];
        high = [high[0].max(at[0] + 0.5), high[1].max(at[1] + 0.5)];
    }
    if low[0] > high[0] {
        return None;
    }
    let per_metre = (drawing[2] / (high[0] - low[0])).min(drawing[3] / (high[1] - low[1]));
    let offset = [
        drawing[0] + (drawing[2] - (high[0] - low[0]) * per_metre) / 2.0,
        drawing[1] + (drawing[3] - (high[1] - low[1]) * per_metre) / 2.0,
    ];
    Some(Scale {
        low,
        offset,
        per_metre,
    })
}

/// Floors and walls light, trusses dark and drawn last: that's where the lamps hang.
fn draw_scenery(page: &mut Page, boxes: &[FloorBox], scale: &Scale) {
    let mut sorted = boxes.to_vec();
    sorted.sort_by_key(|floor_box| u8::from(matches!(floor_box.kind, PieceKind::Truss)));
    for FloorBox { area, kind, name } in &sorted {
        let corner = scale.to_page(area[0], area[1]);
        let size = [area[2] * scale.per_metre, area[3] * scale.per_metre];
        match kind {
            PieceKind::Truss => {
                page.grey(0.2, 0.55);
                page.rect(corner, size, true, true);
                page.grey(0.0, 0.25);
                page.text(
                    corner[0] + size[0] + 4.0,
                    corner[1] + size[1] / 2.0 + 3.0,
                    7.0,
                    false,
                    name,
                );
            }
            PieceKind::Deck | PieceKind::Stairs => {
                page.grey(0.55, 0.95);
                page.rect(corner, size, true, true);
            }
            _ => {
                page.grey(0.6, 0.88);
                page.rect(corner, size, true, true);
            }
        }
    }
}

/// Every fixture as a circle with its ID above it.
fn draw_fixtures(page: &mut Page, spots: &[(&Fixture, [f64; 2])], scale: &Scale) {
    for (fixture, at) in spots {
        let centre = scale.to_page(at[0], at[1]);
        page.grey(0.0, 1.0);
        page.circle(centre, 5.5);
        page.grey(0.0, 0.0);
        page.text_centre(
            centre[0],
            centre[1] - 8.0,
            7.0,
            true,
            &fixture.id.to_string(),
        );
    }
}

fn draw_audience(page: &mut Page, drawing: [f64; 4]) {
    page.grey(0.0, 0.3);
    page.text_centre(
        drawing[0] + drawing[2] / 2.0,
        BOTTOM - 6.0,
        10.0,
        true,
        tr("Audience"),
    );
}

/// A ruler of a metre or more, at least 40 points long.
fn draw_ruler(page: &mut Page, per_metre: f64) {
    let metres = [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .find(|metres| metres * per_metre >= 40.0)
        .unwrap_or(10.0);
    let end = MARGIN + metres * per_metre;
    page.grey(0.0, 0.0);
    page.line([MARGIN, BOTTOM - 10.0], [end, BOTTOM - 10.0], 1.5);
    page.line([MARGIN, BOTTOM - 14.0], [MARGIN, BOTTOM - 6.0], 1.0);
    page.line([end, BOTTOM - 14.0], [end, BOTTOM - 6.0], 1.0);
    page.text(end + 6.0, BOTTOM - 7.0, 8.0, false, &format!("{metres} m"));
}

/// The fixture types, how many of each and their IDs.
fn draw_legend(page: &mut Page, show: &Show) {
    let x = WIDTH - MARGIN - LEGEND + 16.0;
    let mut y = TOP + 4.0;
    page.text(x, y, 10.0, true, tr("Fixtures"));
    y += 16.0;
    for (name, mut ids) in ids_per_type(show) {
        if y > BOTTOM - 30.0 {
            break;
        }
        ids.sort_unstable();
        page.text(
            x,
            y,
            8.0,
            true,
            &fit(&format!("{}× {name}", ids.len()), LEGEND - 20.0, 8.0, true),
        );
        y += 11.0;
        let list = ids
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        page.text(x, y, 7.5, false, &fit(&list, LEGEND - 20.0, 7.5, false));
        y += 15.0;
    }
}

/// The fixture numbers per type name, in the order the types first appear.
fn ids_per_type(show: &Show) -> Vec<(String, Vec<u32>)> {
    let mut types: Vec<(String, Vec<u32>)> = Vec::new();
    for fixture in &show.fixtures {
        let name = show
            .fixture_type(&fixture.kind)
            .map_or_else(|| fixture.kind.clone(), |kind| kind.name.clone());
        match types.iter_mut().find(|(known, _)| *known == name) {
            Some((_, ids)) => ids.push(fixture.id),
            None => types.push((name, vec![fixture.id])),
        }
    }
    types
}
