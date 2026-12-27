//! The line-up chart: the Gantt chart its rows of names, and what a tap on them does.

use lc_engine::tr;

use eframe::egui::{self, Color32, Rect, Sense, Stroke, Ui, Vec2};
use lc_engine::Engine;

use crate::App;
use lc_widgets::icons::{self, Icon};
use lc_widgets::theme::{self, AMBER, BRAND, CUE, GRP, INK, KEYHI, LINE, PANEL2, PROG};

use super::timeline::keep_in_view;
use super::*;

/// How much of a row opens or closes it, and how much of its end is the +.
const ARROW_WIDTH: f32 = 24.0;
const PLUS_WIDTH: f32 = 36.0;
/// Rows are a bit lower for the mouse of Studio than for fingers on the console.
const STUDIO_ROW: f32 = 30.0;
const TOUCH_ROW: f32 = 34.0;

impl App {
    pub(super) fn gantt(&mut self, ui: &mut Ui, engine: &mut Engine, rows: &[Row]) {
        let plan = engine.plan();
        let (start, end) = span(&plan);
        let pointer = ui.input(|input| input.pointer.hover_pos());
        let mut chart = Chart {
            row_height: if self.studio { STUDIO_ROW } else { TOUCH_ROW },
            app: self,
            engine,
            night_start: start,
            night: end - start,
            pointer: pointer.filter(|pointer| ui.clip_rect().contains(*pointer)),
            taps: ChartTaps::default(),
        };
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            // Names, always in view.
            ui.vertical(|ui| chart.names(ui, rows));
            chart.time_line(ui, rows, &plan);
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
pub(super) struct ChartTaps {
    /// Open or close this row.
    toggle: Option<String>,
    pub select: Option<FSel>,
    action: Option<Act>,
    /// A block was double-clicked in Studio: rename it.
    rename: Option<FSel>,
}

/// The Gantt chart while it is drawn: one row of names and one row of bars per line.
pub(super) struct Chart<'a> {
    pub app: &'a mut App,
    pub engine: &'a mut Engine,
    /// When the night starts (seconds after midnight), and how long it is.
    pub night_start: f64,
    pub night: f64,
    pub row_height: f32,
    /// Where the mouse is, when it is over the chart.
    pointer: Option<egui::Pos2>,
    pub taps: ChartTaps,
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

fn paint_names_heading(ui: &Ui, heading: Rect) {
    ui.interact(heading, ui.scope_id().with("names"), Sense::click());
    let painter = ui.painter();
    painter.rect_filled(heading, 0.0, theme::PANEL);
    painter.text(
        heading.left_center() + Vec2::new(8.0, 0.0),
        egui::Align2::LEFT_CENTER,
        tr("Line-up"),
        theme::head(13.0),
        theme::DIM,
    );
    painter.hline(heading.x_range(), heading.bottom(), Stroke::new(1.0, LINE));
}

/// How far a row's name is indented, by its level.
fn indent(row: &Row) -> f32 {
    6.0 + f32::from(row.lvl) * 14.0
}

impl Chart<'_> {
    /// The names column, under a heading that stays in view.
    fn names(&mut self, ui: &mut Ui, rows: &[Row]) {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        let size = Vec2::new(NAME_W, self.row_height);
        let (heading, _) = ui.allocate_exact_size(size, Sense::hover());
        for row in rows {
            self.name_row(ui, row);
        }
        paint_names_heading(ui, keep_in_view(ui, heading));
    }

    /// Amber for what plays now, a tint for the picked row, lighter under the pointer,
    /// and artists a bit lighter than their songs.
    pub(super) fn row_colour(&self, row: &Row, rect: Rect) -> Color32 {
        let under_pointer = self
            .pointer
            .is_some_and(|pointer| rect.y_range().contains(pointer.y));
        if row.now() {
            AMBER.gamma_multiply(0.18)
        } else if row.sel == self.app.lineup.sel {
            BRAND.gamma_multiply(0.18)
        } else if under_pointer {
            KEYHI
        } else if row.sel.level == Lv::Artist {
            PANEL2
        } else {
            Color32::TRANSPARENT
        }
    }

    /// One row of the names column: what it is, its name, and what a tap on it does.
    fn name_row(&mut self, ui: &mut Ui, row: &Row) {
        let (rect, resp) =
            ui.allocate_exact_size(Vec2::new(NAME_W, self.row_height), Sense::click());
        self.follow_the_playing_scene(ui, row, rect);
        self.follow_the_picked_row(ui, row, rect);
        self.paint_name_background(ui, row, rect);
        let text_left = self.paint_name_icons(ui, row, rect);
        let name = ui.painter().with_clip_rect(rect).text(
            rect.left_center() + Vec2::new(text_left, 0.0),
            egui::Align2::LEFT_CENTER,
            &row.label,
            egui::FontId::proportional(if row.lvl < 2 { 15.0 } else { 14.0 }),
            if row.now() { AMBER } else { INK },
        );
        paint_after_name(ui, row, rect, name);
        let plus = plus_of(row);
        if plus.is_some() {
            icons::paint(
                ui,
                egui::pos2(rect.right() - 18.0, rect.center().y),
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

    /// A row picked elsewhere (the project tree, Find) scrolls into view, once.
    fn follow_the_picked_row(&self, ui: &Ui, row: &Row, rect: Rect) {
        let picked = self.app.lineup.sel;
        if row.sel == picked
            && theme::follow(
                ui,
                "lineup-picked",
                (picked.level as u8, picked.artist, picked.song, picked.scene),
                ui.clip_rect().contains(rect.center()),
            )
        {
            ui.scroll_to_rect(rect, Some(egui::Align::Center));
        }
    }

    /// The row's colour, with an amber stripe for what plays now.
    fn paint_name_background(&self, ui: &Ui, row: &Row, rect: Rect) {
        let painter = ui.painter();
        painter.rect_filled(rect, 0.0, self.row_colour(row, rect));
        if row.now() {
            let stripe = Rect::from_min_size(rect.min, Vec2::new(4.0, rect.height()));
            painter.rect_filled(stripe, 0.0, AMBER);
        }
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
    pub(super) fn double_tapped(&mut self, row: &Row) {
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
            if let Some((action, _)) = plus.filter(|_| at > NAME_W - PLUS_WIDTH) {
                self.taps.select = Some(row.sel);
                self.taps.action = Some(action);
            } else if row.key.is_some() && at < indent(row) + ARROW_WIDTH {
                self.taps.toggle.clone_from(&row.key);
            } else {
                self.taps.select = Some(row.sel);
            }
        }
    }
}

/// After the name: what the scene does as small icons, and a "!" when something is
/// still to do.
fn paint_after_name(ui: &Ui, row: &Row, rect: Rect, name: Rect) {
    if let Some(summary) = &row.sum {
        let left = name.right() + 6.0;
        let right = rect.right() - 8.0;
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
