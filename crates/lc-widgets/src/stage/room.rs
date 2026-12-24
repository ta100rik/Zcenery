//! The room around the stage: the dark sky, the floor with its metre grid, walls and roof,
//! the haze in the air, and the colour the light spills on everything.

use super::*;

/// A dark venue (D92): a little blue above, black below.
pub(super) fn sky(painter: &egui::Painter, rect: Rect) {
    let mut sky = Mesh::default();
    sky.add_colored_rect(rect, Color32::from_rgb(2, 3, 4));
    for (i, vertex) in sky.vertices.iter_mut().enumerate() {
        if i < 2 {
            vertex.color = Color32::from_rgb(10, 13, 22);
        }
    }
    painter.add(Shape::mesh(sky));
}

/// The room's colours: the floor, its metre grid, and the walls.
struct RoomColours {
    floor: Color32,
    grid: Color32,
    wall: Color32,
}

/// A dark venue: a near-black floor with a faint grid.
const DARK_ROOM: RoomColours = RoomColours {
    floor: Color32::from_rgb(9, 11, 15),
    grid: Color32::from_rgb(0x1a, 0x21, 0x2d),
    wall: Color32::from_rgb(0x2a, 0x34, 0x48),
};

/// With the work light on, a clearly lit grey floor whose grid and walls stand out (Zyad,
/// 24 Dec: the floor was hard to see).
const LIT_ROOM: RoomColours = RoomColours {
    floor: Color32::from_rgb(52, 56, 64),
    grid: Color32::from_rgb(86, 94, 108),
    wall: Color32::from_rgb(120, 132, 152),
};

/// The floor of the room (D163) with its metre grid, its walls and roof as thin lines:
/// dark, or lit when the work light is on.
pub(super) fn room_lines(
    painter: &egui::Painter,
    cam: &Cam,
    room: &lc_model::Room,
    work_light: bool,
) {
    let colours = if work_light { &LIT_ROOM } else { &DARK_ROOM };
    let (hw, hd) = (room.width / 2.0, room.depth / 2.0);
    let floor = [
        [-hw, 0.0, -hd],
        [hw, 0.0, -hd],
        [hw, 0.0, hd],
        [-hw, 0.0, hd],
    ];
    let pts: Option<Vec<Pos2>> = floor
        .iter()
        .map(|corner| cam.project(*corner).map(|x| x.0))
        .collect();
    if let Some(pts) = pts {
        painter.add(Shape::convex_polygon(pts, colours.floor, Stroke::NONE));
    }
    let grid = Stroke::new(1.0, colours.grid);
    let (nx, nz) = (hw.floor() as i32, hd.floor() as i32);
    for i in -nx..=nx {
        let x = f64::from(i);
        seg(painter, cam, [x, 0.0, -hd], [x, 0.0, hd], grid);
    }
    for i in -nz..=nz {
        let z = f64::from(i);
        seg(painter, cam, [-hw, 0.0, z], [hw, 0.0, z], grid);
    }
    let wall = Stroke::new(1.0, colours.wall);
    let roof = Stroke::new(1.0, colours.wall.gamma_multiply(0.6));
    for i in 0..4 {
        let (start, end) = (floor[i], floor[(i + 1) % 4]);
        seg(painter, cam, start, end, wall);
        seg(
            painter,
            cam,
            [start[0], room.height, start[2]],
            [end[0], room.height, end[2]],
            roof,
        );
        seg(painter, cam, start, [start[0], room.height, start[2]], roof);
    }
}

/// A line between two points in the room, when both are in view.
pub(super) fn seg(painter: &egui::Painter, cam: &Cam, start: V3, end: V3, st: Stroke) {
    if let (Some((start_at, _)), Some((end_at, _))) = (cam.project(start), cam.project(end)) {
        painter.line_segment([start_at, end_at], st);
    }
}

