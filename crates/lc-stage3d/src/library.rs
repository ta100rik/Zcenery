//! The models of a fixed size: lights, people and gear, from the model files.

use std::collections::HashMap;

use crate::glb;
use crate::materials::stage_file;
use crate::shapes::Mesh;

/// A model from the model files. Models look towards +z; lights shine along -y, with their
/// origin where they tilt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Model {
    /// One metre of truss along x.
    Truss,
    HeadBase,
    HeadYoke,
    Head,
    HeadLens,
    Bracket,
    FloorStand,
    Par,
    Profile,
    Fresnel,
    LedBar,
    Strobe,
    Laser,
    Hazer,
    Speaker,
    LineArray,
    /// One square metre of LED wall from behind; its back looks along +z.
    WallBack,
    Chair,
    DeskGear,
    Singer,
    Guitarist,
    Bassist,
    Guitar,
    Bass,
    Microphone,
}

impl Model {
    pub(crate) const ALL: [Self; 25] = [
        Self::Truss,
        Self::HeadBase,
        Self::HeadYoke,
        Self::Head,
        Self::HeadLens,
        Self::Bracket,
        Self::FloorStand,
        Self::Par,
        Self::Profile,
        Self::Fresnel,
        Self::LedBar,
        Self::Strobe,
        Self::Laser,
        Self::Hazer,
        Self::Speaker,
        Self::LineArray,
        Self::WallBack,
        Self::Chair,
        Self::DeskGear,
        Self::Singer,
        Self::Guitarist,
        Self::Bassist,
        Self::Guitar,
        Self::Bass,
        Self::Microphone,
    ];

    /// Its name in the model files.
    const fn name(self) -> &'static str {
        match self {
            Self::Truss => "truss",
            Self::HeadBase => "lamp-base",
            Self::HeadYoke => "lamp-yoke",
            Self::Head => "lamp-head",
            Self::HeadLens => "lamp-lens",
            Self::Bracket => "bracket",
            Self::FloorStand => "floor-stand",
            Self::Par => "par",
            Self::Profile => "profile",
            Self::Fresnel => "fresnel",
            Self::LedBar => "led-bar",
            Self::Strobe => "strobe",
            Self::Laser => "laser",
            Self::Hazer => "hazer",
            Self::Speaker => "speaker",
            Self::LineArray => "line-array",
            Self::WallBack => "wall-back",
            Self::Chair => "chair",
            Self::DeskGear => "desk-gear",
            Self::Singer => "singer",
            Self::Guitarist => "guitarist",
            Self::Bassist => "bassist",
            Self::Guitar => "guitar",
            Self::Bass => "bass",
            Self::Microphone => "microphone",
        }
    }
}

/// The model files: the website's people and gear, and the lights and furniture made for here.
const FILES: [&[u8]; 3] = [
    stage_file!("people.glb"),
    stage_file!("parts.glb"),
    include_bytes!("../assets/gear.glb"),
];

/// Every model as triangles, or None when a file misses one.
pub(crate) fn read_all() -> Option<HashMap<Model, Mesh>> {
    let mut found = HashMap::new();
    for file in FILES {
        found.extend(glb::read(file)?);
    }
    Model::ALL
        .into_iter()
        .map(|model| Some((model, found.remove(model.name())?)))
        .collect()
}

#[cfg(test)]
#[path = "../tests/library.rs"]
mod tests;
