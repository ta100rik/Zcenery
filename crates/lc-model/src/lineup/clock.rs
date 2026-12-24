//! Times of day: "21:30" to seconds and back.

/// "21:30" (or "9:05") as seconds after midnight.
#[must_use]
pub fn parse_clock(text: &str) -> Option<f64> {
    let (hours, minutes) = text.trim().split_once(':')?;
    let (hours, minutes): (u32, u32) = (hours.parse().ok()?, minutes.parse().ok()?);
    (hours < 48 && minutes < 60).then(|| f64::from(hours * 3600 + minutes * 60))
}

/// Seconds after midnight as "21:30".
#[must_use]
pub fn clock_text(seconds: f64) -> String {
    let minutes = (seconds.max(0.0) / 60.0).round() as u32;
    format!("{:02}:{:02}", (minutes / 60) % 24, minutes % 60)
}
