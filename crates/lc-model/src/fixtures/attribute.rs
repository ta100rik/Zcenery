//! Attributes: intensity, colour, position and the rest.

use serde::{Deserialize, Serialize};

/// One controllable attribute. Values are kept in operator units (%, degrees), as in the show file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Attribute {
    Dim,
    Pan,
    Tilt,
    Hue,
    Sat,
    Zoom,
}

/// Range and step of an attribute; also the order of the encoders (D44).
#[derive(Debug)]
pub struct AttributeInfo {
    pub attr: Attribute,
    pub name: &'static str,
    pub min: f64,
    pub max: f64,
    pub unit: &'static str,
    /// Change per encoder detent.
    pub step: f64,
    /// Colour goes round: 359 + 1 = 0.
    pub wrap: bool,
}

pub const ATTRIBUTES: [AttributeInfo; 6] = [
    AttributeInfo {
        attr: Attribute::Dim,
        name: "Dimmer",
        min: 0.0,
        max: 100.0,
        unit: "%",
        step: 1.0,
        wrap: false,
    },
    AttributeInfo {
        attr: Attribute::Pan,
        name: "Pan",
        min: -90.0,
        max: 90.0,
        unit: "°",
        step: 1.0,
        wrap: false,
    },
    AttributeInfo {
        attr: Attribute::Tilt,
        name: "Tilt",
        min: -90.0,
        max: 90.0,
        unit: "°",
        step: 1.0,
        wrap: false,
    },
    AttributeInfo {
        attr: Attribute::Hue,
        name: "Colour",
        min: 0.0,
        max: 359.0,
        unit: "°",
        step: 3.0,
        wrap: true,
    },
    AttributeInfo {
        attr: Attribute::Sat,
        name: "Saturation",
        min: 0.0,
        max: 100.0,
        unit: "%",
        step: 1.0,
        wrap: false,
    },
    AttributeInfo {
        attr: Attribute::Zoom,
        name: "Zoom",
        min: 5.0,
        max: 50.0,
        unit: "°",
        step: 0.5,
        wrap: false,
    },
];

impl Attribute {
    pub const ALL: [Self; 6] = [
        Self::Dim,
        Self::Pan,
        Self::Tilt,
        Self::Hue,
        Self::Sat,
        Self::Zoom,
    ];

    #[must_use]
    pub const fn info(self) -> &'static AttributeInfo {
        &ATTRIBUTES[self as usize]
    }

    /// Keeps a value inside the attribute's range (colour wraps round).
    #[must_use]
    pub fn clamp(self, value: f64) -> f64 {
        let i = self.info();
        if i.wrap {
            value.rem_euclid(360.0)
        } else {
            value.clamp(i.min, i.max)
        }
    }
}
