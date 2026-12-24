//! The scenes of a song in order: one line each, a new one, and editing one.

use super::*;

/// What was tapped in the list of scenes this frame.
#[derive(Default)]
struct SceneTaps {
    /// Edit this scene; `Some(None)` is a new one.
    edit: Option<Option<usize>>,
    take_out: Option<usize>,
    changed: bool,
}

impl App {
    pub(super) fn scene_list(
        &mut self,
        ui: &mut Ui,
        engine: &mut Engine,
        scene_count: usize,
    ) -> bool {
        let place = SongPlace::of(self.lineup.sel);
        let mut taps = SceneTaps::default();
        for scene_index in 0..scene_count {
            ui.horizontal_wrapped(|ui| self.scene_line(ui, engine, scene_index, &mut taps));
        }
        ui.horizontal(|ui| {
            if new_scene_button(ui, scene_count) {
                taps.edit = Some(None);
            }
            taps.changed |= paste_scene_button(ui, engine, place);
        });
        if let Some(scene_index) = taps.take_out {
            engine.show.lineup.artists[place.artist].songs[place.song]
                .scenes
                .remove(scene_index);
            taps.changed = true;
        }
        if let Some(scene_index) = taps.edit {
            self.edit_scene(engine, place.artist, place.song, scene_index);
        }
        taps.changed
    }

    /// One scene: pencil, its settings, copy and take out.
    fn scene_line(
        &self,
        ui: &mut Ui,
        engine: &mut Engine,
        scene_index: usize,
        taps: &mut SceneTaps,
    ) {
        let place = SongPlace::of(self.lineup.sel);
        let edit = format!("Edit scene {}", scene_index + 1);
        if icons::button(ui, Icon::Edit, &edit, false, BRAND).clicked() {
            taps.edit = Some(Some(scene_index));
        }
        taps.changed |= self.scene_row(ui, engine, scene_index);
        let copy = tr("Copy: paste it into any song");
        if icons::button(ui, Icon::Copy, copy, false, BRAND).clicked() {
            engine.scene_copy(place.artist, place.song, scene_index);
        }
        if icons::button(ui, Icon::Delete, tr("Take the scene out"), false, PROG).clicked() {
            taps.take_out = Some(scene_index);
        }
    }

    /// Name, what moves the song on to it, when, and its fade.
    pub(crate) fn scene_row(&self, ui: &mut Ui, engine: &mut Engine, scene_index: usize) -> bool {
        let place = SongPlace::of(self.lineup.sel);
        let Some(scene) = place
            .song_mut(engine)
            .and_then(|song| song.scenes.get_mut(scene_index))
        else {
            return false;
        };
        ui.label(RichText::new(format!("{}", scene_index + 1)).strong());
        let mut changed = ui
            .add(
                egui::TextEdit::singleline(&mut scene.name)
                    .desired_width(150.0)
                    .char_limit(40),
            )
            .changed();
        changed |= trigger_picker(ui, scene, scene_index);
        changed |= trigger_moment(ui, scene);
        ui.label(dim(tr("fade")));
        changed |= ui
            .add(
                egui::DragValue::new(&mut scene.fade)
                    .range(0.0..=60.0)
                    .speed(0.1)
                    .suffix(" s"),
            )
            .number_field()
            .changed();
        changed
    }

    /// Edit a scene (D113): to page 1 Groups, to build it with the four pages.
    pub(crate) fn edit_scene(
        &mut self,
        engine: &mut Engine,
        artist_index: usize,
        song_index: usize,
        scene_index: Option<usize>,
    ) {
        engine.scene_edit(artist_index, song_index, scene_index);
        self.btab = crate::BTab::Groups;
    }

    /// Save or cancel the scene being edited, and back to the line-up with it picked.
    pub(crate) fn edit_done(&mut self, engine: &mut Engine, keep: bool) {
        let editing = engine.lineup.editing;
        let saved_scene = engine.scene_done(keep);
        self.btab = crate::BTab::Lineup;
        let Some(editing) = editing else {
            return;
        };
        self.lineup.sel = match saved_scene.or(editing.scene) {
            Some(scene_index) => FSel {
                level: Lv::Scene,
                artist: editing.artist,
                song: editing.song,
                scene: scene_index,
            },
            None => FSel {
                level: Lv::Song,
                artist: editing.artist,
                song: editing.song,
                scene: 0,
            },
        };
    }
}

fn new_scene_button(ui: &mut Ui, scene_count: usize) -> bool {
    let hint = format!(
        "New scene {}: build it with 1 Groups, 2 Colour, 3 Position, 4 Effects",
        scene_count + 1
    );
    icons::button(ui, Icon::Add, &hint, false, BRAND).clicked()
}

/// Shown only while a scene is copied; pastes it at the end of the song.
fn paste_scene_button(ui: &mut Ui, engine: &mut Engine, place: SongPlace) -> bool {
    let Some(copied) = &engine.lineup.copied_scene else {
        return false;
    };
    let hint = format!("Paste {} at the end of this song", copied.name);
    icons::button(ui, Icon::Paste, &hint, false, BRAND).clicked()
        && engine.scene_paste(place.artist, place.song).is_some()
}

/// What moves the song on to this scene. A new choice starts at its first moment.
fn trigger_picker(ui: &mut Ui, scene: &mut Scene, scene_index: usize) -> bool {
    let before = scene.trig;
    egui::ComboBox::from_id_salt(("trig", scene_index))
        .selected_text(scene.trig.name())
        .width(90.0)
        .show_ui(ui, |ui| {
            for trigger in Trigger::ALL {
                ui.selectable_value(&mut scene.trig, trigger, trigger.name());
            }
        });
    if scene.trig == before {
        return false;
    }
    scene.at = if scene.trig == Trigger::Bar { 1.0 } else { 0.0 };
    true
}

/// When the trigger fires: a bar or a time in the song.
fn trigger_moment(ui: &mut Ui, scene: &mut Scene) -> bool {
    let moment = egui::DragValue::new(&mut scene.at);
    let (label, moment) = match scene.trig {
        Trigger::Go => {
            ui.label(dim(tr("waits for Go")));
            return false;
        }
        Trigger::Bar => (
            tr("bar"),
            moment.range(1.0..=999.0).speed(0.2).fixed_decimals(0),
        ),
        Trigger::Time => (
            tr("at"),
            moment
                .range(0.0..=3600.0)
                .custom_formatter(|seconds, _| mss(seconds)),
        ),
    };
    ui.label(dim(label));
    ui.add(moment).number_field().changed()
}
