# Trotting matches

Free play only, after scene 06 (`core/src/trotting.rs`, `core/src/trotting/`;
`harness/tasks/horsemanship.md`, H11–H14). Scenarios `trotting` (the gait) and `trot-match`
(matches).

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
- **A match** (`trotting/game.rs`, the rule `match`): in free play (scene 06 done, no scene on),
  up on his own trap, with no panda car within 160 m, a man waits at a course's start when he
  comes within 230 m of it; on the Fair Field or The Green (stood within 40 m) a man says which
  course and that he will wait at its start. Pulled up beside him (within 10 m of the start, under
  1 m/s) the HUD says the match and the stake; stood there 2 s he has taken it on (driving 40 m
  off leaves it: "another day, then"); not with a panda car within 160 m of the start, and if one
  sits there 30 s (traffic held up behind the traps lined across a lane) the men let it go for the
  day. The man with the cap and the other man's second wait at
  the lane's edge by the start: as he comes within 40 m they shake on it and the second hands in
  his man's stake; taken on, the man with the cap holds it up and drops it 3 s later
  (`trotting/moments.rs`; later only if he drove straight up and the stake is still going in):
  the stakes go to him and they are off. The first trap past the mark at
  a trot wins; a break that gains more than 8 m over the top of the trot before he is pulled
  back puts a man out. Called off (a panda car, the police after him, a crash, him down off the
  trap, more than 25 m off the course, 7 minutes gone), both stakes are handed back. A match
  offered is not offered again for 2 minutes after it ends or is turned down.
- **The courses** (`trotting/course.rs`): point to point on the nearside lane's line.
  `raven-gill`: from the viaduct's end over the moor road and up Raven Howe Road to Raven Gill
  Cairn (809 m; its last 250 m single-track). `keld-lane` (963 m): from the top of Keld Lane past the quarry car park to the Keld Green turn.
- **The other man** (`trotting/rival.rs`): a farmer, a coal man or a Romani man (the HUD's word
  only: every kind drives by the same rules, and there is no trickery in any of them), his cob a
  coat from the coat table and a bottom of 1.3–1.5 (a man who matches keeps his cob for it: his
  own is 1 at the start of the summer, and comes up as the keep is kept), his trap on the crown
  side (2.8 m right of the line, less where the road is narrower, behind or ahead of him on a
  single-track lane; over to the nearside behind him when something stands in his lane). Either
  man pulls up for anyone on foot in front of him. His style: `steady` (eases before the tell), `front` (goes off
  hard, rides the tell, may answer it late and break), `finisher` (a lengthened road trot, then
  everything over the last 350 m). Driven by the same gait as his cob.
- **The stake** (`trotting/stake.rs`): £10, £20, £30, £40 or £60 a side by his standing
  (`jobs::TIERS`), never more than he has (under £10: for the name of it). Taken from him when
  the cap drops, twice it back if he wins, nothing back if he loses, his own back if it is
  called off. No odds, no side-bets.
- **The traffic** (`sim::Sim::clear_of_match`, the rule `match`): while a match holds traps,
  a vehicle coming the other way within 90 m stands until they are by; one behind them within
  70 m sits at the slower's pace (closer than 16 m slower still, 9 m stopped) and never passes.
- **The police** (`trotting/panda.rs`): a panda car going about its business within 70 m of him,
  with a clear sight of him, comes on the match: the match is off (stakes back), the other man
  is waved on (he trots on to the mark), and the car sits in 11 m behind him with its light
  going until he pulls up. The constable gets out, walks up and books him for "furious
  driving" (Highway Act 1835): `Sim::booked`, a point weighed half as much again for him
  (`prejudice::BIAS`) on his name with the police, no chase and no arrest. If he never pulls up,
  45 s later it comes in the post. Driving into the car is the police as ever.
- **The record** (`record.rs`): told `Event::Matched { won }` and `Event::Booked`; it counts
  `tm` (matches decided), `tw` (won) and `bk` (booked) in the save. No Gazette page is made of
  them without the author.

## Commands

`trotshow` is the harness's show of a match's animations without a match (`core/src/trotshow.rs`,
scenario `race-anim`): nothing of it runs until asked.

