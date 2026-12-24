//! Fog and haze: the timer per song and the limit per hour.

use super::full;

use serde::{Deserialize, Serialize};

/// Fog and haze for one song (D227): the show's hazers and fog machines run `on` seconds,
/// then rest `off` seconds, at `level` %, over and over while the song plays.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FogTimer {
    pub on: f64,
    pub off: f64,
    #[serde(default = "full")]
    pub level: f64,
}

impl Default for FogTimer {
    fn default() -> Self {
        Self {
            on: 10.0,
            off: 50.0,
            level: 100.0,
        }
    }
}

impl FogTimer {
    /// Within what a fog machine can do: on 1 s to 10 min, off up to an hour.
    #[must_use]
    pub const fn fitted(self) -> Self {
        Self {
            on: self.on.clamp(1.0, 600.0),
            off: self.off.clamp(0.0, 3600.0),
            level: self.level.clamp(0.0, 100.0),
        }
    }

    /// The output `sec` seconds into the song: `level` while on, else 0.
    #[must_use]
    pub fn level_at(&self, sec: f64) -> f64 {
        let fitted = self.fitted();
        let cycle = fitted.on + fitted.off;
        if sec.max(0.0) % cycle < fitted.on {
            fitted.level
        } else {
            0.0
        }
    }
}

/// How much fog and haze the show may make (D227): at most `per_hour` minutes of output in
/// any hour, counted at full (half output counts half). The console stops them above it.
/// None (the default, Zyad's choice): no limit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FogLimit {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_hour: Option<f64>,
}

impl FogLimit {
    #[must_use]
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// Between 1 minute and the whole hour.
    #[must_use]
    pub fn fitted(self) -> Self {
        Self {
            per_hour: self
                .per_hour
                .filter(|minutes| minutes.is_finite())
                .map(|minutes| minutes.clamp(1.0, 60.0)),
        }
    }
}
