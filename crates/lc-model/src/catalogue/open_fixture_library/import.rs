//! Reading one Open Fixture Library fixture file: its modes and channels, what each channel
//! does, its colour wheel and how the fixture looks.

use super::{CatalogueFixture, FixtureMode};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

/// Hue and saturation (0 to 100) of a colour like `#ff8000`.
pub(super) fn hue_and_saturation(hex: &str) -> Option<[u16; 2]> {
    let digits = hex.strip_prefix('#')?;
    let value = u32::from_str_radix(digits.get(..6)?, 16).ok()?;
    let [red, green, blue] = [value >> 16, value >> 8, value].map(|x| f64::from(x & 0xff) / 255.0);
    let (max, min) = (red.max(green).max(blue), red.min(green).min(blue));
    let spread = max - min;
    let hue = if spread <= 0.0 {
        0.0
    } else if (max - red).abs() < f64::EPSILON {
        60.0 * ((green - blue) / spread).rem_euclid(6.0)
    } else if (max - green).abs() < f64::EPSILON {
        60.0 * ((blue - red) / spread + 2.0)
    } else {
        60.0 * ((red - green) / spread + 4.0)
    };
    let sat = if max <= 0.0 {
        0.0
    } else {
        spread / max * 100.0
    };
    Some([hue.round() as u16 % 360, sat.round() as u16])
}

/// The colour wheel of a fixture (D159): the channel that turns it and its colours, from
/// the channel's `WheelSlot` steps and the wheel's slots (open, or a colour).
fn colour_wheel<'a>(
    j: &Value,
    chans: impl Iterator<Item = (&'a String, &'a Value)>,
) -> Option<(String, Vec<[u16; 3]>)> {
    let wheels = j.get("wheels")?.as_object()?;
    for (key, ch) in chans {
        let mut out = vec![];
        for capability in caps(ch) {
            if capability.get("type").and_then(Value::as_str) != Some("WheelSlot") {
                continue;
            }
            let w = capability
                .get("wheel")
                .and_then(Value::as_str)
                .unwrap_or(key);
            let n = capability.get("slotNumber").and_then(Value::as_f64);
            let slot = n
                .filter(|n| n.fract() == 0.0 && *n >= 1.0)
                .and_then(|n| wheels.get(w)?.get("slots")?.get(n as usize - 1));
            let Some(slot) = slot else { continue };
            let hs = match slot.get("type").and_then(Value::as_str) {
                Some("Open") => Some([0, 0]),
                Some("Color") => slot
                    .get("colors")
                    .and_then(Value::as_array)
                    .and_then(|list| list.first())
                    .and_then(Value::as_str)
                    .and_then(hue_and_saturation),
                _ => None,
            };
            let range = capability.get("dmxRange").and_then(Value::as_array);
            let at = range
                .and_then(|range| {
                    Some((dmx_value(range.first()?)? + dmx_value(range.get(1)?)?) / 2)
                })
                .or_else(|| ch.get("defaultValue").and_then(dmx_value));
            if let (Some([hue, sat]), Some(at)) = (hs, at) {
                out.push([at, hue, sat]);
            }
        }
        // A wheel with colours, not only open and gobos.
        if out.iter().any(|x| x[2] > 0) {
            return Some((key.clone(), out));
        }
    }
    None
}

/// The built-in type a fixture works like, from its categories and name.
pub(crate) fn look_of(cats: &str, name: &str, gobo: bool) -> &'static str {
    let n = name.to_lowercase();
    let has = |w: &[&str]| w.iter().any(|x| n.contains(x));
    if cats.contains("Moving Head") || cats.contains("Scanner") {
        if has(&["beam", "sharpy"]) {
            "beam"
        } else if gobo {
            "spot"
        } else {
            "wash"
        }
    } else if has(&["source four", "ellipsoidal", "profile", "leko", "zoomspot"]) {
        "profile"
    } else if has(&["fresnel"]) {
        "fresnel"
    } else if cats.contains("Laser") {
        "laser"
    } else if cats.contains("Hazer") {
        "hazer"
    } else if cats.contains("Smoke") {
        "fog"
    } else if cats.contains("Blinder") {
        "blinder"
    } else if cats.contains("Strobe") && !cats.contains("Color Changer") {
        "strobe"
    } else if cats.contains("Pixel Bar") || cats.contains("Linear") {
        "bar"
    } else {
        "par"
    }
}

