// The first eight positions are the hotbar. The legacy totals are retained for
// recipes and the field guide, and checked against the slots when loading.
use crate::{game::Game, ids::*};
use serde::{Deserialize, Serialize};
pub const PAGE: usize = 32;
pub const STACK: i32 = 64;
#[derive(Clone, Copy, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stack {
    pub id: usize,
    pub n: i32,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pack {
    pub slots: Vec<Stack>,
    pub creative: bool,
    pub palette: [usize; 8],
    pub survival_slot: usize,
    pub survival_flight: bool,
}
impl Default for Pack {
    fn default() -> Self {
        Self {
            slots: vec![Stack::default(); PAGE + 8],
            creative: false,
            palette: [SHARDPICK, HOE, GRASS, PLANKS, BRICKS, WATER, CLAY, ORE],
            survival_slot: 0,
            survival_flight: false,
        }
    }
}
pub fn items() -> impl Iterator<Item = usize> {
    (GRASS..FIELD)
        .chain(SOIL..BASIN)
        .chain(BLOOM..SEEDLING)
        .chain(LOG..SPIRE)
        .chain(IRON_PICK..ARMOUR_START)
}
pub const TABS: [&str; 8] = [
    "Build", "Earth", "Wood", "Plants", "Ores", "Gear", "Armour", "Eggs",
];
pub const CATEGORIES: usize = 10;
pub fn category(page: usize) -> &'static [usize] {
    static GROUPS: std::sync::OnceLock<[Vec<usize>; CATEGORIES]> = std::sync::OnceLock::new();
    &GROUPS.get_or_init(|| {
        [
            [GRASS, LOAM, SAND, PLANKS, BRICKS, WATER, SNOW, TALUS, MOSS]
                .into_iter()
                .chain(KAIBAB..=VISHNU)
                .collect(),
            (SOIL..ORE).collect(),
            (PINE..KAIBAB).chain(LOG..SNOW).collect(),
            (BLOOM..SEEDLING).chain(RADISHSEED..=STEW).collect(),
            (ORE..BASIN).chain([SHARD]).collect(),
            (WOODPICK..=HOE).chain(IRON_PICK..ARMOUR_START).collect(),
            (ARMOUR_START..EGG).collect(),
            (EGG..EGG + 20).collect(),
            (EGG + 20..EGG + 35).collect(),
            (EGG + 35..ITEM_END).collect(),
        ]
    })[page]
}
pub fn storable(id: usize) -> bool {
    matches!(id,GRASS..FIELD|SOIL..BASIN|BLOOM..SEEDLING|LOG..SPIRE|IRON_PICK..ARMOUR_START)
}
impl Pack {
    pub fn pages(&self) -> usize {
        if self.creative {
            CATEGORIES
        } else {
            (self.slots.len() - 8) / PAGE
        }
    }
    pub fn insert(&mut self, id: usize, mut n: i32, auto_bar: bool) {
        for s in &mut self.slots {
            if s.id == id && s.n < STACK {
                let add = n.min(STACK - s.n);
                s.n += add;
                n -= add;
                if n == 0 {
                    return;
                }
            }
        }
        let mut start = if auto_bar { 0 } else { 8 };
        while n > 0 {
            let index = self.slots[start..]
                .iter()
                .position(|s| s.n == 0)
                .map(|i| start + i)
                .unwrap_or_else(|| {
                    let old = self.slots.len();
                    self.slots.resize(old + PAGE, Stack::default());
                    old
                });
            // Preserve unusually large legacy inventories without allocating millions of slots.
            let count = if n > STACK * 1024 { n } else { n.min(STACK) };
            self.slots[index] = Stack { id, n: count };
            n -= count;
            start = index + 1;
        }
    }
}
impl Game {
    pub fn quantity(&self, b: usize) -> i32 {
        if implement(b) {
            i32::from(self.remaining(b) > 0)
        } else if b < FIELD {
            self.bag[b]
        } else {
            self.eco.stock[b - SOIL]
        }
    }
    pub fn hotbar(&self) -> &[usize; 8] {
        if self.pack.creative {
            &self.pack.palette
        } else {
            &self.bar
        }
    }
    pub fn rebuild_slots(&mut self) {
        self.pack = Pack::default();
        for id in items() {
            let mut n = self.quantity(id);
            for (k, b) in self.bar.iter_mut().enumerate() {
                if *b != id {
                    continue;
                }
                if n == 0 {
                    *b = AIR;
                    continue;
                }
                let c = n.min(STACK);
                self.pack.slots[k] = Stack { id, n: c };
                n -= c;
            }
            self.pack.insert(id, n, false)
        }
        self.sync_bar()
    }
    pub fn layout_valid(&self) -> bool {
        let p = &self.pack;
        if p.survival_slot >= 8
            || p.slots.len() < PAGE + 8
            || (p.slots.len() - 8) % PAGE != 0
            || !p
                .palette
                .iter()
                .all(|&id| storable(id) || id == WATER || egg(id))
        {
            return false;
        }
        let mut counts = [0i64; ARMOUR_START];
        for (i, s) in p.slots.iter().enumerate() {
            if i < 8 && self.bar[i] != s.id {
                return false;
            }
            if s.id == AIR && s.n == 0 {
                continue;
            }
            if !storable(s.id) || s.n < 1 || s.n > 100000000 {
                return false;
            }
            counts[s.id] += s.n as i64;
        }
        items().all(|b| counts[b] == self.quantity(b) as i64)
    }
    fn sync_bar(&mut self) {
        self.bar = std::array::from_fn(|i| self.pack.slots[i].id);
    }
    pub fn select(&mut self, b: usize) {
        if self.pack.creative && (storable(b) || b == WATER || egg(b)) {
            self.pack.palette[self.slot] = b;
            return;
        }
        if !storable(b) || self.quantity(b) == 0 {
            self.note("None in pack");
            return;
        }
        if let Some(i) = self.pack.slots.iter().position(|s| s.id == b) {
            if i < 8 {
                self.slot = i
            } else {
                self.pack.slots.swap(i, self.slot);
                self.sync_bar();
            }
        }
    }
    pub fn give(&mut self, b: usize, n: i32) {
        if n <= 0 {
            return;
        }
        if implement(b) {
            assert!(n == 1 && self.quantity(b) == 0);
            self.kit.uses[b - IRON_PICK] = crate::content::mat(b).uses;
        } else if b < FIELD {
            self.bag[b] += n;
        } else {
            self.eco.stock[b - SOIL] += n;
        }
        self.pack.insert(b, n, true);
        self.sync_bar();
    }
    pub(crate) fn take(&mut self, b: usize, mut n: i32) {
        if n <= 0 {
            return;
        }
        assert!(self.quantity(b) >= n);
        if implement(b) {
            self.kit.uses[b - IRON_PICK] = 0;
        } else if b < FIELD {
            self.bag[b] -= n;
        } else {
            self.eco.stock[b - SOIL] -= n;
        }
        for i in std::iter::once(self.slot).chain(0..self.pack.slots.len()) {
            let s = &mut self.pack.slots[i];
            if s.id != b {
                continue;
            }
            let k = s.n.min(n);
            s.n -= k;
            n -= k;
            if s.n == 0 {
                *s = Stack::default();
            }
            if n == 0 {
                break;
            }
        }
        self.sync_bar();
    }
    pub fn move_stack(&mut self, from: usize, to: usize, n: i32) -> i32 {
        if self.pack.creative || from == to || n <= 0 {
            return 0;
        }
        let slots = &mut self.pack.slots;
        let a = slots[from];
        let b = slots[to];
        if a.id == AIR {
            return 0;
        }
        let moved = if b.id == AIR || a.id == b.id {
            let count = if b.id == AIR && n == a.n {
                n
            } else {
                n.min(a.n).min((STACK - b.n).max(0))
            };
            if count == 0 {
                return 0;
            }
            slots[to] = Stack {
                id: a.id,
                n: b.n + count,
            };
            slots[from].n -= count;
            if slots[from].n == 0 {
                slots[from] = Stack::default();
            }
            count
        } else if n >= a.n {
            slots.swap(from, to);
            a.n
        } else {
            return 0;
        };
        self.sync_bar();
        moved
    }
    pub fn quick_move(&mut self, i: usize) {
        if self.pack.creative {
            return;
        }
        let id = self.pack.slots[i].id;
        if id == AIR {
            return;
        }
        let range = if i < 8 {
            8..self.pack.slots.len()
        } else {
            0..8
        };
        for target in [id, AIR] {
            for j in range.clone() {
                if self.pack.slots[j].id == target {
                    self.move_stack(i, j, self.pack.slots[i].n);
                    if self.pack.slots[i].n == 0 {
                        return;
                    }
                }
            }
        }
        self.note("No room in destination");
    }
    pub fn toggle_creative(&mut self) {
        self.pack.creative = !self.pack.creative;
        self.vel = 0.;
        self.progress = 0.;
        self.cooldown = 0.;
        if self.pack.creative {
            self.pack.survival_slot = self.slot;
            self.pack.survival_flight = self.flying;
            self.slot = 0;
            self.note("Creative    /    Open pack for blocks and testing");
        } else {
            self.slot = self.pack.survival_slot;
            self.flying = self.pack.survival_flight;
            self.note("Survival    /    Backpack restored");
        }
    }
}
