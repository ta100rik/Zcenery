//! Looks: some attributes of a fixture (PartialLook) or all of them right now (FixtureLook).

use crate::Attribute;

use serde::{Deserialize, Serialize};

/// Some attributes of one fixture: a scene entry or the programmer. Missing = not set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PartialLook {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dim: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pan: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tilt: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hue: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sat: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zoom: Option<f64>,
}

impl PartialLook {
    const fn slot(&mut self, attr: Attribute) -> &mut Option<f64> {
        match attr {
            Attribute::Dim => &mut self.dim,
            Attribute::Pan => &mut self.pan,
            Attribute::Tilt => &mut self.tilt,
            Attribute::Hue => &mut self.hue,
            Attribute::Sat => &mut self.sat,
            Attribute::Zoom => &mut self.zoom,
        }
    }

    #[must_use]
    pub const fn get(&self, attr: Attribute) -> Option<f64> {
        match attr {
            Attribute::Dim => self.dim,
            Attribute::Pan => self.pan,
            Attribute::Tilt => self.tilt,
            Attribute::Hue => self.hue,
            Attribute::Sat => self.sat,
            Attribute::Zoom => self.zoom,
        }
    }

    pub const fn set(&mut self, attr: Attribute, value: f64) {
        *self.slot(attr) = Some(value);
    }

    /// Leaves `attr` as it is on the light.
    pub const fn clear(&mut self, attr: Attribute) {
        *self.slot(attr) = None;
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        Attribute::ALL.iter().all(|&attr| self.get(attr).is_none())
    }

    /// Values in `other` win.
    pub fn merge(&mut self, other: &Self) {
        for attr in Attribute::ALL {
            if let Some(value) = other.get(attr) {
                self.set(attr, value);
            }
        }
    }

    /// The set attributes with their values.
    pub fn iter(&self) -> impl Iterator<Item = (Attribute, f64)> + '_ {
        Attribute::ALL
            .into_iter()
            .filter_map(|attr| self.get(attr).map(|value| (attr, value)))
    }
}

/// Every attribute of one fixture: what it outputs right now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FixtureLook {
    pub dim: f64,
    pub pan: f64,
    pub tilt: f64,
    pub hue: f64,
    pub sat: f64,
    pub zoom: f64,
}

impl Default for FixtureLook {
    /// Dark, straight down, white, medium zoom.
    fn default() -> Self {
        Self {
            dim: 0.0,
            pan: 0.0,
            tilt: 0.0,
            hue: 30.0,
            sat: 0.0,
            zoom: 20.0,
        }
    }
}

impl FixtureLook {
    #[must_use]
    pub const fn get(&self, attr: Attribute) -> f64 {
        match attr {
            Attribute::Dim => self.dim,
            Attribute::Pan => self.pan,
            Attribute::Tilt => self.tilt,
            Attribute::Hue => self.hue,
            Attribute::Sat => self.sat,
            Attribute::Zoom => self.zoom,
        }
    }

    pub const fn set(&mut self, attr: Attribute, value: f64) {
        match attr {
            Attribute::Dim => self.dim = value,
            Attribute::Pan => self.pan = value,
            Attribute::Tilt => self.tilt = value,
            Attribute::Hue => self.hue = value,
            Attribute::Sat => self.sat = value,
            Attribute::Zoom => self.zoom = value,
        }
    }

    /// Takes every value that `p` sets.
    pub fn apply(&mut self, partial: &PartialLook) {
        for (attr, value) in partial.iter() {
            self.set(attr, value);
        }
    }

    #[must_use]
    pub fn with(partial: &PartialLook) -> Self {
        let mut look = Self::default();
        look.apply(partial);
        look
    }

    /// Every value inside its range.
    #[must_use]
    pub fn clamped(mut self) -> Self {
        for attr in Attribute::ALL {
            self.set(attr, attr.clamp(self.get(attr)));
        }
        self
    }

    /// Red, green, blue from 0 to 1.
    #[must_use]
    pub fn rgb(&self) -> [f64; 3] {
        rgb(self.hue, self.sat)
    }
}

/// Hue (degrees) and saturation (%) to red, green, blue from 0 to 1.
#[must_use]
pub fn rgb(hue: f64, sat: f64) -> [f64; 3] {
    let hue_sector = hue.rem_euclid(360.0);
    let saturation = sat / 100.0;
    let channel = |n: f64| {
        let sector = (n + hue_sector / 60.0) % 6.0;
        1.0 - saturation * sector.min(4.0 - sector).clamp(0.0, 1.0)
    };
    [channel(5.0), channel(3.0), channel(1.0)]
}

#[cfg(test)]
#[path = "../../tests/fixtures/look.rs"]
mod tests;
