mod avatar;
mod climate;
mod content;
mod ecology;
mod equipment;
mod fluid;
mod forest;
mod game;
mod garden;
mod ids;
mod inventory;
mod mesh;
mod platform;
mod render;
mod save;
mod sites;
#[cfg(test)]
mod tests;
mod ui;
mod workshop;
mod world;

use anyhow::{Context, Result, ensure};
use game::{Game, Hit};
use ids::*;
use platform::{Controls, Window};
use render::Renderer;
use std::{
    env, fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use ui::{Screen::*, Ui};
use world::*;

fn root() -> Result<PathBuf> {
    let exe = env::current_exe()?;
    for path in exe
        .ancestors()
        .skip(1)
        .take(3)
        .chain([Path::new(env!("CARGO_MANIFEST_DIR"))])
    {
        if path.join("mods/ochre/content.json").is_file() {
            return Ok(path.to_owned());
        }
    }
    anyhow::bail!("Could not find mods/ochre beside the game")
}
fn save_path() -> Result<PathBuf> {
    let folder = if let Some(dir) = env::var_os("XDG_DATA_HOME").filter(|p| !p.is_empty()) {
        PathBuf::from(dir)
    } else {
        PathBuf::from(env::var_os("HOME").context("Missing HOME")?).join(".local/share")
    };
    Ok(folder.join("OchreReach/Overlook/world.ochre"))
}
// Capture the simulated motion at 24 fps. Never touch the live world.
fn motion_test(instance: &wgpu::Instance, root: &Path, dir: &Path) -> Result<()> {
    fs::create_dir_all(dir)?;
    let (mut u, font) = Ui::new()?;
    let mut r = Renderer::new(instance, None, root, &font)?;
    u.resize(1280, 800);
    u.screen = Play;
    u.hidden = true;
    let mut g = Game::default();
    for (name, clock, enabled) in [
        ("classic", 0., false),
        ("sunrise", 0., true),
        ("noon", 210., true),
        ("dusk", 419., true),
        ("moonlight", 513., true),
    ] {
        g.enhanced_lighting = enabled;
        g.eco.clock = clock;
        u.draw(&mut g);
        r.capture(&mut g, u.size(), &u.batch, &dir.join(format!("{name}.ppm")))?;
    }
    g.eco.clock = 188.;
    g.pos = v3(17.12, 10., 2.21);
    g.yaw = 0.;
    g.pitch = -0.19;
    for z in -4..=2 {
        for x in 12..=22 {
            let ground = if x < 17 && z < 1 { 10 } else { 9 };
            g.world.set(i3(x, ground, z), GRASS);
            for y in ground + 1..=14 {
                g.world.set(i3(x, y, z), AIR);
            }
        }
    }
    let mut sheep = ecology::Animal::new(1, 36, v3(16.46, 11., -1.22));
    sheep.angle = 1.19;
    g.eco.animals.push(sheep);
    g.eco.serial = 1;
    let mut air = 0;
    let mut land = false;
    for frame in 0..36 {
        let a = &g.eco.animals[0];
        if a.fall.down > 0. {
            air += 1
        }
        land |= a.fall.crouch() > 0.5;
        u.draw(&mut g);
        r.capture(
            &mut g,
            u.size(),
            &u.batch,
            &dir.join(format!("drop-{frame:02}.ppm")),
        )?;
        for _ in 0..5 {
            g.ecology_tick(1. / 120.);
            g.eco.animals.truncate(1);
        }
    }
    ensure!(
        air >= 6 && land && g.eco.animals[0].pos[1] == 10.,
        "Expected a continuous one-block drop and recovery"
    );
    println!("PASS ledge descent ({air} airborne frames), recovery and lighting presets");
    Ok(())
}
fn sites_test(instance: &wgpu::Instance, root: &Path, dir: &Path) -> Result<()> {
    fs::create_dir_all(dir)?;
    let (mut u, font) = Ui::new()?;
    let mut r = Renderer::new(instance, None, root, &font)?;
    u.resize(1280, 800);
    let mut g = Game::default();
    g.toggle_creative();
    for (i, name) in [
        (0, "village"),
        (1, "reedhaven"),
        (4, "ochre-steps"),
        (8, "pinecross"),
        (12, "frostwatch"),
        (13, "crossing"),
        (16, "mill"),
        (30, "vault"),
    ] {
        r.scene = mesh::Scene::new();
        g.place_action(i, true);
        let s = sites::SITES[i];
        ensure!(
            g.pos.distance(s.p.as_vec3()) < 10.,
            "No arrival at {}",
            s.name
        );
        u.screen = Play;
        u.hidden = true;
        g.eco.clock = 145.;
        let center = s.p.as_vec3() + v3(0.5, 0., 0.5);
        if i < 13 {
            g.pos = center + v3(4., 13., 17.);
            g.yaw = -0.23;
            g.pitch = -0.58;
        } else if i == 13 {
            g.pos = center + v3(4., 6., 16.);
            g.yaw = -0.2;
            g.pitch = -0.38;
        } else if i == 16 {
            g.pos = center + v3(5., 3., 14.);
            g.yaw = -0.36;
            g.pitch = 0.04;
        }
        u.draw(&mut g);
        r.capture(&mut g, u.size(), &u.batch, &dir.join(format!("{name}.ppm")))?;
        if i == 0 {
            u.hidden = false;
            u.screen = Fieldwork;
            u.field_tab = 8;
            g.ttl = 0.;
            u.draw(&mut g);
            r.capture(&mut g, u.size(), &u.batch, &dir.join("places.ppm"))?;
            u.screen = Play;
            g.toggle_creative();
            g.pos = center + v3(3., 0.002, 6.35);
            g.yaw = 0.;
            g.pitch = -0.24;
            g.ttl = 0.;
            g.tick_residents(0.);
            ensure!(g.resident_target().is_some());
            u.draw(&mut g);
            r.capture(&mut g, u.size(), &u.batch, &dir.join("villager.ppm"))?;
            g.toggle_creative();
        }
    }
    println!("PASS village, villager, field guide and landmark renders");
    Ok(())
}
fn smoke(instance: &wgpu::Instance, root: &Path, dir: &Path) -> Result<()> {
    fs::create_dir_all(dir)?;
    let win = Window::new(true)?;
    let (mut u, font) = Ui::new()?;
    let mut controls = Controls::new(&win, &mut u);
    let mut r = Renderer::new(instance, None, root, &font)?;
    u.resize(1280, 800);
    let mut g = Game::default();
    let shot = |name: &str, r: &mut Renderer, u: &mut Ui, g: &mut Game| -> Result<()> {
        u.draw(g);
        r.capture(g, u.size(), &u.batch, &dir.join(format!("{name}.ppm")))
    };
    shot("title", &mut r, &mut u, &mut g)?;
    platform::verify_controller(&mut controls, &mut u, &mut g)?;
    println!(
        "PASS virtual controller, crafting, movement, mining, building, shearing, village travel and trade, disconnect"
    );
    controls.sound(&mut g);
    let start = i3(17, 9, 2);
    r.scene
        .stream(&r.device, &mut g.world, v3(-36., -220., -34.), true);
    ensure!(!g.world.loaded.contains_key(&cube(start)));
    let eye = g.eye();
    r.scene.stream(&r.device, &mut g.world, eye, true);
    ensure!(g.world.at(start) == PLANKS);
    let mut g = Game::default();
    r.scene = mesh::Scene::new();
    u.reset_pack(&g);
    for (name, s) in [
        ("overlook", Play),
        ("journal", Journal),
        ("pack", Pack),
        ("craft", Pack),
        ("section", Play),
    ] {
        u.screen = s;
        u.craft = name == "craft";
        u.section = name == "section";
        shot(name, &mut r, &mut u, &mut g)?;
    }
    u.section = false;
    u.screen = Play;
    u.pad = false;
    g.grounded = true;
    g.outfit.0[9] = 0;
    g.outfit.0[10..].fill(3);
    shot("steel", &mut r, &mut u, &mut g)?;
    u.screen = Wardrobe;
    shot("armour", &mut r, &mut u, &mut g)?;
    u.screen = Play;
    g.third = true;
    shot("armoured", &mut r, &mut u, &mut g)?;
    save::write(&dir.join("equipment.ochre"), &g)?;
    g.third = false;
    g.pitch = -1.44;
    shot("boots", &mut r, &mut u, &mut g)?;
    g.pitch = -0.16;
    g.outfit.0[10..].fill(2);
    for (name, item) in [("axe", AXE), ("planks", PLANKS), ("radish", RADISH)] {
        g.select(item);
        shot(name, &mut r, &mut u, &mut g)?;
    }
    g.select(AXE);
    g.guarding = true;
    g.pose.guard = 1.;
    shot("guard", &mut r, &mut u, &mut g)?;
    let resident = g.world;
    let mut g = Game::default();
    g.world = resident;
    u.pad = true;
    g.yaw = 0.;
    g.pitch = -0.37;
    for i in -2..=2 {
        for j in -4..=-2 {
            let p = i3(17 + i, 9, 2 + j);
            g.world.set(p, GRASS);
            g.world.set(p + I::Y, AIR);
            let mut h = Hit {
                pos: p,
                normal: I::Y,
                id: GRASS,
            };
            g.select(HOE);
            g.interact(h);
            let seed = if i < 0 { RADISHSEED } else { BARLEYSEED };
            g.give(seed, 1);
            g.select(seed);
            h.id = FIELD;
            g.interact(h)
        }
    }
    ensure!(g.plots.len() == 15);
    g.grow(92.);
    g.ttl = 0.;
    shot("farm", &mut r, &mut u, &mut g)?;
    g.pitch = -0.14;
    u.screen = Wardrobe;
    u.pad = false;
    shot("wardrobe", &mut r, &mut u, &mut g)?;
    g.outfit.0 = [1, 3, 2, 1, 3, 2, 2, 2, 2, 1, 0, 0, 0, 0];
    g.pose.walking = true;
    shot("style", &mut r, &mut u, &mut g)?;
    u.screen = Play;
    g.third = true;
    g.grounded = true;
    g.pose.stride = 0.9;
    g.pose.phase = 0.83;
    g.select(WOODPICK);
    shot("third", &mut r, &mut u, &mut g)?;
    save::write(&dir.join("farm.ochre"), &g)?;
    let mut g = Game::default();
    r.scene = mesh::Scene::new();
    g.yaw = 0.;
    g.pitch = -0.28;
    for z in -6..=2 {
        for x in 12..=21 {
            let p = i3(x, 9, z);
            g.world.set(p, GRASS);
            for j in 1..=5 {
                g.world.set(p + I::Y * j, AIR)
            }
        }
    }
    for (i, x) in [18, 19].into_iter().enumerate() {
        let p = i3(x, 10, -1);
        g.shop.sites[i] = Some(p.to_array());
        g.shop.built[i] = true;
        g.world.set(p, HEARTH + i);
    }
    g.give(BARLEY, 1);
    g.gather(ORE);
    for i in [1, 2, 3] {
        g.work(1, i)
    }
    for i in [3, 4, 6] {
        g.work(2, i)
    }
    g.production(2.);
    for y in 10..=11 {
        g.world.set(i3(15, y, -3), BRICKS)
    }
    g.world.set(i3(15, 12, -3), WATER);
    for j in 0..=8 {
        g.world.set(i3(16, 9, -5 + j), AIR);
        g.world.set(i3(16, 8, -5 + j), BRICKS);
    }
    // Fluid ticks only run on resident chunks. Prime both sides of the seam.
    for x in [15, 16] {
        for z in [-1, 0] {
            g.world.at(i3(x, 9, z));
        }
    }
    for _ in 0..32 {
        g.world.flow(0.13)
    }
    g.ttl = 0.;
    ensure!(
        water(g.world.at(i3(16, 9, -3))),
        "The waterfall did not fill the channel"
    );
    shot("water", &mut r, &mut u, &mut g)?;
    u.screen = Workshop;
    for (i, name) in ["garden", "kitchen", "foundry", "casting"]
        .iter()
        .enumerate()
    {
        u.tab = i;
        shot(name, &mut r, &mut u, &mut g)?;
    }
    let resident = g.world;
    let mut g = Game::default();
    g.world = resident;
    u.screen = Play;
    u.pad = false;
    g.yaw = 0.;
    g.pitch = -0.32;
    for z in -7..=2 {
        for x in 10..=23 {
            let p = i3(x, 9, z);
            g.world.set(p, GRASS);
            for j in 1..=6 {
                g.world.set(p + I::Y * j, AIR)
            }
        }
    }
    g.toggle_creative();
    g.select(SHEARS);
    let mut ram = ecology::Animal::new(1, 1, g.pos - V::Z * 2.5);
    ram.angle = 1.13;
    g.eco.animals.push(ram);
    g.ttl = 0.;
    shot("shears", &mut r, &mut u, &mut g)?;
    let hit = g.aim();
    g.interact(hit);
    ensure!(g.eco.animals[0].regrow == 75.);
    shot("shorn", &mut r, &mut u, &mut g)?;
    g.toggle_creative();
    g.ttl = 0.;
    u.hidden = true;
    for (name, kinds) in [
        ("grazers", [0, 1, 9]),
        ("pasture", [35, 36, 38]),
        ("horses", [40, 41, 37]),
        ("pond", [43, 42, 38]),
        ("wildlife", [14, 8, 7]),
    ] {
        g.eco.animals.clear();
        for (i, kind) in kinds.into_iter().enumerate() {
            let mut a = ecology::Animal::new(
                1 + 2 * i as u32,
                kind,
                if name == "wildlife" {
                    v3([14.89, 17.5, 20.25][i], 10., [-1.58, -1.96, -1.67][i])
                } else if name == "pond" {
                    v3([16.52, 17.67, 18.52][i], 10., [0.70, 0.81, 0.97][i])
                } else {
                    v3(
                        [15.84, 18.72, 17.34][i],
                        10.,
                        [-0.77, -0.58, if name == "horses" { 0.28 } else { 0.79 }][i],
                    )
                },
            );
            a.angle = [1.11, -0.90, -0.86][i];
            a.stride = 0.19;
            a.step = i as f32 * 0.9;
            g.eco.animals.push(a);
        }
        g.pitch = match name {
            "pond" => -0.65,
            "wildlife" => -0.11,
            "horses" => -0.172,
            _ => -0.32,
        };
        shot(name, &mut r, &mut u, &mut g)?;
    }
    g.eco.animals.clear();
    g.pitch = -0.32;
    for x in 14..=17 {
        for z in -4..=0 {
            let p = i3(x, 9, z);
            let mut bed = ecology::Bed::new(p, 3);
            bed.liner = Some(1);
            bed.moisture = 100.;
            g.eco.beds.push(bed);
            g.world.set(p, PADDY);
            let id = if x == 14 {
                6
            } else if x == 15 {
                5
            } else {
                4
            };
            g.eco.seeds[id] += 1;
            g.sow(p, id)
        }
    }
    g.grow(120.);
    for i in 0..12 {
        g.world
            .set(i3(19 + i % 3, 10, -4 + i / 3), BLOOM + i as usize)
    }
    for (i, (kind, x, z)) in [
        (36, 18.8, -0.4),
        (38, 19.15, 0.71),
        (28, 16.2, -0.2),
        (27, 17.7, -0.6),
        (35, 18.3, -3.65),
    ]
    .into_iter()
    .enumerate()
    {
        let mut a = ecology::Animal::new(
            i as u32 + 1,
            kind,
            v3(x, if kind == 28 || kind == 27 { 11.2 } else { 10. }, z),
        );
        a.angle = -0.62;
        g.eco.animals.push(a);
    }
    g.eco.serial = 5;
    g.ttl = 0.;
    g.select(HOE);
    u.hidden = true;
    shot("ecology", &mut r, &mut u, &mut g)?;
    g.eco.clock = 520.;
    shot("night", &mut r, &mut u, &mut g)?;
    g.eco.clock = 0.;
    u.hidden = false;
    g.eco.animals[0].health = 0.72;
    shot("labels", &mut r, &mut u, &mut g)?;
    u.screen = Fieldwork;
    for (tab, focus, name) in [
        (0, 7, "beds"),
        (1, 4, "rice"),
        (3, 0, "flowers"),
        (4, 5, "minerals"),
        (5, 0, "herds"),
    ] {
        u.focus = focus;
        u.field_tab = tab;
        shot(name, &mut r, &mut u, &mut g)?;
    }
    save::write(&dir.join("ecology.ochre"), &g)?;
    g.toggle_creative();
    u.screen = Pack;
    u.reset_pack(&g);
    g.ttl = 0.;
    for (i, name) in [
        "creative",
        "earth-pack",
        "forest-pack",
        "flower-pack",
        "geology-pack",
        "toolbox",
        "dress",
        "eggs",
        "eggs-small",
        "eggs-farm",
    ]
    .into_iter()
    .enumerate()
    {
        u.page = i;
        u.focus = 0;
        shot(name, &mut r, &mut u, &mut g)?;
    }
    u.pack_action(&mut g, 0, false, false);
    ensure!(g.held() == EGG + 35);
    u.screen = Play;
    shot("creative-hud", &mut r, &mut u, &mut g)?;
    save::write(&dir.join("creative.ochre"), &g)?;
    g.toggle_creative();
    g.ttl = 0.;
    u.screen = Play;
    g.pitch = -0.06;
    g.yaw = 0.;
    g.select(WOODPICK);
    let p = cell(g.eye() + g.view() * 2.9);
    g.world.set(p, SUPAI);
    let h = g.aim();
    ensure!(h.id == SUPAI);
    g.dig(h, g.mining_time(h.id, g.held()) * 0.78);
    g.tick_chips(0.09);
    shot("cracks", &mut r, &mut u, &mut g)?;
    g.dig(h, 2.);
    for _ in 0..13 {
        g.tick_chips(0.01);
    }
    shot("debris", &mut r, &mut u, &mut g)?;
    g.shop.ingots[2] = 4;
    g.eco.add("Iron", 12);
    g.eco.add("Wool", 6);
    g.make_gear(BRONZE_SWORD);
    for i in 4..8 {
        g.make_gear(ARMOUR_START + i)
    }
    ensure!(g.defence() == 50 && g.held() == BRONZE_SWORD);
    g.ttl = 0.;
    u.screen = Pack;
    u.reset_pack(&g);
    u.craft = true;
    u.page = 1;
    u.focus = 5;
    shot("gear", &mut r, &mut u, &mut g)?;
    u.page = 2;
    shot("protection", &mut r, &mut u, &mut g)?;
    u.screen = Play;
    shot("sword", &mut r, &mut u, &mut g)?;
    g.third = true;
    shot("iron", &mut r, &mut u, &mut g)?;
    save::write(&dir.join("gear.ochre"), &g)?;
    println!("PASS vertical eviction, field guide, animal rigs, paddies, crops and stations");
    let mut g = Game::default();
    r.scene = mesh::Scene::new();
    g.toggle_creative();
    g.toggle_step();
    u.screen = Fieldwork;
    u.field_tab = 7;
    u.focus = 13;
    u.hidden = false;
    g.ttl = 0.;
    shot("biomes", &mut r, &mut u, &mut g)?;
    u.screen = Play;
    u.hidden = true;
    for (i, name) in [
        (14, "dripstone"),
        (15, "grotto"),
        (17, "quartz"),
        (2, "flats"),
        (10, "aspen"),
        (11, "subalpine"),
        (13, "peaks"),
    ] {
        g.survey_action(i, true);
        ensure!(climate::local(g.feet(), 0).0 == climate::BIOMES[i] && !g.blocked(g.pos));
        g.ttl = 0.;
        shot(name, &mut r, &mut u, &mut g)?;
        if i == 10 {
            g.pos.y += 9.;
            g.yaw = 1.3;
            g.pitch = -0.26;
            shot("canopy", &mut r, &mut u, &mut g)?;
        }
        if i == 13 {
            g.pos = v3(78., 115., -64.);
            g.yaw = 0.98;
            g.pitch = -0.22;
            shot("ridge", &mut r, &mut u, &mut g)?;
        }
    }
    g.select(LOG + 4);
    save::write(&dir.join("biomes.ochre"), &g)?;
    println!("PASS biome visits, mountain and cave rendering");
    Ok(())
}
fn run() -> Result<()> {
    let root = root()?;
    content::init(&root)?;
    ecology::init(&root)?;
    let args: Vec<_> = env::args().collect();
    if args.get(1).map(String::as_str) == Some("--verify-save") {
        let input = args.get(2).context("Provide a save file")?;
        let g = save::decode(&fs::read_to_string(input)?)?;
        let encoded = save::encode(&g);
        let copy = save::decode(&encoded)?;
        ensure!(
            copy.pos == g.pos
                && copy.kit == g.kit
                && copy.auto_step == g.auto_step
                && copy.enhanced_lighting == g.enhanced_lighting
                && copy.bar == g.bar
                && copy.pack == g.pack
                && copy.bag == g.bag
                && copy.world.edits == g.world.edits
                && copy.durability == g.durability
                && copy.shop == g.shop
                && copy.eco == g.eco
                && copy.plots.len() == g.plots.len()
                && g.plots
                    .iter()
                    .all(|(p, t)| copy.plots.get(p).is_some_and(|other| (
                        t.seed, t.strain, t.age, t.wet
                    ) == (
                        other.seed,
                        other.strain,
                        other.age,
                        other.wet
                    )))
                && copy.outfit == g.outfit
                && copy.third == g.third
        );
        if let Some(out) = args.get(3) {
            ensure!(!Path::new(out).exists(), "Output already exists");
            fs::write(out, encoded)?;
        }
        println!(
            "PASS save round trip, {} edited chunks, {} crops",
            g.world.edits.len(),
            g.plots.len()
        );
        return Ok(());
    }
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    if args.get(1).map(String::as_str) == Some("--sites-test") {
        return sites_test(
            &instance,
            &root,
            Path::new(args.get(2).context("Provide a capture directory")?),
        );
    }
    if args.get(1).map(String::as_str) == Some("--motion-test") {
        return motion_test(
            &instance,
            &root,
            Path::new(args.get(2).context("Provide a capture directory")?),
        );
    }
    if args.get(1).map(String::as_str) == Some("--smoke") {
        return smoke(
            &instance,
            &root,
            Path::new(args.get(2).context("Provide a capture directory")?),
        );
    }
    let verify = args.get(1).map(String::as_str) == Some("--window-test");
    let win = Window::new(false)?;
    let surface = win.surface(&instance)?;
    let (mut ui, font) = Ui::new()?;
    let mut renderer = Renderer::new(&instance, Some(&surface), &root, &font)?;
    let mut input = Controls::new(&win, &mut ui);
    let path = save_path()?;
    let mut game = if !verify && path.try_exists()? {
        let raw = fs::read_to_string(&path)?;
        ui.resumed = true;
        let mut g = save::decode(&raw).with_context(|| {
            format!(
                "Cannot load {}. The file has been preserved.",
                path.display()
            )
        })?;
        if raw.starts_with("OCHRE1") {
            g.note("Starter tools and seeds added to your pack")
        }
        g
    } else {
        Game::default()
    };
    let mut old_size = (0, 0);
    let mut last = Instant::now();
    let mut t = 0.;
    let mut since_save = 0.;
    let mut frames = 0;
    while input.running {
        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f32().min(0.085);
        last = now;
        t += dt;
        let (w, h) = win.size();
        ui.resize(w, h);
        input.pump(&mut game, &mut ui);
        if !input.running {
            break;
        }
        if verify && frames == 2 {
            ui.screen = Play;
        }
        input.simulate(&mut game, &mut ui, dt);
        input.sound(&mut game);
        if ui.screen == Play {
            since_save += dt
        }
        if !verify && input.started && (input.save || since_save >= 15.) {
            if let Err(e) = save::write(&path, &game) {
                eprintln!("{e:#}");
                game.note("Save failed. Check available disk space.")
            }
            input.save = false;
            since_save = 0.;
        }
        if (w, h) != old_size {
            renderer.configure(&surface, w, h);
            old_size = (w, h)
        }
        use wgpu::CurrentSurfaceTexture::*;
        let frame = match surface.get_current_texture() {
            Success(f) => f,
            Suboptimal(f) => {
                old_size = (0, 0);
                f
            }
            Outdated => {
                old_size = (0, 0);
                continue;
            }
            Timeout | Occluded => {
                std::thread::sleep(Duration::from_millis(40));
                continue;
            }
            Lost | Validation => anyhow::bail!("Lost the Vulkan window surface"),
        };
        ui.draw(&mut game);
        renderer.draw(
            &mut game,
            &frame.texture,
            t,
            frames == 0,
            ui.size(),
            &ui.batch,
        );
        renderer.queue.present(frame);
        frames += 1;
        if verify && frames >= 6 {
            println!("PASS window presentation at {w} x {h}");
            break;
        }
        if ui.screen != Play {
            std::thread::sleep(Duration::from_millis(33).saturating_sub(now.elapsed()))
        }
    }
    if input.started && !verify {
        save::write(&path, &game)?
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("Ochre Reach: {e:#}");
        std::process::exit(1)
    }
}
