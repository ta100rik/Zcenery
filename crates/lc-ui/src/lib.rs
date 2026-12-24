//! Zcenery user interface: screen 1 and screen 2 as two windows (D41), or both in one window
//! with a switch when there is only one screen (D53).
//!
//! The light engine runs in its own thread at 44 Hz behind a mutex, so DMX keeps flowing while
//! the screens draw; the screens lock it once per frame.

//! Layout (D178): `shell` holds the app and its windows; `shared` the screens the console and
//! Studio both show; `console` what only the console has (Live); `studio` what only Studio has.
//! The small reusable components are in the `lc-widgets` crate. Two apps use this crate:
//! `apps/console` and `apps/studio`.

mod console;
mod shared;
mod shell;
mod studio;

pub(crate) use shell::app::{App, clock_text};
pub use shell::app::{TITLE_1, TITLE_2};
pub(crate) use shell::run::version;
pub use shell::run::{Program, run};
pub use shell::store;
pub(crate) use shell::views::{BTab, Dialog, FxTab, Mode, S2Tab, View};
pub use studio::stick::write_stick_cli;
