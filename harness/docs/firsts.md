# The first ten minutes

`core/src/firsts.rs`: a control is told the first time it is needed (first-ten.md FT1), once a
game, in the HUD's toast and never over a cut scene, a line or a dip: the map (M) when a place to
get to is first more than 300 m off, the run (Shift) after 20 s of walking to one, the mouse when
the marker of a place within 300 m has been behind the camera for 3 s. What has been told is
saved (`ft=`), so a reload tells nothing again. The page's "Hints" switch on the menu (`?hints=0` for a run) turns them off
(FT2). Part of the harness's reference: `harness/README.md`. Scenario: `first-ten`.

## Commands

| Command | Meaning |
| --- | --- |
| `firsts reset` | nothing has been told this game, as a new game (`core/src/firsts.rs`) |
| `firsts hints on\|off` | the page's "Hints" switch: off, nothing is told (the page sends it at start and when it is pressed) |
| `firsts in <n>` | he has got into a vehicle with F `n` times (`0`: the "Enter vehicle" prompt is shown again) |

## Snapshot fields

The controls told (`firsts::Teach`, `core/src/firsts.rs`): `firsts` (those told this game, of
`map run look`, joined by commas), `first_hint` (the words of the last one told in this visit,
`""` none), `firsts_new` (how many were told in this visit: 0 after a reload that has told them
already), `hints` (the page's switch: `true` on), `firsts_in` (the times he has got into a
vehicle with F this game: on his way in by F one frame, sat in it the next; a vehicle a scene or a
command seats him in is not counted).

The use key's prompt is learnt too (rule `learnt`, `harness/docs/blend.md`): once `firsts_in` is 3
(`firsts::LEARNT`, saved as `fi=`, so it stays learnt over a reload) the HUD no longer shows the
generic "Enter vehicle" (`firsts::shown`). F works as ever and the snapshot's `prompt` is still
what F would do; the page's `pad_prompt` is `""` where the HUD shows none. Every other prompt (a
trap's, a bike's, "Exit vehicle", a job's or the story's) is shown as before. With the "Hints"
switch off it is not shown at all.

The page adds `toast_text` (the toast's words as shown, `""` when it has faded), `toast_last`
(the last toast the game told, kept after it fades) and `big_text` (the big message's two lines
joined by ` · `: `FLOGGED` or `NICKED` and where he comes to and what went; `""` when it has
gone): FT1's hints and FT7's messages are read in a run by these. `map_route`: how many points
the way to a story's objective drawn on the map has this frame (FT5; 0 when none: the objective
is within 150 m or not a story's).

"On home" (`core/src/onhome.rs`, first-ten.md FT5; rule `onhome`): on a scene's `go` stage on
foot whose mark was over 600 m off (as the crow flies) when he set off, after 30 s, stood still with Space held 1.5 s, a dip
to black puts him at the stage's mark. `on_home` (metres left of the walk it is offered on, 0:
not offered), `on_home_hold` (how far the hold has got, 0 to 1), `on_homes` (times it has taken
him). The page's panel is `onhome` (`say`, `hold`).
