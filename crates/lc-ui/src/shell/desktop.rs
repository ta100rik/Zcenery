//! Zcenery Live as a normal program on Windows (or a Mac or Linux desktop), next to the
//! console that boots from its own stick: which of the two runs, its monitors, staying awake,
//! full screen, and asking before it closes in the middle of a song.

use eframe::egui::{self, RichText, Ui, ViewportBuilder};
use lc_engine::{Engine, tr};
use lc_widgets::theme::{BRAND, PROG, btn};

use crate::{App, Dialog};

/// Whether this is a normal desktop. The console's own system runs the app in sway.
pub(crate) fn is_desktop() -> bool {
    std::env::var_os("SWAYSOCK").is_none()
}

/// The monitors of a desktop, as the window system numbers them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Monitors {
    pub count: usize,
    /// The one the main window opened on.
    pub main: usize,
}

impl Monitors {
    /// Looks from the main window; None when there is no window (tests).
    pub(crate) fn find(creation: &eframe::CreationContext<'_>) -> Option<Self> {
        let window = creation.winit_window()?;
        let here = window.current_monitor();
        Some(Self {
            count: window.available_monitors().count(),
            main: window
                .available_monitors()
                .position(|monitor| Some(monitor) == here)
                .unwrap_or(0),
        })
    }

    /// The monitor for screen 2: the first one without the main window.
    pub(crate) fn second(self) -> Option<usize> {
        (0..self.count).find(|monitor| *monitor != self.main)
    }
}

/// Keeps the computer and its monitors awake until it is dropped.
#[cfg(any(windows, target_os = "macos"))]
pub(crate) struct Awake {
    _guard: keepawake::KeepAwake,
}

#[cfg(any(windows, target_os = "macos"))]
impl Awake {
    pub(crate) fn start() -> Option<Self> {
        keepawake::Builder::default()
            .display(true)
            .idle(true)
            .sleep(true)
            .reason("A light show is running")
            .app_name("Zcenery Live")
            .app_reverse_domain("com.zcenery.live")
            .create()
            .map(|guard| Self { _guard: guard })
            .map_err(|err| {
                crate::shell::log::line(&format!("can't keep the computer awake: {err}"))
            })
            .ok()
    }
}

/// The console image has no sleep to stop.
#[cfg(not(any(windows, target_os = "macos")))]
pub(crate) struct Awake;

#[cfg(not(any(windows, target_os = "macos")))]
impl Awake {
    pub(crate) const fn start() -> Option<Self> {
        None
    }
}

impl App {
    /// Zcenery Live as a desktop program: not Studio, not the console's own system.
    pub(crate) fn is_desktop_live(&self) -> bool {
        !self.studio && is_desktop()
    }

    /// Screen 2 covers the second monitor of a desktop; sway places it on the console.
    pub(crate) fn on_second_monitor(&self, window: ViewportBuilder) -> ViewportBuilder {
        match self.monitors.and_then(Monitors::second) {
            Some(monitor) if self.is_desktop_live() => window.with_monitor(monitor),
            _ => window,
        }
    }

    /// F11: the main window covers its whole monitor, or not.
    pub(crate) fn full_screen_key(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.key_pressed(egui::Key::F11)) {
            self.set_full_screen(ctx, !self.full_screen);
        }
    }

    pub(crate) fn set_full_screen(&mut self, ctx: &egui::Context, on: bool) {
        self.full_screen = on;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(on));
    }

    /// Closing the window in the middle of a song would stop the lights: ask first.
    pub(crate) fn ask_before_closing(&mut self, ctx: &egui::Context, engine: &Engine) {
        let is_closing = ctx.input(|i| i.viewport().close_requested());
        if is_closing && !self.close_is_sure && engine.resume_point().playing.is_some() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.open_dialog(Dialog::CloseLive);
        }
    }

    pub(crate) fn close_live_ui(&mut self, ui: &mut Ui) {
        self.head(ui, tr("Close Zcenery Live?"));
        ui.label(RichText::new(tr("A song is playing. Closing stops the lights.")).color(PROG));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if btn(ui, tr("Keep playing"), true, BRAND).clicked() {
                self.dialog = None;
            }
            if btn(ui, tr("Close and stop the lights"), false, PROG).clicked() {
                self.close_is_sure = true;
                ui.ctx()
                    .send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Close);
            }
        });
    }
}

#[cfg(test)]
#[path = "../../tests/shell/desktop.rs"]
mod tests;
