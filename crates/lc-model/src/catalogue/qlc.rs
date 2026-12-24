//! QLC+ fixture files (Zyad picked it, 24 Dec): a `.qxf` is the XML that the free QLC+
//! lighting software keeps for each fixture, from its library on GitHub (Apache License
//! 2.0). Its modes become the same real channel layouts as an Open Fixture Library fixture
//! ([`CatalogueFixture`]), so a QLC+ fixture plays like one from the built-in catalogue.

use crate::{CatalogueFixture, FixtureMode, look_of};

use roxmltree::Node;
use std::collections::HashMap;

/// What one channel of the fixture does, read from its `Preset` or its `Group`.
struct Channel {
    /// The layout letter (see [`FixtureMode`]).
    letter: char,
    /// A value it must hold so the light shows: the shutter's "open".
    open_at: Option<u16>,
    is_gobo: bool,
}

/// The maker, the model and the type of light (such as "Moving Head") of a `.qxf` file,
/// for the list of fixtures to search.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    pub brand: String,
    pub model: String,
    pub kind: String,
}

/// The maker, model and type of a `.qxf` file; None when it is not a QLC+ fixture.
#[must_use]
pub fn summary(text: &str) -> Option<Summary> {
    let doc = parse(text).ok()?;
    let root = fixture_definition(&doc).ok()?;
    Some(Summary {
        brand: child_text(root, "Manufacturer"),
        model: child_text(root, "Model"),
        kind: child_text(root, "Type"),
    })
}

/// Reads a `.qxf` file.
///
/// # Errors
/// Damaged XML, not a QLC+ fixture, or no mode Zcenery can use.
pub fn read(text: &str) -> Result<CatalogueFixture, String> {
    let doc = parse(text)?;
    let root = fixture_definition(&doc)?;
    let brand = child_text(root, "Manufacturer");
    let model = child_text(root, "Model");
    let kind = child_text(root, "Type");
    let channels: HashMap<&str, Channel> = children(root, "Channel")
        .filter_map(|node| Some((node.attribute("Name")?, read_channel(node))))
        .collect();
    let modes: Vec<FixtureMode> = children(root, "Mode")
        .filter_map(|mode| read_mode(mode, &channels))
        .collect();
    if modes.is_empty() {
        return Err("no mode in the file".into());
    }
    let letters: String = modes.iter().map(|mode| mode.2.as_str()).collect();
    let has = |letter: char| letters.contains(letter);
    let pan_tilt = has('P') && has('T');
    let gobo = channels.values().any(|channel| channel.is_gobo);
    let physical = root.children().find(|node| node.has_tag_name("Physical"));
    let number = |tag: &str, attribute: &str| {
        physical
            .and_then(|physical| physical.children().find(|node| node.has_tag_name(tag)))
            .and_then(|node| node.attribute(attribute)?.trim().parse::<f64>().ok())
            .filter(|value| value.is_finite() && *value > 0.0)
    };
    let beam = number("Lens", "DegreesMin").zip(number("Lens", "DegreesMax"));
    let reach = number("Focus", "PanMax").zip(number("Focus", "TiltMax"));
    Ok(CatalogueFixture {
        look: look_of(&kind, &model, gobo).to_owned(),
        brand,
        model,
        key: String::new(),
        pan_tilt: u8::from(pan_tilt),
        col: u8::from("RGBWCMYK".chars().any(has)),
        zoom: u8::from(has('Z')),
        deg: beam.map(|(least, most)| [least, most]),
        range: if pan_tilt {
            reach.map(|(pan, tilt)| [pan, tilt])
        } else {
            None
        },
        modes,
        wheel: Vec::new(),
        watts: number("Technical", "PowerConsumption"),
    })
}

/// The XML of a `.qxf` file. QLC+ files start with a `<!DOCTYPE>` line, so it is allowed.
fn parse(text: &str) -> Result<roxmltree::Document<'_>, String> {
    let options = roxmltree::ParsingOptions {
        allow_dtd: true,
        ..roxmltree::ParsingOptions::default()
    };
    roxmltree::Document::parse_with_options(text, options).map_err(|err| err.to_string())
}

/// The file's `<FixtureDefinition>`.
fn fixture_definition<'a, 'input>(
    doc: &'a roxmltree::Document<'input>,
) -> Result<Node<'a, 'input>, String> {
    let root = doc.root_element();
    if root.has_tag_name("FixtureDefinition") {
        Ok(root)
    } else {
        Err("not a QLC+ fixture file".into())
    }
}

/// The direct children of `node` with this tag.
fn children<'a, 'input>(
    node: Node<'a, 'input>,
    tag: &'static str,
) -> impl Iterator<Item = Node<'a, 'input>> {
    node.children().filter(move |child| child.has_tag_name(tag))
}

