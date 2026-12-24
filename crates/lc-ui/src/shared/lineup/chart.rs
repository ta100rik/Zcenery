//! The line-up chart: the Gantt chart that draws the rows and drags their bars.

use lc_engine::tr;

use eframe::egui::{self, Color32, Rect, Sense, Stroke, Ui, Vec2};
use lc_engine::{Engine, Phase};
use std::ops::RangeInclusive;

use crate::App;
use lc_widgets::icons::{self, Icon};
use lc_widgets::theme::{self, AMBER, BRAND, CUE, GRP, INK, LINE, PROG};

use super::*;

impl App {
    pub(super) fn gantt(&mut self, ui: &mut Ui, engine: &mut Engine, rows: &[Row]) {
        let plan = engine.plan();
        let (start, end) = span(&plan);
        let axis = TimeAxis {
            start,
            end,
            zoom: self.lineup.zoom,
        };
        let mut chart = Chart {
            app: self,
            engine,
            axis,
            taps: ChartTaps::default(),
        };
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            // Names, always in view.
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                names_heading(ui);
                for row in rows {
                    chart.name_row(ui, row);
                }
            });
            // Bars, along the time line.
            egui::ScrollArea::horizontal()
                .id_salt("gtime")
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;
                        let heading = chart.time_heading(ui);
                        let mut bottom = heading.bottom();
                        for (row_index, row) in rows.iter().enumerate() {
                            bottom = chart.bar_row(ui, row_index, row);
                        }
                        let height = heading.top()..=bottom;
                        chart.song_playhead(ui, &plan, height);
                    });
                });
        });
        let Chart {
            app, engine, taps, ..
        } = chart;
        app.apply_chart_taps(engine, taps);
    }

    fn apply_chart_taps(&mut self, engine: &mut Engine, taps: ChartTaps) {
        if let Some(key) = taps.toggle
            && !self.lineup.open.remove(&key)
        {
            self.lineup.open.insert(key);
        }
        if let Some(selection) = taps.select {
            self.lineup.sel = selection;
            self.confirm = None;
        }
        if let Some(action) = taps.action {
            self.act(engine, action);
        }
        if let Some(named) = taps.rename.and_then(FSel::named) {
            self.open_rename(named, engine);
        }
    }
}

/// What the taps on the chart ask for; done after the chart is drawn.
#[derive(Default)]
struct ChartTaps {
    /// Open or close this row.
    toggle: Option<String>,
    select: Option<FSel>,
    action: Option<Act>,
    /// A block was double-clicked in Studio: rename it.
    rename: Option<FSel>,
}

/// Where a time is on the chart: the night from `start` to `end`, in seconds.
#[derive(Clone, Copy)]
struct TimeAxis {
    start: f64,
    end: f64,
    /// Points on screen per minute.
    zoom: f32,
}

impl TimeAxis {
    /// The distance of a time from the left edge of the chart.
    fn x(self, time: f64) -> f32 {
        ((time - self.start) as f32).mul_add(self.points_per_second(), 10.0)
    }

    fn width(self) -> f32 {
        ((self.end - self.start) as f32).mul_add(self.points_per_second(), 40.0)
    }

    fn points_per_second(self) -> f32 {
        self.zoom / 60.0
    }

    /// The seconds between two labels of the heading: fewer labels when zoomed out.
    fn label_step(self) -> f64 {
        if self.zoom >= 40.0 {
            120.0
        } else if self.zoom >= 16.0 {
            300.0
        } else if self.zoom >= 8.0 {
            900.0
        } else {
            1800.0
        }
    }
}

/// The Gantt chart while it is drawn: one row of names and one row of bars per line.
struct Chart<'a> {
    app: &'a mut App,
    engine: &'a mut Engine,
    axis: TimeAxis,
    taps: ChartTaps,
}

fn names_heading(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(NAME_W, ROW_H), Sense::hover());
    ui.painter().text(
        rect.left_center() + Vec2::new(8.0, 0.0),
        egui::Align2::LEFT_CENTER,
        tr("Event"),
        theme::head(14.0),
        INK,
    );
}

