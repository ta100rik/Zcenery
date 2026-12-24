//! The block files: open, save and share the .zhow, .zinger, .zong and .zcene files.

use super::*;

impl App {
    /// The building-block files on the console and the stick, to load one.
    pub(crate) fn lineup_files(&mut self, ui: &mut Ui, engine: &mut Engine) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(if self.lineup.upd {
                    tr("Update the artist from a file")
                } else {
                    tr("Load a file")
                })
                .font(theme::head(16.0)),
            );
            if icons::button(ui, Icon::Close, tr("Close"), false, INK).clicked() {
                self.lineup.files = false;
            }
        });
        let mut pick = None;
        for place in [Place::Internal, Place::Usb] {
            let list = self.store.blocks(place);
            ui.label(dim(format!(
                "{} · {}",
                self.store.place_name(place),
                if list.is_empty() {
                    tr("no artist, song or scene files")
                } else {
                    ""
                }
            )));
            ui.horizontal_wrapped(|ui| {
                for (n, x) in list {
                    if self.lineup.upd && x != "zinger" {
                        continue;
                    }
                    if chip(
                        ui,
                        format!("{n}.{x}"),
                        false,
                        if x == "zinger" {
                            BRAND
                        } else if x == "zong" {
                            GRP
                        } else {
                            CUE
                        },
                    )
                    .clicked()
                    {
                        pick = Some((place, n, x));
                    }
                }
            });
        }
        let Some((place, n, x)) = pick else { return };
        self.lineup.files = false;
        let block = self
            .store
            .load_block(place, &n, &x)
            .ok()
            .and_then(|text| LineupFile::open(&text));
        let Some(block) = block else {
            return engine.warn(&format!("{n}.{x} could not be read"));
        };
        let sl = self.lineup.sel;
        let kind = block.ext();
        let interlude = matches!(block, LineupFile::Interlude(_));
        if let Some(index) = engine.block_in(
            block,
            self.lineup.upd,
            sl.artist,
            sl.song,
            sl.level == Lv::Interlude,
        ) {
            self.lineup.sel = match kind {
                "zinger" => FSel {
                    level: Lv::Artist,
                    artist: index,
                    song: 0,
                    scene: 0,
                },
                "zong" if interlude => sl,
                "zong" => FSel {
                    level: Lv::Song,
                    artist: sl.artist,
                    song: index,
                    scene: 0,
                },
                _ => FSel {
                    level: Lv::Scene,
                    artist: sl.artist,
                    song: sl.song,
                    scene: index,
                },
            };
            self.lineup
                .open
                .insert(format!("a{}", self.lineup.sel.artist));
        }
    }

    /// Saves a building block on the stick when one is in, else on the console.
    pub(crate) fn save_block(&mut self, engine: &mut Engine, block: &LineupFile) {
        let place = if self.store.dir(Place::Usb).is_some() {
            Place::Usb
        } else {
            Place::Internal
        };
        let mut name = clean_name(block.name());
        if name.is_empty() {
            name = tr("Untitled").into();
        }
        match self
            .store
            .save_block(place, &name, block.ext(), &block.to_json())
        {
            Ok(()) => engine.say(&format!(
                "Saved {name}.{} on {}",
                block.ext(),
                self.store.place_name(place)
            )),
            Err(err) => engine.warn(&format!("{name}.{}: {err}", block.ext())),
        }
    }
}
