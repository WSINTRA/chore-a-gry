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
  off leaves it: "another day, then"). The man with the cap holds it up on the nearside verge
  and drops it 3 s later: the stakes go to him and they are off. The first trap past the mark at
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

| Command | What it does |
| --- | --- |
| `trot practice on\|off` | his trap trots as in a match, with no match on. `trot strain <v>`: his cob's strain set (0.8 is the tell) |
| `trot match <course> [farmer\|tradesman\|romani] [steady\|front\|finisher]` | a man waiting at the course's start now (`raven-gill`, `keld-lane`), the kind and style given or drawn |
| `trot free on\|off` | matches offered whatever the story has done |
| `trot bot feather\|flat\|off` | his trap driven in a match for him: along the course's line, feathered (let go on the tell, pushed again once he has eased) or held flat out (pulled back on a break), braking for anything slower in front and anyone on foot |
| `trot rival <lasts>` | the other man's cob's bottom (1 the middle of the scale) |
| `trot panda` | a panda car comes up behind him and on the match |

## Snapshot fields

`trot_on` (his trap goes by the match's trot now), `trot_long` (how far his trot is lengthened,
0 to 1), `trot_strain` (how far he is strained: the tell at 0.8), `trot_tell` (his stride short:
a break a second off if pushed), `trot_broken` (broken into a canter, until he is pulled back),
`trot_breaks` (times he has broken), `trot_pushed` (seconds Shift has been held, since he last
let it go). `match` (`offered`, `lined`, `on`, `over` or ""), `match_course`, `match_rival`
(his kind), `match_style`, `match_stake` (a side), `match_m` and `match_rival_m` (metres along
the course), `match_len`, `match_secs` (since the cap dropped), `match_last` (how the last
ended: `won`, `lost`, `out`, `beat`, or why it was called off: `police`, `crash`, `down`,
`course`, `long`), `matches` and `match_wins` (decided, won), `match_free` (matches may be
offered), `panda` (`behind`, `out`, `booked` or "").
