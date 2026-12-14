use super::*;
use crate::workshop::Outcome;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Animal {
    #[serde(default = "full_health")]
    pub health: f32,
    #[serde(skip)]
    pub stride: f32,
    #[serde(skip)]
    pub alert: f32,
    #[serde(skip)]
    pub response: f32,
    #[serde(skip)]
    pub flash: f32,
    pub id: u32,
    pub kind: usize,
    pub pos: [f32; 3],
    #[serde(default)]
    pub fall: Fall,
    pub angle: f32,
    pub step: f32,
    pub age: f32,
    pub female: bool,
    pub trust: u8,
    pub hunger: f32,
    pub thirst: f32,
    pub coat: f32,
    pub product: f32,
    #[serde(default)]
    pub regrow: f32,
    pub gestation: f32,
    pub following: bool,
    pub sleeping: bool,
}
fn full_health() -> f32 {
    1.
}
impl Animal {
    pub(crate) fn fleece_wait(&self) -> Option<String> {
        if self.age < 300. {
            Some(format!(
                "Lamb   /   Adult in {} s",
                (300. - self.age).ceil()
            ))
        } else if self.regrow > 0. {
            Some(format!("Wool regrowing   /   {} s", self.regrow.ceil()))
        } else {
            None
        }
    }
    pub fn max_hp(&self) -> i32 {
        (self.spec().height * 13.).round().clamp(3., 32.) as i32
    }
    pub fn hp(&self) -> i32 {
        (self.health * self.max_hp() as f32).ceil() as i32
    }
    pub fn new(id: u32, kind: usize, p: V) -> Self {
        let r = rnd(id as i32, kind as i32, 71);
        Self {
            id,
            health: 1.,
            stride: 0.,
            alert: 0.,
            response: 0.,
            flash: 0.,
            kind,
            pos: p.to_array(),
            fall: Fall::default(),
            angle: r * 6.28,
            step: 0.,
            age: 380. + r * 200.,
            female: id % 2 == 0,
            trust: 0,
            hunger: 76.,
            thirst: 87.,
            coat: 0.84 + r * 0.31,
            product: 0.,
            regrow: 0.,
            gestation: 0.,
            following: false,
            sleeping: false,
        }
    }
    pub fn valid(&self) -> bool {
        self.kind < book().animals.len()
            && (0.0..=1.0).contains(&self.health)
            && self.fall.valid()
            && self.point().length() < 5000200.
            && self.trust <= 5
            && (0.5..=1.5).contains(&self.coat)
            && self.age >= 0.
            && (0. ..=75.).contains(&self.regrow)
            && self.gestation >= 0.
    }
    pub fn spec(&self) -> &'static Species {
        &book().animals[self.kind]
    }
    pub fn point(&self) -> V {
        V::from_array(self.pos)
    }
    pub fn size(&self) -> f32 {
        self.spec().height * (0.43 + 0.57 * (self.age / 300.).min(1.))
    }
    fn terrestrial(&self) -> bool {
        let spec = self.spec();
        spec.zone != "River" && !matches!(spec.shape.as_str(), "wing" | "bird")
    }
    pub fn pollinates(&self, p: I) -> bool {
        self.spec().zone == "Flowers"
            && !self.sleeping
            && self.point().distance_squared(p.as_vec3()) < 49.
    }
    pub fn defensive(&self) -> bool {
        matches!(
            self.spec().name.as_str(),
            "Black bear" | "Bison" | "Elk" | "Bighorn sheep" | "Coyote" | "Mountain goat"
        ) && !self.domestic()
            && self.age >= 300.
    }
    pub fn domestic(&self) -> bool {
        self.trust >= 3
    }
}
impl Game {
    pub fn place_creature(&mut self, kind: usize) -> Outcome {
        let h = self.aim();
        self.spawn_at(kind, h)
    }
    pub(crate) fn spawn_at(&mut self, kind: usize, h: crate::game::Hit) -> Outcome {
        if !self.pack.creative || kind >= book().animals.len() {
            return Err("Creative mode only");
        }
        if self.eco.animals.len() >= 72 {
            return Err("Animal limit reached");
        }
        let s = &book().animals[kind];
        let mut q = h.pos + I::Y;
        if !solid(h.id) || h.normal != I::Y || self.world.at(h.pos) != h.id {
            return Err("Aim at the top of a block");
        }
        if s.zone == "River" {
            if !water(self.world.at(q)) {
                return Err("Aim at a riverbed for aquatic creatures");
            }
        } else if water(self.world.at(q)) {
            return Err("Choose dry ground");
        }
        if solid(self.world.at(q)) || self.world.at(q) == LAVA {
            return Err("Choose open ground");
        }
        if matches!(s.zone.as_str(), "Sky" | "Flowers") {
            q += I::Y;
        }
        let pos = q.as_vec3() + v3(0.5, 0., 0.5);
        if pos.distance(self.pos) < 1.
            || self
                .eco
                .animals
                .iter()
                .any(|a| a.point().distance(pos) < 0.4 * (a.size() + s.height))
            || (0..=(s.height * 1.2) as i32).any(|i| solid(self.world.at(q + I::Y * i)))
        {
            return Err("Leave more room for the creature");
        }
        self.eco.serial = self.eco.serial.wrapping_add(1);
        let mut a = Animal::new(self.eco.serial, kind, pos);
        a.angle = (self.pos.x - pos.x).atan2(self.pos.z - pos.z);
        self.eco.animals.push(a);
        Ok("Creature spawned")
    }
    pub fn nearest(&self) -> Option<usize> {
        self.eco
            .animals
            .iter()
            .enumerate()
            .filter(|(_, a)| a.point().distance(self.pos) < 6.)
            .min_by(|(_, a), (_, b)| {
                let score = |a: &Animal| {
                    let d = a.point() + V::Y * a.size() * 0.55 - self.eye();
                    d.length() - d.normalize_or_zero().dot(self.view()) * 8.
                        + if a.spec().product == "-" { 8. } else { 0. }
                };
                score(a).total_cmp(&score(b))
            })
            .map(|(i, _)| i)
    }
    fn spawn_creature(&mut self) {
        self.eco.serial = self.eco.serial.wrapping_add(1);
        let n = self.eco.serial as i32;
        let (x, z) = if n <= 4 {
            let offset = [(-4, -4), (-5, -5), (-3, -2), (-3, -3)][n as usize - 1];
            (self.feet().x + offset.0, self.feet().z + offset.1)
        } else {
            let a = rnd(n, 42, 2) * std::f32::consts::TAU;
            let r = 6. + rnd(n, 38, 5) * 28.;
            (
                self.feet().x + (a.sin() * r) as i32,
                self.feet().z + (a.cos() * r) as i32,
            )
        };
        let column = terrain(x, z);
        let h = column.h;
        let cave = self.pos.y < (h - 7) as f32;
        let mut p = if cave {
            i3(x, self.feet().y, z)
        } else {
            i3(x, h + 1, z)
        };
        if cave {
            for _ in 0..4 {
                if solid(self.world.at(p - I::Y)) {
                    break;
                }
                p -= I::Y
            }
        }
        let top = self.world.at(p);
        if solid(top) || !solid(self.world.at(p - I::Y)) || solid(self.world.at(p + I::Y)) {
            return;
        }
        let zone = if cave {
            "Cave"
        } else if water(top) {
            "River"
        } else if n == 3 || n == 4 || wild(top) || matches!(top, POPPY..=SUNFLOWER) {
            "Flowers"
        } else if n <= 2 {
            "Pasture"
        } else if h < 3 {
            "Bank"
        } else if n % 13 == 0 {
            "Sky"
        } else if n % 5 == 0
            && matches!(
                column.land.region,
                crate::climate::Biome::Meadow | crate::climate::Biome::Oak
            )
        {
            "Pasture"
        } else {
            column.land.region.habitat()
        };
        let candidates: Vec<_> = book()
            .animals
            .iter()
            .enumerate()
            .filter(|(_, s)| s.zone == zone)
            .collect();
        if candidates.is_empty() {
            return;
        }
        let kind = if n <= 2 && zone == "Pasture" {
            36
        } else if n == 3 && zone == "Flowers" {
            28
        } else {
            candidates[(rnd(n, 8, 34) * candidates.len() as f32) as usize % candidates.len()].0
        };
        let mut v = p.as_vec3() + v3(0.5, 0., 0.5);
        if zone == "River" {
            v.y = -0.67
        }
        if matches!(zone, "Flowers" | "Sky") {
            v.y += if zone == "Sky" { 6. } else { 0.8 }
        }
        self.eco.animals.push(Animal::new(self.eco.serial, kind, v))
    }
    // The player loop substeps at up to 1/120 s. Check support even for
    // stationary or sleeping animals, independently of the 30 Hz AI timer.
    pub(crate) fn animal_physics(&mut self, dt: f32) {
        for a in &mut self.eco.animals {
            if self.eco.riding == Some(a.id) {
                a.pos = self.pos.to_array();
                a.angle = std::f32::consts::PI - self.yaw;
                a.step = self.pose.phase;
                a.stride = self.pose.stride;
                a.fall = self.pose.fall;
                a.sleeping = false;
                continue;
            }
            if !a.terrestrial() || a.point().distance_squared(self.pos) > 48. * 48. {
                continue;
            }
            a.fall.tick(dt);
            let mut p = a.point();
            // Player contact tolerates a milliblock of overlap when dismounting.
            let feet = cell(p + V::Y * 0.0011);
            if p.y <= feet.y as f32 + 0.001 && solid(self.world.at(feet - I::Y)) {
                a.pos[1] = feet.y as f32;
                a.fall.land();
                continue;
            }
            a.sleeping = false;
            if a.fall.forward > 0. {
                let heading = v3(a.angle.sin(), 0., a.angle.cos());
                let next = p + heading * a.fall.forward * dt;
                let floor = cell(next);
                let block = self.world.at(floor);
                // Don't carry a fast follower past the safe landing into another drop.
                let base = i3(floor.x, p.y.ceil() as i32 - 2, floor.z);
                if !solid(block)
                    && !water(block)
                    && block != LAVA
                    && !solid(self.world.at(cell(next + V::Y * a.size())))
                    && solid(self.world.at(base))
                {
                    p = next;
                    // The hind feet support the body briefly after its centre crosses the edge.
                    if a.fall.down == 0.
                        && solid(self.world.at(cell(p - heading * (0.24 * a.size())) - I::Y))
                    {
                        a.pos = p.to_array();
                        continue;
                    }
                } else {
                    a.fall.forward = 0.;
                }
            }
            let speed = (a.fall.down + GRAVITY * dt).min(TERMINAL);
            let mut y = p.y - (speed + a.fall.down) * 0.5 * dt;
            a.fall.down = speed;
            // Sweep every crossed top face, including at negative Y and across chunk seams.
            let col = cell(p);
            for level in ((y.ceil() as i32)..=feet.y).rev() {
                let b = self.world.at(i3(col.x, level - 1, col.z));
                if solid(b) || water(b) || b == LAVA {
                    y = level as f32;
                    a.fall.land();
                    break;
                }
            }
            p.y = y;
            a.pos = p.to_array();
        }
    }
    pub fn fauna_tick(&mut self, dt: f32) {
        let riding = self.eco.riding;
        self.eco
            .animals
            .retain(|a| a.domestic() || a.point().distance_squared(self.pos) < 46. * 46.);
        if self.eco.animals.len() < 56
            && self.eco.animals.iter().filter(|a| !a.domestic()).count() < 32
        {
            self.spawn_creature();
        }
        let night = self.eco.clock >= 455.;
        let mut births = vec![];
        let herd: Vec<_> = self
            .eco
            .animals
            .iter()
            .map(|a| (a.kind, a.point()))
            .collect();
        let total = herd.len();
        let mut fertilizer = 0;
        let mut harvests = vec![];
        for a in &mut self.eco.animals {
            let s = a.spec();
            if Some(a.id) == riding {
                continue;
            }
            a.age += dt;
            a.regrow = (a.regrow - dt).max(0.);
            a.stride = (a.stride - dt * 6.).max(0.);
            // Animals become weak when neglected, and recover when cared for.
            if a.domestic() && (a.hunger <= 0. || a.thirst <= 0.) {
                a.health = (a.health - dt * 0.01).max(0.1)
            } else if a.hunger > 30. && a.thirst > 30. {
                a.health = (a.health + dt * 0.025).min(1.);
            }
            a.sleeping = a.fall.down == 0.
                && a.alert <= 0.
                && night != matches!(s.name.as_str(), "Bat" | "Firefly" | "Ringtail" | "Otter")
                && s.zone != "River";
            if a.gestation > 0. {
                a.gestation = (a.gestation - dt).max(0.);
                if a.gestation == 0. && total + births.len() < 72 {
                    self.eco.serial = self.eco.serial.wrapping_add(1);
                    let mut young = Animal::new(self.eco.serial, a.kind, a.point());
                    young.age = 0.;
                    young.coat = young.coat * 0.22 + a.coat * 0.78;
                    young.trust = 3;
                    births.push(young);
                }
            }
            if a.domestic() && a.hunger > 15. && a.thirst > 15. && a.age >= 300. {
                if a.regrow == 0. {
                    a.product += dt;
                }
                if a.product >= 75. {
                    a.product = 0.;
                    if !matches!(s.product.as_str(), "Mount" | "Companion" | "-") {
                        harvests.push(s.product.as_str())
                    }
                    if s.product == "Honey" {
                        harvests.push("Wax")
                    } else {
                        fertilizer += 1
                    }
                }
            }
            if a.domestic() && !a.following && a.point().distance_squared(self.pos) > 48. * 48. {
                a.hunger = (a.hunger - dt * 0.15).max(0.);
                a.thirst = (a.thirst - dt * 0.12).max(0.);
            }
            if a.sleeping || a.point().distance_squared(self.pos) > 48. * 48. {
                continue;
            }
            let p = a.point();
            a.hunger = (a.hunger - dt * 0.15).max(0.);
            a.thirst = (a.thirst - dt * 0.12).max(0.);
            let cell_p = cell(p);
            if a.thirst < 50. && self.world.irrigated(cell_p - I::Y) {
                a.thirst = 100.
            }
            if a.hunger < 50. && self.world.at(cell_p - I::Y) == GRASS && !a.domestic() {
                a.hunger = 90.
            }
            // Keep the take-off heading while falling. An absent floor also
            // suppresses walking for the frame in which a block was mined.
            if a.terrestrial()
                && (a.fall.down > 0. || a.fall.forward > 0. || !solid(self.world.at(cell_p - I::Y)))
            {
                continue;
            }
            let epoch = (self.eco.clock / 2.5) as i32;
            if a.domestic() && !a.following && rnd(a.id as i32, epoch, 14) > 0.28 {
                continue;
            }
            let mut direction = a.angle + (rnd(a.id as i32, epoch, 8) - 0.5) * dt * 1.9;
            let dist = self.pos.distance(p);
            if a.alert > 0. && a.defensive() {
                let d = self.pos - p;
                direction = d.x.atan2(d.z);
                if dist < 1.8 {
                    a.angle = direction;
                    continue;
                }
            } else if a.following && dist > 2. {
                let d = self.pos - p;
                direction = d.x.atan2(d.z);
            } else if !a.domestic() && (a.alert > 0. || dist < 2.4) {
                let d = p - self.pos;
                direction = d.x.atan2(d.z)
            } else if let Some((_, q)) = herd.iter().find(|(k, q)| {
                *k == a.kind && q.distance_squared(p) > 64. && q.distance_squared(p) < 144.
            }) {
                let d = *q - p;
                direction = d.x.atan2(d.z);
            }
            if s.zone == "Flowers" {
                if let Some(q) = self
                    .eco
                    .beds
                    .iter()
                    .map(|b| I::from_array(b.pos).as_vec3() + V::splat(0.5))
                    .find(|q| q.distance_squared(p) < 100. && q.distance_squared(p) > 3.)
                {
                    let d = q - p;
                    direction = d.x.atan2(d.z);
                }
            }
            a.angle = direction;
            let speed = if a.following && dist > 3. {
                4.8
            } else if matches!(s.zone.as_str(), "Sky" | "River") {
                2.35
            } else if !a.domestic() && (a.alert > 0. || dist < 2.4) {
                2.8
            } else if matches!(s.shape.as_str(), "worm" | "shell") {
                0.46
            } else {
                1.05
            };
            let mut q = p + v3(direction.sin(), 0., direction.cos()) * dt * speed;
            let good = if s.zone == "River" {
                water(self.world.at(cell(q)))
            } else if matches!(s.shape.as_str(), "wing" | "bird") {
                let y = if s.zone == "Cave" {
                    p.y
                } else {
                    terrain(q.x.floor() as i32, q.z.floor() as i32).h as f32
                        + if s.zone == "Sky" { 7. } else { 1.85 }
                };
                q.y += (y - p.y).clamp(-dt, dt);
                !solid(self.world.at(cell(q)))
            } else {
                if solid(self.world.at(cell(q))) {
                    q.y += 1.;
                }
                let feet = cell(q);
                let block = self.world.at(feet);
                let below = self.world.at(feet - I::Y);
                // Check a one-block step down without snapping to its floor.
                // Voluntary movement still avoids cliffs, flooded cells and lava.
                let ledge = !solid(below);
                let safe = !ledge
                    || (!water(below) && below != LAVA && solid(self.world.at(feet - 2 * I::Y)));
                let clear = safe
                    && !solid(block)
                    && !water(block)
                    && block != LAVA
                    && !solid(self.world.at(cell(q + V::Y * a.size())));
                if clear && ledge {
                    a.fall.forward = speed.max(1.98 * a.size()).min(4.8);
                }
                clear
            };
            if good {
                a.pos = q.to_array();
                a.stride = (a.stride + dt * 15.).min(1.);
                let cadence = (speed * 8.3 / a.size().clamp(0.58, 1.35)).clamp(5., 19.);
                a.step = (a.step + dt * cadence) % std::f32::consts::TAU;
            } else {
                a.angle += 2.17
            }
        }
        self.eco.animals.extend(births);
        if fertilizer > 0 {
            self.eco.add("Manure", fertilizer)
        }
        for product in harvests {
            self.eco.add(product, 1)
        }
    }
    pub fn tend(&mut self, action: usize) -> Outcome {
        if action == 2 && self.eco.riding.is_some() {
            self.eco.riding = None;
            return Ok("Dismounted");
        }
        let i = self
            .nearest()
            .ok_or("Look towards an animal within six blocks")?;
        let a = &self.eco.animals[i];
        let s = a.spec();
        if s.product == "-" {
            return Err("Wild species   /   Observe from a distance");
        }
        if action == 0 {
            if !self.pack.creative {
                if self.bag[BARLEY] > 0 {
                    self.take(BARLEY, 1)
                } else if self.bag[RADISH] > 0 {
                    self.take(RADISH, 1)
                } else if let Some(n) = self.eco.food.iter_mut().find(|n| **n > 0) {
                    *n -= 1
                } else {
                    return Err("Harvest a crop to feed it");
                }
            }
            let a = &mut self.eco.animals[i];
            a.hunger = 100.;
            a.trust = (a.trust + 1).min(5);
            return Ok(if a.domestic() {
                "Bonded   /   Keep it fed and watered"
            } else {
                "Trust increased"
            });
        }
        if action == 1 {
            if !self.pack.creative {
                if !self.shop.pail {
                    return Err("Fill your pail first");
                }
                self.shop.pail = false;
            }
            self.eco.animals[i].thirst = 100.;
            return Ok("Watered");
        }
        if !a.domestic() {
            return Err("Feed three times to gain trust");
        }
        if action == 2 {
            if s.product == "Mount" && a.age >= 300. {
                self.eco.riding = Some(a.id);
                return Ok("Mounted   /   Repeat to dismount");
            }
            let a = &mut self.eco.animals[i];
            a.following = !a.following;
            return Ok(if a.following {
                "Following you"
            } else {
                "Grazing independently"
            });
        }
        let pair: Vec<_> = self
            .eco
            .animals
            .iter()
            .enumerate()
            .filter(|(_, b)| {
                b.kind == a.kind
                    && b.domestic()
                    && b.point().distance(a.point()) < 8.
                    && b.age >= 300.
                    && b.hunger > 50.
                    && b.thirst > 30.
                    && b.gestation == 0.
            })
            .collect();
        let Some(&(mother, _)) = pair.iter().find(|(_, a)| a.female) else {
            return Err("Need a healthy bonded adult female nearby");
        };
        if !pair.iter().any(|(_, a)| !a.female) {
            return Err("Need a healthy bonded adult male nearby");
        }
        if self.eco.animals.len() >= 72 {
            return Err("Herd limit reached");
        }
        self.eco.animals[mother].gestation = 90.;
        Ok("Offspring due in 90 seconds")
    }
}
