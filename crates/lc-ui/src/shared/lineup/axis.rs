//! The time line of the chart: which part of the night is in view, and how big.
//! All times here are seconds from the start of the night.

/// Free room left and right of the night, in points.
const MARGIN: f32 = 10.0;
/// Points on screen per minute: a whole festival day, up to one short song.
const SMALLEST_ZOOM: f32 = 1.0;
const BIGGEST_ZOOM: f32 = 240.0;

/// The part of the time line that is in view.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TimeView {
    /// Points on screen per minute.
    zoom: f32,
    /// How wide the view is, and how far it is scrolled, when it was last drawn.
    width: f32,
    offset: f32,
    /// Where to scroll to when it is drawn next.
    jump: Option<Jump>,
}

/// A scroll to a place on the time line. It takes two draws: in the first the scroll area
/// still holds back at the end of the old, shorter time line.
#[derive(Clone, Copy, Debug)]
struct Jump {
    offset: f32,
    draws_left: u8,
}

impl Default for TimeView {
    fn default() -> Self {
        Self {
            zoom: 24.0,
            width: 700.0,
            offset: 0.0,
            jump: None,
        }
    }
}

impl TimeView {
    /// The distance of a time from the left edge of the time line.
    pub(super) fn x(&self, time: f64) -> f32 {
        (time as f32).mul_add(self.points_per_second(), MARGIN)
    }

    /// The time at a distance from the left edge of the time line.
    fn time_at(&self, x: f32) -> f64 {
        f64::from((x - MARGIN) / self.points_per_second())
    }

    /// How many seconds a distance on screen is.
    pub(super) fn seconds(&self, points: f32) -> f64 {
        f64::from(points / self.points_per_second())
    }

    fn points_per_second(&self) -> f32 {
        self.zoom / 60.0
    }

    /// How wide the time line of a night this long is; it always fills the view.
    pub(super) fn line_width(&self, night: f64) -> f32 {
        (self.x(night) + 3.0 * MARGIN).max(self.width)
    }

    /// Zooms while the time at `anchor` (points from the left of the view) stays put.
    pub(super) fn zoom_by(&mut self, factor: f32, anchor: f32) {
        let time = self.time_at(self.offset + anchor);
        self.zoom = (self.zoom * factor).clamp(SMALLEST_ZOOM, BIGGEST_ZOOM);
        self.scroll_to(self.x(time) - anchor);
    }

    /// Zooms around a block when its start is in view, else around the middle.
    pub(super) fn zoom_around(&mut self, factor: f32, block: Option<(f64, f64)>) {
        let anchor = block
            .map(|(start, _)| self.x(start) - self.offset)
            .filter(|x| (0.0..self.width).contains(x))
            .unwrap_or(self.width / 2.0);
        self.zoom_by(factor, anchor);
    }

    /// Makes one block fill the view.
    pub(super) fn fit(&mut self, (start, end): (f64, f64)) {
        let minutes = ((end - start).max(1.0) / 60.0) as f32;
        let room = 2.0f32.mul_add(-MARGIN, self.width);
        self.zoom = (room / minutes).clamp(SMALLEST_ZOOM, BIGGEST_ZOOM);
        self.scroll_to(self.x(start) - MARGIN);
    }

    /// Scrolls to a block that is out of view; one that is in view stays where it is.
    pub(super) fn reveal(&mut self, (start, end): (f64, f64)) {
        let in_view = self.x(end) > self.offset && self.x(start) < self.offset + self.width;
        if !in_view {
            self.scroll_to(self.width.mul_add(-0.1, self.x(start)));
        }
    }

    fn scroll_to(&mut self, offset: f32) {
        self.offset = offset.max(0.0);
        self.jump = Some(Jump {
            offset: self.offset,
            draws_left: 2,
        });
    }

    /// Where this draw must scroll to.
    pub(super) fn jump_now(&mut self) -> Option<f32> {
        let jump = self.jump.as_mut()?;
        let offset = jump.offset;
        jump.draws_left -= 1;
        if jump.draws_left == 0 {
            self.jump = None;
        }
        Some(offset)
    }

    /// Remembers what was drawn.
    pub(super) fn drawn(&mut self, width: f32, offset: f32) {
        self.width = width;
        self.offset = offset;
    }

    /// The times to label from `left` to `right` (points on the time line).
    pub(super) fn ticks(&self, left: f32, right: f32) -> impl Iterator<Item = f64> + use<> {
        let step = self.tick_step();
        let first = (self.time_at(left).max(0.0) / step).floor() as u32;
        let last = (self.time_at(right).max(0.0) / step).ceil() as u32;
        (first..=last).map(move |tick| f64::from(tick) * step)
    }

    /// The seconds between two labels: fewer labels when zoomed out.
    fn tick_step(&self) -> f64 {
        const STEPS: [f64; 6] = [60.0, 120.0, 300.0, 900.0, 1800.0, 3600.0];
        const LABEL_ROOM: f32 = 60.0;
        STEPS
            .into_iter()
            .find(|step| *step as f32 * self.points_per_second() >= LABEL_ROOM)
            .unwrap_or(7200.0)
    }
}

#[cfg(test)]
#[path = "../../../tests/shared/lineup/axis.rs"]
mod tests;
