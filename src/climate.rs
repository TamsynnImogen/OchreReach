// Local climate follows the canyon drainage, the ridgeline above it and the
// rock surrounding a cave. Values are game degrees Celsius at the current block.
use crate::{ids::*, world::*};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Biome {
    River,
    Marsh,
    Bottomland,
    #[default]
    Meadow,
    Desert,
    RedCliffs,
    Sage,
    Oak,
    Pinyon,
    PineForest,
    Aspen,
    Subalpine,
    Alpine,
    Summit,
    Dripstone,
    Grotto,
    RedCaves,
    Crystal,
    Deep,
}
use Biome::*;
impl Biome {
    pub fn name(self) -> &'static str {
        match self {
            River => "Canyon river",
            Marsh => "Reed marsh",
            Bottomland => "Cottonwood flats",
            Meadow => "Valley meadow",
            Desert => "Desert scrub",
            RedCliffs => "Red cliffs",
            Sage => "Sagebrush steppe",
            Oak => "Oak woodland",
            Pinyon => "Pinyon woodland",
            PineForest => "Montane pine",
            Aspen => "Aspen grove",
            Subalpine => "Subalpine forest",
            Alpine => "Alpine tundra",
            Summit => "Snow peaks",
            Dripstone => "Dripstone caves",
            Grotto => "Fern grotto",
            RedCaves => "Red galleries",
            Crystal => "Crystal vaults",
            Deep => "Deep fissures",
        }
    }
    pub fn habitat(self) -> &'static str {
        match self {
            River | Marsh | Bottomland => "Bank",
            Desert | Sage | Pinyon => "Dry",
            PineForest | Oak | Aspen | Subalpine => "Forest",
            Alpine | Summit | RedCliffs => "Cliff",
            Meadow => "Meadow",
            _ => "Cave",
        }
    }
}
#[derive(Clone, Copy, Default)]
pub struct Land {
    pub region: Biome,
    pub moisture: f32,
    pub warmth: f32,
    pub lift: i32,
}
impl Land {
    pub fn sample(i: i32, j: i32, h: i32, bare: bool) -> Self {
        let x = i as f32;
        let z = j as f32;
        // Folded high country rises behind the original canyon rim.
        let cut = (x - 13. * (z * 0.057).sin() - 7. * (z * 0.029).sin()).abs() % 286.;
        let back = ramp(49., 109., cut.min(286. - cut)) * ramp(32., 40., h as f32);
        let ridge = if back > 0. {
            let bend = 16. * (z * 0.038).sin() + 22. * (noise(x * 0.019, z * 0.021, 602) - 0.5);
            let saddle = noise(x * 0.009, z * 0.015, 603);
            let crest = 1. - ((x + bend) * 0.022).sin().abs();
            let ribs = 1. - (noise(x * 0.037, z * 0.033, 604) * 2. - 1.).abs();
            back * (8. + saddle * 34. + crest * (24. + saddle * 18.) + ribs * 9.)
        } else {
            0.
        };
        let lift = ridge.round() as i32;
        let y = h + lift;
        let oasis = 1. - ramp(8., 26., (x - 17.).hypot(z - 2.));
        let wet = (noise(x * 0.009, z * 0.011, 605) * 0.78
            + noise(x * 0.035, z * 0.035, 47) * 0.22
            + if y < 6 { 0.27 } else { 0. }
            + 0.11 * (x * 0.035).cos())
        .clamp(0., 1.);
        let warmth = 23. + (noise(x * 0.008, z * 0.008, 606) - 0.5) * 12. + (0.5 - wet) * 8.;
        let wet = wet + (0.51 - wet) * oasis;
        let warmth = warmth + (22. - warmth) * oasis;
        let frost = y as f32 - (warmth - 22.) * 2.;
        let region = if y < 0 {
            River
        } else if y <= 2 && wet > 0.76 {
            Marsh
        } else if y <= 3 {
            Bottomland
        } else if lift > 10 && frost >= 96. {
            Summit
        } else if lift > 8 && frost >= 80. {
            Alpine
        } else if lift > 4 && frost >= 64. {
            Subalpine
        } else if bare && lift < 6 {
            RedCliffs
        } else if y >= 38 && wet > 0.68 {
            Aspen
        } else if y >= 36 && wet > 0.42 || lift > 9 {
            PineForest
        } else if y >= 25 && wet < 0.28 {
            Sage
        } else if y >= 22 && wet < 0.52 {
            Pinyon
        } else if wet < 0.33 {
            Desert
        } else if wet > 0.62 {
            Oak
        } else {
            Meadow
        };
        Self {
            region,
            moisture: wet,
            warmth,
            lift,
        }
    }
    pub fn cave(self, y: i32, stone: usize) -> Biome {
        if y < -39 {
            if self.moisture > 0.46 { Crystal } else { Deep }
        } else if self.moisture > 0.59 && y > -17 {
            Grotto
        } else if matches!(stone, KAIBAB | MUAV | REDWALL) {
            Dripstone
        } else if matches!(stone, HERMIT | SUPAI | ANGEL | COCONINO | TOROWEAP) {
            RedCaves
        } else if self.moisture > 0.37 {
            Crystal
        } else {
            Deep
        }
    }
    pub fn soil(self) -> Option<usize> {
        match self.region {
            Marsh => Some(4),
            Bottomland => Some(2),
            Desert | Sage => Some(1),
            Oak | PineForest | Aspen | Subalpine => Some(7),
            Alpine => Some(5),
            _ => None,
        }
    }
}
pub fn local(p: I, season: usize) -> (Biome, i32) {
    let c = terrain(p.x, p.z);
    let depth = c.h - p.y;
    let underground = depth >= 4;
    let region = if underground {
        c.land.cave(p.y, bed(p.y, c.shift))
    } else {
        c.land.region
    };
    let surface = c.land.warmth - 0.266 * (p.y.max(4) - 4) as f32;
    let change = [0., 9., -3., -13.][season];
    let rock = match region {
        Crystal => 10.,
        Deep => 15. + ((-p.y - 39).max(0) as f32 * 0.032).min(27.),
        Grotto => 15.,
        RedCaves => 18.,
        _ => 12.,
    };
    let t = surface + change;
    let sheltered = if underground {
        ramp(3., 22., depth as f32)
    } else {
        0.
    };
    (region, (t + (rock - t) * sheltered).round() as i32)
}

