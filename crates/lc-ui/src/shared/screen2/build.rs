//! Screen 2 in Build mode: the libraries of blocks (groups, colours, positions, effects).

use super::*;

impl App {
    pub(super) fn blocks(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let ids = engine.programmer.selection.clone();
        // The selection itself is in the bar above (D81).
        // The four pages only while a scene is edited (D115); else Build is the line-up.
        let editing = engine.lineup.editing.is_some();
        if editing == (self.btab == BTab::Lineup) {
            self.btab = if editing { BTab::Groups } else { BTab::Lineup };
        }
        if !editing {
            return self.lineup_page(ui, engine);
        }
        self.scene_being_edited_row(ui, engine);
        self.page_tabs(ui, engine, !ids.is_empty());
        this_scene(ui, engine);
        if self.btab == BTab::Effects && engine.lineup.editing.is_some() {
            crate::shared::tools::beat::specials_editor(ui, engine);
        }
        if ids.is_empty() && self.btab != BTab::Groups {
            ui.label(
                RichText::new(tr(
                    "Select fixtures first: a group on page 1, the stage, or the keypad",
                ))
                .color(PROG),
            );
        }
        ui.separator();
        let to_rename = egui::ScrollArea::vertical()
            .show(ui, |ui| self.block_page(ui, engine, &ids))
            .inner;
        if let Some(named) = to_rename {
            self.open_rename(named, engine);
        }
    }

    /// The scene being edited (D113) on its own row: its name (cut short when the panel is
    /// narrow) and save or cancel on the right. The pages go below, so the name never draws
    /// over them (bug found at 1600 px).
    fn scene_being_edited_row(&mut self, ui: &mut Ui, engine: &mut Engine) {
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let cancel = tr("Cancel: the scene stays as it was");
                if icons::button(ui, Icon::Close, cancel, false, PROG).clicked() {
                    self.edit_done(engine, false);
                }
                if icons::button(ui, Icon::Store, tr("Save the scene"), false, BRAND).clicked() {
                    self.edit_done(engine, true);
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let Some(editing) = engine.lineup.editing else {
                        return;
                    };
                    icons::show(ui, Icon::Edit, BRAND);
                    let name = engine.edit_name(editing);
                    let label = RichText::new(&name).color(BRAND).strong();
                    ui.add(egui::Label::new(label).truncate())
                        .on_hover_text(name);
                });
            });
        });
    }

    /// The four pages, in the order a lighting tech works (who, then colour, where, and
    /// movement), then what to do with the selection; they wrap when narrow.
    fn page_tabs(&mut self, ui: &mut Ui, engine: &mut Engine, has_selection: bool) {
        ui.horizontal_wrapped(|ui| {
            for (tab, name, tint) in [
                (BTab::Groups, tr("1 Groups"), SEL),
                (BTab::Colour, tr("2 Colour"), theme::AMBER),
                (BTab::Position, tr("3 Position"), GRP),
                (BTab::Effects, tr("4 Effects"), FX),
            ] {
                if btn(ui, name, self.btab == tab, tint).clicked() {
                    self.btab = tab;
                }
            }
            if !has_selection {
                return;
            }
            ui.add_space(8.0);
            // Find the selected fixtures on stage: full and open white while on.
            if btn(ui, tr("Highlight"), engine.programmer.highlight, SEL).clicked() {
                engine.key(lc_engine::Key::Highlight);
            }
            if btn(ui, tr("Clear"), false, PROG).clicked() {
                engine.select(Vec::new());
            }
        });
    }

    /// The picked page's blocks for the fixtures of `ids`. Gives back what to rename.
    fn block_page(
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
            BTab::Groups | BTab::Lineup => groups_named(ui, engine, self.studio),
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
            .max_height(340.0)
            .min_scrolled_height(300.0)
            .show(ui, |ui| self.effect_blocks(ui, engine, &ids))
            .inner;
        if let Some(n) = ren {
            self.open_rename(n, engine);
        }
    }
}

/// The scene being made, part by part (D83): which fixtures do what. Tap a part to select
/// its fixtures again; Stop effect takes its effect off.
pub(super) fn this_scene(ui: &mut Ui, engine: &mut Engine) {
    let views = engine.part_views(&engine.programmer.values, &engine.programmer.parts);
    if views.is_empty() {
        return;
    }
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.label(dim(tr("This scene:")));
        for view in views {
            let mut sel = engine.programmer.selection.clone();
            sel.sort_unstable();
            let on = sel == view.ids;
            let text = format!("{}  {}", view.name, view.what);
            if btn(ui, text, on, CUE)
                .on_hover_text(format!("{} fixtures: tap to select them", view.ids.len()))
                .clicked()
            {
                engine.select(view.ids.clone());
            }
            if let Some(part) = view.part_index
                && engine.programmer.parts[part].fx.is_some()
                && btn(ui, tr("Stop effect"), false, PROG)
                    .on_hover_text(format!("Take {} off", engine.programmer.parts[part].effect))
                    .clicked()
            {
                engine.stop_effect(part);
            }
        }
    });
}

