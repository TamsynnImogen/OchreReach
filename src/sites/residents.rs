use super::*;
use crate::game::Fall;

#[derive(Debug)]
pub struct Resident {
    pub town: &'static Site,
    pub role: usize,
    pub pos: V,
    pub yaw: f32,
    pub phase: f32,
    pub stride: f32,
    pub fall: Fall,
    stop: usize,
    wait: f32,
}
// Paths run from each front room, through its door and around the central well.
const ROUTES: [[(i32, i32); 6]; 3] = [
    [(-7, 0), (-3, 0), (-3, 4), (-6, 4), (-3, 4), (-3, 0)],
    [(7, 0), (3, 0), (3, 4), (6, 4), (3, 4), (3, 0)],
    [(0, -7), (0, -3), (3, -3), (0, -3), (-3, -3), (0, -3)],
];
const NAMES: [&str; 15] = [
    "Nell", "Ivo", "Mara", "Tobin", "Jun", "Emil", "Ari", "Orla", "Paz", "Sable", "Remy", "Ada",
    "Luz", "Cal", "Tess",
];
impl Resident {
    pub fn name(&self) -> &'static str {
        NAMES[(self.town.biome as usize * 4 + self.role * 7) % NAMES.len()]
    }
    pub fn job(&self) -> &'static str {
        ["Grower", "Cook", "Mason"][self.role]
    }
    fn offer(&self) -> (usize, i32, usize, i32) {
        [
            (RADISH, 2, BARLEYSEED, 3),
            (BARLEY, 3, STEW, 1),
            (PLANKS, 4, BRICKS, 3),
        ][self.role]
    }
    pub fn terms(&self) -> String {
        let (a, n, b, m) = self.offer();
        format!("{} {} for {} {}", n, mat(a).name, m, mat(b).name)
    }
    pub fn outfit(&self) -> [usize; 14] {
        let k = self.town.biome as usize;
        let i = self.role;
        [
            (k + i) % 2,
            (k + 2 * i) % 6,
            (k + i) % 4,
            (k + 3 * i) % 6,
            [1, 0, 2][i],
            if self.town.cold() { 2 } else { [1, 3, 2][i] },
            [0, 1, 3][i],
            i,
            1,
            [2, 1, 3][i],
            0,
            0,
            0,
            0,
        ]
    }
    fn point(site: &Site, role: usize, stop: usize) -> V {
        let (x, z) = ROUTES[role][stop];
        (site.p + i3(x, 0, z)).as_vec3() + v3(0.5, 0., 0.5)
    }
    fn step(&mut self, world: &mut World, player: V, night: bool, dt: f32) {
        self.fall.tick(dt);
        self.stride = (self.stride - 6. * dt).max(0.);
        let feet = cell(self.pos + V::Y * 0.001);
        if self.pos.y > feet.y as f32 + 0.001 || !solid(world.at(feet - I::Y)) {
            self.fall.down =
                (self.fall.down + crate::game::GRAVITY * dt).min(crate::game::TERMINAL);
            let y = self.pos.y - self.fall.down * dt;
            for level in ((y.ceil() as i32)..=feet.y).rev() {
                let b = world.at(i3(feet.x, level - 1, feet.z));
                if solid(b) || water(b) || b == LAVA {
                    self.pos.y = level as f32;
                    self.fall.land();
                    return;
                }
            }
            self.pos.y = y;
            return;
        }
        self.fall.land();
        let d = player - self.pos;
        if d.length_squared() < 2.65 * 2.65 {
            self.yaw = d.x.atan2(-d.z);
            return;
        }
        self.wait -= dt;
        if self.wait > 0.
            || (night
                && self.stop == 0
                && self
                    .pos
                    .distance_squared(Self::point(self.town, self.role, 0))
                    < 0.01)
        {
            return;
        }
        let next = (self.stop + 1) % 6;
        let goal = Self::point(self.town, self.role, next);
        let delta = (goal - self.pos).with_y(0.);
        let dist = delta.length();
        if dist < 0.01 {
            self.stop = next;
            self.wait = if next == 3 {
                5.
            } else if next == 0 {
                2.
            } else {
                0.3
            };
            self.yaw = std::f32::consts::PI;
            return;
        }
        let dir = delta / dist;
        let walk = (1.32 * dt).min(dist);
        let pos = self.pos + dir * walk;
        let foot = cell(pos + dir * 0.29);
        if !solid(world.at(foot - I::Y))
            || [foot, foot + I::Y].into_iter().any(|p| {
                let b = world.at(p);
                solid(b) || water(b) || b == LAVA
            })
        {
            // A player edit closed the route. Turn around instead of walking through it.
            self.stop = if self.role == 2 {
                [5, 2, 1, 4, 3, 0][self.stop]
            } else {
                5 - self.stop
            };
            self.wait = 1.;
            return;
        }
        self.yaw = dir.x.atan2(-dir.z);
        self.stride = (self.stride + 14. * dt).min(1.);
        self.phase = (self.phase + walk * 5.8) % std::f32::consts::TAU;
        self.pos = pos;
    }
}
impl Game {
    pub(crate) fn tick_residents(&mut self, dt: f32) {
        self.residents
            .retain(|r| r.town.p.as_vec3().distance_squared(self.pos) < 60. * 60.);
        for s in SITES.iter().take_while(|s| s.kind == Village) {
            if s.p.as_vec3().distance_squared(self.pos) > 52. * 52.
                || self.residents.iter().any(|r| r.town.p == s.p)
            {
                continue;
            }
            for role in 0..3 {
                let start = if self.eco.clock >= 455. {
                    0
                } else {
                    [3, 2, 4][role]
                };
                let Some(stop) = (0..6).map(|i| (start + i) % 6).find(|&stop| {
                    let p = Resident::point(s, role, stop);
                    solid(self.world.at(cell(p) - I::Y))
                        && !self.blocked(p)
                        && !matches!(self.world.at(cell(p)), LAVA | WATER)
                }) else {
                    continue;
                };
                self.residents.push(Resident {
                    town: s,
                    role,
                    stop,
                    pos: Resident::point(s, role, stop),
                    yaw: std::f32::consts::PI,
                    phase: 0.,
                    stride: 0.,
                    fall: Fall::default(),
                    wait: 2. + role as f32 * 1.5,
                })
            }
        }
        for r in &mut self.residents {
            r.step(&mut self.world, self.pos, self.eco.clock >= 455., dt)
        }
    }
    pub fn resident_target(&mut self) -> Option<usize> {
        let mut near = 3.6;
        let mut result = None;
        let eye = self.eye();
        let ray = self.view();
        for i in 0..self.residents.len() {
            let p = self.residents[i].pos;
            for y in [0.4, 0.98, 1.47] {
                let t = (p + V::Y * y - eye).dot(ray);
                if t > 0.
                    && t < near
                    && (eye + t * ray - p - V::Y * y).length() < 0.42
                    && self.clear(eye, eye + t * ray)
                {
                    near = t;
                    result = Some(i)
                }
            }
        }
        result
    }
    pub fn trade(&mut self, i: usize) {
        let resident = &self.residents[i];
        let name = resident.name();
        let (pay, n, item, m) = resident.offer();
        if self.pack.creative {
            self.note(format!(
                "{name}   /   {}   /   Trade in Survival",
                resident.job()
            ));
        } else if self.quantity(pay) < n {
            self.note(format!("{name} needs {n} {}", mat(pay).name));
        } else {
            self.take(pay, n);
            self.give(item, m);
            self.sounds.push(2);
            self.note(format!("{name}   /   +{m} {}", mat(item).name));
        }
    }
}
