use super::*;
use crate::avatar::OPTIONS;
impl Ui {
    fn corner(&self) -> (f32, f32) {
        (self.w * 0.5 - 444., self.h * 0.5 - 328.)
    }
    pub(super) fn panel(&mut self, g: &Game) {
        let (l, t) = self.corner();
        self.rect(0., 0., self.w, self.h, 0x061719, 167);
        self.rect(l, t, 888., 656., INK, 254);
        self.rect(l, t, 888., 4., AMBER, 255);
        self.mark(l + 42., t + 40., 0.86);
        self.text(
            l + 80.,
            t + 55.,
            if self.screen == Wardrobe {
                "Wardrobe"
            } else {
                "Workshop"
            },
            36.,
            CREAM,
            2,
            0.,
        );
        self.button(
            l + 752.,
            t + 22.,
            108.,
            39.,
            if self.pad { "B   Done" } else { "Done" },
            true,
        );
        if self.screen == Workshop {
            self.workshop(g, l, t);
            return;
        }
        self.text(
            l + 724.,
            t + 47.,
            "CLOTHING   /   ARMOUR",
            13.,
            GREEN,
            1,
            1.,
        );
        let x = l + 206.;
        self.rect(l + 28., t + 84., 356., 473., 0x203938, 255);
        for i in 0..12 {
            self.rect(
                l + 28.,
                t + 84. + i as f32 * 39.,
                356.,
                39.,
                0x49736a,
                (12 - i) * 6,
            );
        }
        for i in 0..4 {
            let w = 133. - (i as f32 - 1.5).abs() * 21.;
            self.rect(x - w, t + 514. + i as f32 * 10., w * 2., 10., 0x182e2c, 255);
        }
        self.button(
            l + 28.,
            t + 568.,
            87.,
            42.,
            if self.pad { "LB" } else { "Turn <" },
            false,
        );
        self.button(
            l + 124.,
            t + 568.,
            164.,
            42.,
            if g.pose.walking {
                "Stand still"
            } else {
                "Walk preview"
            },
            g.pose.walking,
        );
        self.button(
            l + 297.,
            t + 568.,
            87.,
            42.,
            if self.pad { "RB" } else { "Turn >" },
            false,
        );
        for (i, (label, opts)) in OPTIONS.iter().enumerate() {
            let y = t + 84. + 38. * i as f32;
            let hot = if self.pad {
                self.focus == i
            } else {
                self.hover(l + 407., y, 453., 34.)
            };
            self.rect(
                l + 407.,
                y,
                453.,
                34.,
                if hot { 0x36504b } else { 0x203634 },
                255,
            );
            if self.focus == i {
                self.rect(l + 407., y, 3., 34., AMBER, 255);
            }
            self.text(
                l + 426.,
                y + 22.,
                label,
                17.,
                if hot {
                    AMBER
                } else if i >= 10 {
                    GREEN
                } else {
                    DULL
                },
                1,
                0.,
            );
            let choice = opts[g.outfit.0[i]];
            let covered = (i == 4 && g.dressed()[10] != 0 && g.outfit.0[4] != 0)
                || (i >= 10 && g.worn()[i - 10] != AIR);
            self.text(
                l + 715.,
                y + 22.,
                if covered {
                    format!("{choice} (hidden)")
                } else {
                    choice.into()
                },
                if covered { 15. } else { 18. },
                if covered { DULL } else { CREAM },
                1,
                0.5,
            );
            for (d, label) in [(573., "<"), (820., ">")] {
                self.button(l + d, y + 2., 35., 30., label, false);
            }
        }
        self.text(
            l + 444.,
            t + 637.,
            if self.pad {
                "D-pad   Change style        LB / RB   Turn        X   Walk        B   Done"
            } else {
                "Arrow keys   Change style       Q / E   Turn       Space   Walk       Esc   Done"
            },
            14.,
            GREEN,
            1,
            0.5,
        );
    }
    pub(super) fn panel_click(&mut self, g: &mut Game) -> i32 {
        let (l, t) = self.corner();
        if self.hover(l + 752., t + 22., 108., 39.) {
            return 1;
        }
        if self.screen == Workshop {
            self.work_click(g, l, t);
            return 0;
        }
        for i in 0..OPTIONS.len() {
            if self.hover(l + 407., t + 84. + 38. * i as f32, 453., 34.) {
                self.focus = i;
                g.outfit.cycle(i, if self.mx < l + 616. { -1 } else { 1 });
            }
        }
        if self.hover(l + 28., t + 568., 87., 42.) {
            g.pose.angle -= 0.54
        }
        if self.hover(l + 124., t + 568., 164., 42.) {
            g.pose.walking = !g.pose.walking
        }
        if self.hover(l + 297., t + 568., 87., 42.) {
            g.pose.angle += 0.54
        }
        0
    }
    pub fn navigate(&mut self, g: &mut Game, dy: i32, dx: i32, turn: i32, activate: bool) {
        if self.screen == Wardrobe {
            self.focus = (self.focus as i32 + dy).rem_euclid(OPTIONS.len() as i32) as usize;
            if dx != 0 {
                g.outfit.cycle(self.focus, dx)
            }
            g.pose.angle += turn as f32 * 0.54;
            if activate {
                g.pose.walking = !g.pose.walking
            }
        } else {
            self.work_nav(g, dy, dx + turn, activate)
        }
    }
    fn work_click(&mut self, g: &mut Game, l: f32, t: f32) {
        for i in 0..4 {
            if self.hover(l + 28. + 209. * i as f32, t + 81., 204., 42.) {
                self.tab = i;
                self.focus = 0;
                g.ttl = 0.;
                return;
            }
        }
        for i in 0..ACTIONS[self.tab].len() {
            if self.hover(l + 28., t + 140. + 54. * i as f32, 475., 49.) {
                self.focus = i;
                g.work(self.tab, i);
                return;
            }
        }
    }
    fn work_nav(&mut self, g: &mut Game, dy: i32, dx: i32, activate: bool) {
        if dx != 0 {
            self.tab = (self.tab as i32 + dx).rem_euclid(4) as usize;
            self.focus = 0;
            g.ttl = 0.
        }
        self.focus = (self.focus as i32 + dy).rem_euclid(ACTIONS[self.tab].len() as i32) as usize;
        if activate {
            g.work(self.tab, self.focus)
        }
    }
    fn workshop(&mut self, g: &Game, l: f32, t: f32) {
        let s = &g.shop;
        self.text(
            l + 724.,
            t + 47.,
            format!(
                "{} boards     {} bricks     {} logs",
                g.bag[PLANKS],
                g.bag[BRICKS],
                g.logs().map(|id| g.quantity(id)).sum::<i32>()
            ),
            15.,
            GREEN,
            1,
            1.,
        );
        for (i, label) in ["Garden", "Kitchen", "Foundry", "Casting"]
            .iter()
            .enumerate()
        {
            self.button(
                l + 28. + 209. * i as f32,
                t + 81.,
                204.,
                42.,
                label,
                i == self.tab,
            )
        }
        for (i, &(name, cost, b)) in ACTIONS[self.tab].iter().enumerate() {
            let y = t + 140. + 54. * i as f32;
            let hot = if self.pad {
                self.focus == i
            } else {
                self.hover(l + 28., y, 475., 49.)
            };
            self.rect(
                l + 28.,
                y,
                475.,
                49.,
                if hot { 0x3b5851 } else { 0x203634 },
                255,
            );
            if self.focus == i {
                self.rect(l + 28., y, 3., 49., AMBER, 255)
            }
            self.icon(l + 54., y + 25., 15., b);
            self.text(
                l + 82.,
                y + 30.,
                name,
                16.,
                if hot { AMBER } else { CREAM },
                1,
                0.,
            );
            let cost = match (self.tab, i) {
                (1 | 2, 0) if s.built[self.tab - 1] => "Free to place after packing",
                (0, 0) if s.pail => "Pour onto the target face",
                _ => cost,
            };
            self.text(l + 487., y + 30., cost, 14., DULL, 0, 1.);
        }
        let x = l + 520.;
        self.rect(x, t + 140., 340., 427., 0x0d1e1d, 255);
        self.text(
            x + 20.,
            t + 174.,
            ["Seed bank", "Pantry", "Crucible", "Tool bench"][self.tab],
            26.,
            CREAM,
            2,
            0.,
        );
        let rows = match self.tab {
            0 => vec![
                ("Water pail", if s.pail { "Full" } else { "Empty" }.into()),
                ("Priority", crate::garden::TRAITS[s.trait_index].into()),
                (
                    "Planting",
                    if s.use_bank {
                        "Saved lines"
                    } else {
                        "Wild seeds"
                    }
                    .into(),
                ),
                ("Radish", s.lines[0].label()),
                ("Barley", s.lines[1].label()),
                (
                    "Seeds",
                    format!(
                        "{} radish   /   {} barley",
                        g.bag[RADISHSEED], g.bag[BARLEYSEED]
                    ),
                ),
            ],
            1 => vec![
                (
                    "Produce",
                    format!("{} radish   /   {} barley", g.bag[RADISH], g.bag[BARLEY]),
                ),
                (
                    "Prepared",
                    format!("{} cuts   /   {} flour", s.chopped, s.flour),
                ),
                ("Root chowder", format!("{} bowls", s.meals[0])),
                ("Skillet cakes", format!("{} servings", s.meals[1])),
                ("Comfort", format!("{}s", s.comfort.ceil())),
                ("Vigour", format!("{}s", s.energy.ceil())),
            ],
            2 => vec![
                ("Heat module", s.module.name().into()),
                ("Stored heat", format!("{} / 32", s.charge())),
                ("Lava flasks", s.lava.to_string()),
                (
                    "Deposits",
                    format!(
                        "{} Cu   /   {} Sn",
                        g.eco.stock[ORE - SOIL..ORE - SOIL + 3].iter().sum::<i32>(),
                        g.eco.stock[ORE - SOIL + 3]
                    ),
                ),
                ("Ore", format!("{} copper   /   {} tin", s.ore[0], s.ore[1])),
                (
                    "Molten",
                    format!("{} copper   /   {} tin", s.melt[0], s.melt[1]),
                ),
            ],
            _ => vec![
                (
                    "Molten",
                    format!("{} copper   /   {} tin", s.melt[0], s.melt[1]),
                ),
                (
                    "Bronze",
                    format!("{} liquid   /   {} bars", s.melt[2], s.ingots[2]),
                ),
                (
                    "Pick heads",
                    format!("{} copper   /   {} bronze", s.heads[0], s.heads[1]),
                ),
                (
                    "Fitted",
                    if g.bag[STONEPICK] > 0 {
                        g.item_name(STONEPICK)
                    } else {
                        "None"
                    }
                    .into(),
                ),
                (
                    "Binding",
                    if s.bound {
                        "Reinforced".into()
                    } else {
                        format!("{} shards", g.bag[SHARD])
                    },
                ),
                (
                    "Uses",
                    if g.bag[STONEPICK] > 0 {
                        format!("{} / {}", g.durability[STONEPICK], s.max_uses(STONEPICK))
                    } else {
                        "-".into()
                    },
                ),
            ],
        };
        for (j, (label, val)) in rows.iter().enumerate() {
            let y = t + 208. + 34. * j as f32;
            self.text(x + 20., y, label, 16., DULL, 0, 0.);
            self.text(x + 320., y, val, 16., GREEN, 1, 1.);
        }
        if self.tab != 0 {
            let index = if self.tab == 1 { 0 } else { 1 };
            let status = if let Some(p) = s.sites[index] {
                if s.near(g.pos, index) {
                    "In reach".to_string()
                } else {
                    format!("At {} / {} / {}", p[0], p[1], p[2])
                }
            } else {
                "Aim at the ground to place".into()
            };
            self.text(
                x + 20.,
                t + 421.,
                if index == 0 { "COOKPOT" } else { "FOUNDRY" },
                13.,
                AMBER,
                1,
                0.,
            );
            self.text(x + 320., t + 421., status, 14., CREAM, 1, 1.);
            if let Some(job) = s.jobs[index] {
                self.rect(x + 20., t + 436., 300., 6., 0x345349, 255);
                self.rect(
                    x + 20.,
                    t + 436.,
                    300. * (1. - job.left / job.duration),
                    6.,
                    AMBER,
                    255,
                );
            }
        } else {
            self.text(
                x + 20.,
                t + 417.,
                "G   Growth      Y   Yield      D   Drought",
                14.,
                AMBER,
                1,
                0.,
            );
            for (j, line) in [
                "Till a row with the hoe and leave a gap between two plants.",
                "Set stakes in the gap. Pollinate when both parents are ripe.",
                "Harvest the offspring to bank its traits for the next sowing.",
                "Use matching parents for new crops. Aquatics need paddies.",
            ]
            .iter()
            .enumerate()
            {
                self.text(l + 33., t + 441. + 30. * j as f32, line, 15., CREAM, 0, 0.);
            }
        }
        let hints = [
            [
                "Pail a river source, then pour it onto soil",
                "or into a channel. Wet plots grow twice",
                "as fast as wild crops on dry ground.",
            ],
            [
                "Each batch makes two servings.",
                "Comfort reduces hunger loss for 90s.",
                "Vigour speeds up mining for 75s.",
            ],
            [
                "One log gives 4 heat. Lava gives 16.",
                "Tap deep Vishnu with a tier 3 pick, then",
                "tap the vent again to collect a flask.",
            ],
            [
                "Fit a head to a board for a new pick",
                "or upgrade your stone pick. Bronze",
                "reaches tier 3. Repair before it breaks.",
            ],
        ];
        for (j, line) in hints[self.tab].iter().enumerate() {
            self.text(x + 20., t + 475. + 28. * j as f32, line, 15., CREAM, 0, 0.)
        }
        self.text(
            l + 444.,
            t + 598.,
            if g.ttl > 0. {
                &g.message
            } else {
                "Mine a station to pack it. Jobs resume when you place it again."
            },
            16.,
            AMBER,
            1,
            0.5,
        );
        self.text(
            l + 444.,
            t + 633.,
            if self.pad {
                "LB / RB   Page        D-pad   Select        A   Use        B   Done"
            } else {
                "Left / Right   Page        Up / Down   Select        Enter   Use        Esc   Done"
            },
            14.,
            GREEN,
            1,
            0.5,
        );
    }
}
const ACTIONS: [&[(&str, &str, usize)]; 4] = [
    &[
        ("Use water pail", "Aim at a water source", SAND),
        ("Set crop stakes", "Tilled soil + 2 boards", PLANKS),
        ("Pollinate", "Stakes + 2 ripe neighbours", RADISHSEED),
        ("Change priority", "Cycle eight breeding traits", BARLEYSEED),
        ("Switch seeds", "Saved lines / wild seeds", HOE),
    ],
    &[
        ("Place cookpot", "2 bricks + 2 boards", BRICKS),
        ("Chop radish", "1 radish  >  2 cuts", RADISH),
        ("Mill barley", "1 barley  >  2 flour", BARLEY),
        ("Cook root chowder", "2 cuts + 1 flour + 1 board", STEW),
        ("Bake skillet cakes", "1 cut + 2 flour + 1 board", BARLEY),
        ("Eat chowder", "+10 food   /   +12 sat   /   Comfort", STEW),
        ("Eat cakes", "+7 food   /   +8 sat   /   Vigour", BARLEY),
    ],
    &[
        ("Place foundry", "6 bricks + 2 boards", BRICKS),
        ("Tap lava", "Vishnu at Y -18 or below", HERMIT),
        ("Switch module", "Solid / lava / power", SHARD),
        ("Load fuel", "Fuel / log / lava flask", PINE),
        ("Crush copper ore", "1 copper mineral", SUPAI),
        ("Crush tin ore", "1 cassiterite", MUAV),
        ("Melt copper", "1 ore + 2 heat  >  3 liquid", SUPAI),
        ("Melt tin", "1 ore + 2 heat  >  1 liquid", REDWALL),
    ],
    &[
        ("Alloy bronze", "3 copper + 1 tin  >  4 bronze", BRICKS),
        ("Cast copper head", "3 liquid copper", SUPAI),
        ("Cast bronze head", "3 liquid bronze", HERMIT),
        ("Fit copper head", "1 head + 1 board   /   T2", STONEPICK),
        ("Fit bronze head", "1 head + 1 board   /   T3", SHARDPICK),
        ("Bind with shard", "1 shard   /   +90 uses", SHARD),
        ("Cast bronze bar", "1 liquid bronze", REDWALL),
        (
            "Repair metal pick",
            "1 bronze bar   /   +120 uses",
            STONEPICK,
        ),
    ],
];