| Command | What it does |
| --- | --- |
| `trot practice on\|off` | his trap trots as in a match, with no match on. `trot strain <v>`: his cob's strain set (0.8 is the tell) |
| `trot match <course> [farmer\|tradesman\|romani] [steady\|front\|finisher]` | a man waiting at the course's start now (`raven-gill`, `keld-lane`), the kind and style given or drawn |
| `trot free on\|off` | matches offered whatever the story has done |
| `trot bot feather\|flat\|off` | his trap driven in a match for him: along the course's line, feathered (let go on the tell, pushed again once he has eased) or held flat out (pulled back on a break), braking for anything slower in front and anyone on foot |
| `trot rival <lasts>` | the other man's cob's bottom (1 the middle of the scale) |
| `trot panda` | a panda car comes up behind him and on the match |
| `trot cam men\|rival\|him <deg> <dist> <height>` | the camera held on the man with the cap and the second (between them), the other man's box or his own: 0 square on from the left, degrees round to the right, metres off, height; `trot cam off` |
| `trot collect` | him on foot 2 m behind the man with the cap (from the second), to be paid what he won (`trotting/moments.rs`) |
| `trotshow pair [right]` | a trap `right` m (3.2; under 0 his left) beside his, its driver a townsman, kept level with him and going as he goes: his keys, his pace, and in the match's trot (`trot practice on`) his held pace and his break. `trotshow pair act <gesture>`: its driver makes a gesture on the box; `trotshow pair off` |
| `trotshow men <g> <g> [ahead]` | two townsmen stood facing each other `APART` apart across his way, `ahead` m (4) in front of him, the first on his left, each playing his gesture from its start together; `trotshow men again` from the start again; `trotshow men cam <deg> <dist> <height>` a camera on them (0 square on from his side, 90 over the second man's shoulder at the first), `cam off`; `trotshow men off` |

## Snapshot fields

`trot_on` (his trap goes by the match's trot now), `trot_long` (how far his trot is lengthened,
0 to 1), `trot_strain` (how far he is strained: the tell at 0.8), `trot_tell` (his stride short:
a break a second off if pushed), `trot_broken` (broken into a canter, until he is pulled back),
`trot_breaks` (times he has broken), `trot_pushed` (seconds Shift has been held, since he last
let it go). `match` (`offered`, `lined`, `on`, `over` or ""), `match_course`, `match_rival`
(his kind), `match_style`, `match_stake` (a side), `match_m` and `match_rival_m` (metres along
the course), `match_len`, `match_secs` (since the cap dropped), `match_last` (how the last
ended: `won`, `lost`, `out`, `beat`, or why it was called off: `police`, `crash`, `down`,
`course`, `long`; `watched`: let go before the take, a panda car sat by the start), `matches` and `match_wins` (decided, won), `match_free` (matches may be
offered), `panda` (`behind`, `out`, `booked` or ""), `match_acts` (the gestures being made
now: the man with the cap's, the second's, his own and the other man's, comma-separated, `-`
none). The show (`core/src/trotshow.rs`, scenario `race-anim`): `drive` (his trap's driver: `walk`, `trot`, `push`, `pull`, `break`; `""` off a
trap), `drive_pair` (the same for the trap beside him), `pair_gap` (metres it is ahead of his),
`men_t` (seconds into the two men's gestures).

## The driver's body (rule `drive`)

`core/src/render/drive.rs`: any trap's driver, his own, a rival's or the traffic's, sits by what
his trap says (`sim::Car`: its pace, `push` (Shift), `hb` (Space, the reins held in) and
`trot_broke`, a match's break into a canter, set from `sim::TrapHeld`): stood and at a walk sat up
and loose, the hands low; at a working trot leaning forward, the hands out and the reins short;
asking for more (Shift: a match's lengthened trot, or a canter) further forward, the hands taking
and giving in turn with the stride, a rock with it, his head up and his mouth calling the cob on
(a word every second and a half; no sound); pulling back (Space, or S, while still faster than a
walk; a match's rival holds his reins in, `hb`, as he pulls back from a break) sat back, the hands
drawn in to him; the moment the cob breaks, a jolt, thrown back and forward again over a second,
and leaning on until he is pulled back. Each is eased into over about a quarter of a second. Off
(`?drive=0`, `rule drive 0`), he sits as before at any pace.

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
| `startcap` | 33 | 3.4 | a cap held up high in his right hand, shaken; swept down at `gesture::STARTCAP_DROP` (2.2 s): they are off. Cue it 2.2 s before the start |
| `stakein` | 34 | 3.2 | his stake from his trouser pocket, held out to the third man; the notes leave his hand at `gesture::PASS` (1.65 s). With `staketake` on the third man |
| `stakepay` | 35 | 4.6 | the third man's wad from his pocket, counted note by note into the winner's hand at `gesture::COUNTS` (1.3, 2.0, 2.7, 3.4 s), his eyes on it. With `paytake` on the winner |
| `shakeon` | 36 | 2.8 | right hands met by 0.7 s, shaken three times, a nod. Both men |
| `winarm` | 37 | 3.0 | the winner's right arm punched up at the line, the fist high, his head up. Stood or up on the box (`gesture::on_box`: the left hand keeps the reins) |
| `losenod` | 38 | 2.4 | the loser's nod, and his right hand up open at the shoulder a moment. Stood or up on the box |
| `staketake` | 39 | 3.6 | the third man's hand out palm up under the notes, closed on them at `PASS`, a look, into his pocket |
| `paytake` | 40 | 4.6 | the winner's hand out palm up for the count, the notes in it from the first, closed and pocketed |

In a match (`trotting/moments.rs`): the man with the cap and the other man's second, brought
with the other man and stood at the lane's edge 9 m past the start facing each other, `shakeon`
as he comes within 40 m of the start; 2.6 s on the second `stakein`, the man with the cap
`staketake`, while he pulls up and stands. Taken on, the man with the cap `startcap` 0.8 s in
(or as soon as the stake is in), the cap down 2.2 s later, 3 s after the take as it always was,
and they are off. While the traps are out of their sight (him 150 m from the start, 250 m from the mark) the
two go round to the mark, and wait on its verge 6 m short of it. Decided at the line: the winner
`winarm` up on his box, the loser `losenod` (his own by his perf, the other man's by
`Sim::box_acts`). Played for money, the stakes are paid where the two men are (at the mark,
unless it was decided before they went round): the other man's, `stakepay` into
the second's `paytake` 3 s on, once he is within 60 m (or 6 s on); his own when he is down off his trap
and comes within 2.5 m of the man with the cap, turned to face him `APART` off. The men wait
2.5 minutes for him to come for it, while he is within 150 m.

The notes and the cap are drawn in the hands while a gesture wants them (`render/held.rs`: built
on a figure the first time one does).
