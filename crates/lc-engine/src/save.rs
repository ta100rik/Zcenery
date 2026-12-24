//! What is saved with the show besides the show itself (D89): the grand master, the
//! programmer, the selection and Haze.

use crate::Engine;
use lc_model::{SavedProgrammer, SavedState};

impl Engine {
    /// How the console stands now, to save with the show.
    #[must_use]
    pub fn playback(&self) -> SavedState {
        let busy = !self.programmer.values.is_empty() || !self.programmer.parts.is_empty();
        SavedState {
            grand_master: self.output.grand_master,
            prog: busy.then(|| SavedProgrammer {
                values: self.programmer.values.clone(),
                parts: self.programmer.parts.clone(),
            }),
            sel: self.programmer.selection.clone(),
            haze: self.output.haze,
        }
    }

    /// The show as `.zhow` text, with the console as it stands now.
    #[must_use]
    pub fn show_json(&mut self) -> String {
        self.show.playback = Some(self.playback());
        let text = self.show.to_json();
        self.show.playback = None;
        text
    }

    /// Puts everything saved back: the grand master, the programmer and the
    /// selection.
    pub(crate) fn restore(&mut self, saved: &SavedState) {
        let ids: Vec<u32> = self
            .show
            .fixtures
            .iter()
            .map(|fixture| fixture.id)
            .collect();
        let fitted = saved.clone().fit(&ids);
        self.output.grand_master = fitted.grand_master;
        if let Some(saved_prog) = fitted.prog {
            self.programmer.values = saved_prog.values;
            self.programmer.parts = saved_prog.parts;
        }
        self.programmer.selection = fitted.sel;
        // Fog and haze never come back on by themselves after a restart (D227).
        self.output.haze = false;
    }
}
