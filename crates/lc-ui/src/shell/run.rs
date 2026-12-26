//! Starting the program: which app it is (console or Studio), its windows and its icon.

use super::app::{App, TITLE_1, sway_outputs};
use super::desktop::{Awake, Monitors, is_desktop};
use super::views::{Mode, View};
use crate::shell::{log, resume, store};
use crate::studio::play_live::outputs_at_start;
use eframe::egui::{self, ViewportBuilder};
use lc_core::Shared;
use lc_engine::Engine;
use lc_io::lock;
use lc_model::Show;
use lc_stage3d::{Quality, Viewer};
use lc_store::live_lock::LiveLock;
use lc_widgets::theme;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use store::{Place, Settings, Store};

/// A show with its scenery done opens in Build (D144); a new, empty one in Scenery.
pub(crate) fn start_mode(show: &Show) -> Mode {
    if show.fixtures.is_empty() {
        Mode::Scenery
    } else {
        Mode::Build
    }
}

/// The version with its build number: `make iso` sets `ZCENERY_BUILD` to when and from which
/// commit the image was built; `cargo run` says "dev".
pub(crate) fn version() -> String {
    format!(
        "{} build {}",
        env!("CARGO_PKG_VERSION"),
        option_env!("ZCENERY_BUILD").unwrap_or("dev")
    )
}

/// Which of the two apps runs: the console (`apps/console`) or Zcenery Studio (`apps/studio`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Program {
    /// The console booted from its USB stick: show screen and work screen, Live included.
    Console,
    /// Zcenery Studio on a computer: show preparation, no Live (D181).
    Studio,
}

/// Zcenery Live opens the last show in Live at once, without the start screen: Studio's
/// Play live button.
pub(crate) const PLAY: &str = "--play";

/// The running parts an [`App`] is made of; each renderer that is tried gets its own copy.
#[derive(Clone)]
struct Parts {
    program: Program,
    engine: Shared,
    io: lc_io::Link,
    store: Store,
    settings: Settings,
    wing: Option<Wing>,
    /// Some when the console came back after a power cut; true when a song was playing.
    resumed: Option<bool>,
}

/// The fader wing: what the screens know of it, and its USB port.
type Wing = (Arc<Mutex<lc_core::WingLink>>, lc_io::MidiWing);

/// Opens both windows and runs until they are closed.
///
/// # Errors
/// When no graphics device can be set up.
pub fn run(program: Program) -> eframe::Result {
    let store = Store::new();
    let is_live = program == Program::Console;
    let live_lock = is_live.then(|| LiveLock::take(store.root()));
    if matches!(live_lock, Some(Ok(None))) {
        log::line("Zcenery Live runs already");
        return Ok(());
    }
    let _awake = is_live.then(Awake::start);
    let settings = store.settings();
    prepare(program, &store, &settings);
    let engine: Shared = Arc::new(Mutex::new(Engine::new(last_show(&store, &settings))));
    // After a power cut or crash the console comes back where the show was (D200).
    let resumed = (program == Program::Console)
        .then(|| resume::bring_back(store.root(), &mut lock(&engine)))
        .flatten();
    let io = lc_io::start(match program {
        Program::Studio => outputs_at_start(store.root(), &settings),
        Program::Console => settings.outputs.clone(),
    });
    lc_core::spawn_engine(Arc::clone(&engine), lc_io::DmxPort(Arc::clone(&io)));
    let wing = (program == Program::Console).then(|| start_wing(&engine, &settings));
    log::line(match program {
        Program::Studio => "Zcenery Studio (D181)",
        Program::Console => "console",
    });
    let parts = Parts {
        program,
        engine,
        io,
        store,
        settings,
        wing,
        resumed,
    };
    // wgpu first (Vulkan, Metal, DirectX); OpenGL when it can't start, as on older
    // laptops and some Raspberry Pi setups, or with --opengl (D188).
    if std::env::args().any(|arg| arg == "--opengl") {
        return open_windows(&parts, eframe::Renderer::Glow);
    }
    open_windows(&parts, eframe::Renderer::Wgpu).or_else(|err| {
        log::line(&format!("wgpu could not start ({err}), trying OpenGL"));
        open_windows(&parts, eframe::Renderer::Glow)
    })
}

/// The language and the crash log, and a first line in the log.
fn prepare(program: Program, store: &Store, settings: &Settings) {
    lc_engine::set_lang(&settings.lang);
    log::on_crash(store.root());
    if is_desktop() {
        log::keep(store.root(), program);
    }
    log::line(&format!(
        "Zcenery {} starts: data {}, screens setting {:?}, swap {}, sway screens {:?}",
        version(),
        store.root().display(),
        settings.screens,
        settings.swap,
        sway_outputs()
    ));
}

/// The last show opens again (D89), with the start screen on top; the example show when
/// there is none. The console setup in it is already in the settings.
fn last_show(store: &Store, settings: &Settings) -> Show {
    settings
        .last_show
        .as_deref()
        .and_then(|name| store.load(Place::Internal, name).ok())
        .and_then(|text| Show::open(&text).ok())
        .unwrap_or_else(Show::example)
}

