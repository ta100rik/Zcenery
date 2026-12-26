//! The patch sheet: every fixture with its type, address and where it hangs.

use super::page::{Page, fit};
use super::{BOTTOM, MARGIN, ROW, TOP, WIDTH, hangs};
use crate::{tr, trf};
use lc_model::{Fixture, Show};

/// Every fixture by its DMX address: what it is, where it starts and ends, where it hangs.
pub(super) fn patch_sheet(show: &Show) -> Vec<Page> {
    let mut fixtures: Vec<&Fixture> = show.fixtures.iter().collect();
    fixtures.sort_by_key(|fixture| (fixture.universe, fixture.addr, fixture.id));
    let columns: [(f64, f64, &str); 7] = [
        (MARGIN, 44.0, tr("ID")),
        (MARGIN + 50.0, 170.0, tr("Name")),
        (MARGIN + 230.0, 210.0, tr("Type")),
        (MARGIN + 450.0, 70.0, tr("DMX")),
        (MARGIN + 525.0, 70.0, tr("To")),
        (MARGIN + 600.0, 40.0, tr("Ch")),
        (MARGIN + 645.0, WIDTH - 2.0 * MARGIN - 645.0, tr("Hangs")),
    ];
    let channels: u32 = fixtures
        .iter()
        .map(|fixture| u32::from(show.footprint(fixture)))
        .sum();
    let mut universes: Vec<u16> = fixtures.iter().map(|fixture| fixture.universe).collect();
    universes.dedup();
    let mut pages = Vec::new();
    let mut page = Page::default();
    let mut y = BOTTOM;
    let summary = trf(
        "{} fixtures on {} universes, {} DMX channels",
        &[&fixtures.len(), &universes.len(), &channels],
    );
    let head = |page: &mut Page, y: f64| {
        page.grey(0.0, 0.0);
        for (x, _, name) in columns {
            page.text(x, y, 9.0, true, name);
        }
        page.grey(0.6, 0.0);
        page.line([MARGIN, y + 5.0], [WIDTH - MARGIN, y + 5.0], 0.5);
    };
    if fixtures.is_empty() {
        page.title = tr("Patch sheet").into();
        page.text(
            MARGIN,
            TOP + 10.0,
            11.0,
            false,
            tr("No fixtures in this show yet."),
        );
        return vec![page];
    }
    for (index, fixture) in fixtures.iter().enumerate() {
        if y + ROW > BOTTOM {
            if index > 0 {
                pages.push(std::mem::take(&mut page));
            }
            page.title = tr("Patch sheet").into();
            y = TOP;
            if index == 0 {
                page.grey(0.0, 0.0);
                page.text(MARGIN, y, 11.0, false, &summary);
                y += 24.0;
            }
            head(&mut page, y);
            y += ROW + 4.0;
        }
        if index % 2 == 1 {
            page.grey(0.93, 0.93);
            page.rect(
                [MARGIN - 4.0, y - 11.0],
                [WIDTH - 2.0 * MARGIN + 8.0, ROW],
                true,
                false,
            );
        }
        let footprint = show.footprint(fixture);
        let kind = show
            .fixture_type(&fixture.kind)
            .map_or_else(|| fixture.kind.clone(), |kind| kind.name.clone());
        let last = fixture.addr + footprint.max(1) - 1;
        let cells = [
            fixture.id.to_string(),
            fixture.name.clone(),
            kind,
            format!("{}.{:03}", fixture.universe, fixture.addr),
            format!("{}.{last:03}", fixture.universe),
            footprint.to_string(),
            hangs(show, fixture),
        ];
        page.grey(0.0, 0.0);
        for ((x, width, _), cell) in columns.iter().zip(&cells) {
            page.text(*x, y, 9.0, false, &fit(cell, width - 6.0, 9.0, false));
        }
        y += ROW;
    }
    pages.push(page);
    pages
}
