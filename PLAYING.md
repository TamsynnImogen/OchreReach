# Playing Ochre Reach

[Build and launch the game](README.md#quick-start), then press **Enter** or **A** to start.

Press **G** and watch the cutaway as you walk. The white dot marks your position. The section covers 64 blocks on each side and always looks north, with west on the left. Dark openings are air. The section reads the live world, so excavations, bridges and buildings appear immediately.

To find your first specimen, turn right from the opening view towards the orange ledges. Approach a rock until its name appears under the crosshair. Equip the wood pick and hold left click or RT on a Supai block to take a sample. The journal records the first discovery even if you later use the block for building.

Hold **R** next to a cliff to climb. Look for the light cap rock on the rim. To reach the oldest beds, dig down from a dry bank and follow the bands below river level. Your lamp lights nearby surfaces automatically. Press **H** if you lose your way.

## Controls

SDL3 recognises standard gamepads connected before launch or during play. The game switches prompts when you change input devices. The labels below use Xbox positions. On a PlayStation layout A, B, X and Y correspond to cross, circle, square and triangle.

| Action | Mouse and keyboard | Gamepad |
| --- | --- | --- |
| Start / resume | Enter | A |
| Walk / look | WASD / mouse | Left / right stick |
| Sprint | Hold Shift | Click left stick to toggle |
| Toggle auto-step (off by default) | F8 | Y on title or pause screen |
| Switch between Canyon and Classic lighting | F7 | RB on title or pause screen |
| Jump, swim up, ascend | Space | A |
| Climb beside a wall | R | Y |
| Dig or strike | Hold left click | Hold RT |
| Use, plant, harvest, eat or place | Right click | LT |
| Shear adult sheep | Either mouse button | LT or RT |
| Guard against wildlife | Hold Q | Hold B |
| Descend in water or flight | Left Ctrl | B |
| Select slot | 1–8 or wheel | LB / RB |
| Equip targeted block from pack | Middle click | Click right stick |
| Wardrobe | C | X then Y |
| Toggle third person | V | X then click left stick |
| Workshop | K | X then Back |
| Field guide | B | X then click right stick |
| Locate a village or landmark | B → Places, Enter | Field guide → Places, A |
| Visit a site in Creative | B → Places, Space | Field guide → Places, X |
| Trade with a villager in Survival | Right click | LT |
| Open pack | E | X |
| Move or swap a stack | Drag or click both slots | D-pad then A at each slot |
| Split / place one | Right click | RB in pack |
| Quick move | Shift + click | LB in pack |
| Switch page / craft | Tab or click | X in pack |
| Toggle creative mode | F4 | X on title or pause screen |
| Journal | J | Back / View |
| Cross-section | G | D-pad up |
| Return to overlook | H | D-pad left |
| Toggle flight after survey or in creative | F | D-pad right |
| Toggle HUD and first-person gear | F1 | D-pad down |
| Close pack or journal | Esc | B |
| Pause and save | Esc | Start / Menu |
| Quit from title or pause | Q | B |

Press **V** to switch views. Both views show your selected hotbar item. Choose your outfit in **C** and look down in first person to see your gear.

F11 toggles fullscreen. Unplugging the active controller pauses gameplay. The game uses one controller at a time.

## Tools and mining

New expeditions start with a wood pick, spade, axe, hoe, radish seeds, barley seeds, radishes and boards on the hotbar. Returning players keep their slots. Open the pack to find the new gear. Drag a stack into the hotbar or hover over it and press 1–8. In creative mode select the hotbar slot first and then choose from the catalogue.

Hold the dig control on one block until the progress bar fills. Changing tools or targets resets progress. Hardness is a game balance value. Mining time in seconds equals hardness divided by matching tool speed, with a 0.14 second minimum for ordinary tools. Iron shears cut foliage in 0.055 seconds. The HUD shows the required tier or the current time to break. A mismatched tool works slowly for wood and earth. Mining stone requires a pick of at least the indicated tier.

| Pick | Speed | Uses | Newly available rock |
| --- | --- | --- | --- |
| Wood, T1 | 1.7× | 56 | Supai, Hermit, Coconino, Toroweap, Bright Angel, bricks |
| Stone, T2 | 3.1× | 140 | Redwall, Muav, Kaibab, Tapeats |
| Iron, T3 | 4.5× | 280 | Vishnu Schist |
| Shard, T3 | 5.2× | 320 | Vishnu Schist |

A spade speeds up soil and sand. An axe speeds up timber and foliage. Tools wear when used for their task or in combat. Craft replacements and upgrades from the pack. The recipe list shows all costs. A log makes four boards. Three rocks plus two boards make a stone pick. Four rocks, two boards and two shards make a shard pick. Crafting takes pine first and uses the most plentiful rock. Samples stay recorded after crafting.

## Farming and food

Press **B** to check soil, sow new crops, manage animals and process harvests. For rice, watercress or lotus, [line a tilled bed with clay and flood it](README.md#grow-your-first-rice). The following steps cover radish and barley.

![Mature radishes and barley in an in-game test plot](previews/farm.jpg)

1. Equip the hoe and use it on meadow or earth with free space above it.
2. Equip seed and use it on the tilled block. A plot checks for water within four blocks horizontally and one vertically. Irrigation doubles the base growth rate.
3. Watch the four growth stages. Aim at the crop for a countdown. Radishes take 60 seconds and barley takes 90 seconds of active gameplay before irrigation bonuses. Distant plots keep growing. Menus pause growth.
4. Use the ripe crop for three produce and two seeds. Dig up an immature crop to recover its seed. Digging meadow beneath grass tufts yields barley seed. Gather wildflowers for processing or replanting in the field guide.
5. Equip food and use it while looking away from crops. One radish plus one barley crafts field stew.

Saturation is consumed first. Sprinting, mining and combat increase food demand. The hunger bar shows remaining food. Sprinting stops at 4 or below. At 14 or above, you regenerate one health every four seconds at a food cost. Empty hunger drains one health every five seconds.

| Food | Hunger restored | Saturation restored |
| --- | --- | --- |
| Radish | 4 | 2 |
| Barley | 3 | 1 |
| Field stew | 9 | 10 |

## Encounters

The Rust build has 46 natural species. Some wild adults defend themselves if attacked. Watch their health labels and hold guard while facing them. Use the **Eggs** tab in creative to try each species. In survival, process quartz in **B → Geology** near a heated foundry to gain crafting shards. At zero health you respawn at the overlook with your inventory. Water spreads into excavations, falls over drops and drains when cut off. There is no drowning or fall damage.

## Geology

The layer order follows a selection from the National Park Service's [Grand Canyon Paleozoic sequence](https://www.nps.gov/articles/000/grcatime-layered-paleozoic-rock.htm). The journal uses [representative NPS ages](https://home.nps.gov/articles/000/grcatime-numeric-ages.htm) in millions of years. The youngest sample is Kaibab limestone at roughly 270 Ma. The deepest is Vishnu Schist, a metamorphic basement rock around 1,750 Ma.

The landscape, thicknesses and colours are stylised. The model skips some units, represents the Supai Group with its Esplanade Sandstone and compresses the sequence so the whole survey is playable on foot. A gently varying reference elevation shifts the beds together. The river valley cuts through them independently. Higher beds can be absent where the canyon has eroded them away. Caves follow three-dimensional noise fields with broader openings in limestone. The journal arrow shows which bed corresponds to the elevation underfoot, even when standing on soil, a structure or above an eroded surface.

## Saves

One deterministic world autosaves every 15 seconds of play, on pause and on exit. The file is `$XDG_DATA_HOME/OchreReach/Overlook/world.ochre` or, with the default Linux configuration, `~/.local/share/OchreReach/Overlook/world.ochre`. For a fresh expedition, close the game and move this file to a backup location. The game keeps your inventory, survey, position and block edits. It regenerates untouched terrain. Survival saves also store health, food, saturation, durability, crops, wildlife and gear. The game writes OCHRE7. It keeps the first OCHRE6 save as `world.ochre.pre-gear.bak`. It keeps the first OCHRE5 save as `world.ochre.pre-biomes.bak`. Mountains, caves and trees may change around saved edits. It keeps the first OCHRE4 save as `world.ochre.pre-slots.bak` and the first OCHRE3 save as `world.ochre.pre-ecology.bak`. It keeps the first OCHRE2 save as `world.ochre.pre-homestead.bak`. Older OCHRE1 saves use `world.ochre.pre-rust.bak`.
