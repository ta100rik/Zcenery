//! What everything is made of. The names, colours and textures are those of the website's stage
//! (`apps/web/site/stage/materials.mjs`), so the two look alike.

use glam::Vec3;

/// A surface. The model files use these by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Material {
    Metal,
    Dark,
    Plastic,
    Rubber,
    Cloth,
    Grille,
    Case,
    Wood,
    Lacquer,
    Screen,
    Lens,
    Green,
    Amber,
    Blue,
    People,
    Deck,
    /// The venue's own floor, with a line every metre.
    Floor,
    /// The venue's walls and roof, seen from inside only.
    Wall,
    /// Heavy stage drapes.
    Drape,
    /// The brown wood of a bar or a table.
    Counter,
    Concrete,
    /// The front of an LED wall.
    Led,
}

impl Material {
    const ALL: [Self; 22] = [
        Self::Metal,
        Self::Dark,
        Self::Plastic,
        Self::Rubber,
        Self::Cloth,
        Self::Grille,
        Self::Case,
        Self::Wood,
        Self::Lacquer,
        Self::Screen,
        Self::Lens,
        Self::Green,
        Self::Amber,
        Self::Blue,
        Self::People,
        Self::Deck,
        Self::Floor,
        Self::Wall,
        Self::Drape,
        Self::Counter,
        Self::Concrete,
        Self::Led,
    ];

    /// The material a model file means.
    pub fn named(name: &str) -> Option<Self> {
        Some(match name {
            "metal" => Self::Metal,
            "dark" => Self::Dark,
            "plastic" => Self::Plastic,
            "rubber" => Self::Rubber,
            "cloth" => Self::Cloth,
            "grille" => Self::Grille,
            "case" => Self::Case,
            "wood" => Self::Wood,
            "lacquer" => Self::Lacquer,
            "screen" => Self::Screen,
            "lens" => Self::Lens,
            "green" => Self::Green,
            "amber" => Self::Amber,
            "blue" => Self::Blue,
            "people" => Self::People,
            _ => return None,
        })
    }

    fn surface(self) -> Surface {
        let plain = Surface::default();
        match self {
            Self::Metal => Surface {
                colour: 0xD5_D9_E0,
                metal: 0.75,
                bump: 0.4,
                reflects: 0.9,
                ..Surface::textured(Texture::Metal, 1.0)
            },
            Self::Dark => Surface {
                colour: 0x1B_1E_25,
                metal: 0.35,
                bump: 0.25,
                ..Surface::textured(Texture::Paint, 1.0)
            },
            Self::Plastic => Surface {
                colour: 0x15_17_1C,
                bump: 0.3,
                roughness: 0.9,
                ..Surface::textured(Texture::Paint, 1.0)
            },
            Self::Rubber => Surface {
                colour: 0x0B_0B_0D,
                roughness: 0.85,
                ..plain
            },
            Self::Cloth => Surface {
                colour: 0x0D_0E_12,
                bump: 0.8,
                ..Surface::textured(Texture::Cloth, 1.0)
            },
            Self::Grille => Surface {
                colour: 0x4A_4D_55,
                metal: 0.5,
                bump: 0.6,
                has_colour: true,
                ..Surface::textured(Texture::Grille, 0.7)
            },
            Self::Case => Surface {
                colour: 0x1E_2A_44,
                bump: 0.6,
                ..Surface::textured(Texture::Laminate, 0.6)
            },
            Self::Wood => Surface {
                colour: 0x17_18_1B,
                bump: 0.7,
                ..Surface::textured(Texture::Paint, 0.7)
            },
            Self::Lacquer => Surface {
                colour: 0xA3_13_1C,
                roughness: 0.18,
                ..plain
            },
            Self::Screen => Surface::glowing(0x05_07_0B, 0xFF_C8_60, 0.5),
            Self::Green => Surface::glowing(0x06_14_0A, 0x3E_E0_7A, 1.6),
            Self::Amber => Surface::glowing(0x1A_10_03, 0xFF_B2_24, 1.6),
            Self::Blue => Surface::glowing(0x04_12_1A, 0x38_D4_F2, 1.6),
            Self::Lens => Surface {
                colour: 0x20_24_2B,
                roughness: 0.08,
                reflects: 1.0,
                kind: Kind::Lamp,
                ..plain
            },
            Self::Led => Surface {
                colour: 0x07_08_0A,
                roughness: 0.55,
                kind: Kind::Lamp,
                ..plain
            },
            Self::People => Surface {
                roughness: 0.78,
                kind: Kind::Person,
                ..plain
            },
            Self::Deck => Surface {
                colour: 0xC4_C4_CC,
                bump: 0.8,
                has_colour: true,
                ..Surface::textured(Texture::Deck, 2.0)
            },
            Self::Floor => Surface {
                colour: 0x8C_90_9C,
                bump: 0.5,
                has_colour: true,
                kind: Kind::VenueFloor,
                ..Surface::textured(Texture::Floor, 4.0)
            },
            Self::Wall => Surface {
                colour: 0x50_55_61,
                bump: 0.12,
                has_colour: true,
                kind: Kind::OneSided,
                ..Surface::textured(Texture::Floor, 5.0)
            },
            Self::Drape => Surface {
                colour: 0x5A_18_28,
                bump: 0.25,
                ..Surface::textured(Texture::Cloth, 0.5)
            },
            Self::Counter => Surface {
                colour: 0x4B_36_27,
                roughness: 0.75,
                bump: 0.2,
                ..Surface::textured(Texture::Paint, 0.8)
            },
            Self::Concrete => Surface {
                colour: 0xA0_A4_AC,
                bump: 0.8,
                has_colour: true,
                ..Surface::textured(Texture::Floor, 3.0)
            },
        }
    }
}

