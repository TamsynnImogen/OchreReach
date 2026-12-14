use super::*;
impl Ui {
    // Use the same projection and shoulder camera as terrain_vs.
    pub(super) fn labels(&mut self, g: &mut Game) {
        let eye = g.pose.camera;
        let dir = g.pose.dir;
        let right = dir.cross(V::Y).normalize();
        let up = right.cross(dir);
        let mut list = Vec::new();
        for a in &g.eco.animals {
            if g.eco.riding == Some(a.id) {
                continue;
            }
            let h = a.size();
            let p = a.point() + V::Y * h * if a.sleeping { 0.32 } else { 0.62 };
            let offset = match a.spec().shape.as_str() {
                "fish" | "wing" | "bug" | "worm" | "lizard" | "frog" | "shell" => 0.4,
                "deer" if !a.female && a.age >= 300. => 1.39,
                "deer" | "horse" | "ram" | "bull" | "goat" => 1.,
                _ => 0.74,
            };
            list.push((
                p,
                h * offset + 0.14,
                a.spec().name.as_str(),
                a.hp(),
                a.max_hp(),
                a.alert > 0. && a.defensive(),
            ));
        }
        let score = |p: V| {
            let delta = p - eye;
            let along = delta.dot(dir);
            delta.length() + 2. * (delta - dir * along).length()
        };
        list.sort_by(|a, b| {
            b.5.cmp(&a.5)
                .then_with(|| score(a.0).total_cmp(&score(b.0)))
        });
        let mut used: Vec<(f32, f32)> = vec![];
        for i in 0..g.residents.len() {
            let p = g.residents[i].pos + V::Y * 1.55;
            let delta = p - eye;
            let depth = delta.dot(dir);
            if !(0.45..14.).contains(&depth) || !g.clear(eye, p) {
                continue;
            }
            let r = &g.residents[i];
            let head = delta + V::Y * 0.48;
            let k = self.h / (1.37 * head.dot(dir).max(0.1));
            let x = self.w * 0.5 + head.dot(right) * k;
            let y = self.h * 0.5 - head.dot(up) * k - 30.;
            if x < 86.
                || x > self.w - 86.
                || y < 75.
                || y > self.h - 165.
                || (x < 328. && y < 210.)
                || used
                    .iter()
                    .any(|&(a, b)| (x - a).abs() < 170. && (y - b).abs() < 40.)
            {
                continue;
            }
            used.push((x, y));
            self.rect(x - 80., y, 160., 29., INK, 226);
            self.text(
                x,
                y + 19.,
                format!("{}   /   {}", r.name(), r.job()),
                14.,
                AMBER,
                1,
                0.5,
            );
        }
        for (p, offset, name, hp, max, hostile) in list {
            let delta = p - eye;
            let depth = delta.dot(dir);
            if depth < 0.35 || p.distance(g.pos) > if hostile { 22. } else { 12. } {
                continue;
            }
            let head = delta + V::Y * offset;
            let k = self.h / (1.37 * head.dot(dir).max(0.1));
            let x = self.w * 0.5 + head.dot(right) * k;
            let mut y = self.h * 0.5 - head.dot(up) * k - 42.;
            if x < 85.
                || x > self.w - 85.
                || self.h * 0.5 - delta.dot(up) * self.h / (1.37 * depth) < 0.
                || y > self.h - 177.
            {
                continue;
            }
            y = y.max(if (x - self.w * 0.5).abs() < 185. {
                68.
            } else {
                18.
            });
            if (x < 338. && y < 180.) || (x > self.w - 350. && y < 133.) {
                continue;
            }
            if (x - self.w * 0.5).abs() < 215. {
                let dy = y - self.h * 0.5;
                if (-64.0..28.0).contains(&dy) {
                    y = self.h * 0.5 - 64.;
                } else if (28.0..93.0).contains(&dy) && g.progress == 0. {
                    y = self.h * 0.5 - 64.;
                }
                if g.progress > 0. && (93.0..205.0).contains(&dy) {
                    continue;
                }
            }
            if used
                .iter()
                .any(|&(px, py)| (x - px).abs() < 171. && (y - py).abs() < 46.)
                || !g.clear(eye, p)
            {
                continue;
            }
            used.push((x, y));
            let color = if hostile || hp * 3 < max {
                0xff9476
            } else {
                GREEN
            };
            self.rect(x - 81., y, 162., 39., INK, 222);
            self.text(x - 72., y + 18., name, 13., CREAM, 1, 0.);
            self.text(x + 72., y + 18., format!("{hp}/{max}"), 13., color, 1, 1.);
            self.rect(x - 72., y + 26., 144., 5., 0x503b36, 255);
            self.rect(
                x - 72.,
                y + 26.,
                144. * hp as f32 / max as f32,
                5.,
                color,
                255,
            );
            if used.len() >= 5 {
                break;
            }
        }
    }
}
