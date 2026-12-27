//! The list of icons, and the SVG file each one is drawn from.

use eframe::egui::ImageSource;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Go,
    Back,
    Flash,
    Prev,
    Next,
    /// Next/Prev fixture (D130): an open chevron and a fixture dot, unlike Go and Back.
    FixPrev,
    FixNext,
    Folder,
    Gear,
    Saved,
    Select,
    Move,
    Rotate,
    Delete,
    Add,
    Close,
    Store,
    Update,
    Undo,
    Stop,
    Down,
    ZoomIn,
    ZoomOut,
    /// Two edges with an arrow between them: fit to the view.
    ZoomFit,
    Beat,
    Skip,
    /// A pencil: edit (D113).
    Edit,
    /// Two sheets: copy (D121).
    Copy,
    /// A clipboard: paste (D121).
    Paste,
    /// A wave: an effect (D123).
    Wave,
    /// An eye struck through: blind (D126).
    Blind,
    Eye,
    Find,
    /// An eraser: clear the whole programmer at once (D136).
    ClearAll,
    /// The line-up (D137): an artist, a song (a note), a scene (a stage in a beam).
    Artist,
    Song,
    Scene,
    /// A door: the walk-in lamps (D138).
    WalkInLights,
    /// A keyboard: the key map (D156).
    Keys,
    /// A ruler: measure on the stage (D166).
    Measure,
    /// A scene's special (D158): a star, and one icon per kind.
    Special,
    Strobe,
    Blinder,
    Blackout,
    /// The blackout special that keeps the door lit (D176).
    BlackoutDoor,
    Sweep,
    Chase,
    Burst,
    /// The on-screen keyboard (D164): shift (off, once, caps lock), backspace, enter, hide.
    Shift,
    ShiftOnce,
    CapsLock,
    Backspace,
    Enter,
    HideKeyboard,
    /// The keyboard docked to one side, for one hand.
    OneHanded,
    /// The keys smaller or bigger.
    KeySize,
    /// The parts of a scene: which lights, and their colour and position (effects: `Wave`).
    Lights,
    Colour,
    Position,
    /// The parts of a show: the room, its trusses, the 3D stage, DMX, outputs and power.
    Room,
    Truss,
    Stage,
    Dmx,
    Outputs,
    Power,
    /// Done.
    Check,
}

impl Icon {
    /// The icon of a scene's special (D158).
    #[must_use]
    pub const fn of(kind: lc_model::SpecialKind) -> Self {
        use lc_model::SpecialKind as K;
        match kind {
            K::Strobe => Self::Strobe,
            K::Blinder => Self::Blinder,
            K::Blackout => Self::Blackout,
            K::Sweep => Self::Sweep,
            K::Chase => Self::Chase,
            K::Burst => Self::Burst,
            K::Look => Self::Scene,
        }
    }

    pub(super) fn source(self) -> Option<ImageSource<'static>> {
        Some(match self {
            Self::Go => svg!("play-go"),
            Self::Back => svg!("play-back"),
            Self::Flash => svg!("play-flash"),
            Self::Folder => svg!("folder"),
            Self::Gear => svg!("set-gear"),
            Self::Saved => svg!("key-saved"),
            Self::Select => svg!("tool-select"),
            Self::Move => svg!("tool-move"),
            Self::Rotate => svg!("tool-rotate"),
            Self::Delete => svg!("tool-delete"),
            Self::Add => svg!("tool-add"),
            Self::Store => svg!("key-store"),
            Self::Update => svg!("key-update"),
            Self::Undo => svg!("key-undo"),
            Self::Edit => svg!("tool-edit"),
            Self::Blind => svg!("key-blind"),
            Self::Eye => svg!("key-eye"),
            Self::Find => svg!("key-find"),
            Self::ClearAll => svg!("key-clearall"),
            Self::Artist => svg!("lu-artist"),
            Self::Song => svg!("lu-song"),
            Self::Scene => svg!("lu-scene"),
            Self::WalkInLights => svg!("key-walk"),
            Self::Keys => svg!("key-keys"),
            Self::Special => svg!("spc-special"),
            Self::Strobe => svg!("spc-strobe"),
            Self::Blinder => svg!("spc-blinder"),
            Self::Blackout => svg!("spc-blackout"),
            Self::BlackoutDoor => svg!("spc-door"),
            Self::Sweep => svg!("spc-sweep"),
            Self::Chase => svg!("spc-chase"),
            Self::Burst => svg!("spc-burst"),
            Self::Lights => svg!("step-lights"),
            Self::Colour => svg!("attr-hue"),
            Self::Position => svg!("attr-pan"),
            Self::Room => svg!("step-room"),
            Self::Truss => svg!("step-truss"),
            Self::Stage => svg!("step-stage"),
            Self::Dmx => svg!("set-dmx"),
            Self::Outputs => svg!("set-net"),
            Self::Power => svg!("step-power"),
            Self::Check => svg!("step-check"),
            Self::Prev
            | Self::Next
            | Self::FixPrev
            | Self::FixNext
            | Self::Close
            | Self::Stop
            | Self::Down
            | Self::ZoomIn
            | Self::ZoomFit
            | Self::ZoomOut
            | Self::Beat
            | Self::Skip
            | Self::Copy
            | Self::Paste
            | Self::Measure
            | Self::Shift
            | Self::ShiftOnce
            | Self::CapsLock
            | Self::Backspace
            | Self::Enter
            | Self::HideKeyboard
            | Self::OneHanded
            | Self::KeySize
            | Self::Wave => return None,
        })
    }
}
