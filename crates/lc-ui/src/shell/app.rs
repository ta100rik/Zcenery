//! The shell: the app, its windows, saving and the switch between screens.
use crate::shared::tools::settings;
use crate::shared::{lineup, screen2};
use crate::shell::{log, store};
use crate::studio::{self, profile};
use lc_widgets::{keyboard, stage, theme};

use lc_engine::tr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui::{self, Frame, ViewportBuilder, ViewportId};
use lc_engine::Engine;
use lc_io::lock;

use store::{Settings, Store};

/// Window titles. The sway kiosk config puts each on its own monitor, so keep in sync with `os/`.
pub const TITLE_1: &str = "Zcenery";
pub const TITLE_2: &str = "Zcenery screen 2";

use super::desktop::Monitors;
use super::run::{icon, start_mode};
use super::views::{BTab, Dialog, FxTab, Mode, S2Tab, View};
use lc_core::Shared;

pub(crate) struct App {
    pub(crate) eng: Shared,
    pub(crate) io: lc_io::Link,
    pub(crate) store: Store,
    pub(crate) settings: Settings,
    pub(crate) mode: Mode,
    pub(crate) view: View,
    pub(crate) s2tab: S2Tab,
    pub(crate) btab: BTab,
    pub(crate) fxtab: FxTab,
    /// What the Live Effects tab has picked (D224).
    pub(crate) shape_pick: crate::console::shapes::Pick,
    /// The category open in the groups bar (D111).
    pub(crate) gcat: usize,
    /// What a tap on screen 2's top bar opened: the selection or one attribute (D82).
    pub(crate) pad: Option<screen2::Pad>,
    pub(crate) stage: stage::Stage,
    pub(crate) dialog: Option<Dialog>,
    /// What is typed in the real-fixture search (D98).
    pub(crate) real_q: String,
    /// Fixtures from GDTF files and online (Studio): shown above the built-in catalogue.
    pub(crate) more_reals: Vec<lc_model::open_fixture_library::CatalogueFixture>,
    /// The brand browser (D159): the letter and the brand picked.
    pub(crate) real_letter: Option<char>,
    pub(crate) real_brand: Option<&'static str>,
    pub(crate) out_u: u16,
    /// A delete waiting for its second tap.
    pub(crate) confirm: Option<String>,
    /// The line-up page (D103).
    pub(crate) lineup: lineup::LineupUi,
    /// One window with a switch (D53); `scr` is the screen shown.
    pub(crate) one: bool,
    pub(crate) scr: u8,
    /// How much each window can grow or shrink the 1280×800 design to fill its screen.
    pub(crate) fit: [f32; 2],
    pub(crate) add_type: String,
    pub(crate) ofl_path: String,
    /// How many of a fixture one tap adds (Zyad, 21 Dec: hang 8 at once), and whether
    /// they become a group.
    pub(crate) add_count: usize,
    pub(crate) add_group: bool,
    /// The fixture whose name and notes are being typed, with what is typed so far.
    pub(crate) fixture_text: Option<(u32, String, String)>,
    pub(crate) scenery_step: screen2::SceneryStep,
    pub(crate) file_name: String,
    /// The name being typed in the Rename dialog.
    pub(crate) new_name: String,
    pub(crate) file_msg: (String, bool),
    pub(crate) ports: Vec<lc_io::UsbPort>,
    pub(crate) saved_edits: u64,
    /// The engine's Store count already in the show's history (D175).
    pub(crate) committed_stores: u64,
    /// The faders as last saved (D89).
    pub(crate) saved_faders: Option<lc_model::SavedState>,
    pub(crate) saved_at: String,
    pub(crate) last_save: Instant,
    /// The monitors of a desktop (Live on Windows).
    pub(crate) monitors: Option<Monitors>,
    /// The main window covers its whole monitor (F11).
    pub(crate) full_screen: bool,
    /// The operator said yes to closing Live while a song plays.
    pub(crate) close_is_sure: bool,
    /// The last app message and file message written to the log.
    pub(crate) logged: (String, String),
    /// When the picture on screen was due, to keep an even pace.
    pub(crate) picture_due: Instant,
    /// The on-screen keyboard of each window (D164).
    pub(crate) keyboards: [keyboard::OnScreenKeyboard; 2],
    /// Zcenery Studio on a computer, not the console (D181): its own layouts, no Live.
    pub(crate) studio: bool,
    pub(crate) sui: studio::StudioUi,
    /// The Zcenery profile card (D175).
    pub(crate) pui: profile::ProfileUi,
    /// The open section of Settings.
    pub(crate) settings_section: settings::Section,
    /// The fader wing (M9); the console only.
    pub(crate) wing: Option<Arc<Mutex<lc_core::WingLink>>>,
    /// The wing's USB port, for firmware updates (D193).
    pub(crate) wing_port: Option<lc_io::MidiWing>,
    /// A firmware update running (D193).
    pub(crate) wing_update: Option<Arc<Mutex<crate::console::wing::WingUpdate>>>,
    /// The monitors and touch panels in Settings, as the OS found them.
    pub(crate) screen_setup: crate::console::screens::ScreenSetup,
    /// Settings › System › Update from a USB stick (D208).
    pub(crate) update_ui: crate::console::update::UpdateUi,
    /// A Pi's first-start self check, shown until OK (D221).
    pub(crate) selfcheck: Option<crate::console::selfcheck::SelfCheck>,
    /// The Restore button after the start, and restore mode (D220).
    pub(crate) restore: crate::console::restore::RestoreUi,
    /// When the resume file was last written, and what it holds (D200).
    pub(crate) resume: (Instant, Option<lc_engine::resume::Resume>),
    /// An RDM scan of a USB DMX line and what it found (D211).
    pub(crate) rdm: Option<(lc_io::UsbOut, Arc<Mutex<lc_io::rdm::Scan>>)>,
}

