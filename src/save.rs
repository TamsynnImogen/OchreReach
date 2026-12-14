// Preserve old inventory IDs and append versioned player and station state after the edits.
use crate::{content::*, game::*, ids::*, world::*};
use anyhow::{Context, Result, ensure};
use std::{fmt::Write, fs, io::Write as IoWrite, path::Path};

// Retain the original ten-slot outfit on disk. Previous OCHRE3 readers
// ignore extra named fields, and old saves default to no armour.
#[derive(serde::Serialize, serde::Deserialize)]
struct Extras {
    #[serde(flatten)]
    workshop: crate::workshop::Workshop,
    #[serde(default)]
    armour: [usize; 4],
    #[serde(default)]
    ecology: crate::ecology::Ecology,
    #[serde(default)]
    pack: Option<crate::inventory::Pack>,
    #[serde(default)]
    auto_step: bool,
    #[serde(default)]
    classic_lighting: bool,
    #[serde(default)]
    kit: crate::equipment::Equipment,
}
pub fn encode(g: &Game) -> String {
    let p = g.pos;
    let mut s = format!(
        "OCHRE7\n{} {} {} {} {} {} {} {}\n",
        p.x, p.y, p.z, g.yaw, g.pitch, g.samples, g.slot, g.flying as u8
    );
    for n in g.bag {
        write!(s, "{n} ").unwrap()
    }
    for n in g.bar {
        write!(s, "{n} ").unwrap()
    }
    writeln!(
        s,
        "\n{} {} {} {} {}",
        g.health, g.hunger, g.saturation, 0, 0
    )
    .unwrap();
    for n in g.durability {
        write!(s, "{n} ").unwrap()
    }
    writeln!(s, "\n{}", g.plots.len()).unwrap();
    for (p, t) in &g.plots {
        writeln!(
            s,
            "{} {} {} {} {} {} {}",
            p.x,
            p.y,
            p.z,
            t.seed,
            t.age,
            t.wet as u8,
            serde_json::to_string(&t.strain).unwrap()
        )
        .unwrap()
    }
    // Keep the legacy encounter count for the fixed header.
    s.push_str("0\n");
    for (k, edits) in &g.world.edits {
        for (i, b) in edits {
            writeln!(s, "{} {} {} {i} {b}", k.x, k.y, k.z).unwrap()
        }
    }
    s.push_str("end\n");
    writeln!(
        s,
        "{}",
        serde_json::to_string(&(
            &g.outfit.0[..10],
            g.third,
            Extras {
                workshop: g.shop.clone(),
                ecology: g.eco.clone(),
                pack: Some(g.pack.clone()),
                auto_step: g.auto_step,
                classic_lighting: !g.enhanced_lighting,
                kit: g.kit.clone(),
                armour: g.outfit.0[10..].try_into().unwrap()
            }
        ))
        .unwrap()
    )
    .unwrap();
    s
}
pub fn decode(s: &str) -> Result<Game> {
    let mut it = s.split_whitespace();
    macro_rules! read {
        ($t:ty) => {
            it.next().context("Truncated world")?.parse::<$t>()?
        };
    }
    macro_rules! number {
        () => {{
            let n = read!(f32);
            ensure!(n.is_finite(), "Nonfinite value");
            n
        }};
    }
    macro_rules! flag {
        () => {{
            let n = read!(u8);
            ensure!(n <= 1, "Invalid flag");
            n == 1
        }};
    }
    let version = it.next();
    ensure!(
        matches!(
            version,
            Some("OCHRE1" | "OCHRE2" | "OCHRE3" | "OCHRE4" | "OCHRE5" | "OCHRE6" | "OCHRE7")
        ),
        "Unknown save format"
    );
    let nature = matches!(version, Some("OCHRE6" | "OCHRE7"));
    let slots = nature || version == Some("OCHRE5");
    let ecology = slots || version == Some("OCHRE4");
    let current = ecology || version == Some("OCHRE3");
    let legacy = version == Some("OCHRE1");
    let limit = if legacy { WOODPICK } else { FIELD };
    let mut g = Game::default();
    if current {
        let (_, payload) = s.split_once("\nend\n").context("Missing homestead data")?;
        let (clothes, third, extras): ([usize; 10], bool, Extras) = serde_json::from_str(payload)?;
        g.outfit.0[..10].copy_from_slice(&clothes);
        g.outfit.0[10..].copy_from_slice(&extras.armour);
        g.third = third;
        g.shop = extras.workshop;
        g.eco = extras.ecology;
        g.auto_step = extras.auto_step;
        g.enhanced_lighting = !extras.classic_lighting;
        g.kit = extras.kit;
        ensure!(g.kit.valid(), "Invalid equipment");
        if !nature && g.eco.stock.len() == SEEDLING - SOIL {
            g.eco.stock.resize(SPIRE - SOIL, 0);
        }
        if slots {
            g.pack = extras.pack.context("Missing backpack")?;
        }
        ensure!(g.eco.valid(), "Invalid ecology state");
        ensure!(
            g.outfit.valid() && g.shop.valid(),
            "Invalid outfit or workshop"
        );
    }
    g.pos = v3(number!(), number!(), number!());
    g.yaw = number!();
    g.pitch = number!();
    g.samples = read!(u32);
    g.slot = read!(usize);
    g.flying = flag!();
    ensure!(
        g.samples < 1024 && g.slot < 8 && g.pos.length() <= 5000000. && g.pitch.abs() <= 1.57,
        "Invalid player"
    );
    for n in &mut g.bag[..limit] {
        *n = read!(i32);
        ensure!((0..=100000000).contains(n), "Invalid bag")
    }
    for b in &mut g.bar {
        *b = read!(usize);
        ensure!(
            *b == 0
                || (slots && crate::inventory::storable(*b))
                || (*b >= GRASS && *b < limit && g.bag[*b] > 0),
            "Invalid slot"
        )
    }
    if slots {
        ensure!(g.layout_valid(), "Invalid backpack totals or hotbar");
    } else {
        if legacy {
            for id in [WOODPICK, HOE, RADISHSEED] {
                if let Some(slot) = g.bar.iter_mut().find(|b| **b == AIR) {
                    *slot = id;
                }
            }
        }
        g.rebuild_slots();
    }
    if !legacy {
        g.health = number!();
        g.hunger = number!();
        g.saturation = number!();
        let _legacy_clock = number!();
        let _legacy_count = read!(u32);
        ensure!(
            g.health > 0.
                && [g.health, g.hunger, g.saturation]
                    .iter()
                    .all(|v| (0.0..=20.).contains(v)),
            "Invalid health or food"
        );
        for (b, n) in g.durability.iter_mut().enumerate() {
            *n = read!(i32);
            ensure!(
                *n >= 0
                    && *n <= g.shop.max_uses(b)
                    && (mat(b).uses == 0 || g.bag[b] == 0 || *n != 0),
                "Invalid durability"
            )
        }
        let count = read!(usize);
        ensure!(count <= 1000000, "Invalid field size");
        for _ in 0..count {
            let p = i3(read!(i32), read!(i32), read!(i32));
            let t = Plot {
                factor: 1.,
                seed: read!(usize),
                age: number!(),
                wet: flag!(),
                strain: if current {
                    serde_json::from_str(it.next().context("Missing strain")?)?
                } else {
                    Default::default()
                },
            };
            ensure!(
                t.strain.valid()
                    && (matches!(t.seed, RADISHSEED | BARLEYSEED)
                        || (ecology && (CROP..MATURE).contains(&t.seed)))
                    && p.as_vec3().length() < 5000100.
                    && (0.0..=t.duration()).contains(&t.age),
                "Invalid plot"
            );
            g.plots.insert(p, t);
        }
        let count = read!(usize);
        ensure!(count <= 2, "Invalid creatures");
        for _ in 0..count {
            // Read old encounters for compatibility without spawning fantasy entities.
            let p = v3(number!(), number!(), number!());
            let hp = read!(i32);
            let _timers = [number!(), number!()];
            ensure!(
                (1..=12).contains(&hp) && p.length() < 5000100.,
                "Invalid creature"
            );
        }
    }
    loop {
        let x = it.next().context("Missing end marker")?;
        if x == "end" {
            break;
        }
        let p = i3(x.parse()?, read!(i32), read!(i32));
        let i = read!(usize);
        let b = read!(usize);
        ensure!(
            i < 4096
                && p.as_vec3().abs().max_element() < 400000.
                && (b < WOODPICK
                    || (!legacy && (FIELD..SOD).contains(&b))
                    || (nature && (LOG..NATURE_END).contains(&b))
                    || (ecology && (SOIL..ECO_END).contains(&b))
                    || (current && matches!(b,STAKES..=LAVA|FLOW..=FALL))),
            "Invalid voxel"
        );
        if matches!(b, HEARTH | FOUNDRY) {
            let j = i as i32;
            ensure!(
                g.shop.sites[b - HEARTH]
                    == Some((p * 16 + i3(j % 16, j / 256, (j / 16) % 16)).to_array()),
                "Invalid station location"
            );
        }
        g.world.edits.entry(p).or_default().insert(i, b as u8);
    }
    for (&p, &t) in &g.plots {
        g.world.set(p, t.stage())
    }
    for (i, site) in g.shop.sites.iter().enumerate() {
        if let Some(pos) = site {
            let q = I::from_array(*pos);
            ensure!(
                g.world
                    .edits
                    .get(&cube(q))
                    .and_then(|e| e.get(&idx(q)))
                    .copied()
                    == Some((HEARTH + i) as u8),
                "Missing station"
            )
        }
    }
    ensure!(
        g.shop.head == 0 || g.bag[STONEPICK] > 0,
        "Missing metal pick"
    );
    if !ecology {
        // Previous versions stored tilled blocks without a soil profile.
        for (chunk, edits) in &g.world.edits {
            for (&i, &id) in edits {
                if id as usize == FIELD {
                    let j = i as i32;
                    let p = *chunk * 16 + i3(j % 16, j / 256, (j / 16) % 16);
                    g.eco.beds.push(crate::ecology::Bed::new(p, 0));
                }
            }
        }
    }
    if ecology {
        let mut seen = std::collections::HashSet::new();
        for bed in &g.eco.beds {
            let p = I::from_array(bed.pos);
            let id = g
                .world
                .edits
                .get(&cube(p))
                .and_then(|m| m.get(&idx(p)))
                .copied()
                .unwrap_or(0) as usize;
            ensure!(
                seen.insert(p)
                    && if bed.liner.is_some() {
                        basin(id)
                    } else {
                        id == FIELD
                    },
                "Invalid field location"
            );
            if let Some(t) = g.plots.get_mut(&(p + I::Y)) {
                t.factor = bed.speed(t.seed, g.eco.temp(p))
            }
        }
    }
    if g.blocked(g.pos) {
        g.home()
    }
    Ok(g)
}
pub fn write(path: &Path, g: &Game) -> Result<()> {
    fs::create_dir_all(path.parent().unwrap())?;
    if path.exists() {
        use std::io::{BufRead, BufReader};
        let version = BufReader::new(fs::File::open(path)?)
            .lines()
            .next()
            .context("Empty save")??;
        let backup = path.with_extension(if version == "OCHRE6" {
            "ochre.pre-gear.bak"
        } else if version == "OCHRE5" {
            "ochre.pre-biomes.bak"
        } else if version == "OCHRE4" {
            "ochre.pre-slots.bak"
        } else if version == "OCHRE3" {
            "ochre.pre-ecology.bak"
        } else if version == "OCHRE2" {
            "ochre.pre-homestead.bak"
        } else {
            "ochre.pre-rust.bak"
        });
        if version != "OCHRE7" && !backup.exists() {
            fs::copy(path, backup)?;
        }
    }
    let tmp = path.with_extension("ochre.rust-tmp");
    let mut f = fs::File::create(&tmp)?;
    f.write_all(encode(g).as_bytes())?;
    f.sync_all()?;
    fs::rename(tmp, path)?;
    Ok(())
}
