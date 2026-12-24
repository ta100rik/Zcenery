//! GDTF fixture files (Zyad picked it, 20 Dec): a `.gdtf` is a zip with `description.xml`,
//! the maker's own description of a fixture. Its DMX modes become the same real channel
//! layouts as an Open Fixture Library fixture ([`CatalogueFixture`]), so a GDTF fixture plays like one
//! from the built-in catalogue.

use crate::{CatalogueFixture, FixtureMode, look_of};

use std::collections::HashSet;
use std::io::Read;

/// The layout letter of a GDTF attribute (see [`FixtureMode`]): dimmer, pan, tilt, colour,
/// colour mixing, colour wheel, zoom, shutter; `-` for anything else.
fn letter(attribute: &str) -> char {
    match attribute {
        "Dimmer" => 'D',
        "Pan" => 'P',
        "Tilt" => 'T',
        "ColorAdd_R" | "ColorRGB_Red" => 'R',
        "ColorAdd_G" | "ColorRGB_Green" => 'G',
        "ColorAdd_B" | "ColorRGB_Blue" => 'B',
        "ColorAdd_W" | "ColorRGB_White" => 'W',
        "ColorSub_C" | "ColorAdd_C" => 'C',
        "ColorSub_M" | "ColorAdd_M" => 'M',
        "ColorSub_Y" | "ColorAdd_Y" => 'Y',
        "Color1" | "Color2" => 'K',
        "Zoom" => 'Z',
        _ if attribute.starts_with("Shutter") => 'S',
        _ => '-',
    }
}

/// A DMX value from GDTF's "value/bytes" (e.g. "128/1", "32768/2"), as one byte.
fn dmx_byte(text: &str) -> Option<u16> {
    let (value, bytes) = text.split_once('/').unwrap_or((text, "1"));
    let value: u32 = value.trim().parse().ok()?;
    let bytes: u32 = bytes.trim().parse().ok()?;
    let shift = 8 * bytes.saturating_sub(1);
    u16::try_from(value >> shift).ok()
}

fn number(text: Option<&str>) -> Option<f64> {
    text?
        .trim()
        .parse()
        .ok()
        .filter(|value: &f64| value.is_finite())
}

/// Reads a `.gdtf` file.
///
/// # Errors
/// Not a zip, no `description.xml`, damaged XML, or no DMX mode Zcenery can use.
pub fn read(bytes: &[u8]) -> Result<CatalogueFixture, String> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes))
        .map_err(|_| "not a GDTF file (no zip)".to_owned())?;
    let mut text = String::new();
    zip.by_name("description.xml")
        .map_err(|_| "not a GDTF file (no description.xml)".to_owned())?
        .read_to_string(&mut text)
        .map_err(|err| err.to_string())?;
    description(&text)
}

/// Reads GDTF's `description.xml`.
///
/// # Errors
/// Damaged XML, no fixture type, or no DMX mode Zcenery can use.
pub fn description(text: &str) -> Result<CatalogueFixture, String> {
    let doc = roxmltree::Document::parse(text).map_err(|err| err.to_string())?;
    let fixture = doc
        .descendants()
        .find(|node| node.has_tag_name("FixtureType"))
        .ok_or("no FixtureType in the file")?;
    let (brand, name) = brand_and_model(fixture);
    let mut attributes = HashSet::new();
    let modes: Vec<FixtureMode> = doc
        .descendants()
        .filter(|node| node.has_tag_name("DMXMode"))
        .filter_map(|mode| read_mode(mode, &mut attributes))
        .collect();
    if modes.is_empty() {
        return Err("no DMX mode in the file".into());
    }
    let has = |name: &str| attributes.contains(name);
    let pan_tilt = has("Pan") && has("Tilt");
    let gobo = attributes.iter().any(|name| name.starts_with("Gobo"));
    let categories = format!(
        "{} {} {}",
        if pan_tilt { "Moving Head" } else { "" },
        if has("Zoom") { "Zoom" } else { "" },
        fixture.attribute("Description").unwrap_or("")
    );
    let beam_number = |attribute: &str| {
        doc.descendants()
            .filter(|node| node.has_tag_name("Beam"))
            .find_map(|beam| number(beam.attribute(attribute)))
    };
    let angle = beam_number("BeamAngle");
    Ok(CatalogueFixture {
        brand,
        model: name.clone(),
        key: String::new(),
        look: look_of(&categories, &name, gobo).to_owned(),
        pan_tilt: u8::from(pan_tilt),
        col: u8::from(attributes.iter().any(|name| name.starts_with("Color"))),
        zoom: u8::from(has("Zoom")),
        deg: angle.map(|angle| [angle, angle]),
        range: pan_tilt.then_some([540.0, 270.0]),
        modes,
        wheel: Vec::new(),
        watts: beam_number("PowerConsumption").filter(|watts| *watts > 0.0),
    })
}

