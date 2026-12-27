//! Screen 1 (the laptop's own screen) is the show screen: it always shows what is happening
//! (the stage, what plays now). Screen 2 is where you work (D77).
//! Status bar, tabs, the 3D stage, the line-up and the other views, the Now panel, and the
//! command line.

use eframe::egui::{self, Color32, Frame, Margin, RichText, Stroke, Ui, Vec2};
use lc_engine::Engine;
use lc_engine::tr;
use lc_engine::tx;
use lc_model::{ATTRIBUTES, Attribute, GROUP_CATS};

use crate::{App, Dialog, Mode, View};
use lc_widgets::icons::{self, Icon};
use lc_widgets::theme::{self, BRAND, CUE, DIM, GRP, INK, LINE, PROG, SKY, btn, chip, dim, mono};

mod fixtures;
mod now;
mod outputs;

use now::{check_panel, cmd_line, now};

/// The tabs of screen 1. A show is scenes in the line-up (D111); the
/// Fixtures tab only in Scenery, where the rig is made.
pub(crate) const VIEWS: [(View, &str, Icon); 6] = [
    (View::Stage, tx("3D stage"), Icon::Stage),
    (View::Lineup, tx("Line-up"), Icon::Artist),
    (View::Fixtures, tx("Fixtures"), Icon::Lights),
    (View::Outputs, tx("Outputs"), Icon::Outputs),
    (View::Plan, tx("Power & DMX"), Icon::Power),
    (View::Palettes, tx("Palettes"), Icon::Colour),
];

impl App {
    pub(crate) fn screen1(&mut self, ui: &mut Ui, engine: &mut Engine) {
        // Studio's workspace has its own menu and toolbar, and no Now panel: nothing plays (D181).
        let workspace = self.workspace_on();
        if !workspace {
            self.top_bar_panel(ui, engine);
        }
        // Studio's calm workspace: the Cmd line only while a command is typed.
        if !self.calm_on() || !engine.programmer.command_line.is_empty() {
            command_line_panel(ui, engine, !workspace);
        }
        if !workspace {
            now_panel(ui, engine);
        }
        self.tabs_panel(ui, engine);
        egui::CentralPanel::default()
            .frame(Frame::new().fill(theme::PANEL).inner_margin(10))
            .show(ui, |ui| self.picked_view(ui, engine));
    }

    /// The bar with the modes, under the LED strip of the brand (red in Live).
    fn top_bar_panel(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let live = self.mode == Mode::Live;
        let frame = Frame::new()
            .fill(Color32::BLACK)
            .inner_margin(Margin::symmetric(12, 6));
        egui::Panel::top("bar").frame(frame).show(ui, |ui| {
            let bar = ui.max_rect();
            let strip = egui::Rect::from_min_size(
                bar.left_top() - Vec2::new(12.0, 6.0),
                Vec2::new(bar.width() + 24.0, 3.0),
            );
            theme::led(ui, strip, live.then_some(PROG));
            self.bar(ui, engine);
        });
    }

    /// In Studio's calm workspace the line-up has its own strip under the stage.
    pub(crate) fn lineup_has_its_own_strip(&self) -> bool {
        self.calm_on() && self.settings.studio.tools
    }

    /// A view that the mode does not offer: it gets no tab, and Stage shows instead.
    fn view_is_hidden(&self, view: View) -> bool {
        match view {
            View::Lineup => self.lineup_has_its_own_strip(),
            View::Fixtures => self.mode != Mode::Scenery,
            View::Palettes => self.mode != Mode::Live,
            _ => false,
        }
    }

