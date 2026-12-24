//! Fixture models on the 3D stage (Zyad, 20 Dec): each kind looks like the real thing. A
//! moving head has a base, a yoke that turns with pan and a head that tilts; a par is a can,
//! a profile a long barrel, a fresnel a short drum with a big lens, a bar a long flat box,
//! strobes and blinders flat panels, hazers and foggers a machine on the floor. Every model
//! turns with the fixture's `rot` and points where its light goes.

use super::*;
use lc_model::FixtureType;

/// The model a fixture type gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Body {
    /// A moving head; `big` for a wash's wide lens, `slim` for a beam's small head.
    Head {
        big: bool,
        slim: bool,
    },
    Par,
    Profile,
    Fresnel,
    Bar,
    Panel,
    Laser,
    Machine,
}

impl Body {
    /// The built-in kinds by name, others (imported) by what they can do and their name.
    pub(super) fn of(kind: &str, fixture_type: &FixtureType) -> Self {
        let name = format!("{kind} {}", fixture_type.name).to_lowercase();
        let has = |word: &str| name.contains(word);
        if fixture_type.haze || has("fog") || has("haze") {
            Self::Machine
        } else if has("laser") {
            Self::Laser
        } else if fixture_type.pan_tilt {
            Self::Head {
                big: has("wash"),
                slim: has("beam"),
            }
        } else if has("bar") || has("batten") || has("pixel") {
            Self::Bar
        } else if has("strobe") || has("blinder") || fixture_type.flash {
            Self::Panel
        } else if has("profile") || has("ellipsoidal") || has("leko") {
            Self::Profile
        } else if has("fresnel") || has("pc ") {
            Self::Fresnel
        } else {
            Self::Par
        }
    }
}

/// Turns a direction `degrees` clockwise around the vertical, seen from above.
pub(super) fn turn(vec: V3, degrees: f64) -> V3 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [
        vec[0] * cos + vec[2] * sin,
        vec[1],
        vec[2] * cos - vec[0] * sin,
    ]
}

/// Two directions square to `forward`, the first level when it can be.
fn square_to(forward: V3, yaw: f64) -> (V3, V3) {
    let side = cross([0.0, 1.0, 0.0], forward);
    let side = if dot(side, side) < 1e-6 {
        turn([1.0, 0.0, 0.0], yaw)
    } else {
        norm(side)
    };
    (side, cross(forward, side))
}

impl Scene {
    /// A box turned any way: its centre, half its size along `axes`, and those axes.
    pub(super) fn turned_box(
        &mut self,
        cam: &Cam,
        centre: V3,
        half: V3,
        axes: [V3; 3],
        fill: Color32,
        edge: Stroke,
    ) {
        let corner = |i: u8| {
            let mut point = centre;
            for (n, axis) in axes.iter().enumerate() {
                let sign = if i & (1 << n) == 0 { -1.0 } else { 1.0 };
                point = add(point, mul(*axis, sign * half[n]));
            }
            point
        };
        let faces: [([u8; 4], f32); 6] = [
            ([2, 3, 7, 6], 1.0),
            ([0, 1, 5, 4], 0.45),
            ([0, 2, 6, 4], 0.65),
            ([1, 3, 7, 5], 0.65),
            ([0, 1, 3, 2], 0.6),
            ([4, 5, 7, 6], 0.8),
        ];
        for (face, light) in faces {
            let pts: Vec<V3> = face.iter().map(|i| corner(*i)).collect();
            self.poly(cam, &pts, shade(fill, light), edge);
        }
    }