/// How hazy it is: the hazers' and fog machines' output, or the Haze button.
pub(super) fn air(engine: &Engine) -> f32 {
    let haze = engine
        .show
        .fixtures
        .iter()
        .filter(|fixture| {
            engine
                .show
                .fixture_type(&fixture.kind)
                .is_some_and(|fixture_type| fixture_type.haze)
        })
        .map(|fixture| {
            engine
                .output
                .fixtures
                .get(&fixture.id)
                .map_or(0.0, |out| out.dim / 100.0)
        })
        .fold(if engine.output.haze { 1.0 } else { 0.0 }, f64::max);

    (0.3 + 0.7 * haze) as f32
}

/// Spill: decks, walls and people pick up some of the colour of the light on stage.
pub(super) struct Spill {
    sum: [f32; 3],
    n: f32,
}

impl Spill {
    pub(super) fn of(engine: &Engine) -> Self {
        let (mut sum, mut n) = ([0.0_f32; 3], 0.0_f32);
        for fixture in &engine.show.fixtures {
            if let Some(out) = engine
                .output
                .fixtures
                .get(&fixture.id)
                .filter(|out| out.dim > 0.5)
            {
                let colour = theme::light(out, 0.0);
                for (channel_sum, x) in sum.iter_mut().zip([colour.r(), colour.g(), colour.b()]) {
                    *channel_sum += f32::from(x);
                }
                n += 1.0;
            }
        }
        Self { sum, n }
    }

    pub(super) fn tint(&self, colour: Color32) -> Color32 {
        let (sum, n) = (self.sum, self.n);
        if n == 0.0 {
            return colour;
        }
        let tint = |i: usize, x: u8| (f32::from(x) + sum[i] / n * 0.22).min(255.0) as u8;
        Color32::from_rgb(
            tint(0, colour.r()),
            tint(1, colour.g()),
            tint(2, colour.b()),
        )
    }
}

impl Stage {
    /// Helps to read a flat view (D163): metres up the wall from the front and the side,
    /// and which side the audience is on.
    pub(super) fn marks(painter: &egui::Painter, cam: &Cam, room: &lc_model::Room, view: View) {
        let (half_width, half_depth) = (room.width / 2.0, room.depth / 2.0);
        let label = |point: V3, text: String, align: egui::Align2| {
            if let Some((at, _)) = cam.project(point) {
                painter.text(at, align, text, egui::FontId::proportional(11.0), DIM);
            }
        };
        if view != View::Top {
            // Every metre (every two in a high room), at the left wall.
            let edge = if view == View::Front {
                [-half_width, 0.0]
            } else {
                [0.0, half_depth]
            };
            let step = if room.height > 10.0 { 2 } else { 1 };
            for metre in (0..=room.height.floor() as i32).step_by(step) {
                let point = [edge[0], f64::from(metre), edge[1]];
                label(point, format!("{metre} m "), egui::Align2::RIGHT_CENTER);
            }
        }
        if view != View::Front {
            let align = if view == View::Top {
                egui::Align2::CENTER_TOP
            } else {
                egui::Align2::LEFT_BOTTOM
            };
            label([0.0, 0.0, half_depth], tr("Audience").to_owned(), align);
        }
    }

    /// The measured points and, with two, the line between them and its length (D166).
    pub(super) fn draw_measure(&self, painter: &egui::Painter, cam: &Cam) {
        let points: Vec<Pos2> = self
            .measure
            .iter()
            .filter_map(|point| cam.project(*point).map(|(at, _)| at))
            .collect();
        for at in &points {
            painter.circle_filled(*at, 5.0, theme::AMBER);
        }
        if let ([first, second], [from, to]) = (self.measure.as_slice(), points.as_slice()) {
            painter.line_segment([*from, *to], Stroke::new(2.5, theme::AMBER));
            let length = (0..3)
                .map(|axis| (second[axis] - first[axis]).powi(2))
                .sum::<f64>()
                .sqrt();
            let middle = from.lerp(*to, 0.5);
            let text = format!("{length:.2} m");
            let galley = painter.layout_no_wrap(text, theme::head(16.0), theme::BG);
            let plate = Rect::from_center_size(middle, galley.size() + Vec2::new(14.0, 8.0));
            painter.rect_filled(plate, 4.0, theme::AMBER);
            painter.galley(plate.min + Vec2::new(7.0, 4.0), galley, theme::BG);
        }
    }
}
