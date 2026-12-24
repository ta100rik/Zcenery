//! Copy and paste of stage pieces in Studio (Zyad, 24 Dec: "copy paste truss"): Ctrl+C on
//! the selected piece, Ctrl+V puts a copy beside it, with the fixtures hanging on it.
//! Pasting again puts the next copy beside the last one, so a row of trusses is quick.
//!
//! The piece itself stays inside Studio. The system clipboard only gets a short line
//! naming it, because the window is told about Ctrl+V only when that clipboard holds
//! text. A paste counts only while that line is still there: after copying something
//! else, Ctrl+V on the stage does nothing.

use eframe::egui;
use lc_engine::{Engine, tr, trf};

use crate::{App, Mode};

/// What Ctrl+C on the stage remembers.
#[derive(Default)]
pub(crate) struct PieceClipboard {
    /// The piece the next paste copies: the copied one, then the last pasted one.
    piece: Option<String>,
    /// The line put on the system clipboard with the copy.
    line: String,
}

impl App {
    /// Ctrl+C and Ctrl+V on the stage, when no text field is being typed in.
    pub(crate) fn copy_paste_keys(&mut self, ctx: &egui::Context, engine: &mut Engine) {
        if self.dialog.is_some() || ctx.egui_wants_keyboard_input() {
            return;
        }
        let events = ctx.input(|input| input.events.clone());
        for event in events {
            match event {
                egui::Event::Copy => self.copy_piece(ctx, engine),
                egui::Event::Paste(text) if text == self.sui.clipboard.line => {
                    self.paste_piece(engine);
                }
                _ => {}
            }
        }
    }

    /// A piece is selected on the stage, so Copy has something to copy.
    pub(crate) fn can_copy_piece(&self) -> bool {
        self.mode == Mode::Scenery && self.stage.piece.is_some()
    }

    /// Something was copied, so Paste has something to paste.
    pub(crate) fn can_paste_piece(&self) -> bool {
        self.mode == Mode::Scenery && self.sui.clipboard.piece.is_some()
    }

    /// Remembers the selected piece for Paste.
    pub(crate) fn copy_piece(&mut self, ctx: &egui::Context, engine: &mut Engine) {
        if !self.can_copy_piece() {
            return;
        }
        let Some(piece) = self
            .stage
            .piece
            .as_deref()
            .and_then(|id| engine.show.piece(id))
        else {
            return;
        };
        let name = piece.kind.name();
        self.sui.clipboard = PieceClipboard {
            piece: Some(piece.id.clone()),
            line: format!("Zcenery: {name}"),
        };
        ctx.copy_text(self.sui.clipboard.line.clone());
        engine.say(&trf("{} copied: Ctrl+V puts a copy beside it", &[&name]));
    }

    /// Puts a copy of the remembered piece beside it, and selects the copy.
    pub(crate) fn paste_piece(&mut self, engine: &mut Engine) {
        if !self.can_paste_piece() {
            return;
        }
        let Some(from) = self.sui.clipboard.piece.clone() else {
            return;
        };
        let Some(copy) = engine.copy_piece_with_fixtures(&from) else {
            engine.warn(tr("The copied piece is gone: copy another one"));
            self.sui.clipboard.piece = None;
            return;
        };
        self.stage.piece = Some(copy.clone());
        self.sui.clipboard.piece = Some(copy);
    }
}
