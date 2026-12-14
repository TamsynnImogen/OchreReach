use super::*;
use crate::ecology::{BED_ACTIONS, Bed, CARE, TABS, book, soil_for};

impl Ui {
    fn field_count(&self, g: &Game) -> usize {
        [
            20,
            46,
            46,
            12,
            29,
            50,
            g.eco.products.len().max(1),
            crate::climate::BIOMES.len(),
            crate::sites::SITES.len(),
        ][self.field_tab]
    }
    pub fn field_change(&mut self, g: &mut Game, tab: i32, row: i32) {
        if tab != 0 {
            self.field_tab = (self.field_tab as i32 + tab).rem_euclid(TABS.len() as i32) as usize;
            self.focus = 0;
        }
        let n = self.field_count(g) as i32;
        self.focus = if row.abs() == 9 {
            (((self.focus / 9) as i32 + row / 9).rem_euclid((n + 8) / 9) * 9) as usize
        } else {
            (self.focus as i32 + row).rem_euclid(n) as usize
        };
        g.ttl = 0.;
    }
    pub(super) fn field_click(&mut self, g: &mut Game) -> i32 {
        let (l, t) = (self.w * 0.5 - 472., self.h * 0.5 - 332.);
        if self.hover(l + 818., t + 22., 98., 38.) {
            return 1;
        }
        for i in 0..TABS.len() {
            if self.hover(l + 28. + i as f32 * 99., t + 82., 96., 41.) {
                self.field_tab = i;
                self.focus = 0;
                g.ttl = 0.;
                return 0;
            }
        }
        for i in 0..9 {
            let row = self.focus / 9 * 9 + i;
            if row < self.field_count(g)
                && self.hover(l + 28., t + 141. + i as f32 * 46., 383., 42.)
            {
                self.focus = row;
                g.ttl = 0.;
                return 0;
            }
        }
        if self.hover(l + 28., t + 561., 91., 39.) {
            self.field_change(g, 0, -9)
        }
        if self.hover(l + 320., t + 561., 91., 39.) {
            self.field_change(g, 0, 9)
        }
        for i in 0..2 {
            if self.hover(l + 454. + 223. * i as f32, t + 534., 213., 48.)
                && (i == 0
                    || matches!(self.field_tab, 1..=4 | 6)
                    || (g.pack.creative
                        && (matches!(self.field_tab, 7 | 8)
                            || (self.field_tab == 5 && self.focus >= 4))))
            {
                g.field_action(self.field_tab, self.focus, i == 1)
            }
        }
        0
    }
    fn entry(&self, g: &Game, i: usize) -> (String, String, u32) {
        let d = book();
        let e = &g.eco;
        match self.field_tab {
            0 if i < 7 => (
                BED_ACTIONS[i].into(),
                if i == 0 {
                    if g.shop.pail { "Full" } else { "Empty" }
                } else {
                    ""
                }
                .into(),
                if i < 3 { 0x71c9d1 } else { GREEN },
            ),
            0 if i < 12 => {
                let c = &d.clays[i - 7];
                (
                    format!("Line with {}", c.name),
                    format!("x{}", e.stock[CLAY - SOIL + i - 7]),
                    c.rgb,
                )
            }
            0 => {
                let s = &d.soils[i - 12];
                (s.name.clone(), format!("x{}", e.stock[i - 12]), s.rgb)
            }
            1 | 2 => {
                let c = &d.crops[i];
                (
                    c.name.clone(),
                    if self.field_tab == 1 {
                        format!("{}  /  {} seeds", c.group, e.seeds[i])
                    } else {
                        format!("x{}", e.food[i])
                    },
                    c.rgb,
                )
            }
            3 | 4 => {
                let b = if self.field_tab == 3 {
                    BLOOM + i
                } else {
                    CLAY + i
                };
                (
                    mat(b).name.clone(),
                    format!("x{}", e.stock[b - SOIL]),
                    mat(b).rgb,
                )
            }
            5 if i < 4 => (CARE[i].into(), "".into(), AMBER),
            5 => {
                let a = &d.animals[i - 4];
                (a.name.clone(), a.zone.clone(), a.rgb)
            }
            7 => {
                let region = crate::climate::BIOMES[i];
                (
                    region.name().into(),
                    region.band().into(),
                    match region.band() {
                        "Cave" => 0xae98d4,
                        "Mountain" => 0xcde5ef,
                        "River" => 0x69c7dd,
                        "Woodland" => GREEN,
                        _ => AMBER,
                    },
                )
            }
            8 => {
                let site = crate::sites::SITES[i];
                (
                    site.name.into(),
                    site.kind.label().into(),
                    if site.kind == crate::sites::Kind::Village {
                        GREEN
                    } else {
                        AMBER
                    },
                )
            }
            _ => e
                .products
                .iter()
                .nth(i)
                .map(|(k, n)| (k.clone(), format!("x{n}"), GREEN))
                .unwrap_or(("Empty store".into(), "".into(), DULL)),
        }
    }
    pub(super) fn field(&mut self, g: &mut Game) {
        let (p, b) = g.targeted_soil();
        let (l, t) = (self.w * 0.5 - 472., self.h * 0.5 - 332.);
        let e = &g.eco;
        let d = book();
        let i = self.focus;
        self.rect(0., 0., self.w, self.h, 0x071513, 165);
        self.rect(l, t, 944., 664., INK, 253);
        self.rect(l, t, 944., 4., AMBER, 255);
        self.mark(l + 41., t + 42., 0.87);
        self.text(l + 79., t + 56., "Field guide", 37., CREAM, 2, 0.);
        self.text(
            l + 793.,
            t + 47.,
            format!(
                "{}   /   Day {}     {} C     {}     {}",
                e.season_name(),
                e.day + 1,
                e.temp(g.feet()),
                if e.clock > 455. { "Night" } else { "Daylight" },
                if g.shop.pail {
                    "Pail full"
                } else {
                    "Pail empty"
                }
            ),
            15.,
            GREEN,
            1,
            1.,
        );
        self.button(
            l + 818.,
            t + 22.,
            98.,
            38.,
            if self.pad { "B   Done" } else { "Done" },
            true,
        );
        for (n, s) in TABS.iter().enumerate() {
            self.button(
                l + 28. + n as f32 * 99.,
                t + 82.,
                96.,
                41.,
                s,
                n == self.field_tab,
            )
        }
        let count = self.field_count(g);
        for k in 0..9 {
            let row = i / 9 * 9 + k;
            if row >= count {
                break;
            }
            let y = t + 141. + k as f32 * 46.;
            let (name, qty, col) = self.entry(g, row);
            self.rect(
                l + 28.,
                y,
                383.,
                42.,
                if row == i {
                    0x39584f
                } else if self.hover(l + 28., y, 383., 42.) {
                    0x314740
                } else {
                    0x213937
                },
                255,
            );
            if i == row {
                self.rect(l + 28., y, 3., 42., AMBER, 255)
            }
            self.rect(l + 44., y + 14., 14., 14., col, 255);
            self.text(
                l + 70.,
                y + 27.,
                name,
                16.,
                if i == row { AMBER } else { CREAM },
                1,
                0.,
            );
            self.text(l + 397., y + 27., qty, 14., DULL, 0, 1.);
        }
        self.button(l + 28., t + 561., 91., 39., "< Prev", false);
        self.button(l + 320., t + 561., 91., 39., "Next >", false);
        self.text(
            l + 218.,
            t + 586.,
            format!("{}   /   {}", i / 9 + 1, count.div_ceil(9)),
            16.,
            GREEN,
            1,
            0.5,
        );
        let x = l + 454.;
        self.rect(x - 20., t + 141., 482., 459., 0x0d1f1e, 255);
        let (name, _, col) = self.entry(g, i);
        self.text(x, t + 180., name, 27., CREAM, 2, 0.);
        self.rect(x, t + 193., 439., 3., col, 255);
        let mut info = vec![];
        let mut alt = "";
        let mut primary = "Apply";
        let hints;
        match self.field_tab {
            0 => {
                let bed = e
                    .bed(p)
                    .cloned()
                    .unwrap_or_else(|| Bed::new(p, soil_for(p, b)));
                let s = &d.soils[if i >= 12 { i - 12 } else { bed.soil }];
                let current = if i >= 12 { Bed::new(p, i - 12) } else { bed };
                info.push((
                    "Target",
                    if b == AIR {
                        "Look at the ground".into()
                    } else {
                        mat(b).name.clone()
                    },
                ));
                info.push(("Soil profile", s.name.clone()));
                info.push((
                    "N   /   P   /   K",
                    format!(
                        "{}    /    {}    /    {}",
                        current.npk[0], current.npk[1], current.npk[2]
                    ),
                ));
                info.push(("Acidity", format!("pH {:0.1}", current.ph)));
                info.push((
                    "Retention   /   Drainage",
                    format!("{}   /   {}", s.retention, s.drainage),
                ));
                let mut status = format!("{}%", current.moisture.ceil());
                if current.mulch {
                    status.push_str("   /   Mulch");
                }
                if current.glass {
                    status.push_str("   /   Glass");
                }
                info.push(("Moisture", status));
                info.push((
                    "Liner",
                    current
                        .liner
                        .map(|l| d.clays[l].name.clone())
                        .unwrap_or_else(|| "None".into()),
                ));
                hints = match i {
                    0 => [
                        "Fill from a river, then pour on a lined paddy.",
                        "A channel beside the liner refills it automatically.",
                    ],
                    1 => [
                        "Aim at bare soil with a hoe in your pack.",
                        "Choose a crop to plant on the tilled field.",
                    ],
                    2 => [
                        "Add a full pail to this field or paddy.",
                        "Dry paddies pause aquatic crops.",
                    ],
                    3 => [
                        "Use manure, compost or two matching harvest items.",
                        "Restores nutrients and slows moisture loss.",
                    ],
                    4 => [
                        "Process calcite for lime. Each dose adds 0.5 pH.",
                        "Use acidic soils for berries.",
                    ],
                    5 => [
                        "One glass and a board protect a bed from cold.",
                        "Process quartz near your foundry to make glass.",
                    ],
                    6 => [
                        "Remove a liner from an empty paddy.",
                        "The clay returns to your stores.",
                    ],
                    7..=11 => {
                        primary = "Line paddy";
                        info.push(("Seal rating", format!("{} / 100", d.clays[i - 7].seal)));
                        [
                            "Line a bare tilled field with one portion of clay.",
                            "Pour a pail or run water beside the bed.",
                        ]
                    }
                    _ => {
                        primary = "Place soil";
                        [
                            "Dig this soil with a spade, then place it here.",
                            "Till it to establish a new field.",
                        ]
                    }
                }
            }
            1 | 2 => {
                let c = &d.crops[i];
                let s = &d.soils[c.soil];
                info.push(("Family", c.group.clone()));
                info.push(("Preferred soil", s.name.clone()));
                info.push(("Ideal temperature", format!("{} C", c.temp)));
                info.push(("Base time", format!("{} s", c.seconds)));
                let line = e.lines[i];
                info.push(("Saved traits", line.label()));
                info.push((
                    "Frost / Resist / Feed / Size / Taste",
                    format!(
                        "{} / {} / {} / {} / {}",
                        line.frost + 1,
                        line.resistance + 1,
                        line.efficiency + 1,
                        line.size + 1,
                        line.flavour + 1
                    ),
                ));
                info.push((
                    "Seeds   /   Produce",
                    format!("{}   /   {}", e.seeds[i], e.food[i]),
                ));
                if let Some(bed) = e.bed(p) {
                    let rating = if c.group == "Paddy" && b != PADDY {
                        "Flood a paddy".to_owned()
                    } else if c.group != "Paddy" && basin(b) {
                        "Needs dry land".to_owned()
                    } else {
                        format!("{:.0}%", 100.0 * bed.speed(CROP + i, e.temp(p)) / 1.22)
                    };
                    info.push((
                        "Bed suitability",
                        format!("{}   /   {}", d.soils[bed.soil].name, rating),
                    ));
                }
                if self.field_tab == 1 {
                    primary = "Select / sow";
                    alt = if g.pack.creative {
                        "Ripen target"
                    } else {
                        "Trade for seeds"
                    };
                    hints = [
                        if c.group == "Paddy" {
                            "Plant in a flooded, clay-lined bed."
                        } else {
                            "Sow on a targeted bed, or select for the hoe."
                        },
                        if g.pack.creative {
                            "Free seeds. Ripen the crop in your sights."
                        } else {
                            "Trade one radish or harvest item for two seeds."
                        },
                    ];
                } else {
                    primary = if c.group == "Fibre" {
                        "Spin cloth"
                    } else {
                        "Cook"
                    };
                    alt = "Compost";
                    hints = [
                        "Cook at a pot with a board. Eat in Goods.",
                        "Fibre makes cloth. Compost restores soil nutrients.",
                    ];
                }
            }
            3 | 4 => {
                let b = if self.field_tab == 3 {
                    BLOOM + i
                } else {
                    CLAY + i
                };
                let (location, prod) = if wild(b) {
                    let f = &d.flowers[i];
                    (f.habitat.clone(), &f.product)
                } else if b < ORE {
                    let c = &d.clays[i];
                    (format!("Banks   /   Seal {}", c.seal), &c.product)
                } else {
                    let o = &d.ores[b - ORE];
                    (o.host.clone(), &o.product)
                };
                info.push(("Found in", location));
                info.push(("Collected", e.stock[b - SOIL].to_string()));
                info.push(("Product", prod.clone()));
                info.push((
                    "On hand",
                    match prod.as_str() {
                        "Copper" => g.shop.ore[0],
                        "Tin" => g.shop.ore[1],
                        _ => e.count(prod),
                    }
                    .to_string(),
                ));
                if !wild(b) {
                    info.push((
                        "Tool",
                        if mat(b).required > 0 {
                            format!("Pick tier {}", mat(b).required)
                        } else {
                            "Spade".into()
                        },
                    ));
                    info.push(("Hardness", format!("{:0.1}", mat(b).hardness)))
                }
                primary = "Process";
                alt = if wild(b) { "Replant" } else { "Place block" };
                hints = if wild(b) {
                    [
                        "Use a flower to collect it. Replant on soil.",
                        "Process gathered blooms to make goods.",
                    ]
                } else {
                    [
                        "Process at the foundry. Firing costs one heat.",
                        "Crush copper, tin or fuel without spending heat.",
                    ]
                };
            }
            5 if i < 4 => {
                if let Some(n) = g.nearest() {
                    let a = &e.animals[n];
                    info.push(("In reach", a.spec().name.clone()));
                    info.push(("Health", format!("{} / {}", a.hp(), a.max_hp())));
                    info.push((
                        "Sex   /   Age",
                        format!(
                            "{}   /   {}",
                            if a.female { "Female" } else { "Male" },
                            if a.age < 300. { "Young" } else { "Adult" }
                        ),
                    ));
                    info.push(("Trust", format!("{} / 5", a.trust)));
                    info.push((
                        "Food   /   Water",
                        format!("{}   /   {}", a.hunger.ceil(), a.thirst.ceil()),
                    ));
                    info.push(("Produces", a.spec().product.clone()));
                    info.push((
                        "Offspring",
                        if a.gestation > 0. {
                            format!("{} s", a.gestation.ceil())
                        } else {
                            "-".into()
                        },
                    ));
                } else {
                    info.push(("In reach", "No animal nearby".into()))
                }
                primary = CARE[i];
                hints = [
                    "Look towards livestock within six blocks.",
                    "Feed three times to bond. Water with a full pail.",
                ];
            }
            5 => {
                let a = &d.animals[i - 4];
                info.push(("Habitat", a.zone.clone()));
                info.push(("Produces", a.product.clone()));
                info.push((
                    "Nearby",
                    e.animals
                        .iter()
                        .filter(|x| x.kind == i - 4)
                        .count()
                        .to_string(),
                ));
                primary = "Locate";
                if g.pack.creative {
                    alt = "Spawn";
                }
                hints = [
                    "The first four rows are for animal care.",
                    if g.pack.creative {
                        "Aim at open ground to spawn this species."
                    } else {
                        "Bonded livestock and their offspring persist."
                    },
                ];
            }
            7 => {
                let region = crate::climate::BIOMES[i];
                let (here, temp) = crate::climate::local(g.feet(), e.season());
                let (terrain, feature) = region.feature();
                info.push(("Landscape", region.band().into()));
                info.push(("Terrain", terrain.into()));
                info.push(("Look for", feature.into()));
                info.push(("Current biome", here.name().into()));
                info.push(("Local temperature", format!("{temp} C")));
                info.push(("Season", e.season_name().into()));
                primary = "Locate";
                if g.pack.creative {
                    alt = "Visit";
                }
                hints = [
                    "Locate a survey site near the overlook.",
                    if g.pack.creative {
                        "Visit moves you there in flight. Close to explore."
                    } else {
                        "Creative mode also allows travel to survey sites."
                    },
                ];
            }
            8 => {
                let site = crate::sites::SITES[i];
                let v = site.p;
                info.push(("Biome", site.biome.name().into()));
                info.push(("Site", site.kind.label().into()));
                info.push(("Coordinates", format!("X {}   Y {}   Z {}", v.x, v.y, v.z)));
                info.push((
                    "Distance",
                    format!("{:.0} blocks", g.pos.distance(v.as_vec3())),
                ));
                let town = site.kind == crate::sites::Kind::Village;
                if town {
                    info.push(("Grower", "2 radishes for 3 barley seeds".into()));
                    info.push(("Cook", "3 barley for 1 stew".into()));
                    info.push(("Mason", "4 boards for 3 bricks".into()));
                }
                primary = "Locate";
                if g.pack.creative {
                    alt = "Visit";
                }
                hints = [
                    if town {
                        "Meet villagers in the square or at home."
                    } else {
                        "Explore the site and gather its materials."
                    },
                    if g.pack.creative {
                        "Visit moves you to an open approach."
                    } else {
                        "Locate shows coordinates while you travel."
                    },
                ];
            }
            _ => {
                primary = "Use";
                alt = "Trade";
                hints = [
                    "Eat meals here or trade one item for two boards.",
                    "Use lime, glass and compost on the Beds page.",
                ];
                info.push(("Stored", e.count(&self.entry(g, i).0).to_string()))
            }
        }
        for (j, (key, value)) in info.into_iter().enumerate() {
            let y = t + 224. + j as f32 * 30.;
            self.text(x, y, key, 16., DULL, 0, 0.);
            self.text(x + 437., y, value, 16., GREEN, 1, 1.);
        }
        for (j, s) in hints.iter().enumerate() {
            self.text(x, t + 475. + j as f32 * 25., s, 16., CREAM, 0, 0.)
        }
        self.button(x, t + 534., 213., 48., primary, true);
        if alt != "" {
            self.button(x + 223., t + 534., 213., 48., alt, false)
        }
        self.text(
            l + 472.,
            t + 638.,
            if g.ttl > 0. {
                &g.message
            } else if self.pad {
                "D-pad   Navigate       LB / RB   Page       A / X   Actions       B   Close"
            } else {
                "Arrows   Navigate       Q / E   Page       Enter / Space   Actions       B   Close"
            },
            16.,
            if g.ttl > 0. { AMBER } else { GREEN },
            1,
            0.5,
        );
    }
}
