//! The one thing the app keeps: it gets the graphics card ready in the background, draws, and
//! steps down to a lighter quality when the computer can't keep up.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use eframe::egui::{Painter, Rect};
use eframe::egui_wgpu::{Callback, RenderState};

use crate::callback::StagePicture;
use crate::gpu::Studio;
use crate::quality::{Pace, Quality};
use crate::{Frame, wgpu};

/// Draws realistic pictures of the stage. A clone draws with the same graphics memory.
#[derive(Clone)]
pub struct Viewer {
    state: Arc<Mutex<State>>,
    news: News,
}

/// What happened in the background, for the app's log.
type News = Arc<Mutex<Vec<String>>>;

/// What the viewer can do at this moment.
pub(crate) enum State {
    /// The models and textures are on their way to the graphics card.
    Loading,
    Ready(Box<Running>),
    /// This computer can't draw it, or not in time: the simple drawing stays.
    Off,
}

pub(crate) struct Running {
    pub studio: Studio,
    /// None when the quality was picked by hand: then it stays.
    pace: Option<Pace>,
}

impl Viewer {
    /// A viewer for this window's graphics card; None when the card is too slow for it. It takes
    /// a moment before [`Self::is_ready`], which doesn't hold up the app.
    #[must_use]
    pub fn new(window: &RenderState) -> Option<Self> {
        let quality = Quality::for_card(&window.adapter.get_info())?;
        Some(Self::start(window, quality, Some(Pace::default())))
    }

    /// A viewer that keeps this quality, whatever the graphics card and however slow.
    #[must_use]
    pub fn with_quality(window: &RenderState, quality: Quality) -> Self {
        Self::start(window, quality, None)
    }

    fn start(window: &RenderState, quality: Quality, pace: Option<Pace>) -> Self {
        let viewer = Self {
            state: Arc::new(Mutex::new(State::Loading)),
            news: News::default(),
        };
        let news = Arc::clone(&viewer.news);
        let (state, device, queue, format) = (
            Arc::clone(&viewer.state),
            window.device.clone(),
            window.queue.clone(),
            window.target_format,
        );
        std::thread::spawn(move || {
            let studio = load(&device, &queue, format, quality);
            let (loaded, message) = match studio {
                Ok(studio) => (
                    State::Ready(Box::new(Running { studio, pace })),
                    "3D stage ready".to_owned(),
                ),
                Err(problem) => (State::Off, format!("simple 3D stage: {problem}")),
            };
            *lock(&state) = loaded;
            lock(&news).push(message);
        });
        viewer
    }

    /// Whether it can draw now. When not, draw the stage in another way.
    #[must_use]
    pub fn is_ready(&self) -> bool {
        matches!(*lock(&self.state), State::Ready(_))
    }

    /// What happened since this was asked before, for the log.
    #[must_use]
    pub fn take_news(&self) -> Vec<String> {
        std::mem::take(&mut lock(&self.news))
    }

    /// Paints `frame` in `rect`. Each `view` (a number of your choice) keeps its own picture.
    pub fn paint(&self, painter: &Painter, rect: Rect, view: u64, frame: Frame) {
        let change = lock(&self.state).keep_up(Instant::now());
        lock(&self.news).extend(change);
        painter.add(Callback::new_paint_callback(
            rect,
            StagePicture {
                state: Arc::clone(&self.state),
                view,
                frame,
                size: rect.size(),
            },
        ));
    }
}

impl State {
    /// Takes a lighter quality, or stops, when pictures come too slowly. Gives back what it did.
    fn keep_up(&mut self, now: Instant) -> Option<String> {
        let Self::Ready(running) = self else {
            return None;
        };
        let is_busy = running.studio.has_drawn_since_last_asked();
        let slowest = running.studio.quality().slowest();
        let is_too_slow = |pace: &mut Pace| pace.is_too_slow(now, is_busy, slowest);
        if !running.pace.as_mut().is_some_and(is_too_slow) {
            return None;
        }
        Some(if let Some(lighter) = running.studio.quality().lighter() {
            running.studio.set_quality(lighter);
            format!("3D stage too slow: {lighter:?} quality from now on")
        } else {
            *self = Self::Off;
            "3D stage too slow: drawn simply from now on".to_owned()
        })
    }
}

/// Another thread that stopped halfway leaves nothing half done here, so its lock is good.
pub(crate) fn lock<T>(shared: &Mutex<T>) -> MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Puts everything on the graphics card. A card that refuses any part of it means no realistic
/// view; it never stops the app.
fn load(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    format: wgpu::TextureFormat,
    quality: Quality,
) -> Result<Studio, String> {
    let refused = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let full = device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
    let studio = Studio::new(device, queue, format, quality);
    let errors = [full.pop(), refused.pop()].map(pollster::block_on);
    if let Some(error) = errors.into_iter().flatten().next() {
        return Err(in_full(&error));
    }
    studio.ok_or_else(|| "a model or texture can't be read".to_owned())
}

/// What the graphics card has against it, on one line.
fn in_full(error: &wgpu::Error) -> String {
    match error {
        wgpu::Error::OutOfMemory { .. } => "not enough graphics memory".to_owned(),
        wgpu::Error::Validation { description, .. } | wgpu::Error::Internal { description, .. } => {
            description.replace('\n', " ")
        }
    }
}