/// How a material is drawn beyond its colour. The shader knows these by number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum Kind {
    Plain,
    /// Glows in the light of the thing it is on.
    Lamp,
    /// Skin and clothes from one picture of their own.
    Person,
    OneSided,
    /// One-sided, with a line every metre.
    VenueFloor,
}

struct Surface {
    colour: u32,
    metal: f32,
    roughness: f32,
    /// How deep the bumps look.
    bump: f32,
    /// How strongly the hall is reflected in it.
    reflects: f32,
    glow: u32,
    strength: f32,
    texture: Texture,
    /// The metres one texture covers.
    tile: f32,
    has_colour: bool,
    kind: Kind,
}

impl Default for Surface {
    fn default() -> Self {
        Self {
            colour: 0xFF_FF_FF,
            metal: 0.0,
            roughness: 1.0,
            bump: 0.0,
            reflects: 0.4,
            glow: 0,
            strength: 0.0,
            texture: Texture::Smooth,
            tile: 1.0,
            has_colour: false,
            kind: Kind::Plain,
        }
    }
}

impl Surface {
    fn textured(texture: Texture, tile: f32) -> Self {
        Self {
            texture,
            tile,
            ..Self::default()
        }
    }

    fn glowing(colour: u32, glow: u32, strength: f32) -> Self {
        Self {
            colour,
            glow,
            strength,
            roughness: 0.4,
            ..Self::default()
        }
    }

    /// As the shader reads it: four rows of four numbers.
    fn numbers(&self) -> [f32; SURFACE_NUMBERS] {
        let colour = linear(self.colour);
        let glow = linear(self.glow) * self.strength;
        [
            colour.x,
            colour.y,
            colour.z,
            self.metal,
            glow.x,
            glow.y,
            glow.z,
            f32::from(self.kind as u8),
            self.roughness,
            self.bump,
            self.reflects,
            1.0 / self.tile,
            f32::from(self.texture as u8),
            f32::from(u8::from(self.has_colour)),
            0.0,
            0.0,
        ]
    }
}

pub(crate) const SURFACE_NUMBERS: usize = 16;

/// All materials for the shader, in the order of [`Material`].
pub(crate) fn numbers() -> Vec<f32> {
    Material::ALL
        .iter()
        .flat_map(|material| material.surface().numbers())
        .collect()
}

/// A colour written as 0xRRGGBB, as amounts of light.
fn linear(colour: u32) -> Vec3 {
    let [_, red, green, blue] = colour.to_be_bytes();
    Vec3::new(red.into(), green.into(), blue.into()).map(|part| (part / 255.0).powf(2.2))
}

/// The repeating textures, in the order of the picture layers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Texture {
    Smooth,
    Deck,
    Floor,
    Metal,
    Paint,
    Grille,
    Laminate,
    Cloth,
}

/// The files of one texture.
pub(crate) struct TextureFiles {
    pub colour: Option<&'static [u8]>,
    pub bumps: &'static [u8],
    pub roughness: &'static [u8],
}

macro_rules! stage_file {
    ($name:literal) => {
        include_bytes!(concat!("../../../apps/web/site/assets/stage/", $name))
    };
}
pub(crate) use stage_file;

/// The files of every texture but the smooth one, in the order of [`Texture`].
pub(crate) const TEXTURES: [TextureFiles; 7] = [
    TextureFiles {
        colour: Some(stage_file!("deck-colour.webp")),
        bumps: stage_file!("deck-bumps.webp"),
        roughness: stage_file!("deck-roughness.webp"),
    },
    TextureFiles {
        colour: Some(stage_file!("floor-colour.webp")),
        bumps: stage_file!("floor-bumps.webp"),
        roughness: stage_file!("floor-roughness.webp"),
    },
    TextureFiles {
        colour: None,
        bumps: stage_file!("metal-bumps.webp"),
        roughness: stage_file!("metal-roughness.webp"),
    },
    TextureFiles {
        colour: None,
        bumps: stage_file!("paint-bumps.webp"),
        roughness: stage_file!("paint-roughness.webp"),
    },
    TextureFiles {
        colour: Some(stage_file!("grille-colour.webp")),
        bumps: stage_file!("grille-bumps.webp"),
        roughness: stage_file!("grille-roughness.webp"),
    },
    TextureFiles {
        colour: None,
        bumps: stage_file!("laminate-bumps.webp"),
        roughness: stage_file!("laminate-roughness.webp"),
    },
    TextureFiles {
        colour: None,
        bumps: stage_file!("cloth-bumps.webp"),
        roughness: stage_file!("cloth-roughness.webp"),
    },
];

pub(crate) const PEOPLE_COLOUR: &[u8] = stage_file!("people-colour.webp");
pub(crate) const PEOPLE_BUMPS: &[u8] = stage_file!("people-bumps.webp");

#[cfg(test)]
#[path = "../tests/materials.rs"]
mod tests;
