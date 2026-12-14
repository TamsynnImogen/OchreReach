use crate::{
    climate::{Biome::*, Land},
    content::*,
    ids::*,
};
pub use glam::{IVec3 as I, Vec3 as V, ivec3 as i3, vec3 as v3};
use std::collections::HashMap;
pub type Grid<T> = HashMap<I, T>;
pub type Voxels = [u8; 4096];
pub type Edits = Grid<HashMap<usize, u8>>;
pub fn cell(v: V) -> I {
    v.floor().as_ivec3()
}
pub fn cube(p: I) -> I {
    p >> 4i32
}
pub fn idx(p: I) -> usize {
    ((p.x & 15) + 16 * (p.z & 15) + 256 * (p.y & 15)) as usize
}
pub fn rnd(x: i32, z: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(1597334677)
        ^ (y as u32).wrapping_mul(3812015801)
        ^ (z as u32).wrapping_mul(2798796415)
        ^ 0xad83bf63;
    h = (h ^ (h >> 16)).wrapping_mul(0x7feb352d);
    h = (h ^ (h >> 15)).wrapping_mul(0x846ca68b);
    ((h ^ (h >> 16)) >> 8) as f32 / 16777216.
}
fn mix(a: f32, b: f32, f: f32) -> f32 {
    a + (b - a) * f
}
fn curve(a: f32) -> f32 {
    a * a * (3. - 2. * a)
}
pub fn ramp(a: f32, b: f32, x: f32) -> f32 {
    curve(((x - a) / (b - a)).clamp(0., 1.))
}
pub(crate) fn noise(x: f32, z: f32, k: i32) -> f32 {
    let (i, j) = (x.floor() as i32, z.floor() as i32);
    let (u, v) = (curve(x - i as f32), curve(z - j as f32));
    mix(
        mix(rnd(i, j, k), rnd(i + 1, j, k), u),
        mix(rnd(i, j + 1, k), rnd(i + 1, j + 1, k), u),
        v,
    )
}
pub fn datum(x: i32, z: i32) -> i32 {
    let (x, z) = (x as f32, z as f32);
    (5. * noise(x * 0.013, z * 0.013, 17) - 2.5 + 2. * (x * 0.022 + z * 0.012).sin()).floor() as i32
}
pub fn bed(y: i32, shift: i32) -> usize {
    (KAIBAB..VISHNU)
        .find(|&b| y - shift >= mat(b).base)
        .unwrap_or(VISHNU)
}
pub struct Column {
    pub h: i32,
    pub shift: i32,
    pub land: Land,
    cover: i32,
    pub top: usize,
    flower: usize,
}
pub fn terrain(i: i32, j: i32) -> Column {
    let mut c = canyon(i, j);
    let land = Land::sample(i, j, c.h, rock(c.top));
    c.h += land.lift;
    c.shift += land.lift * 2 / 3;
    c.land = land;
    let patch = noise(i as f32 * 0.11, j as f32 * 0.11, 610);
    if land.lift > 3 {
        c.cover = 2;
        c.top = match land.region {
            Summit if patch > 0.13 => SNOW,
            Summit => TALUS,
            Alpine if patch > 0.76 => SNOW,
            Alpine if patch < 0.4 => TALUS,
            _ if patch < 0.14 => TALUS,
            _ => GRASS,
        };
        if c.top != GRASS {
            c.flower = AIR;
        }
    } else if land.region == Desert && patch < 0.55 {
        c.top = SOIL + 1;
        c.flower = AIR;
    } else if matches!(land.region, Marsh | Bottomland) && c.h > 0 {
        c.top = GRASS;
    }
    c
}
fn canyon(i: i32, j: i32) -> Column {
    let (x, z) = (i as f32, j as f32);
    let across = x - 13. * (z * 0.057).sin() - 7. * (z * 0.029).sin();
    let warp = ramp(87., 170., across.abs()) * 95. * (noise(0.0037 * x, 0.0052 * z, 205) - 0.5);
    let rem = (across + warp).abs() % 286.;
    let d = rem.min(286. - rem);
    let w = noise(x * 0.042, z * 0.042, 32);
    let t = noise(x * 0.105, z * 0.105, 42);
    let l = noise(x * 0.015, z * 0.015, 9);
    let bank = d + w * 5. + t * 2. - 3.;
    let f = bank + 16. * (l - 0.45) + 7. * (w - 0.5);
    let mut h = -4.
        + 5. * ramp(5., 12., bank)
        + 0.23 * (bank.min(65.) - 11.).max(0.)
        + 6. * ramp(15., 25., f)
        + 13. * ramp(32., 35., f)
        + 5. * ramp(36., 48., f)
        + 10. * ramp(48., 51., f)
        + 6. * (w - 0.45)
        + 2. * (t - 0.5);
    h = h.min(37. + 7. * l + 4. * w);
    let mesa = noise(x * 0.033, z * 0.033, 53);
    h += ramp(14., 25., bank) * ramp(0.62, 0.73, mesa) * (32. + 8. * l - h).max(0.);
    let q = ((x - 19.) * 0.95).hypot(z - 2.);
    let y = mix(h, 9. + 0.65 * t + 1.3 * w, ramp(11., 4., q)).floor() as i32;
    let bare = y > 2
        && ((f > 29. && f < 37.)
            || (f > 47. && f < 53.)
            || (mesa > 0.62 && mesa < 0.73 && bank > 20.)
            || (f > 19. && f < 32. && w < 0.56)
            || w < 0.19)
        && q > 9.;
    let shift = datum(i, j);
    let top = if y <= 1 {
        SAND
    } else if bare {
        bed(y, shift)
    } else {
        GRASS
    };
    let r = rnd(i, j, 7);
    let flower = if top != GRASS {
        AIR
    } else if (13..17).contains(&i) && (-2..5).contains(&j) && r < 0.56 {
        if r < 0.16 {
            POPPY
        } else if r < 0.24 {
            LUPINE
        } else {
            TUFT
        }
    } else if r < 0.027 {
        if noise(0.13 * x, 0.13 * z, 66) > 0.52 {
            LUPINE
        } else {
            POPPY
        }
    } else if r < 0.046 {
        SUNFLOWER
    } else if r < 0.31 {
        TUFT
    } else {
        AIR
    };
    Column {
        land: Default::default(),
        h: y,
        shift,
        cover: if bare { 0 } else { 1 + (t * 2.) as i32 },
        top,
        flower,
    }
}
fn cave(x: f32, y: i32, z: f32, b: usize) -> bool {
    let j = y >> 3;
    let v = curve((y & 7) as f32 * 0.125);
    let a = mix(
        noise(0.064 * x, 0.064 * z, j + 137),
        noise(0.064 * x, 0.064 * z, j + 138),
        v,
    ) - 0.51;
    if a.abs() > 0.152 {
        return false;
    }
    let threshold = match b {
        REDWALL | MUAV | KAIBAB => 0.023,
        ANGEL | HERMIT => 0.009,
        _ => 0.016,
    };
    let k = mix(
        noise(0.052 * z, 0.052 * x, j - 238),
        noise(0.052 * z, 0.052 * x, j - 237),
        v,
    ) - 0.5;
    a * a + k * k < threshold
}
pub(crate) fn hollow(c: &Column, x: i32, y: i32, z: i32, modern: bool) -> bool {
    let dep = c.h - y;
    if !(dep > 3 || (c.cover == 0 && y > 4)) || (dep <= 6 && c.h <= 3) {
        return false;
    }
    let stone = bed(y, c.shift);
    if cave(x as f32, y, z as f32, stone) {
        return true;
    }
    if !modern || dep < 8 {
        return false;
    }
    // Winding, gently sloping halls link the more vertical erosion tunnels.
    let (u, v) = (x as f32, z as f32);
    let offset = 12. * noise(u * 0.017, v * 0.017, 623) + 5. * noise(u * 0.045, v * 0.045, 624);
    let band = (y as f32 + offset + 4.).rem_euclid(26.);
    let d = band.min(26. - band);
    if d > 5. {
        return false;
    }
    let axis = (noise(
        u * 0.024,
        v * 0.024,
        639 + ((y as f32 + offset + 17.) / 26.).floor() as i32,
    ) - 0.5)
        .abs();
    let (radius, height) = match c.land.cave(y, stone) {
        Grotto => (0.173, 3.7),
        Dripstone => (0.143, 5.),
        Crystal => (0.18, 4.4),
        RedCaves => (0.22, 2.6),
        _ => (0.09, 4.7),
    };
    (axis / radius).powi(2) + (d / height).powi(2) < 1.
}
fn legacy_trees(o: I, data: &mut Voxels) {
    for j in ((o.z - 3) >> 2)..=((o.z + 18) >> 2) {
        for i in ((o.x - 3) >> 2)..=((o.x + 18) >> 2) {
            let x = i * 4 + (rnd(i, j, 8) * 3.) as i32;
            let z = j * 4 + (rnd(i, j, 9) * 3.) as i32;
            if (z < 4 && z > -23 && x < 24 && x > -7)
                || ((x - 19) as f32).hypot(z as f32) < 6.
                || rnd(i, j, 77) > 0.09 + 0.49 * noise(x as f32 * 0.05, z as f32 * 0.05, 80)
            {
                continue;
            }
            let col = canyon(x, z);
            if col.top != GRASS || col.h >= o.y + 16 || col.h + 14 < o.y {
                continue;
            }
            let gold = rnd(x, z, 2) < 0.24;
            let height = if gold {
                5 + (rnd(x, z, 6) * 3.) as i32
            } else {
                6 + (rnd(x, z, 6) * 6.) as i32
            };
            let mut put = |a, h, b, id| {
                let p = i3(x + a, col.h + h, z + b);
                if cube(p) == cube(o) {
                    let old = data[idx(p)] as usize;
                    if !solid(old) || matches!(old, GOLD | NEEDLES) {
                        data[idx(p)] = id as u8;
                    }
                }
            };
            for h in 1..=height {
                put(0, h, 0, if gold { BIRCH } else { PINE })
            }
            for h in (3..=height + 2).rev() {
                let k = height + 2 - h;
                if gold && k > 4 {
                    break;
                }
                let radius = if gold {
                    if k == 0 || k == 4 { 1.38 } else { 2.48 }
                } else if k == 0 {
                    0.45
                } else {
                    (0.98 + 0.18 * k as f32 + if k % 3 == 2 { 0.68 } else { -0.16 }).min(2.95)
                };
                for a in -3..=3 {
                    for b in -3..=3 {
                        if (a as f32).hypot(b as f32) < radius + 0.56 * (rnd(x + a, z + b, h) - 0.5)
                        {
                            put(a, h, b, if gold { GOLD } else { NEEDLES })
                        }
                    }
                }
            }
        }
    }
}
pub fn generate(key: I) -> Box<Voxels> {
    let mut data = layers(key, true);
    crate::sites::apply(key, &mut data);
    data
}
fn layers(key: I, ecology: bool) -> Box<Voxels> {
    let o = key * 16;
    let mut data = Box::new([0; 4096]);
    if o.y >= if ecology { 160 } else { 64 } {
        return data;
    }
    for z in o.z..o.z + 16 {
        for x in o.x..o.x + 16 {
            let c = if ecology { terrain(x, z) } else { canyon(x, z) };
            if o.y > c.h.max(0) + 1 {
                continue;
            }
            let profile = ecology.then(|| crate::ecology::Profile::new(x, z, c.h, c.land.soil()));
            let air: [bool; 18] =
                std::array::from_fn(|i| hollow(&c, x, o.y + i as i32 - 1, z, ecology));
            for y in o.y..o.y + 16 {
                let n = (y - o.y + 1) as usize;
                let dep = c.h - y;
                let b = if dep >= 0 {
                    let layer = bed(y, c.shift);
                    if air[n] {
                        if ecology && dep >= 5 {
                            let p = i3(x, y, z);
                            let region = c.land.cave(y, layer);
                            let r = rnd(x, z, y + 617);
                            if r < 0.37 && !air[n - 1] {
                                data[idx(p)] = match region {
                                    Grotto if r < 0.26 => FERN,
                                    Grotto => FUNGUS,
                                    Dripstone if r < 0.18 => SPIRE,
                                    Crystal if r < 0.27 => CRYSTAL,
                                    Deep if r < 0.06 => CRYSTAL,
                                    RedCaves if r < 0.09 => FUNGUS,
                                    _ => AIR,
                                } as u8;
                            } else if region == Dripstone && r > 0.73 && !air[n + 1] {
                                data[idx(p)] = PENDANT as u8;
                            }
                        }
                        continue;
                    }
                    if ecology && dep > 5 && rnd(x, z, y + 567) < 0.64 && air[n + 1] {
                        match c.land.cave(y + 1, bed(y + 1, c.shift)) {
                            Grotto => MOSS,
                            Deep => TALUS,
                            Crystal if rnd(x, z, 44) < 0.19 => ORE + 16,
                            RedCaves if rnd(x, z, 44) < 0.15 => ORE + 4,
                            Dripstone if rnd(x, z, 44) < 0.19 => ORE + 19,
                            _ => layer,
                        }
                    } else if dep == 0 {
                        c.top
                    } else if dep <= c.cover {
                        match c.top {
                            SAND => SAND,
                            SNOW | TALUS => TALUS,
                            _ => LOAM,
                        }
                    } else {
                        layer
                    }
                } else if y < 0 {
                    WATER
                } else if dep == -1 {
                    c.flower
                } else {
                    AIR
                };
                let p = i3(x, y, z);
                let mut id = profile.as_ref().map_or(b, |s| s.apply(p, dep, b));
                if ecology && dep == -1 && c.top == GRASS {
                    let r = rnd(x, z, 83);
                    id = match c.land.region {
                        Marsh if r < 0.32 => BLOOM + 9,
                        Desert if r < 0.067 => BLOOM + 10,
                        Desert | Sage if r < 0.12 => BLOOM + 7,
                        Alpine if r < 0.12 => BLOOM + 8,
                        Alpine if r < 0.26 => TUFT,
                        Oak | Aspen | PineForest if r < 0.033 => BLOOM + 11,
                        _ => id,
                    };
                }
                data[idx(p)] = id as u8;
            }
        }
    }
    if o.y + 16 > 0 {
        if ecology {
            crate::forest::grow(o, &mut data)
        } else {
            legacy_trees(o, &mut data)
        }
    }
    data
}
#[derive(Default)]
pub struct World {
    pub fluid: crate::fluid::Flow,
    pub loaded: Grid<Box<Voxels>>,
    pub edits: Edits,
    pub dirty: std::collections::HashSet<I>,
}
impl World {
    pub fn install(&mut self, key: I, mut data: Box<Voxels>) {
        if let Some(changes) = self.edits.get(&key) {
            for (&i, &b) in changes {
                data[i] = b;
                let j = i as i32;
                self.fluid
                    .wake(key * 16 + i3(j % 16, j / 256, (j / 16) % 16));
            }
        }
        self.fluid.resume(key);
        self.loaded.insert(key, data);
    }
    pub fn at(&mut self, p: I) -> usize {
        let k = cube(p);
        if !self.loaded.contains_key(&k) {
            self.install(k, generate(k))
        }
        self.loaded[&k][idx(p)] as usize
    }
    pub fn set(&mut self, p: I, b: usize) {
        let k = cube(p);
        if let Some(chunk) = self.loaded.get_mut(&k) {
            chunk[idx(p)] = b as u8
        }
        self.fluid.wake(p);
        self.edits.entry(k).or_default().insert(idx(p), b as u8);
        for x in -1..=1 {
            for y in -1..=1 {
                for z in -1..=1 {
                    self.dirty.insert(cube(p + i3(x, y, z)));
                }
            }
        }
    }
}
#[test]
fn matches_cpp_1183_chunk_fnv1a() {
    let mut hash = 0xcbf29ce484222325u64;
    for x in -6..=6 {
        for z in -6..=6 {
            for y in -3..=3 {
                for b in layers(i3(x, y, z), false).iter() {
                    hash = (hash ^ *b as u64).wrapping_mul(1099511628211)
                }
            }
        }
    }
    assert_eq!(hash, 6418634629038532420u64);
}