fn caps(ch: &Value) -> Vec<&Value> {
    match (ch.get("capability"), ch.get("capabilities")) {
        (Some(capability), _) => vec![capability],
        (None, Some(Value::Array(list))) => list.iter().collect(),
        _ => vec![],
    }
}

/// A DMX value from the file: a number, or a percentage ("50%").
fn dmx_value(value: &Value) -> Option<u16> {
    match value {
        Value::Number(n) => n.as_u64().and_then(|x| u16::try_from(x.min(255)).ok()),
        Value::String(text) => text
            .trim_end_matches('%')
            .parse::<f64>()
            .ok()
            .map(|pixel| (pixel.clamp(0.0, 100.0) * 2.55).round() as u16),
        _ => None,
    }
}

fn degrees(value: Option<&Value>) -> Option<f64> {
    value?.as_str()?.trim_end_matches("deg").parse().ok()
}

/// What one channel does: its letter and the value it must hold, if any.
fn role(ch: &Value) -> (char, Option<u16>) {
    let list = caps(ch);
    let first = list
        .first()
        .and_then(|capability| capability.get("type"))
        .and_then(Value::as_str);
    let fixed = ch.get("defaultValue").and_then(dmx_value);
    let role = match first {
        Some("Intensity") => 'D',
        Some("Pan") => 'P',
        Some("Tilt") => 'T',
        Some("Zoom") => 'Z',
        Some("ColorIntensity") => {
            match list[0].get("color").and_then(Value::as_str).unwrap_or("") {
                "Red" => 'R',
                "Green" => 'G',
                "Blue" => 'B',
                "White" | "Warm White" | "Cold White" => 'W',
                "Cyan" => 'C',
                "Magenta" => 'M',
                "Yellow" => 'Y',
                _ => '-',
            }
        }
        Some("ShutterStrobe") => {
            let open = list.iter().find(|capability| {
                capability.get("shutterEffect").and_then(Value::as_str) == Some("Open")
            });
            let value = open
                .and_then(|capability| capability.get("dmxRange"))
                .and_then(|range| range.get(0))
                .and_then(dmx_value)
                .or_else(|| open.map(|_| 255));
            return ('S', value.or(fixed));
        }
        _ => '-',
    };
    (role, if role == '-' { fixed } else { None })
}

/// The channel names of a mode, with matrix (pixel) channels written out.
fn mode_channels(j: &Value, mode: &Value) -> Vec<Option<String>> {
    let mut out = vec![];
    for capability in mode
        .get("channels")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        match capability {
            Value::String(text) => out.push(Some(text.clone())),
            Value::Object(object)
                if object.get("insert").and_then(Value::as_str) == Some("matrixChannels") =>
            {
                let pixels: Vec<String> = match object.get("repeatFor") {
                    Some(Value::Array(list)) => list
                        .iter()
                        .filter_map(|x| x.as_str().map(str::to_owned))
                        .collect(),
                    _ => pixel_keys(j),
                };
                let tpl: Vec<&str> = object
                    .get("templateChannels")
                    .and_then(Value::as_array)
                    .map(|list| list.iter().filter_map(Value::as_str).collect())
                    .unwrap_or_default();
                let per_pixel =
                    object.get("channelOrder").and_then(Value::as_str) != Some("perChannel");
                if per_pixel {
                    for pixel in &pixels {
                        out.extend(
                            tpl.iter()
                                .map(|template| Some(template.replace("$pixelKey", pixel))),
                        );
                    }
                } else {
                    for template in &tpl {
                        out.extend(
                            pixels
                                .iter()
                                .map(|pixel| Some(template.replace("$pixelKey", pixel))),
                        );
                    }
                }
            }
            _ => out.push(None),
        }
    }
    out
}