    /// The tabs of the views, and under them the groups bar for the views that select.
    fn tabs_panel(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let frame = Frame::new()
            .fill(theme::PANEL)
            .inner_margin(Margin::symmetric(10, 8));
        egui::Panel::top("tabs").frame(frame).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (view, name, icon) in VIEWS {
                    if self.view_is_hidden(view) {
                        continue;
                    }
                    if icons::tab(ui, icon, tr(name), self.view == view, BRAND).clicked() {
                        self.view = view;
                    }
                }
            });
            // The scene editor under the stage has every group already.
            let groups_in_the_editor =
                self.lineup_has_its_own_strip() && engine.lineup.editing.is_some();
            if matches!(self.view, View::Stage | View::Fixtures | View::Palettes)
                && !groups_in_the_editor
            {
                self.groups(ui, engine);
            }
        });
    }

    fn picked_view(&mut self, ui: &mut Ui, engine: &mut Engine) {
        if self.view_is_hidden(self.view) {
            self.view = View::Stage;
            return;
        }
        match self.view {
            View::Stage => {
                // Four views only while trusses and scenery are placed (D163).
                self.stage.flat_views =
                    self.scenery_step == crate::shared::screen2::SceneryStep::Pieces;
                self.stage.show(ui, engine, self.mode == Mode::Scenery);
            }
            View::Lineup => self.lineup_page(ui, engine),
            View::Fixtures => self.fixtures(ui, engine),
            View::Outputs => self.outputs(ui, engine),
            View::Plan => self.plan(ui, engine),
            View::Palettes => self.palettes(ui, engine),
        }
    }

    fn bar(&mut self, ui: &mut Ui, engine: &mut Engine) {
        ui.horizontal(|ui| {
            let modes = [
                (Mode::Scenery, tr("1 Scenery"), GRP),
                (Mode::Build, tr("2 Build"), BRAND),
                (Mode::Live, tr("3 Live"), PROG),
            ];
            // Studio's console preview: no Live (D181).
            let modes = &modes[..if self.studio { 2 } else { 3 }];
            if let Some(mode) = theme::segmented(ui, modes, self.mode) {
                self.set_mode(mode, engine);
            }
            ui.label(
                RichText::new(tr("Zcenery"))
                    .font(theme::head(16.0))
                    .color(BRAND),
            );
            if icons::labelled(
                ui,
                Icon::Folder,
                mono(format!("     {}", engine.show.name), 14.0),
                BRAND,
            )
            .on_hover_text(tr("Show files"))
            .clicked()
            {
                self.open_dialog(Dialog::Files);
            }
            let saved = self.saved_edits == engine.edit_count;
            icons::show(
                ui,
                if saved { Icon::Saved } else { Icon::Rotate },
                if saved { CUE } else { DIM },
            )
            .on_hover_text(if saved {
                format!("Saved automatically at {}", self.saved_at)
            } else {
                tr("Saving…").into()
            });
            let n = engine.programmer.values.len();
            ui.label(RichText::new(format!("Programmer {n}")).color(if n > 0 {
                PROG
            } else {
                DIM
            }));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.gear(ui);
                ui.label(dim(crate::clock_text()));
                if !self.studio {
                    self.health_chip(ui, engine);
                }
                let status = lc_io::lock(&self.io).status.clone();
                for status_item in status.iter().rev() {
                    ui.label(RichText::new(&status_item.name).color(if status_item.ok {
                        CUE
                    } else {
                        PROG
                    }))
                    .on_hover_text(if status_item.ok {
                        tr("Sending").to_owned()
                    } else {
                        status_item.note.clone()
                    });
                }
            });
        });
    }
}

/// The command line at the bottom; its outline is thick and red while a key is armed.
fn command_line_panel(ui: &mut Ui, engine: &Engine, with_message: bool) {
    let outline = if engine.programmer.armed.is_some() {
        Stroke::new(2.0, PROG)
    } else {
        Stroke::new(1.0, LINE)
    };
    let frame = Frame::new()
        .fill(Color32::BLACK)
        .inner_margin(Margin::symmetric(12, 8))
        .stroke(outline);
    egui::Panel::bottom("cmd")
        .frame(frame)
        .show(ui, |ui| cmd_line(ui, engine, with_message));
}

/// The Now panel on the right.
fn now_panel(ui: &mut Ui, engine: &mut Engine) {
    let frame = Frame::new()
        .fill(Color32::BLACK)
        .inner_margin(Margin::symmetric(12, 10))
        .stroke(Stroke::new(1.0, LINE));
    egui::Panel::right("now")
        .resizable(false)
        .exact_size(250.0)
        .frame(frame)
        .show(ui, |ui| now(ui, engine));
}
