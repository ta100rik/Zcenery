//! Studio: the song's fog and haze timer (D227).

use lc_model::FogTimer;

use super::*;

/// On and off in seconds and the output, with what it adds up to in an hour against the
/// show's limit.
pub(super) fn smoke_row(ui: &mut Ui, engine: &mut Engine, place: SongPlace) -> bool {
    let limit = engine.show.smoke.fitted().per_hour;
    let Some(song) = place.song_mut(engine) else {
        return false;
    };
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        changed |= timer_switch(ui, song);
        match song.smoke.as_mut() {
            Some(timer) => changed |= timer_fields(ui, timer),
            None => {
                ui.label(dim(tr("off: the hazers do what the scenes say")));
            }
        }
    });
    if let Some(timer) = song.smoke {
        hour_total(ui, smoke_minutes(timer), limit);
    }
    changed
}

fn timer_switch(ui: &mut Ui, song: &mut Song) -> bool {
    let mut on = song.smoke.is_some();
    let switched = ui.checkbox(&mut on, tr("Fog and haze timer")).changed();
    if switched {
        song.smoke = on.then(FogTimer::default);
    }
    switched
}

/// Seconds on, seconds off and the output in percent.
fn timer_fields(ui: &mut Ui, timer: &mut FogTimer) -> bool {
    let mut changed = ui
        .add(
            egui::DragValue::new(&mut timer.on)
                .range(1.0..=600.0)
                .speed(1.0)
                .suffix(" s"),
        )
        .on_hover_text(tr("Seconds on"))
        .changed();
    ui.label(dim(tr("on,")));
    changed |= ui
        .add(
            egui::DragValue::new(&mut timer.off)
                .range(0.0..=3600.0)
                .speed(1.0)
                .suffix(" s"),
        )
        .on_hover_text(tr("Seconds off"))
        .changed();
    ui.label(dim(tr("off, at")));
    changed |= ui
        .add(
            egui::DragValue::new(&mut timer.level)
                .range(0.0..=100.0)
                .speed(1.0)
                .suffix(" %"),
        )
        .changed();
    *timer = timer.fitted();
    changed
}

/// What the timer adds up to in an hour, in amber when it is over the show's limit.
fn hour_total(ui: &mut Ui, minutes: f64, limit: Option<f64>) {
    let made = lc_engine::trf(
        "About {} minutes of full output an hour",
        &[&format!("{minutes:.0}")],
    );
    match limit {
        Some(limit) if minutes > limit => {
            ui.label(
                RichText::new(lc_engine::trf(
                    "{}: over the show's limit of {} minutes, so the console stops the hazers there",
                    &[&made, &format!("{limit:.0}")],
                ))
                .color(theme::AMBER),
            );
        }
        Some(limit) => {
            ui.label(dim(lc_engine::trf(
                "{}; the show allows {}",
                &[&made, &format!("{limit:.0}")],
            )));
        }
        None => {
            ui.label(dim(&made));
        }
    }
}

/// Minutes of full output an hour a timer makes (half output counts half), as the
/// console's safety limit counts them.
fn smoke_minutes(timer: FogTimer) -> f64 {
    let timer = timer.fitted();
    60.0 * timer.on / (timer.on + timer.off) * timer.level / 100.0
}

#[cfg(test)]
#[path = "../../../../../tests/shared/lineup/detail/song/smoke.rs"]
mod tests;
