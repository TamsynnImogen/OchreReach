use crate::{
    content::{mat, solid},
    game::Game,
    ids::*,
    mesh::{Builder, Mesh, SIDES, TANGENT, TRI, sun},
    world::*,
};
use glam::Quat as Q;

use std::f32::consts::PI;
mod gear;
pub use gear::hands;
use gear::{Armour, Palette};

pub const OPTIONS: [(&str, &[&str]); 14] = [
    ("Body", &["Male", "Female"]),
    (
        "Skin",
        &["Porcelain", "Peach", "Honey", "Umber", "Chestnut", "Ebony"],
    ),
    (
        "Hair",
        &["Crop", "Side sweep", "Braid", "Twin buns", "Shaved"],
    ),
    (
        "Hair colour",
        &["Espresso", "Auburn", "Wheat", "Silver", "Black", "Plum"],
    ),
    ("Headwear", &["None", "Trail hat", "Knit cap", "Goggles"]),
    (
        "Outerwear",
        &["Linen shirt", "Field jacket", "Long coat", "Apron"],
    ),
    (
        "Dye",
        &["Juniper", "Saffron", "Cranberry", "Indigo", "Iris", "Clay"],
    ),
    ("Legwear", &["Canvas", "Corduroy", "Wrap skirt"]),
    ("Boots", &["Ankle", "High leather", "Snow boots"]),
    ("Accessory", &["None", "Scarf", "Satchel", "Trail pack"]),
    ("Helmet", ARMOUR),
    ("Chest", ARMOUR),
    ("Gauntlets", ARMOUR),
    ("Greaves", ARMOUR),
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outfit(pub [usize; 14]);
const ARMOUR: &[&str] = &["None", "Ranger hide", "Sun bronze", "Shardsteel"];
impl Default for Outfit {
    fn default() -> Self {
        Self([0, 2, 1, 0, 1, 1, 0, 1, 1, 3, 0, 0, 0, 0])
    }
}
impl Outfit {
    pub fn valid(self) -> bool {
        self.0
            .iter()
            .zip(OPTIONS)
            .all(|(&n, (_, opts))| n < opts.len())
    }
    pub fn cycle(&mut self, i: usize, by: i32) {
        self.0[i] = (self.0[i] as i32 + by).rem_euclid(OPTIONS[i].1.len() as i32) as usize;
    }
}
pub struct Pose {
    pub preview: bool,
    pub playing: bool,
    pub hide_hands: bool,
    pub swing: f32,
    pub use_time: f32,
    pub guard: f32,
    pub equip: f32,
    pub last_item: usize,
    pub angle: f32,
    pub walking: bool,
    pub phase: f32,
    pub stride: f32,
    pub fall: crate::game::Fall,
    pub camera: V,
    pub dir: V,
    pub visible: bool,
}
impl Default for Pose {
    fn default() -> Self {
        Self {
            angle: -0.47,
            preview: false,
            playing: false,
            hide_hands: false,
            swing: 0.,
            use_time: 0.,
            guard: 0.,
            equip: 0.,
            last_item: WOODPICK,
            walking: false,
            phase: 0.,
            stride: 0.,
            fall: Default::default(),
            camera: V::ZERO,
            dir: -V::Z,
            visible: false,
        }
    }
}
impl Pose {
    pub fn first(&self) -> bool {
        self.playing && !self.visible
    }
    pub fn tick(&mut self, dt: f32, held: usize, guard: bool) {
        self.swing = (self.swing - dt / 0.36).max(0.);
        self.use_time = (self.use_time - dt / 0.29).max(0.);
        self.guard += ((guard as i32 as f32) - self.guard) * (dt * 19.).min(1.);
        if self.last_item != held {
            self.last_item = held;
            self.equip = 1.;
        }
        self.equip = (self.equip - dt * 6.).max(0.);
    }
    fn action(&self) -> f32 {
        (self.swing * PI).sin() + 0.54 * (self.use_time * PI).sin()
    }
}
impl Game {
    pub fn frame_camera(&mut self) {
        let eye = self.eye();
        let d = self.view();
        self.pose.camera = eye;
        self.pose.dir = d;
        self.pose.visible = false;
        if !self.third || self.pose.preview {
            return;
        }
        let right = d.cross(V::Y).normalize();
        let boom = -d * 4.05 + right * 1.11 + right.cross(d) * 0.50;
        let mut back = 0.;
        for j in 1..=40 {
            let p = eye + boom * j as f32 / 40.;
            if [V::X, -V::X, V::Y, -V::Y, V::Z, -V::Z]
                .iter()
                .any(|v| solid(self.world.at(cell(p + v * 0.16))))
            {
                break;
            }
            back = j as f32 / 40.;
        }
        if back < 0.26 {
            return;
        }
        let h = self.aim();
        let dist = if let Some(i) = self.resident_target() {
            (self.residents[i].pos + V::Y - eye).dot(d).max(0.5)
        } else if let Some((_, surface)) = self.sheep_target() {
            surface
        } else if let Some(i) = self.target() {
            (self.eco.animals[i].point() - eye).dot(d).max(1.)
        } else if h.id != 0 {
            let n = h.normal.as_vec3();
            (h.pos.as_vec3() + V::splat(0.5) + n * 0.5 - eye).dot(n) / d.dot(n)
        } else {
            5.
        };
        self.pose.camera = eye + boom * back;
        self.pose.dir = (eye + d * dist - self.pose.camera).normalize();
        self.pose.visible = true;
    }
}

#[derive(Clone, Copy)]
struct Joint(V, Q);
impl Joint {
    fn child(self, offset: V, rotation: Q) -> Self {
        Self(self.0 + self.1 * offset, self.1 * rotation)
    }
}
struct Rig<'a> {
    mesh: &'a mut Builder,
    preview: Option<[f32; 2]>,
    first: bool,
}
impl Rig<'_> {
    fn part(&mut self, j: Joint, offset: V, size: V, tint: u32) {
        self.cuboid(j, offset, size, tint, None);
    }
    fn cuboid(&mut self, j: Joint, offset: V, size: V, tint: u32, texture: Option<usize>) {
        for f in 0..6 {
            let n = SIDES[f];
            let r = TANGENT[f];
            let u = n.cross(r);
            let normal = j.1 * n.as_vec3();
            let light = if self.preview.is_some() || self.first {
                v3(-0.42, 0.72, 0.61).normalize()
            } else {
                sun()
            };
            let shade = normal.dot(light).max(0.);
            for i in TRI {
                let corner =
                    n + r * if i == 1 || i == 2 { 1 } else { -1 } + u * if i >= 2 { 1 } else { -1 };
                let mut v = j.0 + j.1 * (offset + size * corner.as_vec3() * 0.5);
                let amb = if self.first {
                    -20.
                } else if let Some([w, h]) = self.preview {
                    v = v3(
                        w * 0.5 - 238. + v.x * 219.,
                        h * 0.5 + 209. - v.y * 219.,
                        0.5 - v.z * 0.32,
                    );
                    -10.
                } else {
                    0.93 + normal.y * 0.23
                };
                let material = [
                    (i == 1 || i == 2) as u8 as f32,
                    (i >= 2) as u8 as f32,
                    texture.map_or(-1. - tint as f32, |b| crate::content::tile(b, n.y) as f32),
                ];
                self.mesh.opaque.push([
                    v.x,
                    v.y,
                    v.z,
                    material[0],
                    material[1],
                    material[2],
                    amb,
                    shade,
                ]);
            }
        }
    }
}
pub fn portrait(dev: &wgpu::Device, g: &Game, time: f32, size: [f32; 2]) -> Option<Mesh> {
    if !g.pose.preview {
        return None;
    }
    let mut b = Builder::default();
    model(&mut b, g, time, Some(size));
    b.upload(dev)
}
pub fn model(mesh: &mut Builder, g: &Game, time: f32, preview: Option<[f32; 2]>) {
    human(mesh, g, time, preview, None);
}
pub fn villager(mesh: &mut Builder, g: &Game, time: f32, r: &crate::sites::Resident) {
    human(mesh, g, time, None, Some(r));
}
fn human(
    mesh: &mut Builder,
    g: &Game,
    time: f32,
    preview: Option<[f32; 2]>,
    resident: Option<&crate::sites::Resident>,
) {
    let look = resident.map_or_else(|| g.dressed(), |r| r.outfit());
    let mut rig = Rig {
        mesh,
        preview,
        first: false,
    };
    let [
        sex,
        _,
        cut,
        hue,
        hat,
        coat,
        _,
        pants,
        boot,
        acc,
        helmet,
        chest,
        gloves,
        greaves,
    ] = look;
    let palette = Palette::new(look);
    let Palette { skin, shell, trim } = palette;
    let hair = [0x462b25, 0x9c4225, 0xd99a41, 0xceccbe, 0x211d26, 0x632b48][hue];
    let (leather, dark, brass, linen, red) = (0x87482b, 0x402c2a, 0xffb74b, 0xffebbd, 0xc54328);
    let shirt = if coat == 0 { shell } else { linen };
    let leg = [0x786049, 0x30445a, 0x412b3e][pants];
    let width = if sex == 0 { 0.453 } else { 0.393 };
    let show = preview.is_some();
    let fall = if let Some(r) = resident {
        r.fall
    } else if show {
        crate::game::Fall::default()
    } else {
        g.pose.fall
    };
    let brace = fall.crouch();
    let spread = fall.air();
    let stride = if show {
        g.pose.walking as i32 as f32
    } else {
        resident.map_or(g.pose.stride, |r| r.stride) * (1. - spread) * (1. - brace)
    };
    let phase = if show {
        time * 5.
    } else {
        resident.map_or(g.pose.phase, |r| r.phase)
    };
    let step = phase.sin() * stride;
    let riding = resident.is_none() && !show && g.eco.riding.is_some();
    let air = !show && resident.map_or(!g.grounded, |r| r.fall.down > 0.);
    // Lower the hips as the stance leg reaches forward. Counter-rotate the
    // ankle to keep the sole level through the supporting half of the step.
    let bop = 0.81 * ((step * 0.56).cos() - 1.);
    let root = if show {
        Joint(
            V::Y * bop,
            Q::from_rotation_x(0.14) * Q::from_rotation_y(g.pose.angle),
        )
    } else {
        Joint(
            resident.map_or(g.pos, |r| r.pos)
                + V::Y
                    * if riding {
                        0.48 - 0.16 * brace
                    } else {
                        bop - 0.104 * brace
                    },
            Q::from_rotation_y(PI - resident.map_or(g.yaw, |r| r.yaw)),
        )
    };
    // Pull the torso back from the eye so looking straight down reveals the
    // belt and legs without a head or collar covering the crosshair.
    let lower = resident.is_none() && g.pose.first() && !show;
    let root = if lower {
        root.child(-V::Z * 0.39, Q::IDENTITY)
    } else {
        root
    };
    let body = root.child(
        V::Y * 0.84,
        Q::from_rotation_y(-step * 0.11) * Q::from_rotation_x(0.06 * stride),
    );
    let head = body.child(
        V::Y * 0.718,
        Q::from_rotation_x(if show || resident.is_some() {
            -0.04
        } else {
            -g.pitch * 0.62
        }),
    );
    macro_rules! part {
        ($j:expr,$x:expr,$y:expr,$z:expr,$w:expr,$h:expr,$d:expr,$c:expr) => {
            rig.part($j, v3($x, $y, $z), v3($w, $h, $d), $c)
        };
    }
    if !lower {
        // Face, ears and hair, all local to the neck.
        part!(body, 0., 0.51, 0., 0.183, 0.17, 0.17, skin);
        part!(head, 0., 0., 0., 0.407, 0.403, 0.371, skin);
        part!(head, 0., -0.056, 0.197, 0.049, 0.046, 0.046, skin);
        part!(head, 0., -0.125, 0.189, 0.099, 0.018, 0.012, 0x994a34);
        for s in [-1., 1.] {
            part!(head, s * 0.213, -0.033, 0., 0.049, 0.095, 0.065, skin);
            part!(
                head,
                s * 0.102,
                -0.012,
                0.189,
                0.087,
                0.065,
                0.015,
                0xfff6de
            );
            part!(head, s * 0.092, -0.009, 0.2, 0.046, 0.066, 0.013, 0x254344);
            part!(head, s * 0.103, 0.009, 0.209, 0.014, 0.018, 0.009, 0xffffff);
            part!(head, s * 0.103, 0.054, 0.191, 0.099, 0.022, 0.016, hair);
            if sex == 1 {
                part!(head, s * 0.215, -0.09, 0.01, 0.028, 0.045, 0.034, brass);
            }
            if cut != 4 {
                part!(head, s * 0.2, 0.081, -0.045, 0.049, 0.202, 0.289, hair);
                part!(
                    head,
                    s * 0.193,
                    if cut >= 2 { -0.023 } else { 0.077 },
                    0.121,
                    0.044,
                    if cut >= 2 { 0.36 } else { 0.124 },
                    0.082,
                    hair
                );
                if cut == 3 {
                    part!(head, s * 0.212, 0.129, -0.13, 0.159, 0.178, 0.17, hair)
                }
            }
        }
        if cut != 4 {
            part!(head, 0., 0.182, -0.012, 0.449, 0.128, 0.439, hair);
            part!(head, 0., 0.023, -0.174, 0.418, 0.308, 0.098, hair);
            part!(head, -0.067, 0.126, 0.195, 0.227, 0.082, 0.048, hair);
            if cut == 1 {
                part!(head, -0.152, 0.098, 0.198, 0.092, 0.099, 0.062, hair)
            }
            if cut == 2 {
                for i in 0..5 {
                    part!(
                        head,
                        if i % 2 == 0 { -0.025 } else { 0.025 },
                        -0.132 - i as f32 * 0.091,
                        -0.232,
                        0.122,
                        0.12,
                        0.108,
                        if i == 4 { red } else { hair }
                    );
                }
            }
        }
        if let Some(a) = Armour::at(helmet) {
            a.helmet(&mut rig, head)
        } else {
            match hat {
                1 => {
                    part!(head, 0., 0.195, 0., 0.66, 0.043, 0.612, 0xcf8d42);
                    part!(head, 0., 0.276, 0., 0.471, 0.126, 0.44, 0xe5a551);
                    part!(head, 0., 0.239, 0., 0.48, 0.045, 0.45, leather);
                    part!(head, 0.135, 0.25, 0.238, 0.054, 0.052, 0.023, brass);
                }
                2 => {
                    part!(head, 0., 0.221, 0., 0.475, 0.185, 0.452, shell);
                    part!(head, 0., 0.16, 0., 0.502, 0.071, 0.477, trim);
                    part!(head, 0., 0.345, 0., 0.105, 0.097, 0.109, linen);
                }
                3 => {
                    part!(head, 0., 0.133, 0., 0.468, 0.058, 0.456, dark);
                    for s in [-1., 1.] {
                        part!(head, s * 0.104, 0.132, 0.231, 0.155, 0.109, 0.066, brass);
                        part!(head, s * 0.104, 0.132, 0.265, 0.119, 0.077, 0.017, 0x337a88);
                    }
                }
                _ => {}
            }
        }
    }
    part!(body, 0., 0.214, 0., width - 0.025, 0.519, 0.254, shirt);
    if coat == 1 || coat == 2 {
        part!(body, 0., 0.217, -0.113, width, 0.523, 0.087, shell);
        for s in [-1., 1.] {
            part!(
                body,
                s * (width / 4. + 0.019),
                0.219,
                0.005,
                width / 2. - 0.035,
                0.512,
                0.294,
                shell
            );
            part!(body, s * 0.059, 0.31, 0.155, 0.034, 0.287, 0.029, trim);
            part!(body, s * 0.158, 0.24, 0.157, 0.075, 0.073, 0.028, trim);
        }
        if coat == 2 {
            part!(body, 0., -0.116, -0.092, width + 0.044, 0.268, 0.173, shell)
        }
    }
    if coat == 3 {
        part!(body, 0., 0.116, 0.147, 0.354, 0.582, 0.047, shell);
        part!(body, 0., 0.198, 0.18, 0.188, 0.118, 0.03, trim);
    }
    if pants == 2 {
        part!(body, 0., -0.119, 0., 0.514, 0.228, 0.343, shell);
        part!(body, 0., -0.23, 0., 0.526, 0.044, 0.357, trim);
    }
    part!(body, 0., 0.034, 0.002, width + 0.022, 0.079, 0.337, dark);
    part!(body, 0., 0.034, 0.18, 0.105, 0.075, 0.03, brass);
    part!(body, 0., 0.034, 0.197, 0.058, 0.039, 0.01, leather);
    if let Some(a) = Armour::at(chest) {
        a.torso(&mut rig, body, width)
    }
    if !lower && acc == 1 {
        part!(body, 0., 0.492, 0., 0.413, 0.12, 0.377, red);
        part!(body, 0.114, 0.335, 0.205, 0.114, 0.255, 0.055, red);
        part!(body, 0.114, 0.222, 0.209, 0.118, 0.035, 0.058, brass);
    }
    if !lower && acc == 2 {
        for k in 0..7 {
            part!(
                body,
                -0.162 + k as f32 * 0.062,
                0.443 - k as f32 * 0.062,
                0.179,
                0.074,
                0.087,
                0.02,
                leather
            );
        }
        part!(body, 0.208, 0.006, 0.223, 0.203, 0.18, 0.109, leather);
        part!(body, 0.208, 0.038, 0.285, 0.211, 0.081, 0.033, 0xb87341);
        part!(body, 0.208, 0.01, 0.307, 0.04, 0.061, 0.02, brass);
    }
    if !lower && acc == 3 {
        part!(body, 0., 0.223, -0.231, 0.394, 0.424, 0.207, leather);
        part!(body, 0., 0.34, -0.33, 0.41, 0.147, 0.062, 0xb87039);
        part!(body, 0., 0.447, -0.27, 0.502, 0.117, 0.142, 0xc6a061);
        for s in [-1., 1.] {
            part!(body, s * 0.127, 0.302, -0.291, 0.049, 0.297, 0.152, dark);
            part!(body, s * 0.127, 0.235, -0.368, 0.055, 0.059, 0.018, brass);
            part!(body, s * 0.159, 0.35, 0.164, 0.061, 0.269, 0.043, leather);
        }
    }
    for s in [-1., 1.] {
        // Knees bend back during the recovery half of each step. Boots follow the shin.
        let lift = if riding {
            1.2
        } else if air {
            0.5 + s * (0.26 - 0.17 * spread)
        } else {
            (stride * (s * phase.cos()).max(0.) + brace * 1.06).min(1.1)
        };
        let thigh = root.child(
            v3(s * if riding { 0.358 } else { 0.115 }, 0.808, 0.),
            Q::from_rotation_x(if riding {
                -1.17
            } else {
                -s * step * 0.59 - lift * 0.39
            }),
        );
        let shin = thigh.child(-V::Y * 0.376, Q::from_rotation_x(lift * 0.97 + 0.04));
        let foot = shin.child(
            -V::Y * 0.36,
            Q::from_rotation_x((s * step * 0.59 - 0.04) * (1. - lift)),
        );
        part!(thigh, 0., -0.159, 0., 0.212, 0.43, 0.232, leg);
        part!(shin, 0., -0.123, 0., 0.194, 0.313, 0.201, leg);
        let h = [0.123, 0.24, 0.284][boot];
        part!(shin, 0., h * 0.5 - 0.386, 0., 0.209, h, 0.228, leather);
        part!(
            shin,
            0.,
            h - 0.397,
            0.,
            0.22,
            0.054,
            0.246,
            if boot == 2 { linen } else { dark }
        );
        part!(foot, 0., 0.001, 0.045, 0.213, 0.113, 0.323, leather);
        part!(foot, 0., -0.053, 0.045, 0.219, 0.038, 0.33, dark);
        if let Some(a) = Armour::at(greaves) {
            a.leg(&mut rig, thigh, shin, foot)
        }
        if lower {
            continue;
        }
        let mut swing = s * step * 0.54;
        let mut bend = 0.23 + stride * 0.33;
        if !show && resident.is_none() {
            if s < 0. {
                swing -= 0.16 + g.pose.action() * 1.17;
                bend += 0.12 + g.pose.action() * 0.34;
                if g.held() != AIR {
                    swing -= 0.09;
                    bend += 0.22;
                }
            }
            swing += (-0.74 - swing) * g.pose.guard;
            bend += (1.14 - bend) * g.pose.guard;
        }
        let shoulder = body.child(
            v3(s * (width * 0.5 + 0.091), 0.405, 0.),
            Q::from_rotation_z(s * (0.101 + 0.52 * spread + 0.17 * brace))
                * Q::from_rotation_x(swing),
        );
        let fore = shoulder.child(-V::Y * 0.293, Q::from_rotation_x(-bend));
        let sleeve = if coat == 3 { linen } else { shell };
        part!(shoulder, 0., -0.102, 0., 0.174, 0.36, 0.216, sleeve);
        part!(shoulder, 0., -0.246, 0., 0.183, 0.057, 0.225, trim);
        if let Some(a) = Armour::at(chest) {
            a.shoulder(&mut rig, shoulder, s)
        }
        rig.arm(fore, look, palette, s, Armour::at(gloves));
        if s < 0. && !show && resident.is_none() {
            let hand = fore.child(v3(-0.035, -0.286, 0.066), Q::IDENTITY);
            // Tilt the grip outward so the silhouette clears the right shoulder.
            let rotation = if mat(g.held()).uses > 0 {
                Q::from_rotation_y(-0.46) * Q::from_rotation_x(-0.29) * Q::from_rotation_z(1.27)
            } else {
                Q::from_rotation_x(bend - swing) * Q::from_rotation_y(0.36)
            };
            rig.held(g, Joint(hand.0, hand.1 * rotation));
        }
    }
}
