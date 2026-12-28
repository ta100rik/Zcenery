//! Pointing the lights of a step, and fanning them out.

use eframe::egui::{Slider, Ui};
use lc_engine::{Engine, tr};
use lc_model::{Aim, Effect, Step, lean, leaning};
use lc_widgets::theme;

/// A slider that spreads the lights of step `index` out, or crosses them.
pub(super) fn fan(ui: &mut Ui, engine: &Engine, effect: &mut Effect, index: usize) {
    let aims = engine.step_aims(effect, index);
    let leans: Vec<(f64, f64)> = aims.into_iter().map(lean).collect();
    let before = fan_of(&leans);
    let mut fan = before;
    ui.add_space(12.0);
    ui.label(theme::dim(tr("Fan")));
    ui.spacing_mut().slider_width = 160.0;
    ui.add(Slider::new(&mut fan, -60.0..=60.0).show_value(false))
        .on_hover_text(tr("Spreads the lights out, or crosses them"));
    if (fan - before).abs() > 1e-9 {
        point(&mut effect.steps[index], fanned(&leans, fan));
    }
}

/// Points the lights in this step, instead of any figure around the scene's position.
pub(super) fn point(step: &mut Step, aims: Vec<Aim>) {
    step.look.pan = None;
    step.look.tilt = None;
    step.aims = aims;
}

/// How far the last light leans further to the right than the middle.
fn fan_of(leans: &[(f64, f64)]) -> f64 {
    match (leans.first(), leans.last()) {
        (Some(first), Some(last)) => (last.0 - first.0) / 2.0,
        _ => 0.0,
    }
}

/// The lights spread evenly to both sides of their middle, `fan` degrees at the ends.
fn fanned(leans: &[(f64, f64)], fan: f64) -> Vec<Aim> {
    let centre = leans.iter().map(|lean| lean.0).sum::<f64>() / leans.len().max(1) as f64;
    let last = leans.len().saturating_sub(1).max(1) as f64;
    let spread = |(index, (_, front)): (usize, &(f64, f64))| {
        let side = (index as f64 / last).mul_add(2.0, -1.0);
        leaning(fan.mul_add(side, centre), *front)
    };
    leans.iter().enumerate().map(spread).collect()
}

#[cfg(test)]
#[path = "../../../../tests/shared/tools/maker/aim.rs"]
mod tests;
