//! Screen 2 in Build mode: making a scene (D113). First which lights, then their look. A wide
//! screen shows both side by side; a narrow one shows one page at a time.

use super::*;

/// From this width the lights stay in view beside their look.
const SIDE_BY_SIDE: f32 = 1100.0;

/// From this width "Save and next" stands in words beside its icon.
const WORDS_FIT: f32 = 1220.0;

/// The pages of a scene, in the order a lighting tech works: who, then colour, where, and
/// movement.
const PAGES: [(BTab, &str, Icon, Color32); 4] = [
    (BTab::Groups, tx("Lights"), Icon::Lights, SEL),
    (BTab::Colour, tx("Colour"), Icon::Colour, theme::AMBER),
    (BTab::Position, tx("Position"), Icon::Position, GRP),
    (BTab::Effects, tx("Effects"), Icon::Wave, FX),
];

impl App {
    /// The line-up, or the scene that is being edited (D115).
    pub(super) fn blocks(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let editing = engine.lineup.editing.is_some();
        if editing == (self.btab == BTab::Lineup) {
            self.btab = if editing { BTab::Groups } else { BTab::Lineup };
        }
        if editing {
            self.scene_editor(ui, engine);
        } else {
            self.lineup_page(ui, engine);
        }
    }

    fn scene_editor(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let wide = ui.available_width() >= SIDE_BY_SIDE;
        if wide && self.btab == BTab::Groups {
            // The lights are always in view here, so their look starts at the colour.
            self.btab = BTab::Colour;
        }
        self.editor_header(ui, engine, wide);
        if wide {
            ui.add_space(4.0);
            let to_rename = self.lights_column(ui, engine);
            self.rename_if_asked(to_rename, engine);
            let clear_of_the_lights = Margin {
                left: 10,
                ..Margin::ZERO
            };
            Frame::new()
                .inner_margin(clear_of_the_lights)
                .show(ui, |ui| self.look_page(ui, engine));
        } else {
            ui.horizontal_wrapped(|ui| {
                self.page_tabs(ui, &PAGES);
                selection_buttons(ui, engine);
            });
            this_scene(ui, engine);
            ui.separator();
            self.look_page(ui, engine);
        }
    }

    /// The scene's name, its pages when there is room, and Save or Cancel on the right. The
    /// name is cut short when the panel is narrow, so it never draws over the buttons.
    fn editor_header(&mut self, ui: &mut Ui, engine: &mut Engine, with_pages: bool) {
        let from_the_right = egui::Layout::right_to_left(egui::Align::Center);
        ui.allocate_ui_with_layout(
            Vec2::new(ui.available_width(), 44.0),
            from_the_right,
            |ui| {
                let cancel = tr("Cancel: the scene stays as it was");
                if icons::button(ui, Icon::Close, cancel, false, PROG).clicked() {
                    self.edit_done(engine, false);
                }
                self.save_buttons(ui, engine);
                if with_pages {
                    ui.add_space(12.0);
                    selection_buttons(ui, engine);
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    if with_pages {
                        self.scene_name_beside_pages(ui, engine);
                    } else {
                        scene_name(ui, engine);
                    }
                });
            },
        );
    }

    /// Save, and save to go on with the next scene (drawn from the right).
    fn save_buttons(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let words_fit = ui.available_width() >= WORDS_FIT;
        if icons::tab(ui, Icon::Check, tr("Save scene"), true, CUE).clicked() {
            self.edit_done(engine, true);
        }
        let tip = tr("Saves this scene and opens the next one of the song, or a new one");
        let save_and_next = if words_fit {
            icons::tab(ui, Icon::FixNext, tr("Save and next"), false, CUE).on_hover_text(tip)
        } else {
            icons::button(ui, Icon::FixNext, tip, false, CUE)
        };
        if save_and_next.clicked() {
            self.save_and_edit_next(engine);
        }
    }

    /// The name stands above the lights, and the pages above the look they change.
    fn scene_name_beside_pages(&mut self, ui: &mut Ui, engine: &Engine) {
        let name_size = Vec2::new(LIGHTS_WIDTH, ui.available_height());
        let from_the_left = egui::Layout::left_to_right(egui::Align::Center);
        ui.allocate_ui_with_layout(name_size, from_the_left, |ui| {
            ui.set_min_width(LIGHTS_WIDTH);
            scene_name(ui, engine);
        });
        // An effect has its own colours and positions: twice the same names confuses.
        if !self.is_making_an_effect(engine) {
            self.page_tabs(ui, &PAGES[1..]);
        }
    }

    fn page_tabs(&mut self, ui: &mut Ui, pages: &[(BTab, &'static str, Icon, Color32)]) {
        for (tab, name, icon, tint) in pages {
            if icons::tab(ui, *icon, tr(name), self.btab == *tab, *tint).clicked() {
                self.btab = *tab;
            }
        }
    }

    /// Which lights: what is in the scene already, the groups, and every fixture.
    fn lights_column(&self, ui: &mut Ui, engine: &mut Engine) -> Option<lc_engine::Named> {
        egui::Panel::left("scene-lights")
            .resizable(false)
            .exact_size(LIGHTS_WIDTH)
            .frame(Frame::new().inner_margin(Margin {
                right: 10,
                ..Margin::ZERO
            }))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("lights")
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        // A stored scene starts with what it has. A new one with the groups,
                        // so they stay in place while the scene grows.
                        let stored = engine
                            .lineup
                            .editing
                            .is_some_and(|edit| edit.scene.is_some());
                        if stored {
                            this_scene(ui, engine);
                        }
                        let to_rename = lights::group_sections(ui, engine, self.studio);
                        if !stored {
                            this_scene(ui, engine);
                        }
                        lights::fixtures_by_type(ui, engine);
                        to_rename
                    })
                    .inner
            })
            .inner
    }

    /// The picked page: colours, positions or effects for the selected lights.
    fn look_page(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let ids = engine.programmer.selection.clone();
        let colours_before = colours_of(engine, &ids);
        let is_making_an_effect = self.is_making_an_effect(engine);
        let to_rename = egui::ScrollArea::vertical()
            .id_salt("look")
            .auto_shrink([false, true])
            .show(ui, |ui| {
                if ids.is_empty() && self.btab != BTab::Groups && !is_making_an_effect {
                    pick_lights_first(ui);
                }
                if self.btab == BTab::Effects {
                    if self.effect_maker(ui, engine) {
                        return None;
                    }
                    self.make_effect_button(ui, engine);
                    let to_change = crate::shared::tools::rhythm::running_effects(ui, engine);
                    self.change_effect(to_change, engine);
                    crate::shared::tools::beat::specials_editor(ui, engine);
                }
                self.block_page(ui, engine, &ids)
            })
            .inner;
        if colours_of(engine, &ids) != colours_before {
            engine.light_coloured(&ids);
        }
        self.rename_if_asked(to_rename, engine);
    }

    fn rename_if_asked(&mut self, named: Option<lc_engine::Named>, engine: &Engine) {
        if let Some(named) = named {
            self.open_rename(named, engine);
        }
    }
}

