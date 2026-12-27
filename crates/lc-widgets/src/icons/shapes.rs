//! The icons that have no SVG file (close, the page arrows, stop, zoom, beat...), drawn as shapes.

use super::icon::Icon;
use super::widgets::draw;
use eframe::egui::{self, Color32, Pos2, Rect, Shape, Stroke, Ui, Vec2};

/// Paints an icon in a square around `c` with half-size `s`, in colour `col`.
pub fn paint(ui: &Ui, centre: Pos2, size: f32, icon: Icon, col: Color32) {
    let rect = Rect::from_center_size(centre, Vec2::splat(size * 2.0));
    if let Some(src) = icon.source() {
        // The colour wheel is the one icon that keeps its own colours.
        let tint = if icon == Icon::Colour {
            Color32::WHITE
        } else {
            col
        };
        draw(ui, rect, src, tint);
        return;
    }
    let painter = ui.painter();
    let at = |x: f32, y: f32| centre + Vec2::new(x * size, y * size);
    let st = Stroke::new((size / 5.0).max(1.5), col);
    match icon {
        Icon::Prev => {
            painter.add(Shape::convex_polygon(
                vec![at(0.6, -0.8), at(-0.7, 0.0), at(0.6, 0.8)],
                col,
                Stroke::NONE,
            ));
        }
        Icon::Next => {
            painter.add(Shape::convex_polygon(
                vec![at(-0.6, -0.8), at(0.7, 0.0), at(-0.6, 0.8)],
                col,
                Stroke::NONE,
            ));
        }
        Icon::FixPrev | Icon::FixNext => {
            let direction = if icon == Icon::FixNext { 1.0 } else { -1.0 };
            painter.line(
                vec![
                    at(-0.1 * direction, -0.7),
                    at(0.4 * direction, 0.0),
                    at(-0.1 * direction, 0.7),
                ],
                st,
            );
            painter.circle_filled(at(-0.6 * direction, 0.0), size * 0.28, col);
        }
        Icon::Down => {
            painter.add(Shape::convex_polygon(
                vec![at(-0.8, -0.6), at(0.8, -0.6), at(0.0, 0.7)],
                col,
                Stroke::NONE,
            ));
        }
        Icon::Stop => {
            painter.rect_filled(
                Rect::from_center_size(centre, Vec2::splat(size * 1.3)),
                size * 0.15,
                col,
            );
        }
        Icon::ZoomIn | Icon::ZoomOut => {
            painter.circle_stroke(at(-0.15, -0.15), size * 0.6, st);
            painter.line_segment([at(0.3, 0.3), at(0.85, 0.85)], st);
            painter.line_segment([at(-0.45, -0.15), at(0.15, -0.15)], st);
            if icon == Icon::ZoomIn {
                painter.line_segment([at(-0.15, -0.45), at(-0.15, 0.15)], st);
            }
        }
        Icon::ZoomFit => {
            painter.line_segment([at(-0.4, 0.0), at(0.4, 0.0)], st);
            for side in [-1.0, 1.0] {
                painter.line_segment([at(side * 0.9, -0.7), at(side * 0.9, 0.7)], st);
                painter.line_segment([at(side * 0.25, -0.3), at(side * 0.55, 0.0)], st);
                painter.line_segment([at(side * 0.55, 0.0), at(side * 0.25, 0.3)], st);
            }
        }
        Icon::Skip => {
            painter.add(Shape::convex_polygon(
                vec![at(-0.8, -0.8), at(0.4, 0.0), at(-0.8, 0.8)],
                col,
                Stroke::NONE,
            ));
            painter.rect_filled(Rect::from_min_max(at(0.5, -0.8), at(0.8, 0.8)), 0.0, col);
        }
        Icon::Copy => {
            let rect = |x0, y0, x1, y1| Rect::from_two_pos(at(x0, y0), at(x1, y1));
            painter.rect_stroke(
                rect(-0.7, -0.4, 0.3, 0.8),
                2.0,
                st,
                egui::StrokeKind::Middle,
            );
            painter.rect_stroke(
                rect(-0.3, -0.8, 0.7, 0.4),
                2.0,
                st,
                egui::StrokeKind::Middle,
            );
        }
        Icon::Measure => {
            // A ruler at a slant with its marks.
            let (from, to) = (at(-0.85, 0.45), at(0.85, -0.45));
            painter.line_segment([from, to], Stroke::new(st.width * 3.2, col));
            painter.line_segment(
                [from, to],
                Stroke::new(st.width * 1.6, Color32::BLACK.gamma_multiply(0.6)),
            );
            for mark in [-0.5_f32, -0.15, 0.2, 0.55] {
                let base = at(mark, -mark * 0.53);
                painter.line_segment([base, base + (at(0.0, -0.32) - at(0.0, 0.0))], st);
            }
        }
        Icon::Paste => {
            let rect = |x0, y0, x1, y1| Rect::from_two_pos(at(x0, y0), at(x1, y1));
            painter.rect_stroke(
                rect(-0.6, -0.6, 0.6, 0.85),
                2.0,
                st,
                egui::StrokeKind::Middle,
            );
            painter.rect_filled(rect(-0.25, -0.85, 0.25, -0.5), 1.0, col);
            painter.line_segment([at(-0.3, 0.0), at(0.3, 0.0)], st);
            painter.line_segment([at(-0.3, 0.4), at(0.3, 0.4)], st);
        }
        Icon::Wave => {
            // Two smooth waves, bold enough to read at 15 px.
            let pts: Vec<Pos2> = (0..=40)
                .map(|i| {
                    let x = i as f32 / 20.0 - 1.0;
                    at(x * 0.9, -(x * std::f32::consts::PI * 2.0).sin() * 0.5)
                })
                .collect();
            painter.add(Shape::line(pts, Stroke::new((size / 3.5).max(2.0), col)));
        }
        Icon::Beat => {
            painter.circle_filled(at(-0.3, 0.55), size * 0.3, col);
            painter.line_segment([at(0.0, 0.55), at(0.0, -0.8)], st);
            painter.line_segment([at(0.0, -0.8), at(0.6, -0.45)], st);
        }
        Icon::Shift | Icon::ShiftOnce | Icon::CapsLock => {
            let arrow = [
                (0.0, -0.85),
                (0.8, 0.05),
                (0.35, 0.05),
                (0.35, 0.6),
                (-0.35, 0.6),
                (-0.35, 0.05),
                (-0.8, 0.05),
            ];
            let points: Vec<Pos2> = arrow.iter().map(|&(x, y)| at(x, y)).collect();
            if icon == Icon::Shift {
                painter.add(Shape::closed_line(points, st));
            } else {
                painter.add(Shape::convex_polygon(
                    vec![at(0.0, -0.85), at(0.8, 0.05), at(-0.8, 0.05)],
                    col,
                    Stroke::NONE,
                ));
                painter.rect_filled(Rect::from_two_pos(at(-0.35, 0.0), at(0.35, 0.6)), 0.0, col);
            }
            if icon == Icon::CapsLock {
                painter.line_segment([at(-0.5, 0.85), at(0.5, 0.85)], st);
            }
        }
        Icon::Backspace => {
            let outline = [
                (-0.9, 0.0),
                (-0.4, -0.65),
                (0.85, -0.65),
                (0.85, 0.65),
                (-0.4, 0.65),
            ];
            let points: Vec<Pos2> = outline.iter().map(|&(x, y)| at(x, y)).collect();
            painter.add(Shape::closed_line(points, st));
            painter.line_segment([at(-0.05, -0.3), at(0.55, 0.3)], st);
            painter.line_segment([at(0.55, -0.3), at(-0.05, 0.3)], st);
        }
        Icon::Enter => {
            painter.add(Shape::line(
                vec![at(0.7, -0.7), at(0.7, 0.2), at(-0.5, 0.2)],
                st,
            ));
            painter.add(Shape::convex_polygon(
                vec![at(-0.9, 0.2), at(-0.45, -0.2), at(-0.45, 0.6)],
                col,
                Stroke::NONE,
            ));
        }
        Icon::HideKeyboard => {
            let board = Rect::from_two_pos(at(-0.85, -0.8), at(0.85, 0.2));
            painter.rect_stroke(board, 2.0, st, egui::StrokeKind::Middle);
            for row in [-0.5_f32, -0.2] {
                for column in [-0.5_f32, -0.17, 0.17, 0.5] {
                    painter.circle_filled(at(column, row), size * 0.07, col);
                }
            }
            painter.add(Shape::line(
                vec![at(-0.3, 0.45), at(0.0, 0.8), at(0.3, 0.45)],
                st,
            ));
        }
        Icon::OneHanded => {
            let board = Rect::from_two_pos(at(-0.1, -0.6), at(0.85, 0.6));
            painter.rect_stroke(board, 2.0, st, egui::StrokeKind::Middle);
            painter.add(Shape::line(
                vec![at(-0.45, -0.35), at(-0.85, 0.0), at(-0.45, 0.35)],
                st,
            ));
        }
        Icon::KeySize => {
            painter.line_segment([at(0.0, -0.8), at(0.0, 0.8)], st);
            painter.add(Shape::line(
                vec![at(-0.4, -0.4), at(0.0, -0.8), at(0.4, -0.4)],
                st,
            ));
            painter.add(Shape::line(
                vec![at(-0.4, 0.4), at(0.0, 0.8), at(0.4, 0.4)],
                st,
            ));
        }
        _ => {
            painter.line_segment([at(-0.6, -0.6), at(0.6, 0.6)], st);
            painter.line_segment([at(0.6, -0.6), at(-0.6, 0.6)], st);
        }
    }
}
