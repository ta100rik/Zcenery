//! Zcenery Studio's own window (D181): the tool for preparing a show before the event,
//! laid out like a programming tool such as Android Studio. A menu bar with a View menu,
//! a toolbar with Scenery and Build (the show runs in Zcenery Live, its own program),
//! the project tree on the left, the 3D stage in the middle, the tools on the right and
//! the problems below. The View menu switches to two windows, side by side, the stage
//! alone, full screen or the console's own two screens.

pub(crate) mod clipboard;
mod find;
pub(crate) mod history;
pub(crate) mod library;
mod menu;
pub(crate) mod online;
pub(crate) mod play_live;
pub(crate) mod problems;
pub mod profile;
pub(crate) mod start;
mod steps;
pub(crate) mod stick;
mod stock;
mod tree;
pub(crate) mod undo;
pub(crate) mod updates;
pub(crate) mod venues;

use eframe::egui::{self, Frame, Margin, RichText, Stroke, Ui};
use lc_engine::{Engine, tr, trf};

use crate::shared::lineup::Lv;
use crate::shell::store::{Layout, StudioLayout};
use crate::{App, Mode};
use lc_widgets::icons::{self, Icon};
use lc_widgets::theme::{self, BRAND, CUE, DIM, GRP, LINE, PROG};

/// Studio's state that is not saved.
#[derive(Default)]
pub(crate) struct StudioUi {
    /// The name typed for View › Save this layout.
    pub layout_name: String,
    /// Ctrl+K, Find anything (D189): what is typed, while the box is open.
    pub find: Option<String>,
    /// Zcenery Live › Make a USB stick (D186) or Set up a Raspberry Pi.
    pub stick: stick::StickUi,
    /// Zcenery Live on this computer.
    pub live: play_live::LiveWatch,
    pub library: library::LibraryUi,
    pub history: history::HistoryUi,
    /// File › Save as venue template (D196).
    pub venue: venues::VenueUi,
    /// Library › Find fixtures online.
    pub online: online::OnlineUi,
    /// The energy picked for a song's suggested scene (D215), until another song.
    pub energy: Option<((usize, usize), lc_engine::Energy)>,
    pub updates: updates::UpdateUi,
    /// The panel under the stage: Problems or the undo history (D194).
    pub bottom: undo::Bottom,
    /// The calm workspace: that panel is open, from the status bar's badge.
    pub bottom_open: bool,
    /// The search in Scenery's library column.
    pub stock_find: String,
    /// The library column shows online fixtures instead of the generic ones.
    pub stock_online: bool,
    /// Search online as soon as the column shows Online.
    pub stock_search_now: bool,
    /// The stage piece Ctrl+C copied, for Ctrl+V.
    pub clipboard: clipboard::PieceClipboard,
}

/// The zoom of Studio's own layouts: 100 %, or 125 % with bigger text.
pub(crate) fn zoom(layout: &StudioLayout) -> f32 {
    if layout.big { 1.25 } else { 1.0 }
}

impl App {
    /// Studio draws its own layout (not the console's two screens).
    pub(crate) fn workspace_on(&self) -> bool {
        self.studio && self.settings.studio.layout != Layout::ConsolePreview
    }

    /// The calm workspace (see [`StudioLayout::calm`]) is on.
    pub(crate) fn calm_on(&self) -> bool {
        self.studio && self.settings.studio.layout == Layout::Workspace && self.settings.studio.calm
    }

    /// The scene picked in the line-up while building: the 3D stage shows it.
    pub(crate) fn picked_scene(&self) -> Option<(usize, usize, usize)> {
        let picked = self.lineup.sel;
        let is_scene = self.mode == Mode::Build && picked.level == Lv::Scene;
        is_scene.then_some((picked.artist, picked.song, picked.scene))
    }

    pub(crate) fn set_layout(&mut self, layout: StudioLayout) {
        crate::shell::log::line(&format!("studio layout {layout:?}"));
        self.settings.studio = layout;
        self.store.save_settings(&self.settings);
    }