    /// A drum: from `back` along `forward` for `length`, `radius` round, with its front
    /// (the lens) in `lens` colour.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn drum(
        &mut self,
        cam: &Cam,
        back: V3,
        forward: V3,
        radius: [f64; 2],
        length: f64,
        fill: Color32,
        lens: Color32,
        edge: Stroke,
    ) {
        const SIDES: usize = 10;
        let (side, up) = square_to(forward, 0.0);
        let front = add(back, mul(forward, length));
        let ring = |at: V3, radius: f64| -> Vec<V3> {
            (0..SIDES)
                .map(|n| {
                    let angle = n as f64 / SIDES as f64 * std::f64::consts::TAU;
                    add(
                        at,
                        add(
                            mul(side, angle.cos() * radius),
                            mul(up, angle.sin() * radius),
                        ),
                    )
                })
                .collect()
        };
        let (rear, near) = (ring(back, radius[0]), ring(front, radius[1]));
        for n in 0..SIDES {
            let next = (n + 1) % SIDES;
            let light = 0.55
                + 0.4
                    * ((n as f64 / SIDES as f64 * std::f64::consts::TAU).sin() * 0.5 + 0.5) as f32;
            self.poly(
                cam,
                &[rear[n], rear[next], near[next], near[n]],
                shade(fill, light),
                edge,
            );
        }
        self.poly(cam, &rear, shade(fill, 0.5), edge);
        self.poly(cam, &near, lens, Stroke::new(edge.width, shade(fill, 1.3)));
    }

    /// A fixture's model at `pos`, turned `yaw` degrees, its light going `dir`; `up` when it
    /// stands on the floor, `pan` the moving head's pan in degrees.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn model(
        &mut self,
        cam: &Cam,
        body: Body,
        pos: V3,
        dir: V3,
        yaw: f64,
        pan: f64,
        up: bool,
        fill: Color32,
        lens: Color32,
        edge: Stroke,
    ) {
        let sign = if up { 1.0 } else { -1.0 };
        let level = [
            turn([1.0, 0.0, 0.0], yaw),
            [0.0, 1.0, 0.0],
            turn([0.0, 0.0, 1.0], yaw),
        ];
        match body {
            Body::Head { big, slim } => {
                // The base against the truss (or the floor), the yoke turning with pan, the
                // head on the yoke's arms pointing where the light goes.
                let base = add(
                    pos,
                    [0.0, sign * -0.06 + if up { -0.12 } else { 0.12 }, 0.0],
                );
                self.turned_box(cam, base, [0.2, 0.06, 0.16], level, fill, edge);
                let yoke = [
                    turn([1.0, 0.0, 0.0], yaw + pan),
                    [0.0, 1.0, 0.0],
                    turn([0.0, 0.0, 1.0], yaw + pan),
                ];
                let centre = add(pos, [0.0, sign * 0.1, 0.0]);
                let width = if big { 0.19 } else { 0.16 };
                for arm in [-1.0, 1.0] {
                    let at = add(add(pos, mul(yoke[0], arm * width)), [0.0, sign * 0.0, 0.0]);
                    self.turned_box(cam, at, [0.025, 0.12, 0.05], yoke, shade(fill, 0.9), edge);
                }
                let (radius, length) = match (big, slim) {
                    (true, _) => ([0.11, 0.16], 0.3),
                    (_, true) => ([0.1, 0.08], 0.32),
                    _ => ([0.11, 0.12], 0.36),
                };
                let back = add(centre, mul(dir, -length * 0.45));
                let back = add(back, [0.0, -sign * 0.1, 0.0]);
                self.drum(cam, back, dir, radius, length, shade(fill, 1.1), lens, edge);
            }
            Body::Par => {
                self.drum(
                    cam,
                    add(pos, mul(dir, -0.16)),
                    dir,
                    [0.1, 0.12],
                    0.3,
                    fill,
                    lens,
                    edge,
                );
                self.bracket(cam, pos, dir, level, up, fill, edge);
            }
            Body::Profile => {
                self.drum(
                    cam,
                    add(pos, mul(dir, -0.3)),
                    dir,
                    [0.13, 0.11],
                    0.26,
                    fill,
                    shade(fill, 0.8),
                    edge,
                );
                self.drum(
                    cam,
                    add(pos, mul(dir, -0.04)),
                    dir,
                    [0.07, 0.07],
                    0.28,
                    shade(fill, 0.9),
                    lens,
                    edge,
                );
                self.bracket(cam, pos, dir, level, up, fill, edge);
            }
            Body::Fresnel => {
                self.drum(
                    cam,
                    add(pos, mul(dir, -0.14)),
                    dir,
                    [0.14, 0.15],
                    0.24,
                    fill,
                    lens,
                    edge,
                );
                self.bracket(cam, pos, dir, level, up, fill, edge);
            }
            Body::Bar => {
                let (side, face) = square_to(dir, yaw);
                let along = if dot(side, level[0]).abs() > 0.5 {
                    side
                } else {
                    level[0]
                };
                let across = cross(dir, along);
                self.turned_box(
                    cam,
                    pos,
                    [0.5, 0.04, 0.06],
                    [along, norm(across), dir],
                    fill,
                    edge,
                );
                let _ = face;
                // A row of lenses on the front.
                for n in 0..6 {
                    let at = add(
                        add(pos, mul(dir, 0.065)),
                        mul(along, (f64::from(n) - 2.5) * 0.16),
                    );
                    self.turned_box(
                        cam,
                        at,
                        [0.05, 0.03, 0.006],
                        [along, norm(across), dir],
                        lens,
                        Stroke::NONE,
                    );
                }
            }
            Body::Panel => {
                let (side, face) = square_to(dir, yaw);
                self.turned_box(cam, pos, [0.26, 0.12, 0.06], [side, face, dir], fill, edge);
                self.turned_box(
                    cam,
                    add(pos, mul(dir, 0.065)),
                    [0.22, 0.08, 0.006],
                    [side, face, dir],
                    lens,
                    Stroke::NONE,
                );
                self.bracket(cam, pos, dir, level, up, fill, edge);
            }
            Body::Laser => {
                let (side, face) = square_to(dir, yaw);
                self.turned_box(
                    cam,
                    add(pos, mul(dir, -0.1)),
                    [0.12, 0.07, 0.16],
                    [side, face, dir],
                    fill,
                    edge,
                );
                self.turned_box(
                    cam,
                    add(pos, mul(dir, 0.065)),
                    [0.05, 0.03, 0.006],
                    [side, face, dir],
                    lens,
                    Stroke::NONE,
                );
            }
            Body::Machine => {
                // A box on the floor with its nozzle to the front.
                let foot = add(pos, [0.0, -0.04, 0.0]);
                self.turned_box(cam, foot, [0.28, 0.16, 0.18], level, fill, edge);
                let nozzle = add(foot, add(mul(level[2], 0.2), [0.0, 0.02, 0.0]));
                self.drum(
                    cam,
                    nozzle,
                    level[2],
                    [0.04, 0.05],
                    0.1,
                    shade(fill, 0.8),
                    shade(fill, 0.4),
                    edge,
                );
            }
        }
    }

    /// The hanging bracket of a fixed light: a U from the truss (or the floor stand) to the
    /// sides of the light.
    #[allow(clippy::too_many_arguments)]
    fn bracket(
        &mut self,
        cam: &Cam,
        pos: V3,
        dir: V3,
        level: [V3; 3],
        up: bool,
        fill: Color32,
        edge: Stroke,
    ) {
        let (side, _) = square_to(dir, 0.0);
        let side = if dot(side, side) < 0.5 {
            level[0]
        } else {
            side
        };
        let sign = if up { -1.0 } else { 1.0 };
        let top = add(pos, [0.0, sign * 0.17, 0.0]);
        self.turned_box(cam, top, [0.03, 0.012, 0.03], level, shade(fill, 0.8), edge);
        for arm in [-1.0, 1.0] {
            let from = add(top, mul(side, arm * 0.15));
            let to = add(pos, mul(side, arm * 0.15));
            self.line(cam, from, to, 0.02, shade(fill, 0.8));
        }
        self.line(
            cam,
            add(top, mul(side, -0.15)),
            add(top, mul(side, 0.15)),
            0.02,
            shade(fill, 0.8),
        );
    }
}

#[cfg(test)]
#[path = "../../tests/stage/models.rs"]
mod tests;
