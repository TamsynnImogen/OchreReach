// Species rigs are expressed in units of adult shoulder height, facing local +Z.
use super::*;
use crate::ecology::Animal;
use glam::Quat as Q;
const INK: u32 = 0x252028;
const LIGHT: u32 = 0xffefce;
const HORN: u32 = 0xdab687;
const FOOT: u32 = 0x433333;
const SIDES2: [f32; 2] = [-1., 1.];
fn tint(c: u32, f: f32) -> u32 {
    [0, 8, 16]
        .into_iter()
        .map(|i| ((((c >> i) & 255) as f32 * f).min(255.) as u32) << i)
        .sum()
}
struct Model<'a> {
    m: &'a mut Builder,
    animal: &'a Animal,
    base: V,
    rot: Q,
    scale: f32,
    light: f32,
    time: f32,
}
impl Builder {
    pub(super) fn animal(&mut self, a: &Animal, time: f32) {
        let mut model = Model {
            m: self,
            animal: a,
            base: a.point() + V::Y * a.size() * 0.074 * a.fall.air(),
            rot: Q::from_rotation_y(a.angle) * Q::from_rotation_x(0.139 * a.fall.air()),
            scale: a.size(),
            light: a.coat * (1. + a.flash * 2.),
            time: time + a.id as f32 * 0.71,
        };
        match a.spec().shape.as_str() {
            "fowl" | "bird" => model.bird(),
            "wing" | "bug" | "worm" => model.insect(),
            "fish" => model.fish(),
            "frog" | "lizard" | "shell" => model.low(),
            _ => model.mammal(),
        }
    }
}
impl Model<'_> {
    fn block(&mut self, p: V, size: V, c: u32) {
        self.part(p, size, c, Q::IDENTITY)
    }
    fn part(&mut self, p: V, size: V, c: u32, q: Q) {
        self.m.painted(
            self.base + self.rot * (p * self.scale),
            size * self.scale,
            c,
            self.light,
            self.rot * q,
        )
    }
    fn link(&mut self, a: V, b: V, w: f32, d: f32, c: u32) {
        let axis = b - a;
        if axis.length_squared() < 1e-7 {
            return;
        }
        self.part(
            (a + b) * 0.5,
            v3(w, d, axis.length() + 0.014),
            c,
            Q::from_rotation_arc(V::Z, axis.normalize()),
        )
    }
    fn eyes(&mut self, p: V, x: f32, r: f32) {
        let shut = self.animal.sleeping || self.time.rem_euclid(4.3) < 0.085;
        for s in SIDES2 {
            let e = p + V::X * x * s;
            self.block(e, v3(r, if shut { r * 0.22 } else { r }, r * 0.82), INK);
            if !shut {
                self.block(
                    e + v3(s * r * 0.34, r * 0.28, r * 0.32),
                    V::splat(r * 0.37),
                    0xfffcea,
                )
            }
        }
    }
    fn mammal(&mut self) {
        let a = self.animal;
        let n = a.spec().name.as_str();
        let kind = a.spec().shape.as_str();
        let c = match n {
            "Bighorn sheep" if a.regrow > 0. => 0xccac91,
            "Sheep" if a.regrow > 0. => 0xd7b19e,
            _ => a.spec().rgb,
        };
        let dark = tint(a.spec().rgb, 0.66);
        let pale = tint(c, 1.21);
        let hoof = matches!(
            kind,
            "bull" | "horse" | "deer" | "goat" | "sheep" | "ram" | "pig"
        );
        let neck = matches!(kind, "horse" | "deer");
        let rabbit = kind == "rabbit";
        let air = a.fall.air();
        let land = a.fall.crouch();
        let graze = if a.sleeping {
            if neck { 0.35 } else { 0.10 }
        } else if hoof && a.stride < 0.1 && a.fall.down == 0. && land == 0. {
            ((self.time * 0.75).sin() * 1.8 - 0.86).clamp(0., 1.)
                * if neck {
                    0.72
                } else if matches!(n, "Bison" | "Pig") {
                    0.28
                } else {
                    0.54
                }
        } else {
            0.
        };
        let phase = a.step;
        let stride = if a.sleeping {
            0.
        } else {
            a.stride * (1. - air) * (1. - land)
        };
        // Chest breadth, depth, trunk length, belly clearance, head scale.
        let (w, h, l, leg, head) = match n {
            "Bison" => (0.74, 0.70, 1.31, 0.34, 1.22),
            "Cow" => (0.65, 0.63, 1.31, 0.37, 1.06),
            "Mule deer" | "Elk" => (0.41, 0.43, 1.03, 0.54, 0.82),
            "Horse" | "Wild horse" | "Donkey" => (0.53, 0.55, 1.14, 0.46, 0.86),
            "Sheep" if a.regrow > 0. => (0.55, 0.5, 1.08, 0.36, 0.96),
            "Sheep" => (0.73, 0.68, 1.15, 0.32, 0.96),
            "Bighorn sheep" if a.regrow > 0. => (0.41, 0.39, 1.02, 0.49, 0.86),
            "Goat" | "Mountain goat" | "Bighorn sheep" => (0.51, 0.5, 1.05, 0.46, 0.86),
            "Pig" => (0.78, 0.67, 1.38, 0.26, 1.14),
            "Rabbit" | "Jackrabbit" => (0.54, 0.55, 0.79, 0.16, 1.02),
            "Black bear" => (0.75, 0.69, 1.38, 0.32, 1.02),
            "Marmot" | "Beaver" => (0.67, 0.59, 1.24, 0.16, 1.),
            "Otter" => (0.48, 0.44, 1.61, 0.19, 0.87),
            "Cat" | "Squirrel" | "Ringtail" => (0.46, 0.49, 1.07, 0.38, 0.99),
            _ => (0.45, 0.49, 1.14, 0.43, 0.94),
        };
        let rise = if rabbit {
            phase.sin().max(0.) * 0.21
        } else {
            0.041 * phase.sin().abs()
        };
        let clearance = if a.sleeping {
            0.07
        } else {
            leg * (1. - 0.34 * land)
        };
        let y = clearance + h * 0.5 + rise * stride + 0.008 * (self.time * 3.).sin();
        let chest = v3(0., y, l * 0.30);
        let haunch = v3(0., y + if rabbit { 0.066 } else { 0. }, -l * 0.327);
        self.block(v3(0., y, 0.), v3(w, h * 0.9, l * 0.75), c);
        self.block(chest, v3(w * 0.91, h, l * 0.45), c);
        self.block(haunch, v3(w * 0.94, h * 0.96, l * 0.395), c);
        self.block(
            v3(0., y + h * 0.45, -0.024),
            v3(w * 0.75, h * 0.175, l * 0.78),
            if n == "Coyote" { dark } else { c },
        );
        self.block(
            v3(0., y - h * 0.425, 0.041),
            v3(w * 0.79, h * 0.135, l * 0.65),
            if matches!(n, "Fox" | "Mule deer" | "Rabbit") {
                LIGHT
            } else {
                pale
            },
        );
        if n == "Bison" || n == "Black bear" {
            self.block(
                chest + v3(0., h * 0.32, -0.07),
                v3(w * 0.94, h * 0.72, l * 0.46),
                dark,
            )
        }
        if n == "Sheep" && a.regrow == 0. {
            for i in -2..=2 {
                self.block(
                    v3(0., y + 0.053, i as f32 * 0.21),
                    v3(
                        w + 0.07 - 0.023 * (i * i) as f32,
                        h + 0.065 - 0.025 * (i * i) as f32,
                        0.24,
                    ),
                    if i % 2 == 0 { 0xf5ebd8 } else { 0xe4dcc6 },
                );
            }
        }
        for s in SIDES2 {
            if n == "Cow" {
                for (x, z, dy, b, d) in [
                    (0.51, -0.2, 0.09, 0.36, 0.39),
                    (0.51, 0.2, -0.06, 0.21, 0.19),
                    (0.47, 0.37, 0.08, 0.33, 0.18),
                    (0.51, -0.09, -0.08, 0.22, 0.20),
                ] {
                    self.block(v3(s * w * x, y + dy, z * l), v3(0.043, b, d), 0x453637)
                }
                self.block(
                    v3(s * 0.13, y - h * 0.47, -0.26),
                    v3(0.19, 0.15, 0.25),
                    0xd99482,
                );
            }
            if matches!(n, "Cat" | "Squirrel" | "Ringtail") {
                for i in -1..=1 {
                    self.block(
                        v3(s * w * 0.497, y + 0.08, i as f32 * 0.16),
                        v3(0.023, 0.22, 0.06),
                        dark,
                    )
                }
            }
            for end in SIDES2 {
                let back = end < 0.;
                let x = s * w * 0.31;
                let z = end * l * 0.33;
                let cycle = if rabbit {
                    phase + end * 0.66
                } else {
                    phase + if s == end { 0. } else { std::f32::consts::PI }
                };
                // Fold hind legs and reach with the front feet, then flex both
                // knees on contact while the feet stay at the ground plane.
                let kick = cycle.sin() * stride + air * if back { -0.44 } else { 0.62 };
                let fold = (if back { 0.31 } else { 0.10 }) * leg * air;
                let lift = cycle.cos().max(0.) * stride;
                let hip = v3(x, y + 0.018, z);
                let knee = v3(
                    x,
                    y * 0.54 + fold * 0.52,
                    z + if back { 0.104 } else { -0.017 } + kick * leg * 0.20
                        - end * (land * 0.095 + air * 0.065),
                );
                let ankle = v3(
                    x,
                    0.125 + lift * 0.095 + fold,
                    z + if back { -0.047 } else { 0. } + kick * leg * 0.46,
                );
                let foot = v3(
                    x,
                    0.052 + lift * 0.099 + fold,
                    z + 0.032 + kick * leg * 0.52,
                );
                let width = if kind == "deer" {
                    0.081
                } else if n == "Black bear" {
                    0.217
                } else if rabbit && back {
                    0.208
                } else {
                    w * 0.237
                };
                if !a.sleeping {
                    self.link(
                        hip,
                        knee,
                        width * 1.23,
                        width * if back { 1.61 } else { 1.14 },
                        c,
                    );
                    self.link(
                        knee,
                        ankle,
                        width * 0.79,
                        width * 0.80,
                        if matches!(n, "Fox" | "Horse" | "Bison") {
                            dark
                        } else {
                            c
                        },
                    );
                    self.link(
                        ankle,
                        foot,
                        width * 0.8,
                        width * 0.91,
                        if hoof { dark } else { pale },
                    );
                }
                self.block(
                    foot,
                    v3(
                        width * 1.08,
                        0.105,
                        width * if rabbit { 1.98 } else { 1.33 },
                    ),
                    if hoof {
                        FOOT
                    } else if n == "Fox" {
                        INK
                    } else {
                        dark
                    },
                );
            }
        }
        let height = if neck {
            0.49
        } else if matches!(n, "Bison" | "Pig" | "Beaver" | "Black bear") {
            0.056
        } else {
            0.244
        };
        let p = v3(
            0.,
            (y + height - graze).max(if kind == "horse" { 0.30 } else { 0.20 })
                + phase.sin() * stride * 0.025,
            l * 0.5 + if neck { 0.21 } else { 0.12 } + graze * 0.22,
        );
        let wool = matches!(n, "Sheep" | "Bison" | "Bighorn sheep");
        let face = if n == "Sheep" {
            0x6c5347
        } else if wool {
            dark
        } else {
            c
        };
        self.link(chest, p, w * 0.58, w * 0.62, face);
        if kind == "horse" {
            self.link(
                chest + v3(0., 0.19, -0.11),
                p + v3(0., 0.13, -0.12),
                0.109,
                0.23,
                0x3c2928,
            );
        }
        if a.domestic() {
            self.link(
                chest.lerp(p, 0.55),
                chest.lerp(p, 0.72),
                w * 0.68,
                w * 0.71,
                0x238c88,
            );
        }
        let hs = head * if a.age < 300. { 1.17 } else { 1. };
        self.block(p, v3(0.368, 0.338, 0.332) * hs, face);
        self.block(
            p + v3(0., 0.022, 0.155) * hs,
            v3(0.315, 0.244, 0.119) * hs,
            face,
        );
        let muzzle = match kind {
            "horse" => 0.365,
            "deer" | "dog" => 0.294,
            "rabbit" | "cat" => 0.191,
            _ => 0.227,
        };
        let down = if kind == "horse" { 0.201 } else { 0.085 };
        let snout = p + v3(0., -down, muzzle) * hs;
        let lip = match n {
            "Pig" | "Cow" => 0xd78c86,
            "Sheep" | "Bison" => 0x493635,
            "Mule deer" | "Fox" | "Rabbit" | "Goat" => LIGHT,
            _ => tint(face, 1.12),
        };
        self.link(p, snout, 0.213 * hs, 0.172 * hs, lip);
        self.block(snout, v3(0.205, 0.124, 0.085) * hs, lip);
        if matches!(kind, "horse" | "bull" | "pig") {
            for s in SIDES2 {
                self.block(
                    snout + v3(s * 0.061, 0.014, 0.044) * hs,
                    v3(0.036, 0.039, 0.013) * hs,
                    FOOT,
                )
            }
        } else {
            self.block(
                snout + v3(0., 0.031, 0.042) * hs,
                v3(0.105, 0.053, 0.038) * hs,
                INK,
            )
        }
        if n == "Sheep" && a.regrow == 0. {
            self.block(p + v3(0., 0.168, 0.), v3(0.37, 0.089, 0.274), 0xf0ddbf);
        }
        if n == "Fox" || n == "Mule deer" || n == "Ringtail" {
            for s in SIDES2 {
                self.block(
                    p + v3(s * 0.147, -0.042, 0.149) * hs,
                    v3(0.116, 0.101, 0.154) * hs,
                    LIGHT,
                );
            }
        }
        self.eyes(p + v3(0., 0.047, 0.207) * hs, 0.157 * hs, 0.067 * hs);
        if n == "Cow" || kind == "horse" {
            self.block(
                p + v3(0., 0.088, 0.208) * hs,
                v3(0.081, 0.15, 0.024) * hs,
                if n == "Cow" { FOOT } else { LIGHT },
            )
        }
        if kind == "goat" {
            self.block(snout - v3(0., 0.124, 0.038), v3(0.094, 0.155, 0.093), pale)
        }
        for s in SIDES2 {
            let ear = p + v3(0.137 * s, 0.128, -0.062) * hs;
            let tip = ear
                + v3(
                    s * if hoof && !neck { 0.152 } else { 0.077 },
                    if rabbit {
                        0.399
                    } else if n == "Donkey" {
                        0.256
                    } else if kind == "dog" && n == "Dog" {
                        -0.178
                    } else {
                        0.125
                    },
                    -0.063,
                ) * hs;
            self.link(ear, tip, 0.103 * hs, 0.094 * hs, face);
            self.link(
                ear + V::Z * 0.047 * hs,
                ear.lerp(tip, 0.81) + V::Z * 0.047 * hs,
                0.051 * hs,
                0.029 * hs,
                if rabbit || kind == "cat" {
                    0xd39380
                } else {
                    dark
                },
            );
            if a.age >= 300. {
                let root = p + v3(0.096 * s, 0.139, -0.013);
                match kind {
                    "deer" if !a.female => {
                        let mid = root + v3(0.194 * s, 0.211, -0.08);
                        let fork = mid + v3(0.111 * s, 0.237, -0.126);
                        self.link(root, mid, 0.063, 0.065, HORN);
                        self.link(mid, fork, 0.056, 0.052, HORN);
                        for t in [0., 0.55, 1.] {
                            let start = mid.lerp(fork, t);
                            self.link(
                                start,
                                start + v3(-0.035 * s, 0.142, 0.113),
                                0.034,
                                0.039,
                                LIGHT,
                            );
                        }
                    }
                    "ram" => {
                        let mut last = root;
                        for j in 1..=8 {
                            let t = j as f32 * 0.666;
                            let end = p + v3(
                                s * (0.198 + 0.018 * j as f32),
                                0.099 + 0.176 * t.cos(),
                                -0.008 - 0.186 * t.sin(),
                            );
                            self.link(
                                last,
                                end,
                                0.134 - 0.009 * j as f32,
                                0.128 - 0.008 * j as f32,
                                if j % 2 == 0 { HORN } else { 0xb78c55 },
                            );
                            last = end;
                        }
                    }
                    "bull" | "goat" => {
                        let mid = root
                            + if kind == "bull" {
                                v3(s * 0.193, 0.024, 0.012)
                            } else {
                                v3(s * 0.042, 0.129, -0.066)
                            };
                        self.link(root, mid, 0.077, 0.065, HORN);
                        self.link(mid, mid + v3(s * 0.043, 0.107, -0.061), 0.041, 0.044, LIGHT);
                    }
                    _ => {}
                }
            }
        }
        let root = haunch + v3(0., h * 0.24, -l * 0.166);
        let sway = (self.time * 3.).sin() * 0.112;
        match kind {
            "horse" | "bull" => {
                let tip = root + v3(sway, -0.475f32.min(root.y - 0.2), -0.14);
                self.link(root, tip, 0.098, 0.11, dark);
                self.link(tip, tip + v3(sway * 0.4, -0.17, -0.035), 0.135, 0.12, FOOT);
            }
            "cat" | "dog" => {
                let mut last = root;
                for i in 1..=6 {
                    let u = i as f32 / 6.;
                    let lift = match n {
                        "Cat" | "Squirrel" => u * 0.7,
                        "Otter" => -u * 0.25,
                        _ => u * (u - 0.78) * 0.67,
                    };
                    let tip = root
                        + v3(
                            sway * u,
                            lift,
                            if n == "Squirrel" {
                                -0.3 * (u * 3.).sin()
                            } else {
                                -0.815 * u
                            },
                        );
                    let col = if n == "Ringtail" && i % 2 == 0 {
                        INK
                    } else if i == 6 && n == "Fox" {
                        LIGHT
                    } else {
                        c
                    };
                    let r = match n {
                        "Fox" | "Squirrel" => 0.197,
                        "Cat" => 0.081,
                        _ => 0.126,
                    };
                    self.link(last, tip, r, r, col);
                    last = tip;
                }
            }
            _ if n == "Beaver" => {
                self.link(root, root + v3(sway, -0.299, -0.71), 0.31, 0.085, FOOT)
            }
            _ => self.block(
                root,
                v3(0.144, 0.159, 0.155),
                if rabbit || kind == "deer" { LIGHT } else { c },
            ),
        }
    }
    fn bird(&mut self) {
        let a = self.animal;
        let n = a.spec().name.as_str();
        let c = a.spec().rgb;
        let air = a.fall.air();
        let fly = a.spec().shape == "bird" && !a.sleeping;
        let bat = n == "Bat";
        let poultry = n == "Chicken";
        let water = matches!(n, "Goose" | "Duck");
        let beak = 0xe89933;
        let y = if fly {
            0.53 + 0.084 * (self.time * 5.).sin()
        } else if a.sleeping {
            0.29
        } else {
            0.5 + 0.03 * a.step.sin().abs() * a.stride - 0.12 * a.fall.crouch()
        };
        let body = v3(0., y, 0.);
        let breast = if n == "Duck" { 0x84422a } else { c };
        self.block(
            body,
            v3(0.57, 0.46, 0.88),
            if n == "Duck" { 0xb5ada2 } else { c },
        );
        self.block(body + v3(0., 0.02, 0.31), v3(0.49, 0.47, 0.44), breast);
        let head = body
            + v3(
                0.,
                if fly {
                    0.12
                } else if n == "Goose" {
                    0.75
                } else if water {
                    0.32
                } else {
                    0.46
                },
                if fly { 0.51 } else { 0.43 },
            );
        let color = if n == "Eagle" { LIGHT } else { c };
        self.link(body + v3(0., 0., 0.32), head, 0.238, 0.263, color);
        self.block(head, v3(0.331, 0.32, 0.357), color);
        self.eyes(head + v3(0., 0.039, 0.117), 0.158, 0.066);
        if !bat {
            self.block(
                head + v3(0., -0.035, 0.226),
                v3(
                    if water { 0.226 } else { 0.136 },
                    0.081,
                    if water { 0.26 } else { 0.166 },
                ),
                beak,
            );
            self.block(
                head + v3(0., -0.087, 0.224),
                v3(0.128, 0.042, 0.129),
                0xba5f29,
            );
        }
        if poultry {
            for i in -1..=1 {
                self.block(
                    head + v3(0., 0.17 - 0.026 * (i * i) as f32, 0.089 * i as f32),
                    v3(0.099, 0.153, 0.089),
                    0xb43127,
                )
            }
            self.block(
                head + v3(0., -0.178, 0.169),
                v3(0.139, 0.127, 0.093),
                0xba3331,
            );
        }
        for s in SIDES2 {
            if bat {
                self.link(
                    head + v3(0.11 * s, 0.1, 0.),
                    head + v3(0.159 * s, 0.33, -0.05),
                    0.122,
                    0.1,
                    0x9b7367,
                )
            }
            if fly {
                let flap = (self.time * if bat { 14. } else { 5.5 }).sin() * 0.68;
                let joint = body + v3(0.2 * s, 0.083, 0.14);
                let elbow = joint + v3(0.76 * flap.cos() * s, 0.75 * flap.sin(), -0.125);
                self.link(joint, elbow, 0.592, 0.099, c);
                for i in 0..6 {
                    let j = i as f32;
                    let start = elbow + v3(0., 0., 0.244 - 0.103 * j);
                    let tip = start
                        + v3(
                            s * (0.962 - 0.059 * j) * flap.cos(),
                            0.62 * (flap - 0.23).sin(),
                            -0.095 - j * 0.052,
                        );
                    self.link(
                        start,
                        tip,
                        0.134,
                        0.057,
                        if i % 2 == 0 { tint(c, 0.7) } else { c },
                    );
                }
            } else {
                let wing = Q::from_rotation_z(s * air * (1.05 + 0.38 * (self.time * 24.).sin()));
                let joint = body + v3(0.276 * s, 0.166, -0.068);
                self.part(
                    joint + wing * v3(0.002 * s, -0.126, 0.),
                    v3(0.119, 0.313, 0.604),
                    tint(c, 0.86),
                    wing,
                );
                for i in 0..3 {
                    self.part(
                        joint
                            + wing
                                * v3(0.036 * s, -0.063 - i as f32 * (0.085 + 0.065 * air), -0.177),
                        v3(0.079, 0.068, 0.47 - i as f32 * 0.051),
                        if n == "Duck" && i == 1 {
                            0x426ca2
                        } else {
                            tint(c, 0.74)
                        },
                        wing,
                    );
                }
                if !a.sleeping {
                    let foot = v3(
                        0.138 * s,
                        0.048 + 0.1 * (a.step.cos() * s).max(0.) * a.stride,
                        0.144 * s * a.step.sin() * a.stride * (1. - air) + 0.11 * air,
                    );
                    self.link(body + v3(0.138 * s, -0.14, 0.), foot, 0.068, 0.069, beak);
                    self.block(
                        foot + V::Z * 0.061,
                        v3(if water { 0.209 } else { 0.115 }, 0.08, 0.238),
                        beak,
                    )
                }
            }
            self.link(
                body - v3(0., 0., 0.29),
                body + v3(s * 0.153, if poultry { 0.308 } else { 0.053 }, -0.72),
                0.223,
                0.096,
                if n == "Eagle" { LIGHT } else { tint(c, 0.78) },
            );
        }
    }
    fn fish(&mut self) {
        let a = self.animal;
        let n = a.spec().name.as_str();
        let c = a.spec().rgb;
        let center = v3(0., 0.43, 0.);
        self.block(center, v3(0.58, 0.68, 1.66), c);
        self.block(
            center + v3(0., -0.279, 0.),
            v3(0.49, 0.19, 1.41),
            tint(c, 1.37),
        );
        self.block(center + V::Z * 0.83, v3(0.535, 0.51, 0.51), tint(c, 0.92));
        self.eyes(center + v3(0., 0.066, 0.938), 0.259, 0.119);
        self.block(center + V::Z * 1.092, v3(0.34, 0.066, 0.046), FOOT);
        self.block(center + V::Y * 0.386, v3(0.063, 0.288, 0.56), tint(c, 0.76));
        let tail = center + v3(0.26 * (self.time * 5. + a.step).sin(), 0., -1.34);
        self.link(center - V::Z * 0.64, tail, 0.331, 0.375, c);
        for s in SIDES2 {
            self.link(
                tail,
                tail + v3(0., 0.296 * s, -0.38),
                0.084,
                0.235,
                tint(c, 0.79),
            );
            self.link(
                center + v3(0.21 * s, 0., 0.4),
                center + v3(s * 0.54, -0.17, 0.061),
                0.24,
                0.084,
                tint(c, 0.74),
            );
            for i in 0..5 {
                self.block(
                    center + v3(s * 0.29, 0.11 * (i % 2) as f32, 0.484 - 0.25 * i as f32),
                    v3(0.029, 0.077, 0.129),
                    if n == "Trout" {
                        0xcc806b
                    } else {
                        tint(c, 0.69)
                    },
                )
            }
            if n == "Catfish" {
                self.link(
                    center + v3(0.11 * s, 0., 1.),
                    center + v3(0.559 * s, -0.216, 1.26),
                    0.028,
                    0.023,
                    INK,
                )
            }
        }
    }
    fn low(&mut self) {
        let a = self.animal;
        let n = a.spec().name.as_str();
        let c = a.spec().rgb;
        let shell = n == "Tortoise";
        let frog = n == "Frog";
        let claw = n == "Crayfish";
        let l = if frog { 0.9 } else { 1.69 };
        let body = v3(0., 0.34 - 0.08 * a.fall.crouch(), 0.);
        let head = body + v3(0., 0.055, l * 0.55);
        self.block(body, v3(if shell { 1.24 } else { 0.661 }, 0.383, l), c);
        self.block(
            head,
            v3(if frog { 0.852 } else { 0.491 }, 0.327, 0.489),
            tint(c, 1.18),
        );
        self.eyes(
            head + v3(0., 0.157, 0.139),
            if frog { 0.31 } else { 0.215 },
            0.097,
        );
        if shell {
            self.block(body + V::Y * 0.245, v3(1.19, 0.417, 1.563), 0x604c33);
            for i in -1..=1 {
                for j in -1..=1 {
                    let r = (i * i + j * j) as f32;
                    self.block(
                        body + v3(i as f32 * 0.38, 0.487 - r * 0.066, j as f32 * 0.493),
                        v3(0.339, 0.226, 0.443),
                        if i == 0 { 0x9a813e } else { 0x856435 },
                    );
                }
            }
        } else if !frog {
            let mut tail = body - V::Z * 0.68;
            for i in 1..=5 {
                let r = i as f32;
                let tip = body
                    + v3(
                        0.19 * (r * 0.67 + self.time * 3.).sin(),
                        -0.02 * r,
                        -0.68 - r * 0.32,
                    );
                self.link(tail, tip, 0.454 - 0.076 * r, 0.23 - 0.035 * r, c);
                tail = tip;
            }
        }
        for s in SIDES2 {
            for j in 0..if claw { 4 } else { 2 } {
                let t = j as f32 / if claw { 3. } else { 1. };
                let knee = v3(
                    if shell { 0.69 } else { 0.55 } * s,
                    0.269 + 0.061 * a.fall.air(),
                    l * (t - 0.5) * 0.77,
                );
                let f = knee
                    + v3(
                        0.095 * s,
                        -0.185,
                        0.198 + 0.19 * a.step.sin() * s * a.stride * (2. * t - 1.),
                    );
                let r = if claw {
                    0.061
                } else if frog && j == 0 {
                    0.29
                } else {
                    0.167
                };
                self.link(body + V::Z * knee.z * 0.76, knee, r, r, c);
                self.link(knee, f, r * 0.87, r * 0.86, tint(c, 0.79));
            }
            if claw {
                let end = head + v3(0.674 * s, 0., 0.486);
                self.link(head, end, 0.12, 0.124, c);
                self.block(end, v3(0.31, 0.27, 0.44), c);
                for i in SIDES2 {
                    self.block(end + v3(0.104 * i, 0., 0.32), v3(0.081, 0.159, 0.262), c)
                }
            }
        }
    }
    fn insect(&mut self) {
        let a = self.animal;
        let n = a.spec().name.as_str();
        let c = a.spec().rgb;
        let fly = a.spec().shape == "wing";
        if n == "Earthworm" {
            for i in -6..=6 {
                let t = i as f32;
                self.block(
                    v3(0.18 * (self.time * 3. + t * 0.55).sin(), 0.11, 0.188 * t),
                    v3(0.257, 0.214, 0.222),
                    if i % 2 == 0 { c } else { tint(c, 0.8) },
                )
            }
            return;
        }
        let body = v3(
            0.,
            if fly {
                0.55 + 0.17 * (self.time * 6.).sin()
            } else {
                0.41 - 0.066 * a.fall.crouch()
            },
            0.,
        );
        let wings = if n == "Butterfly" {
            1.43
        } else if n == "Dragonfly" {
            1.36
        } else {
            0.893
        };
        let insect = if n == "Butterfly" || n == "Dragonfly" {
            0.208
        } else {
            0.572
        };
        self.block(body, v3(insect, 0.431, 1.137), c);
        self.block(body + V::Z * 0.52, v3(0.431, 0.341, 0.379), INK);
        self.eyes(body + v3(0., 0.045, 0.697), 0.151, 0.099);
        if n == "Bee" {
            for z in [-0.39, 0., 0.289] {
                self.block(body + V::Z * z, v3(0.596, 0.449, 0.135), INK)
            }
        } else if n == "Dragonfly" {
            self.block(body - V::Z * 0.944, v3(0.141, 0.158, 1.47), c)
        } else if n == "Firefly" {
            self.block(body - V::Z * 0.529, V::splat(0.371), 0xfff369)
        } else if n == "Ant" || n == "Spider" {
            self.block(body - V::Z * 0.469, v3(0.673, 0.629, 0.671), tint(c, 0.81))
        } else if n == "Ladybird" || n == "Beetle" {
            self.block(body + V::Y * 0.112, v3(0.771, 0.523, 0.879), c);
        }
        for s in SIDES2 {
            let count = if n == "Spider" { 4 } else { 3 };
            for i in 0..count {
                let f = i as f32 / (count - 1) as f32 - 0.5;
                let knee = body
                    + v3(
                        s * 0.48,
                        if n == "Grasshopper" && i == 0 {
                            0.413
                        } else {
                            0.056
                        },
                        f * 0.948,
                    );
                self.link(body + V::Z * f * 0.66, knee, 0.069, 0.072, INK);
                self.link(
                    knee,
                    v3(
                        s * 0.709,
                        0.052,
                        knee.z + 0.11 * a.stride * a.step.sin() * s,
                    ),
                    0.063,
                    0.064,
                    INK,
                );
                if n == "Ladybird" {
                    self.block(
                        body + v3(s * 0.211, 0.38, f * 0.626),
                        v3(0.119, 0.035, 0.12),
                        INK,
                    )
                }
            }
            self.link(
                body + V::Z * 0.6,
                body + v3(s * 0.32, 0.386, 0.85),
                0.045,
                0.042,
                INK,
            );
            if fly {
                let flap = if a.sleeping {
                    1.31
                } else {
                    0.48 + 0.736 * (self.time * if n == "Butterfly" { 12. } else { 29. }).sin()
                };
                let q = Q::from_rotation_z(flap * s);
                for z in [-1., 1.] {
                    let root = body + v3(s * 0.121, 0.133, z * 0.249);
                    let len = wings * if z > 0. { 1. } else { 0.794 };
                    let w = if n == "Butterfly" { 0.616 } else { 0.289 };
                    self.part(
                        root + q * V::X * (s * len * 0.48),
                        v3(len, 0.063, w),
                        if n == "Butterfly" { c } else { 0xc3e7ec },
                        q,
                    );
                    if n == "Butterfly" {
                        self.part(
                            root + q * V::X * (s * len * 0.906),
                            v3(0.211, 0.085, w),
                            INK,
                            q,
                        );
                        self.part(
                            root + q * V::X * (s * len * 0.708),
                            v3(0.163, 0.08, 0.174),
                            LIGHT,
                            q,
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn all_animal_poses_are_solid_finite_geometry() {
    let mut mesh = Builder::default();
    for kind in 0..crate::ecology::book().animals.len() {
        for stage in 0..3 {
            let mut a = Animal::new(1, kind, V::ZERO);
            a.stride = 1.;
            a.step = 1.7;
            a.sleeping = stage == 1;
            if stage == 2 {
                a.age = 5.
            }
            mesh.opaque.clear();
            mesh.animal(&a, 3.1);
            assert!(mesh.opaque.len() >= 36 * 10, "{kind}");
            assert_eq!(mesh.opaque.len() % 36, 0);
            assert!(mesh.opaque.iter().flatten().all(|n| n.is_finite()));
            assert!(
                mesh.opaque.iter().all(|v| v[1] > -0.12 * a.size()),
                "{} below ground in pose {stage}",
                a.spec().name
            );
        }
    }
}
