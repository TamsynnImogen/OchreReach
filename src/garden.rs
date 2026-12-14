use crate::{content::*, game::*, ids::*, world::*};
use serde::{Deserialize, Serialize};

pub const TRAITS: [&str; 8] = [
    "Growth",
    "Yield",
    "Drought",
    "Frost",
    "Resistance",
    "Efficiency",
    "Fruit size",
    "Flavour",
];
#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Strain {
    pub growth: u8,
    pub yield_bonus: u8,
    pub drought: u8,
    pub mixed: bool,
    pub frost: u8,
    pub resistance: u8,
    pub efficiency: u8,
    pub size: u8,
    pub flavour: u8,
}
impl Strain {
    pub fn valid(self) -> bool {
        [
            self.growth,
            self.yield_bonus,
            self.drought,
            self.frost,
            self.resistance,
            self.efficiency,
            self.size,
            self.flavour,
        ]
        .iter()
        .all(|&x| x <= 5)
    }
    pub fn label(self) -> String {
        format!(
            "G{}  Y{}  D{}{}",
            self.growth + 1,
            self.yield_bonus + 1,
            self.drought + 1,
            if self.mixed { "  Mixed" } else { "" }
        )
    }
    fn cross(a: Plot, b: Plot, trait_index: usize) -> Self {
        let x = a.strain;
        let y = b.strain;
        let mut s = Self {
            growth: x.growth.max(y.growth),
            frost: x.frost.max(y.frost),
            resistance: x.resistance.max(y.resistance),
            efficiency: x.efficiency.max(y.efficiency),
            size: x.size.max(y.size),
            flavour: x.flavour.max(y.flavour),
            yield_bonus: x.yield_bonus.max(y.yield_bonus),
            drought: x.drought.max(y.drought),
            mixed: x.mixed || y.mixed || a.seed != b.seed,
        };
        let traits = [
            &mut s.growth,
            &mut s.yield_bonus,
            &mut s.drought,
            &mut s.frost,
            &mut s.resistance,
            &mut s.efficiency,
            &mut s.size,
            &mut s.flavour,
        ];
        for i in 0..traits.len() {
            let n = (i + trait_index) % traits.len();
            if *traits[n] < 5 {
                *traits[n] += 1;
                break;
            }
        }
        s
    }
}
impl Plot {
    pub fn rate(self) -> f32 {
        let moisture = if self.wet {
            2.
        } else {
            1. + self.strain.drought as f32 * 0.2
        };
        self.factor * moisture * (1. + self.strain.growth as f32 * 0.16)
    }
}
impl Game {
    pub fn water_pail(&mut self) -> Result<&'static str, &'static str> {
        if self.shop.pail {
            let h = self.aim();
            let site = if crop(h.id) { h.pos - I::Y } else { h.pos };
            if basin(self.world.at(site)) {
                return self.flood(site);
            }

            let q = h.pos + h.normal;
            if !solid(h.id) || !matches!(self.world.at(q),AIR|TUFT..=SUNFLOWER|FLOW..=FALL) {
                return Err("Aim at a bank or empty channel floor");
            }
            self.world.set(q, WATER);
            self.shop.pail = false;
            Ok("Poured a water source")
        } else {
            for j in 0..=65 {
                let p = cell(self.eye() + self.view() * (j as f32 * 0.1));
                let b = self.world.at(p);
                if solid(b) {
                    break;
                }
                if b == WATER {
                    // River cells refill, player-placed springs can be picked back up.
                    if self.world.edits.get(&cube(p)).and_then(|e| e.get(&idx(p)))
                        == Some(&(WATER as u8))
                    {
                        self.world.set(p, AIR);
                    }
                    self.shop.pail = true;
                    return Ok("Filled the water pail");
                }
            }
            Err("Aim at a water source within reach")
        }
    }
    pub fn garden(&mut self, i: usize) -> Result<&'static str, &'static str> {
        if i == 0 {
            return self.water_pail();
        }
        let h = self.aim();
        if i == 1 {
            if !matches!(h.id, FIELD | PADDY)
                || !matches!(self.world.at(h.pos + I::Y), AIR | TUFT..=SUNFLOWER)
            {
                return Err("Aim at bare tilled soil between two crops");
            }
            if self.bag[PLANKS] < 2 {
                return Err("Need two timber boards");
            }
            self.take(PLANKS, 2);
            self.world.set(h.pos + I::Y, STAKES);
            return Ok("Stakes set. Let two adjacent crops ripen.");
        }
        if i == 2 {
            if h.id != STAKES {
                return Err("Aim at the empty crop stakes");
            }
            let mut parents = [I::X, -I::X, I::Z, -I::Z]
                .into_iter()
                .filter_map(|d| self.plots.get(&(h.pos + d)).copied())
                .filter(|p| p.age >= p.duration());
            let (Some(a), Some(b)) = (parents.next(), parents.next()) else {
                return Err("Need two ripe crops beside the stakes");
            };
            let strain = Strain::cross(a, b, self.shop.trait_index);
            if a.seed != b.seed && (a.seed >= CROP || b.seed >= CROP) {
                return Err("Use two plants of the same crop to breed a line");
            }
            let below = self.world.at(h.pos - I::Y);
            let aquatic =
                a.seed >= CROP && crate::ecology::book().crops[a.seed - CROP].group == "Paddy";
            if (aquatic && below != PADDY) || (!aquatic && below != FIELD) {
                return Err("Use a flooded paddy for aquatic lines, soil for others");
            }
            self.prepare(h.pos - I::Y, LOAM);
            let p = Plot {
                factor: 1.,
                seed: a.seed,
                strain,
                wet: self.world.irrigated(h.pos - I::Y),
                age: 0.,
            };
            self.plots.insert(h.pos, p);
            self.world.set(h.pos, p.stage());
            self.soil_tick(0.);
            return Ok("Pollinated. Harvest when ripe to bank this line.");
        }
        if i == 3 {
            self.shop.trait_index = (self.shop.trait_index + 1) % TRAITS.len();
            return Ok("Breeding priority changed");
        }
        self.shop.use_bank = !self.shop.use_bank;
        Ok(if self.shop.use_bank {
            "Planting saved strains"
        } else {
            "Planting wild strains"
        })
    }
    pub fn irrigation(&mut self, dt: f32) {
        self.irrigation_time += dt;
        if self.irrigation_time < 0.75 {
            return;
        }
        self.irrigation_time = 0.;
        for (&p, t) in &mut self.plots {
            if t.seed < CROP && self.world.loaded.contains_key(&cube(p)) && t.age < t.duration() {
                t.wet = self.world.irrigated(p - I::Y);
            }
        }
    }
}