pub const BIOMES: [Biome; 19] = [
    River, Marsh, Bottomland, Meadow, Desert, RedCliffs, Sage, Oak, Pinyon, PineForest, Aspen,
    Subalpine, Alpine, Summit, Dripstone, Grotto, RedCaves, Crystal, Deep,
];
impl Biome {
    pub fn band(self) -> &'static str {
        match self {
            River | Marsh | Bottomland => "River",
            Meadow | Desert | RedCliffs | Sage => "Valley",
            Oak | Pinyon => "Woodland",
            PineForest | Aspen | Subalpine | Alpine | Summit => "Mountain",
            _ => "Cave",
        }
    }
    pub fn feature(self) -> (&'static str, &'static str) {
        match self {
            River => ("Sand and gravel", "Trout and carp"),
            Marsh => ("Peat and clay", "Cattails and willow"),
            Bottomland => ("River silt", "Cottonwood and willow"),
            Meadow => ("Loamy soils", "Grasses and wildflowers"),
            Desert => ("Sandy soils", "Prickly pear and juniper"),
            RedCliffs => ("Exposed strata", "Sparse vegetation"),
            Sage => ("Fast drainage", "Grasses and juniper"),
            Oak => ("Forest humus", "Gambel oak"),
            Pinyon => ("Dry ridges", "Pinyon pine and juniper"),
            PineForest => ("Wooded slopes", "Ponderosa pine and fir"),
            Aspen => ("Moist slopes", "Quaking aspen"),
            Subalpine => ("Cold ridges", "Spruce and Douglas fir"),
            Alpine => ("Scree and snow patches", "Bristlecone pine"),
            Summit => ("Snow and exposed scree", "Above the tree line"),
            Dripstone => ("Limestone and calcite", "Stalactites and stalagmites"),
            Grotto => ("Mossy earth", "Ferns and fungi"),
            RedCaves => ("Iron-rich sediment", "Bonnet fungi"),
            Crystal => ("Mineral seams", "Quartz clusters"),
            Deep => ("Fractured basement", "Scree and isolated quartz"),
        }
    }
}
impl crate::game::Game {
    // Survey outwards from the overlook so repeat visits have a stable destination.
    pub fn survey_site(&mut self, b: Biome) -> Option<I> {
        let below = b.band() == "Cave";
        for ring in 0i32..=75 {
            for side in 0..4 {
                for step in -ring..ring.max(1) {
                    let (a, d) = match side {
                        0 => (ring, step),
                        1 => (-step, ring),
                        2 => (-ring, -step),
                        _ => (step, -ring),
                    };
                    let x = 17 + a * 6;
                    let z = 2 + d * 6;
                    let c = terrain(x, z);
                    let y = if below {
                        let Some(y) = (-74..=c.h - 8).rev().find(|&y| {
                            c.land.cave(y, bed(y, c.shift)) == b
                                && c.land.cave(y - 2, bed(y - 2, c.shift)) == b
                                && hollow(&c, x, y, z, true)
                                && !hollow(&c, x, y - 1, z, true)
                                && hollow(&c, x, y + 1, z, true)
                                && hollow(&c, x, y + 2, z, true)
                        }) else {
                            continue;
                        };
                        y
                    } else {
                        if c.land.region != b {
                            continue;
                        }
                        (c.h + 1).max(0)
                    };
                    let p = i3(x, y, z);
                    let floor = self.world.at(p - I::Y);
                    if (!crate::content::solid(floor) && !water(floor))
                        || (b == Grotto && floor != MOSS)
                        || canopy(floor)
                        || timber(floor)
                    {
                        continue;
                    }
                    if (0..=2).any(|dy| {
                        let id = self.world.at(p + I::Y * dy);
                        crate::content::solid(id) || id == LAVA || cave_plant(id)
                    }) {
                        continue;
                    }
                    if [I::X, -I::X, I::Z, -I::Z]
                        .into_iter()
                        .filter(|d| !crate::content::solid(self.world.at(p + *d + I::Y)))
                        .count()
                        < 3
                    {
                        continue;
                    }
                    return Some(p);
                }
            }
        }
        None
    }
    pub fn survey_action(&mut self, i: usize, visit: bool) {
        let b = BIOMES[i];
        if visit && !self.pack.creative {
            self.note("Switch to creative mode to visit");
            return;
        }
        let Some(p) = self.survey_site(b) else {
            self.note("No open survey site found");
            return;
        };
        if visit {
            self.pos = p.as_vec3() + v3(0.5, 0.002, 0.5);
            self.vel = 0.;
            self.grounded = false;
            self.flying = true;
            self.pitch = -0.17;
            self.eco.riding = None;
            let mut best = 0;
            for j in 0..16 {
                let yaw = j as f32 * std::f32::consts::TAU / 16.;
                let ray = v3(yaw.sin(), 0., -yaw.cos());
                let sight = (1..20)
                    .take_while(|n| {
                        !crate::content::solid(self.world.at(cell(self.eye() + ray * (*n as f32))))
                    })
                    .count();
                if sight > best {
                    self.yaw = yaw;
                    best = sight;
                }
            }
        }
        self.note(format!(
            "{}     X {}   Y {}   Z {}     {} C",
            b.name(),
            p.x,
            p.y,
            p.z,
            self.eco.temp(p)
        ));
        self.ttl = 10.;
    }
}
