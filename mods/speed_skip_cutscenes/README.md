# Skip Cutscenes

Promotion videos no longer play by themselves: not the intro of a new campaign, and not after a
promotion. The last one, for the rank of Victor, still plays.

The promotions themselves, and what they bring, happen as before. You can watch every video in
Communications, under Previous Promotions.

## Settings

In `settings.toml`, next to the game:

```toml
[speed_skip_cutscenes]
enabled = true
```

## How it works

The mod hooks one function:

| Original | Replacement |
|---|---|
| `ConsumePromotionPending` at `0x00441399` | `promotion_pending_only_for_victor` |

When a new campaign starts, or the company is promoted, the game sets a flag (company `+0x446`).
About ten screens, such as the mission debrief, the Herc Bay and the Bio Room, call this function
to check it. If it gives 1, they start the video. If it gives 0, they go on to the base.

Like the original, the replacement clears the flag, but it gives 1 only when the rank (company
`+0x43E`) is 14, Victor.

When it skips a video, it sets the "just promoted" flag (`0x004D044F`), as the screens do when they
start one. The Herc Bay then still says "New technology available" once, if the new rank brings
any.

The promotion itself happens when the mission ends (`ApplyMissionOutcomeToCompany`), before any of
this, so skipping the video changes nothing else.
