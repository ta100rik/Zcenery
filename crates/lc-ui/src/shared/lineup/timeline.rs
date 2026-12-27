//! The right side of the line-up chart: the times, and the bars along the time line.

use super::chart::Chart;
use super::drag::{Drag, drop_bar, landing_text};
use super::*;
use eframe::egui::{CursorIcon, FontId, Rect, Response, Sense, Stroke, Vec2};
use lc_engine::Phase;
use lc_widgets::theme::{AMBER, DIM, INK, LINE, PANEL};
use std::ops::RangeInclusive;

/// Free room above and below a bar in its row.
const BAR_MARGIN: f32 = 4.0;
/// Free room left and right of the text in a bar.
const TEXT_MARGIN: f32 = 6.0;
/// The grip and the text need this much of a bar that can be dragged.
const GRIP_WIDTH: f32 = 7.0;

impl Chart<'_> {
    /// The times and every row of bars, in their own sideways scroll area.
    pub(super) fn time_line(&mut self, ui: &mut Ui, rows: &[Row], plan: &[lc_engine::Plan]) {
        // A jump past the end of the old time line must not spring back.
        ui.spacing_mut().scroll.kinetic.rubber_band = false;
        let mut area = egui::ScrollArea::horizontal().id_salt("gtime");
        if let Some(offset) = self.app.lineup.view.jump_now() {
            ui.ctx().request_repaint();
            area = area.horizontal_scroll_offset(offset);
        }
        let drawn = area.show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.vertical(|ui| {
                let heading = self.allocate_time_row(ui);
                let mut bottom = heading.bottom();
                for (row_index, row) in rows.iter().enumerate() {
                    bottom = self.bar_row(ui, row_index, row);
                }
                self.time_heading(ui, heading);
                self.song_playhead(ui, plan, heading.top()..=bottom);
            });
        });
        let view = &mut self.app.lineup.view;
        view.drawn(drawn.inner_rect.width(), drawn.state.unclamped_offset().x);
        zoom_with_wheel_or_pinch(ui, view, drawn.inner_rect);
    }

    fn allocate_time_row(&self, ui: &mut Ui) -> Rect {
        let width = self.app.lineup.view.line_width(self.night);
        let size = Vec2::new(width, self.row_height);
        ui.allocate_exact_size(size, Sense::hover()).0
    }

    /// The times above the bars: hours into the night, from 0 h (D119), not the clock.
    /// They stay in view while the rows scroll.
    fn time_heading(&self, ui: &Ui, heading: Rect) {
        let heading = keep_in_view(ui, heading);
        ui.interact(heading, ui.scope_id().with("times"), Sense::click());
        let painter = ui
            .painter()
            .with_clip_rect(heading.intersect(ui.clip_rect()));
        painter.rect_filled(heading, 0.0, PANEL);
        for (x, time) in self.visible_ticks(ui, heading) {
            painter.text(
                egui::pos2(x + 4.0, heading.center().y),
                egui::Align2::LEFT_CENTER,
                hours_in(time),
                FontId::monospace(11.0),
                DIM,
            );
            let tick = heading.bottom() - 6.0..=heading.bottom();
            painter.vline(x, tick, Stroke::new(1.0, DIM));
        }
        painter.hline(heading.x_range(), heading.bottom(), Stroke::new(1.0, LINE));
    }

    /// Where on screen the labelled times are, and those times.
    fn visible_ticks(&self, ui: &Ui, row: Rect) -> impl Iterator<Item = (f32, f64)> + use<> {
        let view = self.app.lineup.view;
        let clip = ui.clip_rect();
        view.ticks(clip.left() - row.left(), clip.right() - row.left())
            .map(move |time| (row.left() + view.x(time), time))
    }

    /// One row of bars; gives its bottom edge.
    fn bar_row(&mut self, ui: &mut Ui, row_index: usize, row: &Row) -> f32 {
        let row_rect = self.allocate_time_row(ui);
        if !ui.is_rect_visible(row_rect) {
            return row_rect.bottom();
        }
        let painter = ui
            .painter()
            .with_clip_rect(row_rect.intersect(ui.clip_rect()));
        painter.rect_filled(row_rect, 0.0, self.row_colour(row, row_rect));
        for (x, _) in self.visible_ticks(ui, row_rect) {
            painter.vline(
                x,
                row_rect.y_range(),
                Stroke::new(1.0, LINE.gamma_multiply(0.6)),
            );
        }
        for (bar_index, bar) in row.bars.iter().enumerate() {
            let id = ui.scope_id().with(("gb", row_index, bar_index));
            self.bar(ui, row, bar, (row_rect, id));
        }
        row_rect.bottom()
    }

    /// One bar: drawn where its times are (moved along while it is dragged), tapped to
    /// select its row, dragged to move it.
    fn bar(&mut self, ui: &Ui, row: &Row, bar: &Bar, (row_rect, id): (Rect, egui::Id)) {
        let bar_rect = self.bar_rect(bar, row_rect);
        let sense = if bar.drag.is_some() {
            Sense::click_and_drag()
        } else {
            Sense::click()
        };
        let resp = ui.interact(bar_rect, id, sense);
        let edge = self.bar_edge(row, bar, &resp);
        let painter = ui
            .painter()
            .with_clip_rect(row_rect.intersect(ui.clip_rect()));
        paint_bar(&painter, bar, bar_rect, edge);
        if resp.double_clicked() {
            self.double_tapped(row);
        } else if resp.clicked() {
            self.taps.select = Some(row.sel);
        }
        if let Some(drag) = bar.drag {
            self.drag_bar(drag, resp);
        }
    }

    fn bar_rect(&self, bar: &Bar, row: Rect) -> Rect {
        let view = self.app.lineup.view;
        let dragged_by = match (bar.drag, self.app.lineup.drag) {
            (Some(drag), Some((dragging, offset))) if drag == dragging => offset,
            _ => 0.0,
        };
        let left = view.x(bar.t0 - self.night_start);
        let right = view.x(bar.t1 - self.night_start).max(left + 4.0);
        let start = row.left() + dragged_by;
        Rect::from_x_y_ranges(
            start + left..=start + right,
            row.top() + BAR_MARGIN..=row.bottom() - BAR_MARGIN,
        )
    }

    /// Amber around what plays, white around what is picked, and thin under the pointer.
    fn bar_edge(&self, row: &Row, bar: &Bar, resp: &Response) -> Stroke {
        if bar.now {
            Stroke::new(2.0, AMBER)
        } else if row.sel == self.app.lineup.sel && row.sel.level != Lv::Zhow {
            Stroke::new(2.0, INK)
        } else if resp.hovered() {
            Stroke::new(1.0, INK)
        } else {
            Stroke::NONE
        }
    }

    /// Dragging a bar moves it along and says where it lands; letting go puts it there.
    fn drag_bar(&mut self, drag: Drag, resp: Response) {
        let resp = resp
            .on_hover_cursor(CursorIcon::Grab)
            .on_hover_text(match drag {
                Drag::Artist(_) => tr("Drag to move the start time (5 minutes)"),
                Drag::Scene(..) => tr("Drag to move it in the song"),
            });
        let lineup = &mut self.app.lineup;
        let mut offset = lineup
            .drag
            .filter(|dragging| dragging.0 == drag)
            .map_or(0.0, |dragging| dragging.1);
        if resp.dragged() {
            offset += resp.drag_delta().x;
            lineup.drag = Some((drag, offset));
            resp.ctx.set_cursor_icon(CursorIcon::Grabbing);
            if let Some(landing) = landing_text(self.engine, drag, lineup.view.seconds(offset)) {
                let text = RichText::new(landing).font(theme::head(16.0));
                resp.show_tooltip_ui(|ui| {
                    ui.add(egui::Label::new(text).extend());
                });
            }
        }
        if resp.drag_stopped() {
            lineup.drag = None;
            drop_bar(self.engine, drag, lineup.view.seconds(offset));
        }
    }

    /// A line with a small flag where the playing song is now.
    fn song_playhead(&self, ui: &Ui, plan: &[lc_engine::Plan], height: RangeInclusive<f32>) {
        let playing = self.engine.lineup.play.as_ref();
        let Some(play) = playing.filter(|play| matches!(play.phase, Phase::Song)) else {
            return;
        };
        let planned = plan
            .get(play.artist)
            .and_then(|artist| artist.songs.get(play.song));
        let Some(timing) = planned else { return };
        let time = timing.0 - self.night_start + play.sec;
        let x = ui.min_rect().left() + self.app.lineup.view.x(time);
        let top = height.start().max(ui.clip_rect().top());
        let painter = ui.painter();
        painter.vline(x, height, Stroke::new(2.0, AMBER));
        painter.add(egui::Shape::convex_polygon(
            vec![
                egui::pos2(x - 6.0, top),
                egui::pos2(x + 6.0, top),
                egui::pos2(x, top + 8.0),
            ],
            AMBER,
            Stroke::NONE,
        ));
    }
}

