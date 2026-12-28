//! Painting the 3D stage: boxes, trusses, soft beams, pools of light and lenses, sorted far to near.

use super::*;

#[derive(Clone, Copy)]
/// One fixture's light: where it starts, where it goes, how far, half its beam angle.
pub(super) struct Light {
    pub(super) from: V3,
    pub(super) dir: V3,
    pub(super) len: f64,
    pub(super) half: f64,
    pub(super) colour: Color32,
}

/// Things to paint, sorted far to near.
pub(super) struct Scene {
    pub(super) items: Vec<(f64, Shape)>,
    /// Light on the floor itself: painted before everything that stands on it.
    pub(super) floor: Vec<Shape>,
}

/// True for a face that is thinner than a quarter of a pixel. It would not show, but its sharp
/// corners would draw a line right across the stage.
fn is_seen_edge_on(corners: &[Pos2]) -> bool {
    let next = |index: usize| corners[(index + 1) % corners.len()];
    let (mut twice_area, mut around) = (0.0, 0.0);
    for (index, corner) in corners.iter().enumerate() {
        let next = next(index);
        twice_area += corner.x * next.y - next.x * corner.y;
        around += corner.distance(next);
    }
    twice_area.abs() < 0.25 * around
}

impl Scene {
    pub(super) fn poly(&mut self, cam: &Cam, pts: &[V3], fill: Color32, stroke: Stroke) {
        let mut out = Vec::with_capacity(pts.len());
        let mut depth = 0.0;
        for point in pts {
            let Some((screen, z)) = cam.project(*point) else {
                return;
            };
            out.push(screen);
            depth += z;
        }
        if is_seen_edge_on(&out) {
            return;
        }
        let mean_depth = depth / pts.len() as f64;
        self.items
            .push((mean_depth, Shape::convex_polygon(out, fill, stroke)));
    }

    /// An axis-aligned box: centre x/z, floor y0, sizes.
    pub(super) fn cube(&mut self, cam: &Cam, centre: V3, size: V3, fill: Color32, edge: Stroke) {
        let [x, y, z] = centre;
        let [w, height, depth] = [size[0] / 2.0, size[1], size[2] / 2.0];
        let corner = |i: u8| {
            [
                if i & 1 == 0 { x - w } else { x + w },
                if i & 2 == 0 { y } else { y + height },
                if i & 4 == 0 { z - depth } else { z + depth },
            ]
        };
        let faces: [([u8; 4], f32); 6] = [
            ([2, 3, 7, 6], 1.0),
            ([0, 1, 3, 2], 0.6),
            ([4, 5, 7, 6], 0.75),
            ([0, 4, 6, 2], 0.65),
            ([1, 5, 7, 3], 0.65),
            ([0, 1, 5, 4], 0.4),
        ];
        for (face, light) in faces {
            let pts: Vec<V3> = face.iter().map(|i| corner(*i)).collect();
            self.poly(cam, &pts, shade(fill, light), edge);
        }
    }

    /// A line in the scene, `w` metres thick (thinner further away).
    pub(super) fn line(&mut self, cam: &Cam, start: V3, end: V3, w: f64, colour: Color32) {
        let (Some((pa, za)), Some((pb, zb))) = (cam.project(start), cam.project(end)) else {
            return;
        };
        let z = f64::midpoint(za, zb);
        let px = ((w * cam.focal / z) as f32).clamp(0.6, 6.0);
        self.items
            .push((z, Shape::line_segment([pa, pb], Stroke::new(px, colour))));
    }

