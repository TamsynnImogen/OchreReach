use crate::{
    content::{Material, mat},
    game::Game,
    ids::*,
};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct Equipment {
    pub uses: [i32; 8],
    pub made: [bool; 8],
    pub worn: [usize; 4],
    pub preview: [usize; 4],
}
impl Equipment {
    pub fn valid(&self) -> bool {
        self.uses
            .iter()
            .enumerate()
            .all(|(k, n)| (0..=mat(IRON_PICK + k).uses).contains(n))
            && self.worn.iter().enumerate().all(|(slot, &id)| {
                id == 0 || armour(id) && id % 4 == slot && self.made[id - ARMOUR_START]
            })
            && self
                .preview
                .iter()
                .enumerate()
                .all(|(slot, &id)| id == 0 || armour(id) && id % 4 == slot)
    }
}

pub struct Plan {
    name: &'static str,
    rgb: u32,
    tool: &'static str,
    tier: u8,
    uses: i32,
    speed: f32,
    // Boards, bronze ingots, processed iron, shards, fabric.
    cost: [i32; 5],
    pub benefit: &'static str,
}
impl Plan {
    pub fn price(&self) -> String {
        self.cost
            .iter()
            .zip(["board", "bronze", "iron", "shard", "fabric"])
            .filter(|(n, _)| **n > 0)
            .map(|(n, name)| {
                format!(
                    "{n} {name}{}",
                    if *n > 1 && matches!(name, "board" | "shard") {
                        "s"
                    } else {
                        ""
                    }
                )
            })
            .collect::<Vec<_>>()
            .join(" + ")
    }
}
const fn plan(
    name: &'static str,
    rgb: u32,
    tool: &'static str,
    tier: u8,
    uses: i32,
    speed: f32,
    cost: [i32; 5],
    benefit: &'static str,
) -> Plan {
    Plan {
        name,
        rgb,
        tool,
        tier,
        uses,
        speed,
        cost,
        benefit,
    }
}
const IRON: u32 = 0xb2ccdc;
const BRONZE: u32 = 0xf8aa51;
const CLOTH: u32 = 0x55998a;
pub static PLANS: [Plan; 16] = [
    plan(
        "Iron pick",
        IRON,
        "Pick",
        3,
        280,
        4.5,
        [2, 0, 3, 0, 0],
        "Tier 3 mining",
    ),
    plan(
        "Bronze axe",
        BRONZE,
        "Chop",
        2,
        210,
        6.4,
        [2, 2, 0, 0, 0],
        "Fast woodcutting",
    ),
    plan(
        "Iron spade",
        IRON,
        "Dig",
        2,
        230,
        6.,
        [2, 0, 1, 0, 0],
        "Fast digging",
    ),
    plan(
        "Bronze hoe",
        BRONZE,
        "Till",
        2,
        260,
        3.,
        [2, 1, 0, 0, 0],
        "Tilling and sowing",
    ),
    plan(
        "Iron shears",
        IRON,
        "Shear",
        2,
        180,
        5.,
        [0, 0, 2, 0, 0],
        "Sheep and foliage",
    ),
    plan(
        "Bronze sword",
        BRONZE,
        "Combat",
        2,
        200,
        1.,
        [1, 2, 0, 0, 0],
        "6 damage / quick",
    ),
    plan(
        "Iron spear",
        IRON,
        "Combat",
        2,
        170,
        1.,
        [3, 0, 2, 0, 0],
        "5 damage / long reach",
    ),
    plan(
        "Shard mace",
        0x4bdbd0,
        "Combat",
        3,
        260,
        1.,
        [2, 0, 1, 2, 0],
        "10 damage / heavy",
    ),
    plan(
        "Quilted hood",
        CLOTH,
        "",
        0,
        0,
        0.,
        [0, 0, 0, 0, 1],
        "4% defence",
    ),
    plan(
        "Quilted coat",
        CLOTH,
        "",
        0,
        0,
        0.,
        [0, 0, 0, 0, 3],
        "9% defence",
    ),
    plan(
        "Quilted gloves",
        CLOTH,
        "",
        0,
        0,
        0.,
        [0, 0, 0, 0, 1],
        "3% defence",
    ),
    plan(
        "Quilted leggings",
        CLOTH,
        "",
        0,
        0,
        0.,
        [0, 0, 0, 0, 2],
        "6% defence",
    ),
    plan(
        "Iron helm",
        IRON,
        "",
        0,
        0,
        0.,
        [0, 0, 2, 0, 1],
        "10% defence",
    ),
    plan(
        "Iron cuirass",
        IRON,
        "",
        0,
        0,
        0.,
        [0, 0, 4, 0, 2],
        "20% defence",
    ),
    plan(
        "Iron gauntlets",
        IRON,
        "",
        0,
        0,
        0.,
        [0, 0, 1, 0, 1],
        "7% defence",
    ),
    plan(
        "Iron greaves",
        IRON,
        "",
        0,
        0,
        0.,
        [0, 0, 3, 0, 1],
        "13% defence",
    ),
];
pub fn material(id: usize) -> &'static Material {
    static TABLE: OnceLock<Vec<Material>> = OnceLock::new();
    &TABLE.get_or_init(|| {
        PLANS
            .iter()
            .map(|p| Material {
                name: p.name.into(),
                rgb: p.rgb,
                tool: p.tool.into(),
                uses: p.uses,
                tier: p.tier,
                speed: p.speed,
                ..Default::default()
            })
            .chain(crate::ecology::book().animals.iter().map(|s| Material {
                name: format!("{} spawn egg", s.name),
                rgb: s.rgb,
                ..Default::default()
            }))
            .collect()
    })[id - IRON_PICK]
}
impl Game {
    pub fn remaining(&self, b: usize) -> i32 {
        if implement(b) {
            self.kit.uses[b - IRON_PICK]
        } else {
            self.durability[b]
        }
    }
    pub fn worn(&self) -> [usize; 4] {
        if self.pack.creative {
            self.kit.preview
        } else {
            self.kit.worn
        }
    }
    pub fn dressed(&self) -> [usize; 14] {
        let mut look = self.outfit.0;
        for (i, b) in self.worn().into_iter().enumerate() {
            if b != AIR {
                look[10 + i] = 4 + (b - ARMOUR_START) / 4;
            }
        }
        look
    }
    pub fn defence(&self) -> i32 {
        self.worn()
            .into_iter()
            .filter(|&b| b != AIR)
            .map(|b| [4, 9, 3, 6, 10, 20, 7, 13][b - ARMOUR_START])
            .sum()
    }
    pub fn dress(&mut self, b: usize) {
        if !armour(b) || (!self.pack.creative && !self.kit.made[b - ARMOUR_START]) {
            return;
        }
        let slots = if self.pack.creative {
            &mut self.kit.preview
        } else {
            &mut self.kit.worn
        };
        let slot = &mut slots[b % 4];
        *slot = if *slot == b { AIR } else { b };
        self.note(format!(
            "{}   /   {}% protection",
            mat(b).name,
            self.defence()
        ));
    }
    pub fn supplies(&self) -> [i32; 5] {
        [
            self.bag[PLANKS],
            self.shop.ingots[2],
            self.eco.count("Iron"),
            self.bag[SHARD],
            ["Cloth", "Wool", "Linen"]
                .iter()
                .map(|k| self.eco.count(k))
                .sum(),
        ]
    }
    pub fn affordable(&self, p: &Plan) -> bool {
        self.supplies()
            .into_iter()
            .zip(p.cost)
            .all(|(have, need)| have >= need)
    }
    pub fn make_gear(&mut self, b: usize) {
        if self.pack.creative || !(IRON_PICK..EGG).contains(&b) {
            return;
        }
        if armour(b) && self.kit.made[b - ARMOUR_START] {
            self.dress(b);
            return;
        }
        if implement(b) && self.quantity(b) > 0 {
            self.select(b);
            self.note("Equipped from pack");
            return;
        }
        let p = &PLANS[b - IRON_PICK];
        if !self.affordable(p) {
            self.note(format!("Requires {}", p.price()));
            return;
        }
        let [boards, bronze, iron, shards, mut fabric] = p.cost;
        self.take(PLANKS, boards);
        self.shop.ingots[2] -= bronze;
        if iron > 0 {
            self.eco.add("Iron", -iron)
        }
        self.take(SHARD, shards);
        for name in ["Cloth", "Wool", "Linen"] {
            let n = self.eco.count(name).min(fabric);
            if n > 0 {
                self.eco.add(name, -n);
                fabric -= n;
            }
        }
        if armour(b) {
            self.kit.made[b - ARMOUR_START] = true;
            self.dress(b);
        } else {
            self.give(b, 1);
            self.select(b);
            self.note(format!("Made {}", p.name));
        }
        self.sounds.push(2);
    }
}
pub fn egg_spot(b: usize) -> u32 {
    let c = mat(b).rgb;
    if (c >> 16) * 3 + ((c >> 8) & 255) * 6 + (c & 255) > 1440 {
        0x523d39
    } else {
        0xffde93
    }
}
