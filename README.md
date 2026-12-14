# Ochre Reach

Explore a canyon built from ten rock formations in this single-player voxel game for Linux. Read the exposed strata, sample the rocks, grow a garden and build a homestead. The world streams in cubic chunks.

![Sunrise above the river in Ochre Reach](previews/sunrise.jpg)

## Quick start

Install a Rust 2024 toolchain, a linker, the SDL3 development libraries, a Vulkan driver and DejaVu Sans or Inter. See [Building](#building) for the test commands.

```sh
git clone https://github.com/TamsynnImogen/OchreReach.git
cd OchreReach
cargo run --release --locked
```

Press **Enter** or **A** on a controller to start or resume. Use the [play guide](PLAYING.md) for controls and the first geological survey. For creative building, press **F4**. The [resource pack guide](resourcepacks/README.md) explains how to replace textures and icons.

[Terrain](previews/section.jpg) · [Mineral deposits](previews/geology-pack.jpg) · [Tools](previews/gear.jpg) · [Flowers and food](previews/flower-pack.jpg)

## Movement and biomes

**Auto-step starts off.** Jump with **Space / A** to climb one-block ledges. Press **F8** while playing or use **Auto-step** on the title or pause screen (**Y** on a controller). Each world remembers the setting. You can still climb with **R / Y** during play. **F1 / D-pad down** hides the HUD and first-person gear for landscape shots.

[Ground animals carry their momentum over a ledge](previews/ledge-drop.gif), tuck their legs as they fall and bend on landing. They also fall if you dig away the floor. In third person, the player braces on landing, including while riding. This adds no fall damage.

**Canyon lighting** is on by default. It follows the world clock from [sunrise](previews/sunrise.jpg) through [midday](previews/noon.jpg) to [moonlight](previews/moonlight.jpg), with moving shadows, haze and sky reflections on the river. Press **F7** to switch between Canyon and [Classic](previews/classic.jpg), or use **Shader** on the title or pause screen (**RB** on a controller). The choice is saved with the world.

Open **B → Biomes** to explore. On a controller, open the pack with **X**, click the right stick and move to **Biomes**. Choose a region and use **Locate** (**Enter / A**) for coordinates and the temperature at an open site near the overlook. In creative mode, **Visit** (**Space / X**) puts you there in flight. Close the guide to move. **H / D-pad left** returns you to the overlook.

![Above the subalpine forest at the snow line](previews/ridge.jpg)

| Region | Habitats | What to look for |
| --- | --- | --- |
| River | Canyon river, reed marsh, cottonwood flats | Fremont cottonwood, Goodding willow, wet clay and peat |
| Valley | Valley meadow, desert scrub, red cliffs, sagebrush steppe | Wildflowers, prickly pear, exposed beds and Utah juniper |
| Woodland | Oak woodland, pinyon woodland | Broad Gambel oak crowns and low pinyon pines |
| Mountain | Montane pine, aspen grove, subalpine forest, alpine tundra, snow peaks | Ponderosa pine, quaking aspen, Douglas fir, Engelmann spruce and wind-shaped bristlecone pine below the snowfields |
| Cave | Dripstone caves, fern grotto, red galleries, crystal vaults, deep fissures | Calcite, moss, ferns, fungi, quartz and scree |

The HUD shows your current biome and local temperature in game degrees Celsius. Elevation, regional warmth, moisture and season affect surface conditions. Deep rock buffers seasonal changes. Crop beds use their own location, so a mountain garden can grow more slowly than a valley plot. Temperature does not damage the player. Snow is part of the terrain and stays through summer.

Each tree species has its own logs and foliage. Close up, the canopy is made of overlapping solid sprays and angled leaflets. Distant crowns use simpler shapes. Chop logs for boards or burn them as foundry fuel. Creative mode also carries foliage, packed snow, mountain scree and mossy earth.

[Biome guide](previews/biomes.jpg) · [Forest](previews/canopy.jpg) · [Conifer sprays](previews/subalpine.jpg) · [Fern grotto](previews/grotto.jpg) · [Crystal vaults](previews/quartz.jpg)

## Villages and landmarks

Open **B → Places** to browse the 13 villages and 19 landmarks. On a controller press **X**, click the right stick and move left from Beds. Select **Locate** with **Enter / A** to see coordinates. In Creative, **Visit** with **Space / X** puts you in flight at the entrance. Close the guide with **B**.

![The timber boardwalks and covered well at Reedhaven](previews/reedhaven.jpg)

Try Willow Landing in the cottonwood flats at **X 4, Y 4, Z 100**. Walk north or south along the river to find bridges and other settlements. The HUD shows the site name as you arrive. [Clover Bend](previews/village.jpg), [Ochre Steps](previews/ochre-steps.jpg), [Pinecross](previews/pinecross.jpg) and [Frostwatch](previews/frostwatch.jpg) show how the architecture changes with the terrain.

Each village has a grower, a cook and a mason. They walk through the square during the day and return home at night. Step close and aim at a resident to see their offer. In Survival, use **right click / LT** to make one trade from your backpack. Creative lets you preview the settlement without changing your Survival inventory.

| Resident | Bring | Receive |
| --- | --- | --- |
| Grower | 2 radishes | 3 barley seeds |
| Cook | 3 barley | 1 field stew |
| Mason | 4 timber boards | 3 bricks |

[Places guide](previews/places.jpg) · [Meeting a villager](previews/villager.jpg) · [Kingfisher Bridge](previews/crossing.jpg) · [Clover Mill](previews/mill.jpg) · [Prism Hall](previews/vault.jpg)

The canyon has a fixed geography. Each land biome has a named settlement, and every biome including the river and five cave regions has a separate landmark. Natural boundaries sometimes pass through a village. These sites appear in existing worlds. Changes you make to blocks and inventory persist. Villagers resume their local routine when you return to town.

## Creative mode

Press **F4** while playing, in the pack or on the title or pause screen. With a controller press **Start**, **X**, then **A** to resume. The mode button on the title and pause screens also works with the mouse.

**Creative edits the current world.** It has a separate hotbar. Switching back restores the survival hotbar selection and flight state. Buildings, excavation, crops and animals remain, and the mode is saved. To play in a disposable world on Linux, launch with a fresh data directory.

```sh
XDG_DATA_HOME="$(mktemp -d)" ./ochre-reach
```

- Open **E / X** for the catalogue. Select a hotbar slot with **1–8** or the bottom row, then choose an item. Click **Build**, **Earth**, **Wood**, **Plants**, **Ores**, **Gear**, **Armour** or **Eggs**. Cycle categories with **Tab**, the wheel or **LB / RB**. Choose an armour piece to wear or remove it in creative. Survival armour is kept separately. Middle-click or press the right stick to copy a buildable block you are looking at.
- Place unlimited blocks and remove them instantly. Creative mining gives no drops or survey credit. Select water to place a source or break a source you are looking at. The player takes no damage, spends no hunger and incurs no tool wear.
- Toggle flight with **F / D-pad right**. Use **Space / A** to rise and **Left Ctrl / B** to descend.
- Open **B / X then right stick** for the field guide. Aim at open ground and choose **Animals → species → Spawn**. For fish aim at a submerged riverbed. In **Crops**, plant without spending seeds and use **Ripen target** on an existing crop. Secondary actions use **Space / X**. Creative also allows free tilling, liners, watering, animal care and station placement. Workshop processing still uses its recipes.

[Creative catalogue](previews/creative.jpg) · [Minerals](previews/geology-pack.jpg) · [Plants](previews/flower-pack.jpg) · [Wood](previews/forest-pack.jpg) · [Gear](previews/toolbox.jpg)

### Spawn eggs

1. In creative, open **E / X → Eggs**. Choose **Wildlife**, **Water & small life** or **Farm & companions**. **Tab** and **LB / RB** also cycle these groups.
2. Choose a hotbar slot and select one of the 46 labelled eggs. Close the pack with **E / B**.
3. Aim at the top of a block and use **right click / LT**. Fish and crayfish need a submerged bed. Other creatures need dry ground and space above. Step back if the site is occupied. Eggs are reusable, with a limit of 72 animals for manual spawning.

![Named eggs in the creative catalogue](previews/eggs.jpg)

Eggs create ordinary animals. The usual care, feeding, sleep and distance rules apply. Unbonded animals can leave the simulation beyond 46 blocks.

## Backpack

Open **E / X**. The bottom eight slots are your hotbar. Each storage page holds 32 stacks. Normal materials stack to 64 and extra pages open automatically when needed. The quantity on a hotbar item is the size of that stack. Recipes can draw from the whole pack.

| Action | Mouse and keyboard | Controller |
| --- | --- | --- |
| Move, merge or swap | Drag or click source then destination | D-pad and A at each slot |
| Pick up half / place one | Right click | RB |
| Quick move between storage and hotbar | Shift + click | LB |
| Move to a particular hotbar slot | Hover over a stack and press 1–8 | Pick up and place in the bottom row |
| Change page or open crafting | Tab or click | X |
| Close and cancel any unfinished move | E or Esc | B |

![Storage grid with tools and supplies](previews/pack.jpg)

## Crafting equipment

Open **E / X** in survival. **Craft** has the original recipes. **Gear** and **Armour** list 16 more. Click a recipe or use **Tab / X** to change pages, the arrows or D-pad to highlight a recipe, then **Enter / A** to make and equip it. The material totals appear below the recipes. Selecting an owned tool equips it without spending resources.

| Supply | Where to get it |
| --- | --- |
| Boards | Make boards from logs on **Craft** |
| Iron | Process hematite or magnetite near a fuelled foundry in **B → Geology** |
| Bronze | Cast ingots from alloyed bronze in **K → Casting** |
| Shards | Process quartz near the foundry for a shard and glass |
| Fabric | Shear adult sheep, spin fibre crops in **Harvest**, or use linen from **Flowers** |

**Gear** includes a tier 3 iron pick, bronze axe, iron spade, bronze hoe, iron shears, bronze sword, iron spear and shard mace. Tools and weapons wear out. Shears cut foliage quickly.

[Shearing](previews/shears.jpg) and [fleece regrowth](previews/shorn.jpg) work on adult pasture sheep and bighorn sheep. Hold iron shears, move within about three blocks and aim at the sheep until the shear prompt appears. Click either mouse button or press **LT / RT**. Survival adds two wool to **B → Goods** and uses one point of durability. Creative previews the haircut without adding wool. The prompt shows how long a lamb needs to mature or how much of the 75-second fleece regrowth time remains.

**Armour** stores permanent pieces in four slots. Pick a worn piece again to remove it. Quilted and iron pieces can be mixed. Full sets reduce wildlife damage by 22% and 50% respectively. Protection does not affect starvation or lava. Equipped pieces cover the corresponding cosmetic wardrobe choices.

[Gear recipes](previews/gear.jpg) · [Armour and protection](previews/protection.jpg) · [Iron set](previews/iron.jpg)

## Creature and mining feedback

Nearby creatures show their names, health bars and current and maximum health. The HUD prioritises the closest visible creatures near your crosshair and limits labels to five. Only real animal species appear. Adult black bears, bison, elk, bighorn sheep, coyotes and mountain goats can retaliate for six seconds after a hit. Their labels turn red. Face them and hold **Q / B** to guard. Young animals and animals with any trust are protected from player strikes. Bonded animals weaken if they run out of food or water and recover with care.

In survival, hold the dig control on one block. Cracks spread across its visible faces and material chips fall away. Releasing the control or changing the target resets progress. Finishing a block produces a burst of fragments.

[Creature labels](previews/labels.jpg) · [Mining cracks](previews/cracks.jpg) · [Breaking a block](previews/debris.jpg)

## Field guide

Press **B** while looking at a block, crop or animal. On a controller open the pack with **X** and click the **right stick**. Use the arrows or D-pad to move between tabs and rows. **Q / E** or **LB / RB** turn pages. **Enter / Space** or **A / X** use the two actions. You can also click a row and then an action. Close with **B**.

The guide shares soil, clay, minerals and flower cuttings with the backpack. Additional crop seeds, fresh produce and processed goods have their own storage in the guide. New expeditions and older worlds start with three portions of terracotta clay and three seeds of each of the 46 new crops.

![Flooded beds with rice, lotus, watercress and visiting livestock](previews/ecology.jpg)

### Grow your first rice

1. Aim at clear ground. Use a hoe or choose **Beds → Till surface** with a hoe in your pack. Clay loam gives rice its best soil match.
2. Aim at the tilled block and select **Beds → Line with Terracotta clay**. Dig more clay along banks and below topsoil. One portion lines one bed.
3. Face a water source and choose **Beds → Use water pail**. Look back at the lined bed and choose **Water bed**. For continuous irrigation, place still or flowing water against a side of the bed at its own level or one block higher. A diagonal channel leaves it dry.
4. Select **Crops → Rice → Select / sow** while looking at the flooded bed. For more beds use the hoe on each one. Watercress and lotus also require paddies. When a bed dries, growth pauses until you refill it.
5. Right-click or press **LT** on the ripe crop. Prepare the harvest beside a cookpot with one board, then eat the porridge in **Goods**. To change back to land crops, choose **Remove liner** on an empty paddy. The clay is returned.

[Inspect a bed](previews/beds.jpg) · [Choose rice](previews/rice.jpg) · [After dark](previews/night.jpg)

### Soil and seasons

Aim at soil and check **Beds** for nitrogen, phosphorus, potassium, pH, retention, drainage and moisture. The **Crops** page previews suitability for a tilled bed, including local temperature, nutrients and rotation. Irrigation, genetics and pollination modify actual growth separately. The numbers below are game balance values.

| Soil | Starting N / P / K | pH | Retention / drainage | Suggested crops |
| --- | --- | --- | --- | --- |
| Meadow loam | 72 / 65 / 75 | 6.6 | 68 / 58 | Wheat, peas, flax, apple |
| Sandy loam | 43 / 47 / 50 | 6.3 | 32 / 92 | Carrot, potato, grape |
| River silt | 86 / 76 / 68 | 6.8 | 79 / 44 | Maize, lettuce, kale |
| Clay loam | 65 / 81 / 88 | 7.1 | 91 / 24 | Rice, watercress, lotus |
| Peaty earth | 94 / 38 / 42 | 5.1 | 96 / 12 | Blueberry |
| Chalky soil | 42 / 48 / 60 | 8.1 | 38 / 77 | Rosemary, thyme |
| Volcanic soil | 83 / 91 / 84 | 6.1 | 71 / 62 | Tomato, squash, pepper |
| Forest humus | 90 / 59 / 65 | 5.6 | 83 / 49 | Raspberry, blackberry, currant |

- Dig soil and place it from later pages of **Beds**. Rotate crops to avoid the repeat planting penalty. Pulses restore nitrogen. Compost or manure replenishes all three nutrients and adds mulch to slow drying. Lime from calcite raises pH.
- Days last ten minutes of play and a season lasts two days. Summer dries beds faster. Higher ground is cooler. Fit a cold frame with glass from quartz and one board to protect a bed from temperature penalties. Water levels change in loaded chunks. Distant crops continue at their last recorded moisture.
- Plant maize, beans and squash together. Pollinators help fruiting crops and ladybirds reduce blight. Leave two blocks of clearance for maize and trees. Harvest orchards, vines and berry bushes repeatedly or dig to uproot them.
- **Crops** trades a radish or a harvest item for two seeds. **Harvest** converts produce into compost, cloth, porridge, preserves, tea or soup. Cooking uses a board and produces two servings, or three if seasoning is available.

### Clay, minerals and flowers

| Liner | Seal out of 100 | Foundry product |
| --- | --- | --- |
| Terracotta clay | 75 | Red tiles |
| Ball clay | 92 | Storage jars |
| Kaolin | 66 | Porcelain |
| Fireclay | 80 | Refractory bricks |
| Bentonite | 100 | Sealing tiles |

Better seals slow water loss. All paddies still lose water to evaporation. Use **Geology** to inspect ore deposits, tool tiers, and clay products. Fire samples beside the foundry for one heat. Crushing copper and tin ores costs no heat. Process coal, lignite and peat into solid fuel anywhere. The secondary action places a collected block.

Use or dig a wildflower to collect it. **Flowers** lets you replant it on soil or process it into goods such as dye, tea, linen and compost. **Goods** lists stock and trades one item for two boards. Some goods currently only have trade value.

[Geology](previews/minerals.jpg) · [Flowers](previews/flowers.jpg)

### Livestock

Look towards a nearby animal within six blocks and check **Animals** for the selected individual. Select a species farther down the list to locate the nearest current sighting. Wild species can be observed. Feed livestock, bees and pets three times to bond with them. Feeding uses barley, then radishes, then available produce. A full pail restores thirst.

Bonded adults produce goods such as milk, eggs, wool and honey every 75 seconds while fed and watered. Toggle following or ride a bonded adult horse or donkey. Use the same action again to dismount. To breed, keep a well-fed, watered adult male and female of the same species together and choose **Breed**. Young arrive after 90 seconds and mature after five minutes.

![Cow, sheep and chicken in the pasture](previews/pasture.jpg)

[Animal care](previews/herds.jpg) · [Horses and goat](previews/horses.jpg) · [Deer, bighorn and fox](previews/grazers.jpg) · [Birds](previews/pond.jpg)

## Wardrobe and camera

**C** opens the wardrobe. Use the arrows or click a row to change body, skin, hairstyle, hair colour, hat, outerwear, dye, legwear, boots and accessories. Both body types have the full selection. Turn with **Q / E** and toggle the walking preview with **Space**. Finish with **Esc** or **Done**. **V** switches between first person and a shoulder camera which moves in near walls.

Choose helmets, chest armour, gauntlets and greaves independently from Ranger hide, Sun bronze or Shardsteel. These wardrobe styles are cosmetic. Wear crafted pieces through **E → Armour** for protection. A helmet hides your chosen headwear until removed. Your outfit and view are saved with the world.

![Armour slots and rotating explorer](previews/armour.jpg)

First person shows your sleeves, hands, gauntlets and selected hotbar item. Look down to see your body and feet. Third person shows your full outfit, including your helmet. Swinging, using items and guarding animate in both views. The axe doubles as a combat weapon. Blocks use the active texture pack, and metal picks show their fitted heads and bindings.

[First-person view](previews/steel.jpg) · [Third-person view](previews/armoured.jpg) · [Guarding](previews/guard.jpg)

On a controller, open the pack with **X**, then press **Y** for the wardrobe, **Back** for the workshop, or click the left stick to change the camera. In the wardrobe use the D-pad, **LB / RB** to rotate, **X** to walk and **B** to finish.

## Workshop

Press **K** while aiming at a work site. Click a page and action, or use left/right for pages, up/down for actions and Enter to use. On a controller use **LB / RB**, D-pad and **A**. Right-click or use **LT** on a station, vent or crop stakes to open its page. Cooking and smelting continue while the workshop is open. Travel, combat, water and crop growth resume when you close the menu.

### Garden

- Dig a channel at river level or lower. A source spreads up to seven blocks over a floor. Water falls down shafts and spreads again on landing. Block the inlet to drain it. The simulation runs in loaded chunks.
- Aim at the river and choose **Use water pail**. Aim at a block face and use the pail again to pour a new source. Pick up a placed source with the empty pail. River sources refill. Irrigation updates as nearby water arrives or recedes.
- Till three adjacent blocks. Plant the ends, aim at the empty middle and choose **Set crop stakes** for two boards. Once both parents ripen, aim at the stakes and **Pollinate**. Parents stay intact. Use matching parents for all new crops and a flooded middle bed for aquatic crops. Radish and barley can still cross. The first ripe neighbour in east, west, south, north order determines the seed type.
- Offspring inherit the stronger traits of both parents and gain a level in the selected priority, up to level six. G increases growth by 16% per level above one. Y adds one produce per level. D increases dry growth by 20% per level. Mixed crops add two of the other produce. Frost offsets cold, Resistance limits blight, Efficiency helps on depleted soil, Fruit size boosts yield and Flavour gives seasoning.
- Harvest the new plant to bank its best traits. The saved line uses ordinary seeds of that type. Use **Switch seeds** to plant wild stock again.

### Kitchen

Place the cookpot on a clear top face a few blocks away with two stone bricks and two boards. Chop radish and mill barley to get two portions of each. Near the pot, use one board for fuel per batch. Two cuts and one flour make two bowls of root chowder. One cut and two flour make two servings of skillet cakes. Eat them from the kitchen page anywhere. Chowder grants 90 seconds of reduced hunger loss. Cakes speed up mining for 75 seconds.

![A channel and two active stations](previews/water.jpg)

### Foundry and casting

1. Place a foundry using six bricks and two boards. Each station is unique. Mine it to pack it, then place it again at no cost. An unfinished job pauses while packed.
2. Bring a log or processed fuel, a copper mineral (malachite, azurite or chalcopyrite) and cassiterite. Load the solid module for four heat. Crush each ore into two charges. Melt a charge of each in turn for two heat apiece.
3. In **Casting**, combine three liquid copper and one tin into four bronze. Use three bronze to cast a head, then fit it to a board for a tier 3 pick. Copper heads give tier 2. The metal pick occupies the stone pick slot and replaces an existing stone head. One shard reinforces it for 90 extra uses. Cast the spare bronze into a repair bar and use it before the pick breaks.
4. For lava, equip a tier 3 pick and aim at intact Vishnu at Y -18 or below. Choose **Tap lava**, then use it on the vent again to collect a flask. Avoid stepping in the vent. Near the foundry, switch to the lava module and load the flask for 16 heat and faster melts. Each module stores heat separately. The power input is reserved for a future grid and currently has no in-game supply.

![Foundry controls](previews/foundry.jpg)

## Compatibility

Rust reads OCHRE1 through OCHRE7 and saves as OCHRE7. On first write, an OCHRE6 world is backed up as `world.ochre.pre-gear.bak`. Old fantasy encounters are retired on load. The new equipment, creative egg selection and fleece regrowth timers persist. The first save of an OCHRE5 world keeps the original as `world.ochre.pre-biomes.bak`. Older worlds start with auto-step off. Block edits persist, but regenerated terrain around them can change height, vegetation and cave shape. Old item counts become stacks. The first save of an OCHRE4 world keeps the original as `world.ochre.pre-slots.bak`. The first save of an OCHRE3 world creates a sibling `world.ochre.pre-ecology.bak`. Old tilled fields start as meadow loam. Untouched terrain regenerates with the new resources. First write of an OCHRE2 world makes a sibling `world.ochre.pre-homestead.bak`. OCHRE1 uses `world.ochre.pre-rust.bak`. Existing backups are preserved. Outfit, camera, strains, workshop stock, jobs, equipment and water edits persist.

The normal Linux save is `~/.local/share/OchreReach/Overlook/world.ochre`. A custom XDG_DATA_HOME replaces `~/.local/share`. Use a separate XDG_DATA_HOME to try a fresh world.

## Building

Use a Rust 2024 toolchain, Cargo, a linker, SDL3, Vulkan and an installed driver. The UI loads system Inter and Liberation Serif fonts with a DejaVu Sans fallback. The tested target is Linux x86-64 with Wayland. An X11 surface path is also included.

Run these commands from the repository root.

| Command | Purpose |
| --- | --- |
| `make` | Build with Cargo.lock and install the local ./ochre-reach executable |
| `make check` | Run the release-mode unit and regression tests |
| `make smoke` | Build and render a disposable world through Vulkan. Exercise the virtual SDL controller and save a fixture and PPMs in target/captures |
| `./ochre-reach --sites-test target/sites` | Render villages, the Places guide, a trade, a windmill, a bridge and an underground vault in a disposable world |
| `./ochre-reach --motion-test target/motion` | Render five lighting comparisons and 36 frames at 24 fps. Check a sheep’s descent and landing in a disposable world |
| `./ochre-reach --window-test` | Present six frames to a desktop window without reading or writing the live save |
| `./ochre-reach --verify-save PATH` | Read, re-encode and reload a save in memory. An optional second path writes the re-encoded copy to a new file |

The ecology test checks 1,575 generated chunks for every soil, clay, deposit and flower. A separate test runs before ecology is applied and compares the FNV-1a checksum of the 4,845,568 raw block IDs against the original terrain checksum. The sample covers chunk X and Z from -6 to 6 and Y from -3 to 3 in X, Z, Y order. The test uses the original block layout with X fastest.

## Project map

- `src/world.rs` contains the signed cubic grid, column and cave generator and sparse edits. Rayon parallelises initial terrain generation. Subsequent streaming prioritises nearby meshes and limits work on distant ones.
- `src/sites.rs` places structures by cubic chunk before saved edits. `src/sites/residents.rs` handles villagers, daily routes, trading and proximity.
- `src/climate.rs` classifies surface and cave regions, evaluates local temperatures and finds survey sites. `src/forest.rs` places species across chunk boundaries. `src/mesh/habitat.rs` draws foliage and cave details.
- `src/avatar.rs` and `src/avatar/gear.rs` build the joint hierarchy, clothing and portrait. `src/fluid.rs` runs the water update queue. `src/garden.rs`, `src/workshop.rs` and `src/ui/extra.rs` handle cultivation, stations, equipment and menus.
- `src/ecology.rs` and `src/ecology/` handle resource placement, beds, animal behaviour and goods. `src/mesh/nature.rs` builds the 3D models. `src/ui/field.rs` draws the guide. `mods/ochre/ecology.json` sets the gameplay values. Preserve the array order, counts and names because save IDs and special behaviours depend on them.
- `src/inventory.rs` manages stacks and mode switching. `src/ui/pack.rs` handles the slot grid and catalogue. `src/ui/labels.rs` places creature labels. `src/game/debris.rs` simulates chips and `src/mesh/effects.rs` draws mining effects.
- `src/game.rs` owns movement, interactions, farming, crafting and vitals. `src/game/wildlife.rs` manages animal interactions. `src/mesh/animals.rs` draws the animal rigs and `src/equipment.rs` defines the extra recipes and equipment state. `src/save.rs` isolates the save codec.
- `src/mesh.rs`, `src/render.rs` and `src/shader.wgsl` implement the solid geometry, wgpu renderer, sun shadows, river and sky. `src/ui.rs` builds the HUD and menus.
- `src/platform.rs` isolates SDL3 input, window handles and audio. `src/main.rs` drives the loop, saving and smoke checks.
- `mods/ochre/content.json` holds the named materials, rock ages and bases, mining data, tool stats and recipes. The registry maps these names onto the original save IDs in `src/ids.rs`. Preserve IDs, layer order and durability ranges when working with existing saves.
- `mods/ochre/textures` and `mods/ochre/icons` contain the 32 × 32 pixel art. [Resource packs](resourcepacks/README.md) can mix original 16 × 16 tiles with 32 × 32 overrides.

The current build supports a fixed material registry, nine data-driven basic recipes, 16 equipment recipes, built-in workshop actions and one texture override directory. New IDs, arbitrary recipe types, ZIP packs, Lua and WebAssembly plugins, dedicated servers and multiplayer are outside this build.
