//! What the app can show: its mode, the view and tabs of each screen, and the open dialog.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    Scenery,
    Build,
    Live,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum View {
    Stage,
    /// The line-up: artists, songs and their scenes (D119).
    Lineup,
    Fixtures,
    Outputs,
    /// Power and DMX planning (D183).
    Plan,
    /// Live only: colour and position palettes as big touch buttons (D214).
    Palettes,
}

/// Which effect presets show on the Effects page: all, one kind, or the operator's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FxTab {
    All,
    Kind(lc_model::EffectKind),
    Mine,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum S2Tab {
    Exec,
    Magic,
    /// Live: pick fixtures and change their colour and brightness (D82).
    Look,
    /// Live: effect shapes on a group (D224).
    Effects,
}

/// Build mode's four pages on screen 2: everything pre-programmed in one place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BTab {
    Groups,
    Colour,
    Position,
    Effects,
    /// The line-up as a Gantt chart (D103).
    Lineup,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Dialog {
    Welcome,
    Files,
    Settings,
    /// Give a fader, cue or own colour/position a new name.
    Rename(lc_engine::Named),
    /// The key map (D156).
    Keys,
    /// Studio: who are you (D185).
    /// Studio: make a USB stick (D186).
    Stick,
    /// Studio: save the rig as a venue template, and the saved ones (D196).
    Venue,
    /// Studio: the show's history and the author key (D175).
    History,
    /// Studio: check for and install a newer version (SCRUM-26).
    Updates,
    /// Studio: find, share and keep up library files (D187).
    Library,
    /// Studio: find fixtures online (Open Fixture Library, GDTF Share).
    Online,
    /// Console: test the wing's faders, motors, keys and lights (D203).
    WingTest,
    /// Console: fixtures found on a DMX line with RDM (D211).
    Rdm,
    /// Live on a desktop: closing it while a song plays.
    CloseLive,
    /// Console: how the watched fixtures are doing (D226).
    Health,
}
