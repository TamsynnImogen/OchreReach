use super::*;
impl Game {
    // Only deliberate combat selections can hit wildlife, never a building or harvest action.
    pub fn target(&mut self) -> Option<usize> {
        if !matches!(
            self.held(),
            AXE | BRONZE_AXE | BRONZE_SWORD | IRON_SPEAR | SHARD_MACE
        ) {
            return None;
        }
        let mut near = if self.held() == IRON_SPEAR { 4.7 } else { 3.3 };
        let mut found = None;
        let eye = self.eye();
        let ray = self.view();
        for i in 0..self.eco.animals.len() {
            let a = &self.eco.animals[i];
            if a.trust > 0 || a.age < 300. || Some(a.id) == self.eco.riding {
                continue;
            }
            let h = a.size();
            let p = a.point() + V::Y * h * 0.58;
            let t = (p - eye).dot(ray);
            if t > 0.
                && t < near
                && (eye + t * ray - p).length() < (h * 0.59).max(0.14)
                && self.clear(eye, p)
            {
                found = Some(i);
                near = t;
            }
        }
        found
    }
    // Use the same visible surface for tool use, the prompt and the shoulder camera.
    // Sheep face local +Z. Their head and rump extend past the combat target.
    pub(crate) fn sheep_target(&mut self) -> Option<(usize, f32)> {
        if self.held() != SHEARS {
            return None;
        }
        let (eye, ray) = (self.eye(), self.view());
        let mut near = 3.3;
        let mut found = None;
        for i in 0..self.eco.animals.len() {
            let a = &self.eco.animals[i];
            if !matches!(a.spec().shape.as_str(), "sheep" | "ram") || Some(a.id) == self.eco.riding
            {
                continue;
            }
            let h = a.size();
            let forward = v3(a.angle.sin(), 0., a.angle.cos());
            let center = a.point() + V::Y * h * if a.sleeping { 0.35 } else { 0.64 };
            for (along, up, radius) in [(-0.24, 0., 0.48), (0.23, 0., 0.48), (0.74, 0.13, 0.41)] {
                let offset = center + (forward * along + V::Y * up) * h - eye;
                let t = offset.dot(ray);
                let chord = (radius * h).powi(2) - (offset - ray * t).length_squared();
                if chord < 0. || t <= 0. {
                    continue;
                }
                let dist = (t - chord.sqrt()).max(0.);
                if dist < near && self.clear(eye, eye + ray * dist) {
                    near = dist;
                    found = Some((i, dist));
                }
            }
        }
        found
    }
    pub(super) fn shear(&mut self) -> bool {
        let Some((i, _)) = self.sheep_target() else {
            return false;
        };
        self.progress = 0.;
        self.pose.use_time = 1.;
        let a = &mut self.eco.animals[i];
        if let Some(reason) = a.fleece_wait() {
            self.note(reason);
            return true;
        }
        a.product = 0.;
        a.regrow = 75.;
        if !self.pack.creative {
            self.eco.add("Wool", 2);
            self.note("Sheared sheep   /   +2 wool");
            self.wear(SHEARS);
        } else {
            self.note("Sheared sheep   /   Creative preview")
        }
        self.sounds.push(2);
        true
    }
    pub(super) fn strike_animal(&mut self, i: usize) {
        let b = self.held();
        let (damage, delay) = match b {
            BRONZE_SWORD => (6, 0.37),
            IRON_SPEAR => (5, 0.58),
            SHARD_MACE => (10, 0.85),
            BRONZE_AXE => (7, 0.66),
            _ => (5, 0.63),
        };
        let a = &mut self.eco.animals[i];
        a.health = (a.health - damage as f32 / a.max_hp() as f32).max(0.);
        a.sleeping = false;
        a.flash = 0.18;
        if a.alert == 0. {
            a.response = 0.85
        }
        a.alert = 6.;
        if a.health <= 0. {
            self.eco.animals.remove(i);
        } else if a.defensive() && !self.pack.creative {
            self.note("Wildlife alarmed   /   Face it and hold guard");
        }
        self.cooldown = delay;
        self.spend(0.19);
        self.wear(b);
        self.sounds.push(5);
    }
    pub(super) fn defensive_animals(&mut self, dt: f32) {
        let eye = self.eye();
        for i in 0..self.eco.animals.len() {
            let a = &mut self.eco.animals[i];
            a.flash = (a.flash - dt).max(0.);
            a.alert = (a.alert - dt).max(0.);
            if a.alert <= 0. || !a.defensive() || self.pack.creative {
                continue;
            }
            a.response = (a.response - dt).max(0.);
            let p = a.point() + V::Y * a.size() * 0.69;
            if a.response > 0. || p.distance(eye) > 2.55 {
                continue;
            }
            a.response = 1.8;
            if !self.clear(eye, p) {
                continue;
            }
            if self.guarding && self.view().dot((p - eye).normalize_or_zero()) > 0.25 {
                self.spend(0.22);
                self.sounds.push(2);
            } else {
                self.damage(4. * (1. - self.defence() as f32 * 0.01));
            }
        }
    }
}
