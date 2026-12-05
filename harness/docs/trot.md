# Trotting matches

Free play only, after scene 06 (`core/src/trotting.rs`, `core/src/trotting/`;
`harness/tasks/horsemanship.md`, H11–H14). Scenario `trotting`.

- **The trot that can break** (`trotting/gait.rs`, the rule `trot`): in a match, and only there,
  Shift lengthens his cob's trot (from 20 km/h up to 30, half the stretch a second; it comes
  back at 0.4 a second let go) instead of a canter. Past half a stretch he strains (a cob in the
  middle of the scale goes from nothing to his limit in 10 s at a full stretch, times how he is
  kept, `TrapFeel::lasts`; let go, it eases at 0.15 a second, times `TrapFeel::back`). At 0.8 of
  his limit his stride shortens (the tell: his head flung up, a snort, a little pace lost), and
  a second later, still pushed, he breaks into a canter: he canters on whatever the driver wants
  until he is pulled back to a trot with Space, and only counts again then. The pace is handed to
  the trap as `sim::TrapHeld` (his legs kept to a trot at any pace: `sim::trot_stride`); the
  trap's own wind is left alone. Out of a match the trap is as it always was.

## Commands

| Command | What it does |
| --- | --- |
| `trot practice on\|off` | his trap trots as in a match, with no match on. `trot strain <v>`: his cob's strain set (0.8 is the tell) |

## Snapshot fields

`trot_on` (his trap goes by the match's trot now), `trot_long` (how far his trot is lengthened,
0 to 1), `trot_strain` (how far he is strained: the tell at 0.8), `trot_tell` (his stride short:
a break a second off if pushed), `trot_broken` (broken into a canter, until he is pulled back),
`trot_breaks` (times he has broken), `trot_pushed` (seconds Shift has been held, since he last
let it go).

## The driver's body (rule `drive`)

`core/src/render/drive.rs`: any trap's driver, his own, a rival's or the traffic's, sits by what
his trap says (`sim::Car`: its pace, `push` (Shift), `hb` (Space, the reins held in) and
`trot_broke`, a match's break into a canter, set from `sim::TrapHeld`): stood and at a walk sat up
and loose, the hands low; at a working trot leaning forward, the hands out and the reins short;
asking for more (Shift: a match's lengthened trot, or a canter) further forward, the hands taking
and giving in turn with the stride, a rock with it, his head up and his mouth calling the cob on
(a word every second and a half; no sound); pulling back (Space, or S, while still faster than a walk; somebody else's
trap broken and not pushed) sat back, the hands drawn in to him; the moment the cob breaks, a
jolt, thrown back and forward again over a second. Each is eased into over about a quarter of a
second. Off (`?drive=0`, `rule drive 0`), he sits as before at any pace. A match's rival shows
his pull if his trap's `hb` is set (or it is broken and not pushed).

