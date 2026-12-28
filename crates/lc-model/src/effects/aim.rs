//! Where a group of lights points: one direction for all, or one for each of them, so they can
//! fan out or cross.

/// Pan and tilt, in degrees.
pub type Aim = (f64, f64);

/// Where light `index` of `count` points, when `aims` are spread over the lights. A step made
/// for six lights so also fits twelve.
#[must_use]
pub fn aim_of(aims: &[Aim], index: usize, count: usize) -> Option<Aim> {
    let last = aims.len().checked_sub(1)?;
    if aims.len() == count {
        return aims.get(index).copied();
    }
    let share = index as f64 / count.saturating_sub(1).max(1) as f64;
    let at = share.min(1.0) * last as f64;
    let (from, to) = (aims[at.floor() as usize], aims[at.ceil() as usize]);
    let between = |from: f64, to: f64| (to - from).mul_add(at.fract(), from);
    Some((between(from.0, to.0), between(from.1, to.1)))
}

/// How far a light leans to the right and to the front, in degrees: easier to picture than pan
/// and tilt.
#[must_use]
pub fn lean((pan, tilt): Aim) -> (f64, f64) {
    let (sin, cos) = pan.to_radians().sin_cos();
    (tilt * sin, tilt * cos)
}

/// The pan and tilt for a lean. Left and right have the same pan, so a light swings from one
/// to the other without turning round.
#[must_use]
pub fn leaning(right: f64, front: f64) -> Aim {
    let hundredths = |degrees: f64| (degrees * 100.0).round() / 100.0;
    let tilt = hundredths(right.hypot(front));
    let pan = hundredths(right.atan2(front).to_degrees());
    if pan > 90.0 + 1e-6 {
        (pan - 180.0, -tilt)
    } else if pan < -90.0 + 1e-6 {
        (pan + 180.0, -tilt)
    } else {
        (pan, tilt)
    }
}

#[cfg(test)]
#[path = "../../tests/effects/aim.rs"]
mod tests;
