use crate::ids::*;
use anyhow::{Result, ensure};
use serde::Deserialize;
use std::{path::Path, sync::OnceLock};

#[derive(Deserialize, Default, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct Material {
    pub id: String,
    pub name: String,
    pub rgb: u32,
    pub base: i32,
    pub age: i32,
    pub rock: String,
    pub best: String,
    pub hardness: f32,
    pub required: u8,
    pub tool: String,
    pub tier: u8,
    pub uses: i32,
    pub speed: f32,
}

#[derive(Deserialize)]
pub struct Recipe {
    output: String,
    #[serde(skip)]
    pub item: usize,
    pub amount: i32,
    pub boards: i32,
    pub rocks: i32,
    pub shards: i32,
    pub cost: String,
}
#[derive(Deserialize)]
pub struct Content {
    materials: Vec<Material>,
    pub recipes: Vec<Recipe>,
}
static DATA: OnceLock<Content> = OnceLock::new();

pub fn parse(data: &str) -> Result<Content> {
    let mut pack: Content = serde_json::from_str(data)?;
    pack.materials
        .sort_by_key(|m| IDS.iter().position(|&id| id == m.id));
    ensure!(
        pack.materials.len() == IDS.len(),
        "Invalid base registry size"
    );
    for (m, id) in pack.materials.iter().zip(IDS) {
        ensure!(
            m.id == id && !m.name.is_empty() && m.hardness >= 0. && (m.uses == 0 || m.speed > 0.),
            "Invalid material {id}"
        );
    }
    ensure!(pack.recipes.len() == 9, "Invalid recipe list");
    for r in &mut pack.recipes {
        r.item = IDS.iter().position(|id| *id == r.output).unwrap_or(AIR);
        ensure!(
            (GRASS..FIELD).contains(&r.item)
                && r.amount > 0
                && r.boards >= 0
                && r.rocks >= 0
                && r.shards >= 0,
            "Invalid recipe"
        );
    }
    Ok(pack)
}
pub fn init(root: &Path) -> Result<()> {
    let path = root.join("mods/ochre/content.json");
    if path.exists() {
        let _ = DATA.set(parse(&std::fs::read_to_string(path)?)?);
    }
    Ok(())
}
pub fn data() -> &'static Content {
    DATA.get_or_init(|| parse(include_str!("../mods/ochre/content.json")).unwrap())
}
#[inline]
pub fn mat(b: usize) -> &'static Material {
    if (IRON_PICK..ITEM_END).contains(&b) {
        return crate::equipment::material(b);
    }
    if (LOG..NATURE_END).contains(&b) {
        return crate::forest::material(b);
    }
    if (SOIL..ECO_END).contains(&b) {
        return crate::ecology::material(b);
    }
    if (STAKES..=LAVA).contains(&b) {
        static EXTRA: OnceLock<[Material; 4]> = OnceLock::new();
        return &EXTRA.get_or_init(|| {
            [
                ("Crop stakes", 0xb98446, "Chop", 0.4),
                ("Cookpot", 0x93644a, "Pick", 1.),
                ("Foundry", 0x644440, "Pick", 2.),
                ("Lava vent", 0xff7824, "", 0.5),
            ]
            .map(|(name, rgb, best, hardness)| Material {
                name: name.into(),
                rgb,
                best: best.into(),
                hardness,
                ..Default::default()
            })
        })[b - STAKES];
    }
    &data().materials[if water(b) { WATER } else { b }]
}
pub fn solid(b: usize) -> bool {
    matches!(b, GRASS..=BRICKS | FIELD | HEARTH | FOUNDRY | SOIL..=PADDY | LOG..SPIRE)
}
pub fn crop(b: usize) -> bool {
    matches!(b, SPROUT..=EAR3|SEEDLING..ECO_END)
}
pub fn plant(b: usize) -> bool {
    matches!(b, TUFT..=SUNFLOWER) || wild(b)
}
pub fn rock(b: usize) -> bool {
    matches!(b, KAIBAB..=VISHNU)
}
pub fn tile(b: usize, y: i32) -> usize {
    match (b, y) {
        (GRASS, 0) => SOD,
        (GRASS, -1) => LOAM,
        (LOG..LEAF, 1 | -1) => NATURE_END + b - LOG,
        (PINE, 1 | -1) => WOODEND,
        (BIRCH, 1 | -1) => BIRCHEND,
        _ => b,
    }
}
pub fn seconds(b: usize, item: usize) -> f32 {
    if b == LAVA {
        return 0.;
    }
    let (s, g) = (mat(b), mat(item));
    if s.required > 0 && (s.best != g.tool || s.required > g.tier) {
        return 0.;
    }
    let hard = if s.hardness > 0. { s.hardness } else { 0.25 };
    (hard
        / if s.best == g.tool {
            g.speed.max(1.)
        } else {
            1.
        })
    .max(0.14)
}