/// The fader wing on its USB cable (M9), or a Behringer X-Touch when no wing is plugged
/// in (D238).
fn start_wing(engine: &Shared, settings: &Settings) -> Wing {
    let link = Arc::new(Mutex::new(lc_core::WingLink::new(
        settings.wing_order.clone(),
    )));
    let port = wing_port();
    let faders = lc_io::Faders::new(port.clone(), xtouch());
    lc_core::spawn_wing(Arc::clone(engine), Arc::clone(&link), faders);
    (link, port)
}

/// `ZCENERY_SIM_WING=3` plays a simulated wing of 3 modules, to try the console without
/// the hardware.
fn wing_port() -> lc_io::MidiWing {
    let simulated_modules = std::env::var("ZCENERY_SIM_WING")
        .ok()
        .and_then(|count| count.parse::<u64>().ok());
    let Some(modules) = simulated_modules else {
        return lc_io::MidiWing::start();
    };
    let serials: Vec<u64> = (1..=modules.min(6)).map(|n| 0x5A00 + n).collect();
    lc_io::MidiWing::with(
        lc_io::wing::sim::SimWing::new(&serials).opener(),
        Duration::from_secs(2),
    )
}

/// `ZCENERY_SIM_XTOUCH=1` plays a simulated X-Touch.
fn xtouch() -> lc_io::XTouch {
    if std::env::var_os("ZCENERY_SIM_XTOUCH").is_none() {
        return lc_io::XTouch::start();
    }
    let (opener, hand, _) = lc_io::xtouch::sim::xtouch();
    // Nobody moves the simulated faders by hand, but it stays plugged in.
    std::mem::forget(hand);
    lc_io::XTouch::with(opener, Duration::from_secs(2))
}

/// Studio and Live on a desktop open big (D181); the console fills its screen.
fn viewport(program: Program) -> ViewportBuilder {
    let is_studio = program == Program::Studio;
    let (title, size) = if is_studio {
        ("Zcenery Studio", [1600.0, 1000.0])
    } else if is_desktop() {
        ("Zcenery Live", [1280.0, 800.0])
    } else {
        (TITLE_1, [1280.0, 800.0])
    };
    ViewportBuilder::default()
        .with_title(title)
        .with_app_id("zcenery")
        .with_icon(icon())
        .with_inner_size(size)
        .with_maximized(is_desktop())
}

/// Runs the app with one renderer until its windows are closed.
fn open_windows(parts: &Parts, renderer: eframe::Renderer) -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: viewport(parts.program),
        renderer,
        ..Default::default()
    };
    let parts = parts.clone();
    eframe::run_native(
        TITLE_1,
        options,
        Box::new(move |creation| {
            theme::fonts(&creation.egui_ctx);
            egui_extras::install_image_loaders(&creation.egui_ctx);
            theme::setup(&creation.egui_ctx);
            let mut app = parts.into_app(Monitors::find(creation));
            app.stage.viewer = creation.wgpu_render_state.as_ref().and_then(stage_viewer);
            Ok(Box::new(app))
        }),
    )
}

/// The realistic 3D stage, when this window's graphics card is fast enough; without it the
/// stage is drawn simply. `ZCENERY_STAGE=simple`, `light`, `middle` or `full` picks one by hand.
fn stage_viewer(window: &eframe::egui_wgpu::RenderState) -> Option<Viewer> {
    let card = window.adapter.get_info();
    let chosen = std::env::var("ZCENERY_STAGE").unwrap_or_default();
    let viewer = match chosen.as_str() {
        "simple" => None,
        "light" => Some(Viewer::with_quality(window, Quality::Light)),
        "middle" => Some(Viewer::with_quality(window, Quality::Middle)),
        "full" => Some(Viewer::with_quality(window, Quality::Full)),
        _ => Viewer::new(window),
    };
    log::line(&format!(
        "graphics card {} ({:?}, {:?}): {} 3D stage",
        card.name,
        card.device_type,
        card.backend,
        if viewer.is_some() {
            "realistic"
        } else {
            "simple"
        }
    ));
    viewer
}

impl Parts {
    fn into_app(self, monitors: Option<Monitors>) -> App {
        let is_studio = self.program == Program::Studio;
        let mut app = App::new(
            self.engine,
            self.io,
            self.store,
            self.settings,
            is_studio,
            monitors,
        );
        if let Some((link, port)) = self.wing {
            app.wing = Some(link);
            app.wing_port = Some(port);
        }
        let from_studio = !is_studio && std::env::args().any(|arg| arg == PLAY);
        if from_studio || self.resumed.is_some() {
            app.dialog = None;
        }
        if from_studio || self.resumed == Some(true) {
            app.mode = Mode::Live;
            app.view = View::Lineup;
        }
        app
    }
}

/// The logo mark as window and dock icon (brand guide: app icon).
pub(crate) fn icon() -> Arc<egui::IconData> {
    Arc::new(
        eframe::icon_data::from_png_bytes(include_bytes!("../../assets/png/icon-256.png"))
            .unwrap_or_default(),
    )
}
