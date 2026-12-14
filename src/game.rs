use crate::{content::*, ids::*, world::*};

#[derive(Clone, Copy, Default)]
pub struct Hit {
    pub pos: I,
    pub normal: I,
    pub id: usize,
}
#[derive(Default, Clone, Copy)]
pub struct Input {
    pub forward: f32,
    pub strafe: f32,
    pub jump: bool,
    pub climb: bool,
    pub sprint: bool,
    pub descend: bool,
    pub guard: bool,
}
#[derive(Clone, Copy)]
pub struct Plot {
    pub seed: usize,
    pub age: f32,
    pub wet: bool,
    pub strain: crate::garden::Strain,
    pub factor: f32,
}
impl Plot {
    pub fn duration(self) -> f32 {
        if self.seed >= CROP {
            crate::ecology::book().crops[self.seed - CROP].seconds as f32
        } else if self.seed == RADISHSEED {
            60.
        } else {
            90.
        }
    }
    pub fn stage(self) -> usize {
        if self.seed >= CROP {
            return match (self.age * 3. / self.duration()) as usize {
                0 => SEEDLING,
                1 => SHOOT,
                2 => self.seed,
                _ => MATURE + self.seed - CROP,
            };
        }
        (if self.seed == RADISHSEED {
            SPROUT
        } else {
            EAR0
        }) + ((self.age * 3. / self.duration()) as usize).min(3)
    }
}
mod debris;
mod motion;
pub use motion::{Fall, GRAVITY, TERMINAL};
pub struct Game {
    pub residents: Vec<crate::sites::Resident>,
    pub chips: Vec<debris::Chip>,
    pub world: World,
    pub eco: crate::ecology::Ecology,
    pub third: bool,
    pub shop: crate::workshop::Workshop,
    pub irrigation_time: f32,
    pub outfit: crate::avatar::Outfit,
    pub pose: crate::avatar::Pose,
    pub pos: V,
    pub vel: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub grounded: bool,
    pub auto_step: bool,
    pub enhanced_lighting: bool,
    pub flying: bool,
    pub bag: [i32; FIELD],
    pub pack: crate::inventory::Pack,
    pub bar: [usize; 8],
    pub slot: usize,
    pub durability: [i32; FIELD],
    pub plots: Grid<Plot>,
    pub kit: crate::equipment::Equipment,
    pub health: f32,
    pub hunger: f32,
    pub saturation: f32,
    heal: f32,
    starve: f32,

    protection: f32,
    pub cooldown: f32,
    pub hurt: f32,
    pub progress: f32,
    pub guarding: bool,

