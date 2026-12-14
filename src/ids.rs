#![allow(dead_code)] // Keep names for every serialized material, including data-only beds.
// Frozen OCHRE1/2 IDs. Keep this mapping independent of pack order.
pub const AIR: usize = 0;
pub const WATER: usize = 1;
pub const TUFT: usize = 2;
pub const POPPY: usize = 3;
pub const LUPINE: usize = 4;
pub const SUNFLOWER: usize = 5;
pub const GRASS: usize = 6;
pub const LOAM: usize = 7;
pub const SAND: usize = 8;
pub const PINE: usize = 9;
pub const NEEDLES: usize = 10;
pub const BIRCH: usize = 11;
pub const GOLD: usize = 12;
pub const KAIBAB: usize = 13;
pub const TOROWEAP: usize = 14;
pub const COCONINO: usize = 15;
pub const HERMIT: usize = 16;
pub const SUPAI: usize = 17;
pub const REDWALL: usize = 18;
pub const MUAV: usize = 19;
pub const ANGEL: usize = 20;
pub const TAPEATS: usize = 21;
pub const VISHNU: usize = 22;
pub const PLANKS: usize = 23;
pub const BRICKS: usize = 24;
pub const WOODPICK: usize = 25;
pub const STONEPICK: usize = 26;
pub const SHARDPICK: usize = 27;
pub const AXE: usize = 28;
pub const SPADE: usize = 29;
pub const HOE: usize = 30;
pub const RADISHSEED: usize = 31;
pub const BARLEYSEED: usize = 32;
pub const RADISH: usize = 33;
pub const BARLEY: usize = 34;
pub const STEW: usize = 35;
pub const SHARD: usize = 36;
pub const FIELD: usize = 37;
pub const SPROUT: usize = 38;
pub const LEAVES: usize = 39;
pub const BULB: usize = 40;
pub const RIPE: usize = 41;
pub const EAR0: usize = 42;
pub const EAR1: usize = 43;
pub const EAR2: usize = 44;
pub const EAR3: usize = 45;
pub const SOD: usize = 46;
pub const WOODEND: usize = 47;
pub const BIRCHEND: usize = 48;
pub const STEM: usize = 49;
pub const PETAL: usize = 50;
pub const SHELL: usize = 51;
pub const EYE: usize = 52;
pub const IDS: [&str; 53] = [
    "ochre:air",
    "ochre:water",
    "ochre:tuft",
    "ochre:poppy",
    "ochre:lupine",
    "ochre:sunflower",
    "ochre:grass",
    "ochre:loam",
    "ochre:sand",
    "ochre:pine",
    "ochre:needles",
    "ochre:birch",
    "ochre:gold",
    "ochre:kaibab",
    "ochre:toroweap",
    "ochre:coconino",
    "ochre:hermit",
    "ochre:supai",
    "ochre:redwall",
    "ochre:muav",
    "ochre:angel",
    "ochre:tapeats",
    "ochre:vishnu",
    "ochre:planks",
    "ochre:bricks",
    "ochre:wood_pick",
    "ochre:stone_pick",
    "ochre:shard_pick",
    "ochre:axe",
    "ochre:spade",
    "ochre:hoe",
    "ochre:radish_seed",
    "ochre:barley_seed",
    "ochre:radish",
    "ochre:barley",
    "ochre:stew",
    "ochre:shard",
    "ochre:field",
    "ochre:sprout",
    "ochre:leaves",
    "ochre:bulb",
    "ochre:ripe",
    "ochre:ear0",
    "ochre:ear1",
    "ochre:ear2",
    "ochre:ear3",
    "ochre:sod",
    "ochre:wood_end",
    "ochre:birch_end",
    "ochre:stem",
    "ochre:petal",
    "ochre:shell",
    "ochre:eye",
];

// Transient levels use the water material. A falling column resets horizontal range.
pub const FLOW: usize = 64;
pub const FALL: usize = FLOW + 7;
pub fn water(b: usize) -> bool {
    matches!(b, WATER | FLOW..=FALL)
}
pub fn height(b: usize) -> f32 {
    match b {
        FALL => 1.,
        FLOW..FALL => 0.88 - (b - FLOW + 1) as f32 * 0.105,
        WATER => 0.88,
        _ => 0.,
    }
}
pub const STAKES: usize = 53;
pub const HEARTH: usize = 54;
pub const FOUNDRY: usize = 55;
pub const LAVA: usize = 56;

// OCHRE4 additions are stored in the ecology ledger, outside the fixed legacy pack.
pub const SOIL: usize = 72;
pub const CLAY: usize = 80;
pub const ORE: usize = 85;
pub const BASIN: usize = 109;
pub const PADDY: usize = 110;
pub const BLOOM: usize = 111;
pub const SEEDLING: usize = 123;
pub const SHOOT: usize = 124;
pub const CROP: usize = 125;
pub const MATURE: usize = 171;
pub const ECO_END: usize = 217;
pub fn wild(b: usize) -> bool {
    (BLOOM..SEEDLING).contains(&b)
}
pub fn earth(b: usize) -> bool {
    matches!(b, GRASS | LOAM | SAND | SOIL..CLAY)
}
pub fn basin(b: usize) -> bool {
    matches!(b, BASIN | PADDY)
}

// Natural materials use the last portion of the byte-sized voxel namespace.
pub const LOG: usize = ECO_END;
pub const LEAF: usize = LOG + 10;
pub const SNOW: usize = LEAF + 10;
pub const TALUS: usize = SNOW + 1;
pub const MOSS: usize = TALUS + 1;
pub const SPIRE: usize = MOSS + 1;
pub const PENDANT: usize = SPIRE + 1;
pub const CRYSTAL: usize = PENDANT + 1;
pub const FERN: usize = CRYSTAL + 1;
pub const FUNGUS: usize = FERN + 1;
pub const NATURE_END: usize = FUNGUS + 1;
pub fn canopy(id: usize) -> bool {
    matches!(id, NEEDLES | GOLD | LEAF..SNOW)
}
pub fn timber(id: usize) -> bool {
    matches!(id, PINE | BIRCH | LOG..LEAF)
}
pub fn cave_plant(id: usize) -> bool {
    (SPIRE..NATURE_END).contains(&id)
}

// Inventory-only identifiers never enter byte-sized terrain or the texture atlas.
pub const IRON_PICK: usize = 256;
pub const BRONZE_AXE: usize = 257;
pub const IRON_SPADE: usize = 258;
pub const BRONZE_HOE: usize = 259;
pub const SHEARS: usize = 260;
pub const BRONZE_SWORD: usize = 261;
pub const IRON_SPEAR: usize = 262;
pub const SHARD_MACE: usize = 263;
pub const ARMOUR_START: usize = 264;
pub const EGG: usize = ARMOUR_START + 8;
pub const ITEM_END: usize = EGG + 46;
pub fn egg(id: usize) -> bool {
    (EGG..ITEM_END).contains(&id)
}
pub fn armour(id: usize) -> bool {
    (ARMOUR_START..EGG).contains(&id)
}
pub fn implement(id: usize) -> bool {
    (IRON_PICK..ARMOUR_START).contains(&id)
}
