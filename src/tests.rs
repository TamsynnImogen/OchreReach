use crate::{content::*, game::*, ids::*, save, world::*};
#[test]
fn survival() {
    let mut g = Game::default();
    g.pitch = -1.56;
    let h = g.aim();
    assert_eq!(h.id, GRASS);
    g.dig(h, 0.3);
    assert!(g.progress > 0. && g.progress < 1.);
    g.select(SPADE);
    g.dig(h, 0.4);
    assert_eq!(g.world.at(h.pos), AIR);
    g.select(PLANKS);
    let next = g.aim();
    g.interact(next);
    assert_eq!(g.world.at(h.pos), PLANKS);
    g.craft(0);
    assert_eq!(g.bag[PLANKS], 19);
    assert_eq!(seconds(VISHNU, STONEPICK), 0.);
    assert!(seconds(SUPAI, STONEPICK) < seconds(SUPAI, WOODPICK));
    g.give(SUPAI, 7);
    g.craft(3);
    assert_eq!(g.held(), STONEPICK);
    g.give(SHARD, 2);
    g.craft(4);
    assert_eq!(g.held(), SHARDPICK);
    for b in KAIBAB..=VISHNU {
        g.world.set(h.pos, b);
        g.dig(Hit { id: b, ..h }, 3.);
    }
    assert_eq!(g.score(), 10);
    let p = i3(16, 79, -1);
    g.world.set(p, GRASS);
    g.world.set(p - I::X, WATER);
    g.select(HOE);
    g.interact(Hit {
        pos: p,
        id: GRASS,
        ..h
    });
    g.select(RADISHSEED);
    g.interact(Hit {
        pos: p,
        id: FIELD,
        ..h
    });
    g.world.loaded.clear();
    g.grow(30.);
    assert!(g.world.loaded.is_empty());
    assert_eq!(g.world.at(p + I::Y), RIPE);
    g.eco
        .animals
        .push(crate::ecology::Animal::new(1, 8, g.pos + V::Z));
    g.eco.serial = 1;
    let mut restored = save::decode(&save::encode(&g)).unwrap();
    assert_eq!(restored.world.edits, g.world.edits);
    assert_eq!(restored.eco.animals.len(), 1);
    restored.interact(Hit {
        pos: p + I::Y,
        id: RIPE,
        ..h
    });
    assert_eq!(restored.bag[RADISH], 7);
    restored.give(BARLEY, 1);
    restored.craft(8);
    restored.hunger = 10.;
    restored.saturation = 0.;
    restored.interact(Hit::default());
    assert_eq!((restored.hunger, restored.saturation), (19., 10.));
    restored.damage(100.);
    assert_eq!(restored.health, 20.);
    assert_eq!(restored.eco.animals[0].kind, 8);
    assert!(save::decode("OCHRE2\n1 2").is_err());
}
#[test]
fn combat() {
    let mut g = Game::default();
    g.pos = v3(0., 89., 0.);
    g.yaw = 0.;
    g.pitch = 0.;
    g.select(AXE);
    g.eco.animals.push(crate::ecology::Animal::new(
        1,
        4,
        g.eye() - V::Z * 1.7 - V::Y * 0.4,
    ));
    let wall = cell(g.eye() - V::Z * 0.8);
    g.world.set(wall, BRICKS);
    assert!(g.target().is_none());
    g.world.set(wall, AIR);
    g.select(AXE);
    for _ in 0..3 {
        g.primary(0.01);
        g.survive(0.7, 0.)
    }
    assert!(g.eco.animals.is_empty());
    assert_eq!(g.bag[SHARD], 0);
}
#[test]
fn legacy_and_backup() {
    let mut g = Game::default();
    g.bar = [PLANKS, BRICKS, PINE, GRASS, SAND, AIR, AIR, AIR];
    let mut legacy = String::from("OCHRE1\n17.5 10.002 2.5 -0.911 -0.16 2 3 0\n");
    for n in g.bag[..WOODPICK].iter() {
        legacy += &format!("{n} ")
    }
    for n in g.bar {
        legacy += &format!("{n} ")
    }
    legacy += "\n-1 0 0 5 23\nend\n";
    let old = save::decode(&legacy).unwrap();
    assert_eq!(&old.bar[..5], &g.bar[..5]);
    assert_eq!(old.bag[WOODPICK], 1);
    assert_eq!(old.samples, 2);
    assert_eq!(old.world.edits[&I::NEG_X][&5], PLANKS as u8);
    let dir = std::env::temp_dir().join(format!(
        "ochre-rust-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("world.ochre");
    std::fs::write(&path, &legacy).unwrap();
    save::write(&path, &old).unwrap();
    save::write(&path, &g).unwrap();
    let backup = dir.join("world.ochre.pre-rust.bak");
    assert_eq!(std::fs::read_to_string(&backup).unwrap(), legacy);
    std::fs::remove_file(backup).unwrap();
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
#[test]
fn health_and_guard() {
    let mut g = Game::default();
    g.health = 14.;
    g.hunger = 12.;
    g.saturation = 3.;
    g.survive(2., 1.);
    assert_eq!((g.hunger, g.saturation), (12., 1.));
    g.survive(3., 1.);
    assert_eq!((g.hunger, g.saturation), (10., 0.));
    g.hunger = 0.;
    g.survive(5., 0.);
    assert_eq!(g.health, 13.);
    g.hunger = 19.;
    g.survive(4., 0.);
    assert_eq!(g.health, 14.);
    g.pos = v3(0., 90., 0.);
    g.yaw = 0.;
    g.pitch = 0.;
    g.flying = false;
    let mut a = crate::ecology::Animal::new(1, 8, g.pos - V::Z * 1.7);
    a.alert = 6.;
    a.response = 0.45;
    g.eco.animals.push(a);
    for x in -3..=3 {
        for z in -5..=2 {
            g.world.set(i3(x, 89, z), BRICKS);
        }
    }
    for i in 0..110 {
        g.pos.y = 90.;
        g.vel = 0.;
        g.tick(
            Input {
                guard: true,
                ..Default::default()
            },
            1. / 120.,
        );
        assert_eq!(g.health, 14., "guard at frame {i}");
    }
    for _ in 0..430 {
        g.pos.y = 90.;
        g.vel = 0.;
        g.tick(Input::default(), 1. / 120.);
    }
    assert!(g.health < 14.);
}
#[test]
fn shaft_and_seams() {
    for n in -1025..=1025 {
        let p = i3(n, -n, n * 5);
        let i = idx(p) as i32;
        assert_eq!(cube(p) * 16 + i3(i % 16, i / 256, (i / 16) % 16), p);
    }
    let mut g = Game::default();
    g.world.set(I::splat(-16), BRICKS);
    assert_eq!(g.world.dirty.len(), 8);
    g.pitch = -1.56;
    g.give(SHARDPICK, 1);
    g.select(SHARDPICK);
    for _ in 0..9500 {
        let h = g.aim();
        g.dig(h, 1. / 120.);
        g.tick(Input::default(), 1. / 120.);
        assert!(!g.blocked(g.pos));
    }
    assert!(g.pos.y < -32. && g.score() >= 5);
    g.home();
    assert!(!g.blocked(g.pos) && g.blocked(g.pos - V::Y * 0.02));
}

#[test]
fn water_simulation() {
    let mut g = Game::default();
    let p = i3(15, 80, -1);
    for dx in -1..=11 {
        let q = p + I::X * dx;
        for dz in -1..=1 {
            let r = q + I::Z * dz;
            g.world.at(r);
            g.world.at(r - I::Y);
            g.world.set(r - I::Y, BRICKS);
            if dz != 0 || dx < 0 || dx == 11 {
                g.world.set(r, BRICKS)
            }
        }
    }
    g.world.set(p, WATER);
    for _ in 0..25 {
        g.world.flow(0.13)
    }
    assert_eq!(g.world.at(p + I::X), FLOW);
    assert_eq!(g.world.at(p + I::X * 7), FALL - 1);
    assert_eq!(g.world.at(p + I::X * 8), AIR);
    let dam = p + I::X * 2;
    g.world.set(dam, BRICKS);
    for _ in 0..24 {
        g.world.flow(0.13)
    }
    assert_eq!(g.world.at(dam + I::X), AIR);
    g.world.set(dam, AIR);
    let drop = p + I::X * 4;
    for d in 1..=3 {
        g.world.set(drop - I::Y * d, AIR);
    }
    g.world.set(drop - I::Y * 4, BRICKS);
    for _ in 0..30 {
        g.world.flow(0.13)
    }
    assert_eq!(g.world.at(drop - I::Y * 3), FALL);
    let mut g = save::decode(&save::encode(&g)).unwrap();
    for d in [p, p + I::X, drop - I::Y * 3] {
        g.world.at(d);
    }
    assert!(
        g.world
            .submerged((drop - I::Y * 3).as_vec3() + V::splat(0.65))
    );
    g.world.set(p, AIR);
    for _ in 0..70 {
        g.world.flow(0.13)
    }
    assert_eq!(g.world.at(drop - I::Y * 3), AIR);
}
#[test]
fn pollination_and_irrigation() {
    let mut g = Game::default();
    g.pitch = -0.63;
    g.yaw = 0.;
    let p = g.aim().pos;
    g.world.set(p, FIELD);
    g.world.set(p + I::Y, AIR);
    for (seed, offset) in [(BARLEYSEED, -I::X), (RADISHSEED, I::X)] {
        let q = p + offset;
        g.world.set(q, FIELD);
        g.world.set(q + I::Y, AIR);
        g.select(seed);
        g.interact(Hit {
            pos: q,
            id: FIELD,
            normal: I::Y,
        });
    }
    g.garden(1).unwrap();
    assert_eq!(g.aim().id, STAKES);
    assert!(g.garden(2).is_err());
    g.world.set(p + I::Z, WATER);
    g.irrigation(1.);
    assert!(g.plots.values().all(|p| p.wet));
    g.world.set(p + I::Z, AIR);
    g.irrigation(1.);
    assert!(g.plots.values().all(|p| !p.wet));
    g.grow(91.);
    g.garden(3).unwrap();
    g.garden(2).unwrap();
    let mut g = save::decode(&save::encode(&g)).unwrap();
    let strain = g.plots[&(p + I::Y)].strain;
    assert!(strain.mixed && strain.yield_bonus == 1);
    g.grow(61.);
    let h = g.aim();
    g.interact(h);
    assert_eq!((g.bag[RADISH], g.bag[BARLEY]), (8, 2));
    assert!(g.shop.use_bank);
    g.select(RADISHSEED);
    let h = g.aim();
    g.interact(h);
    assert_eq!(g.plots[&(p + I::Y)].strain, strain);
}
#[test]
fn kitchen_and_outfit() {
    let mut g = Game::default();
    g.yaw = 0.;
    g.pitch = -0.62;
    g.third = true;
    for i in 0..10 {
        g.outfit.cycle(i, -1)
    }
    g.frame_camera();
    assert!(g.pose.visible);
    g.world.set(cell(g.eye() - g.view() * 0.54), BRICKS);
    g.frame_camera();
    assert!(!g.pose.visible);
    g.work(1, 0);
    assert!(g.shop.sites[0].is_some(), "{}", g.message);
    g.give(BARLEY, 2);
    for i in [1, 2, 3] {
        g.work(1, i)
    }
    assert!(g.shop.jobs[0].is_some());
    g.production(1.);
    let mut copy = save::decode(&save::encode(&g)).unwrap();
    assert_eq!(copy.shop, g.shop);
    assert_eq!(copy.outfit, g.outfit);
    assert!(copy.third);
    copy.production(5.);
    assert_eq!(copy.shop.meals, [2, 0]);
    copy.hunger = 4.;
    copy.saturation = 0.;
    copy.work(1, 5);
    assert_eq!((copy.hunger, copy.saturation), (14., 12.));
    copy.survive(1., 1.);
    assert!((copy.saturation - 11.45).abs() < 0.01);
    copy.work(1, 1);
    copy.work(1, 2);
    copy.work(1, 4);
    copy.production(4.);
    copy.work(1, 6);
    assert!(copy.mining_time(GRASS, SPADE) < seconds(GRASS, SPADE));
}
#[test]
fn foundry_to_pick() {
    use crate::workshop::Heat;
    let mut g = Game::default();
    g.yaw = 0.;
    g.pitch = -0.64;
    g.work(2, 0);
    assert!(g.shop.sites[1].is_some(), "{}", g.message);
    for b in [SUPAI, REDWALL, SHARD] {
        g.give(b, 1)
    }
    g.work(2, 4);
    g.work(2, 5);
    assert_eq!(g.shop.ore, [0, 0], "ordinary rock is not ore");
    g.gather(ORE);
    g.gather(ORE + 3);
    for i in [3, 4, 5, 6] {
        g.work(2, i)
    }
    assert!(g.shop.jobs[1].is_some());
    g.work(2, 7);
    assert_eq!(g.shop.ore, [1, 2]);
    g.production(5.);
    g.work(2, 7);
    let mut g = save::decode(&save::encode(&g)).unwrap();
    g.production(5.);
    assert_eq!(g.shop.melt, [3, 1, 0]);
    for i in [0, 2, 4, 5, 6] {
        g.work(3, i)
    }
    assert_eq!(g.held(), STONEPICK);
    assert_eq!(g.shop.melt, [0, 0, 0]);
    assert_eq!(g.shop.head, 2);
    assert!(g.mining_time(VISHNU, g.held()) > 0.);
    assert_eq!(g.durability[STONEPICK], 370);
    g.wear(STONEPICK);
    g.work(3, 7);
    assert_eq!(g.durability[STONEPICK], 370);
    let mut g = save::decode(&save::encode(&g)).unwrap();
    let start = g.pos;
    g.pos = v3(1.5, -40., 1.5);
    g.pitch = -1.56;
    for y in -40..=-38 {
        g.world.set(i3(1, y, 1), AIR)
    }
    g.work(2, 1);
    assert_eq!(g.aim().id, LAVA, "{}", g.message);
    g.work(2, 1);
    assert_eq!(g.shop.lava, 1);
    g.pos = start;
    g.pitch = -0.64;
    g.work(2, 2);
    g.work(2, 3);
    assert_eq!(g.shop.module, Heat::Lava);
    assert_eq!(g.shop.charge(), 16);
    assert_eq!(g.shop.supply_power(5), 0);
    g.work(2, 2);
    g.work(2, 3);
    assert_eq!(g.shop.module, Heat::Power);
    assert_eq!(g.shop.charge(), 0);
    assert_eq!(g.shop.supply_power(50), 32);
    assert_eq!(g.shop.heat, [0, 16, 32]);
    g.work(2, 2);
    assert_eq!(g.shop.charge(), 0);
    let h = g.aim();
    g.dig(h, 10.);
    assert_eq!(g.shop.sites[1], None);
}
#[test]
fn river_pail_and_channel() {
    let mut g = Game::default();
    g.yaw = 0.;
    g.pitch = -1.56;
    let x = (-10..10)
        .find(|&x| terrain(x, 0).h < -2 && terrain(x + 1, 0).h < -2)
        .unwrap();
    g.pos = v3(x as f32 + 0.5, 1., 0.5);
    g.water_pail().unwrap();
    let river = i3(x, -1, 0);
    assert_eq!(g.world.at(river), WATER);
    let plug = river + I::X;
    g.world.set(plug, BRICKS);
    g.dig(
        Hit {
            pos: plug,
            id: BRICKS,
            normal: I::Y,
        },
        2.,
    );
    assert_eq!(g.world.at(plug), AIR);
    g.world.flow(0.14);
    assert!(water(g.world.at(plug)));
    g.home();
    g.pitch = -1.56;
    let p = g.aim().pos + I::Y;
    g.water_pail().unwrap();
    assert_eq!(g.world.at(p), WATER);
    g.water_pail().unwrap();
    assert_eq!(g.world.at(p), AIR);
}
#[test]
fn migrate_v2_once() {
    let g = Game::default();
    let v2 = save::encode(&g)
        .split_once("\nend\n")
        .unwrap()
        .0
        .replace("OCHRE7", "OCHRE2")
        + "\nend\n";
    let mut g = save::decode(&v2).unwrap();
    let dir = std::env::temp_dir().join(format!(
        "ochre-v2-migration-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("world.ochre");
    std::fs::write(&path, &v2).unwrap();
    save::write(&path, &g).unwrap();
    g.third = true;
    save::write(&path, &g).unwrap();
    let backup = dir.join("world.ochre.pre-homestead.bak");
    assert_eq!(std::fs::read_to_string(&backup).unwrap(), v2);
    assert!(
        save::decode(&std::fs::read_to_string(&path).unwrap())
            .unwrap()
            .third
    );
    std::fs::remove_file(backup).unwrap();
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn equipment_save_compatibility() {
    let mut g = Game::default();
    g.outfit.0[10..].copy_from_slice(&[1, 2, 3, 1]);
    g.third = true;
    g.world.set(i3(-18, 12, 47), FIELD);
    let save = save::encode(&g);
    let copy = save::decode(&save).unwrap();
    assert_eq!(copy.outfit, g.outfit);
    assert!(copy.third);
    let (body, payload) = save.split_once("\nend\n").unwrap();
    let (clothes, third, workshop): ([usize; 10], bool, crate::workshop::Workshop) =
        serde_json::from_str(payload).unwrap();
    let previous = format!(
        "{body}\nend\n{}",
        serde_json::to_string(&(clothes, third, workshop)).unwrap()
    );
    let old = save::decode(&previous.replace("OCHRE7", "OCHRE3")).unwrap();
    assert_eq!(old.eco.bed(i3(-18, 12, 47)).unwrap().soil, 0);
    save::decode(&save::encode(&old)).unwrap();
    assert_eq!(&old.outfit.0[10..], &[0; 4]);
    assert_eq!(&old.outfit.0[..10], &clothes);
    g.outfit.0[11] = 4;
    assert!(save::decode(&save::encode(&g)).is_err());
}

#[test]
fn paddy_needs_water_even_after_reloading() {
    let mut g = Game::default();
    g.yaw = 0.;
    g.pitch = -0.63;
    let p = g.aim().pos;
    let a = p + I::Y;
    g.world.set(p, SOIL + 3);
    g.world.set(a, AIR);
    g.soil_action(1).unwrap();
    let nutrients = g.eco.bed(p).unwrap().npk;
    assert_eq!(g.eco.bed(p).unwrap().soil, 3);
    g.sow(p, 4);
    assert!(g.plots.is_empty());
    g.soil_action(7).unwrap();
    assert_eq!(g.world.at(p), BASIN);
    g.sow(p, 4);
    assert!(g.plots.is_empty());
    g.shop.pail = true;
    g.soil_action(2).unwrap();
    assert!(!g.shop.pail);
    g.sow(p, 0);
    assert!(g.plots.is_empty());
    g.field_action(1, 4, false);
    assert_eq!(g.plots[&a].seed, CROP + 4);
    g.soil_tick(400.);
    assert_eq!(g.world.at(p), BASIN);
    let mut g = save::decode(&save::encode(&g)).unwrap();
    g.grow(8.);
    assert_eq!(g.plots[&a].age, 0.);
    g.world.set(p + I::X, FLOW);
    g.soil_tick(1.);
    assert_eq!(g.world.at(p), PADDY);
    g.grow(300.);
    g.harvest(a, false);
    assert!(g.eco.food[4] >= 3);
    assert!(g.eco.bed(p).unwrap().npk[0] < nutrients[0]);
    g.soil_action(3).unwrap();
    assert!(g.eco.bed(p).unwrap().mulch);
    assert!(g.eco.bed(p).unwrap().npk[0] > nutrients[0]);
    g.soil_action(6).unwrap();
    assert_eq!(g.world.at(p), FIELD);
    g.world.set(p, AIR);
    assert!(save::decode(&save::encode(&g)).is_err());
}

#[test]
fn every_field_crop_reaches_harvest() {
    let mut g = Game::default();
    for (i, c) in crate::ecology::book().crops.iter().enumerate() {
        let p = i3(3 * i as i32, 54, 0);
        let a = p + I::Y;
        let aquatic = c.group == "Paddy";
        let mut b = crate::ecology::Bed::new(p, c.soil);
        b.glass = true;
        b.moisture = 100.;
        if aquatic {
            b.liner = Some(1);
        }
        g.eco.beds.push(b);
        g.world.set(p, if aquatic { PADDY } else { FIELD });
        g.world.set(a, AIR);
        g.world.set(a + I::Y, AIR);
        g.sow(p, i);
        assert_eq!(g.world.at(a), SEEDLING, "{}", c.name);
        g.grow(800.);
        assert_eq!(g.world.at(a), MATURE + i, "{}", c.name);
        g.harvest(a, false);
        assert!(g.eco.food[i] > 0, "{}", c.name);
        assert_eq!(
            g.plots.contains_key(&a),
            matches!(c.group.as_str(), "Orchard" | "Vine" | "Bush")
        );
    }
    save::decode(&save::encode(&g)).unwrap();
}

#[test]
fn water_loss_depends_on_soil_and_liner() {
    let mut g = Game::default();
    for i in 0..7 {
        let p = i3(i * 2, 80, 2);
        let mut b = crate::ecology::Bed::new(p, if i == 0 { 1 } else { 3 });
        b.moisture = 100.;
        if i >= 2 {
            b.liner = Some(i as usize - 2);
        }
        g.eco.beds.push(b);
        g.world.set(p, if i < 2 { FIELD } else { PADDY });
        g.world.at(p); // Water simulation runs in loaded chunks.
    }
    g.soil_tick(100.);
    let beds = &g.eco.beds;
    assert!(beds[0].moisture < beds[1].moisture);
    assert!(beds[2].moisture < beds[6].moisture);
}

#[test]
fn sheep_bond_birth_and_products_persist() {
    use crate::ecology::Animal;
    let mut g = Game::default();
    g.eco.serial = 2;
    g.eco.animals = vec![
        Animal::new(1, 36, g.pos + V::X),
        Animal::new(2, 36, g.pos + V::Z),
    ];
    g.give(BARLEY, 3);
    assert!(g.tend(3).is_err());
    let idx = g.nearest().unwrap();
    for _ in 0..3 {
        g.tend(0).unwrap();
    }
    assert!(g.eco.animals[idx].domestic());
    g.eco.animals[1 - idx].trust = 3;
    g.tend(3).unwrap();
    let mut g = save::decode(&save::encode(&g)).unwrap();
    assert_eq!(g.eco.animals[1].gestation, 90.);
    g.eco.animals[1].gestation = 0.05;
    g.eco.animals[1].product = 74.99;
    g.fauna_tick(0.1);
    assert!(
        g.eco
            .animals
            .iter()
            .any(|a| a.kind == 36 && a.age < 1. && a.domestic())
    );
    assert!(g.eco.count("Wool") > 0);
    save::decode(&save::encode(&g)).unwrap();
}

#[test]
fn surface_and_underground_resources_are_reachable() {
    let mut counts = [0usize; 256];
    for x in -7..=7 {
        for z in -7..=7 {
            for y in -3..=3 {
                for &id in generate(i3(x, y, z)).iter() {
                    counts[id as usize] += 1;
                }
            }
        }
    }
    let missing: Vec<_> = (SOIL..BASIN)
        .chain(BLOOM..SEEDLING)
        .filter(|b| counts[*b] == 0)
        .map(|b| mat(b).name.as_str())
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn fired_clay_and_flowers_reach_goods() {
    let mut g = Game::default();
    let p = g.feet() + I::X * 3;
    g.shop.built[1] = true;
    g.shop.sites[1] = Some(p.to_array());
    g.world.set(p, FOUNDRY);
    g.shop.heat[0] = 5;
    for (i, c) in crate::ecology::book().clays.iter().enumerate() {
        g.gather(CLAY + i);
        g.field_action(4, i, false);
        assert!(g.eco.count(&c.product) > 0);
    }
    assert_eq!(g.shop.heat[0], 0);
    for (i, f) in crate::ecology::book().flowers.iter().enumerate() {
        g.gather(BLOOM + i);
        g.field_action(3, i, false);
        assert!(g.eco.count(&f.product) > 0);
    }
    save::decode(&save::encode(&g)).unwrap();
}

#[test]
fn raised_channel_and_paddy_breeding() {
    let mut g = Game::default();
    g.yaw = 0.;
    g.pitch = -0.63;
    let p = g.aim().pos;
    for dx in -1..=1 {
        let q = p + I::X * dx;
        g.world.set(q, BASIN);
        g.world.set(q + I::Y, AIR);
        let mut bed = crate::ecology::Bed::new(q, 3);
        bed.liner = Some(4);
        g.eco.beds.push(bed);
        g.world.set(q - I::Z + I::Y, WATER);
        g.world.at(q);
    }
    for _ in 0..5 {
        g.world.flow(0.14);
    }
    g.soil_tick(1.);
    assert_eq!(g.world.at(p), PADDY);
    assert_eq!(g.world.at(p + I::Y), AIR);
    g.sow(p - I::X, 4);
    g.sow(p + I::X, 4);
    g.garden(1).unwrap();
    g.grow(200.);
    g.shop.trait_index = 7;
    g.garden(2).unwrap();
    g.grow(200.);
    g.harvest(p + I::Y, false);
    assert_eq!(g.eco.lines[4].flavour, 1);
    assert_eq!(g.eco.count("Seasoning"), 1);
    let g = save::decode(&save::encode(&g)).unwrap();
    assert_eq!(g.eco.lines[4].flavour, 1);
}

#[test]
fn crop_rotation_and_seasons_affect_growth() {
    let mut g = Game::default();
    let p = i3(3, 3, 4);
    let mut bed = crate::ecology::Bed::new(p, 0);
    let wheat = CROP;
    let pea = CROP + 16;
    let ideal = crate::ecology::book().crops[0].temp;
    bed.moisture = 90.;
    let before = bed.speed(wheat, ideal);
    assert!(bed.speed(wheat, ideal - 20) < before);
    bed.glass = true;
    assert_eq!(bed.speed(wheat, ideal - 20), before);
    g.eco.beds.push(bed);
    g.exhaust(p, wheat);
    let first = g.eco.bed(p).unwrap();
    assert!(first.speed(wheat, ideal) < before);
    let n = first.npk[0];
    g.exhaust(p, pea);
    assert!(g.eco.bed(p).unwrap().npk[0] > n);
    g.eco.day = 1;
    g.eco.clock = 599.9;
    g.ecology_tick(0.2);
    assert_eq!(g.eco.season_name(), "Summer");
}

#[test]
fn soil_preferences_and_mining_tiers() {
    let d = crate::ecology::book();
    for i in 0..d.soils.len() {
        assert!(d.crops.iter().any(|c| c.soil == i), "{}", d.soils[i].name);
    }
    let mut g = Game::default();
    let p = g.feet() + I::X * 2;
    let ore = ORE + 2;
    g.world.set(p, ore);
    g.world.set(p + I::Y, AIR);
    let h = Hit {
        pos: p,
        normal: I::Y,
        id: ore,
    };
    g.select(WOODPICK);
    g.dig(h, 8.);
    assert_eq!(g.world.at(p), ore);
    g.give(STONEPICK, 1);
    g.select(STONEPICK);
    g.dig(h, 8.);
    assert_eq!(g.world.at(p), AIR);
    assert_eq!(g.eco.stock[ore - SOIL], 1);
}

#[test]
fn slot_moves_overflow_and_round_trip() {
    let mut g = Game::default();
    assert!(g.layout_valid());
    let start = g.bag;
    assert_eq!(g.move_stack(7, 13, 8), 8);
    assert_eq!(g.pack.slots[7].n, 8);
    assert_eq!(g.move_stack(13, 7, 1), 1);
    assert_eq!(g.move_stack(13, 0, 3), 0);
    assert_eq!(g.move_stack(13, 0, 7), 7);
    assert_eq!(g.bar[0], PLANKS);
    assert_eq!(g.pack.slots[13].id, WOODPICK);
    assert_eq!(start, g.bag);
    g.take(PLANKS, 8);
    assert_eq!(g.bar[0], AIR);
    assert_eq!(g.pack.slots[7].n, 8);
    g.quick_move(13);
    assert_eq!(g.bar[0], WOODPICK);
    g.give(SUPAI, 64 * 50 + 7);
    assert!(g.pack.pages() > 1);
    assert!(g.pack.slots.iter().all(|s| s.n <= 64));
    g.gather(ORE);
    g.select(ORE);
    let mut copy = save::decode(&save::encode(&g)).unwrap();
    assert_eq!(copy.pack, g.pack);
    assert_eq!(copy.held(), ORE);
    copy.take(ORE, 1);
    assert_eq!(copy.held(), AIR);
    assert!(copy.layout_valid());
    copy.pack.slots[7].n += 1;
    assert!(save::decode(&save::encode(&copy)).is_err());
}

#[test]
fn v4_items_get_slots_and_backup() {
    let mut g = Game::default();
    g.give(REDWALL, 177);
    g.select(REDWALL);
    g.gather(ORE);
    let s = save::encode(&g);
    let (header, json) = s.split_once("\nend\n").unwrap();
    let mut extras: serde_json::Value = serde_json::from_str(json).unwrap();
    extras[2].as_object_mut().unwrap().remove("pack");
    let previous = format!("{}\nend\n{extras}\n", header.replace("OCHRE7", "OCHRE4"));
    let copy = save::decode(&previous).unwrap();
    assert_eq!(g.bar, copy.bar);
    assert_eq!(copy.quantity(REDWALL), 177);
    assert_eq!(copy.quantity(ORE), 1);
    assert!(copy.layout_valid());
    let dir = std::env::temp_dir().join(format!(
        "ochre-slot-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("world.ochre");
    let backup = dir.join("world.ochre.pre-slots.bak");
    std::fs::write(&path, &previous).unwrap();
    save::write(&path, &copy).unwrap();
    save::write(&path, &copy).unwrap();
    assert_eq!(std::fs::read_to_string(&backup).unwrap(), previous);
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(backup).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn creative_is_reversible_and_persistent() {
    let mut g = Game::default();
    g.slot = 6;
    let before = (
        g.pack.slots.clone(),
        g.durability,
        g.bag,
        g.hunger,
        g.health,
    );
    g.toggle_creative();
    g.flying = true;
    g.select(BRICKS);
    g.damage(15.);
    g.survive(5., 8.);
    g.wear(WOODPICK);
    let p = g.feet() + I::X * 3;
    let h = Hit {
        pos: p,
        id: VISHNU,
        normal: I::Y,
    };
    g.world.set(p, VISHNU);
    g.world.set(p + I::Y, AIR);
    g.interact(h);
    assert_eq!(g.world.at(p + I::Y), BRICKS);
    g.dig(h, 0.);
    assert_eq!(g.world.at(p), AIR);
    assert_eq!(g.score(), 0);
    let mut copy = save::decode(&save::encode(&g)).unwrap();
    assert!(copy.flying && copy.pack.creative);
    assert_eq!(copy.held(), BRICKS);
    copy.toggle_creative();
    assert!(!copy.flying);
    assert_eq!(copy.slot, 6);
    assert_eq!(
        before,
        (
            copy.pack.slots,
            copy.durability,
            copy.bag,
            copy.hunger,
            copy.health
        )
    );
}

#[test]
fn fragments_and_mining_progress_reset() {
    let mut g = Game::default();
    g.pitch = -1.56;
    let h = g.aim();
    g.dig(h, 0.2);
    assert!(g.progress > 0. && !g.chips.is_empty());
    g.dig(Hit::default(), 0.1);
    assert_eq!(g.progress, 0.);
    g.dig(h, 5.);
    assert!(g.chips.len() >= 24);
    assert_eq!(g.progress, 0.);
    for _ in 0..100 {
        g.tick_chips(0.01);
    }
    assert!(g.chips.is_empty());
}

#[test]
fn creative_field_tools_and_animal_health() {
    let mut g = Game::default();
    g.toggle_creative();
    g.yaw = 0.;
    g.pitch = -0.63;
    let p = g.aim().pos;
    g.world.set(p, GRASS);
    g.world.set(p + I::Y, AIR);
    let before = g.pack.slots.clone();
    g.field_action(5, 4 + 36, true);
    assert_eq!(g.eco.animals.len(), 1);
    assert_eq!(g.eco.animals[0].spec().name, "Sheep");
    for _ in 0..3 {
        g.tend(0).unwrap();
    }
    g.tend(1).unwrap();
    g.eco.animals[0].thirst = 0.;
    g.fauna_tick(1.);
    let weak = g.eco.animals[0].health;
    assert!(weak < 1.);
    g.eco.animals[0].thirst = 90.;
    g.fauna_tick(1.);
    assert!(g.eco.animals[0].health > weak);
    g.soil_action(1).unwrap();
    g.soil_action(11).unwrap();
    g.soil_action(2).unwrap();
    g.field_action(1, 4, false);
    g.field_action(1, 4, true);
    assert_eq!(g.world.at(p + I::Y), MATURE + 4);
    assert_eq!(g.eco.seeds[4], 3);
    assert_eq!(g.pack.slots, before);
    g.dig(
        Hit {
            pos: p,
            normal: I::Y,
            id: PADDY,
        },
        0.,
    );
    assert!(g.plots.is_empty() && g.eco.bed(p).is_none());
    let copy = save::decode(&save::encode(&g)).unwrap();
    assert_eq!(copy.eco.animals[0].health, g.eco.animals[0].health);
}

#[test]
fn slots_mouse_drag_split_and_cancel() {
    let mut g = Game::default();
    let (mut ui, _) = crate::ui::Ui::new().unwrap();
    ui.resize(1152, 768);
    ui.reset_pack(&g);
    ui.mx = 255.;
    ui.my = 221.;
    ui.pack_click(&mut g, false, false);
    assert_eq!(ui.carry, Some((8, 8)));
    ui.mx += 84. * 5.;
    ui.pack_release(&mut g);
    assert_eq!(g.pack.slots[13].id, GRASS);
    assert_eq!(g.pack.slots[8].id, AIR);
    ui.pack_click(&mut g, true, false);
    assert_eq!(ui.carry, Some((13, 4)));
    ui.mx -= 84. * 5.;
    ui.pack_click(&mut g, true, false);
    assert_eq!(g.pack.slots[8].n, 1);
    ui.reset_pack(&g);
    assert_eq!(g.pack.slots[13].n, 7);
    assert!(g.layout_valid());
}

#[test]
fn reachable_biomes() {
    let mut g = Game::default();
    g.toggle_creative();
    for (i, &b) in crate::climate::BIOMES.iter().enumerate() {
        g.survey_action(i, true);
        assert_eq!(crate::climate::local(g.feet(), 0).0, b);
        assert!(!g.blocked(g.pos));
    }
}

#[test]
fn manual_jump_and_optional_step() {
    fn cross(step: bool, jump: bool) -> Game {
        let mut g = Game::default();
        g.pos = v3(10.5, 180.002, 10.5);
        g.yaw = 0.;
        g.auto_step = step;
        g.grounded = true;
        for z in 5..=11 {
            g.world.set(i3(10, 179, z), BRICKS);
            if z < 10 {
                g.world.set(i3(10, 180, z), BRICKS);
            }
        }
        for i in 0..65 {
            g.tick(
                Input {
                    forward: 1.,
                    jump: jump && i == 0,
                    ..Default::default()
                },
                1. / 120.,
            );
        }
        g
    }
    let stopped = cross(false, false);
    assert!(stopped.pos.z >= 10.29 && stopped.pos.y < 180.01);
    let manual = cross(false, true);
    assert!(manual.pos.z < 10. && manual.pos.y >= 180.99);
    let assisted = cross(true, false);
    assert!(assisted.pos.z < 10. && assisted.pos.y >= 180.99);
    assert!(save::decode(&save::encode(&assisted)).unwrap().auto_step);
    assert!(!save::decode(&save::encode(&stopped)).unwrap().auto_step);
}

#[test]
fn natural_materials_and_habitats_generate() {
    let mut seen = [false; 256];
    let mut highest = 0;
    for x in -10..=10 {
        for z in -10..=10 {
            let h = terrain(x * 16 + 8, z * 16 + 8).h;
            highest = highest.max(h);
            for y in [h.div_euclid(16), h.div_euclid(16) + 1, -1, -3] {
                for &id in generate(i3(x, y, z)).iter() {
                    seen[id as usize] = true;
                }
            }
        }
    }
    assert!(highest >= 105);
    let missing: Vec<_> = (LOG..NATURE_END)
        .filter(|&i| !seen[i])
        .map(|i| &mat(i).name)
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
}
#[test]
fn biome_temperature_drives_beds() {
    let mut g = Game::default();
    let high = g.survey_site(crate::climate::Biome::Summit).unwrap();
    let low = g.survey_site(crate::climate::Biome::Meadow).unwrap();
    assert!(g.eco.temp(high) < g.eco.temp(low) - 15);
    assert_ne!(g.eco.temp(low), g.eco.temp(i3(290, low.y, 128)));
    for q in [high, low] {
        g.world.set(q - I::Y, FIELD);
        g.world.set(q, AIR);
        g.prepare(q - I::Y, LOAM);
        g.sow(q - I::Y, 0);
    }
    g.soil_tick(0.);
    assert!(g.plots[&high].factor < g.plots[&low].factor);
    let cave = g.survey_site(crate::climate::Biome::Deep).unwrap();
    let winter = crate::climate::local(cave, 3).1;
    assert_eq!(winter, crate::climate::local(cave, 1).1);
    assert!(crate::climate::local(low, 3).1 < crate::climate::local(low, 1).1);
}

#[test]
fn species_logs_follow_inventory_crafting_and_fuel() {
    let mut g = Game::default();
    g.take(PINE, g.bag[PINE]);
    for id in LOG..LEAF {
        assert!(seconds(id, AXE) < seconds(id, AIR));
        g.give(id, 1);
        g.craft(0);
        assert_eq!(g.quantity(id), 0);
        assert!(g.layout_valid());
    }
    let p = g.feet() + 3 * I::X;
    g.shop.built[1] = true;
    g.shop.sites[1] = Some(p.to_array());
    g.world.set(p, FOUNDRY);
    g.give(LOG + 5, 1);
    g.work(2, 3);
    assert_eq!(g.shop.heat[0], 4);
    assert_eq!(g.quantity(LOG + 5), 0);
    g.give(LEAF + 4, 2);
    g.select(LEAF + 4);
    let copy = save::decode(&save::encode(&g)).unwrap();
    assert_eq!(copy.held(), LEAF + 4);
    assert_eq!(copy.quantity(LEAF + 4), 2);
}

#[test]
fn mined_cave_support_removes_only_attached_growths() {
    let mut g = Game::default();
    g.toggle_creative();
    let p = i3(17, 176, 2);
    for (above, below) in [(FERN, PENDANT), (SPIRE, PENDANT), (PENDANT, CRYSTAL)] {
        g.world.set(p, REDWALL);
        g.world.set(p + I::Y, above);
        g.world.set(p - I::Y, below);
        g.dig(
            Hit {
                pos: p,
                id: REDWALL,
                normal: I::Y,
            },
            1.,
        );
        assert_eq!(
            g.world.at(p + I::Y),
            if above == PENDANT { above } else { AIR }
        );
        assert_eq!(
            g.world.at(p - I::Y),
            if below == PENDANT { AIR } else { below }
        );
    }
}

#[test]
fn migrate_v5_stores_and_step_preference() {
    let mut g = Game::default();
    g.gather(ORE);
    let save = save::encode(&g);
    let (head, data) = save.split_once("\nend\n").unwrap();
    let mut extras: serde_json::Value = serde_json::from_str(data).unwrap();
    extras[2].as_object_mut().unwrap().remove("auto_step");
    extras[2]["ecology"]["stock"]
        .as_array_mut()
        .unwrap()
        .truncate(SEEDLING - SOIL);
    let previous = format!("{}\nend\n{extras}\n", head.replace("OCHRE7", "OCHRE5"));
    let mut copy = save::decode(&previous).unwrap();
    assert!(!copy.auto_step);
    assert_eq!(copy.quantity(ORE), 1);
    assert_eq!(copy.eco.stock.len(), SPIRE - SOIL);
    copy.give(LOG, 2);
    copy.auto_step = true;
    let dir = std::env::temp_dir().join(format!(
        "ochre-biome-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("world.ochre");
    let backup = dir.join("world.ochre.pre-biomes.bak");
    std::fs::write(&path, &previous).unwrap();
    save::write(&path, &copy).unwrap();
    save::write(&path, &copy).unwrap();
    assert_eq!(std::fs::read_to_string(&backup).unwrap(), previous);
    let restored = save::decode(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert!(restored.auto_step);
    assert_eq!(restored.quantity(LOG), 2);
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(backup).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn mouse_movement_and_biome_controls() {
    use crate::ui::{Screen::*, Ui};
    let (mut ui, _) = Ui::new().unwrap();
    let mut g = Game::default();
    ui.screen = Pause;
    ui.mx = ui.w * 0.074 + 700.;
    ui.my = ui.h * 0.5 + 48.;
    ui.click(&mut g, false, false);
    assert!(g.auto_step);
    ui.screen = Fieldwork;
    ui.mx = ui.w * 0.5 + 300.;
    ui.my = ui.h * 0.5 - 225.;
    ui.click(&mut g, false, false);
    assert_eq!(ui.field_tab, 7);
    ui.focus = 13;
    let start = g.pos;
    ui.mx = ui.w * 0.5 + 80.;
    ui.my = ui.h * 0.5 + 222.;
    ui.click(&mut g, false, false);
    assert!(g.message.contains("Snow peaks"));
    ui.mx += 223.;
    ui.click(&mut g, false, false);
    assert_eq!(g.pos, start);
    g.toggle_creative();
    ui.click(&mut g, false, false);
    assert_eq!(
        crate::climate::local(g.feet(), 0).0,
        crate::climate::Biome::Summit
    );
}

#[test]
fn catalogue_covers_every_item_once_and_spawn_eggs_work() {
    use crate::inventory::{CATEGORIES, PAGE, category, items};
    let mut g = Game::default();
    let mut seen = std::collections::HashSet::new();
    g.toggle_creative();
    for page in 0..CATEGORIES {
        assert!(category(page).len() <= PAGE);
        for &id in category(page) {
            assert!(seen.insert(id), "duplicate {id}");
            assert!(!mat(id).name.is_empty());
        }
    }
    for id in items().chain([WATER]).chain(ARMOUR_START..ITEM_END) {
        assert!(seen.contains(&id), "missing {id}")
    }
    let p = i3(19, 167, 3);
    g.pos = v3(17.5, 168., 3.5);
    let hit = Hit {
        pos: p,
        id: BRICKS,
        normal: I::Y,
    };
    g.world.set(p, BRICKS);
    for k in 0..crate::ecology::book().animals.len() {
        g.eco.animals.clear();
        g.select(EGG + k);
        let aquatic = crate::ecology::book().animals[k].zone == "River";
        g.world.set(p + I::Y, if aquatic { AIR } else { WATER });
        g.interact(hit);
        assert!(g.eco.animals.is_empty(), "invalid habitat {k}");
        g.world.set(p + I::Y, if aquatic { WATER } else { AIR });
        g.interact(hit);
        assert_eq!(g.eco.animals.len(), 1, "species {k}");
        assert_eq!(g.eco.animals[0].kind, k);
        assert_eq!(g.held(), EGG + k);
        g.interact(hit);
        assert_eq!(g.eco.animals.len(), 1);
    }
    let mut copy = save::decode(&save::encode(&g)).unwrap();
    assert_eq!(copy.held(), ITEM_END - 1);
    copy.toggle_creative();
    assert_eq!(copy.held(), WOODPICK);
    assert!(copy.layout_valid());
    assert!(copy.spawn_at(36, hit).is_err());
}

#[test]
fn gear_costs_durability_equipping_and_mode_isolation() {
    let mut g = Game::default();
    let before = g.supplies();
    g.make_gear(BRONZE_SWORD);
    assert_eq!(before, g.supplies());
    assert_eq!(g.quantity(BRONZE_SWORD), 0);
    g.give(PLANKS, 50);
    g.give(SHARD, 2);
    g.shop.ingots[2] = 5;
    g.eco.add("Iron", 19);
    g.eco.add("Wool", 3);
    g.eco.add("Cloth", 5);
    g.eco.add("Linen", 4);
    for b in IRON_PICK..ARMOUR_START {
        g.make_gear(b);
        assert_eq!(g.held(), b);
        let s = g.supplies();
        g.wear(b);
        g.make_gear(b);
        assert_eq!(g.remaining(b), mat(b).uses - 1);
        assert_eq!(g.supplies(), s);
        assert!(g.layout_valid());
    }
    assert!(g.mining_time(VISHNU, IRON_PICK) > 0.);
    assert!(g.mining_time(LOG, BRONZE_AXE) < g.mining_time(LOG, AXE));
    assert!(g.mining_time(SAND, IRON_SPADE) < g.mining_time(SAND, SPADE));
    for b in ARMOUR_START..EGG {
        if b == ARMOUR_START + 4 {
            assert_eq!(g.defence(), 22);
        }
        g.make_gear(b);
        assert_eq!(g.worn()[b % 4], b);
    }
    assert_eq!(g.defence(), 50);
    assert_eq!(g.supplies()[1..], [0, 0, 0, 0]);
    g.make_gear(ARMOUR_START + 5);
    assert_eq!(g.defence(), 30);
    g.toggle_creative();
    assert_eq!(g.defence(), 0);
    g.dress(ARMOUR_START + 1);
    assert_eq!(g.defence(), 9);
    let mut copy = save::decode(&save::encode(&g)).unwrap();
    assert_eq!(copy.kit, g.kit);
    copy.toggle_creative();
    assert_eq!(copy.defence(), 30);
    for _ in 1..mat(SHARD_MACE).uses {
        copy.wear(SHARD_MACE)
    }
    assert_eq!(copy.quantity(SHARD_MACE), 0);
    assert!(copy.layout_valid());
    copy.kit.worn[0] = EGG;
    assert!(save::decode(&save::encode(&copy)).is_err());
}
#[test]
fn shear_regrow_and_process_quartz() {
    let mut g = Game::default();
    g.pos = v3(0., 170., 0.);
    g.yaw = 0.;
    g.pitch = 0.;
    g.give(SHEARS, 1);
    g.select(SHEARS);
    let mut a = crate::ecology::Animal::new(1, 36, g.eye() - V::Z * 2. - V::Y * 0.51);
    a.trust = 3;
    g.eco.animals.push(a);
    g.eco.serial = 1;
    g.interact(Hit::default());
    g.interact(Hit::default());
    assert_eq!(g.eco.count("Wool"), 2);
    assert_eq!(g.remaining(SHEARS), mat(SHEARS).uses - 1);
    let mut g = save::decode(&save::encode(&g)).unwrap();
    assert_eq!(g.eco.animals[0].regrow, 75.);
    g.eco.animals[0].regrow = 0.01;
    g.fauna_tick(0.05);
    assert_eq!(g.eco.animals[0].regrow, 0.);
    g.give(ORE + 16, 1);
    g.shop.sites[1] = Some(g.feet().to_array());
    g.shop.heat[0] = 1;
    g.field_action(4, ORE + 16 - CLAY, false);
    assert_eq!(g.quantity(SHARD), 1);
    assert_eq!(g.eco.count("Glass"), 1);
}
#[test]
fn legacy_encounters_retire_without_disturbing_livestock() {
    let mut g = Game::default();
    g.eco
        .animals
        .push(crate::ecology::Animal::new(1, 35, g.pos + V::X * 3.));
    g.eco.serial = 1;
    let s = save::encode(&g);
    let (head, json) = s.split_once("\nend\n").unwrap();
    let mut data: serde_json::Value = serde_json::from_str(json).unwrap();
    data[2].as_object_mut().unwrap().remove("kit");
    data[2]["ecology"]["animals"][0]
        .as_object_mut()
        .unwrap()
        .remove("regrow");
    let old = format!(
        "{}1\n4 9 7 10 0 0\nend\n{data}\n",
        head.strip_suffix('0').unwrap().replace("OCHRE7", "OCHRE6")
    );
    let loaded = save::decode(&old).unwrap();
    assert_eq!(loaded.eco.animals, g.eco.animals);
    assert!(save::encode(&loaded).starts_with("OCHRE7"));
    assert!(!save::encode(&loaded).contains("4 9 7 10 0 0"));
}

#[test]
fn egg_tab_mouse_controller_and_world_use() {
    let (mut ui, _) = crate::ui::Ui::new().unwrap();
    let mut g = Game::default();
    g.toggle_creative();
    ui.screen = crate::ui::Screen::Pack;
    ui.reset_pack(&g);
    ui.mx = ui.w / 2. + 290.;
    ui.my = ui.h / 2. - 222.;
    ui.click(&mut g, false, false);
    assert_eq!(ui.page, 7);
    ui.mx = ui.w / 2. + 191.;
    ui.my = ui.h / 2. + 51.;
    ui.click(&mut g, false, false);
    assert_eq!(ui.page, 9);
    ui.pack_nav(&g, 0, -1);
    assert_eq!(ui.focus, 32);
    ui.pack_nav(&g, 0, 1);
    ui.pack_action(&mut g, ui.focus, false, false);
    assert_eq!(g.held(), EGG + 35);
    g.pos = v3(1.5, 170., 1.5);
    g.pitch = -0.61;
    g.yaw = 0.;
    for z in -4..=1 {
        g.world.set(i3(1, 169, z), GRASS);
    }
    let hit = g.aim();
    g.interact(hit);
    assert_eq!(g.eco.animals[0].spec().name, "Cow");
    assert_eq!(g.held(), EGG + 35);
}

#[test]
fn equipped_protection_and_wildlife_response() {
    let mut g = Game::default();
    g.pos = v3(1., 180., 1.);
    let mut a = crate::ecology::Animal::new(1, 8, g.pos - V::Z * 1.6);
    a.alert = 1.;
    g.eco.animals.push(a);
    g.eco.add("Iron", 10);
    g.eco.add("Cloth", 5);
    for b in ARMOUR_START + 4..EGG {
        g.make_gear(b)
    }
    g.tick(Input::default(), 0.001);
    assert_eq!(g.health, 18.);
    g.give(IRON_SPEAR, 1);
    g.select(IRON_SPEAR);
    g.yaw = 0.;
    g.pitch = 0.;
    g.eco.animals[0].pos = (g.eye() - V::Z * 4. - V::Y * 0.65).to_array();
    assert_eq!(g.target(), Some(0));
    g.eco.animals[0].trust = 1;
    assert_eq!(g.target(), None);
    g.eco.animals[0].trust = 0;
    g.select(AXE);
    assert_eq!(g.target(), None);
}

#[test]
fn ledge_drop_is_continuous_and_survives_reload() {
    let mut g = Game::default();
    g.pos = v3(0., 170., 0.);
    g.eco.serial = 1;
    let mut a = crate::ecology::Animal::new(1, 36, v3(0.995, 171., -4.5));
    a.angle = std::f32::consts::FRAC_PI_2;
    g.eco.animals.push(a);
    g.world.set(i3(0, 170, -5), GRASS);
    g.world.set(i3(1, 169, -5), GRASS);
    g.fauna_tick(1. / 30.);
    assert_eq!(g.eco.animals[0].pos[1], 171.);
    assert!(g.eco.animals[0].fall.forward > 0.);
    let mut airborne = 0;
    let mut compressed = false;
    for _ in 0..120 {
        let prev = g.eco.animals[0].pos[1];
        g.animal_physics(1. / 120.);
        let a = &g.eco.animals[0];
        assert!((0. ..0.061).contains(&(prev - a.pos[1])));
        if a.fall.down > 0. {
            airborne += 1;
            assert!(a.pos[1] > 170. && a.pos[1] < 171.);
            if airborne == 15 {
                let mut copy = save::decode(&save::encode(&g)).unwrap();
                assert_eq!(copy.eco.animals[0].fall, a.fall);
                for _ in 0..30 {
                    copy.animal_physics(1. / 120.);
                }
                assert_eq!(copy.eco.animals[0].pos[1], 170.);
                assert!(copy.eco.animals[0].fall.crouch() > 0.);
            }
        }
        compressed |= a.fall.crouch() > 0.5;
    }
    assert!((34..=36).contains(&airborne) && compressed);
    let a = &g.eco.animals[0];
    assert_eq!(a.pos[1], 170.);
    assert_eq!(a.fall.crouch(), 0.);
}

#[test]
fn removing_support_wakes_sleepers_and_sweeps_across_chunk_boundaries() {
    let mut g = Game::default();
    g.pos = v3(0., -13., 0.);
    let p = v3(1.5, -13., -3.5);
    for y in -22..=-13 {
        g.world.set(i3(1, y, -4), AIR);
    }
    g.world.set(i3(1, -23, -4), GRASS);
    g.world.set(i3(1, -14, -4), GRASS);
    for (id, kind) in [(1, 36), (2, 28), (3, 20)] {
        g.eco.animals.push(crate::ecology::Animal::new(id, kind, p));
    }
    g.eco.animals[0].sleeping = true;
    g.animal_physics(0.01);
    assert!(g.eco.animals[0].sleeping);
    g.world.set(i3(1, -14, -4), AIR);
    g.animal_physics(0.1);
    assert!(!g.eco.animals[0].sleeping);
    assert!(g.eco.animals[0].pos[1] < -13.);
    g.animal_physics(1.);
    assert_eq!(g.eco.animals[0].pos[1], -22.);
    assert_eq!(g.eco.animals[0].fall.down, 0.);
    assert_eq!(g.eco.animals[1].point(), p);
    assert_eq!(g.eco.animals[2].point(), p);
}

#[test]
fn mount_and_rider_share_fall_and_landing() {
    let mut g = Game::default();
    g.eco
        .animals
        .push(crate::ecology::Animal::new(1, 40, g.pos));
    g.eco.riding = Some(1);
    g.pos.y += 1.;
    let mut falling = false;
    let mut landed = false;
    for _ in 0..90 {
        g.tick(Input::default(), 1. / 120.);
        let mount = &g.eco.animals[0];
        assert_eq!(mount.point(), g.pos);
        assert_eq!(mount.fall, g.pose.fall);
        falling |= mount.fall.air() > 0.6;
        landed |= mount.fall.crouch() > 0.5;
    }
    assert!(falling && landed);
}

#[test]
fn canyon_shader_defaults_on_and_pause_choice_persists() {
    let (mut ui, _) = crate::ui::Ui::new().unwrap();
    let mut g = Game::default();
    assert!(g.enhanced_lighting);
    ui.screen = crate::ui::Screen::Pause;
    ui.mx = ui.w * 0.074 + 700.;
    ui.my = ui.h * 0.5 + 118.;
    ui.click(&mut g, false, false);
    assert!(!g.enhanced_lighting);
    let s = save::encode(&g);
    assert!(!save::decode(&s).unwrap().enhanced_lighting);
    let old = s.replace("\"classic_lighting\":true,", "");
    assert!(save::decode(&old).unwrap().enhanced_lighting);
}

#[test]
fn shear_bighorn_at_ground_level_and_resume_after_regrowth() {
    let mut g = Game::default();
    g.pos = v3(0.5, 170., 0.5);
    g.yaw = 0.;
    g.pitch = -0.34;
    g.give(SHEARS, 1);
    g.select(SHEARS);
    let mut a = crate::ecology::Animal::new(1, 1, v3(0.5, 170., -2.));
    assert_eq!(a.spec().name, "Bighorn sheep");
    a.angle = 0.;
    g.eco.animals.push(a);
    g.eco.serial = 1;
    let h = g.aim();
    g.interact(h);
    assert_eq!(g.eco.count("Wool"), 2);
    assert_eq!(g.eco.animals[0].regrow, 75.);
    assert_eq!(g.eco.animals[0].health, 1.);
    g.interact(h);
    assert_eq!(g.remaining(SHEARS), mat(SHEARS).uses - 1);
    assert_eq!(g.eco.count("Wool"), 2);
    let mut g = save::decode(&save::encode(&g)).unwrap();
    g.eco.animals[0].regrow = 0.01;
    g.fauna_tick(0.05);
    g.interact(h);
    assert_eq!(g.eco.count("Wool"), 4);
}

#[test]
fn shears_reach_visible_head_and_respect_walls_and_lambs() {
    let mut g = Game::default();
    g.pos = v3(0.5, 170., 0.5);
    g.yaw = 0.;
    g.pitch = -0.33;
    g.give(SHEARS, 1);
    g.select(SHEARS);
    let mut a = crate::ecology::Animal::new(1, 36, v3(-0.19, 170., -2.));
    a.angle = std::f32::consts::FRAC_PI_2;
    g.eco.animals.push(a);
    g.third = true;
    g.frame_camera();
    let (_, dist) = g.sheep_target().unwrap();
    let aim = g.eye() + g.view() * dist;
    assert!((aim - g.pose.camera).normalize().dot(g.pose.dir) > 0.999);
    let wall = i3(0, 171, -1);
    g.world.set(wall, BRICKS);
    assert!(g.sheep_target().is_none());
    g.interact(Hit::default());
    assert_eq!(g.eco.count("Wool"), 0);
    g.world.set(wall, AIR);
    assert!(g.primary(0.));
    assert_eq!(g.eco.count("Wool"), 2);
    let mut lamb = crate::ecology::Animal::new(2, 36, v3(0.5, 170., -1.));
    lamb.age = 20.;
    g.eco.animals.push(lamb);
    g.pitch = -0.71;
    assert!(g.primary(0.));
    assert!(g.message.contains("Lamb"));
    assert_eq!(g.eco.animals[1].regrow, 0.);
    assert_eq!(g.remaining(SHEARS), mat(SHEARS).uses - 1);
    g.eco.animals[1].kind = 35;
    assert!(g.sheep_target().is_none());
}

#[test]
fn village_and_landmark_coverage_with_safe_visits() {
    use crate::climate::{BIOMES, Biome::River, local};
    use crate::sites::{Kind::Village, SITES};
    for region in BIOMES {
        assert!(
            SITES.iter().any(|s| s.kind != Village && s.biome == region),
            "{region:?}"
        );
        if region != River && region.band() != "Cave" {
            assert!(
                SITES.iter().any(|s| s.kind == Village && s.biome == region),
                "{region:?}"
            );
        }
    }
    let mut g = Game::default();
    g.toggle_creative();
    for (i, s) in SITES.iter().enumerate() {
        assert_eq!(local(s.p, 0).0, s.biome, "{}", s.name);
        g.place_action(i, true);
        assert!(
            g.pos.distance(s.p.as_vec3()) < 10. && g.flying && !g.blocked(g.pos),
            "{} {}",
            s.name,
            g.message
        );
        assert!(solid(g.world.at(g.feet() - I::Y)));
        if s.kind == Village {
            assert_eq!(g.residents.len(), 3, "{}", s.name);
            for r in &g.residents {
                assert_eq!(r.town.p, s.p);
                assert!(crate::avatar::Outfit(r.outfit()).valid());
            }
            for d in [-I::X, I::X, -I::Z] {
                let door = s.p + d * 5;
                assert_eq!(g.world.at(door), AIR);
                assert_eq!(g.world.at(door + I::Y), AIR);
                assert_eq!(g.world.at(door - I::Y), PLANKS);
            }
        }
    }
}
#[test]
fn resident_trade_uses_real_inventory_and_requires_line_of_sight() {
    let mut g = Game::default();
    let center = crate::sites::SITES[0].p.as_vec3() + v3(0.5, 0., 0.5);
    g.pos = center + v3(3., 0., 6.4);
    g.yaw = 0.;
    g.pitch = -0.28;
    g.tick_residents(0.);
    assert_eq!(g.resident_target(), Some(1));
    let before = g.quantity(STEW);
    g.interact(Hit::default());
    assert_eq!(g.quantity(STEW), before);
    g.give(BARLEY, 3);
    let wall = cell(g.pos - V::Z + V::Y);
    g.world.set(wall, BRICKS);
    assert_eq!(g.resident_target(), None);
    g.world.set(wall, AIR);
    g.toggle_creative();
    g.interact(Hit::default());
    assert_eq!(g.quantity(BARLEY), 3);
    g.toggle_creative();
    g.interact(Hit::default());
    assert_eq!(g.quantity(BARLEY), 0);
    assert_eq!(g.quantity(STEW), before + 1);
    assert!(g.layout_valid());
    let mut copy = save::decode(&save::encode(&g)).unwrap();
    copy.tick_residents(0.);
    assert_eq!(copy.residents.len(), 3);
    assert_eq!(copy.quantity(STEW), before + 1);
}

#[test]
fn villager_paths_and_edits_survive_reloading_across_cubes() {
    let mut g = Game::default();
    let town = crate::sites::SITES[0].p;
    g.pos = town.as_vec3() + V::Y * 10.;
    g.tick_residents(0.);
    let start = g.residents[0].pos;
    g.world.set(town + i3(-5, 0, 4), BRICKS);
    for _ in 0..720 {
        g.tick_residents(1. / 120.);
    }
    assert!(g.residents[0].pos.x < start.x + 0.3);
    g.world.set(town + i3(-5, 0, 4), AIR);
    g.eco.clock = 480.;
    for _ in 0..2400 {
        g.tick_residents(1. / 120.);
    }
    for r in &g.residents {
        assert!(
            r.pos.distance(town.as_vec3()) > 6.,
            "{} did not get home {:?}",
            r.name(),
            r.pos
        );
    }
    let left = town + i3(-11, 0, 0);
    let right = town + i3(11, 0, 0);
    assert_ne!(cube(left), cube(right));
    assert_eq!(g.world.at(left), BRICKS);
    g.world.set(left, AIR);
    g.world.set(right, PLANKS);
    let mut copy = save::decode(&save::encode(&g)).unwrap();
    assert_eq!(copy.world.at(right), PLANKS);
    assert_eq!(copy.world.at(left), AIR);
    assert_eq!(copy.world.at(town + I::Y * 4), CLAY);
}

#[test]
fn places_tab_mouse_locate_and_visit() {
    let (mut u, _) = crate::ui::Ui::new().unwrap();
    let mut g = Game::default();
    u.screen = crate::ui::Screen::Fieldwork;
    u.mx = u.w * 0.5 + 397.;
    u.my = u.h * 0.5 - 225.;
    u.click(&mut g, false, false);
    assert_eq!(u.field_tab, 8);
    let start = g.pos;
    u.mx = u.w * 0.5 + 80.;
    u.my = u.h * 0.5 + 222.;
    u.click(&mut g, false, false);
    assert!(g.message.contains("Clover Bend"));
    u.mx += 223.;
    u.click(&mut g, false, false);
    assert_eq!(g.pos, start);
    g.toggle_creative();
    u.click(&mut g, false, false);
    assert_eq!(g.residents.len(), 3);
    assert_eq!(crate::sites::nearby(g.pos).unwrap().name, "Clover Bend");
}