    pub(crate) mining: Hit,
    last_tool: usize,
    pub samples: u32,
    pub message: String,
    pub ttl: f32,
    step: f32,
    pub sounds: Vec<u8>,
}
fn low(p: V) -> I {
    cell(p + v3(-0.295, 0.001, -0.295))
}
fn high(p: V) -> I {
    cell(p + v3(0.295, 1.79, 0.295))
}
fn start(x: i32, z: i32) -> V {
    v3(
        17.5 + x as f32,
        terrain(17 + x, 2 + z).h as f32 + 1.002,
        2.5 + z as f32,
    )
}
impl Default for Game {
    fn default() -> Self {
        let mut bag = [0; FIELD];
        for (b, n) in [
            (PLANKS, 16),
            (BRICKS, 8),
            (PINE, 6),
            (GRASS, 8),
            (SAND, 4),
            (WOODPICK, 1),
            (AXE, 1),
            (SPADE, 1),
            (HOE, 1),
            (RADISHSEED, 6),
            (BARLEYSEED, 6),
            (RADISH, 4),
        ] {
            bag[b] = n;
        }
        let mut g = Self {
            residents: vec![],
            pack: Default::default(),
            world: World::default(),
            eco: Default::default(),
            third: false,
            shop: Default::default(),
            irrigation_time: 0.,
            outfit: Default::default(),
            pose: Default::default(),
            pos: start(0, 0),
            vel: 0.,
            yaw: -0.911,
            pitch: -0.16,
            grounded: false,
            auto_step: false,
            enhanced_lighting: true,
            flying: false,
            slot: 0,
            bag,
            bar: [
                WOODPICK, SPADE, AXE, HOE, RADISHSEED, BARLEYSEED, RADISH, PLANKS,
            ],
            durability: std::array::from_fn(|i| mat(i).uses),
            plots: Grid::new(),
            kit: Default::default(),
            health: 20.,
            hunger: 18.,
            saturation: 6.,
            heal: 0.,
            starve: 0.,

            protection: 0.,
            cooldown: 0.,
            hurt: 0.,
            progress: 0.,
            guarding: false,

            mining: Hit::default(),
            chips: vec![],
            last_tool: AIR,
            samples: 0,
            message: String::new(),
            ttl: 0.,
            step: 0.,
            sounds: vec![],
        };
        g.rebuild_slots();
        g
    }
}
impl Game {
    pub fn eye(&self) -> V {
        self.pos + V::Y * 1.61
    }
    pub fn feet(&self) -> I {
        cell(self.pos + V::Y * 0.002)
    }
    pub fn view(&self) -> V {
        v3(
            self.yaw.sin() * self.pitch.cos(),
            self.pitch.sin(),
            -self.yaw.cos() * self.pitch.cos(),
        )
    }
    pub fn look(&mut self, x: f32, y: f32) {
        self.yaw = (self.yaw + x) % std::f32::consts::TAU;
        self.pitch = (self.pitch - y).clamp(-1.56, 1.56);
    }
    pub fn found(&self, b: usize) -> bool {
        self.samples & (1 << (b - KAIBAB)) != 0
    }
    pub fn score(&self) -> u32 {
        self.samples.count_ones()
    }
    pub fn note(&mut self, text: impl Into<String>) {
        self.message = text.into();
        self.ttl = 2.5;
    }
    pub fn blocked(&mut self, p: V) -> bool {
        let (a, b) = (low(p), high(p));
        for x in a.x..=b.x {
            for y in a.y..=b.y {
                for z in a.z..=b.z {
                    if solid(self.world.at(i3(x, y, z))) {
                        return true;
                    }
                }
            }
        }
        false
    }
    pub fn home(&mut self) {
        self.pos = start(0, 0);
        'search: for r in 0..=8i32 {
            for x in -r..=r {
                for z in -r..=r {
                    if x.abs().max(z.abs()) != r {
                        continue;
                    }
                    let p = start(x, z);
                    if !self.blocked(p) && self.blocked(p - V::Y * 0.05) {
                        self.pos = p;
                        break 'search;
                    }
                }
            }
        }
        while self.blocked(self.pos) {
            self.pos.y += 1.;
        }
        self.vel = 0.;
        self.pose.fall = Fall::default();
        self.progress = 0.;
        self.grounded = false;
        self.yaw = -0.911;
        self.pitch = -0.16;
        self.note("Back at the overlook");
    }
    pub fn toggle_shader(&mut self) {
        self.enhanced_lighting = !self.enhanced_lighting;
        self.note(if self.enhanced_lighting {
            "Canyon shader enabled"
        } else {
            "Classic lighting enabled"
        });
    }
    pub fn toggle_step(&mut self) {
        self.auto_step = !self.auto_step;
        self.note(if self.auto_step {
            "Auto-step enabled"
        } else {
            "Auto-step off   /   Jump to climb ledges"
        });
    }
    pub fn logs(&self) -> impl Iterator<Item = usize> + '_ {
        [PINE, BIRCH]
            .into_iter()
            .chain(LOG..LEAF)
            .filter(|&id| self.quantity(id) > 0)
    }
    fn slide(&mut self, d: V) {
        if d.length_squared() < 1e-13 {
            return;
        }
        if !self.blocked(self.pos + d) {
            self.pos += d;
            return;
        }
        if self.auto_step && d.y == 0. && self.grounded && !self.flying {
            let up = self.pos + V::Y * 1.008;
            if !self.blocked(up) && !self.blocked(up + d) {
                self.pos = up + d;
                return;
            }
        }
        let (mut l, mut h) = (0., 1.);
        for _ in 0..10 {
            let f = (l + h) * 0.5;
            if self.blocked(self.pos + d * f) {
                h = f
            } else {
                l = f
            }
        }
        self.pos += d * l;
        if d.y != 0. {
            self.grounded = d.y < 0.;
            self.vel = 0.;
        }
    }
    pub fn tick(&mut self, input: Input, dt: f32) {
        self.ttl -= dt;
        self.world.flow(dt);
        self.tick_chips(dt);
        let swimming = self.world.submerged(self.pos + V::Y * 0.67);
        let (s, c) = self.yaw.sin_cos();
        let mut walk = v3(s, 0., -c) * input.forward + v3(c, 0., s) * input.strafe;
        self.guarding = input.guard && self.hunger > 0.;
        self.pose.tick(dt, self.held(), self.guarding);
        let sprint = input.sprint && (self.pack.creative || self.hunger > 4.) && !self.guarding;
        let speed = (if self.eco.riding.is_some() {
            11.
        } else if self.guarding {
            2.5
        } else if sprint {
            8.6
        } else {
            5.1
        }) * (if swimming { 0.56 } else { 1. })
            * (if self.flying { 2. } else { 1. });
        walk *= speed / walk.length().max(1.);
        self.vel = if self.flying {
            (input.jump as i32 - input.descend as i32) as f32 * speed
        } else if swimming {
            if input.jump {
                5.
            } else if input.descend {
                -4.
            } else {
                -1.6
            }
        } else if input.climb
            && [V::X, -V::X, V::Z, -V::Z]
                .iter()
                .any(|d| self.blocked(self.pos + *d * 0.35))
        {
            5.2
        } else if input.jump && self.grounded {
            8.6
        } else {
            (self.vel - GRAVITY * dt).max(-TERMINAL)
        };
        let moving = walk.length_squared() > 0.;
        self.pose.phase += walk.length().min(9.) * dt * 1.97;
        self.pose.stride += (walk.length().min(5.) * 0.2 - self.pose.stride) * (dt * 13.).min(1.);
        if moving && self.grounded && !self.flying {
            self.step += speed * dt;
            if self.step > 2.4 {
                self.sounds.push(0);
                self.step = 0.;
            }
        }
        self.slide(V::X * walk.x * dt);
        self.slide(V::Z * walk.z * dt);
        self.grounded = false;
        self.slide(V::Y * self.vel * dt);
        self.pose.fall.tick(dt);
        if self.flying || swimming || self.vel > 0. {
            self.pose.fall = Fall::default();
        } else if self.grounded {
            self.pose.fall.land();
        } else {
            self.pose.fall.down = -self.vel;
        }
        let cost = 0.012
            + if !moving {
                0.
            } else if sprint {
                0.103
            } else {
                0.026
            }
            + if input.climb || swimming { 0.037 } else { 0. };
        self.survive(dt, cost);
        self.ecology_tick(dt);
        self.tick_residents(dt);
        self.irrigation(dt);
        self.grow(dt);
        self.production(dt);
        self.defensive_animals(dt);
    }
    pub fn aim(&mut self) -> Hit {
        let (e, d) = (self.eye(), self.view());
        let mut p = cell(e);
        let mut next = V::splat(f32::INFINITY);
        for i in 0..3 {
            if d[i] != 0. {
                next[i] = (p[i] as f32 + if d[i] > 0. { 1. } else { 0. } - e[i]) / d[i];
            }
        }
        while next.min_element() < 6.5 {
            let i = if next.x <= next.y && next.x <= next.z {
                0
            } else if next.y <= next.z {
                1
            } else {
                2
            };
            let mut normal = I::ZERO;
            normal[i] = if d[i] < 0. { 1 } else { -1 };
            p -= normal;
            next[i] += 1. / d[i].abs();
            let id = self.world.at(p);
            if (self.pack.creative && self.held() == WATER && id == WATER)
                || solid(id)
                || crop(id)
                || wild(id)
                || cave_plant(id)
                || matches!(id, STAKES | LAVA)
            {
                return Hit { pos: p, normal, id };
            }
        }
        Hit::default()
    }
    pub fn held(&self) -> usize {
        self.hotbar()[self.slot]
    }
    pub(crate) fn wear(&mut self, b: usize) {
        if self.pack.creative || mat(b).uses == 0 {
            return;
        }
        if self.remaining(b) > 1 {
            if implement(b) {
                self.kit.uses[b - IRON_PICK] -= 1;
            } else {
                self.durability[b] -= 1;
            }
        } else {
            if !implement(b) {
                self.durability[b] = 0;
            }
            self.take(b, 1);
            if b == STONEPICK {
                self.shop.head = 0;
                self.shop.bound = false;
            }
            self.note(format!("{} broke. Craft a replacement.", mat(b).name))
        }
    }
    pub fn craft(&mut self, i: usize) {
        let r = &data().recipes[i];
        let b = r.item;
        let rocks: i32 = self.bag[KAIBAB..=VISHNU].iter().sum();
        if mat(b).uses > 0 && self.bag[b] > 0 {
            self.select(b);
            self.note("Already in pack. Equipped.");
            return;
        }
        if self.bag[PLANKS] < r.boards
            || rocks < r.rocks
            || self.bag[SHARD] < r.shards
            || (b == PLANKS && self.logs().next().is_none())
            || (b == STEW && (self.bag[RADISH] == 0 || self.bag[BARLEY] == 0))
        {
            self.note(format!("Requires {}", r.cost));
            return;
        }
        if b == STEW {
            self.take(RADISH, 1);
            self.take(BARLEY, 1)
        }
        if b == PLANKS {
            let wood = self.logs().next().unwrap();
            self.take(wood, 1)
        }
        self.take(PLANKS, r.boards);
        self.take(SHARD, r.shards);
        for _ in 0..r.rocks {
            let k = (KAIBAB..=VISHNU)
                .rev()
                .max_by_key(|&k| self.bag[k])
                .unwrap();
            self.take(k, 1);
        }
        self.give(b, r.amount);
        self.durability[b] = mat(b).uses;
        self.select(b);
        self.sounds.push(2);
        self.note(format!("Made {}", mat(b).name));
    }
    fn spend(&mut self, cost: f32) {
        if self.pack.creative {
            return;
        }
        let n = self.saturation.min(cost);
        self.saturation -= n;
        self.hunger = (self.hunger - (cost - n)).max(0.);
    }
    pub fn survive(&mut self, dt: f32, cost: f32) {
        self.spend(cost * dt * if self.shop.comfort > 0. { 0.55 } else { 1. });
        self.shop.comfort = (self.shop.comfort - dt).max(0.);
        self.shop.energy = (self.shop.energy - dt).max(0.);
        if self.world.at(self.feet()) == LAVA {
            self.damage(3.)
        }
        for t in [&mut self.protection, &mut self.hurt, &mut self.cooldown] {
            *t = (*t - dt).max(0.);
        }
        if self.pack.creative {
            return;
        }
        if self.health < 20. && self.hunger >= 14. {
            self.heal += dt;
            if self.heal >= 4. {
                self.heal = 0.;
                self.health = (self.health + 1.).min(20.);
                self.spend(0.65)
            }
        } else {
            self.heal = 0.
        }
        if self.hunger <= 0. {
            self.starve += dt;
            if self.starve >= 5. {
                self.starve = 0.;
                self.damage(1.)
            }
        } else {
            self.starve = 0.
        }
    }
    pub fn damage(&mut self, n: f32) {
        if self.pack.creative || self.protection > 0. {
            return;
        }
        self.health -= n;
        self.hurt = 0.36;
        self.protection = 0.85;
        self.sounds.push(4);
        if self.health <= 0. {
            self.home();
            self.health = 20.;
            self.hunger = 12.;
            self.saturation = 2.;
            self.protection = 6.;
            self.flying = false;
            self.note("Recovered at the overlook. Pack retained.")
        }
    }
    pub fn grow(&mut self, dt: f32) {
        for (&p, t) in &mut self.plots {
            let old = t.stage();
            t.age = (t.age + dt * t.rate()).min(t.duration());
            if t.stage() != old {
                self.world.set(p, t.stage())
            }
        }
    }
    pub(crate) fn harvest(&mut self, p: I, uproot: bool) {
        let Some(&t) = self.plots.get(&p) else { return };
        let ripe = t.age >= t.duration();
        if !ripe && !uproot {
            self.note("Still growing");
            return;
        }
        if t.seed >= CROP {
            self.reap(p, t, ripe, uproot);
            return;
        }
        if ripe {
            self.exhaust(p - I::Y, t.seed);
        }
        self.give(t.seed, if ripe { 2 } else { 1 });
        if ripe {
            let b = if t.seed == RADISHSEED { RADISH } else { BARLEY };
            let n = 3 + t.strain.yield_bonus as i32 + (t.strain.size as i32 + 1) / 2;
            if t.strain.flavour > 0 {
                self.eco.add("Seasoning", t.strain.flavour as i32);
            }
            self.give(b, n);
            if t.strain.mixed {
                self.give(if b == RADISH { BARLEY } else { RADISH }, 2);
            }
            let saved = &mut self.shop.lines[t.seed - RADISHSEED];
            if t.strain != Default::default() {
                saved.growth = saved.growth.max(t.strain.growth);
                saved.yield_bonus = saved.yield_bonus.max(t.strain.yield_bonus);
                saved.drought = saved.drought.max(t.strain.drought);
                saved.mixed |= t.strain.mixed;
                saved.frost = saved.frost.max(t.strain.frost);
                saved.resistance = saved.resistance.max(t.strain.resistance);
                saved.efficiency = saved.efficiency.max(t.strain.efficiency);
                saved.size = saved.size.max(t.strain.size);
                saved.flavour = saved.flavour.max(t.strain.flavour);
                self.shop.use_bank = true;
            }
            self.note(format!(
                "{}   +{n} produce   +2 seeds   {}",
                mat(b).name,
                if t.strain.mixed { "+2 mixed" } else { "" }
            ))
        } else {
            self.note("Seed recovered")
        }
        self.plots.remove(&p);
        self.world.set(p, AIR);
        self.sounds.push(2);
    }
    pub fn interact(&mut self, h: Hit) {
        if let Some(i) = self.resident_target() {
            self.trade(i);
            return;
        }
        if self.shear() {
            return;
        }
        self.pose.use_time = 1.;
        if egg(self.held()) {
            let k = self.held() - EGG;
            match self.spawn_at(k, h) {
                Ok(_) => {
                    self.sounds.push(2);
                    self.note(format!(
                        "Spawned {}",
                        crate::ecology::book().animals[k].name
                    ));
                }
                Err(msg) => self.note(msg),
            }
            return;
        }
        if (SOIL..SPIRE).contains(&self.held()) || (self.pack.creative && self.held() == WATER) {
            let id = self.held();
            if basin(h.id) && id == WATER {
                let result = self.flood(h.pos);
                self.note(result.unwrap_or_else(|e| e));
            } else {
                let result = self.place_sample(id);
                self.note(result.unwrap_or_else(|e| e));
            }
            return;
        }
        if wild(h.id) {
            self.world.set(h.pos, AIR);
            self.gather(h.id);
            return;
        }
        if matches!(self.held(), HOE | BRONZE_HOE) && (h.id == FIELD || basin(h.id)) {
            self.sow(h.pos, self.eco.selected);
            return;
        }
        let b = self.held();
        if crop(h.id) {
            self.harvest(h.pos, false);
            return;
        }
        let (food, sat) = match b {
            RADISH => (4., 2.),
            BARLEY => (3., 1.),
            STEW => (9., 10.),
            _ => (0., 0.),
        };
        if food > 0. {
            if self.hunger >= 19.99 && self.saturation >= 19.99 {
                self.note("Already full");
                return;
            }
            if !self.pack.creative {
                self.take(b, 1);
            }
            self.sounds.push(2);
            self.hunger = (self.hunger + food).min(20.);
            self.saturation = (self.saturation + sat).min(self.hunger);
            self.note(format!("Ate {}", mat(b).name));
            return;
        }
        if !solid(h.id) {
            return;
        }
        let above = h.pos + I::Y;
        let top = self.world.at(above);
        if matches!(b, HOE | BRONZE_HOE | RADISHSEED | BARLEYSEED) {
            if crop(top) {
                self.harvest(above, false);
                return;
            }
            if solid(top) || matches!(top, STAKES | LAVA) || water(top) {
                self.note("Clear the space above the soil");
                return;
            }
            if matches!(b, HOE | BRONZE_HOE) {
                if !earth(h.id) {
                    self.note("Till meadow or earth");
                    return;
                }
                if plant(top) {
                    self.world.set(above, AIR)
                }
                self.prepare(h.pos, h.id);
                self.world.set(h.pos, FIELD);
                self.wear(b);
                self.sounds.push(2);
                return;
            }
            if h.id != FIELD {
                self.note("Use the hoe to till soil first");
                return;
            }
            self.prepare(h.pos, LOAM);
            let wet = self.world.irrigated(h.pos);
            let plot = Plot {
                factor: 1.,
                seed: b,
                age: 0.,
                wet,
                strain: if self.shop.use_bank {
                    self.shop.lines[b - RADISHSEED]
                } else {
                    Default::default()
                },
            };
            self.plots.insert(above, plot);
            self.world.set(above, plot.stage());
            if !self.pack.creative {
                self.take(b, 1);
            }
            self.note(if wet {
                "Irrigated crop   /   Double growth"
            } else {
                "Planted   /   Rain-fed"
            });
            self.sounds.push(2);
            return;
        }
        if !solid(b) || (!self.pack.creative && self.bag[b] == 0) {
            self.note("Equip a block in your pack");
            return;
        }
        let p = h.pos + h.normal;
        let old = self.world.at(p);
        if (p.cmpge(low(self.pos)).all() && p.cmple(high(self.pos)).all())
            || solid(old)
            || crop(old)
            || matches!(old, STAKES | LAVA)
        {
            return;
        }
        self.world.set(p, b);
        if !self.pack.creative {
            self.take(b, 1);
        }
        self.sounds.push(2);
    }
    fn remove_mined(&mut self, h: Hit) {
        self.world.set(h.pos, AIR);
        if solid(h.id) {
            if matches!(self.world.at(h.pos + I::Y), SPIRE | CRYSTAL | FERN | FUNGUS) {
                self.world.set(h.pos + I::Y, AIR)
            }
            if self.world.at(h.pos - I::Y) == PENDANT {
                self.world.set(h.pos - I::Y, AIR)
            }
        }
    }
    pub fn dig(&mut self, h: Hit, dt: f32) {
        let (b, tool) = (h.id, self.held());
        if self.pack.creative
            && (solid(b)
                || crop(b)
                || wild(b)
                || cave_plant(b)
                || matches!(b, STAKES | LAVA | WATER))
            && self.world.at(h.pos) == b
        {
            self.progress = 0.;
            self.cooldown = 0.14;
            self.scatter(h, true);
            self.remove_mined(h);
            let top = h.pos + I::Y;
            if crop(b) {
                self.plots.remove(&h.pos);
            }
            if b == FIELD || basin(b) {
                self.eco.beds.retain(|bed| bed.pos != h.pos.to_array());
            }
            if matches!(b, HEARTH | FOUNDRY) {
                self.shop.sites[b - HEARTH] = None;
            }
            let above = self.world.at(top);
            if solid(b) && (crop(above) || plant(above) || above == STAKES) {
                self.plots.remove(&top);
                self.world.set(top, AIR);
            }
            self.sounds.push(1);
            return;
        }
        if !solid(b) && !crop(b) && b != STAKES && !wild(b) && !cave_plant(b) {
            self.progress = 0.;
            return;
        }
        if h.pos != self.mining.pos || h.id != self.mining.id || tool != self.last_tool {
            self.progress = 0.
        }
        self.mining = h;
        self.last_tool = tool;
        let duration = self.mining_time(b, tool);
        if duration == 0. || self.world.at(h.pos) != b {
            self.progress = 0.;
            return;
        }
        let prev = self.progress;
        self.progress += dt / duration;
        if self.progress < 1. {
            if prev == 0. || (prev * 8.) as i32 != (self.progress * 8.) as i32 {
                self.scatter(h, false);
            }
            if (prev * 4.) as i32 != (self.progress * 4.) as i32 {
                self.sounds.push(0)
            }
            return;
        }
        self.progress = 0.;
        self.scatter(h, true);
        if crop(b) {
            self.harvest(h.pos, true);
            return;
        }
        let above = h.pos + I::Y;
        let top = self.world.at(above);
        if crop(top) {
            self.harvest(above, true)
        }
        if plant(top) {
            if wild(top) {
                self.gather(top)
            }
            self.world.set(above, AIR)
        }
        self.remove_mined(h);
        if top == STAKES {
            self.world.set(above, AIR);
            self.give(PLANKS, 2);
        }
        match b {
            HEARTH | FOUNDRY => {
                self.shop.sites[b - HEARTH] = None;
                self.note("Station packed. Place it again in the workshop.");
                return;
            }
            STAKES => {
                self.give(PLANKS, 2);
                return;
            }
            SPIRE | PENDANT => self.gather(ORE + 19),
            CRYSTAL => self.gather(ORE + 16),
            FERN | FUNGUS => self.eco.add("Compost", 1),
            FIELD | BASIN | PADDY => self.remove_bed(h.pos),
            LOG..SPIRE | SOIL..BLOOM | BLOOM..SEEDLING => self.gather(b),
            _ => self.give(b, 1),
        }
        if b == GRASS && plant(top) && !wild(top) {
            self.give(if top == TUFT { BARLEYSEED } else { RADISHSEED }, 1)
        }
        self.spend(0.035 * mat(b).hardness);
        if mat(b).best == mat(tool).tool || (tool == SHEARS && canopy(b)) {
            self.wear(tool)
        }
        if rock(b) && !self.found(b) {
            self.samples |= 1 << (b - KAIBAB);
            self.note(if self.score() == 10 {
                "Survey complete! Flight unlocked".into()
            } else {
                format!("{}   /   {} million years", mat(b).name, mat(b).age)
            });
            self.sounds.push(3);
        } else {
            self.sounds.push(1)
        }
    }
    pub(crate) fn clear(&mut self, a: V, b: V) -> bool {
        let d = b - a;
        let n = (d.length() * 8.).ceil().max(1.) as i32;
        (1..=n).all(|i| !solid(self.world.at(cell(a + d * (i as f32 / n as f32)))))
    }
    // A single-use action consumes the press until release, even if the animal walks away.
    pub fn primary(&mut self, dt: f32) -> bool {
        if self.guarding {
            self.progress = 0.;
            return false;
        }
        if self.resident_target().is_some() {
            self.progress = 0.;
            self.note("Use right click or LT to talk");
            return true;
        }
        if self.shear() {
            return true;
        }
        if self.pose.swing <= 0. && self.cooldown <= 0. {
            self.pose.swing = 1.
        }
        if let Some(index) = self.target() {
            self.progress = 0.;
            if self.cooldown <= 0. {
                self.strike_animal(index);
            }
        } else if self.cooldown <= 0. {
            let h = self.aim();
            self.dig(h, dt)
        }
        false
    }
}
mod wildlife;
