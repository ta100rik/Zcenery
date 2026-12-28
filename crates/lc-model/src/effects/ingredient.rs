//! What an effect with steps can change: brightness, colour, movement and zoom, each on or
//! off for all its steps at once.

use crate::{Attribute, Effect, Figure, Step};

/// One thing an effect changes, as an operator names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ingredient {
    Brightness,
    Colour,
    Movement,
    Zoom,
}

/// How far a new movement goes to each side, in degrees.
const NEW_SWING: f64 = 30.0;

impl Ingredient {
    pub const ALL: [Self; 4] = [Self::Brightness, Self::Colour, Self::Movement, Self::Zoom];

    /// The attributes it stands for; the first one is its picture.
    #[must_use]
    pub const fn attributes(self) -> &'static [Attribute] {
        match self {
            Self::Brightness => &[Attribute::Dim],
            Self::Colour => &[Attribute::Hue, Attribute::Sat],
            Self::Movement => &[Attribute::Pan, Attribute::Tilt],
            Self::Zoom => &[Attribute::Zoom],
        }
    }
}

impl Effect {
    /// True when its steps change `ingredient`.
    #[must_use]
    pub fn has(&self, ingredient: Ingredient) -> bool {
        let attributes = ingredient.attributes();
        attributes.iter().any(|attr| self.changes(*attr))
    }

    /// Adds `ingredient` to every step, with a start that shows at once, or takes it out. The
    /// last one stays: an effect of nothing does nothing.
    pub fn switch(&mut self, ingredient: Ingredient) {
        if !self.has(ingredient) {
            self.add(ingredient);
        } else if Ingredient::ALL.iter().filter(|one| self.has(**one)).count() > 1 {
            self.take_out(ingredient);
        }
    }

    fn add(&mut self, ingredient: Ingredient) {
        if ingredient == Ingredient::Movement {
            let figure = if self.steps.len() < Figure::Circle.steps() {
                Figure::Line
            } else {
                Figure::Circle
            };
            self.follow(figure, NEW_SWING);
            return;
        }
        let count = self.steps.len() as f64;
        for (index, step) in self.steps.iter_mut().enumerate() {
            start_with(step, ingredient, index, count);
        }
    }

    fn take_out(&mut self, ingredient: Ingredient) {
        for step in &mut self.steps {
            for attr in ingredient.attributes() {
                step.look.clear(*attr);
            }
        }
    }
}

/// Every other step dark or narrow, and the colours spread over the wheel.
fn start_with(step: &mut Step, ingredient: Ingredient, index: usize, count: f64) {
    let is_even = index.is_multiple_of(2);
    match ingredient {
        Ingredient::Brightness => step.look.dim = Some(if is_even { 100.0 } else { 0.0 }),
        Ingredient::Colour => {
            step.look.hue = Some((index as f64 * 360.0 / count).round());
            step.look.sat = Some(100.0);
        }
        Ingredient::Zoom => step.look.zoom = Some(if is_even { 10.0 } else { 40.0 }),
        Ingredient::Movement => {}
    }
}

#[cfg(test)]
#[path = "../../tests/effects/ingredient.rs"]
mod tests;
