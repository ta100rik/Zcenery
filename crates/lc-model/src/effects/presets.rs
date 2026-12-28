//! Effect presets and the built-in effect library.

use serde::{Deserialize, Serialize};

use crate::{Attribute, Effect, PartialLook, Shape};

/// An effect the operator kept to use again, saved in the show: its wave, not its fixtures.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    pub fx: Effect,
}

/// The effect library (blocks in Build mode).
#[must_use]
pub fn effect_library() -> Vec<(&'static str, Effect)> {
    let tilt = PartialLook {
        tilt: Some(35.0),
        ..PartialLook::default()
    };
    let fx = |attr, shape, rate, size, spread, base: Option<PartialLook>| Effect {
        attr,
        shape,
        rate,
        size,
        spread,
        base,
        with: None,
        ids: vec![],
        grp: String::new(),
        beats: None,
        own_beat: None,
        steps: vec![],
        fade: 0.0,
        order: crate::Order::default(),
    };
    let circle = |rate, size, spread| Effect {
        with: Some(Attribute::Tilt),
        ..fx(Attribute::Pan, Shape::Sine, rate, size, spread, Some(tilt))
    };
    let colour = |hue: f64| {
        Some(PartialLook {
            hue: Some(hue),
            sat: Some(100.0),
            ..PartialLook::default()
        })
    };
    let sat = PartialLook {
        sat: Some(100.0),
        ..PartialLook::default()
    };
    vec![
        (
            "Wave",
            fx(Attribute::Dim, Shape::Sine, 0.5, 100.0, 360.0, None),
        ),
        (
            "Chase",
            fx(Attribute::Dim, Shape::Square, 1.0, 100.0, 360.0, None),
        ),
        (
            "Breathe",
            fx(Attribute::Dim, Shape::Sine, 0.25, 100.0, 0.0, None),
        ),
        (
            "Sweep",
            fx(Attribute::Pan, Shape::Sine, 0.25, 45.0, 180.0, Some(tilt)),
        ),
        (
            "Rainbow",
            fx(Attribute::Hue, Shape::Sine, 0.15, 180.0, 360.0, Some(sat)),
        ),
        (
            "Strobe",
            fx(Attribute::Dim, Shape::Square, 8.0, 100.0, 0.0, None),
        ),
        (
            "Sparkle",
            fx(Attribute::Dim, Shape::Pulse, 1.5, 100.0, 260.0, None),
        ),
        (
            "Ramp",
            fx(Attribute::Dim, Shape::Saw, 0.5, 100.0, 360.0, None),
        ),
        (
            "Pulse",
            fx(Attribute::Dim, Shape::Pulse, 1.0, 100.0, 0.0, None),
        ),
        (
            "Tilt wave",
            fx(Attribute::Tilt, Shape::Sine, 0.3, 30.0, 360.0, None),
        ),
        (
            "Ballyhoo",
            fx(Attribute::Pan, Shape::Sine, 0.5, 90.0, 90.0, Some(tilt)),
        ),
        (
            "Colour chase",
            fx(Attribute::Hue, Shape::Square, 0.5, 90.0, 360.0, Some(sat)),
        ),
        (
            "Pastel",
            fx(Attribute::Sat, Shape::Sine, 0.2, 100.0, 360.0, Some(sat)),
        ),
        (
            "Zoom pulse",
            fx(Attribute::Zoom, Shape::Sine, 0.3, 20.0, 0.0, None),
        ),
        (
            "Nod",
            fx(Attribute::Tilt, Shape::Square, 0.5, 20.0, 0.0, None),
        ),
        (
            "Zoom wave",
            fx(Attribute::Zoom, Shape::Sine, 0.4, 25.0, 360.0, None),
        ),
        // More effects (D86). Intensity:
        (
            "Twinkle",
            fx(Attribute::Dim, Shape::Random, 3.0, 100.0, 360.0, None),
        ),
        (
            "Fire",
            fx(
                Attribute::Dim,
                Shape::Random,
                7.0,
                100.0,
                260.0,
                colour(22.0),
            ),
        ),
        (
            "Lightning",
            fx(
                Attribute::Dim,
                Shape::Pulse,
                0.4,
                100.0,
                170.0,
                colour(220.0).map(|look| PartialLook {
                    sat: Some(20.0),
                    ..look
                }),
            ),
        ),
        (
            "Bounce",
            fx(Attribute::Dim, Shape::Bounce, 0.6, 100.0, 360.0, None),
        ),
        (
            "Bump",
            fx(Attribute::Dim, Shape::Saw, 2.0, 100.0, 0.0, None),
        ),
        (
            "Left to right",
            fx(Attribute::Dim, Shape::Pulse, 0.8, 100.0, 300.0, None),
        ),
        // Colour:
        (
            "Police",
            fx(
                Attribute::Hue,
                Shape::Square,
                1.5,
                60.0,
                180.0,
                colour(300.0),
            ),
        ),
        (
            "Fire colours",
            fx(
                Attribute::Hue,
                Shape::Random,
                4.0,
                18.0,
                360.0,
                colour(20.0),
            ),
        ),
        (
            "Ocean",
            fx(Attribute::Hue, Shape::Sine, 0.2, 35.0, 360.0, colour(205.0)),
        ),
        (
            "Colour fade",
            fx(Attribute::Hue, Shape::Saw, 0.1, 180.0, 0.0, Some(sat)),
        ),
        (
            "Colour pop",
            fx(Attribute::Hue, Shape::Random, 1.0, 180.0, 360.0, Some(sat)),
        ),
        // Movement:
        ("Circle", circle(0.3, 25.0, 0.0)),
        ("Circle chase", circle(0.3, 25.0, 360.0)),
        ("Big circle", circle(0.15, 50.0, 90.0)),
        (
            "Swing",
            fx(Attribute::Pan, Shape::Sine, 0.3, 60.0, 0.0, Some(tilt)),
        ),
        (
            "Shake",
            fx(Attribute::Pan, Shape::Random, 6.0, 6.0, 360.0, Some(tilt)),
        ),
        (
            "Fly out",
            fx(Attribute::Tilt, Shape::Bounce, 0.25, 40.0, 0.0, None),
        ),
        (
            "Tilt chase",
            fx(Attribute::Tilt, Shape::Saw, 0.5, 30.0, 360.0, None),
        ),
        // Beam:
        (
            "Zoom bounce",
            fx(Attribute::Zoom, Shape::Bounce, 0.5, 20.0, 360.0, None),
        ),
        (
            "Zoom snap",
            fx(Attribute::Zoom, Shape::Square, 1.0, 20.0, 180.0, None),
        ),
    ]
}
