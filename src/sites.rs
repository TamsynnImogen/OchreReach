// The canyon has a fixed geography. These surveyed anchors keep named towns
// stable across visits and independent of the order in which cubes stream in.
use crate::{
    climate::Biome::{self, *},
    content::*,
    game::Game,
    ids::*,
    world::*,
};
use std::sync::OnceLock;
mod residents;
pub use residents::Resident;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Village,
    Crossing,
    Mill,
    Watch,
    Lodge,
    Camp,
    Ruin,
    Observatory,
    Mine,
    Garden,
    Vault,
}
use Kind::*;
impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Village => "Village",
            Crossing => "Crossing",
            Mill => "Windmill",
            Watch => "Watchtower",
            Lodge => "Lodge",
            Camp => "Camp",
            Ruin => "Ruins",
            Observatory => "Observatory",
            Mine => "Mine",
            Garden => "Garden",
            Vault => "Vault",
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Site {
    pub name: &'static str,
    pub biome: Biome,
    pub kind: Kind,
    pub p: I,
}
const fn site(name: &'static str, biome: Biome, kind: Kind, x: i32, y: i32, z: i32) -> Site {
    Site {
        name,
        biome,
        kind,
        p: i3(x, y, z),
    }
}
pub const SITES: &[Site] = &[
    site("Clover Bend", Meadow, Village, -32, 8, 190),
    site("Reedhaven", Marsh, Village, 4, 2, -128),
    site("Willow Landing", Bottomland, Village, 4, 4, 100),
    site("Sunwash", Desert, Village, -8, 9, 343),
    site("Ochre Steps", RedCliffs, Village, -245, 43, 10),
    site("Sage Hollow", Sage, Village, 95, 53, -200),
    site("Acorn Ferry", Oak, Village, 1, 10, -191),
    site("Resin Ridge", Pinyon, Village, -235, 46, -90),
    site("Pinecross", PineForest, Village, -255, 46, 80),
    site("Amber Vale", Aspen, Village, -225, 40, -410),
    site("Silver Fir", Subalpine, Village, 95, 79, -30),
    site("Cloudrest", Alpine, Village, -120, 91, 50),
    site("Frostwatch", Summit, Village, 135, 117, 255),
    site("Kingfisher Bridge", River, Crossing, 5, 1, 55),
    site("Heron Hide", Marsh, Watch, -20, 1, -120),
    site("Ferryman's Lodge", Bottomland, Lodge, -5, 2, -245),
    site("Clover Mill", Meadow, Mill, -35, 13, -15),
    site("The Sun Court", Desert, Ruin, 285, 11, -350),
    site("Strata Lookout", RedCliffs, Watch, 40, 34, -60),
    site("Drovers' Rest", Sage, Camp, 70, 46, 25),
    site("Old Orchard", Oak, Garden, -40, 30, 60),
    site("Juniper Mill", Pinyon, Mill, -100, 54, 190),
    site("Forester's Hall", PineForest, Lodge, -50, 46, -70),
    site("Golden Terrace", Aspen, Garden, 50, 47, 90),
    site("Firline Station", Subalpine, Watch, -100, 70, 120),
    site("Glacier Camp", Alpine, Camp, 165, 90, 50),
    site("Starfall Array", Summit, Observatory, 180, 102, 130),
    site("Calcite Dig", Dripstone, Mine, 70, 3, 3),
    site("The Root Cellar", Grotto, Garden, -122, 67, 114),
    site("Ochre Arcade", RedCaves, Ruin, 92, 38, -61),
    site("Prism Hall", Crystal, Vault, -125, -21, -39),
    site("Deep Survey", Deep, Mine, 122, -11, 7),
];
pub fn reserved(x: i32, z: i32) -> bool {
    SITES.iter().any(|s| {
        let dx = (x - s.p.x).abs();
        let dz = (z - s.p.z).abs();
        match s.kind {
            Village => dx.max(dz) <= 15 || (dx.min(dz) <= 2 && dx.max(dz) <= 27),
            Crossing => dx <= 32 && dz <= 4,
            _ => !s.cave() && dx.max(dz) <= 7,
        }
    })
}
pub fn nearby(p: V) -> Option<&'static Site> {
    SITES.iter().find(|s| {
        let d = (p - s.p.as_vec3()).abs();
        match s.kind {
            Village => d.y < 14. && d.x.max(d.z) < 17.,
            Crossing => d.x < 16. && d.z < 5. && d.y < 6.,
            _ => d.x.max(d.z) < 9. && d.y < if s.cave() { 6. } else { 13. },
        }
    })
}
impl Site {
    fn cave(self) -> bool {
        self.biome.band() == "Cave"
    }
    fn wet(self) -> bool {
        matches!(self.biome, Marsh | Bottomland | River)
    }
    fn dry(self) -> bool {
        matches!(self.biome, Desert | Sage | RedCliffs | Pinyon)
    }
    fn cold(self) -> bool {
        matches!(self.biome, Subalpine | Alpine | Summit)
    }
    fn timber(self) -> usize {
        LOG + match self.biome {
            Marsh | River => 8,
            Bottomland => 7,
            Oak => 3,
            Aspen => 4,
            Desert | RedCliffs => 2,
            Sage | Pinyon => 1,
            Subalpine => 5,
            Alpine | Summit => 9,
            PineForest => 6,
            _ => 0,
        }
    }
    fn wall(self) -> usize {
        match self.biome {
            Desert => COCONINO,
            RedCliffs => SUPAI,
            Sage => CLAY,
            Pinyon => TAPEATS,
            Aspen => BIRCHEND,
            Oak | Meadow => KAIBAB,
            Alpine | Summit => BRICKS,
            Subalpine => MUAV,
            _ => PLANKS,
        }
    }
    fn roof(self) -> usize {
        match self.biome {
            Summit | Alpine => SNOW,
            Desert | RedCliffs | Meadow => CLAY,
            Oak | Pinyon => REDWALL,
            Aspen => ANGEL,
            Marsh | Bottomland => LOG + 2,
            _ => VISHNU,
        }
    }
}

