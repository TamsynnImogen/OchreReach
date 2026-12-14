use super::*;
pub struct Chip {
    pub pos: V,
    pub vel: V,
    pub tilt: f32,
    pub size: f32,
    pub life: f32,
    pub tint: f32,
    pub rgb: u32,
}
impl Game {
    pub(crate) fn scatter(&mut self, h: Hit, burst: bool) {
        let count = if burst { 24 } else { 4 };
        let center = h.pos.as_vec3() + V::splat(0.5);
        let n = h.normal.as_vec3();
        let seed = self.chips.len() as i32 + (self.progress * 87.) as i32;
        if self.chips.len() + count > 192 {
            self.chips.drain(..self.chips.len() + count - 192);
        }
        for i in 0..count {
            let roll = |j| rnd(h.pos.x + seed, h.pos.z + i as i32, h.pos.y + 27 * j);
            let spread = v3(roll(1), roll(2), roll(3)) - V::splat(0.5);
            let pos = if burst {
                center + spread * 0.91
            } else {
                center + n * 0.57 + (spread - n * spread.dot(n)) * 0.62
            };
            let vel =
                spread * if burst { 4.9 } else { 2.1 } + n * 1.26 + V::Y * (1. + 2.2 * roll(4));
            let id = if h.id == GRASS && roll(7) < 0.6 {
                LOAM
            } else {
                h.id
            };
            self.chips.push(Chip {
                pos,
                vel,
                tilt: roll(8) * 6.28,
                size: 0.042 + roll(5) * 0.085,
                life: 0.36 + roll(6) * 0.41,
                tint: 0.59 + roll(9) * 0.67,
                rgb: mat(id).rgb,
            });
        }
    }
    pub(crate) fn tick_chips(&mut self, dt: f32) {
        for c in &mut self.chips {
            c.life -= dt;
            c.vel.y -= 15. * dt;
            c.tilt += dt * c.vel.length() * 3.;
            for axis in [0, 2, 1] {
                let mut next = c.pos;
                next[axis] += dt * c.vel[axis];
                if solid(self.world.at(cell(next - V::Y * c.size * 0.35))) {
                    c.vel[axis] *= -0.3;
                    if axis == 1 {
                        c.vel.x *= 0.88;
                        c.vel.z *= 0.88;
                    }
                } else {
                    c.pos = next;
                }
            }
        }
        self.chips.retain(|c| c.life > 0.);
    }
}
