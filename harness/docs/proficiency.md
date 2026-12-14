# The Pavement Proficiency: a cone course for the mobility scooter

`core/src/proficiency.rs` (the feature: the course, the rules, the bot; its tests in
`core/src/proficiency/tests.rs`), drawn by the page's `executor-wasm/prof.js` (the clipboard, STOP!
and the card) with the cones the game already has. The design is `docs/SCOOTER_MINIGAMES.md`,
idea 3; this is its first playable toy. Part of the harness's reference: `harness/README.md`.
Scenario `proficiency`.

Off unless asked for. `?prof=1` in the page's address (`prof camp`) lays it at `CAMP`, the paved
square among the terraces on The Front (start gate at 140.5, -151.7, heading -0.485), with a
scooter lent at its start (nobody's: getting on it brings no heat) and him stood by it (unless a
scene has him: then a toast says where it is). The harness's `prof set` lays it where he stands,
or as near as it fits on hard ground. Nothing else in the game changes.

It must be on hard ground: on grass the scooter goes at 60% of its pace, too slow (under 2.5 m/s)
to knock a cone over, so the cones would be walls.

The course, in its own frame (metres right of the way in, metres ahead of the start gate):
the start gate (3.2 m wide); a slalom of 8 cones in a line, 5.5 m apart from 7 m ahead; a figure
of eight round two posts of two cones each, 2.75 m either side of the middle 54 m ahead (round
the left post, then over the top of the right one); a straight back down the far side of the right
post, with a stop box of 4 cones on it (37 to 41 m down it, 2.6 m wide); the finish gate, 3 m
behind the start gate's line. 20 cones in all (`CONES`).

The rules: the clock starts through the start gate on a scooter. Every cone knocked (its prop's
state no longer standing) costs 3 s. Down the straight the whistle goes (STOP! on the page and a
beep) at a point drawn from the run's number, about half a second's travel at the scooter's pace
short of the box's middle, give or take a metre; he must be at rest (under 0.2 m/s) within 1.2 s.
The stop is out by how far outside the box he came to rest, plus how far he ran on after the 1.2 s
(run 8 m past the box and it is judged there); every whole 0.5 m out costs 1 s. Through the finish
(after the stop) the clock stops. The card: the time (clock, cones, stop), his best this session,
and three old lads' times: Distinction beats the best of them, Merit the middle one, anything else
is a Pass. No fail. The first run through the finish, at any grade, is a pass: kept for the
game and saved with it (`pp=1`, `proficiency::KEPT`), it opens the scooter race routes
(`races.md`; `proficiency::passed`), and a toast says so once: "CERTIFICATE ISSUED: THE PAVEMENT
RACE ROUTES ARE NOW OPEN TO YOU". F within 16 m of the finish (the prompt says "Have another go"): the cones stood up again, him at the start on a
scooter, the clock at nothing.

The old lads' times (Wilf, Cyril, Stan) are made from the course's own best line at the
scooter's own top speed (`CarKind::Scooter`'s spec, less on grass for the share of the course on
grass), round the bends at the slower of 3.3 m/s and the fastest the scooter still turns a 2.2 m
circle at full lock (asked of its own drive, `bend_pace`), a 2.5 s stop, at a pace of 0.93, 0.85
and 0.77 of that: they follow the scooter if its handling changes. With the scooter as it is (8
mph) they are 47.0, 51.5 and 56.8 s; the bot's clean run is 44.3 s. Loose horses are kept off it while a run is on (`TownCue::KeepClear`). A scene, his
getting off or going down ends a run.

## Commands

| Command | Meaning |
| --- | --- |
| `prof set` | the course laid where he stands (its start gate 4 m ahead of him), or as near as it fits: on rings 8 m apart out to 64 m, nearest first, each turned through 24 headings (his own first), where nothing solid, no vehicle and no carriageway is on its line and 90% of it is hard ground; him stood at its start facing in. An error if it fits nowhere near |
| `prof camp` | the course laid at `CAMP` (what `?prof=1` does), a scooter lent at its start, him stood by it |
| `prof reset` | again from the start, as F at the finish |
| `prof bot clean\|sloppy\|off` | his scooter ridden round the course's own line (it learns how tight the scooter turns, and slows for the bends), or straight down the slalom and slow at the whistle; `off` gives him the keys back |
| `prof off` | the course taken up (the cones gone; the scooter left as it is) |

## Snapshot fields

| Field | Meaning |
| --- | --- |
| `prof` | `off` (no course), `idle` (laid, the clock not started), `run`, `stop` (the whistle has gone, not yet judged), `done` |
| `prof_time` | the time so far with what has been charged (on the card once `done`), seconds; 0 when `off` or `idle` |
| `prof_cones` | cones charged this run |
| `prof_stop_err` | how far out the stop was, metres (-1 until judged) |
| `prof_best` | the best time this session (0 none) |
| `prof_grade` | `pass`, `merit`, `distinction`, or empty until `done` |

The page's panel `prof` (only while a course is laid): `on ph time cones pen pen_k whistle grade sub best lads hint`.

Unit tests: `cargo test -p chore_core --release --lib proficiency` (the penalties, the stop's
judgement, the grades and the lads' times at two top speeds, the line clear of the cones, a clean
and a sloppy run by the bot with F for another go, the page's spot fits, a pass at every grade
kept, told once, saved and taken back).