/// The maker and the model's name, with single spaces.
fn brand_and_model(fixture: roxmltree::Node) -> (String, String) {
    let name = fixture
        .attribute("LongName")
        .filter(|name| !name.trim().is_empty())
        .or_else(|| fixture.attribute("Name"))
        .unwrap_or("GDTF fixture")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let brand = fixture
        .attribute("Manufacturer")
        .unwrap_or("")
        .trim()
        .to_owned();
    // Makers often repeat their name in LongName ("Acme Spot 300" by Acme).
    let name = match name.strip_prefix(&brand) {
        Some(rest) if !brand.is_empty() && rest.starts_with(' ') => rest.trim().to_owned(),
        _ => name,
    };
    (brand, name)
}

/// One channel of a DMX mode: where it sits (1-based, then its fine channels), its
/// attribute and the value it holds by default.
struct Channel<'a> {
    offsets: Vec<usize>,
    attribute: &'a str,
    default: u16,
}

impl<'a> Channel<'a> {
    /// None for a channel of another DMX break (only the first is the fixture's own
    /// address) or without a place.
    fn read(channel: roxmltree::Node<'a, '_>) -> Option<Self> {
        if channel.attribute("DMXBreak").unwrap_or("1").trim() != "1" {
            return None;
        }
        let offsets: Vec<usize> = channel
            .attribute("Offset")
            .unwrap_or("")
            .split(',')
            .filter_map(|offset| offset.trim().parse().ok())
            .filter(|offset| *offset >= 1)
            .collect();
        if offsets.is_empty() {
            return None;
        }
        let attribute = channel
            .descendants()
            .find(|node| node.has_tag_name("LogicalChannel"))
            .and_then(|logical| logical.attribute("Attribute"))
            .unwrap_or("");
        let default = channel
            .attribute("Default")
            .or_else(|| {
                channel
                    .descendants()
                    .find(|node| node.has_tag_name("ChannelFunction"))
                    .and_then(|function| function.attribute("Default"))
            })
            .and_then(dmx_byte)
            .unwrap_or(0);
        Some(Self {
            offsets,
            attribute,
            default,
        })
    }
}

/// One DMX mode as a layout: a letter per channel, and the channels that must hold a
/// value. Adds the mode's attributes to `attributes`. None for a mode without channels
/// or with more than 512.
fn read_mode(mode: roxmltree::Node, attributes: &mut HashSet<String>) -> Option<FixtureMode> {
    // Channel number (1-based) → letter, and fixed values for the rest.
    let mut slots: Vec<(usize, char)> = Vec::new();
    let mut fixed = Vec::new();
    let channels = mode
        .descendants()
        .filter(|node| node.has_tag_name("DMXChannel"))
        .filter_map(Channel::read);
    for channel in channels {
        attributes.insert(channel.attribute.to_owned());
        let first = channel.offsets[0];
        let main = letter(channel.attribute);
        slots.push((first, main));
        let fine_letter = if "DPTZ".contains(main) {
            main.to_ascii_lowercase()
        } else {
            '-'
        };
        for fine in channel.offsets.iter().skip(1) {
            slots.push((*fine, fine_letter));
        }
        // A channel that must hold a value (shutter open, a default) keeps it.
        if channel.default > 0
            && "-S".contains(main)
            && let Ok(index) = u16::try_from(first - 1)
        {
            fixed.push([index, channel.default]);
        }
    }
    let count = slots.iter().map(|(at, _)| *at).max().unwrap_or(0);
    if count == 0 || count > 512 {
        return None;
    }
    let mut map: Vec<char> = vec!['-'; count];
    for (at, role) in slots {
        map[at - 1] = role;
    }
    Some(FixtureMode(
        mode.attribute("Name").unwrap_or("Mode").to_owned(),
        u16::try_from(count).unwrap_or(u16::MAX),
        map.into_iter().collect(),
        fixed,
    ))
}

#[cfg(test)]
#[path = "../../tests/catalogue/gdtf.rs"]
mod tests;
