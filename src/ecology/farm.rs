use super::*;
use crate::workshop::Outcome;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Bed {
    pub pos: [i32; 3],
    pub soil: usize,
    pub npk: [u8; 3],
    pub ph: f32,
    pub moisture: f32,
    pub liner: Option<usize>,
    pub last: Option<usize>,
    pub mulch: bool,
    pub glass: bool,
}
impl Bed {
    pub fn valid(&self) -> bool {
        self.soil < 8
            && self.liner.is_none_or(|x| x < 5)
            && self.npk.iter().all(|n| *n <= 100)
            && (0. ..=100.).contains(&self.moisture)
            && (0. ..=14.).contains(&self.ph)
            && I::from_array(self.pos).as_vec3().length() < 5000100.
    }
    pub fn new(p: I, soil: usize) -> Self {
        let s = &book().soils[soil];
        Self {
            pos: p.to_array(),
            soil,
            npk: s.npk,
            ph: s.ph,
            moisture: s.retention as f32 * 0.77,
            liner: None,
            last: None,
            mulch: false,
            glass: false,
        }
    }
    pub fn speed(&self, seed: usize, temp: i32) -> f32 {
        let aquatic = seed >= CROP && book().crops[seed - CROP].group == "Paddy";
        if aquatic != self.liner.is_some() || (aquatic && self.moisture <= 0.) {
            return 0.;
        }
        let (preferred, ideal) = if seed >= CROP {
            let c = &book().crops[seed - CROP];
            (c.soil, c.temp)
        } else if seed == RADISHSEED {
            (1, 16)
        } else {
            (0, 17)
        };
        let profile = &book().soils[self.soil];
        let target = &book().soils[preferred];
        let climate = if self.glass {
            1.
        } else {
            (1.12 - (temp - ideal).abs() as f32 * 0.028).clamp(0.22, 1.)
        };
        let water = if self.liner.is_some() {
            1.
        } else {
            (self.moisture / 40.).clamp(0.23, 1.)
        };
        let nutrients = (self.npk.iter().min().copied().unwrap() as f32 / 55.).clamp(0.33, 1.);
        let fit = 1.22
            - (self.ph - target.ph).abs() * 0.15
            - profile.drainage.abs_diff(target.drainage) as f32 * 0.004;
        let rotation = if self.last == Some(seed) { 0.8 } else { 1. };
        fit.max(0.4) * rotation * climate * nutrients * water
    }
}
fn adjacent(w: &mut World, p: I) -> bool {
    [I::X, -I::X, I::Z, -I::Z]
        .into_iter()
        .any(|d| water(w.at(p + d)) || water(w.at(p + d + I::Y)))
}
pub fn soil_for(p: I, id: usize) -> usize {
    if id == GRASS {
        terrain(p.x, p.z)
            .land
            .soil()
            .unwrap_or_else(|| Profile::new(p.x, p.z, p.y, None).soil)
    } else {
        soil_index(id)
    }
}
impl Game {
    pub fn prepare(&mut self, p: I, id: usize) {
        if self.eco.bed(p).is_none() {
            self.eco.beds.push(Bed::new(p, soil_for(p, id)))
        }
    }
    pub fn remove_bed(&mut self, p: I) {
        if let Some(idx) = self.eco.beds.iter().position(|s| s.pos == p.to_array()) {
            let b = self.eco.beds.swap_remove(idx);
            if let Some(l) = b.liner {
                self.give(CLAY + l, 1);
            }
            self.gather(SOIL + b.soil);
        } else {
            self.give(LOAM, 1)
        }
    }
    pub fn flood(&mut self, p: I) -> Outcome {
        if !self.shop.pail && !self.pack.creative {
            return Err("Fill your water pail at the river first");
        }
        let Some(bed) = self
            .eco
            .beds
            .iter_mut()
            .find(|s| s.pos == p.to_array() && s.liner.is_some())
        else {
            return Err("Line this field with clay first");
        };
        if bed.moisture >= 99. {
            return Err("Paddy already full");
        }
        bed.moisture = 100.;
        if !self.pack.creative {
            self.shop.pail = false;
        }
        self.world.set(p, PADDY);
        self.soil_tick(0.);
        Ok("Flooded the clay basin")
    }
    pub fn soil_tick(&mut self, dt: f32) {
        let season = self.eco.season();
        let summer = season == 1;
        let companions: Vec<_> = self
            .plots
            .iter()
            .filter(|(_, t)| t.seed >= CROP)
            .map(|(p, t)| (*p, book().crops[t.seed - CROP].group.as_str()))
            .collect();
        for b in &mut self.eco.beds {
            let p = I::from_array(b.pos);
            let above = p + I::Y;
            let active = self.world.loaded.contains_key(&cube(p));
            let soil = &book().soils[b.soil];
            let mut wet = false;
            if active {
                let dry = if summer { 1.45 } else { 1. } * if b.mulch { 0.42 } else { 1. };
                if let Some(liner) = b.liner {
                    wet = adjacent(&mut self.world, p);
                    b.moisture = if wet {
                        100.
                    } else {
                        (b.moisture
                            - dt * dry * (0.31 + (100 - book().clays[liner].seal) as f32 * 0.007))
                            .max(0.)
                    };
                    let id = if b.moisture > 0. { PADDY } else { BASIN };
                    if self.world.at(p) != id {
                        self.world.set(p, id)
                    }
                } else {
                    wet = self.world.irrigated(p);
                    let loss =
                        (100 - soil.retention) as f32 * 0.0027 + soil.drainage as f32 * 0.001;
                    b.moisture = if wet {
                        90.
                    } else {
                        (b.moisture - loss * dt * dry).max(0.)
                    };
                }
            }
            if let Some(t) = self.plots.get_mut(&above) {
                if active {
                    t.wet = if b.liner.is_some() {
                        b.moisture > 0.
                    } else {
                        wet
                    }
                }
                let temp = crate::climate::local(p, season).1;
                let ideal = if t.seed >= CROP {
                    book().crops[t.seed - CROP].temp
                } else {
                    16
                };
                let adjusted = temp + ((ideal - temp).max(0)).min(3 * t.strain.frost as i32);
                t.factor = b.speed(t.seed, adjusted);
                // Damp monocultures are susceptible to blight. Rotation and
                // ladybirds help, and resistant lines lose less growth.
                if b.last == Some(t.seed)
                    && b.moisture > 75.
                    && b.liner.is_none()
                    && !self
                        .eco
                        .animals
                        .iter()
                        .any(|a| a.spec().name == "Ladybird" && a.pollinates(above))
                {
                    t.factor *= 0.65 + t.strain.resistance as f32 * 0.07;
                }
                if b.npk.iter().any(|n| *n < 55) {
                    t.factor *= 1. + t.strain.efficiency as f32 * 0.08;
                }
                if t.seed >= CROP {
                    let spec = &book().crops[t.seed - CROP];
                    if matches!(spec.group.as_str(), "Fruit" | "Orchard" | "Bush" | "Vine")
                        && self.eco.animals.iter().any(|a| a.pollinates(above))
                    {
                        t.factor *= 1.22
                    }
                    if matches!(spec.name.as_str(), "Maize" | "Squash" | "Bean")
                        && companions.iter().any(|(q, group)| {
                            *group != spec.group
                                && matches!(*group, "Grain" | "Fruit" | "Pulse")
                                && (*q - above).as_vec3().length_squared() <= 4.
                        })
                    {
                        t.factor *= 1.17
                    }
                }
            }
        }
    }
    pub fn sow(&mut self, p: I, i: usize) {
        let c = &book().crops[i];
        let id = self.world.at(p);
        let aquatic = c.group == "Paddy";
        let a = p + I::Y;
        if crop(self.world.at(a)) {
            self.harvest(a, false);
            return;
        }
        if aquatic && id != PADDY {
            self.note("Flood a lined paddy before sowing");
            return;
        }
        if !aquatic && id != FIELD {
            self.note("Till soil with a hoe first");
            return;
        }
        if self.eco.seeds[i] == 0 && !self.pack.creative {
            self.note("No seed left. Trade produce in the field guide.");
            return;
        }
        if self.world.at(a) != AIR && !(aquatic && matches!(self.world.at(a), FLOW..=FALL)) {
            self.note("Clear the space over this bed");
            return;
        }
        if matches!(c.group.as_str(), "Orchard") || c.name == "Maize" {
            if !matches!(self.world.at(a + I::Y), AIR | TUFT..=SUNFLOWER) {
                self.note("Leave two blocks of clearance");
                return;
            }
        }
        self.prepare(p, LOAM);
        let wet = aquatic || self.world.irrigated(p);
        let seed = CROP + i;
        let plot = Plot {
            seed,
            age: 0.,
            wet,
            strain: if self.shop.use_bank {
                self.eco.lines[i]
            } else {
                Default::default()
            },
            factor: 1.,
        };
        if !self.pack.creative {
            self.eco.seeds[i] -= 1;
        }
        self.plots.insert(a, plot);
        self.world.set(a, plot.stage());
        self.soil_tick(0.);
        self.note(format!(
            "Planted {}   /   {} seeds left",
            c.name, self.eco.seeds[i]
        ));
        self.sounds.push(2);
    }
    pub fn exhaust(&mut self, p: I, seed: usize) {
        if let Some(b) = self.eco.beds.iter_mut().find(|b| b.pos == p.to_array()) {
            let group = if seed < CROP {
                "Grain"
            } else {
                book().crops[seed - CROP].group.as_str()
            };
            let cost = match group {
                "Pulse" => [-16, 6, 7],
                "Root" => [6, 8, 15],
                "Leaf" => [15, 7, 5],
                "Fruit" | "Orchard" => [11, 12, 13],
                _ => [10, 7, 8],
            };
            for (v, n) in b.npk.iter_mut().zip(cost) {
                *v = (*v as i32 - n).clamp(0, 100) as u8
            }
            b.last = Some(seed);
            b.mulch = false;
        }
    }
    pub fn reap(&mut self, p: I, t: Plot, ripe: bool, uproot: bool) {
        let i = t.seed - CROP;
        let c = &book().crops[i];
        let perennial = matches!(c.group.as_str(), "Orchard" | "Vine" | "Bush") && ripe && !uproot;
        if ripe {
            let n = 3 + t.strain.yield_bonus as i32 + (t.strain.size as i32 + 1) / 2;
            if t.strain.flavour > 0 {
                self.eco.add("Seasoning", t.strain.flavour as i32);
            }
            self.eco.food[i] += n;
            self.eco.seeds[i] += if perennial { 1 } else { 2 };
            if t.strain != Strain::default() {
                self.eco.lines[i] = t.strain;
                self.shop.use_bank = true
            }
            self.exhaust(p - I::Y, t.seed);
            self.note(format!("{}   +{n}   /   Seed stored", c.name));
        } else {
            self.eco.seeds[i] += 1;
            self.note("Seed recovered")
        }
        if perennial {
            let plant = self.plots.get_mut(&p).unwrap();
            plant.age = plant.duration() * 0.68;
            self.world.set(p, plant.stage())
        } else {
            self.plots.remove(&p);
            self.world.set(p, AIR)
        }
        self.sounds.push(2);
    }
    pub fn targeted_soil(&mut self) -> (I, usize) {
        let h = self.aim();
        let p = if crop(h.id) || wild(h.id) || h.id == STAKES {
            h.pos - I::Y
        } else {
            h.pos
        };
        (p, if h.id == AIR { AIR } else { self.world.at(p) })
    }
    pub fn soil_action(&mut self, i: usize) -> Outcome {
        let (p, id) = self.targeted_soil();
        if i == 0 {
            return self.water_pail();
        }
        if i == 1 {
            if !earth(id) {
                return Err("Aim at bare soil");
            }
            if self.bag[HOE] < 1 && !self.pack.creative {
                return Err("Craft a hoe first");
            }
            let h = Hit {
                pos: p,
                id,
                normal: I::Y,
            };
            self.select(HOE);
            self.interact(h);
            return if self.world.at(p) == FIELD {
                Ok("Soil tilled")
            } else {
                Err("Clear the surface first")
            };
        }
        if id != FIELD && !basin(id) {
            return Err("Aim at a tilled field or paddy");
        }
        self.prepare(p, LOAM);
        let a = p + I::Y;
        let pos = self
            .eco
            .beds
            .iter()
            .position(|b| b.pos == p.to_array())
            .unwrap();
        match i {
            2 => {
                if !self.shop.pail && !self.pack.creative {
                    return Err("Fill the pail first");
                }
                if basin(id) {
                    return self.flood(p);
                }
                if !self.pack.creative {
                    self.shop.pail = false;
                }
                self.eco.beds[pos].moisture = 100.;
                Ok("Watered the field")
            }
            3 => {
                if self.eco.count("Manure") > 0 {
                    self.eco.add("Manure", -1)
                } else if self.eco.count("Compost") > 0 {
                    self.eco.add("Compost", -1)
                } else if let Some(s) = self.eco.food.iter_mut().find(|s| **s >= 2) {
                    *s -= 2
                } else {
                    return Err("Need manure, compost or two matching produce");
                }
                let b = &mut self.eco.beds[pos];
                for n in &mut b.npk {
                    *n = (*n + 32).min(100)
                }
                b.mulch = true;
                Ok("Composted and mulched   /   N P K +32")
            }
            4 => {
                if self.eco.count("Lime") == 0 {
                    return Err("Process calcite to obtain lime");
                }
                self.eco.add("Lime", -1);
                let bed = &mut self.eco.beds[pos];
                bed.ph = (bed.ph + 0.5).min(9.);
                Ok("Raised soil pH")
            }
            5 => {
                if self.eco.beds[pos].glass {
                    return Err("Already covered");
                }
                if self.eco.count("Glass") < 1 || self.bag[PLANKS] < 1 {
                    return Err("Need glass from quartz and one board");
                }
                self.eco.add("Glass", -1);
                self.take(PLANKS, 1);
                self.eco.beds[pos].glass = true;
                Ok("Cold frame fitted   /   Temperature protected")
            }
            6 => {
                if self.world.at(a) != AIR || !basin(id) {
                    return Err("Aim at an empty paddy");
                }
                if let Some(l) = self.eco.beds[pos].liner.take()
                    && !self.pack.creative
                {
                    self.give(CLAY + l, 1);
                }
                self.world.set(p, FIELD);
                Ok("Removed liner and drained bed")
            }
            _ => {
                let l = i - 7;
                if id != FIELD || !matches!(self.world.at(a), AIR | FLOW..=FALL) {
                    return Err("Till an empty field for the liner");
                }
                if !self.pack.creative && self.quantity(CLAY + l) < 1 {
                    return Err("Dig clay from a bank with a spade");
                }
                if !self.pack.creative {
                    self.take(CLAY + l, 1);
                }
                let bed = &mut self.eco.beds[pos];
                bed.liner = Some(l);
                bed.moisture = 0.;
                self.world.set(p, BASIN);
                self.world.set(a, AIR);
                self.soil_tick(0.);
                if self.world.at(p) == PADDY {
                    Ok("Paddy filled from nearby water")
                } else {
                    Ok("Lined basin   /   Add a pail or adjacent channel")
                }
            }
        }
    }
}