/// A heading moves down with the view, so it stays above the rows that scroll.
pub(super) fn keep_in_view(ui: &Ui, heading: Rect) -> Rect {
    let top = heading.top().max(ui.clip_rect().top());
    Rect::from_min_size(egui::pos2(heading.left(), top), heading.size())
}

/// Ctrl and the wheel, or two fingers, zoom the time line around the pointer.
fn zoom_with_wheel_or_pinch(ui: &Ui, view: &mut axis::TimeView, area: Rect) {
    let (pointer, factor) = ui.input(|input| (input.pointer.hover_pos(), input.zoom_delta()));
    if let Some(pointer) = pointer.filter(|pointer| area.contains(*pointer))
        && (factor - 1.0).abs() > f32::EPSILON
    {
        view.zoom_by(factor, pointer.x - area.left());
        ui.ctx().request_repaint();
    }
}

/// The bar itself: its colour, its edge, a grip when it can be dragged, and its text.
fn paint_bar(painter: &egui::Painter, bar: &Bar, bar_rect: Rect, edge: Stroke) {
    painter.rect(bar_rect, 5.0, bar.fill, edge, egui::StrokeKind::Inside);
    let ink = theme::ink_on(bar.fill);
    let mut left = bar_rect.left() + TEXT_MARGIN;
    if bar.drag.is_some() && bar_rect.width() > 2.0 * GRIP_WIDTH {
        paint_grip(painter, bar_rect, ink);
        left += GRIP_WIDTH;
    }
    let room = bar_rect.right() - TEXT_MARGIN - left;
    let texts = [format!("{}{}", bar.text, bar.more), bar.text.clone()];
    let fitting = texts
        .into_iter()
        .map(|text| painter.layout_no_wrap(text, FontId::proportional(12.0), ink))
        .find(|text| text.size().x <= room);
    if let Some(text) = fitting {
        let top = bar_rect.center().y - text.size().y / 2.0;
        painter.galley(egui::pos2(left, top), text, ink);
    }
}

/// Two short lines: this bar can be dragged.
fn paint_grip(painter: &egui::Painter, bar: Rect, ink: Color32) {
    let height = bar.center().y - 5.0..=bar.center().y + 5.0;
    for x in [bar.left() + 5.0, bar.left() + 8.0] {
        painter.vline(x, height.clone(), Stroke::new(1.0, ink.gamma_multiply(0.6)));
    }
}
