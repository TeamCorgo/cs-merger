# Show Movement Cost

Adds **Mini-Map > Show Movement Cost** in battle, after Show Ore Locations. It colours each hex
you have explored by what it costs to move onto it, with the 8 colours of Show Elevation. The
cheapest terrain looks like the lowest ground, and the most costly looks like the highest.

The colours compare the hexes of this map with each other. With 8 different costs or fewer, each
one has its own colour, spread from lowest to highest. With more, similar costs share a colour.
The costs of hexes you haven't explored count too, so the colours stay the same while you
explore. Those hexes still look unexplored.

The cost is the planet's cost of the terrain and of what is on it, like trees or rocks. Two things
are left out, because they depend on more than the hex:

- **Climbing and going down.** These depend on the hex you come from.
- **The herc.** Heavier hercs and weaker drives pay more for every hex, so the order stays the
  same.

The game remembers the minimap view until it closes. The M key opens the same menu.

## Settings

In `settings.toml`, next to the game:

```toml
[change_add_minimap_movement_cost]
enabled = true
```

When the mod is off, the menu doesn't have the item.

## How it works

The game has five minimap views, numbered 0 to 4. The mod adds view 5, and hooks four functions:

| Original | Replacement | What it adds |
|---|---|---|
| `LoadMenuA` in `user32.dll` | `load_menu_with_item` | The menu item |
| `HandleBattleHotkeys` at `0x0044BCD0` | `handle_show_movement_cost` | Switches to view 5 when the item is chosen |
| `RenderAllMinimapHexes` at `0x0042E760` | `draw_minimap_with_costs` | Makes the list of costs |
| `DrawMinimapHexCallback` at `0x0042E4D0` | `draw_minimap_hex_or_cost` | Draws a hex in view 5 |

### The menu item

The game loads its menu once, at startup, from the `AppMenu` resource. The replacement finds Show
Ore Locations (command `0x75AC`) in it, and puts Show Movement Cost (command `0x7F01`) right
after it, enabled or greyed out the same way. The game never changes these items one by one.

When the item is chosen, the game's window gets the command and passes it on, like its own minimap
commands, to `HandleBattleHotkeys`. Before the original runs, the replacement does what the game
does for its own views:

1. Sets the view in the minimap's settings at `0x004D36F0` to 5.
2. Calls `SetMinimapRect` (`0x0042E2D0`) with the minimap at `0x004D3698` and those settings.
3. Asks for the minimap to be drawn again: `0x02` in the battle's redraw flags (`+0x2C`).

The original then finds no use for command `0x7F01`, and carries on as usual.

### Drawing

`RenderAllMinimapHexes` draws the whole minimap. In view 5, the replacement first goes through
every hex of the minimap with the game's own `ForEachHexInArea`, and makes a sorted list of the
different costs. Then the original draws the hexes one by one with `DrawMinimapHexCallback`.

In any other view, that replacement leaves the hex to the original. In view 5, it draws the hex
the same way as the original does, only with another colour:

| Hex | Colour |
|---|---|
| Not explored | The game's colour for that, the `i32` at `0x004BC4BC` |
| Explored | Show Elevation's colour (bytes at `0x004904A4`) for the cost's place in the list |

### The cost of a hex

The game builds its cost tables in `BuildTerrainMoveCostTable`, and adds them up in
`GetTerrainMoveCost`. The mod uses the same numbers from the planet, before the game scales them
for the herc:

| Part | Where | Cost |
|---|---|---|
| Terrain (hex `+0x00`), kinds 0 to 14 | byte at `0x004C6923 + kind * 0x27` | Plus 3 for each point above 16 |
| Feature (hex `+0x03`), classes 1 to 64 | byte at `0x004C6B6B + class * 8` | That times 4, plus 16 |
| Feature class 65 | byte at `0x004C68C3` | As it is |

Ore (feature class 66) and empty hexes add nothing, and every hex costs at least 1.

| File | What is in it |
|---|---|
| `src/lib.rs` | The hooks and the replacements |
| `src/menu.rs` | The menu item |
| `src/cost.rs` | The cost of a hex, and its colour |
| `src/game.rs` | The game's data and functions that it uses |
