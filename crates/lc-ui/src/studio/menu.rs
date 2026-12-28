//! Zcenery Studio's menu bar (D181): File, Edit, View, Show, USB stick, Library (D187) and Help.

use eframe::egui::{self, Key, Ui};
use lc_engine::{Engine, tr, tx};

use super::library::LibTab;
use crate::shell::store::{Layout, StudioLayout};
use crate::{App, Dialog, Mode, View};

/// The View menu's layouts, with their key (Ctrl+Shift and the number).
pub(super) const LAYOUTS: [(Layout, &str, Key); 5] = [
    (
        Layout::Workspace,
        tx("Workspace: project, stage, tools"),
        Key::Num1,
    ),
    (
        Layout::TwoWindows,
        tx("Two windows, like the console"),
        Key::Num2,
    ),
    (
        Layout::SideBySide,
        tx("Side by side: stage | tools"),
        Key::Num3,
    ),
    (Layout::FocusStage, tx("Only the 3D stage"), Key::Num4),
    (
        Layout::ConsolePreview,
        tx("Console preview: what the stick shows"),
        Key::Num5,
    ),
];

/// The Zcenery mark (a lit beam in a rounded square, in the brand colours) and the name.
fn logo(ui: &mut Ui) {
    use lc_widgets::theme::{BRAND, FX, SEL, head};
    let (rect, _) = ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 7.0, lc_widgets::theme::KEYHI);
    // A beam from the top: a fan of three colours, as on stage.
    let top = rect.center_top() + egui::vec2(0.0, 5.0);
    for (dx, col) in [(-7.0, SEL), (0.0, BRAND), (7.0, FX)] {
        painter.add(egui::Shape::convex_polygon(
            vec![
                top,
                rect.center_bottom() + egui::vec2(dx - 3.0, -5.0),
                rect.center_bottom() + egui::vec2(dx + 3.0, -5.0),
            ],
            col.gamma_multiply(0.85),
            egui::Stroke::NONE,
        ));
    }
    painter.circle_filled(top, 2.5, lc_widgets::theme::INK);
    ui.label(
        egui::RichText::new("Zcenery")
            .font(head(17.0))
            .color(lc_widgets::theme::INK),
    );
    ui.label(egui::RichText::new("Studio").font(head(17.0)).color(BRAND));
}

