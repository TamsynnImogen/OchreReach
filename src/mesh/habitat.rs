use super::*;
use crate::forest::{Habit::*, TREES};
use glam::Quat as Q;
impl Builder {
    fn sprig(&mut self, p: V, span: V, tile: usize, light: f32, q: Q) {
        let start = self.opaque.len();
        self.block(V::ZERO, span, tile, light);
        for v in &mut self.opaque[start..] {
            let world = p + q * v3(v[0], v[1], v[2]);
            v[..3].copy_from_slice(&world.to_array());
        }
    }
    pub(super) fn leaf_cluster(&mut self, p: I, id: usize, t: f32, detail: bool, stem: bool) {
        let kind = match id {
            GOLD => Columnar,
            NEEDLES => Tiered,
            _ => TREES[id - LEAF].habit,
        };
        let n = |salt| rnd(p.x, p.z, p.y + salt);
        let mid = p.as_vec3() + v3(0.41 + n(0) * 0.18, 0.41 + n(1) * 0.18, 0.41 + n(2) * 0.18);
        let spin = n(5) * 6.28;
        let pine = matches!(kind, Tiered | Spire);
        let shade = 0.84 + 0.27 * n(9);
        let bulk = if pine {
            v3(1., 0.61, 0.85)
        } else {
            v3(0.93, 0.78, 0.85)
        };
        let yaw = Q::from_rotation_y(spin);
        // Join stacked sprays to the tier below, especially at narrow treetops.
        if stem {
            let width = if pine { 0.17 } else { 0.12 };
            self.block(
                p.as_vec3() + v3(0.5, 0., 0.5),
                v3(width, 0.92, width),
                id,
                t * shade * 0.7,
            );
        }
        if !detail {
            self.sprig(mid, bulk * 1.1, id, t * shade, yaw);
            return;
        }
        let core = if pine {
            v3(0.6, 0.80, 0.57)
        } else {
            bulk * 0.71
        };
        self.sprig(mid, core, id, t * shade * 0.88, yaw);
        // A central spray, with tilted, overlapping leaflets and deliberate gaps.
        for j in 0..5 {
            let a = spin + j as f32 * 2.4;
            let r = 0.29 + n(89 + j) * 0.17;
            let v = 0.16 - 0.36 * n(23 + j) + if j == 4 { 0.17 } else { 0. };
            let (size, angle) = match kind {
                Weeping => (v3(0.22, 0.56 + n(18 + j) * 0.42, 0.23), 0.16),
                Tiered | Spire => (v3(0.58, 0.16 + n(11 + j) * 0.15, 0.35), -0.32),
                Windblown => (v3(0.43, 0.35, 0.36), 0.24),
                Columnar => (v3(0.42, 0.16, 0.33), 0.43),
                _ => (v3(0.47, 0.18, 0.37), 0.21),
            };
            let q = Q::from_rotation_y(a);
            let center = mid + q * v3(r, v, 0.);
            let light = t * shade * (1. + v * 0.56 + n(46 + j) * 0.14);
            self.sprig(center, size, id, light, q * Q::from_rotation_z(angle));
            if j % 2 == 0 {
                let tilt = if kind == Weeping { -1.38 } else { angle };
                let shoot = q * Q::from_rotation_z(tilt);
                for side in [-1., 1.] {
                    let length = if pine { 0.34 } else { 0.255 };
                    self.sprig(
                        center + shoot * v3(0.205, 0.04 * side, 0.138 * side),
                        v3(length, 0.068, if pine { 0.112 } else { 0.17 }),
                        id,
                        light * (1.035 + side * 0.09),
                        shoot * Q::from_rotation_y(-0.63 * side) * Q::from_rotation_z(0.18 * side),
                    );
                }
            }
        }
    }
    pub(super) fn cave_detail(&mut self, p: I, id: usize, t: f32) {
        let pos = p.as_vec3() + v3(0.5, 0., 0.5);
        let n = |k| rnd(p.x, p.z, p.y + k);
        match id {
            SPIRE | PENDANT => {
                let h = 0.47 + 0.52 * n(55);
                for j in 0..4 {
                    let y = h * (j as f32 + 0.5) * 0.25;
                    let r = (4 - j) as f32 * 0.126;
                    self.block(
                        pos + V::Y * if id == SPIRE { y } else { 1. - y },
                        v3(r, h * 0.25, r),
                        id,
                        t * 0.51,
                    )
                }
            }
            CRYSTAL => {
                for i in 0..5 {
                    let q = Q::from_rotation_y(i as f32 * 2.4)
                        * Q::from_rotation_z(if i == 0 { 0. } else { 0.24 + 0.57 * n(i) });
                    let h = if i == 0 { 0.8 } else { 0.36 + n(i + 87) * 0.39 };
                    let a = pos + q * V::X * if i == 0 { 0. } else { -0.139 };
                    self.sprig(a + q * V::Y * (h * 0.45), v3(0.17, h, 0.17), CRYSTAL, t, q);
                    self.painted(a + q * V::Y * h, v3(0.105, 0.128, 0.105), 0xd4fbff, t, q);
                }
            }
            FERN => {
                for i in 0..6 {
                    let q =
                        Q::from_rotation_y(2.4 * i as f32) * Q::from_rotation_z(0.43 + n(i) * 0.78);
                    self.painted(
                        pos + q * V::Y * 0.27,
                        v3(0.036, 0.56, 0.035),
                        0x498b53,
                        t * 0.62,
                        q,
                    );
                    for j in 1..=3 {
                        self.painted(
                            pos + q * V::Y * (0.15 * j as f32),
                            v3(0.063, 0.091, 0.34 - 0.057 * j as f32),
                            0x79bd58,
                            t * 0.58,
                            q,
                        );
                    }
                }
            }
            _ => {
                for i in 0..3 {
                    let a = pos + v3(n(i) - 0.5, 0., n(i + 75) - 0.5) * 0.69;
                    let h = 0.16 + 0.28 * n(i + 432);
                    self.stem(a, h, 0.056, WOODEND, t * 0.44);
                    self.block(a + V::Y * h, v3(0.258, 0.093, 0.258), FUNGUS, t * 0.84);
                    self.block(
                        a + V::Y * (h + 0.066),
                        v3(0.162, 0.065, 0.162),
                        FUNGUS,
                        t * 0.92,
                    );
                }
            }
        }
    }
}
