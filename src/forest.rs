use crate::content::plant;
use crate::{
    climate::Biome::{self, *},
    content::Material,
    ids::*,
    world::*,
};
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq)]
pub enum Habit {
    Spire,
    Tiered,
    Spreading,
    Columnar,
    Weeping,
    Windblown,
}
use Habit::*;
pub struct Species {
    pub name: &'static str,
    pub habit: Habit,
    pub bark: u32,
    pub green: u32,
    height: i32,
    radius: f32,
}
const fn tree(
    name: &'static str,
    habit: Habit,
    bark: u32,
    green: u32,
    height: i32,
    radius: f32,
) -> Species {
    Species {
        name,
        habit,
        bark,
        green,
        height,
        radius,
    }
}
pub static TREES: [Species; 10] = [
    tree("Ponderosa pine", Tiered, 0x96562e, 0x4f813f, 10, 2.56),
    tree("Pinyon pine", Spreading, 0x6e4430, 0x64854b, 5, 2.47),
    tree("Utah juniper", Windblown, 0x986748, 0x527d68, 4, 2.26),
    tree("Gambel oak", Spreading, 0x624532, 0x7f9f36, 6, 3.12),
    tree("Quaking aspen", Columnar, 0xe1d8ba, 0xdab636, 9, 1.92),
    tree("Engelmann spruce", Spire, 0x614037, 0x337065, 10, 2.46),
    tree("Douglas fir", Spire, 0x714531, 0x266343, 12, 2.94),
    tree("Fremont cottonwood", Spreading, 0x735947, 0x74af48, 8, 3.44),
    tree("Goodding willow", Weeping, 0x755a38, 0x8da748, 6, 3.08),
    tree("Bristlecone pine", Windblown, 0xbb925e, 0x618355, 5, 2.24),
];
pub fn material(id: usize) -> &'static Material {
    static LIST: OnceLock<Vec<Material>> = OnceLock::new();
    &LIST.get_or_init(|| {
        let mut v = vec![];
        let mut add = |name: String, rgb, best: &str, hardness, required| {
            v.push(Material {
                name,
                rgb,
                best: best.into(),
                hardness,
                required,
                ..Default::default()
            })
        };
        for s in &TREES {
            add(format!("{} log", s.name), s.bark, "Chop", 1.68, 0)
        }
        for s in &TREES {
            add(format!("{} foliage", s.name), s.green, "Chop", 0.32, 0)
        }
        add("Packed snow".into(), 0xe2f2ff, "Dig", 0.45, 0);
        add("Mountain scree".into(), 0x777579, "Dig", 1.1, 0);
        add("Mossy earth".into(), 0x477734, "Dig", 0.65, 0);
        add("Stalagmite".into(), 0xdac5a1, "Pick", 1.1, 1);
        add("Stalactite".into(), 0xe9d7a6, "Pick", 1.1, 1);
        add("Quartz cluster".into(), 0x99dbea, "Pick", 1.8, 1);
        add("Cave fern".into(), 0x70a439, "", 0.22, 0);
        add("Bonnet fungus".into(), 0xf2a956, "", 0.22, 0);
        v
    })[id - LOG]
}
fn stand(region: Biome, r: f32) -> (f32, usize) {
    match region {
        Bottomland => (0.51, if r < 0.48 { 8 } else { 7 }),
        Marsh => (0.27, 8),
        Oak => (0.67, if r < 0.8 { 3 } else { 7 }),
        Meadow => (0.14, if r < 0.52 { 3 } else { 0 }),
        Desert | Sage => (0.083, 2),
        Pinyon => (0.43, if r < 0.56 { 1 } else { 2 }),
        PineForest => (0.66, if r < 0.66 { 0 } else { 6 }),
        Aspen => (0.86, if r < 0.84 { 4 } else { 6 }),
        Subalpine => (
            0.52,
            if r < 0.72 {
                5
            } else if r < 0.92 {
                6
            } else {
                9
            },
        ),
        Alpine => (0.083, 9),
        _ => (0., 0),
    }
}
// Every chunk visits the same jittered planting sites in the same order.
// The maximum branch reach and tree height bound the apron, even across Y seams.
pub fn grow(o: I, data: &mut Voxels) {
    let key = cube(o);
    for j in (o.z - 4).div_euclid(5)..=(o.z + 19).div_euclid(5) {
        for i in (o.x - 4).div_euclid(5)..=(o.x + 19).div_euclid(5) {
            let x = i * 5 + (rnd(i, j, 701) * 5.) as i32;
            let z = j * 5 + (rnd(i, j, 702) * 5.) as i32;
            if ((x - 17) as f32).hypot((z - 2) as f32) < 8.
                || (x > -7 && x < 24 && z > -23 && z < 4)
            {
                continue;
            }
            let c = terrain(x, z);
            if c.h >= o.y + 16 || c.h + 19 < o.y || c.top != GRASS {
                continue;
            }
            let (frequency, k) = stand(c.land.region, rnd(i, j, 705));
            if rnd(i, j, 703)
                > frequency * (0.73 + 0.54 * noise(x as f32 * 0.054, z as f32 * 0.054, 719))
            {
                continue;
            }
            // Suppress the entire tree across all chunks if its root is on a building site.
            if crate::sites::reserved(x, z) {
                continue;
            }
            let s = &TREES[k];
            let h = s.height + (rnd(i, j, 710) * 4.) as i32;
            let lean = if s.habit == Windblown {
                if i % 2 == 0 { 1 } else { -1 }
            } else {
                0
            };
            let mut put = |dx: i32, dy: i32, dz: i32, id: usize| {
                let p = i3(x + dx, c.h + dy, z + dz);
                if cube(p) != key {
                    return;
                }
                let old = data[idx(p)] as usize;
                if old == AIR || plant(old) || canopy(old) {
                    data[idx(p)] = id as u8;
                }
            };
            for y in 1..=h {
                put(if y >= h / 2 + 1 { lean } else { 0 }, y, 0, LOG + k);
                if lean != 0 && y == h / 2 {
                    put(lean, y, 0, LOG + k);
                }
            }
            if matches!(s.habit, Spreading | Windblown | Weeping) {
                for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let y = h - 2 + (rnd(x + dx, z + dz, 707) * 2.) as i32;
                    put(lean + dx, y, dz, LOG + k);
                    put(lean + dx, y + 1, dz, LOG + k);
                }
            }
            let start = match s.habit {
                Tiered => h / 2,
                Spire => 2,
                Columnar => 3,
                _ => h - 2,
            };
            for y in start..=h + 2 {
                let down = h + 2 - y;
                let r = match s.habit {
                    Tiered | Spire => {
                        (0.39 + s.radius * (down as f32 / (h + 2 - start) as f32).powf(0.71))
                            * if down % 3 == 0 { 0.68 } else { 1. }
                    }
                    Columnar => {
                        s.radius
                            * if down == 0 {
                                0.44
                            } else if down == 1 || y == start {
                                0.74
                            } else {
                                1.
                            }
                    }
                    _ => s.radius * [0.47, 0.87, 1., 0.96, 0.68][down as usize],
                };
                for dz in -4i32..=4 {
                    for dx in -4i32..=4 {
                        let d = ((dx - lean) as f32).hypot(dz as f32);
                        let edge = r + 0.79 * (rnd(x + dx, z + dz, y + 732) - 0.5);
                        if d > edge || (d > 1. && rnd(x + dx, z + dz, y + 731) < 0.09) {
                            continue;
                        }
                        put(dx, y, dz, LEAF + k);
                        if s.habit == Weeping
                            && down == 3
                            && d > 2.1
                            && rnd(x + dx, z + dz, 712) < 0.44
                        {
                            for n in 1..=1 + (rnd(x + dx, z + dz, 713) * 3.) as i32 {
                                put(dx, y - n, dz, LEAF + k);
                            }
                        }
                    }
                }
            }
        }
    }
}
