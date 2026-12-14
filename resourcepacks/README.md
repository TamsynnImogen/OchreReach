# Resource packs

Use a separate folder for overrides. You can replace individual terrain tiles, items, flowers, equipment, spawn eggs and the menu emblem. Copy only the files you want to edit, preserving the file names and subfolders inside [the built-in pack](../mods/ochre).

For example, from the game directory, after building with `make`:

```sh
mkdir -p resourcepacks/mesa/{textures,icons}
cp mods/ochre/textures/supai.png resourcepacks/mesa/textures/
cp mods/ochre/icons/iron_shears.png resourcepacks/mesa/icons/
OCHRE_PACK="$PWD/resourcepacks/mesa" ./ochre-reach
```

Restart after editing. Missing images fall back to the default pack. Use **32 × 32** RGB or RGBA PNG files. The renderer doubles each pixel in older **16 × 16** files. Transparent backgrounds work on item sprites. Terrain faces use opaque colour.

- [Textures](../mods/ochre/textures) include rock, ore, soil, bark, foliage and growth rings. Logs use separate `_log` and `_end` files. Changing a block updates its isometric inventory preview and held model. The original tools, food and seeds keep their paths here.
- [Icons](../mods/ochre/icons) include flowers, equipment, fitted pick heads, animal eggs and the game emblem. Include a one-pixel border of transparent space around an item.
- [Surface grain](../mods/ochre/textures/grain.png) provides subtle shading for coloured model faces. Use a neutral mid-grey for a flat finish.
