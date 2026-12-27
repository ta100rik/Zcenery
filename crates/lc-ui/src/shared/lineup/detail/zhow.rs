//! The event (.zhow): its name, the fog limit, and the transitions artists copy from.

use super::*;

impl App {
    pub(crate) fn zhow_detail(&mut self, ui: &mut Ui, engine: &mut Engine) -> bool {
        title(
            ui,
            None,
            tr("The event"),
            tr("The stage of Scenery, the artists below, and the transitions to copy from"),
        );
        let mut changed = false;
        let mut add_artist = false;
        ui.horizontal_wrapped(|ui| {
            changed |= event_name_field(ui, engine);
            add_artist = icons::button(ui, Icon::Add, tr("Add an artist"), false, BRAND).clicked();
            let load = tr("Load a file: an artist, a song or a scene someone sent you");
            if icons::button(ui, Icon::Folder, load, false, INK).clicked() {
                self.lineup.files = true;
                self.lineup.upd = false;
            }
        });
        if self.studio {
            changed |= smoke_limit_row(ui, engine);
        }
        ui.add_space(6.0);
        changed |= transitions(ui, engine);
        if engine.show.lineup.artists.is_empty() {
            ui.label(dim(tr(
                "No artists yet: tap + Artist, or Load a file to add an artist someone sent you.",
            )));
        }
        if add_artist {
            self.act(engine, Act::Artist);
        }
        changed
    }
}

/// The event's name; until it has one it takes the show's.
fn event_name_field(ui: &mut Ui, engine: &mut Engine) -> bool {
    let lineup = &mut engine.show.lineup;
    if lineup.name.is_empty() {
        lineup.name.clone_from(&engine.show.name);
    }
    ui.add(
        theme::text_field(&mut lineup.name)
            .desired_width(180.0)
            .char_limit(40),
    )
    .changed()
}

/// Studio: the fog and haze safety limit for the whole show (D227); none unless set.
fn smoke_limit_row(ui: &mut Ui, engine: &mut Engine) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        let limit = engine.show.smoke.fitted();
        let mut on = limit.per_hour.is_some();
        if ui.checkbox(&mut on, tr("Fog and haze limit")).changed() {
            engine.show.smoke.per_hour = on.then_some(15.0);
            changed = true;
        }
        let Some(mut minutes) = limit.per_hour else {
            ui.label(dim(tr("off: no limit on fog and haze")));
            return;
        };
        ui.label(dim(tr("at most")));
        let minutes_field = egui::DragValue::new(&mut minutes)
            .range(1.0..=60.0)
            .speed(0.5)
            .max_decimals(0)
            .suffix(" min");
        if ui.add(minutes_field).changed() {
            engine.show.smoke.per_hour = Some(minutes);
            engine.show.smoke = engine.show.smoke.fitted();
            changed = true;
        }
        ui.label(dim(tr(
            "of full output in any hour; the console stops the hazers above it",
        )));
    });
    changed
}

/// The library of transitions: one line each, and a button for a new one.
fn transitions(ui: &mut Ui, engine: &mut Engine) -> bool {
    ui.label(
        RichText::new(tr("Transitions: short runs of scenes between songs"))
            .font(theme::head(15.0)),
    );
    let ids: Vec<u32> = engine
        .show
        .lineup
        .interludes
        .iter()
        .filter_map(|interlude| interlude.id)
        .collect();
    let mut changed = false;
    let mut taken_out = None;
    for id in ids {
        ui.horizontal_wrapped(|ui| {
            changed |= transition_line(ui, engine, id);
            let take_out = tr("Take this transition out");
            if icons::button(ui, Icon::Delete, take_out, false, PROG).clicked() {
                taken_out = Some(id);
            }
        });
    }
    if let Some(id) = taken_out {
        take_transition_out(engine, id);
        changed = true;
    }
    if icons::button(ui, Icon::Add, tr("Add a transition"), false, FX).clicked() {
        add_transition(engine);
        changed = true;
    }
    changed
}

/// One transition: its name, its scenes, and a button to add what is in the programmer.
fn transition_line(ui: &mut Ui, engine: &mut Engine, id: u32) -> bool {
    let mut changed = false;
    if let Some(interlude) = engine.interlude_mut(InterludeAt::Lib(id)) {
        changed |= ui
            .add(
                theme::text_field(&mut interlude.name)
                    .desired_width(170.0)
                    .char_limit(30),
            )
            .changed();
    }
    changed |= interlude_steps(ui, engine, InterludeAt::Lib(id));
    let add_scene = tr("Add a scene from the programmer");
    if icons::button(ui, Icon::Store, add_scene, false, BRAND).clicked() {
        engine.interlude_add(InterludeAt::Lib(id));
    }
    changed
}

/// Out of the library, and artists that used it go straight on between songs.
fn take_transition_out(engine: &mut Engine, id: u32) {
    let lineup = &mut engine.show.lineup;
    lineup
        .interludes
        .retain(|interlude| interlude.id != Some(id));
    for artist in &mut lineup.artists {
        artist.interlude_id = artist.interlude_id.filter(|used| *used != id);
    }
}

fn add_transition(engine: &mut Engine) {
    let lineup = &mut engine.show.lineup;
    let id = lineup.next_id();
    lineup.interludes.push(Interlude {
        id: Some(id),
        name: format!("Transition {id}"),
        is_interlude: true,
        scenes: vec![],
    });
}
