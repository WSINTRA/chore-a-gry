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

`trotshow` is the harness's show of a match's animations without a match (`core/src/trotshow.rs`,
scenario `race-anim`): nothing of it runs until asked.

| Command | What it does |
| --- | --- |
| `trot practice on\|off` | his trap trots as in a match, with no match on. `trot strain <v>`: his cob's strain set (0.8 is the tell) |
| `trotshow pair [right]` | a trap `right` m (3.2; under 0 his left) beside his, its driver a townsman, kept level with him and going as he goes: his keys, his pace, and in the match's trot (`trot practice on`) his held pace and his break. `trotshow pair act <gesture>`: its driver makes a gesture on the box; `trotshow pair off` |
| `trotshow men <g> <g> [ahead]` | two townsmen stood facing each other `APART` apart across his way, `ahead` m (4) in front of him, the first on his left, each playing his gesture from its start together; `trotshow men again` from the start again; `trotshow men cam <deg> <dist> <height>` a camera on them (0 square on from his side, 90 over the second man's shoulder at the first), `cam off`; `trotshow men off` |

## Snapshot fields

`trot_on` (his trap goes by the match's trot now), `trot_long` (how far his trot is lengthened,
0 to 1), `trot_strain` (how far he is strained: the tell at 0.8), `trot_tell` (his stride short:
a break a second off if pushed), `trot_broken` (broken into a canter, until he is pulled back),
`trot_breaks` (times he has broken), `trot_pushed` (seconds Shift has been held, since he last
let it go). The show (`core/src/trotshow.rs`, scenario `race-anim`): `drive` (his trap's driver: `walk`, `trot`, `push`, `pull`, `break`; `""` off a
trap), `drive_pair` (the same for the trap beside him), `pair_gap` (metres it is ahead of his),
`men_t` (seconds into the two men's gestures).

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

## Gestures of the match

`core/src/gesture/matchday.rs`, in `gesture::GESTURES` (story syntax and `act <who> gesture
<g>` too). Each plays once and lets go; cue one as `cob.rs` does, a `Perform { gesture,
gesture_t }` each step with the seconds since it began (the player:
`Cue::Him(HimCue::Perf(..))`; a townsman brought in: `sim.acting.set_perf(id, ..)`; the driver of
somebody else's trap up on the box: `Sim::box_acts().by`, a `sim::BoxAct { id: trap, gesture, t }`
kept while it plays). The two-man ones are made for two men stood facing each other
`gesture::APART` (0.8 m) apart, cued at the same moment.

| Gesture | Index | Seconds | What |
| --- | --- | --- | --- |
| `startcap` | 29 | 3.4 | a cap held up high in his right hand, shaken; swept down at `gesture::STARTCAP_DROP` (2.2 s): they are off. Cue it 2.2 s before the start |
| `stakein` | 30 | 3.2 | his stake from his trouser pocket, held out to the third man; the notes leave his hand at `gesture::PASS` (1.65 s). With `staketake` on the third man |
| `stakepay` | 31 | 4.6 | the third man's wad from his pocket, counted note by note into the winner's hand at `gesture::COUNTS` (1.3, 2.0, 2.7, 3.4 s), his eyes on it. With `paytake` on the winner |
| `shakeon` | 32 | 2.8 | right hands met by 0.7 s, shaken three times, a nod. Both men |
| `winarm` | 33 | 3.0 | the winner's right arm punched up at the line, the fist high, his head up. Stood or up on the box (`gesture::on_box`: the left hand keeps the reins) |
| `losenod` | 34 | 2.4 | the loser's nod, and his right hand up open at the shoulder a moment. Stood or up on the box |
| `staketake` | 35 | 3.6 | the third man's hand out palm up under the notes, closed on them at `PASS`, a look, into his pocket |
| `paytake` | 36 | 4.6 | the winner's hand out palm up for the count, the notes in it from the first, closed and pocketed |

The notes and the cap are drawn in the hands while a gesture wants them (`render/held.rs`: built
on a figure the first time one does).