// Stamp once into a sparse, immutable per-chunk overlay. The normal World
// installation step applies the player's edits last, including mined air.
type Plan = Grid<Vec<(usize, u8)>>;
pub fn apply(key: I, data: &mut Voxels) {
    static MAP: OnceLock<Plan> = OnceLock::new();
    let map = MAP.get_or_init(|| {
        let mut plan = Plan::new();
        for &site in SITES {
            let mut b = Build {
                site,
                plan: &mut plan,
            };
            if site.kind == Village {
                b.village()
            } else {
                b.landmark()
            }
        }
        plan
    });
    if let Some(blocks) = map.get(&key) {
        for &(i, b) in blocks {
            data[i] = b
        }
    }
}

struct Build<'a> {
    site: Site,
    plan: &'a mut Plan,
}
impl Build<'_> {
    fn put(&mut self, x: i32, y: i32, z: i32, b: usize) {
        let p = self.site.p + i3(x, y, z);
        self.plan
            .entry(cube(p))
            .or_default()
            .push((idx(p), b as u8));
    }
    fn post(&mut self, x: i32, z: i32, lo: i32, hi: i32, b: usize) {
        for y in lo..=hi {
            self.put(x, y, z, b)
        }
    }
    fn floor(&mut self, x: i32, z: i32, surface: usize) {
        let s = self.site;
        let h = terrain(s.p.x + x, s.p.z + z).h - s.p.y;
        if s.cave() {
            self.post(x, z, 0, 4, AIR);
            self.post(x, z, -2, -1, surface);
            return;
        }
        self.post(x, z, 0, (h + 14).max(12), AIR);
        if s.wet() || s.kind == Crossing {
            if x % 3 == 0 && z % 3 == 0 {
                self.post(x, z, h.min(-2), -2, s.timber())
            }
        } else {
            self.post(x, z, h.min(-2), -2, if s.dry() { TAPEATS } else { BRICKS });
        }
        self.put(x, -1, z, surface);
    }
    // Door faces local +Z. Rotate the whole building into the plaza.
    fn house(&mut self, cx: i32, cz: i32, turn: i32) {
        let s = self.site;
        let beam = s.timber();
        let mut block = |x: i32, y: i32, z: i32, b| {
            let (u, v) = match turn {
                1 => (z, -x),
                -1 => (-z, x),
                _ => (x, z),
            };
            self.put(cx + u, y, cz + v, b)
        };
        let high = if turn == 0 { 4 } else { 3 };
        for x in -3i32..=3 {
            for z in -3i32..=3 {
                block(x, -1, z, PLANKS);
                if x.abs() != 3 && z.abs() != 3 {
                    continue;
                }
                for y in 0..=high {
                    let post = (x.abs() == 3 && z.abs() == 3) || (z == 3 && x.abs() == 1);
                    let window = if x.abs() == 3 {
                        z.abs() <= 1
                    } else {
                        x.abs() == 2
                    };
                    let b = if z == 3 && x == 0 && y < 3 {
                        AIR
                    } else if post || y == high {
                        beam
                    } else if window && (y == 1 || y == 2) {
                        AIR
                    } else if y == 0 {
                        BRICKS
                    } else {
                        s.wall()
                    };
                    block(x, y, z, b)
                }
            }
        }
        for x in -4i32..=4 {
            let rise = if s.dry() {
                0
            } else if s.cold() {
                4 - x.abs()
            } else {
                (4 - x.abs()) / 2
            };
            for z in -4i32..=4 {
                if z.abs() == 3 && x.abs() <= 3 {
                    for y in 1..=rise {
                        block(x, high + y, z, if x == 0 { beam } else { s.wall() })
                    }
                }
                block(
                    x,
                    high + 1 + rise,
                    z,
                    if z.abs() == 4 { beam } else { s.roof() },
                );
                if s.dry() && (x.abs() == 3 || z.abs() == 3) && x.abs().max(z.abs()) == 3 {
                    block(
                        x,
                        high + 2,
                        z,
                        if (x + z) % 2 == 0 { s.wall() } else { s.roof() },
                    )
                }
            }
        }
        if s.dry() && turn == 0 {
            // Open wind tower above the central adobe hall.
            for x in 0..=2 {
                for z in -1..=1 {
                    if x != 1 && z != 0 {
                        for y in 2..=4 {
                            block(x, high + y, z, s.wall())
                        }
                    }
                    block(x, high + 5, z, s.roof());
                }
            }
        } else if s.cold() {
            // Deep eaves and a timber brace in the gable.
            for x in -2i32..=2 {
                block(x, high + 1, 4, beam);
            }
            block(0, high + 2, 4, CRYSTAL);
        } else if s.wet() {
            for x in -3..=3 {
                block(x, high, 4, beam)
            }
            for x in [-3, 3] {
                for y in 0..high {
                    block(x, y, 4, beam)
                }
            }
        }
        for a in [-2, 2] {
            block(a, 0, 4, if s.wet() { PLANKS } else { CLAY });
            block(
                a,
                1,
                4,
                BLOOM
                    + if s.dry() {
                        10
                    } else if s.cold() {
                        8
                    } else {
                        2
                    },
            );
        }
        for y in 0..=high + 3 {
            block(-2, y, -2, BRICKS)
        }
        block(-2, high + 4, -2, REDWALL);
        for x in 0..=2 {
            block(x, 0, -2, PLANKS)
        }
        block(2, 1, -2, CRYSTAL);
        block(-2, 0, 1, beam);
        block(-2, 0, 2, beam);
    }
    fn village(&mut self) {
        let s = self.site;
        for x in -12i32..=12 {
            for z in -12i32..=11 {
                let r = x.abs() + z.abs();
                if r > 17 && (z < 0 || x.abs() > 9) {
                    continue;
                }
                let path = x.abs() <= 1 || z.abs() <= 1 || r <= 5;
                let top = if s.wet() {
                    PLANKS
                } else if path {
                    if s.dry() { KAIBAB } else { BRICKS }
                } else if s.cold() {
                    SNOW
                } else if s.dry() {
                    SAND
                } else {
                    GRASS
                };
                self.floor(x, z, top);
            }
        }
        self.house(0, -8, 0);
        self.house(-8, 0, 1);
        self.house(8, 0, -1);
        // Covered well with a shallow basin.
        for x in -1i32..=1 {
            for z in -1i32..=1 {
                self.put(x, 0, z, if x == 0 && z == 0 { WATER } else { BRICKS });
                self.put(x, 4, z, s.roof());
            }
        }
        for x in [-1, 1] {
            self.post(x, 0, 1, 3, s.timber());
        }
        // Striped trading awning and produce counter.
        for x in 4..=9 {
            for z in 6..=9 {
                if [4, 9].contains(&x) && [6, 9].contains(&z) {
                    self.post(x, z, 0, 2, s.timber())
                }
                if z == 6 {
                    self.put(x, 0, z, PLANKS)
                }
                self.put(
                    x,
                    if z == 7 || z == 8 { 4 } else { 3 },
                    z,
                    if x % 2 == 0 { KAIBAB } else { CLAY },
                );
            }
        }
        for x in 5..=8 {
            self.put(x, 1, 6, BLOOM + (x as usize % 8))
        }
        // Lined raised beds, fed by a single open irrigation trench.
        for x in -9..=-4 {
            for z in 6..=10 {
                if x == -9 || x == -4 || z == 6 || z == 10 {
                    self.put(x, 0, z, s.timber())
                } else if x == -7 {
                    self.put(x, 0, z, WATER)
                } else {
                    self.put(x, 0, z, SOIL);
                    self.put(
                        x,
                        1,
                        z,
                        if s.dry() {
                            BLOOM + 10
                        } else {
                            BLOOM + ((z + x).unsigned_abs() as usize % 9)
                        },
                    )
                }
            }
        }
        // Frame the main entrance with local timber and a different skyline per region.
        if s.dry() {
            for x in -3i32..=3 {
                self.put(x, 4 - x.abs() / 2, 9, KAIBAB);
            }
            for x in [-3, 3] {
                self.put(x, 2, 9, CLAY);
            }
        } else if s.cold() {
            for x in -4i32..=4 {
                self.put(x, 4, 9, s.timber());
                self.put(x, 5, 9, SNOW);
            }
        }
        for x in [-3, 3] {
            self.post(x, 9, 0, 2, s.timber());
            if !s.dry() {
                self.put(x, 3, 9, if s.cold() { s.timber() } else { CRYSTAL });
            }
        }
        // Four graded approaches climb at most one block per step.
        for (dx, dz, start) in [(0, 1, 12), (0, -1, 13), (1, 0, 13), (-1, 0, 13)] {
            let mut level = -1;
            for d in start..=start + 14 {
                let h = terrain(s.p.x + dx * d, s.p.z + dz * d).h - s.p.y;
                level += (h - level).signum();
                if s.p.y + level < 0 {
                    break;
                }
                for w in -1..=1 {
                    let (x, z) = (d * dx + w * dz, d * dz + w * dx);
                    let ground = terrain(s.p.x + x, s.p.z + z).h - s.p.y;
                    self.post(
                        x,
                        z,
                        ground.min(level),
                        level,
                        if s.wet() { PLANKS } else { BRICKS },
                    );
                    self.post(x, z, level + 1, (ground + 1).max(level + 3), AIR);
                }
                if h == level {
                    break;
                }
            }
        }
    }
    fn landmark(&mut self) {
        let s = self.site;
        let beam = s.timber();
        if s.kind == Crossing {
            for dir in [-1, 1] {
                for d in 0..=32 {
                    let x = d * dir;
                    let h = terrain(s.p.x + x, s.p.z).h;
                    for z in -2i32..=2 {
                        self.floor(x, z, PLANKS);
                        if z.abs() == 2 {
                            self.put(x, 0, z, beam);
                            if d % 5 == 0 {
                                self.post(x, z, -10, 1, beam);
                                self.put(x, 2, z, CRYSTAL);
                            }
                        }
                    }
                    if h >= 0 {
                        break;
                    }
                }
            }
            return;
        }
        for x in -5i32..=5 {
            for z in -5i32..=5 {
                if x.abs() + z.abs() < 10 {
                    self.floor(
                        x,
                        z,
                        match s.kind {
                            Garden => MOSS,
                            Camp => TALUS,
                            Vault => VISHNU,
                            Mine => TAPEATS,
                            _ if s.wet() => PLANKS,
                            _ => BRICKS,
                        },
                    )
                }
            }
        }
        match s.kind {
            Lodge => self.house(0, 0, 0),
            Watch | Mill => {
                for x in -2i32..=2 {
                    for z in -2i32..=2 {
                        if x.abs() == 2 && z.abs() == 2 {
                            self.post(x, z, 0, 8, beam);
                        }
                        if s.kind == Mill && (x.abs() == 2 || z.abs() == 2) && !(x == 0 && z == 2) {
                            self.post(x, z, 0, 5, s.wall());
                        }
                        self.put(x, 6, z, PLANKS);
                        self.put(x, 9, z, s.roof());
                    }
                }
                for i in -3..=3 {
                    for j in [-3, 3] {
                        self.put(i, 9, j, beam);
                        self.put(j, 9, i, beam)
                    }
                }
                if s.kind == Mill {
                    for k in 1..=4 {
                        for (x, y) in [(k, k), (-k, k), (k, -k), (-k, -k)] {
                            self.put(x, 6 + y, 4, beam);
                            self.put(x + y.signum(), 6 + y, 4, KAIBAB);
                        }
                    }
                    self.post(0, 3, 6, 6, beam);
                    self.put(0, 6, 4, CLAY);
                } else {
                    for (i, (x, z)) in [(-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1), (1, 0)]
                        .into_iter()
                        .enumerate()
                    {
                        self.put(x, i as i32, z, PLANKS);
                        if i >= 3 {
                            self.put(x, 6, z, AIR);
                        }
                    }
                    self.put(0, 7, 0, CRYSTAL);
                }
            }
            Camp => {
                for x in -4i32..=0 {
                    for z in -3..=0 {
                        self.put(x, 2 - (x + 2).abs(), z, if z == 0 { beam } else { CLAY });
                    }
                }
                self.put(2, 0, 1, BRICKS);
                self.put(2, 1, 1, CRYSTAL);
                for x in 1..=3 {
                    self.put(x, 0, -2, beam)
                }
            }
            Garden => {
                for x in [-4i32, -3, 3, 4] {
                    for z in -3..=3 {
                        self.put(
                            x,
                            0,
                            z,
                            if s.cave() {
                                if z % 2 == 0 { FERN } else { FUNGUS }
                            } else {
                                BLOOM + (x + z).unsigned_abs() as usize % 10
                            },
                        )
                    }
                }
                for x in [-2, 2] {
                    self.post(x, -2, 0, 2, beam)
                }
                for x in -2..=2 {
                    self.put(x, 3, -2, beam);
                    self.put(x, 4, -2, MOSS)
                }
                for z in -1..=1 {
                    self.put(0, -1, z, WATER)
                }
            }
            Mine => {
                for z in [-4, 0, 3] {
                    for x in [-2, 2] {
                        self.post(x, z, 0, 2, beam)
                    }
                    for x in -2..=2 {
                        self.put(x, 3, z, beam)
                    }
                }
                for z in -4..=4 {
                    for x in [-1, 1] {
                        self.put(x, -1, z, PLANKS)
                    }
                }
                for x in 2..=3 {
                    self.put(x, 0, -2, ORE + if s.biome == Deep { 4 } else { 19 });
                }
                self.put(-3, 0, 1, CRYSTAL);
            }
            Ruin | Vault | Observatory => {
                let stone = if s.kind == Vault {
                    ANGEL
                } else if s.kind == Observatory {
                    MUAV
                } else {
                    REDWALL
                };
                for (x, z) in [(-3, -3), (0, -3), (3, -3), (-3, 0), (3, 0), (-3, 3), (3, 3)] {
                    let h = if s.kind == Ruin && z >= 0 {
                        if x < 0 { 1 } else { 2 }
                    } else {
                        3
                    };
                    self.post(x, z, 0, h - 1, stone);
                    self.put(x, h, z, KAIBAB);
                    if s.kind != Ruin {
                        self.put(x, h + 1, z, CRYSTAL);
                    }
                }
                for x in -3..=3 {
                    self.put(x, 3, -3, KAIBAB)
                }
                if s.kind == Observatory {
                    for x in -2i32..=2 {
                        self.put(x, 5 - x.abs(), 0, BRICKS);
                    }
                    for x in [-2, 2] {
                        self.post(x, 0, 0, 3, BRICKS)
                    }
                }
                self.put(0, 0, 0, stone);
                self.put(0, 1, 0, CRYSTAL);
            }
            _ => unreachable!(),
        }
    }
}
impl Game {
    pub fn place_action(&mut self, index: usize, visit: bool) {
        let site = SITES[index];
        if visit && !self.pack.creative {
            self.note("Creative mode required for travel");
            return;
        }
        let mut p = site.p;
        if visit {
            let distance = match site.kind {
                Village => 7,
                Crossing => 0,
                _ => 4,
            };
            // The town square can straddle the shoreline or a change in elevation.
            // Prefer an open spot on the named side of the biome boundary.
            let approaches = [0, -1, 1, -2, 2, -3, 3]
                .into_iter()
                .flat_map(|x| (2..=distance).rev().map(move |z| site.p + i3(x, 0, z)));
            let fallback = [0, -1, 1, -2, 2, -3, 3]
                .into_iter()
                .flat_map(|offset| (0..4).map(move |up| site.p + i3(offset, up, distance)));
            let Some(arrival) = approaches
                .filter(|&v| crate::climate::local(v, 0).0 == site.biome)
                .chain(fallback)
                .find(|&v| {
                    solid(self.world.at(v - I::Y))
                        && !self.blocked(v.as_vec3() + v3(0.5, 0.002, 0.5))
                        && !matches!(self.world.at(v), LAVA | WATER)
                })
            else {
                self.note("The approach is blocked");
                return;
            };
            p = arrival;
            self.pos = p.as_vec3() + v3(0.5, 0.002, 0.5);
            self.vel = 0.;
            self.pose.fall = Default::default();
            self.grounded = false;
            self.flying = true;
            self.eco.riding = None;
            self.yaw = if site.kind == Crossing {
                std::f32::consts::FRAC_PI_2
            } else {
                ((site.p.x - p.x) as f32).atan2((p.z - site.p.z) as f32)
            };
            self.pitch = -0.08;
            self.tick_residents(0.);
        }
        self.note(format!(
            "{}   /   X {}   Y {}   Z {}",
            site.name, p.x, p.y, p.z
        ));
        self.ttl = 10.;
    }
}
