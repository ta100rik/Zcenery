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
            if icons::tab(ui, Icon::Add, tr("New scene"), scene_count == 0, CUE).clicked() {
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

    /// One scene: its picture (a tap edits it), its settings, copy and take out.
    fn scene_line(
        &self,
        ui: &mut Ui,
        engine: &mut Engine,
        scene_index: usize,
        taps: &mut SceneTaps,
    ) {
        let place = SongPlace::of(self.lineup.sel);
        if scene_picture(ui, engine, place, scene_index, ROW_PICTURE).clicked() {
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
                theme::text_field(&mut scene.name)
                    .desired_width(128.0)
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

    /// Edit a scene (D113): first its lights, then their look.
    pub(crate) fn edit_scene(
        &mut self,
        engine: &mut Engine,
        artist_index: usize,
        song_index: usize,
        scene_index: Option<usize>,
    ) {
        engine.scene_edit(artist_index, song_index, scene_index);
        self.btab = crate::BTab::Groups;
        // The editor is on screen 2; a console with one screen goes there.
        self.scr = 2;
    }

    /// Saves the scene being edited and opens the next one of its song: the one after it, or
    /// a new one after the last.
    pub(crate) fn save_and_edit_next(&mut self, engine: &mut Engine) {
        self.edit_done(engine, true);
        let FSel {
            artist,
            song,
            scene,
            ..
        } = self.lineup.sel;
        let after = scene + 1;
        let next = engine.scene(artist, song, after).map(|_| after);
        self.edit_scene(engine, artist, song, next);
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

/// How big a scene's picture is in the list of a song.
const ROW_PICTURE: egui::Vec2 = egui::vec2(56.0, 40.0);

/// What the stage looks like in this scene, with a pencil: a tap edits the scene.
pub(in crate::shared::lineup::detail) fn scene_picture(
    ui: &mut Ui,
    engine: &Engine,
    place: SongPlace,
    scene_index: usize,
    size: egui::Vec2,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if let Some(scene) = engine.scene(place.artist, place.song, scene_index) {
        let rig = engine.scene_summary(place.artist, scene).rig;
        icons::stage_map(ui, rect, &rig);
    }
    let edge = if response.hovered() {
        BRAND
    } else {
        theme::LINE
    };
    let stroke = egui::Stroke::new(1.0, edge);
    ui.painter()
        .rect_stroke(rect, 5.0, stroke, egui::StrokeKind::Inside);
    let pencil = rect.right_top() + egui::vec2(-10.0, 10.0);
    icons::paint(ui, pencil, 6.0, Icon::Edit, BRAND);
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tr("Edit this scene"))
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
        .width(80.0)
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
        Trigger::Go => return false,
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