    /// A box truss from `a` to `b` (D92): four chords and zigzag braces, like the real thing.
    pub(super) fn lattice(&mut self, cam: &Cam, start: V3, end: V3, colour: Color32) {
        let dir = norm(sub(end, start));
        let side_u = norm(if dir[1].abs() > 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            cross(dir, [0.0, 1.0, 0.0])
        });
        let side_v = cross(side_u, dir);
        let half = 0.15;
        let corner = |point: V3, i: u8| {
            let su = if i & 1 == 0 { -half } else { half };
            let sv = if i & 2 == 0 { -half } else { half };
            add(point, add(mul(side_u, su), mul(side_v, sv)))
        };
        for i in 0..4 {
            self.line(cam, corner(start, i), corner(end, i), 0.05, colour);
        }
        let len = dot(sub(end, start), dir);
        let n = ((len / 0.5).round() as usize).max(1);
        let brace = shade(colour, 0.8);
        for step in 0..n {
            let (from, to) = (
                add(start, mul(dir, len * step as f64 / n as f64)),
                add(start, mul(dir, len * (step + 1) as f64 / n as f64)),
            );
            // Zigzag on all four faces.
            for (i, j) in [(0, 1), (1, 3), (3, 2), (2, 0)] {
                let (x, y) = if step % 2 == 0 { (i, j) } else { (j, i) };
                self.line(cam, corner(from, x), corner(to, y), 0.02, brace);
            }
        }
    }

    /// A soft beam (D92): light adds up (additive colour), brightest at the lens, fading
    /// along its length and towards its edge, with a narrower core inside.
    pub(super) fn beam(&mut self, cam: &Cam, light: &Light, strength: f32) {
        let radius = light.len * light.half.tan();
        for (ring_radius, kk) in [(radius, 0.55 * strength), (radius * 0.45, 0.6 * strength)] {
            self.cone(cam, light, ring_radius, kk);
        }
    }

    pub(super) fn cone(&mut self, cam: &Cam, light: &Light, radius: f64, strength: f32) {
        let Light {
            from,
            dir,
            len,
            colour,
            ..
        } = *light;
        let end = add(from, mul(dir, len));
        let side_a = norm(if dir[1].abs() > 0.9 {
            cross(dir, [1.0, 0.0, 0.0])
        } else {
            cross(dir, [0.0, 1.0, 0.0])
        });
        let side_b = cross(dir, side_a);
        let Some((apex, z0)) = cam.project(from) else {
            return;
        };
        let mut mesh = Mesh::default();
        let vertex = |pos: Pos2, alpha: f32| Vertex {
            pos,
            uv: egui::epaint::WHITE_UV,
            color: glow(colour, alpha),
        };
        // Two rings: half way (still bright) and at the end (faded); the edge is darker.
        mesh.vertices.push(vertex(apex, strength));
        let n: u32 = 20;
        let mut depth = z0;
        for (ring, (t_len, kk)) in [(0.5, 0.45 * strength), (1.0, 0.12 * strength)]
            .into_iter()
            .enumerate()
        {
            for i in 0..n {
                let angle = f64::from(i) / f64::from(n) * std::f64::consts::TAU;
                let rim = add(
                    mul(side_a, radius * t_len * angle.cos()),
                    mul(side_b, radius * t_len * angle.sin()),
                );
                let point = add(add(from, mul(sub(end, from), t_len)), rim);
                let Some((screen, z)) = cam.project(point) else {
                    return;
                };
                depth += z / f64::from(2 * n + 1);
                // The side facing the camera reads brighter than the silhouette.
                let facing = dot(norm(rim), mul(cam.forward, -1.0)).abs();
                mesh.vertices
                    .push(vertex(screen, kk * (0.35 + 0.65 * facing as f32)));
                let _ = ring;
            }
        }
        for i in 0..n {
            let (i0, i1) = (1 + i, 1 + (i + 1) % n);
            let (o0, o1) = (i0 + n, i1 + n);
            mesh.indices
                .extend_from_slice(&[0, i0, i1, i0, o0, o1, i0, o1, i1]);
        }
        self.items.push((depth + 0.01, Shape::mesh(mesh)));
    }

    /// A pool of light where a beam hits the floor or a deck (D92): every edge ray of the
    /// cone meets the surface, so a steep beam makes a round spot and a low one a long one.
    pub(super) fn pool(&mut self, cam: &Cam, light: &Light, ground: f64, strength: f32) {
        let Light {
            from,
            dir,
            half,
            colour,
            ..
        } = *light;
        if dir[1] > -0.08 {
            return;
        }
        let side_a = norm(if dir[1].abs() > 0.9 {
            cross(dir, [1.0, 0.0, 0.0])
        } else {
            cross(dir, [0.0, 1.0, 0.0])
        });
        let side_b = cross(dir, side_a);
        let hit = |ray: V3| {
            let dist = (ground - from[1]) / ray[1];
            (dist > 0.0).then(|| add(from, mul(ray, dist.min(40.0))))
        };
        let Some(centre) = hit(dir) else { return };
        let Some((cs, cz)) = cam.project(add(centre, [0.0, 0.01, 0.0])) else {
            return;
        };
        let mut mesh = Mesh::default();
        mesh.vertices.push(Vertex {
            pos: cs,
            uv: egui::epaint::WHITE_UV,
            color: glow(colour, 0.65 * strength),
        });
        let n: u32 = 24;
        let tan = half.tan();
        for (ring, kk) in [(0.55, 0.5 * strength), (1.05, 0.0)] {
            for i in 0..n {
                let angle = f64::from(i) / f64::from(n) * std::f64::consts::TAU;
                let ray = norm(add(
                    dir,
                    mul(
                        add(mul(side_a, angle.cos()), mul(side_b, angle.sin())),
                        tan * ring,
                    ),
                ));
                let Some(point) = hit(ray).filter(|_| ray[1] < -0.02) else {
                    return;
                };
                let Some((screen, _)) = cam.project(add(point, [0.0, 0.01, 0.0])) else {
                    return;
                };
                mesh.vertices.push(Vertex {
                    pos: screen,
                    uv: egui::epaint::WHITE_UV,
                    color: glow(colour, kk),
                });
            }
        }
        for i in 0..n {
            let (i0, i1) = (1 + i, 1 + (i + 1) % n);
            let (o0, o1) = (i0 + n, i1 + n);
            mesh.indices
                .extend_from_slice(&[0, i0, i1, i0, o0, o1, i0, o1, i1]);
        }
        if ground < 0.01 {
            self.floor.push(Shape::mesh(mesh));
        } else {
            // On a deck: just in front of the surface it lies on.
            self.items.push((cz - 0.6, Shape::mesh(mesh)));
        }
    }

    /// The bright lens of a fixture that is on: a small round glow.
    pub(super) fn lens(&mut self, cam: &Cam, at: V3, colour: Color32, strength: f32) {
        let Some((screen, z)) = cam.project(at) else {
            return;
        };
        let radius = ((0.35 * cam.focal / z) as f32).clamp(4.0, 30.0);
        let mut mesh = Mesh::default();
        mesh.vertices.push(Vertex {
            pos: screen,
            uv: egui::epaint::WHITE_UV,
            color: glow(Color32::WHITE, 0.6 * strength).additive_mix(glow(colour, strength)),
        });
        let n: u32 = 16;
        for i in 0..n {
            let angle = f32::from(u16::try_from(i).unwrap_or(0)) / 16.0 * std::f32::consts::TAU;
            mesh.vertices.push(Vertex {
                pos: screen + Vec2::new(angle.cos(), angle.sin()) * radius,
                uv: egui::epaint::WHITE_UV,
                color: Color32::TRANSPARENT,
            });
            mesh.indices.extend_from_slice(&[0, 1 + i, 1 + (i + 1) % n]);
        }
        self.items.push((z - 0.3, Shape::mesh(mesh)));
    }
}

