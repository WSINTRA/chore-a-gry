# Fists

`core/src/boxing.rs`, `core/src/fight.rs`. Part of the harness's reference: `harness/README.md`.

## Commands

| Command | Meaning |
| --- | --- |
| `box spar <brawler\|boxer\|big\|coward\|mixed> [n]` | put `n` men 4 m in front of the player who are after him (fists; `core/src/fight.rs`) |
| `box venue [name]` / `box bout [style] [name]` | stand in the ring of a fair-fight venue (the Fair Field, `behind <pub>`; the nearest without a name) / and start the fight on the bill there (or with a style) |
| `box auto on\|off` / `box edge <f>` | the player fights by himself (walks in, jab, cross, hook, body, guard up for what he sees coming) / what his punches are worth, as a factor |
| `box lock` / `box ko` / `box gun 0\|1` / `box wind <f>` / `box daze <f>` / `box foe wind\|daze\|guard <f>` | square up to the nearest / put the man he is squared up to on the floor / give or take a gun / set his own or his man's wind, head (0 clear .. 1 down) or guard |

## Snapshot fields

Fists (`Sim::boxing_snapshot`, `core/src/fight.rs`): `fists` (no gun drawn), `box_lock` (squared up),
`box_stance box_stamina box_guard box_daze` (his, 0..1; at 1 of daze he goes down), `box_move` (the
punch he is throwing), `box_block`, `box_last` (what became of the last punch: `jab:clean`,
`cross:blocked`, `hook:slipped`, `body:counter`, `you-hit`, `ko` ...), `box_foes` (men after him and
still in it), `box_turns` (of them, those whose turn it is), `box_foe box_foe_stamina box_foe_guard
box_foe_daze box_foe_dist box_foe_down` (the man he is squared up to: style and state), `box_kos
box_landed box_taken`, `box_wins box_losses` (fair fights), `box_street` (seconds of street fight),
`bout` (`gather round count won lost`, `""` for none), `bout_count`, `bout_result`, `onlookers`.
