use crate::{content::*, game::*, garden::Strain, ids::*, world::*};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::OnceLock};
mod actions;
mod farm;
pub use actions::{BED_ACTIONS, CARE, TABS};
pub use farm::soil_for;
mod fauna;
pub use farm::Bed;
pub use fauna::Animal;
#[derive(Deserialize)]
pub struct Soil {
    pub name: String,
    pub rgb: u32,
    pub npk: [u8; 3],
    pub ph: f32,
    pub retention: u8,
    pub drainage: u8,
}
#[derive(Deserialize)]
pub struct Clay {
    pub name: String,
    pub rgb: u32,
    pub seal: u8,
    pub product: String,
}
#[derive(Deserialize)]
pub struct Ore {
    pub name: String,
    pub rgb: u32,
    pub host: String,
    pub tier: u8,
    pub product: String,
}
#[derive(Deserialize)]
pub struct Flower {
    pub name: String,
    pub rgb: u32,
    pub habitat: String,
    pub product: String,
}
#[derive(Deserialize)]
pub struct Crop {
    pub name: String,
    pub rgb: u32,
    pub group: String,
    pub soil: usize,
    pub temp: i32,
    pub seconds: u32,
}
#[derive(Deserialize)]
pub struct Species {
    pub name: String,
    pub rgb: u32,
    pub shape: String,
    pub zone: String,
    pub height: f32,
    pub product: String,
}
#[derive(Deserialize)]
pub struct Catalogue {
    pub soils: [Soil; 8],
    pub clays: [Clay; 5],
    pub ores: [Ore; 24],
    pub flowers: [Flower; 12],
    pub crops: Vec<Crop>,
    pub animals: Vec<Species>,
}
static BOOK: OnceLock<Catalogue> = OnceLock::new();
pub fn init(root: &std::path::Path) -> Result<()> {
    let p = root.join("mods/ochre/ecology.json");
    if p.exists() {
        let v: Catalogue = serde_json::from_str(&std::fs::read_to_string(p)?)?;
        ensure!(
            v.crops.len() == 46
                && v.animals.len() == 46
                && v.crops.iter().all(|c| c.soil < 8
                    && c.seconds > 0
                    && c.seconds <= 3600
                    && c.temp.abs_diff(0) < 100)
                && v.animals.iter().all(|a| (0.04..=3.).contains(&a.height))
                && v.soils.iter().all(|s| s.retention <= 100
                    && s.drainage <= 100
                    && s.npk.iter().all(|n| *n <= 100))
                && v.clays.iter().all(|s| s.seal <= 100)
                && v.soils.iter().all(|s| (0.0..=14.0).contains(&s.ph))
                && v.ores.iter().all(|s| s.tier <= 3),
            "Invalid ecology data"
        );
        let _ = BOOK.set(v);
    }
    Ok(())
}
pub fn book() -> &'static Catalogue {
    BOOK.get_or_init(|| serde_json::from_str(include_str!("../mods/ochre/ecology.json")).unwrap())
}
pub fn material(b: usize) -> &'static Material {
    static MATERIALS: OnceLock<Vec<Material>> = OnceLock::new();
    &MATERIALS.get_or_init(|| {
        let d = book();
        let mut v = vec![];
        let mut add = |name: &str, rgb, best: &str, hardness, required| {
            v.push(Material {
                name: name.into(),
                rgb,
                best: best.into(),
                hardness,
                required,
                ..Default::default()
            })
        };
        for s in &d.soils {
            add(&s.name, s.rgb, "Dig", 0.6 + s.retention as f32 * 0.004, 0)
        }
        for s in &d.clays {
            add(&s.name, s.rgb, "Dig", 1.2, 0)
        }
        for s in &d.ores {
            add(
                &s.name,
                s.rgb,
                if s.tier > 0 { "Pick" } else { "Dig" },
                1.2 + s.tier as f32 * 0.85,
                s.tier,
            )
        }
        add("Dry paddy", 0x885539, "Dig", 0.7, 0);
        add("Flooded paddy", 0x488f88, "Dig", 0.7, 0);
        for s in &d.flowers {
            add(&s.name, s.rgb, "", 0.2, 0)
        }
        add("Seedling", 0x86b347, "", 0.2, 0);
        add("Shoot", 0x89bb64, "", 0.2, 0);
        for _ in 0..2 {
            for c in &d.crops {
                add(&c.name, c.rgb, "", 0.22, 0)
            }
        }
        v
    })[b - SOIL]
}
pub fn soil_index(b: usize) -> usize {
    match b {
        SOIL..CLAY => b - SOIL,
        SAND => 1,
        _ => 0,
    }
}