/// A solid colour made darker or lighter by `k`; stays opaque (`gamma_multiply` would make
/// it see-through too).
pub(super) fn shade(colour: Color32, factor: f32) -> Color32 {
    let scale = |x: u8| (f32::from(x) * factor).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgba_unmultiplied(
        scale(colour.r()),
        scale(colour.g()),
        scale(colour.b()),
        colour.a(),
    )
}

/// Light that adds up instead of covering (premultiplied colour with no alpha), at `k`.
pub(super) fn glow(colour: Color32, factor: f32) -> Color32 {
    let scale = |x: u8| (f32::from(x) * factor.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgba_premultiplied(scale(colour.r()), scale(colour.g()), scale(colour.b()), 0)
}

pub(super) trait Mix {
    fn additive_mix(self, other: Self) -> Self;
}

impl Mix for Color32 {
    fn additive_mix(self, other: Self) -> Self {
        Self::from_rgba_premultiplied(
            self.r().saturating_add(other.r()),
            self.g().saturating_add(other.g()),
            self.b().saturating_add(other.b()),
            0,
        )
    }
}

/// Which way a fixture points for pan/tilt: down from a truss, up from the floor.
pub(super) fn aim(out: &FixtureLook, up: bool) -> V3 {
    let (pan, tilt) = (out.pan.to_radians(), out.tilt.to_radians());
    let y = if up { tilt.cos() } else { -tilt.cos() };
    norm([tilt.sin() * pan.sin(), y, tilt.sin() * pan.cos()])
}

pub(super) fn piece_colour(kind: PieceKind) -> Color32 {
    match kind {
        PieceKind::Deck | PieceKind::Stairs | PieceKind::Pillar => {
            Color32::from_rgb(0x4a, 0x54, 0x5b)
        }
        PieceKind::Curtain => Color32::from_rgb(0x5a, 0x18, 0x28),
        PieceKind::Chairs | PieceKind::Table => Color32::from_rgb(0x3a, 0x40, 0x4a),
        PieceKind::Bar => Color32::from_rgb(0x3b, 0x2a, 0x20),
        PieceKind::Desk => Color32::from_rgb(0x1A, 0x22, 0x33),
        PieceKind::Truss => Color32::from_rgb(0x68, 0x72, 0x88),
        PieceKind::Wall => Color32::from_rgb(0x0E, 0x2A, 0x36),
        PieceKind::Speaker => Color32::from_rgb(0x15, 0x18, 0x1c),
        PieceKind::Person => Color32::from_rgb(0x8A, 0x94, 0xA8),
    }
}

#[cfg(test)]
#[path = "../../tests/stage/paint.rs"]
mod tests;
