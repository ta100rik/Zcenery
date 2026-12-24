//! Copying a stage piece together with what hangs on it (Zyad, 24 Dec: "copy paste
//! truss"). A copied truss gets the same fixtures in the same spots, newly patched.

use crate::{Engine, Place, fixtures, trf};
use lc_model::Fixture;

impl Engine {
    /// A copy of a piece beside it, with a copy of every fixture hanging on it, at the
    /// same spot along it, on the same side, at the same height, turned the same way and
    /// in the same colour. The new fixtures get the next free addresses. One undo step.
    /// Gives the copy's id, or None when the piece doesn't exist.
    pub fn copy_piece_with_fixtures(&mut self, id: &str) -> Option<String> {
        let hanging = self.fixtures_on(id);
        let copy = self.duplicate_piece(id)?;
        let copied: Vec<u32> = hanging
            .iter()
            .filter_map(|original| self.hang_copy(original, &copy))
            .collect();
        self.say_copied(id, copied.len());
        if !copied.is_empty() {
            self.programmer.selection = copied;
        }
        self.changed();
        Some(copy)
    }

    /// The fixtures hanging on this piece, as they are now.
    fn fixtures_on(&self, piece_id: &str) -> Vec<Fixture> {
        self.show
            .fixtures
            .iter()
            .filter(|fixture| fixture.truss.as_deref() == Some(piece_id))
            .cloned()
            .collect()
    }

    /// Hangs a copy of `original` on the piece `copy`, in the same spot; its number.
    fn hang_copy(&mut self, original: &Fixture, copy: &str) -> Option<u32> {
        let place = Place::On(copy.to_owned(), original.along_truss);
        let id = self.place_fixture(&original.kind, place)?;
        let fixture = self
            .show
            .fixtures
            .iter_mut()
            .find(|fixture| fixture.id == id)?;
        fixture.side = original.side;
        fixture.y = original.y;
        fixture.rot = original.rot;
        fixture.tag = original.tag;
        Some(id)
    }

    /// Says what was copied: the piece, and how many fixtures came along.
    fn say_copied(&mut self, piece_id: &str, fixture_count: usize) {
        let Some(name) = self.show.piece(piece_id).map(|piece| piece.kind.name()) else {
            return;
        };
        if fixture_count == 0 {
            self.say(&trf("{} copied", &[&name]));
        } else {
            self.say(&trf(
                "{} copied with {}",
                &[&name, &fixtures(fixture_count)],
            ));
        }
    }
}

#[cfg(test)]
#[path = "../../tests/stage/copy_piece.rs"]
mod tests;
