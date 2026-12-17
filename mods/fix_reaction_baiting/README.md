# Fix Reaction Baiting

The target of an attack may only return fire if the attacker's shot really happens.

Without the mod, ordering an attack gives the target a 50% chance to fire back, even if the weapon
is empty or recharging and nothing is fired. Players can click such a weapon again and again to
make the enemy waste its shots.

The mod changes single player and hotseat. Network games already work this way and stay the same.

## Settings

In `settings.toml`, next to the game:

```toml
[fix_reaction_baiting]
enabled = true
```

## How it works

The mod hooks one function:

| Original | Replacement |
|---|---|
| `FireSelectedUnitWeapons` at `0x0044F290` | `attack_without_baiting` |

The game rolls two 50% chances for each attack: whether the target returns fire, and who fires
first. The replacement keeps both, and adds one check before the target returns fire:

| Who fires first | The target may return fire if |
|---|---|
| Attacker | The weapon fired |
| Target | The weapon is able to fire |

To find out whether a weapon is able to fire, the mod uses the game's own check,
`CheckWeaponCanFire`. It is the same one that decides when the weapon is really fired. The check
doesn't use any random numbers, so it has no effect on later rolls.

If the target fires first, it can still destroy the attacker or the weapon before the attacker's
own shot, as in the original.

| File | What is in it |
|---|---|
| `src/lib.rs` | The hook and the replacement |
| `src/game.rs` | The game's data and functions that it uses |