/// The kinds of group, as [`lc_model::GROUP_CATS`], on screen.
pub(super) const CATS: [&str; 3] = [tx("Basics"), tx("Own"), tx("Trusses")];

/// The Colour page: colours, then intensities.
pub(crate) fn colours(ui: &mut Ui, engine: &mut Engine, ids: &[u32]) {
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
            if block(ui, n, Pic::Colour(colour)).clicked() {
                engine.apply_block(Block::Colour(colour_index), ids);
            }
        }
    });
    section(ui, SEL, tr("Intensity"));
    ui.horizontal_wrapped(|ui| {
        for (level_index, (n, level)) in INTENSITIES.iter().enumerate() {
            let look = [FixtureLook {
                dim: *level,
                hue: 30.0,
                sat: 30.0,
                ..FixtureLook::default()
            }];
            if block(ui, n, Pic::Look(&look)).clicked() {
                engine.apply_block(Block::Intensity(level_index), ids);
            }
        }
    });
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

/// The Groups page: tap a group to select it, tap fixtures to add or take them out.
pub(crate) fn groups(ui: &mut Ui, engine: &mut Engine) {
    let _ = groups_named(ui, engine, false);
}

/// The Groups page, and the own group to name: one held (or right-clicked), or in Studio
/// the one just made, so it gets its name with a real keyboard (Zyad, 21 Dec).
pub(crate) fn groups_named(
    ui: &mut Ui,
    engine: &mut Engine,
    studio: bool,
) -> Option<lc_engine::Named> {
    let mut name_it = None;
    let mut sel = engine.programmer.selection.clone();
    sel.sort_unstable();
    // Sorted in the categories of the groups bar (D111).
    let all = engine.show.all_groups();
    for (cat_index, cat) in CATS.iter().enumerate() {
        let here: Vec<usize> = (0..all.len())
            .filter(|i| engine.show.group_category(*i) == cat_index)
            .collect();
        if here.is_empty() {
            continue;
        }
        section(ui, SEL, tr(cat));
        ui.horizontal_wrapped(|ui| {
            for group in here {
                let (name, ids) = &all[group];
                let mut ids = ids.clone();
                ids.sort_unstable();
                let on = !ids.is_empty() && ids == sel;
                let own = engine.own_group(group);
                let mut tap = btn(ui, format!("{} {name} ({})", group + 1, ids.len()), on, SEL);
                if own.is_some() {
                    tap = tap.on_hover_text(tr(
                        "Tap and hold (or right-click) to rename, refill or delete",
                    ));
                }
                if tap.clicked() {
                    engine.group(group);
                }
                if (tap.secondary_clicked() || tap.long_touched())
                    && let Some(own) = own
                {
                    name_it = Some(lc_engine::Named::Group(own));
                }
            }
        });
    }
    ui.horizontal_wrapped(|ui| {
        if btn(ui, tr("+ Group of the selection"), false, theme::INK).clicked() {
            let before = engine.show.groups.len();
            engine.store_group(0);
            if studio && engine.show.groups.len() > before {
                name_it = Some(lc_engine::Named::Group(before));
            }
        }
    });
    // Fixtures by type, numbered as on the stage; tap to add or take out.
    let mut fx: Vec<(String, u32, String)> = engine
        .show
        .fixtures
        .iter()
        .map(|fixture| (fixture.kind.clone(), fixture.id, fixture.name.clone()))
        .collect();
    fx.sort_unstable_by_key(|(_, id, _)| *id);
    let mut kinds: Vec<String> = fx.iter().map(|(kind, _, _)| kind.clone()).collect();
    kinds.dedup();
    let types = engine.show.all_types();
    let type_name = |kind: &str| {
        types.iter().find(|(key, _)| key == kind).map_or_else(
            || kind.to_owned(),
            |(_, fixture_type)| fixture_type.name.clone(),
        )
    };
    let mut seen = Vec::new();
    for kind in kinds {
        if seen.contains(&kind) {
            continue;
        }
        seen.push(kind.clone());
        section(ui, SEL, &type_name(&kind));
        ui.horizontal_wrapped(|ui| {
            for (_, id, name) in fx.iter().filter(|(x, _, _)| *x == kind) {
                let on = sel.binary_search(id).is_ok();
                if btn(ui, format!("{id} {name}"), on, SEL).clicked() {
                    let mut now = engine.programmer.selection.clone();
                    if on {
                        now.retain(|x| x != id);
                    } else {
                        now.push(*id);
                    }
                    engine.select(now);
                }
            }
        });
    }
    name_it
}