/// Every pixel of a matrix fixture, by key or by number.
fn pixel_keys(j: &Value) -> Vec<String> {
    let Some(mode) = j.get("matrix") else {
        return vec![];
    };
    if let Some(keys) = mode.get("pixelKeys") {
        let mut value = vec![];
        let mut walk = vec![keys];
        while let Some(x) = walk.pop() {
            match x {
                Value::Array(list) => walk.extend(list.iter().rev()),
                Value::String(text) => value.push(text.clone()),
                _ => {}
            }
        }
        return value;
    }
    let n: u64 = mode
        .get("pixelCount")
        .and_then(Value::as_array)
        .map_or(0, |list| list.iter().filter_map(Value::as_u64).product());
    (1..=n.min(512)).map(|i| i.to_string()).collect()
}

/// The channels a fixture file describes: its own, and the template channels that stand
/// for every pixel.
#[derive(Clone, Copy)]
struct Channels<'a> {
    own: Option<&'a serde_json::Map<String, Value>>,
    templates: Option<&'a serde_json::Map<String, Value>>,
}

impl<'a> Channels<'a> {
    fn of(fixture_file: &'a Value) -> Self {
        let object = |key: &str| fixture_file.get(key).and_then(Value::as_object);
        Self {
            own: object("availableChannels"),
            templates: object("templateChannels"),
        }
    }

    fn own(self) -> impl Iterator<Item = (&'a String, &'a Value)> {
        self.own.into_iter().flatten()
    }

    fn all(self) -> impl Iterator<Item = (&'a String, &'a Value)> {
        self.own().chain(self.templates.into_iter().flatten())
    }

    /// The channel of this name: one of the fixture's own, or the template it was made from.
    fn find(self, name: &str) -> Option<&'a Value> {
        self.own
            .and_then(|channels| channels.get(name))
            .or_else(|| {
                self.templates?
                    .iter()
                    .find(|(key, _)| {
                        let (prefix, suffix) = key.split_once("$pixelKey").unwrap_or((key, ""));
                        name.starts_with(prefix)
                            && name.ends_with(suffix)
                            && name.len() >= prefix.len() + suffix.len()
                    })
                    .map(|(_, value)| value)
            })
    }

    /// Fine channel name to the channel it refines.
    fn fine_channels(self) -> HashMap<String, String> {
        let mut fine = HashMap::new();
        for (key, channel) in self.all() {
            let aliases = channel
                .get("fineChannelAliases")
                .and_then(Value::as_array)
                .into_iter()
                .flatten();
            for alias in aliases.filter_map(Value::as_str) {
                fine.insert(alias.to_owned(), key.clone());
            }
        }
        fine
    }

    /// Every kind of thing the channels can do ("Pan", "Zoom", "WheelSlot"...).
    fn capability_types(self) -> HashSet<String> {
        self.all()
            .flat_map(|(_, channel)| caps(channel))
            .filter_map(|capability| capability.get("type").and_then(Value::as_str))
            .map(str::to_owned)
            .collect()
    }

    /// How far the fixture turns for this capability ("Pan" or "Tilt"), in degrees.
    fn swing(self, capability_type: &str) -> Option<f64> {
        self.own().find_map(|(_, channel)| {
            let capability = caps(channel).into_iter().find(|capability| {
                capability.get("type").and_then(Value::as_str) == Some(capability_type)
            })?;
            Some(degrees(capability.get("angleEnd"))? - degrees(capability.get("angleStart"))?)
        })
    }

    fn has_gobo(self) -> bool {
        self.own()
            .any(|(key, _)| key.to_lowercase().contains("gobo"))
    }
}

