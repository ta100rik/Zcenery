//! The libraries of blocks to build a scene with: colours, positions and effects.

use super::*;

impl App {
    /// The picked page's blocks for the fixtures of `ids`. Gives back what to rename.
    pub(super) fn block_page(
        &mut self,
        ui: &mut Ui,
        engine: &mut Engine,
        ids: &[u32],
    ) -> Option<lc_engine::Named> {
        match self.btab {
            BTab::Colour => {
                ui.horizontal_top(|ui| {
                    lc_widgets::colour::picker(ui, engine, 220.0);
                    ui.vertical(|ui| colours(ui, engine, ids));
                });
                own(ui, engine, ids, true)
            }
            BTab::Position => {
                ui.horizontal_wrapped(|ui| {
                    for (position, name) in POSITIONS.iter().enumerate() {
                        if block(ui, name, Pic::Beams(BEAMS[position])).clicked() {
                            engine.apply_block(Block::Position(position), ids);
                        }
                    }
                });
                own(ui, engine, ids, false)
            }
            BTab::Effects => {
                if self.studio {
                    self.shape_on_a_group(ui, engine);
                }
                self.effect_blocks(ui, engine, ids)
            }
            BTab::Groups | BTab::Lineup => lights::groups_named(ui, engine, self.studio),
        }
    }

    /// Studio (D224): a shape on a group, on the beat; the 3D view shows it at once.
    fn shape_on_a_group(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let heading = |text| RichText::new(text).font(theme::head(16.0)).color(FX);
        ui.label(heading(tr("Shape on a group")));
        crate::console::shapes::editor(ui, engine, &mut self.shape_pick, true);
        ui.separator();
        ui.label(heading(tr("Presets")));
    }

    /// The top bar's Effects (D120): presets for the selection and what runs, straight in
    /// the programmer, so they show at once and nothing needs saving.
    pub(super) fn effect_pad(&mut self, ui: &mut Ui, engine: &mut Engine) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr("Effects on the selection")).font(theme::head(16.0)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if btn(ui, tr("Done"), false, BRAND).clicked() {
                    self.pad = None;
                }
            });
        });
        if engine.programmer.selection.is_empty() {
            ui.label(RichText::new(tr("Select fixtures first: tap Selection")).color(PROG));
        }
        let ids = engine.programmer.selection.clone();
        let ren = egui::ScrollArea::vertical()
            .max_height(420.0)
            .min_scrolled_height(300.0)
            .show(ui, |ui| {
                if self.effect_maker(ui, engine) {
                    return None;
                }
                self.make_effect_button(ui, engine);
                let to_change = crate::shared::tools::rhythm::running_effects(ui, engine);
                self.change_effect(to_change, engine);
                self.effect_blocks(ui, engine, &ids)
            })
            .inner;
        if let Some(n) = ren {
            self.open_rename(n, engine);
        }
    }
}

/// The Colour page: colours, then how bright.
pub(crate) fn colours(ui: &mut Ui, engine: &mut Engine, ids: &[u32]) {
    let colour_now = (held(engine, Attribute::Hue), held(engine, Attribute::Sat));
    ui.horizontal_wrapped(|ui| {
        for (colour_index, (hue, sat, n)) in COLOURS.iter().enumerate() {
            let colour = theme::light(
                &FixtureLook {
                    dim: 100.0,
                    hue: *hue,
                    sat: *sat,
                    ..FixtureLook::default()
                },
                1.0,
            );
            let chosen = colour_now == (Some(*hue), Some(*sat));
            if choice(ui, n, Pic::Colour(colour), chosen).clicked() {
                engine.apply_block(Block::Colour(colour_index), ids);
            }
        }
    });
    section(ui, SEL, tr("Brightness"));
    let level_now = held(engine, Attribute::Dim);
    ui.horizontal_wrapped(|ui| {
        for (level_index, (n, level)) in INTENSITIES.iter().enumerate() {
            let look = [FixtureLook {
                dim: *level,
                hue: 30.0,
                sat: 30.0,
                ..FixtureLook::default()
            }];
            if choice(ui, n, Pic::Look(&look), level_now == Some(*level)).clicked() {
                engine.apply_block(Block::Intensity(level_index), ids);
            }
        }
    });
    if !ids.is_empty() {
        slider(ui, engine, Attribute::Dim.info());
    }
}

/// The operator's own colours or positions: tap to use, tap and hold to rename or delete.
/// Returns the one to rename.
pub(super) fn own(
    ui: &mut Ui,
    engine: &mut Engine,
    ids: &[u32],
    colour: bool,
) -> Option<lc_engine::Named> {
    section(
        ui,
        BRAND,
        if colour {
            tr("My colours")
        } else {
            tr("My positions")
        },
    );
    let mut ren = None;
    ui.horizontal_wrapped(|ui| {
        let mine: Vec<(usize, lc_model::Palette)> = engine
            .show
            .palettes
            .iter()
            .cloned()
            .enumerate()
            .filter(|(_, palette)| palette.is_colour() == colour)
            .collect();
        for (palette_index, pal) in mine {
            let mut look = FixtureLook {
                dim: 100.0,
                ..FixtureLook::default()
            };
            look.apply(&pal.values);
            let resp = block(ui, &pal.name, Pic::Look(&[look]))
                .on_hover_text(tr("Tap and hold to rename or delete"));
            if resp.clicked() {
                engine.apply_block(Block::Palette(palette_index), ids);
            }
            if resp.secondary_clicked() || resp.long_touched() {
                ren = Some(lc_engine::Named::Palette(palette_index));
            }
        }
        let text = if colour {
            tr("+ Store colour")
        } else {
            tr("+ Store position")
        };
        if btn(ui, text, false, BRAND)
            .on_hover_text(tr(
                "Keeps the colour or position of the selection as your own block",
            ))
            .clicked()
        {
            engine.store_palette(colour);
        }
    });
    ren
}
