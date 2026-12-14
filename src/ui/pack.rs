use super::*;
use crate::inventory::{PAGE, Stack, TABS, category};
impl Ui {
    pub fn reset_pack(&mut self, g: &Game) {
        self.focus = PAGE + g.slot;
        self.page = 0;
        self.carry = None;
        self.craft = false;
    }
    pub fn cycle_pack(&mut self, g: &Game, delta: i32) {
        let pages = g.pack.pages();
        let n = pages
            + if !g.pack.creative && self.carry.is_none() {
                3
            } else {
                0
            };
        let pos = if self.craft {
            pages + self.page
        } else {
            self.page
        };
        let next = (pos as i32 + delta).rem_euclid(n as i32) as usize;
        self.craft = next >= pages;
        if self.craft {
            self.page = next - pages;
            self.carry = None;
            self.focus = 0;
        } else {
            self.page = next;
            self.focus = 0;
        }
    }
    fn index(&self, i: usize) -> usize {
        if i < PAGE {
            8 + self.page * PAGE + i
        } else {
            i - PAGE
        }
    }
    fn stack(&self, g: &Game, i: usize) -> Stack {
        if g.pack.creative {
            let id = if i >= PAGE {
                g.hotbar()[i - PAGE]
            } else {
                category(self.page).get(i).copied().unwrap_or(AIR)
            };
            Stack { id, n: 1 }
        } else {
            g.pack.slots[self.index(i)]
        }
    }
    fn item_rect(&self, i: usize) -> [f32; 4] {
        let (l, t) = (self.w * 0.5 - 368., self.h * 0.5 - 321.);
        if self.craft {
            [
                l + 32. + 340. * (i % 2) as f32,
                t + 145. + 78. * (i / 2) as f32,
                332.,
                70.,
            ]
        } else {
            [
                l + 34. + 84. * (i % 8) as f32,
                t + 137. + 71. * (i / 8) as f32 + if i >= PAGE { 31. } else { 0. },
                79.,
                66.,
            ]
        }
    }
    pub fn count(&self) -> usize {
        if self.craft {
            if self.page == 0 {
                data().recipes.len()
            } else {
                8
            }
        } else {
            PAGE + 8
        }
    }
    pub fn pack_nav(&mut self, g: &Game, dx: i32, dy: i32) {
        let cols = if self.craft { 2 } else { 8 };
        let mut next = self.focus;
        for _ in 0..self.count() {
            next = (next as i32 + dx + dy * cols).rem_euclid(self.count() as i32) as usize;
            if !g.pack.creative || next >= PAGE || next < category(self.page).len() {
                self.focus = next;
                break;
            }
        }
    }
    pub fn pack_action(&mut self, g: &mut Game, i: usize, split: bool, quick: bool) {
        if self.craft {
            self.focus = i;
            if self.page == 0 {
                g.craft(i);
            } else {
                g.make_gear(IRON_PICK + (self.page - 1) * 8 + i);
            }
            return;
        }
        self.focus = i;
        let s = self.stack(g, i);
        let index = self.index(i);
        if g.pack.creative {
            if i >= PAGE {
                g.slot = index;
            } else if armour(s.id) {
                g.dress(s.id);
            } else if s.id != AIR {
                g.select(s.id);
            }
            return;
        }
        if quick {
            self.carry = None;
            g.quick_move(index);
            return;
        }
        if let Some((source, n)) = self.carry {
            if source == index {
                self.carry = None;
                return;
            }
            let moved = g.move_stack(source, index, if split { 1 } else { n });
            if moved == 0 {
                g.note("Choose an empty or matching slot");
                return;
            }
            self.carry = if n > moved {
                Some((source, n - moved))
            } else {
                None
            };
        } else if s.id != AIR {
            self.carry = Some((index, if split { (s.n + 1) / 2 } else { s.n }));
        }
        if i >= PAGE {
            g.slot = index;
        }
    }
    pub fn pack_click(&mut self, g: &mut Game, split: bool, quick: bool) {
        let (l, t) = (self.w * 0.5 - 368., self.h * 0.5 - 321.);
        if g.pack.creative {
            for i in 0..8 {
                if self.hover(l + 32. + 84. * i as f32, t + 73., 81., 55.) {
                    self.page = i;
                    self.focus = 0;
                    return;
                }
            }
            if self.page >= 7 {
                for i in 0..3 {
                    if self.hover(l + 34. + 224. * i as f32, t + 355., 218., 44.) {
                        self.page = 7 + i;
                        self.focus = 0;
                        return;
                    }
                }
            }
        } else {
            for i in 0..4 {
                if self.hover(l + 32. + 122. * i as f32, t + 78., 116., 42.) {
                    self.reset_pack(g);
                    if i > 0 {
                        self.craft = true;
                        self.page = i - 1;
                        self.focus = 0;
                    }
                    return;
                }
            }
        }
        if !g.pack.creative {
            if self.hover(l + 527., t + 78., 45., 42.) {
                self.cycle_pack(g, -1);
                return;
            }
            if self.hover(l + 660., t + 78., 45., 42.) {
                self.cycle_pack(g, 1);
                return;
            }
        }
        for i in 0..self.count() {
            let [x, y, w, h] = self.item_rect(i);
            if self.hover(x, y, w, h) {
                self.pack_action(g, i, split, quick);
                return;
            }
        }
        self.carry = None;
    }
    pub fn pack_number(&mut self, g: &mut Game) {
        if self.craft || g.pack.creative {
            return;
        }
        if self.carry.is_some() {
            self.pack_action(g, PAGE + g.slot, false, false);
            return;
        }
        for i in 0..self.count() {
            let [x, y, w, h] = self.item_rect(i);
            if self.hover(x, y, w, h) {
                let index = self.index(i);
                let stack = g.pack.slots[index];
                if stack.n > 0 {
                    g.move_stack(index, g.slot, stack.n);
                }
                return;
            }
        }
    }
    pub fn pack_release(&mut self, g: &mut Game) {
        if !self.craft
            && let Some((from, _)) = self.carry
        {
            for i in 0..self.count() {
                let [x, y, w, h] = self.item_rect(i);
                if self.index(i) != from && self.hover(x, y, w, h) {
                    self.pack_action(g, i, false, false);
                    break;
                }
            }
        }
    }
    fn pack_cell(&mut self, g: &Game, i: usize, hot: bool) {
        let [x, y, w, h] = self.item_rect(i);
        let mut s = self.stack(g, i);
        let source = self.carry.is_some_and(|(from, _)| from == self.index(i));
        let selected = i == PAGE + g.slot;
        let edge = if source {
            GREEN
        } else if hot {
            CREAM
        } else if selected {
            AMBER
        } else {
            0x36504b
        };
        self.rect(x, y, w, h, edge, 255);
        let inset = if source || hot || selected { 2.5 } else { 1. };
        self.rect(
            x + inset,
            y + inset,
            w - 2. * inset,
            h - 2. * inset,
            if hot {
                0x425752
            } else if source {
                0x25544c
            } else if selected {
                0x4d4936
            } else if i >= PAGE {
                0x203d39
            } else {
                0x1e3332
            },
            255,
        );
        if i >= PAGE {
            self.text(
                x + 7.,
                y + 16.,
                (i - PAGE + 1).to_string(),
                12.,
                if selected { AMBER } else { DULL },
                1,
                0.,
            );
        }
        if source {
            s.n -= self.carry.unwrap().1;
        }
        if s.id == AIR || s.n == 0 {
            return;
        }
        let b = s.id;
        let cx = x + w * 0.5;
        if egg(b) && i < PAGE {
            let name = &crate::ecology::book().animals[b - EGG].name;
            self.icon(cx, y + 23., 17., b);
            if name.len() > 11
                && let Some((first, last)) = name.split_once(' ')
            {
                self.text(cx, y + 50., first, 12., CREAM, 1, 0.5);
                self.text(cx, y + 62., last, 12., CREAM, 1, 0.5);
            } else {
                self.text(
                    cx,
                    y + 56.,
                    name,
                    if name.len() >= 10 { 11. } else { 13. },
                    CREAM,
                    1,
                    0.5,
                );
            }
            return;
        }
        self.tinted_icon(
            cx,
            y + 31.,
            if b < WOODPICK || b >= FIELD { 18. } else { 20. },
            b,
            g.item_color(b),
        );
        if g.pack.creative {
            if armour(b) && g.worn().contains(&b) {
                self.text(cx, y + 60., "Worn", 12., GREEN, 1, 0.5);
            }
            return;
        }
        if mat(b).uses > 0 {
            self.rect(x + 9., y + 55., 61., 4., INK, 255);
            self.rect(
                x + 9.,
                y + 55.,
                61. * g.remaining(b) as f32 / g.shop.max_uses(b) as f32,
                4.,
                GREEN,
                255,
            )
        } else {
            let n = s.n.to_string();
            self.text(x + w - 6., y + 60., &n, 16., INK, 1, 1.);
            self.text(x + w - 7., y + 59., n, 16., CREAM, 1, 1.);
        }
    }
    pub(super) fn pack(&mut self, g: &Game, l: f32, t: f32) {
        let creative = g.pack.creative;
        if creative {
            for (i, label) in TABS.iter().enumerate() {
                let x = l + 32. + 84. * i as f32;
                let on = i == self.page.min(7);
                let hot = self.hover(x, t + 73., 81., 55.);
                self.rect(
                    x,
                    t + 73.,
                    81.,
                    55.,
                    if on {
                        0x446554
                    } else if hot {
                        0x36504b
                    } else {
                        0x213837
                    },
                    255,
                );
                if on {
                    self.rect(x, t + 125., 81., 3., AMBER, 255);
                }
                self.icon(
                    x + 40.,
                    t + 90.,
                    12.,
                    [
                        BRICKS,
                        SOIL,
                        LOG,
                        BLOOM,
                        ORE,
                        BRONZE_SWORD,
                        ARMOUR_START + 4,
                        EGG + 38,
                    ][i],
                );
                self.text(
                    x + 40.,
                    t + 119.,
                    *label,
                    14.,
                    if on { AMBER } else { CREAM },
                    1,
                    0.5,
                );
            }
        } else {
            for (i, label) in ["Backpack", "Craft", "Gear", "Armour"].iter().enumerate() {
                self.button(
                    l + 32. + 122. * i as f32,
                    t + 78.,
                    116.,
                    42.,
                    label,
                    if self.craft {
                        i == self.page + 1
                    } else {
                        i == 0
                    },
                );
            }
            self.button(l + 527., t + 78., 45., 42., "<", false);
            self.button(l + 660., t + 78., 45., 42., ">", false);
            self.text(
                l + 616.,
                t + 104.,
                if self.craft {
                    format!("{} / 3", self.page + 1)
                } else {
                    format!("{} / {}", self.page + 1, g.pack.pages())
                },
                15.,
                CREAM,
                1,
                0.5,
            );
        }
        let focus = (0..self.count())
            .find(|&i| {
                let [x, y, w, h] = self.item_rect(i);
                !self.pad && self.hover(x, y, w, h)
            })
            .unwrap_or(self.focus.min(self.count() - 1));
        if self.craft && self.page > 0 {
            let offset = 8 * (self.page - 1);
            for i in 0..8 {
                let id = IRON_PICK + offset + i;
                let p = &crate::equipment::PLANS[offset + i];
                let [x, y, w, h] = self.item_rect(i);
                let worn = g.kit.worn.contains(&id);
                let owned = if armour(id) {
                    g.kit.made[i]
                } else {
                    g.quantity(id) > 0
                };
                self.rect(
                    x,
                    y,
                    w,
                    h,
                    if i == focus {
                        0x456155
                    } else if worn {
                        0x23574e
                    } else {
                        0x233a37
                    },
                    255,
                );
                if i == focus || worn {
                    self.rect(x, y, 3., h, if i == focus { AMBER } else { GREEN }, 255);
                }
                self.icon(x + 32., y + 34., 21., id);
                self.text(x + 66., y + 27., g.item_name(id), 16., CREAM, 1, 0.);
                let desc = if worn {
                    "Worn   /   Remove".into()
                } else if owned {
                    "Owned   /   Equip".into()
                } else {
                    p.price()
                };
                self.text(
                    x + 66.,
                    y + 50.,
                    desc,
                    14.,
                    if owned || g.affordable(p) {
                        GREEN
                    } else {
                        AMBER
                    },
                    0,
                    0.,
                );
            }
            let p = &crate::equipment::PLANS[offset + focus];
            let [boards, bronze, iron, shards, fabric] = g.supplies();
            self.text(l+32.,t+487.,format!("Boards  {boards}      Bronze  {bronze}      Iron  {iron}      Shards  {shards}      Fabric  {fabric}"),15.,DULL,1,0.);
            self.text(
                l + 32.,
                t + 521.,
                if self.page == 1 {
                    format!(
                        "{}     /     {} uses",
                        p.benefit,
                        mat(IRON_PICK + focus).uses
                    )
                } else {
                    format!("{}     /     Total protection  {}%", p.benefit, g.defence())
                },
                18.,
                GREEN,
                1,
                0.,
            );
            self.text(
                l + 32.,
                t + 550.,
                if self.page == 1 {
                    "Process hematite, magnetite and quartz at the foundry. Cast bronze ingots."
                } else {
                    "Fabric uses cloth, wool or linen. Equipped pieces cover wardrobe styles."
                },
                15.,
                CREAM,
                0,
                0.,
            );
            self.text(
                l + 32.,
                t + 580.,
                if self.pad {
                    "A   Make or equip       X   Next page"
                } else {
                    "Click or Enter   Make or equip       Select worn armour to remove it"
                },
                15.,
                AMBER,
                1,
                0.,
            );
        } else if self.craft {
            for (i, r) in data().recipes.iter().enumerate() {
                let [x, y, w, h] = self.item_rect(i);
                self.rect(
                    x,
                    y,
                    w,
                    h,
                    if focus == i { 0x456155 } else { 0x233a37 },
                    255,
                );
                self.icon(x + 36., y + 34., 21., r.item);
                let mut label = mat(r.item).name.clone();
                if r.amount > 1 {
                    label += &format!("  x{}", r.amount);
                }
                self.text(x + 73., y + 28., label, 16., CREAM, 1, 0.);
                self.text(x + 73., y + 51., &r.cost, 14., AMBER, 0, 0.);
            }
            self.text(
                l + 32.,
                t + 579.,
                "Choose a recipe to craft and equip its output.",
                16.,
                GREEN,
                0,
                0.,
            );
        } else {
            self.text(l + 35., t + 441., "HOTBAR", 13., AMBER, 1, 0.);
            self.rect(l + 106., t + 436., 596., 1., 0x45615b, 255);
            for i in 0..self.count() {
                self.pack_cell(g, i, i == focus);
            }
            if creative && self.page >= 7 {
                self.rect(l + 32., t + 347., 675., 68., INK, 255);
                for (i, label) in ["Wildlife", "Water & small life", "Farm & companions"]
                    .iter()
                    .enumerate()
                {
                    self.button(
                        l + 34. + 224. * i as f32,
                        t + 355.,
                        218.,
                        44.,
                        label,
                        self.page == 7 + i,
                    );
                }
            }
            let b = self.stack(g, focus).id;
            let label = if b == AIR {
                "Empty slot".into()
            } else if !creative && mat(b).uses > 0 {
                format!(
                    "{}    /    {} of {} uses",
                    g.item_name(b),
                    g.remaining(b),
                    g.shop.max_uses(b)
                )
            } else {
                g.item_name(b).to_owned()
            };
            self.text(l + 34., t + 552., label, 19., CREAM, 1, 0.);
            let status = if let Some((from, n)) = self.carry {
                format!("Moving {} x {}", n, g.item_name(g.pack.slots[from].id))
            } else if creative && armour(b) {
                format!(
                    "{}    /    {}%",
                    if g.worn().contains(&b) {
                        "Worn"
                    } else {
                        "Equip"
                    },
                    g.defence()
                )
            } else if creative && egg(b) {
                format!(
                    "{}    /    Slot {}",
                    crate::ecology::book().animals[b - EGG].zone,
                    g.slot + 1
                )
            } else if creative {
                format!("Unlimited    /    Slot {}", g.slot + 1)
            } else {
                format!(
                    "{} / {} slots",
                    g.pack.slots.iter().filter(|s| s.n > 0).count(),
                    g.pack.slots.len()
                )
            };
            self.text(l + 701., t + 552., status, 15., GREEN, 1, 1.);
            let hint = if creative && self.page == 6 {
                "Select armour to equip or remove it. Survival equipment stays separate."
            } else if creative && self.page >= 7 {
                if self.pad {
                    "A   Assign egg     LT   Spawn on ground or riverbed     RB   Next group"
                } else {
                    "Click   Assign egg       Right click in world   Spawn on ground or riverbed"
                }
            } else {
                match (creative, self.pad) {
                    (true, true) => {
                        "D-pad   Navigate      A   Select hotbar slot or assign item      X   Next page"
                    }
                    (true, false) => {
                        "1-8   Choose hotbar slot       Click   Assign item       Tab   Next page"
                    }
                    (false, true) => {
                        "A   Pick up / place      RB   Half / place one      LB   Quick move      X   Page / craft"
                    }
                    _ => {
                        "Click   Pick up / place       Right click   Half / place one       Shift + click   Quick move"
                    }
                }
            };
            self.text(l + 34., t + 582., hint, 15., DULL, 0, 0.);
        }
        let help = match (creative, self.pad) {
            (true, true) => {
                "RS   Field guide for spawning and growing      LB / RB   Page      B   Close"
            }
            (true, false) => {
                "B   Field guide for spawning and growing      F   Flight in play      E   Close"
            }
            (_, true) => {
                "Y   Style      Back   Workshop      LS   View      RS   Field guide      B   Close"
            }
            _ => {
                "Tab   Page / craft      C   Style      K   Workshop      B   Field guide      E   Close"
            }
        };
        self.text(l + 34., t + 612., help, 14., DULL, 0, 0.);
        if !self.pad
            && let Some((from, n)) = self.carry
        {
            let id = g.pack.slots[from].id;
            self.rect(self.mx + 10., self.my + 8., 57., 43., INK, 220);
            self.tinted_icon(self.mx + 29., self.my + 29., 13., id, g.item_color(id));
            self.text(
                self.mx + 61.,
                self.my + 43.,
                n.to_string(),
                14.,
                CREAM,
                1,
                1.,
            );
        }
    }
}
