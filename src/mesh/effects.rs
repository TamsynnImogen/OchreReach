use super::*;
impl Builder {
    pub(super) fn breaking(&mut self, g: &Game) {
        for c in &g.chips {
            let size = c.size * (c.life * 6.).min(1.);
            let rot =
                glam::Quat::from_rotation_x(c.tilt) * glam::Quat::from_rotation_y(c.tilt * 0.65);
            self.painted(c.pos, v3(size, size * 0.7, size * 0.84), c.rgb, c.tint, rot);
        }
        let h = g.mining;
        if g.progress <= 0. || !solid(h.id) {
            return;
        }
        let center = h.pos.as_vec3() + V::splat(0.5);
        // Grow deterministic, forked pixel fractures on the visible block faces.
        for (f, face) in SIDES.iter().enumerate() {
            let n = face.as_vec3();
            if (g.pose.camera - center).dot(n) < 0.5 {
                continue;
            }
            let right = TANGENT[f].as_vec3();
            let up = n.cross(right);
            let origin = center + n * 0.502;
            let mut mask = [[false; 32]; 32];
            let seed = h.pos.x + 7 * h.pos.y + 13 * h.pos.z + f as i32;
            for branch in 0..8 {
                let mut x = 15;
                let mut y = 15;
                let mut a =
                    branch as f32 * std::f32::consts::FRAC_PI_4 + rnd(seed, branch, 1) * 0.49;
                for j in 0..(2. + g.progress * 22. - branch as f32 * 0.77) as i32 {
                    if !(0..32).contains(&x) || !(0..32).contains(&y) {
                        break;
                    }
                    mask[y as usize][x as usize] = true;
                    if j == 4 || j == 9 {
                        let mut p = x;
                        let mut q = y;
                        for k in 0..(g.progress * 10.) as i32 - j / 2 {
                            let t = a
                                + if branch % 2 == 0 { 1.1 } else { -1.1 }
                                + rnd(seed, k, j) * 0.72
                                - 0.36;
                            p += t.cos().round() as i32;
                            q += t.sin().round() as i32;
                            if (0..32).contains(&p) && (0..32).contains(&q) {
                                mask[q as usize][p as usize] = true;
                            }
                        }
                    }
                    let dir = a + (rnd(seed + branch, j, 5) - 0.5) * 1.62;
                    x += dir.cos().round() as i32;
                    y += dir.sin().round() as i32;
                    a += (rnd(seed + branch, j, 3) - 0.5) * 0.49;
                }
            }
            for (y, row) in mask.iter().enumerate() {
                for (x, &dark) in row.iter().enumerate() {
                    if !dark {
                        continue;
                    }
                    for j in TRI {
                        let u = (x + (j == 1 || j == 2) as usize) as f32 / 32. - 0.5;
                        let v = (y + (j >= 2) as usize) as f32 / 32. - 0.5;
                        let p = origin + right * u + up * v;
                        self.opaque.push([
                            p.x,
                            p.y,
                            p.z,
                            u + 0.5,
                            v + 0.5,
                            -1. - 0x150f0d as f32,
                            0.75,
                            0.04,
                        ]);
                    }
                }
            }
        }
    }
}