/// How wide the lights are when they stand beside their look.
const LIGHTS_WIDTH: f32 = 400.0;

/// The colour (hue, saturation) the scene gives each of these lights.
fn colours_of(engine: &Engine, ids: &[u32]) -> Vec<Option<(Option<f64>, Option<f64>)>> {
    ids.iter()
        .map(|id| engine.programmer.values.get(id))
        .map(|values| values.map(|values| (values.hue, values.sat)))
        .collect()
}

fn scene_name(ui: &mut Ui, engine: &Engine) {
    let Some(editing) = engine.lineup.editing else {
        return;
    };
    icons::show(ui, Icon::Scene, CUE);
    let name = engine.edit_name(editing);
    let label = RichText::new(&name).font(theme::head(16.0));
    ui.add(egui::Label::new(label).truncate())
        .on_hover_text(name);
}

fn pick_lights_first(ui: &mut Ui) {
    ui.horizontal(|ui| {
        icons::show(ui, Icon::Lights, SEL);
        ui.label(
            RichText::new(tr("Pick lights first: a group, or tap them on the stage")).color(SEL),
        );
    });
}

/// What to do with the picked lights: find them on the stage, or let them go.
fn selection_buttons(ui: &mut Ui, engine: &mut Engine) {
    let picked = engine.programmer.selection.len();
    if picked == 0 {
        return;
    }
    // Full and open white while on.
    let highlight = tr("Highlight: the picked lights at full, to find them");
    if icons::button(ui, Icon::Eye, highlight, engine.programmer.highlight, SEL).clicked() {
        engine.key(Key::Highlight);
    }
    let count = lc_engine::trf("{} picked", &[&picked]);
    if icons::tab(ui, Icon::Close, &count, false, SEL)
        .on_hover_text(tr("Pick none"))
        .clicked()
    {
        engine.select(Vec::new());
    }
}

/// The scene being made, part by part (D83): which fixtures do what. Tap a part to select
/// its fixtures again; the cross beside an effect takes it off.
pub(super) fn this_scene(ui: &mut Ui, engine: &mut Engine) {
    let views = engine.part_views(&engine.programmer.values, &engine.programmer.parts);
    if views.is_empty() {
        return;
    }
    let mut selected = engine.programmer.selection.clone();
    selected.sort_unstable();
    section(ui, CUE, tr("In this scene"));
    ui.horizontal_wrapped(|ui| {
        for view in views {
            let text = format!("{} · {}", view.name, view.what);
            let picture = lights::picture_of(engine, &view.ids);
            if icons::picture_tab(ui, picture, &text, selected == view.ids, CUE)
                .on_hover_text(format!(
                    "{text}\n{} fixtures: tap to select them",
                    view.ids.len()
                ))
                .clicked()
            {
                engine.select(view.ids.clone());
            }
            if let Some(part) = view.part_index
                && engine.programmer.parts[part].fx.is_some()
            {
                let stop = format!("Take {} off", engine.programmer.parts[part].effect);
                if icons::button(ui, Icon::Close, &stop, false, PROG).clicked() {
                    engine.stop_effect(part);
                }
            }
        }
    });
}
