//! What an effect with steps can change: brightness, colour, movement and zoom.

use crate::{Attribute, Effect};

/// One thing an effect changes, as an operator names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ingredient {
    Brightness,
    Colour,
    Movement,
    Zoom,
}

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

    /// Takes `ingredient` out of every step. The last one stays: an effect of nothing does
    /// nothing.
    pub fn take_out(&mut self, ingredient: Ingredient) {
        if !self.can_lose(ingredient) {
            return;
        }
        for step in &mut self.steps {
            for attr in ingredient.attributes() {
                step.look.clear(*attr);
            }
            if ingredient == Ingredient::Movement {
                step.aims.clear();
            }
        }
    }

    /// True when it has `ingredient` and something besides.
    #[must_use]
    pub fn can_lose(&self, ingredient: Ingredient) -> bool {
        let all = Ingredient::ALL.iter().filter(|one| self.has(**one));
        self.has(ingredient) && all.count() > 1
    }
}

#[cfg(test)]
#[path = "../../tests/effects/ingredient.rs"]
mod tests;