/// The + on the right of the event, an artist and a song: add an artist, a song, or
/// store the programmer as a scene in that song.
fn plus_of(row: &Row) -> Option<(Act, &'static str)> {
    match row.sel.level {
        Lv::Zhow => Some((Act::Artist, tr("Add an artist"))),
        Lv::Artist => Some((Act::Song(row.sel.artist), tr("Add a song"))),
        Lv::Song => Some((Act::Store, tr("Store the programmer as a scene here"))),
        _ => None,
    }
}

/// How far a row's name is indented, by its level.
fn indent(row: &Row) -> f32 {
    6.0 + f32::from(row.lvl) * 14.0
}

impl Chart<'_> {
    /// One row of the names column: what it is, its name, and what a tap on it does.
    fn name_row(&mut self, ui: &mut Ui, row: &Row) {
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(NAME_W, ROW_H), Sense::click());
        self.follow_the_playing_scene(ui, row, rect);
        self.paint_name_background(ui, row, rect);
        let text_left = self.paint_name_icons(ui, row, rect);
        let name = ui.painter().with_clip_rect(rect).text(
            rect.left_center() + Vec2::new(text_left, 0.0),
            egui::Align2::LEFT_CENTER,
            &row.label,
            egui::FontId::proportional(if row.lvl < 2 { 15.0 } else { 13.0 }),
            if row.now() { AMBER } else { INK },
        );
        paint_after_name(ui, row, rect, name);
        let plus = plus_of(row);
        if plus.is_some() {
            icons::paint(
                ui,
                egui::pos2(rect.right() - 14.0, rect.center().y),
                6.0,
                Icon::Add,
                if resp.hovered() { BRAND } else { theme::DIM },
            );
        }
        self.name_tapped(row, rect, &resp, plus);
        if row.warn {
            resp.on_hover_text(tr("Own fixtures still to place"));
        } else if row.sel.level == Lv::Song {
            resp.on_hover_text(tr("Double-tap: play this song · + stores a scene in it"));
        } else if let Some((_, tip)) = plus {
            resp.on_hover_text(format!("+ on the right: {}", tip.to_lowercase()));
        }
    }

    /// The scene that starts playing scrolls into view, once (D123).
    fn follow_the_playing_scene(&self, ui: &Ui, row: &Row, rect: Rect) {
        if row.now()
            && row.sel.level == Lv::Scene
            && theme::follow(
                ui,
                "lineup",
                self.engine.playing(),
                ui.clip_rect().contains(rect.center()),
            )
        {
            ui.scroll_to_rect(rect, Some(egui::Align::Center));
        }
    }

    /// Amber with a stripe for what plays now, a tint for the selected row, a line below.
    fn paint_name_background(&self, ui: &Ui, row: &Row, rect: Rect) {
        let painter = ui.painter().with_clip_rect(rect);
        if row.now() {
            painter.rect_filled(rect, 0.0, AMBER.gamma_multiply(0.22));
            painter.rect_filled(
                Rect::from_min_size(rect.min, Vec2::new(4.0, rect.height())),
                0.0,
                AMBER,
            );
        } else if row.sel == self.app.lineup.sel {
            painter.rect_filled(rect, 0.0, BRAND.gamma_multiply(0.18));
        }
        painter.hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, LINE));
    }

    /// The open/closed arrow (or Go for the playing scene) and the icon of what the row
    /// is. Gives where the name starts.
    fn paint_name_icons(&self, ui: &Ui, row: &Row, rect: Rect) -> f32 {
        let indent = indent(row);
        let arrow_at = rect.left_center() + Vec2::new(indent + 5.0, 0.0);
        if let Some(key) = &row.key {
            let arrow = if self.app.lineup.open.contains(key) {
                Icon::Down
            } else {
                Icon::Next
            };
            icons::paint(ui, arrow_at, 5.0, arrow, theme::DIM);
        }
        if row.now() && row.key.is_none() {
            icons::paint(ui, arrow_at, 5.0, Icon::Go, AMBER);
        }
        // What the row is (D137): an artist, a song (a note) or a scene (a stage).
        let kind = match row.sel.level {
            Lv::Artist => Some((Icon::Artist, BRAND)),
            Lv::Song => Some((Icon::Song, GRP)),
            Lv::Scene => Some((Icon::Scene, CUE)),
            _ => None,
        };
        let mut text_left = indent + 16.0;
        if let Some((icon, colour)) = kind {
            icons::paint(
                ui,
                rect.left_center() + Vec2::new(text_left + 7.0, 0.0),
                7.0,
                icon,
                colour,
            );
            text_left += 19.0;
        }
        text_left
    }

    /// A double tap renames the block in Studio (Zyad, 24 Dec; the play button plays),
    /// and on the console plays a song.
    fn double_tapped(&mut self, row: &Row) {
        if self.app.studio {
            self.taps.select = Some(row.sel);
            self.taps.rename = Some(row.sel);
        } else if row.sel.level == Lv::Song {
            self.taps.action = Some(Act::Play(row.sel.artist, row.sel.song));
        }
    }

    /// A double tap renames or plays (see `double_tapped`); a tap on the + does its action,
    /// on the arrow opens or closes the row, anywhere else selects it.
    fn name_tapped(
        &mut self,
        row: &Row,
        rect: Rect,
        resp: &egui::Response,
        plus: Option<(Act, &'static str)>,
    ) {
        if resp.double_clicked() {
            self.double_tapped(row);
        } else if resp.clicked() {
            let at = resp
                .interact_pointer_pos()
                .map_or(0.0, |pos| pos.x - rect.left());
            if let Some((action, _)) = plus.filter(|_| at > NAME_W - 28.0) {
                self.taps.select = Some(row.sel);
                self.taps.action = Some(action);
            } else if row.key.is_some() && at < indent(row) + 16.0 {
                self.taps.toggle.clone_from(&row.key);
            } else {
                self.taps.select = Some(row.sel);
            }
        }
    }

    /// The times above the bars: hours into the night, from 0 h (D119), not the clock.
    fn time_heading(&self, ui: &mut Ui) -> Rect {
        let axis = self.axis;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(axis.width(), ROW_H), Sense::hover());
        let painter = ui.painter().with_clip_rect(rect);
        let mut time = axis.start;
        while time <= axis.end {
            painter.text(
                egui::pos2(rect.left() + axis.x(time), rect.center().y),
                egui::Align2::LEFT_CENTER,
                hours_in(time - axis.start),
                egui::FontId::monospace(11.0),
                theme::DIM,
            );
            time += axis.label_step();
        }
        rect
    }

    /// One row of bars; gives its bottom edge.
    fn bar_row(&mut self, ui: &mut Ui, row_index: usize, row: &Row) -> f32 {
        let (row_rect, _) =
            ui.allocate_exact_size(Vec2::new(self.axis.width(), ROW_H), Sense::hover());
        let painter = ui.painter().with_clip_rect(row_rect);
        if row.now() {
            painter.rect_filled(row_rect, 0.0, AMBER.gamma_multiply(0.12));
        } else if row.sel == self.app.lineup.sel {
            painter.rect_filled(row_rect, 0.0, BRAND.gamma_multiply(0.10));
        }
        painter.hline(
            row_rect.x_range(),
            row_rect.bottom(),
            Stroke::new(1.0, LINE),
        );
        for (bar_index, bar) in row.bars.iter().enumerate() {
            let id = ui.scope_id().with(("gb", row_index, bar_index));
            self.bar(ui, row, bar, (row_rect, id));
        }
        row_rect.bottom()
    }

    /// One bar: drawn where its times are (moved along while it is dragged), tapped to
    /// select its row, dragged to move it.
    fn bar(&mut self, ui: &Ui, row: &Row, bar: &Bar, (row_rect, id): (Rect, egui::Id)) {
        let axis = self.axis;
        let dragged_by = match (bar.drag, self.app.lineup.drag) {
            (Some(drag), Some((dragging, offset))) if drag == dragging => offset,
            _ => 0.0,
        };
        let bar_rect = Rect::from_min_max(
            egui::pos2(
                row_rect.left() + axis.x(bar.t0) + dragged_by,
                row_rect.top() + 5.0,
            ),
            egui::pos2(
                row_rect.left() + axis.x(bar.t1).max(axis.x(bar.t0) + 4.0) + dragged_by,
                row_rect.bottom() - 5.0,
            ),
        );
        let sense = if bar.drag.is_some() {
            Sense::click_and_drag()
        } else {
            Sense::click()
        };
        let resp = ui.interact(bar_rect, id, sense);
        paint_bar(&ui.painter().with_clip_rect(row_rect), row, bar, bar_rect);
        if resp.double_clicked() {
            self.double_tapped(row);
        } else if resp.clicked() {
            self.taps.select = Some(row.sel);
        }
        if let Some(drag) = bar.drag {
            self.drag_bar(drag, resp);
        }
    }

    /// Dragging a bar moves it along; letting go puts it at its new time.
    fn drag_bar(&mut self, drag: Drag, resp: egui::Response) {
        let resp = resp.on_hover_text(match drag {
            Drag::Artist(_) => tr("Drag to move the start time (5 minutes)"),
            Drag::Scene(..) => tr("Drag to move it in the song"),
        });
        let lineup = &mut self.app.lineup;
        if resp.dragged() {
            let offset = lineup
                .drag
                .filter(|dragging| dragging.0 == drag)
                .map_or(0.0, |dragging| dragging.1);
            lineup.drag = Some((drag, offset + resp.drag_delta().x));
        }
        if resp.drag_stopped() {
            let offset = lineup.drag.take().map_or(0.0, |dragging| dragging.1);
            let seconds = f64::from(offset / self.axis.points_per_second());
            drop_bar(self.engine, drag, seconds);
        }
    }

    /// A line where the playing song is now.
    fn song_playhead(&self, ui: &Ui, plan: &[lc_engine::Plan], height: RangeInclusive<f32>) {
        if let Some(play) = self
            .engine
            .lineup
            .play
            .as_ref()
            .filter(|play| matches!(play.phase, Phase::Song))
            && let Some(timing) = plan
                .get(play.artist)
                .and_then(|artist_plan| artist_plan.songs.get(play.song))
        {
            let x = ui.min_rect().left() + self.axis.x(timing.0 + play.sec);
            ui.painter().vline(x, height, Stroke::new(2.0, AMBER));
        }
    }
}

