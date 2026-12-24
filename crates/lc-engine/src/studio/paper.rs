//! Paperwork (D179): the show on paper as one PDF: the patch sheet, the lighting plot seen
//! from above and the running order of the line-up. Made offline by a small PDF writer of
//! our own (text, lines, boxes and circles in Helvetica), so it needs no library.

use lc_model::{Fixture, PieceKind, Show, TrussSide};

use crate::{Engine, tr, trf};

mod page;
mod patch_sheet;
mod plot;
mod running_order;

use page::pdf;
use patch_sheet::patch_sheet;
use plot::plot;
use running_order::running_order;

/// A4 landscape, in points.
const WIDTH: f64 = 842.0;
const HEIGHT: f64 = 595.0;
const MARGIN: f64 = 36.0;
/// Where the content starts below the header, and where it ends above the footer.
const TOP: f64 = 84.0;
const BOTTOM: f64 = HEIGHT - 44.0;
const ROW: f64 = 15.0;

/// A truss's name as the audience sees it (Front truss, Left side …, D112), else its id.
fn truss_name(show: &Show, id: &str) -> String {
    show.scenery
        .iter()
        .filter(|piece| piece.kind == PieceKind::Truss)
        .position(|piece| piece.id == id)
        .and_then(|index| show.truss_names().get(index).cloned())
        .unwrap_or_else(|| id.to_owned())
}

/// Where a fixture hangs, in words: its truss (and leg), or the floor.
fn hangs(show: &Show, fixture: &Fixture) -> String {
    match (&fixture.truss, fixture.side) {
        (Some(truss), TrussSide::Under) => truss_name(show, truss),
        (Some(truss), TrussSide::Left) => trf("{}, left leg", &[&truss_name(show, truss)]),
        (Some(truss), TrussSide::Right) => trf("{}, right leg", &[&truss_name(show, truss)]),
        (None, _) => tr("Floor").to_owned(),
    }
}

/// Minutes and seconds.
fn clock(seconds: f64) -> String {
    let whole = seconds.max(0.0).round() as u64;
    format!("{}:{:02}", whole / 60, whole % 60)
}

impl Engine {
    /// The show's paperwork (D179) as a PDF: patch sheet, lighting plot, running order.
    #[must_use]
    pub fn paperwork(&self) -> Vec<u8> {
        let show = &self.show;
        let mut pages = patch_sheet(show);
        pages.push(plot(show));
        pages.extend(running_order(show));
        pdf(
            &show.name,
            show.saved.get(..10).unwrap_or(&show.saved),
            pages,
        )
    }
}

#[cfg(test)]
#[path = "../../tests/studio/paper.rs"]
mod tests;
