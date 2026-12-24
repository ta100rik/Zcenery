//! The application layer (D178): what the console needs from the outside world, as ports,
//! and the engine loop that runs on them.
//!
//! The domain (`lc-model`, `lc-engine`) knows no files, devices or threads. The adapters
//! (`lc-store` for files, `lc-io` for DMX and the fader wing) implement the ports here, and
//! the screens (`lc-ui`) drive the engine through them.

pub mod app_package;
mod engine_loop;
mod ports;
pub mod wing;

pub use engine_loop::{Shared, lock, spawn_engine};
pub use ports::{DmxOut, Frame, Place, ShowStore, WingPort};
pub use wing::{WingLink, WingTest, spawn_wing};