/// Ctrl+K as a search box in the menu bar.
fn search_pill(ui: &mut Ui) -> egui::Response {
    use lc_widgets::theme::{DIM, KEY, LINE};
    let (rect, response) = ui.allocate_exact_size(egui::vec2(260.0, 30.0), egui::Sense::click());
    let painter = ui.painter();
    let hovered = response.hovered();
    painter.rect(
        rect,
        15.0,
        KEY,
        egui::Stroke::new(
            1.0,
            if hovered {
                lc_widgets::theme::BRAND
            } else {
                LINE
            },
        ),
        egui::StrokeKind::Inside,
    );
    lc_widgets::icons::paint(
        ui,
        rect.left_center() + egui::vec2(18.0, 0.0),
        7.0,
        lc_widgets::icons::Icon::Find,
        DIM,
    );
    painter.text(
        rect.left_center() + egui::vec2(34.0, 0.0),
        egui::Align2::LEFT_CENTER,
        tr("Find anything…"),
        egui::FontId::proportional(14.0),
        DIM,
    );
    painter.text(
        rect.right_center() - egui::vec2(12.0, 0.0),
        egui::Align2::RIGHT_CENTER,
        "Ctrl+K",
        egui::FontId::monospace(12.0),
        DIM,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A menu line with its key on the right.
fn item(ui: &mut Ui, text: &str, keys: &str) -> bool {
    // A mouse menu: rows the height of a desktop menu, not the console's touch keys.
    ui.spacing_mut().interact_size.y = 30.0;
    ui.spacing_mut().button_padding = egui::vec2(10.0, 5.0);
    ui.spacing_mut().item_spacing.y = 2.0;
    ui.add(
        egui::Button::new(egui::RichText::new(text).size(14.0))
            .shortcut_text(
                egui::RichText::new(keys)
                    .size(12.0)
                    .color(lc_widgets::theme::DIM),
            )
            .frame_when_inactive(false)
            .min_size(egui::vec2(240.0, 0.0)),
    )
    .clicked()
}

impl App {
    /// Edit › Copy and Paste of the selected stage piece (see `clipboard.rs`), and Delete.
    fn copy_paste_items(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let copy = ui
            .add_enabled_ui(self.can_copy_piece(), |ui| item(ui, tr("Copy"), "Ctrl+C"))
            .inner;
        if copy {
            self.copy_piece(&ui.ctx().clone(), engine);
        }
        let paste = ui
            .add_enabled_ui(self.can_paste_piece(), |ui| item(ui, tr("Paste"), "Ctrl+V"))
            .inner;
        if paste {
            self.paste_piece(engine);
        }
        // Delete what is selected on the stage: fixtures, else the piece (Zyad, 24 Dec).
        let can_delete = self.mode == Mode::Scenery && self.stage.can_delete(engine);
        let delete = ui
            .add_enabled_ui(can_delete, |ui| item(ui, tr("Delete"), "Del"))
            .inner;
        if delete {
            self.stage.delete_selected(engine);
        }
    }

    pub(crate) fn menu_bar(&mut self, ui: &mut Ui, engine: &mut Engine) {
        self.update_tick(ui);
        egui::Panel::top("studio-menu")
            .frame(
                egui::Frame::new()
                    .fill(lc_widgets::theme::BG)
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .stroke(egui::Stroke::new(1.0, lc_widgets::theme::LINE)),
            )
            .show(ui, |ui| {
                egui::MenuBar::new().ui(ui, |ui| {
                    logo(ui);
                    ui.add_space(10.0);
                    ui.menu_button(tr("File"), |ui| self.file_menu(ui, engine));
                    ui.menu_button(tr("Edit"), |ui| {
                        if item(ui, tr("Undo"), "Ctrl+Z") {
                            engine.key(lc_engine::Key::Undo);
                        }
                        if item(ui, tr("Undo history"), "") {
                            self.show_undo_history();
                        }
                        ui.separator();
                        self.copy_paste_items(ui, engine);
                    });
                    ui.menu_button(tr("View"), |ui| self.view_menu(ui));
                    ui.menu_button(tr("Show"), |ui| self.show_menu(ui, engine));
                    ui.menu_button(tr("Zcenery Live"), |ui| {
                        if item(ui, tr("Play live on this computer"), "") {
                            self.play_live(engine);
                        }
                        ui.separator();
                        if item(ui, tr("Make a USB stick…"), "") {
                            self.open_live_maker(lc_io::live::Kind::Pc);
                        }
                        if item(ui, tr("Set up a Raspberry Pi…"), "") {
                            self.open_live_maker(lc_io::live::Kind::Pi5);
                        }
                    });
                    ui.menu_button(tr("Library"), |ui| {
                        if item(ui, tr("Find in the library…"), "") {
                            self.open_library(LibTab::Find);
                        }
                        if item(ui, tr("Share this show or an artist…"), "") {
                            self.open_library(LibTab::Share);
                        }
                        if item(ui, tr("My shared files…"), "") {
                            self.open_library(LibTab::Mine);
                        }
                        ui.separator();
                        if item(ui, tr("Find fixtures online…"), "") {
                            self.open_dialog(Dialog::Online);
                        }
                    });
                    ui.menu_button(tr("Help"), |ui| {
                        if item(ui, tr("Find anything"), "Ctrl+K") {
                            self.sui.find = Some(String::new());
                        }
                        if item(ui, tr("Keyboard and mouse"), "F1") {
                            self.open_dialog(Dialog::Keys);
                        }
                        if item(ui, tr("Check for updates…"), "") {
                            self.open_dialog(Dialog::Updates);
                        }
                        ui.separator();
                        ui.label(lc_widgets::theme::dim(format!(
                            "Zcenery Studio {}",
                            crate::version()
                        )));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if search_pill(ui).clicked() {
                            self.sui.find = Some(String::new());
                        }
                        self.update_notice(ui);
                    });
                });
            });
    }

    fn file_menu(&mut self, ui: &mut Ui, engine: &mut Engine) {
        if item(ui, tr("New show or example…"), "") {
            self.open_dialog(Dialog::Welcome);
        }
        if item(ui, tr("Open…"), "Ctrl+O") {
            self.open_dialog(Dialog::Files);
        }
        if item(ui, tr("Save"), "Ctrl+S") {
            self.save_commit(engine);
        }
        if item(ui, tr("Save as venue template…"), "") {
            self.open_dialog(Dialog::Venue);
        }
        if item(ui, tr("History and author key…"), "") {
            self.open_dialog(Dialog::History);
        }
        ui.separator();
        if item(ui, tr("Settings…"), "Ctrl+,") {
            self.open_dialog(Dialog::Settings);
        }
        ui.separator();
        if item(ui, tr("Quit"), "") {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn view_menu(&mut self, ui: &mut Ui) {
        self.layout_items(ui);
        self.full_screen_item(ui);
        ui.separator();
        self.panel_checkboxes(ui);
        ui.separator();
        ui.menu_button(tr("Saved layouts"), |ui| self.saved_layouts(ui));
        if item(ui, tr("Reset layout"), "") {
            self.set_layout(StudioLayout::default());
        }
    }

    /// One item per layout, with a dot before the one in use.
    fn layout_items(&mut self, ui: &mut Ui) {
        let now = self.settings.studio;
        for (index, (layout, name, _)) in LAYOUTS.iter().enumerate() {
            let mark = if now.layout == *layout { "●" } else { "  " };
            let text = format!("{mark}  {}", tr(name));
            if item(ui, &text, &format!("Ctrl+Shift+{}", index + 1)) {
                self.set_layout(StudioLayout {
                    layout: *layout,
                    ..now
                });
            }
        }
    }

    fn full_screen_item(&mut self, ui: &mut Ui) {
        let is_full_screen = self.full_screen;
        let name = if is_full_screen {
            tr("Leave full screen")
        } else {
            tr("Full screen")
        };
        if item(ui, name, "F11") {
            self.set_full_screen(ui.ctx(), !is_full_screen);
        }
    }

    /// Which panels show; they only apply to the workspace layout.
    fn panel_checkboxes(&mut self, ui: &mut Ui) {
        let now = self.settings.studio;
        let mut panels = now;
        ui.add_enabled_ui(now.layout == Layout::Workspace, |ui| {
            ui.checkbox(
                &mut panels.calm,
                tr("Calm: line-up and tools under the stage"),
            );
            ui.checkbox(&mut panels.project, tr("Project tree"));
            ui.checkbox(&mut panels.tools, tr("Tools"));
            ui.add_enabled_ui(!panels.calm, |ui| {
                ui.checkbox(&mut panels.problems, tr("Problems"));
            });
        });
        ui.checkbox(&mut panels.big, tr("Bigger text (touch screen)"));
        if panels != now {
            self.set_layout(panels);
        }
    }

    /// The layouts saved under a name: use one, delete one, or save the one on screen.
    fn saved_layouts(&mut self, ui: &mut Ui) {
        let mut to_use = None;
        let mut to_delete = None;
        for (index, (name, layout)) in self.settings.layouts.iter().enumerate() {
            ui.horizontal(|ui| {
                if ui.button(name).clicked() {
                    to_use = Some(*layout);
                }
                if lc_widgets::icons::delete_button(ui, tr("Delete"), 1).clicked() {
                    to_delete = Some(index);
                }
            });
        }
        if self.settings.layouts.is_empty() {
            ui.label(lc_widgets::theme::dim(tr("None yet")));
        }
        ui.separator();
        self.save_this_layout_row(ui);
        if let Some(index) = to_delete {
            self.settings.layouts.remove(index);
            self.store.save_settings(&self.settings);
        }
        if let Some(layout) = to_use {
            self.set_layout(layout);
        }
    }

    /// A name and Save; a layout saved under the same name is replaced.
    fn save_this_layout_row(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.sui.layout_name)
                    .hint_text(tr("Name"))
                    .desired_width(140.0),
            );
            let name = self.sui.layout_name.trim().to_owned();
            let save = ui.add_enabled(!name.is_empty(), egui::Button::new(tr("Save this layout")));
            if save.clicked() {
                self.settings.layouts.retain(|(saved, _)| *saved != name);
                self.settings.layouts.push((name, self.settings.studio));
                self.sui.layout_name.clear();
                self.store.save_settings(&self.settings);
            }
        });
    }

    fn show_menu(&mut self, ui: &mut Ui, engine: &mut Engine) {
        for (mode, text, keys) in [
            (Mode::Scenery, tr("1 Scenery"), "Ctrl+1"),
            (Mode::Build, tr("2 Build"), "Ctrl+2"),
        ] {
            if item(ui, text, keys) {
                self.set_mode(mode, engine);
            }
        }
        ui.separator();
        for (view, text, _) in crate::shared::screen1::VIEWS {
            if view == View::Fixtures && self.mode != Mode::Scenery {
                continue;
            }
            if item(ui, tr(text), "") {
                self.view = view;
            }
        }
        ui.separator();
        // D215: a starting scene, at the energy of its BPM, for each song still empty.
        if item(ui, tr("Suggest scenes for songs without scenes"), "") {
            engine.suggest_missing();
        }
    }
}
