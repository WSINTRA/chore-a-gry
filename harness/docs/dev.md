# The dev menu

A menu for the author to jump through the story's scenes and smoke-test them without playing all
the way to them (`executor-wasm/dev.js`, the jumps in `core/src/story/director/jump.rs`, the
switches in `core/src/dev.rs`). Part of the harness's reference: `harness/README.md`.

## Turning it on

- For one visit: `?dev=1` in the page's address (`http://127.0.0.1:4173/?dev=1`, or the beta's
  own address with `?dev=1` on the end).
- Always, on this machine only: `export const DEV = true` in `executor-wasm/config.js`, not
  committed (`?dev=0` then turns it off for a visit). `node harness/hw.mjs build` warns when a
  build has it on: never hand one out like that.

Off (every player), there is nothing: no key, no badge, no style, no snapshot field but
`dev_on: false`, and the debug info says `Dev: off` (`node browsers.mjs pages` checks it).

On, a red **DEV** badge stays in the top left corner (with "invulnerable" or "no police" beside
it while they are on), and the game plays on a save of its own, `chore-a-gry-save-v1-dev`,
copied from the player's real save the first time. Nothing a jump does reaches the real save
unless the menu's "Copy to my real save…" is used (the real one is kept aside as
`chore-a-gry-save-v1-before-dev`).

## Opening it

F9 on the keyboard; on a controller, both sticks clicked in together (L3 + R3). F9, Esc, the
Close button, a click outside the box, or B / Menu on the pad close it. The game stops while it is
up (it lets the mouse go, as the pause menu does); a jump closes it and goes back into the game.
The keyboard's Tab and Enter, the mouse, and the pad's d-pad or left stick with A (the pause
menu's focus, `gamepad.js`) all work it.

## What is in it

- **This scene**: restart the scene under way from its beginning, restart the stage it is on (the
  story set up again as a jump to that stage sets it), skip the stage (`story skip`).
- **Switches**: invulnerable (`dev god`), no police (`dev noheat`), the pose blending (`blend`,
  as `?blend=0`: off, every pose is drawn as it is posed), one for each change to how things move
  that can be compared (`rule`, as `?plant=0`: harness/docs/blend.md), the frame-time overlay (as `?perf=1`
  and the § key).
- **Money**: +£100, +£1,000, +£10,000, none (`cash`).
- **Time of day**: from 05:00 to 02:00 (`time`); the clock carries on from the hour set.
- **Clock**: the time of day running ×1 (two real minutes to the game hour), ×10 or ×60 (an hour
  every two seconds), or stopped (`clock <speed>`, `clock stop|run`; `core/src/daytime.rs`).
- **Teleport**: the marks of the scene under way (`story tp`) and every place a scene names
  (`place`).
- **Dev saves**: the game as it is now saved to a named slot (in this browser's storage), loaded
  back (the page reloads on it, then he is put back on the stage it was saved on with
  `story jump <scene> <stage> keep`), deleted; the dev game copied over the real save; the dev
  save thrown away for a fresh dev game.
- **Scenes**: every scene of `story/scenes/` in story order, grouped: the story (by act), the days
  before the fair (the errands, `days-*`), and the lines said in passing (never played, not
  jumped to). Each row: act·beat, title, id, `draft`, whether its `needs` are met by the game as
  it stands, `done`, its hour; hover for what it needs. A click starts it from its beginning;
  "Stages" opens its stages, each a jump to that stage.

## How a jump is set up

`story jump <scene> [stage]` (`core/src/story/director/jump.rs`) works out what the scene needs
from the story files alone, so a new scene needs nothing done here:

1. The scenes it `needs`, theirs in turn, and for a flag one of them waits on, the first scene
   that sets it (an errand only when no story scene does). The calendar of the days before the
   fair (`today.<day>`, `evening.<day>`, `days.out`) is set as far as those `needs` say.
2. Those scenes replayed in story order along the way a scenario plays them (`gen::default_path`:
   the first answer to every question, a stage's `if` read on the flags so far, its gotos
   followed): every `start`, line, answer, cut-scene and `then` / `done` effect on the story's
   state: flags set and let go, words learned (and heard in the lines, met over things), standing,
   items, money and reputation (a new game's: none, plus what the scenes pay; what the jobs of a
   playthrough earn is not counted).
3. The story put in that state (whatever was on, a scene, a job, goes; health full), the scene
   started from its `start` mark at its `time` (an errand with no hour, in the morning of its
   `hours`), its people, props and vehicles out (Ladjo on its vehicle when its `cast` line says).
4. With a stage: the stages before it played out at once, each entered as the director enters it
   (its `start` effects, a fight's men, a job), a conversation to its end with the first answer,
   a cut scene skipped to its end (its moves and effects done), Ladjo put where each leaves him
   (`story goto`: at a `go` mark, beside whom he talked to, on the trap at the end of a ride),
   then done as `story skip` does. On the stage itself he is on the scene's trap for a `ride`, in
   a hatch for a `drive` or `chase`. What was said and played on the way is not heard.

The errands of the days are optional and are not replayed, so their words and standing are not
there unless a jump is to one of them or after one a scene waits on. A stage the scenario's way
passes over (an `if` that does not hold on the first answers) is not reached: the jump stops on
the next stage it comes to.

## Commands

| Command | Meaning |
| --- | --- |
| `dev god 1\|0`, `dev noheat 1\|0`, `dev nonick 1\|0`, `dev save` | the dev menu's switches (`core/src/dev.rs`, kept by `Dev` and handed to the simulation as `sim::Asked`): invulnerable (nothing hurts him or puts him in hospital: `hurt_player`, `end_run`; kept at full health), no police (no heat raised, any there is let go, never nicked); `nonick` (put down by the police he is not nicked for it, for a run that stages a melee with them to measure something else; no menu switch); `save` writes the save out now (`hw.save`, for a dev save slot) |
| `dev copgrass 0\|1` | `0`: the police after him cross grass at their road pace, as they did before they were made to bog down in it as he does (`sim/cars.rs`); `1` (the game's way) back. To compare the two in play; not in the menu |

The jumps are the story's commands (`story jump`, `story tp`, `story list`: [story.md](story.md)).
The runners' step `page` (`page key F9`, `page click <selector>`, `page ready`) and a scenario's
`#@ query dev=1` line drive the menu as a person would (`harness/README.md`; scenario `devmenu`).

## Snapshot fields

`dev_god`, `dev_noheat` (the switches). The page adds, with `?dev=1`: `dev_on`, `dev_open` (the menu
is up), `dev_badge`, `dev_scenes` (scenes in its list), `dev_list_scene` (the scene under way when
the list last came), `dev_near` and `dev_near_d` (the mark of the scene under way nearest him and
how far, in metres), `dev_focus` (the item the pad is on), `dev_slots` (the dev save slots' names),
`dev_save` (the key the game saves under). Without it, only `dev_on` (false).
