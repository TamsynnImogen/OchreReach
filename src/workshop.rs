use crate::{content::*, game::*, garden::Strain, ids::*, world::*};
use serde::{Deserialize, Serialize};

pub type Outcome = Result<&'static str, &'static str>;
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Heat {
    #[default]
    Solid,
    Lava,
    Power,
}
impl Heat {
    pub fn name(self) -> &'static str {
        match self {
            Self::Solid => "Solid fuel",
            Self::Lava => "Lava",
            Self::Power => "Power   /   offline",
        }
    }
    fn next(self) -> Self {
        match self {
            Self::Solid => Self::Lava,
            Self::Lava => Self::Power,
            Self::Power => Self::Solid,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Batch {
    pub output: usize,
    pub left: f32,
    pub duration: f32,
}
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Workshop {
    pub pail: bool,
    pub use_bank: bool,
    pub lines: [Strain; 2],
    pub trait_index: usize,
    pub sites: [Option<[i32; 3]>; 2],
    pub built: [bool; 2],
    pub jobs: [Option<Batch>; 2],
    pub chopped: i32,
    pub flour: i32,
    pub meals: [i32; 2],
    pub comfort: f32,
    pub energy: f32,
    pub module: Heat,
    pub heat: [i32; 3],
    pub lava: i32,
    pub ore: [i32; 2],
    pub melt: [i32; 3],
    pub ingots: [i32; 3],
    pub heads: [i32; 2],
    pub head: usize,
    pub bound: bool,
}
impl Workshop {
    pub fn valid(&self) -> bool {
        self.lines.iter().all(|s| s.valid())
            && self.trait_index < crate::garden::TRAITS.len()
            && self.head <= 2
            && self.sites.iter().enumerate().all(|(i, p)| {
                p.is_none_or(|p| self.built[i] && I::from_array(p).as_vec3().length() < 5000100.)
            })
            && self.jobs.iter().enumerate().all(|(i, j)| {
                j.is_none_or(|j| {
                    self.built[i]
                        && j.output < 2
                        && j.duration > 0.
                        && j.duration <= 10.
                        && j.left > 0.
                        && j.left <= j.duration
                })
            })
            && [self.chopped, self.flour, self.lava]
                .iter()
                .chain(&self.meals)
                .chain(&self.ore)
                .chain(&self.melt)
                .chain(&self.ingots)
                .chain(&self.heads)
                .all(|n| (0..=100000000).contains(n))
            && self.heat.iter().all(|n| (0..=32).contains(n))
            && (0. ..=120.).contains(&self.energy)
            && (0. ..=120.).contains(&self.comfort)
    }
    pub fn near(&self, pos: V, site: usize) -> bool {
        self.sites[site]
            .is_some_and(|p| (I::from_array(p).as_vec3() + V::splat(0.5)).distance(pos) < 7.5)
    }
    pub fn charge(&self) -> i32 {
        self.heat[self.module as usize]
    }
    // Heat credits are isolated per module. Future grid code can deliver whole units here.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn supply_power(&mut self, units: i32) -> i32 {
        if self.module != Heat::Power || self.sites[1].is_none() {
            return 0;
        }
        let accepted = units.clamp(0, 32 - self.heat[2]);
        self.heat[2] += accepted;
        accepted
    }
    pub fn max_uses(&self, b: usize) -> i32 {
        mat(b).uses
            + if b == STONEPICK {
                [0, 55, 140][self.head] + if self.bound { 90 } else { 0 }
            } else {
                0
            }
    }
}
impl Game {
    pub fn production(&mut self, dt: f32) {
        for i in 0..2 {
            if self.shop.sites[i].is_none() {
                continue;
            }
            if let Some(j) = &mut self.shop.jobs[i] {
                j.left -= dt;
                if j.left <= 0. {
                    let out = j.output;
                    self.shop.jobs[i] = None;
                    if i == 0 {
                        self.shop.meals[out] += 2;
                        self.note("Cookpot ready   /   Two servings added")
                    } else {
                        self.shop.melt[out] += [3, 1][out];
                        self.note("Foundry ready   /   Metal in the tank")
                    }
                    self.sounds.push(2);
                }
            }
        }
    }
    pub fn mining_time(&self, b: usize, tool: usize) -> f32 {
        let time = if tool == SHEARS && canopy(b) {
            0.055
        } else if tool == STONEPICK && self.shop.head > 0 && mat(b).best == "Pick" {
            if self.shop.head == 2 {
                seconds(b, SHARDPICK) * 0.88
            } else {
                seconds(b, STONEPICK) * 0.72
            }
        } else {
            seconds(b, tool)
        };
        if self.shop.energy > 0. {
            time * 0.82
        } else {
            time
        }
    }
    fn place_site(&mut self, i: usize) -> Outcome {
        let h = self.aim();
        if self.shop.sites[i].is_some() {
            return Err("Mine the existing station to pack it first");
        }
        let q = h.pos + I::Y;
        if !solid(h.id)
            || h.normal != I::Y
            || !matches!(self.world.at(q), AIR | TUFT..=SUNFLOWER)
            || ((q.as_vec3() + V::splat(0.5) - self.pos)
                .abs()
                .cmplt(v3(0.8, 1.5, 0.8))
                .all())
        {
            return Err("Aim at a clear top face a few steps away");
        }
        if self.pack.creative {
            self.shop.built[i] = true;
        }
        if !self.shop.built[i] {
            let bricks = [2, 6][i];
            if self.bag[BRICKS] < bricks || self.bag[PLANKS] < 2 {
                return Err("Need stone bricks and two boards");
            }
            self.take(BRICKS, bricks);
            self.take(PLANKS, 2);
            self.shop.built[i] = true;
        }
        self.shop.sites[i] = Some(q.to_array());
        self.world.set(q, HEARTH + i);
        Ok("Station placed. Mine to pack and move it.")
    }
    fn cook(&mut self, i: usize) -> Outcome {
        match i {
            0 => return self.place_site(0),
            1 | 2 => {
                let b = [RADISH, BARLEY][i - 1];
                if self.bag[b] < 1 {
                    return Err("Harvest more produce first");
                }
                self.take(b, 1);
                if i == 1 {
                    self.shop.chopped += 2
                } else {
                    self.shop.flour += 2
                }
                Ok("Prepared two portions")
            }
            3 | 4 => {
                if !self.shop.near(self.pos, 0) {
                    return Err("Stand near your cookpot");
                }
                if self.shop.jobs[0].is_some() {
                    return Err("The pot is busy");
                }
                let out = i - 3;
                let (a, b) = [(2, 1), (1, 2)][out];
                if self.shop.chopped < a || self.shop.flour < b || self.bag[PLANKS] < 1 {
                    return Err("Check your portions and the board for fuel");
                }
                self.shop.chopped -= a;
                self.shop.flour -= b;
                self.take(PLANKS, 1);
                let duration = [6., 4.][out];
                self.shop.jobs[0] = Some(Batch {
                    output: out,
                    left: duration,
                    duration,
                });
                Ok("Cooking two servings")
            }
            _ => {
                let out = i - 5;
                if self.shop.meals[out] < 1 {
                    return Err("Cook the dish first");
                }
                self.shop.meals[out] -= 1;
                self.hunger = (self.hunger + [10., 7.][out]).min(20.);
                self.saturation = (self.saturation + [12., 8.][out]).min(self.hunger);
                if out == 0 {
                    self.shop.comfort = 90.;
                    Ok("Comfort   /   Slower hunger loss for 90s")
                } else {
                    self.shop.energy = 75.;
                    Ok("Vigour   /   Faster mining for 75s")
                }
            }
        }
    }
    fn tap(&mut self) -> Outcome {
        let h = self.aim();
        if h.id == LAVA {
            self.world.set(h.pos, AIR);
            self.shop.lava += 1;
            return Ok("Collected one lava flask");
        }
        if h.id != VISHNU || h.pos.y > -18 {
            return Err("Aim at Vishnu basement at Y -18 or lower");
        }
        if self.mining_time(VISHNU, self.held()) == 0. {
            return Err("Equip a tier 3 pick first");
        }
        if self
            .world
            .edits
            .get(&cube(h.pos))
            .is_some_and(|e| e.contains_key(&idx(h.pos)))
        {
            return Err("Tap intact basement rock");
        }
        if self.world.at(h.pos + I::Y) == STAKES || crop(self.world.at(h.pos + I::Y)) {
            return Err("Clear the top first");
        }
        self.world.set(h.pos, LAVA);
        self.wear(self.held());
        Ok("Vent opened. Tap again to collect the lava.")
    }
    fn smelt(&mut self, i: usize) -> Outcome {
        if i == 0 {
            return self.place_site(1);
        }
        if i == 1 {
            return self.tap();
        }
        if !self.shop.near(self.pos, 1) {
            return Err("Stand near your foundry");
        }
        match i {
            2 => {
                self.shop.module = self.shop.module.next();
                Ok("Module changed. Stored heat stays with each unit.")
            }
            3 => {
                let room = 32 - self.shop.charge();
                match self.shop.module {
                    Heat::Solid => {
                        if room < 4 {
                            return Err("Solid chamber full");
                        }
                        if self.eco.count("Fuel") > 0 {
                            self.eco.add("Fuel", -1);
                            self.shop.heat[0] += 4;
                            return Ok("Mineral fuel loaded");
                        }
                        let wood = self.logs().next().unwrap_or(PINE);
                        if self.quantity(wood) == 0 {
                            return Err("Need a log or processed fuel");
                        }
                        self.take(wood, 1);
                        self.shop.heat[0] += 4
                    }
                    Heat::Lava => {
                        if self.shop.lava == 0 {
                            return Err("Tap deep basement for lava first");
                        }
                        if room < 16 {
                            return Err("Lava chamber full");
                        }
                        self.shop.lava -= 1;
                        self.shop.heat[1] += 16;
                    }
                    Heat::Power => return Err("No grid connected. Switch to logs or lava."),
                }
                Ok("Fuel loaded")
            }
            4 | 5 => {
                let ore = i - 4;
                let kinds = if ore == 0 { 0..3 } else { 3..4 };
                if let Some(id) = kinds
                    .map(|k| ORE - SOIL + k)
                    .find(|&id| self.eco.stock[id] > 0)
                {
                    self.take(SOIL + id, 1);
                    self.shop.ore[ore] += 2;
                    return Ok("Crushed two charges from a rich deposit");
                }
                Err(if ore == 0 {
                    "Mine malachite, azurite or chalcopyrite"
                } else {
                    "Look for cassiterite in riverbeds and deep veins"
                })
            }
            _ => {
                let out = i - 6;
                if self.shop.jobs[1].is_some() {
                    return Err("Wait for the current melt");
                }
                if self.shop.ore[out] < 1 {
                    return Err("Crush ore first");
                }
                if self.shop.charge() < 2 {
                    return Err("Load two units of heat first");
                }
                self.shop.heat[self.shop.module as usize] -= 2;
                self.shop.ore[out] -= 1;
                let duration = if self.shop.module == Heat::Lava {
                    2.5
                } else {
                    5.
                };
                self.shop.jobs[1] = Some(Batch {
                    output: out,
                    left: duration,
                    duration,
                });
                Ok("Crucible heating")
            }
        }
    }
    fn cast(&mut self, i: usize) -> Outcome {
        if !self.shop.near(self.pos, 1) {
            return Err("Stand near your foundry");
        }
        match i {
            0 => {
                if self.shop.melt[0] < 3 || self.shop.melt[1] < 1 {
                    return Err("Need three liquid copper and one liquid tin");
                }
                self.shop.melt[0] -= 3;
                self.shop.melt[1] -= 1;
                self.shop.melt[2] += 4;
                Ok("Alloyed four units of bronze")
            }
            1 | 2 => {
                let metal = (i - 1) * 2;
                if self.shop.melt[metal] < 3 {
                    return Err("Need three units of molten metal");
                }
                self.shop.melt[metal] -= 3;
                self.shop.heads[i - 1] += 1;
                Ok("Cast a pick head")
            }
            3 | 4 => {
                let slot = i - 3;
                if self.shop.heads[slot] == 0 || self.bag[PLANKS] < 1 {
                    return Err("Need a cast head and one board");
                }
                if self.shop.head > slot {
                    return Err("A matching or stronger head is already fitted");
                }
                self.shop.heads[slot] -= 1;
                self.take(PLANKS, 1);
                if self.bag[STONEPICK] == 0 {
                    self.give(STONEPICK, 1)
                }
                self.shop.head = slot + 1;
                self.durability[STONEPICK] = self.shop.max_uses(STONEPICK);
                self.select(STONEPICK);
                Ok("Pick assembled and equipped")
            }
            5 => {
                if self.shop.head == 0 || self.shop.bound || self.bag[SHARD] < 1 {
                    return Err("Need a metal pick and one shard. One fit only.");
                }
                self.take(SHARD, 1);
                self.shop.bound = true;
                self.durability[STONEPICK] += 90;
                Ok("Fitted shard binding   /   +90 durability")
            }
            6 => {
                if self.shop.melt[2] < 1 {
                    return Err("Need molten bronze");
                }
                self.shop.melt[2] -= 1;
                self.shop.ingots[2] += 1;
                Ok("Cast one bronze ingot")
            }
            _ => {
                if self.shop.ingots[2] == 0 || self.shop.head == 0 {
                    return Err("Need a metal pick and a bronze ingot");
                }
                let cap = self.shop.max_uses(STONEPICK);
                if self.durability[STONEPICK] == cap {
                    return Err("Already at full durability");
                }
                self.shop.ingots[2] -= 1;
                self.durability[STONEPICK] = (self.durability[STONEPICK] + 120).min(cap);
                Ok("Restored up to 120 uses")
            }
        }
    }
    pub fn work(&mut self, tab: usize, i: usize) {
        let result = match tab {
            0 => self.garden(i),
            1 => self.cook(i),
            2 => self.smelt(i),
            _ => self.cast(i),
        };
        if result.is_ok() {
            self.sounds.push(2)
        }
        self.note(result.unwrap_or_else(|e| e));
    }
}
impl Game {
    pub fn item_color(&self, item: usize) -> u32 {
        if item == STONEPICK {
            [mat(item).rgb, 0xd3784e, 0xefa73e][self.shop.head]
        } else {
            mat(item).rgb
        }
    }
    pub fn item_name(&self, b: usize) -> &str {
        match (b, self.shop.head) {
            (STONEPICK, 1) => "Copper pick",
            (STONEPICK, 2) => "Bronze pick",
            _ => &mat(b).name,
        }
    }
}
