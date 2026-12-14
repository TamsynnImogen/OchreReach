use crate::{content::*, ids::*, world::*};
use std::collections::{HashSet, VecDeque};

const SIDES: [I; 4] = [I::X, I::NEG_X, I::Z, I::NEG_Z];

#[derive(Default)]
pub struct Flow {
    queue: VecDeque<I>,
    pending: HashSet<I>,
    elapsed: f32,
    parked: Grid<Vec<I>>,
}
impl Flow {
    pub fn resume(&mut self, key: I) {
        if let Some(list) = self.parked.remove(&key) {
            self.queue.extend(list)
        }
    }
    pub fn wake(&mut self, p: I) {
        // A changed support also affects outlets alongside the cell above it.
        for q in [p, p + I::Y, p - I::Y]
            .into_iter()
            .chain(SIDES.map(|d| p + d))
            .chain(SIDES.map(|d| p + d + I::Y))
        {
            if self.pending.insert(q) {
                self.queue.push_back(q)
            }
        }
    }
}
impl World {
    pub fn submerged(&mut self, v: V) -> bool {
        let p = cell(v);
        let b = self.at(p);
        water(b) && (v.y - (p.y as f32) < height(b) || water(self.at(p + I::Y)))
    }
    pub fn irrigated(&mut self, soil: I) -> bool {
        (-4..=4).any(|x| (-4..=4).any(|z| (-1..=1).any(|y| water(self.at(soil + i3(x, y, z))))))
    }
    fn incoming(&mut self, p: I) -> usize {
        // The liner holds water within the bed. Keep its planting space clear.
        if basin(self.at(p - I::Y)) {
            return AIR;
        }
        if water(self.at(p + I::Y)) {
            return FALL;
        }
        let mut next = FALL;
        for d in SIDES {
            let q = p + d;
            let n = self.at(q);
            if n == WATER {
                return FLOW;
            }
            if (FLOW..=FALL).contains(&n) {
                let below = self.at(q - I::Y);
                if solid(below) || crop(below) || matches!(below, STAKES | LAVA) {
                    next = next.min(if n == FALL { FLOW } else { n + 1 });
                }
            }
        }
        if next == FALL { AIR } else { next }
    }
    pub fn flow(&mut self, dt: f32) {
        self.fluid.elapsed += dt;
        if self.fluid.elapsed < 0.13 {
            return;
        }
        self.fluid.elapsed -= 0.13;
        // Evaluate a bounded wave against the same snapshot, then publish changes.
        let mut changes = Vec::new();
        for _ in 0..self.fluid.queue.len().min(512) {
            let p = self.fluid.queue.pop_front().unwrap();

            let Some(chunk) = self.loaded.get(&cube(p)) else {
                self.fluid.parked.entry(cube(p)).or_default().push(p);
                continue;
            };
            self.fluid.pending.remove(&p);
            let b = chunk[idx(p)] as usize;
            if b != AIR && !plant(b) && !(FLOW..=FALL).contains(&b) {
                continue;
            }
            let incoming = self.incoming(p);
            if b != incoming && !(plant(b) && incoming == AIR) {
                changes.push((p, incoming))
            }
        }
        for (p, b) in changes {
            self.set(p, b)
        }
    }
}