/// The trimmed text of the first child with this tag, or "".
fn child_text(node: Node, tag: &'static str) -> String {
    children(node, tag)
        .next()
        .and_then(|child| child.text())
        .unwrap_or("")
        .trim()
        .to_owned()
}

/// One `<Channel>` of the fixture: what it does, from its preset first, else its group.
fn read_channel(node: Node) -> Channel {
    let group = children(node, "Group").next();
    let group_name = group.and_then(|group| group.text()).unwrap_or("").trim();
    let is_fine = group.and_then(|group| group.attribute("Byte")) == Some("1");
    let letter = node
        .attribute("Preset")
        .map(preset_letter)
        .unwrap_or_else(|| group_letter(group_name, &child_text(node, "Colour"), is_fine));
    let open_at = if group_name == "Maintenance" {
        // A maintenance channel's "open" is a command, such as "Shutter reset": holding it
        // would keep resetting the light, so it is never held.
        None
    } else {
        children(node, "Capability")
            .find(|capability| capability.attribute("Preset") == Some("ShutterOpen"))
            .and_then(|capability| capability.attribute("Min")?.parse().ok())
    };
    Channel {
        letter,
        open_at,
        is_gobo: group_name == "Gobo",
    }
}

/// The layout letter of a QLC+ channel preset, such as `PositionPan` or `IntensityRed`.
fn preset_letter(preset: &str) -> char {
    match preset {
        "PositionPan" => 'P',
        "PositionPanFine" => 'p',
        "PositionTilt" => 'T',
        "PositionTiltFine" => 't',
        "IntensityMasterDimmer" | "IntensityDimmer" => 'D',
        "IntensityMasterDimmerFine" | "IntensityDimmerFine" => 'd',
        "IntensityRed" => 'R',
        "IntensityGreen" => 'G',
        "IntensityBlue" => 'B',
        "IntensityWhite" => 'W',
        "IntensityCyan" => 'C',
        "IntensityMagenta" => 'M',
        "IntensityYellow" => 'Y',
        "ColorMacro" | "ColorWheel" => 'K',
        "BeamZoomFine" => 'z',
        _ if preset.starts_with("BeamZoom") => 'Z',
        _ if preset.starts_with("Shutter") => 'S',
        _ => '-',
    }
}

/// The layout letter of a channel without a preset: from its group, and for an intensity
/// its colour.
fn group_letter(group: &str, colour: &str, is_fine: bool) -> char {
    let main = match (group, colour) {
        ("Pan", _) => 'P',
        ("Tilt", _) => 'T',
        ("Intensity", "Red") => 'R',
        ("Intensity", "Green") => 'G',
        ("Intensity", "Blue") => 'B',
        ("Intensity", "White") => 'W',
        ("Intensity", "Cyan") => 'C',
        ("Intensity", "Magenta") => 'M',
        ("Intensity", "Yellow") => 'Y',
        ("Intensity", "") => 'D',
        ("Colour", _) => 'K',
        ("Shutter", _) => 'S',
        _ => '-',
    };
    match (is_fine, main) {
        (false, _) => main,
        (true, 'P' | 'T' | 'D') => main.to_ascii_lowercase(),
        (true, _) => '-',
    }
}

/// One `<Mode>`: its channels in order become the layout, and a shutter keeps its "open"
/// value. None for a mode without channels or with more than 512.
fn read_mode(mode: Node, channels: &HashMap<&str, Channel>) -> Option<FixtureMode> {
    let mut slots: Vec<(usize, &str)> = children(mode, "Channel")
        .filter_map(|slot| {
            let number: usize = slot.attribute("Number")?.trim().parse().ok()?;
            Some((number, slot.text().unwrap_or("").trim()))
        })
        .collect();
    slots.sort_by_key(|(number, _)| *number);
    let count = slots.last().map(|(number, _)| number + 1)?;
    if count > 512 {
        return None;
    }
    let mut map = vec!['-'; count];
    let mut fixed = Vec::new();
    for (number, name) in slots {
        let Some(channel) = channels.get(name) else {
            continue;
        };
        map[number] = channel.letter;
        if let (Some(open), Ok(index)) = (channel.open_at, u16::try_from(number))
            && open > 0
        {
            // A channel with an "open" works as the shutter, also when it is a combined
            // dimmer/strobe channel: open while the light is on, closed (0) when it is off.
            map[number] = 'S';
            fixed.push([index, open]);
        }
    }
    Some(FixtureMode(
        mode.attribute("Name").unwrap_or("Mode").to_owned(),
        u16::try_from(count).ok()?,
        map.into_iter().collect(),
        fixed,
    ))
}

#[cfg(test)]
#[path = "../../tests/catalogue/qlc.rs"]
mod tests;
