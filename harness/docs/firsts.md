# The first ten minutes

`core/src/firsts.rs`: a control is told the first time it is needed (first-ten.md FT1), once a
game, in the HUD's toast and never over a cut scene, a line or a dip: the map (M) when a place to
get to is first more than 300 m off, the run (Shift) after 20 s of walking to one, the mouse when
the marker has been behind the camera for 3 s. What has been told is saved (`ft=`), so a reload
tells nothing again. The page's "Hints" switch on the menu (`?hints=0` for a run) turns them off
(FT2). Part of the harness's reference: `harness/README.md`. Scenario: `first-ten`.

## Commands

| Command | Meaning |
| --- | --- |
| `firsts reset` | nothing has been told this game, as a new game (`core/src/firsts.rs`) |
| `firsts hints on\|off` | the page's "Hints" switch: off, nothing is told (the page sends it at start and when it is pressed) |

## Snapshot fields

The controls told (`firsts::Teach`, `core/src/firsts.rs`): `firsts` (those told this game, of
`map run look`, joined by commas), `first_hint` (the words of the last one told in this visit,
`""` none), `firsts_new` (how many were told in this visit: 0 after a reload that has told them
already), `hints` (the page's switch: `true` on).

The page adds `toast_text` (the toast's words as shown, `""` when it has faded), `toast_last`
(the last toast the game told, kept after it fades) and `big_text` (the big message's two lines
joined by ` · `: `FLOGGED` or `NICKED` and where he comes to and what went; `""` when it has
gone): FT1's hints and FT7's messages are read in a run by these.
