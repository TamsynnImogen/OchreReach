use super::*;
use crate::workshop::Outcome;
pub const TABS: [&str; 9] = [
    "Beds", "Crops", "Harvest", "Flowers", "Geology", "Animals", "Goods", "Biomes", "Places",
];
pub const BED_ACTIONS: [&str; 7] = [
    "Use water pail",
    "Till surface",
    "Water bed",
    "Compost & mulch",
    "Add lime",
    "Fit cold frame",
    "Remove liner",
];
pub const CARE: [&str; 4] = ["Feed", "Give water", "Follow / ride", "Breed"];
impl Game {
    pub(crate) fn place_sample(&mut self, b: usize) -> Outcome {
        let h = self.aim();
        if !solid(h.id) {
            return Err("Aim at a clear surface");
        }
        let p = h.pos + h.normal;
        if !matches!(self.world.at(p), AIR | TUFT..=SUNFLOWER) {
            return Err("Clear the destination first");
        }
        if wild(b) && (h.normal != I::Y || !earth(h.id)) {
            return Err("Aim at the top of bare soil");
        }
        if !wild(b)
            && (p.as_vec3() + V::splat(0.5) - self.pos)
                .abs()
                .cmplt(v3(0.81, 1.5, 0.81))
                .all()
        {
            return Err("Step back to place a block");
        }
        if !self.pack.creative && self.quantity(b) < 1 {
            return Err("Collect this material first");
        }
        if !self.pack.creative {
            self.take(b, 1);
        }
        self.world.set(p, b);
        Ok("Placed on target")
    }
    fn process(&mut self, b: usize) -> Outcome {
        let d = book();
        if self.eco.stock[b - SOIL] < 1 {
            return Err("Collect this material first");
        }
        let result = if wild(b) {
            &d.flowers[b - BLOOM].product
        } else if b < ORE {
            &d.clays[b - CLAY].product
        } else {
            &d.ores[b - ORE].product
        };
        if !wild(b) && result != "Fuel" {
            if !self.shop.near(self.pos, 1) {
                return Err("Stand near your foundry");
            }
            if b < ORE || !matches!(result.as_str(), "Copper" | "Tin") {
                if self.shop.charge() < 1 {
                    return Err("Load fuel in the foundry first");
                }
                self.shop.heat[self.shop.module as usize] -= 1;
            }
        }
        self.take(b, 1);
        if b == ORE + 16 {
            self.give(SHARD, 1);
        }
        match result.as_str() {
            "Copper" => self.shop.ore[0] += 2,
            "Tin" => self.shop.ore[1] += 2,
            "Fuel" => self.eco.add("Fuel", if b == ORE + 21 { 3 } else { 2 }),
            _ => self.eco.add(result, 1),
        }
        Ok(match result.as_str() {
            "Glass" if b == ORE + 16 => "Quartz yielded glass and a crafting shard",
            "Copper" | "Tin" => "Two charges added to the foundry",
            "Fuel" => "Fuel stored. Choose Load fuel at the foundry.",
            _ => "Processed and stored in Goods",
        })
    }
    fn trade_seed(&mut self, i: usize) -> Outcome {
        if self.bag[RADISH] > 0 {
            self.take(RADISH, 1)
        } else if let Some(n) = self.eco.food.iter_mut().find(|n| **n > 0) {
            *n -= 1
        } else {
            return Err("Need one radish or one harvest item");
        }
        self.eco.seeds[i] += 2;
        Ok("Traded produce for two seeds")
    }
    fn prepare_food(&mut self, i: usize, alt: bool) -> Outcome {
        let c = &book().crops[i];
        if self.eco.food[i] == 0 {
            return Err("Harvest this crop first");
        }
        if alt {
            self.eco.food[i] -= 1;
            self.eco.add("Compost", 1);
            return Ok("Saved compost for a field");
        }
        if c.group == "Fibre" {
            self.eco.food[i] -= 1;
            self.eco.add("Cloth", 1);
            return Ok("Spun into cloth");
        }
        if !self.shop.near(self.pos, 0) {
            return Err("Prepare food beside the cookpot");
        }
        if self.bag[PLANKS] < 1 {
            return Err("Need one board as fuel");
        }
        self.take(PLANKS, 1);
        self.eco.food[i] -= 1;
        let meal = match c.group.as_str() {
            "Grain" | "Paddy" => "Porridge",
            "Fruit" | "Orchard" | "Bush" | "Vine" => "Preserves",
            "Herb" => "Tea",
            _ => "Vegetable soup",
        };
        if self.eco.count("Seasoning") > 0 {
            self.eco.add("Seasoning", -1);
            self.eco.add(meal, 3);
            return Ok("Seasoned batch   /   Three servings");
        }
        self.eco.add(meal, 2);
        Ok("Two servings ready in Goods")
    }
    fn use_good(&mut self, i: usize, alt: bool) -> Outcome {
        let key = self
            .eco
            .products
            .keys()
            .nth(i)
            .cloned()
            .ok_or("No goods stored")?;
        if self.eco.count(&key) < 1 {
            return Err("No stock left");
        }
        if alt {
            self.eco.add(&key, -1);
            self.give(PLANKS, 2);
            return Ok("Traded for two boards");
        }
        match key.as_str() {
            "Eggs" | "Milk" | "Fruit" | "Honey" | "Tea" | "Porridge" | "Preserves"
            | "Vegetable soup" => {
                self.hunger = (self.hunger + 6.).min(20.);
                self.saturation = (self.saturation + 5.).min(self.hunger);
                if key == "Tea" {
                    self.shop.energy = 45.
                }
            }
            "Iron" | "Refractory bricks" | "Red tiles" => self.give(BRICKS, 4),
            "Wool" | "Cloth" | "Linen" | "Thatch" => self.eco.add("Compost", 2),
            _ => return Err("Use in Beds or Foundry, or trade for boards"),
        }
        self.eco.add(&key, -1);
        Ok("Used one item")
    }
    pub fn field_action(&mut self, tab: usize, i: usize, alt: bool) {
        let result = match tab {
            0 if i < 12 => self.soil_action(i),
            0 => self.place_sample(SOIL + i - 12),
            1 if alt && self.pack.creative => {
                let (p, _) = self.targeted_soil();
                let q = p + I::Y;
                if let Some(t) = self.plots.get_mut(&q) {
                    t.age = t.duration();
                    self.world.set(q, t.stage());
                    Ok("Target crop ripened")
                } else {
                    Err("Aim at a planted bed")
                }
            }
            1 if alt => self.trade_seed(i),
            1 => {
                self.eco.selected = i;
                let (p, b) = self.targeted_soil();
                if matches!(b, FIELD | PADDY | BASIN) && !self.plots.contains_key(&(p + I::Y)) {
                    self.sow(p, i);
                    return;
                }
                Ok("Selected. Use a hoe on an empty tilled bed to sow.")
            }
            2 => self.prepare_food(i, alt),
            3 | 4 => {
                let b = if tab == 3 { BLOOM + i } else { CLAY + i };
                if alt {
                    self.place_sample(b)
                } else {
                    self.process(b)
                }
            }
            5 if alt && i >= 4 && self.pack.creative => self.place_creature(i - 4),
            5 if i < 4 => self.tend(i),
            5 => {
                let k = i - 4;
                let Some((j, _)) = self
                    .eco
                    .animals
                    .iter()
                    .enumerate()
                    .filter(|(_, a)| a.kind == k)
                    .min_by(|(_, a), (_, b)| {
                        a.point()
                            .distance(self.pos)
                            .total_cmp(&b.point().distance(self.pos))
                    })
                else {
                    self.note("No sightings nearby");
                    return;
                };
                let p = cell(self.eco.animals[j].point());
                self.note(format!("Sighting   /   X {}   Y {}   Z {}", p.x, p.y, p.z));
                return;
            }
            7 => {
                self.survey_action(i, alt);
                return;
            }
            8 => {
                self.place_action(i, alt);
                return;
            }
            _ => self.use_good(i, alt),
        };
        if result.is_ok() {
            self.sounds.push(2)
        }
        self.note(result.unwrap_or_else(|e| e));
    }
}
