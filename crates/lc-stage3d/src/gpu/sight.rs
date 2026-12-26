//! What a camera or a lamp can see, to skip everything else.

use glam::{Mat4, Vec3, Vec4};

use super::meshes::Ball;

/// The five sides of a view; behind its far side nothing matters.
pub(super) struct Sight {
    /// Each side as its direction inwards and its distance.
    sides: [(Vec3, f32); 5],
}

impl Sight {
    /// `to_picture` has depth 0 close to the lamp.
    pub fn of_lamp(to_picture: &Mat4) -> Self {
        Self::new(to_picture, to_picture.transpose().z_axis)
    }

    /// `to_screen` has depth 1 close to the camera.
    pub fn of_camera(to_screen: &Mat4) -> Self {
        let rows = to_screen.transpose();
        Self::new(to_screen, rows.w_axis - rows.z_axis)
    }

    fn new(to_picture: &Mat4, front: Vec4) -> Self {
        let rows = to_picture.transpose();
        let sides = [
            rows.w_axis + rows.x_axis,
            rows.w_axis - rows.x_axis,
            rows.w_axis + rows.y_axis,
            rows.w_axis - rows.y_axis,
            front,
        ];
        Self {
            sides: sides.map(|side| {
                let length = side.truncate().length();
                (side.truncate() / length, side.w / length)
            }),
        }
    }

    pub fn reaches(&self, ball: &Ball) -> bool {
        self.sides
            .iter()
            .all(|(inwards, distance)| inwards.dot(ball.middle) + distance > -ball.radius)
    }
}

#[cfg(test)]
#[path = "../../tests/gpu/sight.rs"]
mod tests;
