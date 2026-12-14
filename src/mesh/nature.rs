use super::*;
use crate::ecology::book;
use glam::Quat as Q;
impl Builder {
    pub(super) fn painted(&mut self, c: V, size: V, colour: u32, t: f32, rotation: Q) {
        let start = self.opaque.len();
        self.block(V::ZERO, size, 0, t);
        for v in &mut self.opaque[start..] {
            let pos = c + rotation * v3(v[0], v[1], v[2]);
            v[..3].copy_from_slice(&pos.to_array());
            // Pack RGB into the negative layer number, preserving local UVs.
            v[5] = -1. - colour as f32;
        }
    }
    pub(super) fn botany(&mut self, a: I, b: usize, t: f32) {
        let o = a.as_vec3() + v3(0.5, 0., 0.5);
        let mut part =
            |x, y, z, w, h, d, col| self.painted(o + v3(x, y, z), v3(w, h, d), col, t, Q::IDENTITY);
        let green = 0x467831;
        let lime = 0x85ae42;
        if wild(b) {
            let flower = &book().flowers[b - BLOOM];
            let c = flower.rgb;
            let h = match b - BLOOM {
                3 => 1.18,
                9 => 1.05,
                0 | 8 | 11 => 0.83,
                _ => 0.49,
            };
            if b == BLOOM + 10 {
                for (x, y) in [(0., 0.23), (-0.17, 0.42), (0.16, 0.53)] {
                    part(x, y, 0., 0.181, 0.4, 0.133, 0x68924f);
                    part(x, y + 0.22, 0., 0.083, 0.094, 0.101, c)
                }
                return;
            }
            part(0., h * 0.5, 0., 0.053, h, 0.059, green);
            for d in [-1., 1.] {
                part(
                    d * 0.107,
                    h * (0.44 + d * 0.105),
                    0.,
                    0.216,
                    0.06,
                    0.104,
                    lime,
                );
            }
            match b - BLOOM {
                0 | 8 | 11 => {
                    for j in 0..6 {
                        part(
                            (j % 2) as f32 * 0.073 - 0.036,
                            h - j as f32 * 0.059,
                            0.,
                            0.115,
                            0.089,
                            0.113,
                            c,
                        )
                    }
                }
                9 => {
                    part(0., h, 0., 0.107, 0.359, 0.109, c);
                    part(0.082, 0.32, 0.06, 0.039, 0.66, 0.101, lime);
                }
                _ => {
                    let r = if b == BLOOM + 3 { 0.152 } else { 0.092 };
                    for d in [-1., 1.] {
                        part(d * r, h, 0., r, r, 0.118, c);
                        if b == BLOOM + 3 {
                            part(0., h + d * r, 0., r, r, 0.105, c)
                        } else {
                            part(0., h, d * r, r, 0.081, r, c)
                        }
                    }
                    part(
                        0.,
                        h + 0.015,
                        0.,
                        r * 1.1,
                        r * 1.2,
                        0.157,
                        if b == BLOOM + 3 { 0x754227 } else { 0xffcc44 },
                    );
                }
            }
            return;
        }
        if b < CROP {
            let h = if b == SHOOT { 0.32 } else { 0.15 };
            for s in [-1., 1.] {
                part(s * 0.069, h * 0.5, 0., 0.058, h, 0.058, green);
                part(s * 0.107, h, 0., 0.156, 0.061, 0.092, lime)
            }
            return;
        }
        let i = (b - CROP) % 46;
        let c = &book().crops[i];
        let ripe = b >= MATURE;
        let fruit = if ripe { c.rgb } else { 0x75a143 };
        match c.group.as_str() {
            "Paddy" if c.name != "Rice" => {
                for s in [-1., 1.] {
                    part(s * 0.17, 0.077, s * 0.13, 0.395, 0.062, 0.317, green);
                    part(s * 0.17, 0.155, s * 0.13, 0.18, 0.138, 0.166, fruit);
                }
            }
            "Paddy" | "Grain" => {
                let h = if c.name == "Maize" {
                    1.46
                } else if ripe {
                    0.89
                } else {
                    0.58
                };
                for x in -1..=1 {
                    for z in [-1., 1.] {
                        let x = x as f32 * 0.26;
                        let y = h * (0.94 + z * 0.064 - x * 0.21);
                        part(x, y * 0.5, z * 0.195, 0.047, y, 0.052, green);
                        part(x + 0.062, y * 0.55, z * 0.195, 0.169, 0.068, 0.064, lime);
                        part(x, y, z * 0.195, 0.108, 0.235, 0.094, fruit);
                        part(x + 0.073, y + 0.078, z * 0.195, 0.104, 0.108, 0.086, fruit);
                    }
                }
            }
            "Orchard" => {
                part(0., 0.67, 0., 0.196, 1.34, 0.182, 0x704326);
                part(0., 1.22, 0., 0.94, 0.56, 0.92, green);
                part(0.035, 1.61, 0., 0.672, 0.32, 0.683, lime);
                for s in [-1., 1.] {
                    for z in [-1., 1.] {
                        part(
                            s * 0.33,
                            1.24 + s * z * 0.097,
                            z * 0.46,
                            0.165,
                            0.178,
                            0.135,
                            fruit,
                        );
                    }
                }
            }
            "Root" | "Leaf" | "Herb" => {
                for x in [-0.19, 0.19] {
                    for z in [-0.2, 0.2] {
                        part(x, 0.124, z, 0.224, 0.216, 0.211, fruit);
                        part(x, 0.266, z, 0.307, 0.085, 0.146, green);
                        part(x, 0.322, z, 0.114, 0.147, 0.283, lime);
                    }
                }
            }
            _ => {
                for s in [-1., 1.] {
                    if c.group == "Vine" || c.group == "Pulse" {
                        part(s * 0.319, 0.51, 0., 0.078, 1.02, 0.081, 0xac7847);
                        part(0., 0.814, 0., 0.77, 0.061, 0.063, 0x965733)
                    }
                    part(s * 0.164, 0.318, 0., 0.078, 0.636, 0.077, green);
                    part(s * 0.144, 0.45, 0.031, 0.433, 0.293, 0.536, green);
                    part(s * 0.16, 0.663, 0., 0.29, 0.21, 0.37, lime);
                    for z in [-1., 1.] {
                        let w = if matches!(c.name.as_str(), "Squash" | "Pumpkin" | "Melon") {
                            0.34
                        } else {
                            0.147
                        };
                        part(
                            s * 0.215,
                            if w > 0.2 { 0.168 } else { 0.52 + s * z * 0.096 },
                            z * 0.28,
                            w,
                            w,
                            w,
                            fruit,
                        )
                    }
                }
            }
        }
    }
    pub(super) fn wildlife(&mut self, g: &Game, time: f32) {
        for a in &g.eco.animals {
            if a.point().distance_squared(g.pos) < 48. * 48.
                && !(g.pose.first() && Some(a.id) == g.eco.riding)
            {
                self.animal(a, time)
            }
        }
        for bed in &g.eco.beds {
            if !bed.glass {
                continue;
            }
            let p = I::from_array(bed.pos).as_vec3() + v3(0.5, 1., 0.5);
            if p.distance_squared(g.pos) > 42. * 42. {
                continue;
            }
            for x in [-0.45, 0.45] {
                for z in [-0.45, 0.45] {
                    self.block(p + v3(x, 0.5, z), v3(0.035, 1., 0.035), PLANKS, 1.);
                }
                self.block(p + v3(x, 1., 0.), v3(0.042, 0.042, 0.96), EYE, 1.);
                self.block(p + v3(0., 1., x), v3(0.96, 0.042, 0.042), EYE, 1.);
            }
        }
    }
}
