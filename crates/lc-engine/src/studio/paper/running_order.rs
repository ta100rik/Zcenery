//! The running order: the artists and songs of the line-up with their times.

use super::page::{Page, fit};
use super::{BOTTOM, MARGIN, TOP, WIDTH, clock};
use crate::{tr, trf};
use lc_model::{Show, Trigger};

/// The line-up: each artist's slot, their songs with tempo and length, and the scenes of each
/// song with what starts them.
pub(super) fn running_order(show: &Show) -> Vec<Page> {
    let mut lines: Vec<(f64, bool, String, f64)> = Vec::new();
    for artist in &show.lineup.artists {
        let head = if artist.slot.is_empty() {
            artist.name.clone()
        } else {
            format!("{}  {}", artist.slot, artist.name)
        };
        lines.push((MARGIN, true, head, 20.0));
        for (index, song) in artist.songs.iter().enumerate() {
            let mut about = vec![format!("{:.0} BPM", song.bpm), clock(song.len)];
            if song.live {
                about.push(tr("live tempo").into());
            }
            lines.push((
                MARGIN + 14.0,
                true,
                format!("{}. {} · {}", index + 1, song.name, about.join(" · ")),
                15.0,
            ));
            for (number, scene) in song.scenes.iter().enumerate() {
                let start = match scene.trig {
                    Trigger::Go => tr("Go").to_owned(),
                    Trigger::Time => clock(scene.at),
                    Trigger::Bar => trf("bar {}", &[&format!("{:.0}", scene.at)]),
                };
                lines.push((
                    MARGIN + 34.0,
                    false,
                    format!("{}  {}   ({start})", number + 1, scene.name),
                    13.0,
                ));
            }
        }
        if let Some(last) = lines.last_mut() {
            last.3 += 8.0;
        }
    }
    let mut pages = Vec::new();
    let mut page = Page {
        title: tr("Running order").into(),
        ..Page::default()
    };
    if lines.is_empty() {
        page.text(
            MARGIN,
            TOP + 10.0,
            11.0,
            false,
            tr("No artists in the line-up yet."),
        );
        return vec![page];
    }
    let mut y = TOP;
    for (x, bold, text, height) in lines {
        if y + height > BOTTOM {
            pages.push(std::mem::take(&mut page));
            page.title = tr("Running order").into();
            y = TOP;
        }
        page.grey(0.0, 0.0);
        let size = if x <= MARGIN {
            12.0
        } else if bold {
            10.0
        } else {
            9.0
        };
        page.text(
            x,
            y,
            size,
            bold,
            &fit(&text, WIDTH - MARGIN - x, size, bold),
        );
        y += height;
    }
    pages.push(page);
    pages
}