/// After the name: what the scene does as small icons, and a "!" when something is
/// still to do.
fn paint_after_name(ui: &Ui, row: &Row, rect: Rect, name: Rect) {
    if let Some(summary) = &row.sum {
        let left = name.right() + 6.0;
        let right = rect.right() - 4.0;
        if right - left > 15.0 {
            icons::scene_summary_in(
                ui,
                Rect::from_min_max(
                    egui::pos2(left, rect.center().y - 7.5),
                    egui::pos2(right, rect.center().y + 7.5),
                ),
                summary,
                14.0,
                theme::DIM,
            );
        }
    }
    if row.warn {
        ui.painter().with_clip_rect(rect).text(
            name.right_center() + Vec2::new(6.0, 0.0),
            egui::Align2::LEFT_CENTER,
            "!",
            theme::head(15.0),
            PROG,
        );
    }
}

/// The bar itself: its colour, an amber edge when it plays now, and its text when it fits.
fn paint_bar(painter: &egui::Painter, row: &Row, bar: &Bar, bar_rect: Rect) {
    let fill = if row.lvl == 0 {
        bar.fill
    } else {
        bar.fill.gamma_multiply(0.8)
    };
    let edge = if bar.now {
        Stroke::new(2.0, AMBER)
    } else {
        Stroke::new(0.0, Color32::TRANSPARENT)
    };
    painter.rect(bar_rect, 4.0, fill, edge, egui::StrokeKind::Inside);
    if !bar.text.is_empty() && bar_rect.width() > 24.0 {
        painter.with_clip_rect(bar_rect).text(
            bar_rect.left_center() + Vec2::new(5.0, 0.0),
            egui::Align2::LEFT_CENTER,
            &bar.text,
            egui::FontId::proportional(11.0),
            theme::BG,
        );
    }
}