// Evaluate deposits in world coordinates. Mineral pipes cross rock units, while
// the narrower seams and placers depend on host rock or the river floor.
pub struct Profile {
    soil: usize,
    clay: usize,
    pipe: bool,
    patch: f32,
    patch_id: usize,
    wet: bool,
}
impl Profile {
    pub fn new(x: i32, z: i32, h: i32, habitat_soil: Option<usize>) -> Self {
        let band = crate::world::noise(x as f32 * 0.091, z as f32 * 0.091, 901);
        let patch = crate::world::noise(x as f32 * 0.145, z as f32 * 0.145, 507);
        let k = rnd(x >> 3, z >> 3, 48);
        let (dx, dz) = (x.rem_euclid(23) - 11, z.rem_euclid(23) - 11);
        let pipe = dx * dx + dz * dz < 5 && rnd(x.div_euclid(23), z.div_euclid(23), 122) < 0.75;
        let soil = if h <= 2 {
            if band < 0.26 {
                4
            } else if band < 0.54 {
                2
            } else if band < 0.73 {
                3
            } else {
                1
            }
        } else if h >= 31 {
            if band > 0.64 {
                5
            } else if band < 0.32 {
                6
            } else {
                7
            }
        } else if band < 0.23 {
            1
        } else if band > 0.78 {
            3
        } else if band > 0.65 {
            7
        } else {
            0
        };
        Self {
            soil: habitat_soil.unwrap_or(soil),
            clay: ((k * 5.) as usize).min(4),
            pipe,
            patch,
            patch_id: (band * 300.) as usize,
            wet: h <= 2,
        }
    }
    pub fn apply(&self, p: I, dep: i32, b: usize) -> usize {
        let I { x, y, z } = p;
        if dep == -1 && y > 0 && y < 49 {
            match b {
                POPPY => return BLOOM + 2,
                LUPINE => return BLOOM + 11,
                SUNFLOWER => return BLOOM + 3,
                _ => {}
            }
            if rnd(x, z, 335) < 0.031 && matches!(b, AIR | TUFT) {
                let flowers: &[usize] = if y <= 3 {
                    &[9, 9, 5, 6]
                } else if y > 30 {
                    &[8, 11, 4]
                } else if matches!(self.soil, 1 | 3 | 5) {
                    &[0, 7, 10]
                } else {
                    &[0, 1, 2, 3, 4, 6, 11]
                };
                return BLOOM + flowers[self.patch_id % flowers.len()];
            }
            return b;
        }
        if dep < 0 {
            return b;
        }
        if matches!(b, LOAM | GRASS | SAND) {
            if self.wet && y <= 0 && self.patch > 0.64 && rnd(x, z, y + 143) < 0.24 {
                return ORE + if self.patch > 0.84 { 8 } else { 3 };
            }
            if self.wet && self.soil == 4 && dep == 1 {
                return ORE + 23;
            }
            if (self.wet || dep > 0) && self.patch < 0.36 {
                return CLAY + self.clay;
            }
            if dep == 0 && b == GRASS {
                return b;
            }
            if self.wet && dep == 0 && self.patch > 0.39 {
                return SAND;
            }
            return SOIL + self.soil;
        }
        if !rock(b) {
            return b;
        }
        if self.pipe && rnd(x, z, y + 872) < 0.58 {
            return ORE
                + if y < -8 {
                    2
                } else if y % 4 == 0 {
                    1
                } else {
                    0
                };
        }
        let ry = y.div_euclid(4);
        if self.patch < 0.54 || rnd(x >> 2, z >> 2, ry + 762) < 0.56 || rnd(x, z, y + 329) > 0.48 {
            return b;
        }
        let pool: &[usize] = match b {
            KAIBAB | MUAV | REDWALL => &[6, 7, 14, 19, 20, 0, 1],
            TOROWEAP => &[14, 15, 17],
            HERMIT | SUPAI => &[4, 4, 9, 21, 22],
            COCONINO | ANGEL => &[16, 21, 22, 15],
            _ => &[2, 3, 5, 10, 11, 12, 13, 16, 18, 8],
        };
        ORE + pool[((rnd(x >> 3, z >> 3, ry + 323) * pool.len() as f32) as usize) % pool.len()]
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Ecology {
    pub clock: f32,
    pub beds: Vec<Bed>,
    pub seeds: Vec<i32>,
    pub food: Vec<i32>,
    pub lines: Vec<Strain>,
    pub selected: usize,
    pub stock: Vec<i32>,
    pub products: BTreeMap<String, i32>,
    pub animals: Vec<Animal>,
    pub serial: u32,
    pub riding: Option<u32>,
    pub day: u32,
    #[serde(skip)]
    pub timer: f32,
    #[serde(skip)]
    pub animal_timer: f32,
}
impl Default for Ecology {
    fn default() -> Self {
        Self {
            clock: 0.,
            beds: vec![],
            seeds: vec![3; 46],
            food: vec![0; 46],
            lines: vec![Strain::default(); 46],
            selected: 4,
            stock: {
                let mut v = vec![0; SPIRE - SOIL];
                v[CLAY - SOIL] = 3;
                v
            },
            products: Default::default(),
            animals: vec![],
            serial: 0,
            riding: None,
            day: 0,
            timer: 0.,
            animal_timer: 0.,
        }
    }
}
impl Ecology {
    pub fn valid(&self) -> bool {
        self.seeds.len() == 46
            && self.food.len() == 46
            && self.lines.len() == 46
            && self.selected < 46
            && self.stock.len() == SPIRE - SOIL
            && self.lines.iter().all(|l| l.valid())
            && self
                .seeds
                .iter()
                .chain(&self.food)
                .chain(&self.stock)
                .chain(self.products.values())
                .all(|x| (0..=100000000).contains(x))
            && self.beds.len() < 100000
            && self.beds.iter().all(Bed::valid)
            && self.animals.len() <= 96
            && self.serial < 2_000_000_000
            && self.day < 1_000_000_000
            && self
                .animals
                .iter()
                .all(|a| a.valid() && a.id <= self.serial)
            && self.riding.is_none_or(|id| {
                self.animals
                    .iter()
                    .any(|a| a.id == id && a.spec().product == "Mount" && a.domestic())
            })
            && (0. ..600.).contains(&self.clock)
    }
    pub fn season(&self) -> usize {
        (self.day / 2 % 4) as usize
    }
    pub fn season_name(&self) -> &'static str {
        ["Spring", "Summer", "Autumn", "Winter"][self.season()]
    }
    pub fn temp(&self, p: I) -> i32 {
        crate::climate::local(p, self.season()).1
    }
    pub fn count(&self, name: &str) -> i32 {
        *self.products.get(name).unwrap_or(&0)
    }
    pub fn add(&mut self, name: &str, n: i32) {
        *self.products.entry(name.into()).or_default() += n;
    }
    pub fn bed(&self, p: I) -> Option<&Bed> {
        self.beds.iter().find(|bed| bed.pos == p.to_array())
    }
}
impl Game {
    pub fn ecology_tick(&mut self, dt: f32) {
        self.eco.clock += dt;
        if self.eco.clock >= 600. {
            self.eco.day = self.eco.day.wrapping_add(1);
            self.eco.clock -= 600.
        }
        self.eco.timer += dt;
        self.eco.animal_timer += dt;
        if self.eco.timer >= 1. {
            let dt = self.eco.timer;
            self.eco.timer = 0.;
            self.soil_tick(dt)
        }
        if self.eco.animal_timer >= 1.0 / 30.0 {
            let dt = self.eco.animal_timer;
            self.eco.animal_timer = 0.;
            self.fauna_tick(dt)
        }
        self.animal_physics(dt);
    }
    pub fn gather(&mut self, id: usize) {
        self.give(id, 1);
        self.note(format!("{}   +1   /   Field guide", mat(id).name));
    }
}
