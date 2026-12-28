//! "Surprise me": an effect put together by chance, from choices that go well together.

use crate::{Direction, Effect, Figure, Ingredient, Order, PartialLook, Step};

/// Colours that look good after each other: hues, each palette used from its start.
const PALETTES: [&[f64]; 6] = [
    &[0.0, 225.0],
    &[320.0, 180.0, 275.0],
    &[25.0, 0.0, 50.0],
    &[180.0, 225.0, 200.0],
    &[120.0, 180.0, 50.0],
    &[0.0, 50.0, 120.0, 180.0, 225.0, 320.0],
];
const DIRECTIONS: [Direction; 5] = [
    Direction::Forward,
    Direction::Backward,
    Direction::Out,
    Direction::In,
    Direction::Mixed,
];

/// Picks by chance; the same seed gives the same picks.
struct Dice(u64);

impl Dice {
    fn roll(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mixed = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[(self.roll() % from.len() as u64) as usize]
    }
}

impl Effect {
    /// Another effect on the same lights at the same beat, by chance, of what the lights
    /// `can` do. The same `seed` gives the same effect.
    pub fn surprise(&mut self, seed: u64, can: &[Ingredient]) {
        let mut dice = Dice(seed);
        let count = dice.pick(&[2, 3, 4, 4, 6, 8]);
        self.steps = vec![Step::new(PartialLook::default()); count];
        self.beats = Some(count as f64 * dice.pick(&[0.5, 1.0, 1.0]));
        self.base = None;
        self.fade = dice.pick(&[0.0, 0.4, 1.0, 1.0]);
        self.spread = dice.pick(&[0.0, 180.0, 360.0, 360.0]);
        self.order = Order {
            direction: dice.pick(&DIRECTIONS),
            together: dice.pick(&[1, 1, 2]),
            mirror: dice.pick(&[false, true]),
        };
        self.light_by_chance(&mut dice);
        if can.contains(&Ingredient::Colour) {
            self.colour_by_chance(&mut dice);
        }
        if can.contains(&Ingredient::Movement) && dice.pick(&[true, true, false]) {
            let figure = dice.pick(&[Figure::Line, Figure::Circle, Figure::Eight]);
            self.follow(figure, dice.pick(&[20.0, 35.0, 50.0]));
        }
        if can.contains(&Ingredient::Zoom) && dice.pick(&[true, false]) {
            self.switch(Ingredient::Zoom);
        }
    }

    /// The first step is always at full, so something shows.
    fn light_by_chance(&mut self, dice: &mut Dice) {
        for (index, step) in self.steps.iter_mut().enumerate() {
            let dim = if index == 0 {
                100.0
            } else {
                dice.pick(&[0.0, 0.0, 30.0, 100.0])
            };
            step.look.dim = Some(dim);
        }
    }

    fn colour_by_chance(&mut self, dice: &mut Dice) {
        let palette = dice.pick(&PALETTES);
        for (index, step) in self.steps.iter_mut().enumerate() {
            step.look.hue = Some(palette[index % palette.len()]);
            step.look.sat = Some(100.0);
        }
    }
}

#[cfg(test)]
#[path = "../../tests/effects/surprise.rs"]
mod tests;
