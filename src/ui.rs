use crate::{content::*, game::*, ids::*, mesh::TRI, world::*};
use ab_glyph::{Font, FontArc, ScaleFont, point};
use anyhow::{Context, Result};
use std::fs;
pub const CREAM: u32 = 0xfff5da;
const AMBER: u32 = 0xffc16b;
const GREEN: u32 = 0x97dcc0;
const INK: u32 = 0x132525;
const DULL: u32 = 0xabbdb0;
type Pt = [f32; 2];
#[derive(Clone, Copy, Default)]
struct Glyph {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    left: f32,
    top: f32,
    advance: f32,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Fieldwork,
    Wardrobe,
    Workshop,
    Title,
    Play,
    Pause,
    Journal,
    Pack,
}
use Screen::*;
mod extra;
mod field;
mod labels;
mod pack;
pub struct Ui {
    glyphs: [[Glyph; 128]; 3],
    pub batch: Vec<[f32; 9]>,
    pub w: f32,
    pub h: f32,
    pub mx: f32,
    pub my: f32,
    pub screen: Screen,
    pub pad: bool,
    pub craft: bool,
    pub page: usize,
    pub carry: Option<(usize, i32)>,
    pub focus: usize,
    pub tab: usize,
    pub field_tab: usize,
    pub section: bool,
    pub hidden: bool,
    pub resumed: bool,
}
fn rect_points(x: f32, y: f32, w: f32, h: f32) -> [Pt; 4] {
    [[x, y], [x + w, y], [x + w, y + h], [x, y + h]]
}
impl Ui {
    pub fn new() -> Result<(Self, Vec<u8>)> {
        let mut glyphs = [[Glyph::default(); 128]; 3];
        let mut pixels = vec![0u8; 2048 * 2048];
        let mut y = 3;
        for (face, path) in [
            "rsms-inter-fonts/Inter-Medium.ttf",
            "rsms-inter-fonts/Inter-Bold.ttf",
            "liberation-serif-fonts/LiberationSerif-Bold.ttf",
        ]
        .iter()
        .enumerate()
        {
            let file = [
                *path,
                "dejavu-sans-fonts/DejaVuSans.ttf",
                "truetype/dejavu/DejaVuSans.ttf",
            ]
            .iter()
            .find_map(|p| fs::read(format!("/usr/share/fonts/{p}")).ok())
            .context("Install Inter or DejaVu Sans")?;
            let font = FontArc::try_from_vec(file)?;
            let size = if face == 2 { 96 } else { 40 };
            let scale = size as f32 * font.height_unscaled() / font.units_per_em().unwrap();
            let f = font.as_scaled(scale);
            let mut x = 3;
            for c in 32..127 {
                let id = f.glyph_id(c as u8 as char);
                let g = &mut glyphs[face][c];
                g.advance = f.h_advance(id);
                if let Some(out) =
                    font.outline_glyph(id.with_scale_and_position(scale, point(0., 0.)))
                {
                    let bb = out.px_bounds();
                    if x + bb.width() as usize >= 2048 {
                        x = 3;
                        y += size + 20;
                    }
                    *g = Glyph {
                        x: x as f32,
                        y: y as f32,
                        w: bb.width(),
                        h: bb.height(),
                        left: bb.min.x,
                        top: bb.min.y,
                        advance: g.advance,
                    };
                    out.draw(|u, v, a| {
                        pixels[(y + v as usize) * 2048 + x + u as usize] = (a * 255.) as u8
                    });
                    x += bb.width() as usize + 5;
                }
            }
            y += size + 20;
        }
        Ok((
            Self {
                glyphs,
                batch: vec![],
                w: 1280.,
                h: 800.,
                mx: 0.,
                my: 0.,
                screen: Title,
                pad: false,
                craft: false,
                page: 0,
                carry: None,
                focus: 0,
                tab: 0,
                field_tab: 0,
                section: false,
                hidden: false,
                resumed: false,
            },
            pixels,
        ))
    }
    pub fn resize(&mut self, w: u32, h: u32) {
        let s = (w as f32 / 1152.).min(h as f32 / 768.);
        self.w = w as f32 / s;
        self.h = h as f32 / s;
    }
    pub fn size(&self) -> Pt {
        [self.w, self.h]
    }
    fn quad(&mut self, p: [Pt; 4], color: u32, alpha: u8, tex: f32, uv: [f32; 4]) {
        for i in TRI {
            let [x, y] = p[i];
            self.batch.push([
                x,
                y,
                uv[0] + if i == 1 || i == 2 { uv[2] } else { 0. },
                uv[1] + if i >= 2 { uv[3] } else { 0. },
                tex,
                (color >> 16) as f32 / 255.,
                ((color >> 8) & 255) as f32 / 255.,
                (color & 255) as f32 / 255.,
                alpha as f32 / 255.,
            ])
        }
    }
    fn shape(&mut self, p: [Pt; 4], color: u32, a: u8) {
        self.quad(p, color, a, 0., [0.; 4])
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: u32, a: u8) {
        self.shape(rect_points(x, y, w, h), c, a)
    }
    fn text(
        &mut self,
        mut x: f32,
        y: f32,
        s: impl AsRef<str>,
        size: f32,
        c: u32,
        face: usize,
        align: f32,
    ) {
        let f = size / if face == 2 { 96. } else { 40. };
        let s = s.as_ref();
        for ch in s.bytes() {
            x -= align * self.glyphs[face][(ch & 127) as usize].advance * f
        }
        for ch in s.bytes() {
            let a = self.glyphs[face][(ch & 127) as usize];
            if a.w > 0. {
                self.quad(
                    rect_points(x + a.left * f, y + a.top * f, a.w * f, a.h * f),
                    c,
                    255,
                    -1.,
                    [a.x / 2048., a.y / 2048., a.w / 2048., a.h / 2048.],
                )
            }
            x += a.advance * f;
        }
    }
    fn icon(&mut self, x: f32, y: f32, s: f32, b: usize) {
        self.tinted_icon(x, y, s, b, mat(b).rgb)
    }
    fn tinted_icon(&mut self, x: f32, y: f32, s: f32, b: usize, c: u32) {
        if b == AIR {
            return;
        }
        if let Some(sprite) = crate::render::sprite(b, c) {
            self.quad(
                rect_points(x - s, y - s, 2. * s, 2. * s),
                0xffffff,
                255,
                sprite as f32,
                [0., 1., 1., -1.],
            );
            return;
        }
        // A slightly larger silhouette gives all three faces a shared keyline.
        let a = s + 1.3;
        for side in [-1., 1.] {
            self.shape(
                [
                    [x, y - a],
                    [x + side * a, y - 0.48 * a],
                    [x + side * a, y + 0.52 * a],
                    [x, y + a],
                ],
                0x131920,
                255,
            );
        }
        let (l, r, m, bt) = (
            [x - s, y - 0.48 * s],
            [x + s, y - 0.48 * s],
            [x, y],
            [x, y + s],
        );
        for (p, c, n) in [
            ([[x, y - s], r, m, l], 0xffffff, 1),
            ([l, m, bt, [x - s, y + 0.52 * s]], 0xeee6d9, 0),
            ([m, r, [x + s, y + 0.52 * s], bt], 0xa5a4b1, 0),
        ] {
            self.quad(p, c, 255, tile(b, n) as f32, [0., 1., 1., -1.])
        }
    }
    fn mark(&mut self, x: f32, y: f32, s: f32) {
        self.quad(
            rect_points(x - 16. * s, y - 11. * s, s * 32., s * 32.),
            0xffffff,
            255,
            crate::render::EMBLEM as f32,
            [0., 1., 1., -1.],
        );
    }
    fn hover(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        !self.pad && (x..x + w).contains(&self.mx) && (y..y + h).contains(&self.my)
    }
    fn button(&mut self, x: f32, y: f32, w: f32, h: f32, s: &str, bright: bool) {
        let hot = self.hover(x, y, w, h);
        self.rect(
            x,
            y,
            w,
            h,
            if hot {
                CREAM
            } else if bright {
                AMBER
            } else {
                0x36504b
            },
            255,
        );
        self.text(
            x + w * 0.5,
            y + h * 0.5 + 5.,
            s,
            15.,
            if hot || bright { INK } else { CREAM },
            1,
            0.5,
        )
    }
    pub fn click(&mut self, g: &mut Game, split: bool, quick: bool) -> i32 {
        if self.screen == Fieldwork {
            return self.field_click(g);
        }
        if matches!(self.screen, Wardrobe | Workshop) {
            return self.panel_click(g);
        }
        let (x, y) = (self.w * 0.5, self.h * 0.5);
        if matches!(self.screen, Title | Pause) {
            if self.hover(self.w * 0.074 + 632., y + 92., 202., 46.) {
                g.toggle_shader();
                return 0;
            }
            if self.hover(self.w * 0.074 + 632., y + 24., 202., 57.) {
                g.toggle_step();
                return 0;
            }
            if self.hover(self.w * 0.074 + 414., y + 24., 207., 57.) {
                g.toggle_creative();
                return 0;
            }
            if self.hover(self.w * 0.074, y + 24., 275., 57.) {
                return 1;
            }
            if self.hover(self.w * 0.074 + 285., y + 24., 118., 57.) {
                return -1;
            }
        } else {
            if self.hover(x + 249., y - 297., 93., 38.) {
                return 1;
            }
            if self.screen == Pack {
                self.pack_click(g, split, quick);
            }
        }
        0
    }
    fn menu(&mut self, g: &Game) {
        let (x, y) = (self.w * 0.5, self.h * 0.5);
        if matches!(self.screen, Title | Pause) {
            for i in 0..20 {
                for j in TRI {
                    let u = (i + (j == 1 || j == 2) as i32) as f32 / 20.;
                    self.batch.push([
                        u * self.w,
                        if j >= 2 { self.h } else { 0. },
                        0.,
                        0.,
                        0.,
                        0.03,
                        0.11,
                        0.12,
                        0.93 * (1. - ramp(0.12, 0.78, u)),
                    ])
                }
            }
            let l = self.w * 0.074;
            self.mark(l + 20., y - 212., 1.25);
            self.text(
                l + 61.,
                y - 199.,
                "F I E L D   E X P E D I T I O N    /    0 1",
                13.,
                AMBER,
                1,
                0.,
            );
            self.text(l - 3., y - 99., "Ochre Reach", 79., CREAM, 2, 0.);
            self.text(
                l,
                y - 52.,
                "Survey ten rock layers and craft stronger picks.",
                18.,
                CREAM,
                0,
                0.,
            );
            self.text(
                l,
                y - 23.,
                "Grow food, watch wildlife and explore the high country.",
                18.,
                CREAM,
                0,
                0.,
            );
            let title = if self.screen == Pause {
                "Resume"
            } else if self.resumed {
                "Continue"
            } else {
                "Start exploring"
            };
            self.button(
                l,
                y + 24.,
                275.,
                57.,
                &format!(
                    "{title}     [{}]",
                    if self.pad {
                        "A"
                    } else if self.screen == Pause {
                        "Esc"
                    } else {
                        "Enter"
                    }
                ),
                true,
            );
            self.button(
                l + 285.,
                y + 24.,
                118.,
                57.,
                if self.pad { "Quit   [B]" } else { "Quit   [Q]" },
                false,
            );
            self.button(
                l + 414.,
                y + 24.,
                207.,
                57.,
                &format!(
                    "Mode    {}   [{}]",
                    if g.pack.creative {
                        "Creative"
                    } else {
                        "Survival"
                    },
                    if self.pad { "X" } else { "F4" }
                ),
                false,
            );
            self.button(
                l + 632.,
                y + 24.,
                202.,
                57.,
                &format!(
                    "Auto-step    {}   [{}]",
                    if g.auto_step { "On" } else { "Off" },
                    if self.pad { "Y" } else { "F8" }
                ),
                false,
            );
            self.button(
                l + 632.,
                y + 92.,
                202.,
                46.,
                &format!(
                    "Shader    {}   [{}]",
                    if g.enhanced_lighting {
                        "Canyon"
                    } else {
                        "Classic"
                    },
                    if self.pad { "RB" } else { "F7" }
                ),
                false,
            );
            let controls = if self.pad {
                [
                    ("LS / RS", "Move and look   /   Press LS to sprint"),
                    ("A / Y", "Jump or swim   /   Climb"),
                    ("RT / LT", "Dig or strike   /   Use or build"),
                    ("B", "Hold to guard or descend"),
                    ("X / Back", "Pack and crafting   /   Journal"),
                    ("LB / RB", "Switch slots   /   Press RS to pick"),
                    ("D-pad", "Up geology, left home, right flight, down HUD"),
                    ("Start", "Pause"),
                    ("In pack", "Y wardrobe, Back workshop, LS view"),
                ]
            } else {
                [
                    ("WASD", "Move   /   Shift to sprint"),
                    ("Space / R", "Jump or swim   /   Climb"),
                    ("LMB", "Hold to dig or strike"),
                    ("RMB", "Build, till, plant, harvest or eat"),
                    ("Q", "Hold to guard against wildlife"),
                    ("E / J", "Pack and crafting   /   Journal"),
                    ("C / V / K", "Wardrobe   /   View   /   Workshop"),
                    ("G / H", "Geology   /   Return home"),
                    (
                        "F / F11",
                        if g.pack.creative {
                            "Flight   /   Fullscreen"
                        } else {
                            "Flight after survey   /   Fullscreen"
                        },
                    ),
                ]
            };
            for (i, (k, d)) in controls.iter().enumerate() {
                let h = y + 118. + 26. * i as f32;
                self.text(l, h, k, 14., AMBER, 1, 0.);
                self.text(l + 89., h, d, 15., CREAM, 0, 0.)
            }
            return;
        }
        self.rect(0., 0., self.w, self.h, 0x081716, 145);
        let (l, t) = (x - 368., y - 321.);
        self.rect(l, t, 736., 642., INK, 249);
        self.rect(l, t, 736., 4., AMBER, 255);
        self.mark(l + 44., t + 41., 0.9);
        self.text(
            l + 80.,
            t + 57.,
            if self.screen == Journal {
                "Field journal"
            } else {
                if g.pack.creative {
                    "Creative workshop"
                } else {
                    "Explorer's pack"
                }
            },
            35.,
            CREAM,
            2,
            0.,
        );
        self.button(
            l + 617.,
            t + 24.,
            93.,
            38.,
            if self.pad { "B   Close" } else { "Close" },
            false,
        );
        if self.screen == Pack {
            self.pack(g, l, t);
            return;
        }
        self.text(
            l + 32.,
            t + 96.,
            "Mine one sample from each bed to unlock flight.    Ma = million years ago",
            16.,
            DULL,
            0,
            0.,
        );
        let p = g.feet();
        let offset = datum(p.x, p.z);
        for b in KAIBAB..=VISHNU {
            let m = mat(b);
            let h = t + 120. + (b - KAIBAB) as f32 * 45.;
            let current = bed(p.y - 1, offset) == b;
            self.rect(
                l + 32.,
                h,
                672.,
                43.,
                if current { 0x3e544a } else { 0x203432 },
                255,
            );
            self.rect(l + 32., h, 44., 43., m.rgb, 255);
            if g.found(b) {
                self.text(l + 54., h + 27., "OK", 14., INK, 1, 0.5)
            }
            self.text(l + 94., h + 28., &m.name, 17., CREAM, 1, 0.);
            self.text(l + 247., h + 28., &m.rock, 15., DULL, 0, 0.);
            self.text(
                l + 554.,
                h + 28.,
                format!("{} Ma", m.age),
                15.,
                AMBER,
                1,
                1.,
            );
            self.text(
                l + 652.,
                h + 28.,
                if b == VISHNU {
                    "Deeper".into()
                } else {
                    format!("Y {} +", m.base + offset)
                },
                15.,
                CREAM,
                0,
                1.,
            );
            if current {
                self.text(l + 684., h + 28., "<", 18., GREEN, 1, 1.)
            }
        }
        self.text(
            l + 32.,
            t + 609.,
            if g.score() < 10 {
                "Y shows each bed's local base. The arrow marks the level underfoot."
            } else if self.pad {
                "Right   Fly     A   Ascend     B   Descend"
            } else {
                "F   Fly     Space   Ascend     Ctrl   Descend"
            },
            15.,
            GREEN,
            0,
            0.,
        );
    }
    fn outline(&mut self, g: &Game, h: Hit) {
        let d = g.pose.dir;
        let r = d.cross(V::Y).normalize();
        let up = r.cross(d);
        let n = h.normal.as_vec3();
        let center = h.pos.as_vec3() + V::splat(0.5) + n * 0.503;
        let a = if n.x != 0. { V::Z } else { V::X };
        let b = n.cross(a);
        let mut p = [[0.; 2]; 4];
        for (i, pt) in p.iter_mut().enumerate() {
            let v = center
                + a * if i == 1 || i == 2 { 0.5 } else { -0.5 }
                + b * if i >= 2 { 0.5 } else { -0.5 }
                - g.pose.camera;
            if v.dot(d) < 0.08 {
                return;
            }
            let k = self.h / (1.37 * v.dot(d));
            *pt = [self.w * 0.5 + r.dot(v) * k, self.h * 0.5 - up.dot(v) * k];
        }
        self.shape(p, AMBER, 32);
        for i in 0..4 {
            let [a, b] = p[i];
            let [c, d] = p[(i + 1) % 4];
            let k = 1. / (c - a).hypot(d - b).max(1.);
            let (x, y) = ((d - b) * k, (a - c) * k);
            self.shape(
                [
                    [a + x, b + y],
                    [c + x, d + y],
                    [c - x, d - y],
                    [a - x, b - y],
                ],
                CREAM,
                210,
            )
        }
    }
    fn section(&mut self, g: &mut Game) {
        let p = g.feet();
        let (x, y) = (39., self.h - 314.);
        self.rect(x - 15., y - 43., 288., 262., INK, 235);
        self.text(x, y - 16., "W", 13., GREEN, 1, 0.);
        self.text(x + 129., y - 16., "CROSS-SECTION", 13., AMBER, 1, 0.5);
        self.text(x + 258., y - 16., "E", 13., GREEN, 1, 1.);
        self.rect(x, y, 258., 174., 0x0a181b, 255);
        for j in -43..=43 {
            let mut i = -64;
            while i <= 64 {
                let b = g.world.at(p + i3(i, j, 0));
                let first = i;
                i += 1;
                if !solid(b) && !water(b) {
                    continue;
                }
                while i <= 64 && g.world.at(p + i3(i, j, 0)) == b {
                    i += 1
                }
                self.rect(
                    x + (first + 64) as f32 * 2.,
                    y + (43 - j) as f32 * 2.,
                    (i - first) as f32 * 2.,
                    2.,
                    mat(b).rgb,
                    255,
                )
            }
        }
        for i in (0..83).step_by(7) {
            self.rect(x + 128., y + i as f32, 2., 3., CREAM, 155)
        }
        self.rect(x + 124., y + 80., 10., 10., INK, 255);
        self.rect(x + 126., y + 82., 6., 6., 0xffffff, 255);
        self.text(
            x,
            y + 201.,
            format!(
                "Y {}    /    {} level",
                p.y,
                mat(bed(p.y - 1, datum(p.x, p.z))).name
            ),
            14.,
            CREAM,
            1,
            0.,
        );
        self.text(
            x + 258.,
            y + 201.,
            if self.pad { "Up   Hide" } else { "G   Hide" },
            13.,
            GREEN,
            1,
            1.,
        )
    }
    fn status(&mut self, g: &mut Game) {
        let (x, y) = (self.w * 0.5, self.h * 0.5);
        if g.hurt > 0. {
            self.rect(0., 0., self.w, self.h, 0xdf3723, (g.hurt * 215.) as u8)
        }
        if g.pack.creative {
            self.rect(24., 94., 230., 61., INK, 226);
            self.text(
                38.,
                118.,
                if g.flying {
                    "CREATIVE    /    Flying"
                } else {
                    "CREATIVE"
                },
                16.,
                AMBER,
                1,
                0.,
            );
            self.text(
                38.,
                140.,
                if self.pad {
                    "D-pad right   Fly     X   Blocks"
                } else {
                    "F   Fly     E   Blocks     F4   Survival"
                },
                13.,
                CREAM,
                0,
                0.,
            );
        } else {
            self.rect(24., 94., 230., 80., INK, 213);
            for (t, name, v, c) in [
                (111., "Health", g.health, 0xff8d72),
                (135., "Hunger", g.hunger, AMBER),
                (159., "Saturation", g.saturation, GREEN),
            ] {
                self.text(38., t + 5., name, 12., CREAM, 1, 0.);
                self.rect(110., t - 6., 100., 9., 0x435454, 255);
                self.rect(110., t - 6., 5. * v, 9., c, 255);
                self.text(240., t + 5., v.ceil().to_string(), 13., c, 1, 1.)
            }
        }
        if g.shop.comfort > 0. || g.shop.energy > 0. {
            self.rect(24., 178., 230., 30., INK, 213);
            for (i, (label, t)) in [("Comfort", g.shop.comfort), ("Vigour", g.shop.energy)]
                .into_iter()
                .enumerate()
            {
                if t > 0. {
                    self.text(
                        38. + 110. * i as f32,
                        198.,
                        format!("{label}  {}s", t.ceil()),
                        13.,
                        GREEN,
                        1,
                        0.,
                    );
                }
            }
        }
        if g.guarding || g.cooldown > 0. {
            self.rect(x - 53., y - 35., 106., 5., INK, 255);
            self.rect(
                x - 53.,
                y - 35.,
                106. * if g.guarding {
                    1.
                } else {
                    1. - g.cooldown / 0.63
                },
                5.,
                GREEN,
                255,
            )
        }
        if let Some(i) = g.resident_target() {
            let r = &g.residents[i];
            let verb = if self.pad { "LT" } else { "Right click" };
            let tip = if g.pack.creative {
                "Trade in Survival".into()
            } else {
                format!("{verb}   /   {}", r.terms())
            };
            self.rect(x - 160., y + 28., 320., 60., INK, 235);
            self.text(
                x,
                y + 51.,
                format!("{}   /   {}", r.name(), r.job()),
                16.,
                AMBER,
                1,
                0.5,
            );
            self.text(x, y + 73., tip, 14., GREEN, 1, 0.5);
            return;
        }
        if let Some((i, _)) = g.sheep_target() {
            let a = &g.eco.animals[i];
            let wait = a.fleece_wait();
            let button = if self.pad { "LT or RT" } else { "LMB or RMB" };
            let result = if g.pack.creative {
                "Creative"
            } else {
                "+2 wool"
            };
            let color = if wait.is_some() { AMBER } else { GREEN };
            let tip = wait.unwrap_or_else(|| format!("{button}   /   Shear   /   {result}"));
            self.rect(x - 158., y + 28., 316., 38., INK, 225);
            self.text(x, y + 52., tip, 14., color, 1, 0.5);
            return;
        }
        let h = g.aim();
        if g.target().is_none() && h.id != AIR {
            if !crop(h.id) {
                self.outline(g, h)
            }
            let m = mat(h.id);
            let mut label = m.name.clone();
            if rock(h.id) {
                label += &format!("   /   {} Ma", m.age)
            }
            let secs = g.mining_time(h.id, g.held());
            let tip = if let Some(t) = g.plots.get(&h.pos) {
                label += &format!("   /   {}", t.strain.label());
                if t.seed >= CROP {
                    label = crate::ecology::book().crops[t.seed - CROP].name.clone()
                        + "   /   "
                        + &t.strain.label();
                }
                let left = ((t.duration() - t.age) / t.rate()).ceil();
                if t.rate() == 0. {
                    "Dry paddy   /   Add water".into()
                } else if left > 0. {
                    format!(
                        "{}   /   {left}s to harvest",
                        if t.wet { "Irrigated" } else { "Rain-fed" }
                    )
                } else if self.pad {
                    "Ready   /   LT to harvest".into()
                } else {
                    "Ready   /   Right click to harvest".into()
                }
            } else if g.pack.creative {
                "Instant break   /   Unlimited building".into()
            } else if matches!(h.id, HEARTH | FOUNDRY | STAKES | LAVA) {
                if self.pad {
                    "LT   Open workshop"
                } else {
                    "Right click   /   Open workshop"
                }
                .into()
            } else if wild(h.id) {
                "Use to gather   /   Field guide".into()
            } else if h.id == FIELD || basin(h.id) {
                format!(
                    "{}   /   Hoe to sow {}",
                    if self.pad { "X + RS" } else { "B   Beds" },
                    crate::ecology::book().crops[g.eco.selected].name
                )
            } else if earth(h.id) {
                format!(
                    "{}   /   Till with hoe",
                    crate::ecology::book().soils[crate::ecology::soil_for(h.pos, h.id)].name
                )
            } else {
                let tool = match m.best.as_str() {
                    "Chop" => "Axe".into(),
                    "Dig" => "Spade".into(),
                    "Pick" => format!("Pick T{}", m.required),
                    _ => "Hand".into(),
                };
                if secs == 0. {
                    format!("Hardness {:0.1}    /    Needs {tool}", m.hardness)
                } else {
                    format!(
                        "Hardness {:0.1}    /    {tool}    /    {secs:0.2}s",
                        m.hardness
                    )
                }
            };
            let y = if g.progress > 0. { y + 108. } else { y };
            self.rect(x - 140., y + 28., 280., 61., INK, 225);
            self.text(x, y + 49., label, 15., CREAM, 1, 0.5);
            self.text(
                x,
                y + 72.,
                tip,
                13.,
                if secs > 0. { GREEN } else { AMBER },
                1,
                0.5,
            );
            if g.progress > 0. {
                self.rect(x - 140., y + 85., 280. * g.progress, 4., AMBER, 255)
            }
        }
    }
    fn hud(&mut self, g: &mut Game) {
        let (x, y) = (self.w * 0.5, self.h * 0.5);
        self.labels(g);
        self.status(g);
        let (region, temp) = crate::climate::local(g.feet(), g.eco.season());
        let ty = if g.shop.comfort > 0. || g.shop.energy > 0. {
            212.
        } else if g.pack.creative {
            159.
        } else {
            178.
        };
        self.rect(24., ty, 230., 36., INK, 215);
        self.text(36., ty + 23., region.name(), 14., CREAM, 1, 0.);
        if let Some(site) = crate::sites::nearby(g.pos) {
            self.rect(24., ty + 38., 230., 33., INK, 222);
            self.rect(24., ty + 38., 3., 33., AMBER, 255);
            self.text(36., ty + 60., site.name, 15., AMBER, 1, 0.);
        }
        self.text(
            242.,
            ty + 23.,
            format!("{temp} C"),
            14.,
            if temp <= 0 {
                0x94dfff
            } else if temp >= 28 {
                AMBER
            } else {
                GREEN
            },
            1,
            1.,
        );
        for a in [-1., 1.] {
            self.rect(x + a * 7. - 4., y - 2., 8., 4., INK, 150);
            self.rect(x - 2., y + a * 7. - 4., 4., 8., INK, 150);
            self.rect(x + a * 7. - 3., y - 1., 6., 2., CREAM, 255);
            self.rect(x - 1., y + a * 7. - 3., 2., 6., CREAM, 255);
        }
        self.rect(24., 24., 230., 66., INK, 219);
        self.mark(55., 49., 1.);
        self.text(85., 52., "Ochre Reach", 24., CREAM, 2, 0.);
        let p = g.feet();
        self.text(
            86.,
            75.,
            format!("X {}     Y {}     Z {}", p.x, p.y, p.z),
            13.,
            GREEN,
            1,
            0.,
        );
        self.rect(self.w - 266., 24., 242., 66., INK, 219);
        self.text(
            self.w - 248.,
            49.,
            if g.score() == 10 {
                "SURVEY COMPLETE"
            } else {
                "STRATA SURVEY"
            },
            13.,
            AMBER,
            1,
            0.,
        );
        self.text(
            self.w - 41.,
            50.,
            format!("{} / 10", g.score()),
            15.,
            CREAM,
            1,
            1.,
        );
        for i in 0..10 {
            self.rect(
                self.w - 248. + i as f32 * 21.,
                65.,
                18.,
                7.,
                if g.found(KAIBAB + i) {
                    mat(KAIBAB + i).rgb
                } else {
                    0x50645f
                },
                255,
            )
        }
        self.rect(x - 95., 24., 190., 34., INK, 185);
        for i in -36..=36 {
            let a = (g.yaw.to_degrees().round() as i32 + i).rem_euclid(360);
            if a % 45 == 0 {
                self.text(
                    x + 2.2 * i as f32,
                    46.,
                    ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][a as usize / 45],
                    14.,
                    CREAM,
                    1,
                    0.5,
                )
            } else if a % 9 == 0 {
                self.rect(x + 2.2 * i as f32 - 1., 39., 2., 5., DULL, 255)
            }
        }
        self.shape(
            [[x - 5., 58.], [x, 52.], [x + 5., 58.], [x, 58.]],
            AMBER,
            255,
        );
        let bottom = self.h - 94.;
        self.rect(x - 237., bottom - 5., 474., 66., INK, 220);
        for (i, &b) in g.hotbar().iter().enumerate() {
            let l = x - 231. + 58. * i as f32;
            let on = i == g.slot;
            if on {
                self.rect(l - 2., bottom - 2., 60., 60., AMBER, 255)
            }
            self.rect(
                l,
                bottom,
                56.,
                56.,
                if on { 0x45564a } else { 0x263935 },
                255,
            );
            self.text(
                l + 5.,
                bottom + 14.,
                (i + 1).to_string(),
                11.,
                if on { AMBER } else { DULL },
                1,
                0.,
            );
            if b == 0 {
                continue;
            }
            self.tinted_icon(l + 28., bottom + 27., 16., b, g.item_color(b));
            if g.pack.creative {
                continue;
            }
            if mat(b).uses > 0 {
                self.rect(l + 6., bottom + 49., 44., 3., INK, 255);
                self.rect(
                    l + 6.,
                    bottom + 49.,
                    44. * g.remaining(b) as f32 / g.shop.max_uses(b) as f32,
                    3.,
                    GREEN,
                    255,
                )
            } else {
                self.text(
                    l + 52.,
                    bottom + 52.,
                    g.pack.slots[i].n.to_string(),
                    13.,
                    CREAM,
                    1,
                    1.,
                )
            }
        }
        if g.held() != AIR || g.guarding {
            let m = mat(g.held());
            let label = if g.guarding {
                "Guarding".to_string()
            } else if !g.pack.creative && m.uses > 0 {
                format!(
                    "{}   /   {} uses",
                    g.item_name(g.held()),
                    g.remaining(g.held())
                )
            } else {
                m.name.clone()
            };
            self.rect(x - 107., bottom - 39., 214., 29., INK, 222);
            self.text(x, bottom - 19., label, 14., CREAM, 1, 0.5);
        }
        if self.section {
            self.section(g)
        }
        self.rect(24., self.h - 75., 258., 42., INK, 210);
        self.text(
            41.,
            self.h - 49.,
            if self.pad {
                "X Pack   X + RS Field   Back Journal"
            } else {
                "E Pack   B Field   C Style   V View   K Shop"
            },
            13.,
            CREAM,
            1,
            0.,
        );
        self.rect(self.w - 276., self.h - 75., 252., 42., INK, 210);
        self.text(
            self.w - 263.,
            self.h - 49.,
            if self.pad {
                "RT  Mine / hit    LT  Use    B  Guard"
            } else {
                "LMB  Mine / hit    RMB  Use    Q  Guard"
            },
            12.,
            CREAM,
            1,
            0.,
        );
    }
    pub fn draw(&mut self, g: &mut Game) {
        self.batch.clear();
        g.pose.playing = self.screen == Play;
        g.pose.hide_hands = self.hidden;
        g.pose.preview = self.screen == Wardrobe;
        g.frame_camera();
        if self.screen == Fieldwork {
            self.field(g);
            return;
        }
        if matches!(self.screen, Wardrobe | Workshop) {
            self.panel(g);
            return;
        }
        if self.screen != Play {
            self.menu(g)
        } else if !self.hidden {
            self.hud(g)
        }
        if g.ttl > 0. && !self.hidden && matches!(self.screen, Play | Pack) {
            let h = self.h - if self.screen == Play { 188. } else { 56. };
            self.rect(self.w * 0.5 - 212., h, 424., 38., INK, 235);
            self.text(self.w * 0.5, h + 25., &g.message, 16., AMBER, 1, 0.5);
        }
    }
}
