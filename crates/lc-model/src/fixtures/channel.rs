//! One DMX channel of a fixture type.

/// One DMX channel of the simple built-in profiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    Dim,
    Pan,
    Tilt,
    Red,
    Green,
    Blue,
    Zoom,
}

impl Channel {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Dim => "Dim",
            Self::Pan => "Pan",
            Self::Tilt => "Tilt",
            Self::Red => "Red",
            Self::Green => "Green",
            Self::Blue => "Blue",
            Self::Zoom => "Zoom",
        }
    }
}
