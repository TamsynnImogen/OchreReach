// The first-person camera, character and wardrobe use the same garment and item geometry.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub skin: u32,
    pub shell: u32,
    pub trim: u32,
}
impl Palette {
    pub fn new(look: [usize; 14]) -> Self {
        let tone = look[1];
        let dye = look[6];
        Self {
            skin: [0xffddbc, 0xf0b58c, 0xd99463, 0xb97449, 0x884c36, 0x573329][tone],
            shell: [0x21766e, 0xe58b23, 0xa33344, 0x315486, 0x785494, 0xbd5333][dye],
            trim: [0x59aca0, 0xffc259, 0xe76c68, 0x578fc2, 0xb88abc, 0xe9824a][dye],
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Armour {
    base: u32,
    rim: u32,
    dark: u32,
    gem: u32,
}
const BRASS: u32 = 0xf2b957;
const HIDE: u32 = 0x693729;
macro_rules! piece {
    ($r:expr,$j:expr,$x:expr,$y:expr,$z:expr,$w:expr,$h:expr,$d:expr,$c:expr) => {
        $r.part($j, v3($x, $y, $z), v3($w, $h, $d), $c)
    };
}
impl Armour {
    pub fn at(slot: usize) -> Option<Self> {
        let (base, rim, dark, gem) = match slot {
            1 => (0x955438, 0xde9860, 0x44282a, 0xefc071),
            2 => (0xb36530, 0xffc663, 0x683229, 0x34d7cb),
            3 => (0x3c5470, 0x91c9d1, 0x202944, 0x52f3e6),
            4 => (0x39786d, 0xa9d3ae, 0x1f4746, 0xffcd7b),
            5 => (0x7996ac, 0xe5f3ff, 0x38495e, 0xe8844c),
            _ => return None,
        };
        Some(Self {
            base,
            rim,
            dark,
            gem,
        })
    }
    pub fn helmet(self, r: &mut Rig, h: Joint) {
        piece!(r, h, 0., 0.195, 0., 0.492, 0.15, 0.482, self.base);
        piece!(r, h, 0., 0.126, 0., 0.513, 0.057, 0.503, self.rim);
        piece!(r, h, 0., 0.279, 0., 0.087, 0.048, 0.448, self.rim);
        piece!(r, h, 0., 0.059, -0.213, 0.47, 0.248, 0.08, self.dark);
        for s in [-1., 1.] {
            piece!(r, h, s * 0.225, 0.003, 0.007, 0.066, 0.22, 0.388, self.base);
            piece!(
                r,
                h,
                s * 0.232,
                -0.025,
                0.167,
                0.081,
                0.205,
                0.116,
                self.rim
            );
            piece!(r, h, s * 0.266, 0.011, 0.087, 0.025, 0.063, 0.068, self.gem);
        }
        piece!(r, h, 0., 0.137, 0.254, 0.11, 0.13, 0.028, self.dark);
        piece!(r, h, 0., 0.144, 0.274, 0.066, 0.072, 0.02, self.gem);
    }
    pub fn torso(self, r: &mut Rig, j: Joint, w: f32) {
        piece!(r, j, 0., 0.281, 0., w + 0.01, 0.348, 0.363, self.dark);
        for z in [-1., 1.] {
            for i in 0..3 {
                let y = 0.16 + i as f32 * 0.109;
                let width = w - 0.027 + i as f32 * 0.024;
                let d = z * (0.188 + 0.011 * i as f32);
                piece!(r, j, 0., y, d, width, 0.105, 0.035, self.base);
                piece!(
                    r,
                    j,
                    0.,
                    y - 0.042,
                    d + z * 0.024,
                    width,
                    0.024,
                    0.021,
                    self.rim
                );
            }
            piece!(r, j, 0., 0.347, z * 0.244, 0.122, 0.14, 0.042, self.dark);
            piece!(r, j, 0., 0.35, z * 0.27, 0.068, 0.082, 0.022, self.gem);
        }
        for s in [-1., 1.] {
            piece!(
                r,
                j,
                s * (w * 0.5 - 0.056),
                0.45,
                0.,
                0.089,
                0.072,
                0.398,
                self.rim
            );
            piece!(
                r,
                j,
                s * (w * 0.5 - 0.044),
                0.39,
                0.243,
                0.032,
                0.032,
                0.019,
                self.rim
            );
        }
    }
    pub fn shoulder(self, r: &mut Rig, j: Joint, s: f32) {
        piece!(r, j, s * 0.023, 0.002, 0., 0.226, 0.163, 0.306, self.base);
        piece!(r, j, s * 0.035, 0.089, 0., 0.186, 0.047, 0.244, self.rim);
        piece!(r, j, s * 0.035, -0.074, 0., 0.225, 0.04, 0.315, self.rim);
        piece!(r, j, s * 0.137, 0.01, 0., 0.019, 0.076, 0.079, self.gem);
    }
    pub fn leg(self, r: &mut Rig, t: Joint, j: Joint, f: Joint) {
        piece!(r, t, 0., -0.302, 0., 0.221, 0.074, 0.248, self.dark);
        piece!(r, j, 0., -0.153, 0.002, 0.223, 0.282, 0.261, self.base);
        piece!(r, j, 0., -0.052, 0.118, 0.196, 0.132, 0.061, self.rim);
        piece!(r, j, 0., -0.173, -0.128, 0.145, 0.152, 0.023, self.dark);
        for h in [-0.25, -0.125] {
            piece!(r, j, 0., h, 0., 0.226, 0.033, 0.289, self.rim);
        }
        piece!(r, f, 0., 0.012, 0.158, 0.222, 0.111, 0.128, self.base);
    }
}

impl Rig<'_> {
    pub(super) fn arm(
        &mut self,
        j: Joint,
        look: [usize; 14],
        p: Palette,
        s: f32,
        armour: Option<Armour>,
    ) {
        let coat = look[5];
        let leather = if coat == 2 { HIDE } else { p.skin };
        piece!(
            self,
            j,
            0.,
            -0.107,
            0.,
            0.147,
            0.268,
            0.161,
            if coat == 2 { p.shell } else { p.skin }
        );
        piece!(
            self,
            j,
            0.,
            -0.029,
            0.,
            0.166,
            0.123,
            0.178,
            if coat == 3 { 0xffebbd } else { p.shell }
        );
        if armour.is_none() {
            piece!(self, j, 0., -0.094, 0., 0.171, 0.037, 0.185, p.trim);
        }
        let hand = armour.map_or(leather, |a| a.dark);
        piece!(self, j, 0., -0.281, 0.009, 0.151, 0.145, 0.159, hand);
        piece!(
            self,
            j,
            -s * 0.077,
            -0.263,
            0.043,
            0.057,
            0.087,
            0.078,
            hand
        );
        if let Some(a) = armour {
            piece!(self, j, 0., -0.132, 0., 0.171, 0.171, 0.186, a.base);
            for y in [-0.21, -0.073] {
                piece!(self, j, 0., y, 0., 0.184, 0.035, 0.205, a.rim);
            }
            for z in [-1., 1.] {
                piece!(self, j, 0., -0.137, z * 0.098, 0.09, 0.104, 0.026, a.dark);
                piece!(self, j, 0., -0.137, z * 0.115, 0.047, 0.058, 0.015, a.gem);
            }
            for k in 0..3 {
                piece!(
                    self,
                    j,
                    0.,
                    -0.251 - k as f32 * 0.037,
                    -0.068,
                    0.141,
                    0.032,
                    0.033,
                    a.base
                );
            }
        } else {
            piece!(
                self,
                j,
                0.,
                -0.199,
                0.,
                0.164,
                0.061,
                0.179,
                if look[8] == 2 { 0xffebbd } else { HIDE }
            );
            piece!(self, j, 0., -0.199, -0.093, 0.071, 0.042, 0.015, BRASS);
        }
    }
    pub(super) fn held(&mut self, g: &Game, j: Joint) {
        let b = g.held();
        let color = g.item_color(b);
        if egg(b) {
            for (y, w, h) in [
                (0.048, 0.149, 0.062),
                (0.129, 0.216, 0.112),
                (0.219, 0.177, 0.07),
                (0.271, 0.113, 0.042),
            ] {
                piece!(self, j, 0., y, 0., w, h, w, color);
            }
            let spot = crate::equipment::egg_spot(b);
            for s in [-1., 1.] {
                piece!(self, j, 0.029, 0.116, s * 0.109, 0.059, 0.051, 0.008, spot);
                piece!(self, j, s * 0.109, 0.149, -0.047, 0.008, 0.044, 0.047, spot);
                piece!(self, j, -0.035, 0.212, s * 0.09, 0.035, 0.038, 0.008, spot);
            }
        } else if b == SHEARS {
            for s in [-1., 1.] {
                let k = j.child(v3(0., 0., 0.167), Q::from_rotation_x(s * 0.22));
                piece!(self, k, 0., 0., 0.132, 0.024, 0.048, 0.293, color);
                piece!(self, k, 0., 0., -0.092, 0.048, 0.058, 0.168, BRASS);
            }
            piece!(self, j, 0., 0., 0.167, 0.071, 0.061, 0.062, HIDE);
        } else if mat(b).uses > 0 {
            let edge = match b {
                WOODPICK => 0xffce88,
                SHARDPICK => 0xaefff2,
                STONEPICK if g.shop.head > 0 => 0xffdb91,
                _ => 0xe5e8d6,
            };
            piece!(self, j, 0., 0., 0.133, 0.053, 0.055, 0.667, 0xa86234);
            piece!(self, j, 0., 0., -0.176, 0.066, 0.068, 0.052, 0x54342a);
            for k in 0..4 {
                piece!(
                    self,
                    j,
                    0.,
                    0.,
                    0.078 + 0.034 * k as f32,
                    0.061,
                    0.062,
                    0.026,
                    HIDE
                );
            }
            piece!(self, j, 0., 0., 0.346, 0.074, 0.08, 0.094, 0x59342a);
            piece!(
                self,
                j,
                0.,
                0.,
                0.307,
                0.079,
                0.085,
                0.031,
                if b == STONEPICK && g.shop.bound {
                    0x53dfd1
                } else {
                    BRASS
                }
            );
            match b {
                WOODPICK..=SHARDPICK | IRON_PICK => {
                    piece!(self, j, 0., 0., 0.435, 0.096, 0.304, 0.09, color);
                    piece!(self, j, 0., 0., 0.482, 0.079, 0.207, 0.02, edge);
                    for d in [-1., 1.] {
                        piece!(self, j, 0., d * 0.167, 0.404, 0.082, 0.088, 0.082, color);
                        piece!(self, j, 0., d * 0.219, 0.368, 0.069, 0.066, 0.067, color);
                        piece!(self, j, 0., d * 0.265, 0.33, 0.043, 0.039, 0.052, edge);
                        piece!(self, j, d * 0.054, 0., 0.436, 0.019, 0.058, 0.056, 0x70412a);
                    }
                }
                AXE | BRONZE_AXE => {
                    piece!(self, j, 0., 0.029, 0.444, 0.105, 0.212, 0.114, color);
                    piece!(self, j, 0., 0.146, 0.438, 0.078, 0.131, 0.185, color);
                    piece!(self, j, 0., 0.21, 0.411, 0.055, 0.066, 0.24, edge);
                    piece!(self, j, 0., 0.244, 0.417, 0.023, 0.023, 0.176, edge);
                    piece!(self, j, 0., -0.08, 0.447, 0.103, 0.053, 0.072, edge);
                }
                SPADE | IRON_SPADE => {
                    piece!(self, j, 0., 0., 0.477, 0.044, 0.237, 0.202, color);
                    piece!(self, j, 0., 0., 0.579, 0.031, 0.166, 0.051, edge);
                    piece!(self, j, 0., 0., 0.615, 0.025, 0.097, 0.027, edge);
                    piece!(self, j, 0., 0., 0.435, 0.071, 0.049, 0.17, 0x74513d);
                }
                BRONZE_SWORD => {
                    piece!(self, j, 0., 0., 0.33, 0.085, 0.31, 0.062, BRASS);
                    piece!(self, j, 0., 0., 0.581, 0.052, 0.128, 0.46, color);
                    piece!(self, j, 0., 0., 0.847, 0.043, 0.082, 0.078, edge);
                    piece!(self, j, 0., 0., 0.909, 0.03, 0.04, 0.05, edge);
                    for s in [-1., 1.] {
                        piece!(self, j, 0., s * 0.061, 0.581, 0.027, 0.017, 0.46, edge);
                    }
                }
                IRON_SPEAR => {
                    piece!(self, j, 0., 0., 0.181, 0.046, 0.048, 1.304, 0x8b5037);
                    for (z, w) in [
                        (0.851, 0.093),
                        (0.941, 0.135),
                        (1.038, 0.082),
                        (1.132, 0.041),
                    ] {
                        piece!(self, j, 0., 0., z, 0.049, w, 0.101, color);
                    }
                }
                SHARD_MACE => {
                    piece!(self, j, 0., 0., 0.499, 0.19, 0.19, 0.23, 0x3b4f6b);
                    for s in [-1., 1.] {
                        piece!(self, j, s * 0.116, 0., 0.504, 0.071, 0.082, 0.176, color);
                        piece!(self, j, 0., s * 0.116, 0.504, 0.082, 0.071, 0.176, color);
                    }
                    piece!(self, j, 0., 0., 0.628, 0.104, 0.104, 0.051, edge);
                }
                HOE | BRONZE_HOE => {
                    piece!(self, j, 0., 0.065, 0.459, 0.091, 0.207, 0.069, color);
                    piece!(self, j, 0., 0.174, 0.432, 0.163, 0.065, 0.087, color);
                    piece!(self, j, 0., 0.218, 0.409, 0.17, 0.038, 0.048, edge);
                }
                _ => {}
            }
        } else if wild(b) {
            piece!(self, j, 0., 0.16, 0., 0.034, 0.39, 0.034, 0x568639);
            piece!(self, j, 0., 0.36, 0., 0.163, 0.124, 0.163, color);
            piece!(self, j, 0., 0.428, 0., 0.065, 0.023, 0.065, 0xffd850);
        } else if solid(b) || b == WATER {
            self.cuboid(j, v3(0., 0.15, 0.), V::splat(0.272), 0, Some(b));
        } else {
            match b {
                RADISH => {
                    piece!(self, j, 0., 0.116, 0., 0.183, 0.162, 0.181, 0xc93650);
                    piece!(self, j, 0., 0.052, 0., 0.14, 0.084, 0.138, 0xffe3be);
                    piece!(self, j, 0., 0.207, 0., 0.059, 0.114, 0.057, 0x588642);
                    for s in [-1., 1.] {
                        let leaf = j.child(v3(0., 0.22, 0.), Q::from_rotation_z(0.81 * s));
                        piece!(self, leaf, 0., 0.066, 0., 0.064, 0.164, 0.092, 0x8db442);
                    }
                }
                BARLEY => {
                    for k in -2..=2 {
                        let stalk = j.child(V::ZERO, Q::from_rotation_z(k as f32 * 0.147));
                        piece!(self, stalk, 0., 0.096, 0., 0.026, 0.352, 0.028, 0xd59d37);
                        for i in 0..4 {
                            piece!(
                                self,
                                stalk,
                                if i % 2 == 0 { 0.013 } else { -0.013 },
                                0.224 + 0.034 * i as f32,
                                0.,
                                0.047,
                                0.054,
                                0.056,
                                if i % 2 == 0 { 0xf8c653 } else { 0xffdd8a }
                            );
                        }
                    }
                    piece!(self, j, 0., 0.095, 0., 0.12, 0.048, 0.08, HIDE);
                }
                BARLEYSEED | RADISHSEED => {
                    piece!(self, j, 0., 0.097, 0., 0.172, 0.17, 0.109, 0xce9454);
                    piece!(self, j, 0., 0.204, 0., 0.125, 0.062, 0.096, 0xffcf86);
                    piece!(self, j, 0., 0.183, 0., 0.18, 0.034, 0.127, HIDE);
                    piece!(
                        self,
                        j,
                        0.,
                        0.105,
                        0.057,
                        0.084,
                        0.092,
                        0.013,
                        if b == BARLEYSEED { 0xffd552 } else { 0xcc2945 }
                    );
                    piece!(self, j, 0., 0.157, 0.066, 0.04, 0.028, 0.017, 0x92c252);
                }
                STEW => {
                    piece!(self, j, 0., 0.056, 0., 0.206, 0.079, 0.206, HIDE);
                    piece!(self, j, 0., 0.117, 0., 0.268, 0.081, 0.268, 0xb6693b);
                    piece!(self, j, 0., 0.147, 0., 0.28, 0.029, 0.28, BRASS);
                    piece!(self, j, 0., 0.161, 0., 0.238, 0.025, 0.238, 0xb23e26);
                    for d in [-1., 1.] {
                        piece!(
                            self,
                            j,
                            d * 0.054,
                            0.18,
                            d * 0.036,
                            0.044,
                            0.018,
                            0.049,
                            0x9ec25b
                        );
                    }
                }
                SHARD => {
                    for k in -3i32..=3 {
                        let w = 0.136 - k.abs() as f32 * 0.032;
                        piece!(
                            self,
                            j,
                            0.,
                            0.155 + k as f32 * 0.048,
                            0.,
                            w,
                            0.05,
                            w,
                            if k > 0 { 0x82f6f4 } else { 0x3199b0 }
                        );
                    }
                }
                _ => {}
            }
        }
    }
}

pub fn hands(dev: &wgpu::Device, g: &Game, time: f32) -> Option<Mesh> {
    if g.pose.hide_hands || !g.pose.first() {
        return None;
    }
    let mut b = Builder::default();
    first_person(&mut b, g, time);
    b.upload(dev)
}

fn first_person(mesh: &mut Builder, g: &Game, time: f32) {
    let mut r = Rig {
        mesh,
        preview: None,
        first: true,
    };
    let p = &g.pose;
    let stride = p.stride;
    let action = p.action();
    let guard = p.guard;
    let bob = stride * (p.phase * 2.).cos() * 0.022 + (time * 2.2).sin() * 0.005;
    let glove = Armour::at(g.dressed()[12]);
    let palette = Palette::new(g.dressed());
    // Camera space faces -Z. Anchor the hand, then solve the elbow backwards
    // so the grip and cuff track the same swing and guard animation.
    for side in [-1., 1.] {
        let main = side > 0.;
        let reach = if main { action } else { 0. };
        let hand = v3(
            side * (0.499 - guard * 0.084 - reach * 0.185) + stride * p.phase.sin() * 0.024,
            -0.323 + bob + guard * 0.12
                - reach * 0.043
                - p.equip * 0.103
                - if main { 0. } else { 0.36 * (1. - guard) },
            -0.844 - reach * 0.18 + guard * 0.043,
        );
        let arm = Q::from_rotation_y(side * (0.38 + guard * 0.24))
            * Q::from_rotation_x(2.2 + 0.31 * guard);
        let elbow = Joint(hand - arm * v3(0., -0.286, 0.009), arm);
        r.arm(elbow, g.outfit.0, palette, -side, glove);
        if main {
            let j = if mat(g.held()).uses > 0 {
                let rotation = Q::from_rotation_y(0.35)
                    * Q::from_rotation_x(-1.91 - 0.96 * reach - 0.32 * guard)
                    * Q::from_rotation_z(1.09);
                Joint(hand + v3(0., 0.012, -0.028), rotation)
            } else {
                Joint(
                    hand + v3(-0.057, 0.045, -0.028),
                    Q::from_rotation_y(0.23) * Q::from_rotation_x(0.025),
                )
            };
            r.held(g, j);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inventory_mesh_coverage() {
        let mut g = Game::default();
        g.pose.playing = true;
        let mut mesh = Builder::default();
        for item in std::iter::once(AIR)
            .chain(GRASS..FIELD)
            .chain(IRON_PICK..ARMOUR_START)
            .chain(EGG..ITEM_END)
        {
            g.bar[0] = item;
            mesh.opaque.clear();
            first_person(&mut mesh, &g, 0.);
            assert!(mesh.opaque.iter().flatten().all(|x| x.is_finite()));
            if solid(item) {
                assert!(mesh.opaque.iter().any(|v| v[5] == item as f32))
            }
            let mut r = Rig {
                mesh: &mut mesh,
                first: false,
                preview: None,
            };
            let start = r.mesh.opaque.len();
            r.held(&g, Joint(V::ZERO, Q::IDENTITY));
            assert_eq!(
                r.mesh.opaque.len() == start,
                item == AIR,
                "Missing model for {item}"
            );
        }
    }
    #[test]
    fn action_and_armour_poses() {
        let mut g = Game::default();
        g.pose.playing = true;
        let render = |g: &Game| {
            let mut b = Builder::default();
            first_person(&mut b, g, 0.);
            b.opaque
        };
        let idle = render(&g);
        g.outfit.0[12] = 3;
        let gloves = render(&g);
        assert!(gloves.len() > idle.len());
        g.primary(0.01);
        g.pose.tick(0.18, g.held(), false);
        assert_ne!(gloves, render(&g));
        g.pose.tick(0.2, g.held(), true);
        let guard = render(&g);
        assert!(guard.iter().any(|v| v[0] < 0.));
        assert!(guard.iter().all(|v| v[2] < -0.025));
        g.third = true;
        g.frame_camera();
        assert!(g.pose.visible && !g.pose.first());
        let mut b = Builder::default();
        model(&mut b, &g, 0., None);
        assert!(!b.opaque.is_empty() && b.opaque.iter().all(|v| v[6] > 0.));
    }
}