/// Local time as hh:mm for the status bar.
pub(crate) fn clock_text() -> String {
    let stamp = lc_model::iso_now();
    stamp.get(11..16).unwrap_or("").to_owned()
}

/// How many screens sway has turned on; None when not running under sway.
pub(crate) fn sway_outputs() -> Option<usize> {
    let out = std::process::Command::new("swaymsg")
        .args(["-t", "get_outputs", "-r"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
    Some(
        json.as_array()?
            .iter()
            .filter(|output| output["active"].as_bool() == Some(true))
            .count(),
    )
}

impl App {
    pub(crate) fn new(
        eng: Shared,
        io: lc_io::Link,
        store: Store,
        settings: Settings,
        studio: bool,
        monitors: Option<Monitors>,
    ) -> Self {
        // One monitor: one window with the Screen 1/2 switch.
        // Studio's console preview is always one window (D181).
        let one = studio
            || match settings.screens {
                Some(n) => n == 1,
                None => sway_outputs()
                    .or(monitors.map(|found| found.count))
                    .is_none_or(|n| n < 2),
            };
        let name = lock(&eng).show.name.clone();
        let edits = lock(&eng).edit_count;
        let mode = start_mode(&lock(&eng).show);
        let keyboards = [0, 1].map(|_| keyboard::OnScreenKeyboard::new(settings.keyboard));
        Self {
            studio,
            monitors,
            full_screen: false,
            close_is_sure: false,
            picture_due: Instant::now(),
            wing: None,
            wing_port: None,
            wing_update: None,
            screen_setup: crate::console::screens::ScreenSetup::default(),
            update_ui: crate::console::update::UpdateUi::default(),
            restore: crate::console::restore::RestoreUi::new(!studio),
            selfcheck: if studio {
                None
            } else {
                crate::console::selfcheck::take()
            },
            resume: (Instant::now(), None),
            rdm: None,
            sui: studio::StudioUi::default(),
            pui: profile::ProfileUi::default(),
            settings_section: settings::Section::default(),
            keyboards,
            eng,
            io,
            store,
            settings,
            mode,
            view: View::Stage,
            s2tab: S2Tab::Exec,
            btab: BTab::Lineup,
            fxtab: FxTab::All,
            shape_pick: crate::console::shapes::Pick::default(),
            gcat: 0,
            pad: None,
            stage: stage::Stage::default(),
            dialog: Some(Dialog::Welcome),
            real_q: String::new(),
            more_reals: Vec::new(),
            real_letter: None,
            real_brand: None,
            out_u: 1,
            confirm: None,
            lineup: lineup::LineupUi::default(),
            one,
            scr: 1,
            fit: [1.0; 2],
            logged: (String::new(), String::new()),
            add_type: "spot".into(),
            ofl_path: String::new(),
            add_count: 1,
            add_group: true,
            fixture_text: None,
            scenery_step: screen2::SceneryStep::default(),
            file_name: name,
            new_name: String::new(),
            file_msg: (String::new(), false),
            ports: vec![],
            saved_edits: edits,
            committed_stores: 0,
            saved_faders: None,
            saved_at: String::new(),
            last_save: Instant::now(),
        }
    }

    pub(crate) fn set_mode(&mut self, mode: Mode, engine: &mut Engine) {
        // Studio prepares the show; it plays on the console (D181).
        if self.studio && mode == Mode::Live {
            return;
        }
        log::line(&format!("mode {mode:?}"));
        self.mode = mode;
        self.stage.adding = None;
        self.stage.add_menu = false;
        // Live puts the line-up on screen 1 (D119); the faders hold the song's scenes.
        if mode == Mode::Live {
            self.view = View::Lineup;
        }
        engine.say(match mode {
            Mode::Scenery => tr("1 Scenery: build the stage and hang the fixtures"),
            Mode::Build => tr("2 Build: make the scenes of each song in the line-up"),
            Mode::Live => tr("3 Live: pick a song; its scenes are on the faders"),
        });
    }

    pub(crate) fn screen(&mut self, ui: &mut egui::Ui, engine: &mut Engine, n: u8) {
        if n == 1 {
            self.screen1(ui, engine);
        } else {
            self.screen2(ui, engine);
        }
    }

    /// The on-screen keyboard of window `window` (D164); its preferences are shared and saved.
    pub(crate) fn keyboard(&mut self, ui: &mut egui::Ui, window: usize) {
        if self.keyboards[window].show(ui) {
            let preferences = self.keyboards[window].preferences();
            for keyboard in &mut self.keyboards {
                keyboard.set_preferences(preferences);
            }
            self.settings.keyboard = preferences;
            self.store.save_settings(&self.settings);
        }
    }

    /// The switch between screen 1 and 2 in one-window mode (D53).
    pub(crate) fn switch(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("switch")
            .frame(
                Frame::new()
                    .fill(theme::BG)
                    .inner_margin(egui::Margin::symmetric(10, 6)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for screen in [1, 2] {
                        if theme::btn(
                            ui,
                            format!("Screen {screen}"),
                            self.scr == screen,
                            theme::BRAND,
                        )
                        .clicked()
                        {
                            self.scr = screen;
                        }
                    }
                    ui.label(theme::dim(tr(
                        "One screen: switch between screen 1 and screen 2 (Tab)",
                    )));
                });
            });
        if ui.input(|i| i.key_pressed(egui::Key::Tab)) && !ui.ctx().egui_wants_keyboard_input() {
            self.scr = 3 - self.scr;
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let eng = Arc::clone(&self.eng);
        let ctx = ui.ctx().clone();
        let mut engine = lock(&eng);
        if self.studio {
            self.watch_live(&mut engine);
            if self.sui.live.is_running() {
                self.waiting_for_live(ui, &engine);
                ctx.request_repaint_after(Duration::from_secs(1));
                return;
            }
        }
        // Studio's own keys first, so Ctrl+K is its own (D189).
        if self.studio {
            self.studio_keys(&ctx);
            self.copy_paste_keys(&ctx, &mut engine);
            self.fixtures_dropped(&ctx, &mut engine);
        }
        if self.is_desktop_live() {
            self.full_screen_key(&ctx);
            self.ask_before_closing(&ctx, &engine);
        }
        self.keys(&ctx, &mut engine);
        self.keep_wing_order();
        let workspace = self.workspace_on();
        // Which screen each window shows: the switch in one-window mode, else swap (Settings).
        // Studio's own layouts (D181): 0 is the workspace; screen 2 alone in Two windows.
        let (first, second) = match (workspace, self.one, self.settings.swap) {
            (true, _, _) => (
                0,
                if self.settings.studio.layout == store::Layout::TwoWindows {
                    2
                } else {
                    0
                },
            ),
            (false, true, _) => (self.scr, 0),
            (false, false, false) => (1, 2),
            (false, false, true) => (2, 1),
        };
        if self.studio {
            self.menu_bar(ui, &mut engine);
            self.find_box(&ctx, &mut engine);
        }
        if self.one && !workspace {
            self.switch(ui);
        }
        self.fit[0] = fit(&ctx);
        self.keyboard(ui, 0);
        if first == 0 {
            self.workspace(ui, &mut engine);
        } else {
            self.screen(ui, &mut engine, first);
        }
        // The second window waits for its monitor while it shows a frame; the engine must not wait with it.
        drop(engine);
        if second != 0 {
            ctx.show_viewport_immediate(
                ViewportId::from_hash_of(TITLE_2),
                self.on_second_monitor(
                    ViewportBuilder::default()
                        .with_title(TITLE_2)
                        .with_app_id("zcenery")
                        .with_icon(icon())
                        .with_inner_size([1280.0, 800.0]),
                ),
                |ui, _| {
                    theme::setup(ui.ctx());
                    self.fit[1] = fit(ui.ctx());
                    let mut engine = lock(&eng);
                    self.keys(ui.ctx(), &mut engine);
                    self.keyboard(ui, 1);
                    self.screen(ui, &mut engine, second);
                    self.dialog(ui, &mut engine);
                    if ui.input(|i| i.viewport().close_requested()) {
                        // Screen 2 can't be closed on its own; it belongs to the console.
                        ui.ctx()
                            .send_viewport_cmd(egui::ViewportCommand::CancelClose);
                        // In Studio, closing it goes back to the one-window workspace (D181).
                        if workspace {
                            self.set_layout(store::StudioLayout {
                                layout: store::Layout::Workspace,
                                ..self.settings.studio
                            });
                        }
                    }
                },
            );
        }
        self.dialog(ui, &mut lock(&eng));
        self.selfcheck_ui(&ctx);
        self.restore_ui(&ctx, &mut lock(&eng));
        self.autosave(&eng);
        self.keep_resume(&lock(&eng));
        // Any screen size: both windows share one zoom, the smaller screen decides.
        let z = if workspace {
            studio::zoom(&self.settings.studio)
        } else if second == 0 {
            self.fit[0]
        } else {
            self.fit[0].min(self.fit[1])
        };
        if (z - ctx.zoom_factor()).abs() > 0.01 {
            log::line(&format!("zoom {z} (screens {:?})", self.fit));
            ctx.set_zoom_factor(z);
        }
        self.log_messages();
        let wait;
        (self.picture_due, wait) = next_picture(self.picture_due, Instant::now());
        ctx.request_repaint_after(wait);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.sui.live.is_running() {
            return; // Live has the show and saves it.
        }
        let eng = Arc::clone(&self.eng);
        self.save_now(&mut lock(&eng));
        self.forget_resume();
    }
}

/// When the next picture is due and how long to wait for it. The pace counts from when the last
/// one was due, not from when it was finished, so work on a picture doesn't slow the next down.
/// After a slow picture it starts counting again instead of catching up.
fn next_picture(last_due: Instant, now: Instant) -> (Instant, Duration) {
    const PACE: Duration = Duration::from_millis(33);
    let due = (last_due + PACE).clamp(now, now + PACE);
    (due, due - now)
}

impl App {
    /// Saves the wing's module order once it was learned (M9).
    fn keep_wing_order(&mut self) {
        let Some(link) = &self.wing else {
            return;
        };
        let order = lock(link).order().to_vec();
        if order != self.settings.wing_order {
            self.settings.wing_order = order;
            self.store.save_settings(&self.settings);
        }
    }

    /// Writes new messages (what the app told the operator) to the log, once each.
    pub(crate) fn log_messages(&mut self) {
        let msg = {
            let engine = lock(&self.eng);
            format!(
                "{}{}",
                if engine.message_is_error { "! " } else { "" },
                engine.message
            )
        };
        if msg != self.logged.0 {
            log::line(&msg);
            self.logged.0 = msg;
        }
        if self.file_msg.0 != self.logged.1 {
            if !self.file_msg.0.is_empty() {
                log::line(&format!("files: {}", self.file_msg.0));
            }
            self.logged.1.clone_from(&self.file_msg.0);
        }
        for news in self
            .stage
            .viewer
            .iter()
            .flat_map(|viewer| viewer.take_news())
        {
            log::line(&news);
        }
    }
}

/// The zoom at which the 1280×800 design fills this window, in steps of 5 %.
pub(crate) fn fit(ctx: &egui::Context) -> f32 {
    let size = ctx.content_rect().size() * ctx.zoom_factor();
    ((size.x / 1280.0).min(size.y / 800.0).clamp(0.5, 3.0) * 20.0).floor() / 20.0
}

#[cfg(test)]
#[path = "../../tests/shell/app.rs"]
mod tests;
