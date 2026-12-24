//! The 3D stage's camera: vector maths, and how a point in the room lands on the screen and back.

use super::*;

pub(super) type V3 = [f64; 3];

pub(super) fn sub(lhs: V3, rhs: V3) -> V3 {
    [lhs[0] - rhs[0], lhs[1] - rhs[1], lhs[2] - rhs[2]]
}

pub(super) fn add(lhs: V3, rhs: V3) -> V3 {
    [lhs[0] + rhs[0], lhs[1] + rhs[1], lhs[2] + rhs[2]]
}

pub(super) fn mul(vec: V3, factor: f64) -> V3 {
    [vec[0] * factor, vec[1] * factor, vec[2] * factor]
}

pub(super) fn dot(lhs: V3, rhs: V3) -> f64 {
    lhs[0].mul_add(rhs[0], lhs[1].mul_add(rhs[1], lhs[2] * rhs[2]))
}

pub(super) fn cross(lhs: V3, rhs: V3) -> V3 {
    [
        lhs[1] * rhs[2] - lhs[2] * rhs[1],
        lhs[2] * rhs[0] - lhs[0] * rhs[2],
        lhs[0] * rhs[1] - lhs[1] * rhs[0],
    ]
}

pub(super) fn norm(vec: V3) -> V3 {
    let length = dot(vec, vec).sqrt().max(1e-9);
    mul(vec, 1.0 / length)
}

pub(super) struct Cam {
    pub(super) eye: V3,
    pub(super) forward: V3,
    pub(super) right: V3,
    pub(super) up: V3,
    pub(super) focal: f64,
    pub(super) centre: Pos2,
}

impl Cam {
    pub(super) fn new(stage: &Stage, rect: Rect) -> Self {
        let (cy, sy, cp, sp) = (
            stage.yaw.cos(),
            stage.yaw.sin(),
            stage.pitch.cos(),
            stage.pitch.sin(),
        );
        let eye = add(stage.target, mul([cp * sy, sp, cp * cy], stage.dist));
        let forward = norm(sub(stage.target, eye));
        let right = norm(cross(forward, [0.0, 1.0, 0.0]));
        let up = cross(right, forward);
        let focal = f64::from(rect.height()) / (2.0 * (21f64).to_radians().tan());
        Self {
            eye,
            forward,
            right,
            up,
            focal,
            centre: rect.center(),
        }
    }
    /// A fixed view (D163): far away with a narrow lens, so it looks flat, and the room
    /// fills it.
    pub(super) fn fixed(view: View, room: &lc_model::Room, rect: Rect) -> Self {
        let dist = 300.0;
        let (yaw, pitch, target, span) = match view {
            View::Top => (
                0.0_f64,
                1.5607_f64,
                [0.0, 0.0, 0.0],
                [room.width, room.depth],
            ),
            View::Front => (
                0.0,
                0.0001,
                [0.0, room.height / 2.0, 0.0],
                [room.width, room.height],
            ),
            _ => (
                std::f64::consts::FRAC_PI_2,
                0.0001,
                [0.0, room.height / 2.0, 0.0],
                [room.depth, room.height],
            ),
        };
        let (cy, sy, cp, sp) = (yaw.cos(), yaw.sin(), pitch.cos(), pitch.sin());
        let eye = add(target, mul([cp * sy, sp, cp * cy], dist));
        let forward = norm(sub(target, eye));
        let right = norm(cross(forward, [0.0, 1.0, 0.0]));
        let up = cross(right, forward);
        let fit = (f64::from(rect.width()) / (span[0] + 1.5))
            .min(f64::from(rect.height() - 24.0) / (span[1] + 1.5));
        Self {
            eye,
            forward,
            right,
            up,
            focal: fit * dist,
            centre: rect.center() + Vec2::new(0.0, 8.0),
        }
    }

    /// Screen point and depth; None behind the camera.
    pub(super) fn project(&self, point: V3) -> Option<(Pos2, f64)> {
        let offset = sub(point, self.eye);
        let z = dot(offset, self.forward);
        if z < 0.2 {
            return None;
        }
        let screen = Pos2::new(
            self.centre.x + (dot(offset, self.right) / z * self.focal) as f32,
            self.centre.y - (dot(offset, self.up) / z * self.focal) as f32,
        );
        Some((screen, z))
    }
    /// Where a screen point hits the floor (height `y`).
    pub(super) fn floor(&self, screen: Pos2, y: f64) -> Option<(f64, f64)> {
        self.plane(screen, 1, y)
    }

    /// Where a screen point hits the plane where coordinate `axis` (0 x, 1 y, 2 z) is `v`,
    /// as a floor point (x, z).
    pub(super) fn plane(&self, screen: Pos2, axis: usize, value: f64) -> Option<(f64, f64)> {
        self.hit(screen, axis, value)
            .map(|point| (point[0], point[2]))
    }

    /// Where a screen point hits the plane where coordinate `axis` is `value`.
    pub(super) fn hit(&self, screen: Pos2, axis: usize, value: f64) -> Option<V3> {
        let level = value;
        let (sx, sy) = (
            f64::from(screen.x - self.centre.x) / self.focal,
            f64::from(screen.y - self.centre.y) / self.focal,
        );
        let dir = norm(add(
            self.forward,
            add(mul(self.right, sx), mul(self.up, -sy)),
        ));
        if dir[axis].abs() < 1e-6 {
            return None;
        }
        let dist = (level - self.eye[axis]) / dir[axis];
        if dist <= 0.0 {
            return None;
        }
        Some(add(self.eye, mul(dir, dist)))
    }
}