/// Reads one fixture file. `maker` and `key` name it in the catalogue.
#[must_use]
pub fn read_fixture(fixture_file: &Value, maker: &str, key: &str) -> Option<CatalogueFixture> {
    let name = fixture_file
        .get("name")?
        .as_str()?
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let modes = fixture_file.get("modes")?.as_array()?;
    if name.is_empty() || modes.is_empty() {
        return None;
    }
    let channels = Channels::of(fixture_file);
    let wheel = colour_wheel(fixture_file, channels.own());
    let wheel_channel = wheel.as_ref().map(|(channel, _)| channel.as_str());
    let fine = channels.fine_channels();
    let modes = modes
        .iter()
        .map(|mode| read_mode(fixture_file, mode, channels, &fine, wheel_channel))
        .filter(|mode| mode.1 > 0 && mode.1 <= 512)
        .collect::<Vec<_>>();
    if modes.is_empty() {
        return None;
    }
    let can = channels.capability_types();
    let pan_tilt = can.contains("Pan") && can.contains("Tilt");
    let has_colour = ["ColorIntensity", "ColorPreset", "WheelSlot"]
        .iter()
        .any(|colour_type| can.contains(*colour_type));
    Some(CatalogueFixture {
        watts: fixture_file
            .pointer("/physical/power")
            .and_then(Value::as_f64)
            .filter(|watts| *watts > 0.0),
        brand: maker.to_owned(),
        model: name.clone(),
        key: key.to_owned(),
        look: look_of(&categories(fixture_file), &name, channels.has_gobo()).to_owned(),
        pan_tilt: u8::from(pan_tilt),
        col: u8::from(has_colour),
        zoom: u8::from(can.contains("Zoom")),
        deg: lens_degrees(fixture_file),
        range: pan_tilt.then(|| {
            [
                channels.swing("Pan").unwrap_or(540.0),
                channels.swing("Tilt").unwrap_or(270.0),
            ]
        }),
        modes,
        wheel: wheel.map(|(_, colours)| colours).unwrap_or_default(),
    })
}

/// One DMX mode: a letter per channel for what it does, and the channels that must hold
/// a fixed value.
fn read_mode(
    fixture_file: &Value,
    mode: &Value,
    channels: Channels,
    fine: &HashMap<String, String>,
    wheel_channel: Option<&str>,
) -> FixtureMode {
    let mut map = String::new();
    let mut fixed = vec![];
    for (slot, channel_name) in mode_channels(fixture_file, mode).iter().enumerate() {
        let (letter, fixed_value) = match channel_name {
            None => ('-', None),
            Some(name) => match fine.get(name) {
                Some(main) => (fine_letter(channels.find(main)), None),
                None if wheel_channel == Some(name.as_str()) => ('K', None),
                None => channels.find(name).map_or(('-', None), role),
            },
        };
        map.push(letter);
        if let (Some(value), Ok(slot)) =
            (fixed_value.filter(|value| *value > 0), u16::try_from(slot))
        {
            fixed.push([slot, value]);
        }
    }
    let name = mode
        .get("shortName")
        .or_else(|| mode.get("name"))
        .and_then(Value::as_str)
        .unwrap_or("Mode")
        .to_owned();
    FixtureMode(
        name,
        u16::try_from(map.len()).unwrap_or(u16::MAX),
        map,
        fixed,
    )
}

/// The letter of a fine channel: the lower case of its main channel's letter for dimmer,
/// pan, tilt and zoom; other fine channels are not used.
fn fine_letter(main_channel: Option<&Value>) -> char {
    let main_letter = main_channel.map_or('-', |channel| role(channel).0);
    if "DPTZ".contains(main_letter) {
        main_letter.to_ascii_lowercase()
    } else {
        '-'
    }
}

/// The fixture's categories as one text ("Moving Head Color Changer").
fn categories(fixture_file: &Value) -> String {
    fixture_file
        .get("categories")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default()
}

/// The narrowest and widest beam of the lens, in degrees.
fn lens_degrees(fixture_file: &Value) -> Option<[f64; 2]> {
    let list = fixture_file
        .pointer("/physical/lens/degreesMinMax")
        .and_then(Value::as_array)?;
    Some([list.first()?.as_f64()?, list.get(1)?.as_f64()?])
}
