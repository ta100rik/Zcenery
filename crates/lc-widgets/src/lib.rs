//! Zcenery's reusable UI components (D178): the look (colours, fonts, buttons, chips, cards),
//! icons, the colour picker, the on-screen keyboard and the 3D stage.
//!
//! Like React components, each one takes what it shows as arguments and gives back what the
//! user did; none of them can reach the app's state. The shell and the screens are in `lc-ui`.

pub mod colour;
pub mod icons;
pub mod keyboard;
pub mod stage;
pub mod theme;
