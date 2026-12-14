use crate::{content::*, game::Game, ids::*, world::*};
mod animals;
mod effects;
mod habitat;
mod nature;
use rayon::prelude::*;
use std::time::Instant;
use wgpu::util::DeviceExt;

pub const TRI: [usize; 6] = [0, 1, 2, 0, 2, 3];
pub(crate) const SIDES: [I; 6] = [I::X, I::NEG_X, I::Y, I::NEG_Y, I::Z, I::NEG_Z];
pub(crate) const TANGENT: [I; 6] = [I::NEG_Z, I::Z, I::X, I::X, I::X, I::NEG_X];
type Vertex = [f32; 8];
#[derive(Default)]
pub(crate) struct Builder {
    pub(crate) opaque: Vec<Vertex>,
    water: Vec<Vertex>,
}
pub struct Mesh {
    pub buf: wgpu::Buffer,
    pub land: u32,
    pub total: u32,
}
pub fn sun() -> V {
    v3(0.57, 0.94, 0.43).normalize()
}
impl Builder {
    pub(crate) fn upload(&mut self, dev: &wgpu::Device) -> Option<Mesh> {
        let land = self.opaque.len() as u32;
        self.opaque.append(&mut self.water);
        if self.opaque.is_empty() {
            return None;
        }
        let buf = dev.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("voxel mesh"),
            contents: bytemuck::cast_slice(&self.opaque),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let total = self.opaque.len() as u32;
        self.opaque.clear();
        Some(Mesh { buf, land, total })
    }
    fn block(&mut self, c: V, size: V, b: usize, t: f32) {
        for f in 0..6 {
            let n = SIDES[f];
            let r = TANGENT[f];
            let u = n.cross(r);
            let ambient = t * match n.y {
                1 => 1.13,
                -1 => 0.6,
                _ => 0.88,
            };
            let direct = n.as_vec3().dot(sun()).max(0.05) * 1.12 * t;
            for i in TRI {
                let x = (i == 1 || i == 2) as i32;
                let y = (i >= 2) as i32;
                let v = c + (n + r * (2 * x - 1) + u * (2 * y - 1)).as_vec3() * size * 0.5;
                self.opaque
                    .push([v.x, v.y, v.z, x as f32, y as f32, b as f32, ambient, direct]);
            }
        }
    }
    fn stem(&mut self, v: V, h: f32, w: f32, tile: usize, t: f32) {
        self.block(v + V::Y * h * 0.5, v3(w, h, w), tile, t)
    }
    fn foliage(&mut self, a: I, b: usize, t: f32) {
        let foot = a.as_vec3() + v3(0.5, 0., 0.5);
        if b == TUFT {
            for i in 0..4 {
                let z = rnd(a.x, a.z, i + 83) - 0.5;
                self.stem(
                    foot + v3((i as f32 - 1.5) * 0.126, 0., z * 0.52),
                    (0.18 + z.abs() * 0.52) * t,
                    0.076,
                    if i % 2 == 1 { TUFT } else { STEM },
                    t,
                )
            }
        } else if crop(b) {
            let stage = (b - SPROUT) % 4;
            let h = 0.12 + 0.19 * stage as f32;
            if b >= EAR0 {
                for i in -1..=1 {
                    for j in [-1, 1] {
                        let v = foot + v3(i as f32 * 0.24, 0., j as f32 * 0.18 + i as f32 * 0.046);
                        let k = h * (0.8 + 0.28 * rnd(a.x + i, a.z + j, 0));
                        self.stem(v, k, 0.062, if stage < 3 { STEM } else { EAR2 }, t);
                        self.block(
                            v + v3(j as f32 * 0.055, k * 0.49, 0.),
                            v3(0.18, 0.055, 0.073),
                            if stage < 3 { TUFT } else { EAR3 },
                            1.,
                        );
                        if stage >= 2 {
                            self.stem(
                                v + V::Y * k,
                                0.19,
                                0.116,
                                if stage == 3 { EAR3 } else { EAR2 },
                                t,
                            )
                        }
                    }
                }
            } else {
                for i in [-1., 1.] {
                    for j in [-1., 1.] {
                        let v = foot + v3(i * 0.215, 0., j * 0.215);
                        if stage >= 2 {
                            self.stem(
                                v,
                                if stage == 3 { 0.196 } else { 0.1 },
                                if stage == 3 { 0.28 } else { 0.17 },
                                RIPE,
                                t,
                            )
                        }
                        let k = h * 0.59;
                        self.stem(v, k, 0.073, STEM, t);
                        self.block(
                            v + V::Y * k * 0.85,
                            v3(0.15 + k * 0.6, 0.085, 0.12),
                            TUFT,
                            1.,
                        );
                        self.block(v + V::Y * k, v3(0.12, 0.104, 0.12 + k * 0.6), LEAVES, 1.);
                    }
                }
            }
        } else {
            let h = if b == LUPINE { 0.54 } else { 0.70 } * t;
            self.stem(foot, h, 0.066, STEM, t);
            self.block(foot + v3(0.095, 0.24, 0.), v3(0.26, 0.06, 0.1), TUFT, 1.);
            self.block(foot + v3(0., 0.36, -0.088), v3(0.115, 0.07, 0.22), STEM, 1.);
            if b == LUPINE {
                for i in 0..4 {
                    let j = i as f32;
                    let s = 0.24 - j * 0.034;
                    self.block(
                        foot + V::Y * (h + j * 0.103),
                        v3(s, 0.12, s),
                        LUPINE,
                        0.85 + j * 0.13,
                    )
                }
            } else {
                let v = foot + V::Y * h;
                for i in [-1., 1.] {
                    self.block(v + V::X * i * 0.143, v3(0.15, 0.13, 0.217), b, 1.);
                    self.block(v + v3(0., 0.012, i * 0.143), v3(0.214, 0.144, 0.15), b, 1.);
                }
                self.block(
                    v + V::Y * 0.045,
                    v3(0.17, 0.152, 0.17),
                    if b == POPPY { PETAL } else { PINE },
                    1.,
                )
            }
        }
    }
    fn fixture(&mut self, p: I, b: usize) {
        let c = p.as_vec3() + v3(0.5, 0., 0.5);
        if b == STAKES {
            for s in [-1., 1.] {
                for k in [-1., 1.] {
                    self.stem(c + v3(s * 0.34, 0., k * 0.34), 0.86, 0.083, PLANKS, 1.);
                }
                self.block(c + v3(s * 0.34, 0.63, 0.), v3(0.063, 0.074, 0.83), PINE, 1.);
                self.block(c + v3(0., 0.42, s * 0.34), v3(0.83, 0.071, 0.063), PINE, 1.);
            }
            return;
        }
        if b == LAVA {
            self.block(c + V::Y * 0.467, v3(0.998, 0.932, 0.998), LAVA, 1.);
            return;
        }
        self.block(c + V::Y * 0.113, v3(0.99, 0.226, 0.99), BRICKS, 1.);
        if b == HEARTH {
            self.block(c + V::Y * 0.342, v3(0.62, 0.225, 0.62), PINE, 0.71);
            self.block(c + V::Y * 0.586, v3(0.73, 0.332, 0.73), VISHNU, 0.79);
            self.block(c + V::Y * 0.758, v3(0.799, 0.084, 0.799), SHELL, 1.);
            self.block(c + V::Y * 0.825, v3(0.65, 0.063, 0.65), VISHNU, 1.21);
            self.block(c + V::Y * 0.912, v3(0.155, 0.129, 0.155), PINE, 1.);
            for s in [-1., 1.] {
                self.block(
                    c + v3(s * 0.407, 0.657, 0.),
                    v3(0.165, 0.09, 0.332),
                    PINE,
                    1.,
                );
                for z in [-0.382, 0.382] {
                    self.block(c + v3(s * 0.382, 0.325, z), V::splat(0.204), BRICKS, 0.9);
                }
            }
        } else {
            self.block(c + V::Y * 0.536, v3(0.935, 0.646, 0.935), VISHNU, 0.88);
            for s in [-1., 1.] {
                for z in [-0.397, 0.397] {
                    self.block(
                        c + v3(s * 0.397, 0.573, z),
                        v3(0.179, 0.71, 0.179),
                        BRICKS,
                        0.85,
                    );
                }
                for y in [0.31, 0.88] {
                    self.block(c + v3(s * 0.439, y, 0.), v3(0.112, 0.119, 0.99), SUPAI, 1.);
                    self.block(c + v3(0., y, s * 0.439), v3(0.766, 0.119, 0.109), SUPAI, 1.);
                }
                self.block(
                    c + v3(0., 0.558, s * 0.47),
                    v3(0.598, 0.286, 0.045),
                    SHELL,
                    0.75,
                );
                for x in [-0.16, 0., 0.16] {
                    self.block(
                        c + v3(x, 0.555, s * 0.493),
                        v3(0.075, 0.205, 0.018),
                        PINE,
                        0.45,
                    );
                }
            }
        }
    }
    fn chunk(&mut self, w: &mut World, key: I, detail: bool) {
        let origin = key * 16;
        if w.loaded[&key].iter().all(|&b| b == 0) {
            return;
        }
        // One voxel apron for face culling and per-corner ambient occlusion.
        let mut halo = [0u8; 18 * 18 * 18];
        let index = |p: I| (p.x + 1 + (p.z + 1) * 18 + (p.y + 1) * 324) as usize;
        for dz in -1..=1 {
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let k = key + i3(dx, dy, dz);
                    if !w.loaded.contains_key(&k) {
                        w.install(k, generate(k))
                    }
                    let src = &w.loaded[&k];
                    let range = |d| match d {
                        -1 => -1..0,
                        0 => 0..16,
                        _ => 16..17,
                    };
                    for y in range(dy) {
                        for z in range(dz) {
                            for x in range(dx) {
                                let p = i3(x, y, z);
                                halo[index(p)] = src[idx(p)];
                            }
                        }
                    }
                }
            }
        }
        let read = |p| halo[index(p)] as usize;
        for z in 0..16 {
            for x in 0..16 {
                let column = terrain(origin.x + x, origin.z + z);
                let surface = column.h;
                // Render-only grass variants share the base grass texture in terrain_fs.
                use crate::climate::Biome::*;
                let turf = match column.land.region {
                    Desert | Sage | Pinyon => 300.,
                    Alpine | Subalpine | Summit => 301.,
                    Marsh | Bottomland | PineForest | Aspen => 302.,
                    _ => GRASS as f32,
                };
                for y in 0..16 {
                    let p = i3(x, y, z);
                    let a = origin + p;
                    let raw = read(p);
                    let b = if water(raw) { WATER } else { raw };
                    if b == AIR {
                        continue;
                    }
                    let t = 0.92 + 0.14 * rnd(a.x, a.z, a.y);
                    if canopy(b) {
                        if SIDES.iter().any(|side| !solid(read(p + *side))) {
                            let below = read(p - I::Y);
                            self.leaf_cluster(a, b, t, detail, canopy(below) || timber(below));
                        }
                        continue;
                    }
                    if cave_plant(b) {
                        if detail {
                            self.cave_detail(a, b, t);
                        }
                        continue;
                    }
                    if matches!(b, STAKES..=LAVA) {
                        self.fixture(a, b);
                        continue;
                    }
                    if (BLOOM..ECO_END).contains(&b) {
                        self.botany(a, b, t);
                        continue;
                    }
                    if basin(b) {
                        for side in [-0.473, 0.473] {
                            let c = a.as_vec3() + v3(0.5, 1.038, 0.5);
                            self.block(c + V::X * side, v3(0.056, 0.087, 1.), CLAY, 1.);
                            self.block(c + V::Z * side, v3(0.88, 0.087, 0.056), CLAY, 1.);
                        }
                    }
                    if crop(b) || plant(b) {
                        self.foliage(a, b, t);
                        continue;
                    }
                    for f in 0..6 {
                        let n = SIDES[f];
                        let q = p + n;
                        let other = read(q);
                        if (solid(other) && !canopy(other) && !matches!(other, HEARTH | FOUNDRY))
                            || (b == WATER && (water(other) || f == 3))
                        {
                            continue;
                        }
                        let r = TANGENT[f];
                        let up = n.cross(r);
                        let center = a.as_vec3() + V::splat(0.5) + n.as_vec3() * 0.5;
                        let ambient = match n.y {
                            1 => 1.,
                            -1 => 0.52,
                            _ => 0.83,
                        } * t;
                        let sky = 1. - 0.87 * ramp(1., 9., (surface - a.y) as f32);
                        let direct = n.as_vec3().dot(sun()).max(0.) * t * 1.22;
                        // Mirror tileable surfaces without flipping turf edges or masonry.
                        let variation = rnd(a.x, a.y, a.z);
                        let mirror =
                            matches!(b,GRASS..=VISHNU|SOIL..BASIN|LOG..SPIRE) && variation < 0.5;
                        let mut face = [[0.; 8]; 4];
                        for (i, v) in face.iter_mut().enumerate() {
                            let u = (i == 1 || i == 2) as i32;
                            let l = (i >= 2) as i32;
                            let h = r * (u * 2 - 1);
                            let k = up * (l * 2 - 1);
                            let one = solid(read(q + h)) as i32;
                            let two = solid(read(q + k)) as i32;
                            let occ = if one + two == 2 {
                                3
                            } else {
                                one + two + solid(read(q + h + k)) as i32
                            };
                            let ao = (1. - 0.147 * occ as f32) * sky;
                            let mut pos = center + (h + k).as_vec3() * 0.5;
                            if b == WATER && pos.y > a.y as f32 {
                                // Both cells evaluate the same corner, including across a mesh seam.
                                let corner = pos.as_ivec3() - origin - I::Y;
                                let mut total = 0.;
                                let mut weight = 0.;
                                for d in [I::ZERO, I::X, I::Z, I::X + I::Z] {
                                    let q = corner - d;
                                    let level = read(q);
                                    if !water(level) {
                                        continue;
                                    }
                                    if water(read(q + I::Y)) {
                                        total = 1.;
                                        weight = 1.;
                                        break;
                                    }
                                    let w = if level == WATER { 4. } else { 1. };
                                    total += height(level) * w;
                                    weight += w;
                                }
                                pos.y += total / weight - 1.;
                            }
                            *v = [
                                pos.x,
                                pos.y,
                                pos.z,
                                if mirror { 1. - u as f32 } else { u as f32 },
                                l as f32,
                                if raw == FALL {
                                    1.25
                                } else if b == GRASS && n.y == 1 {
                                    turf
                                } else {
                                    tile(b, n.y) as f32
                                },
                                ambient * ao,
                                direct * ao,
                            ];
                        }
                        let pivot = (face[0][6] + face[2][6] > face[1][6] + face[3][6]) as usize;
                        let dst = if b == WATER {
                            &mut self.water
                        } else {
                            &mut self.opaque
                        };
                        for i in TRI {
                            dst.push(face[(i + pivot) % 4])
                        }
                    }
                }
            }
        }
    }
}
pub fn creatures(dev: &wgpu::Device, g: &Game, time: f32) -> Option<Mesh> {
    let mut b = Builder::default();
    b.wildlife(g, time);
    for r in &g.residents {
        crate::avatar::villager(&mut b, g, time, r);
    }
    b.breaking(g);
    if g.pose.visible || (g.pose.first() && !g.pose.hide_hands && g.pitch < -0.32) {
        crate::avatar::model(&mut b, g, time, None);
    }
    for (i, site) in g.shop.sites.iter().enumerate() {
        let Some(site) = site else { continue };
        let p = I::from_array(*site).as_vec3() + v3(0.5, 0., 0.5);
        if p.distance_squared(g.pos) > 110. * 110. {
            continue;
        }
        if i == 1 {
            let top = if g.shop.melt.iter().sum::<i32>() > 0 || g.shop.jobs[1].is_some() {
                LAVA
            } else {
                SHELL
            };
            b.block(p + V::Y * 0.867, v3(0.741, 0.067, 0.741), top, 1.);
        }
        if g.shop.jobs[i].is_some() {
            if i == 0 {
                b.block(p + V::Y * 0.346, v3(0.656, 0.181, 0.656), LAVA, 1.)
            } else {
                for z in [-0.504, 0.504] {
                    for x in [-0.16, 0., 0.16] {
                        b.block(p + v3(x, 0.555, z), v3(0.067, 0.199, 0.014), LAVA, 1.);
                    }
                }
            }
            for k in 0..6 {
                let h = (time * 0.8 + k as f32 * 0.173).fract();
                let a = k as f32 * 3. + time;
                b.block(
                    p + v3(a.cos() * 0.21, 1.02 + h * 0.684, a.sin() * 0.21),
                    V::splat(0.095 * (1. - h)),
                    if i == 0 { BIRCHEND } else { LAVA },
                    1.,
                );
            }
        }
    }
    b.upload(dev)
}
pub struct Scene {
    pub meshes: Grid<Option<Mesh>>,
    pub order: Vec<I>,
    center: I,
    active: Vec<I>,
    detailed: std::collections::HashSet<I>,
    builder: Builder,
}
impl Scene {
    pub fn new() -> Self {
        let mut order = vec![];
        for x in -9..=9 {
            for y in -9..=9 {
                for z in -9..=9 {
                    let p = i3(x, y, z);
                    if p.length_squared() < 96 {
                        order.push(p)
                    }
                }
            }
        }
        order.sort_by_key(|a| a.length_squared());
        Self {
            meshes: Grid::new(),
            order,
            center: I::splat(999999),
            active: Vec::new(),
            detailed: Default::default(),
            builder: Builder::default(),
        }
    }
    pub fn stream(&mut self, dev: &wgpu::Device, w: &mut World, eye: V, full: bool) {
        let k = cube(cell(eye));
        if k != self.center {
            self.center = k;
            // Keep a full local sphere but skip distant buried cubes. Use a
            // conservative lower bound on the rim, so cliff faces stay visible.
            self.active.clear();
            let mut ground = [[i32::MAX; 19]; 19];
            for &o in &self.order {
                if o.length_squared() > 20 && !w.edits.contains_key(&(o + k)) {
                    let y = (k.y + o.y) * 16;
                    if y < -32 || y >= 160 {
                        continue;
                    }
                    let min = &mut ground[(o.x + 9) as usize][(o.z + 9) as usize];
                    if *min == i32::MAX {
                        let a = (k + o) * 16;
                        for x in [0, 5, 10, 15] {
                            for z in [0, 5, 10, 15] {
                                *min = (*min).min(terrain(a.x + x, a.z + z).h);
                            }
                        }
                    }
                    if y + 24 < *min {
                        continue;
                    }
                }
                self.active.push(o);
            }
            self.meshes.retain(|p, _| {
                let dist = (*p - k).length_squared();
                dist < 100
                    && (dist <= 28 || p.y >= -2)
                    && if self.detailed.contains(p) {
                        dist <= 10
                    } else {
                        dist > 6
                    }
            });
            self.detailed.retain(|p| self.meshes.contains_key(p));
            w.loaded.retain(|p, _| (*p - k).length_squared() < 135);
            if full {
                let pending: Vec<_> = self
                    .active
                    .par_iter()
                    .map(|&o| k + o)
                    .filter(|p| !w.loaded.contains_key(p))
                    .map(|p| (p, generate(p)))
                    .collect();
                for (p, data) in pending {
                    w.install(p, data)
                }
            }
        }
        for p in w.dirty.drain() {
            self.meshes.remove(&p);
        }
        let start = Instant::now();
        for &offset in &self.active {
            let p = k + offset;
            if self.meshes.contains_key(&p) {
                continue;
            }
            if !full && offset.length_squared() > 10 && start.elapsed().as_micros() > 4500 {
                break;
            }
            if !w.loaded.contains_key(&p) {
                w.install(p, generate(p))
            }
            let detail = offset.length_squared() <= 6;
            if detail {
                self.detailed.insert(p);
            } else {
                self.detailed.remove(&p);
            }
            self.builder.chunk(w, p, detail);
            self.meshes.insert(p, self.builder.upload(dev));
        }
    }
}