    /// Studio's keys: Ctrl+K find, F11 full screen, Ctrl+Shift+1…5 the layouts.
    pub(crate) fn studio_keys(&mut self, ctx: &egui::Context) {
        // Ctrl+K: Find anything (D189), opens and closes.
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::K)) {
            self.sui.find = match self.sui.find {
                Some(_) => None,
                None => Some(String::new()),
            };
        }
        self.full_screen_key(ctx);
        let pick = ctx.input(|i| {
            if !(i.modifiers.command && i.modifiers.shift) {
                return None;
            }
            menu::LAYOUTS
                .iter()
                .find(|(_, _, key)| i.key_pressed(*key))
                .map(|(layout, _, _)| *layout)
        });
        if let Some(layout) = pick {
            self.set_layout(StudioLayout {
                layout,
                ..self.settings.studio
            });
        }
    }

    /// Studio's whole window in its own layouts; screen 2 goes to a second window
    /// in Two windows, drawn by the caller.
    pub(crate) fn workspace(&mut self, ui: &mut Ui, engine: &mut Engine) {
        // The start page fills the window below the menu (not a pop-up).
        if self.start_page_on() {
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.dialog = None;
            }
            self.start_page(ui, engine);
            return;
        }
        let layout = self.settings.studio;
        self.stage.online_button = true;
        if std::mem::take(&mut self.stage.want_online) {
            self.search_online_for("");
        }
        self.stage.rename_on_double_click = true;
        if let Some(named) = self.stage.want_rename.take() {
            self.open_rename(named, engine);
        }
        self.toolbar(ui, engine);
        self.status_bar(ui, engine);
        let bar = |fill| {
            Frame::new()
                .fill(fill)
                .inner_margin(Margin::same(10))
                .stroke(Stroke::new(1.0, LINE))
        };
        if layout.layout == Layout::Workspace && layout.project {
            egui::Panel::left("studio-project")
                .resizable(true)
                .default_size(240.0)
                // A long name in the list must not push the column wider (Zyad's test,
                // 24 Dec): dragging its edge still makes it wider, up to this.
                .size_range(200.0..=420.0)
                .frame(bar(theme::PANEL))
                .show(ui, |ui| {
                    // Scenery has no use for the line-up: the library to add from (Zyad, 21 Dec).
                    if self.mode == Mode::Scenery {
                        self.stock_column(ui, engine);
                    } else {
                        self.project_tree(ui, engine);
                    }
                });
        }
        let calm = self.calm_on();
        // Calm: Problems and the undo history only when asked, from the status bar.
        let bottom = if calm {
            self.sui.bottom_open
        } else {
            layout.layout == Layout::Workspace && layout.problems
        };
        if bottom {
            egui::Panel::bottom("studio-problems")
                .resizable(true)
                .default_size(130.0)
                .frame(bar(theme::PANEL))
                .show(ui, |ui| self.bottom_panel(ui, engine));
        }
        if calm && layout.tools {
            // The line-up and the tools as a wide strip under the stage (Zyad, 21 Dec).
            // Making a scene takes more room than the line-up; each keeps its own height.
            let editing = engine.lineup.editing.is_some();
            let making_an_effect = self.is_making_an_effect(engine);
            let share = match (editing, making_an_effect) {
                (_, true) => 0.55,
                (true, _) => 0.55,
                _ => 0.4,
            };
            egui::Panel::bottom(("studio-strip", editing, making_an_effect))
                .resizable(true)
                .default_size(ui.available_height() * share)
                .min_size(160.0)
                .frame(
                    Frame::new()
                        .fill(theme::PANEL)
                        .stroke(Stroke::new(1.0, LINE)),
                )
                .show(ui, |ui| self.screen2(ui, engine));
        }
        let tools = match layout.layout {
            Layout::Workspace if layout.tools && !calm => Some(500.0),
            Layout::SideBySide => Some(ui.available_width() / 2.0),
            _ => None,
        };
        if let Some(width) = tools {
            egui::Panel::right(("studio-tools", layout.layout == Layout::SideBySide))
                .resizable(true)
                .default_size(width)
                .frame(
                    Frame::new()
                        .fill(theme::PANEL)
                        .stroke(Stroke::new(1.0, LINE)),
                )
                .show(ui, |ui| self.screen2(ui, engine));
        }
        egui::CentralPanel::default()
            .frame(Frame::new().fill(theme::PANEL))
            .show(ui, |ui| {
                if layout.layout == Layout::FocusStage {
                    ui.add_space(6.0);
                    self.stage.show(ui, engine, self.mode == Mode::Scenery);
                } else {
                    self.screen1(ui, engine);
                }
            });
    }

    /// Under the menu: the show, Scenery and Build, and where it was saved.
    fn toolbar(&mut self, ui: &mut Ui, engine: &mut Engine) {
        egui::Panel::top("studio-toolbar")
            .frame(
                Frame::new()
                    .fill(theme::PANEL)
                    .inner_margin(Margin::symmetric(10, 6))
                    .stroke(Stroke::new(1.0, LINE)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if icons::labelled(
                        ui,
                        Icon::Folder,
                        RichText::new(format!("     {}", engine.show.name))
                            .font(theme::head(15.0))
                            .color(theme::INK),
                        BRAND,
                    )
                    .on_hover_text(tr("Show files (Ctrl+O)"))
                    .clicked()
                    {
                        self.open_dialog(crate::Dialog::Files);
                    }
                    ui.add_space(12.0);
                    let modes = [
                        (Mode::Scenery, tr("1 Scenery"), GRP),
                        (Mode::Build, tr("2 Build"), BRAND),
                    ];
                    if let Some(mode) = theme::segmented(ui, &modes, self.mode) {
                        self.set_mode(mode, engine);
                    }
                    ui.add_space(12.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        self.gear(ui);
                        // The step after the show is ready: the stick (D186).
                        if theme::btn(ui, tr("Set up Zcenery Live…"), true, BRAND).clicked() {
                            self.open_stick_maker();
                        }
                        if icons::tab(ui, Icon::Go, tr("Play live"), true, PROG)
                            .on_hover_text(tr("Plays this show on this computer, in Zcenery Live"))
                            .clicked()
                        {
                            self.play_live(engine);
                        }
                        if icons::button(ui, Icon::Undo, tr("Undo"), false, DIM)
                            .on_hover_text(tr("Undo (Ctrl+Z)"))
                            .clicked()
                        {
                            engine.key(lc_engine::Key::Undo);
                        }
                        // The steps to a finished show (D185), in the room that is left.
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            self.steps_bar(ui, engine);
                        });
                    });
                });
            });
    }

    /// At the very bottom: saved, the message, DMX, the version.
    fn status_bar(&mut self, ui: &mut Ui, engine: &Engine) {
        let list = problems::problems(&engine.show);
        let errors = list.iter().filter(|problem| problem.error).count();
        let warnings = list.len() - errors;
        egui::Panel::bottom("studio-status")
            .frame(
                Frame::new()
                    .fill(theme::BG)
                    .inner_margin(Margin::symmetric(10, 3))
                    .stroke(Stroke::new(1.0, LINE)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let saved = self.saved_edits == engine.edit_count;
                    ui.label(if saved {
                        RichText::new(format!("● {} {}", tr("Saved"), self.saved_at)).color(CUE)
                    } else {
                        RichText::new(tr("Saving…")).color(DIM)
                    });
                    ui.separator();
                    // Problems as a badge (calm workspace): a click opens the list.
                    let (text, colour) = match (errors, warnings) {
                        (0, 0) => (tr("✓ No problems").to_owned(), CUE),
                        (0, w) => (trf("⚠ {} warnings", &[&w]), theme::AMBER),
                        (e, w) => (trf("✖ {} errors · {} warnings", &[&e, &w]), PROG),
                    };
                    let badge = ui
                        .add(
                            egui::Button::new(RichText::new(text).color(colour).size(13.0))
                                .frame(false),
                        )
                        .on_hover_text(tr("Show or hide the problems"));
                    if badge.clicked() {
                        self.toggle_problems();
                    }
                    ui.separator();
                    ui.label(
                        RichText::new(&engine.message).color(if engine.message_is_error {
                            PROG
                        } else {
                            DIM
                        }),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(theme::dim(format!("Zcenery Studio {}", crate::version())));
                        ui.separator();
                        let status = lc_io::lock(&self.io).status.clone();
                        if status.is_empty() {
                            ui.label(theme::dim(tr("No DMX interface: 3D stage only")));
                        }
                        for item in status.iter().rev() {
                            ui.label(RichText::new(&item.name).color(if item.ok {
                                CUE
                            } else {
                                PROG
                            }));
                        }
                    });
                });
            });
    }
}

#[cfg(test)]
#[path = "../../tests/studio.rs"]
mod tests;
