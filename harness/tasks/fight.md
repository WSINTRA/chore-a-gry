# Fights: the fair fight, fists in the street, how fighters move

The report behind this list is `docs/fight/report.html`: what the game does now with its numbers
(section 2), how boxing games and brawlers did it (3), the building blocks with sources (4), the
gaps (5) and the choices (6). Code: `core/src/boxing.rs` (the fighter, the moves, the poses),
`core/src/fight.rs` (who hits whom, opponents, the bout, the camera); reference
`harness/docs/fight.md`. Scenarios: `boxing`, `fair-fight`, `fight-feel`, `hit-reactions`,
`viaduct-fight`; animq batch `combat` (`harness/docs/animq.md`).

Mechanics, movement, animation, camera, opponents, controls and feedback only. No task here adds
a scene, a line, a character or a fight, or changes how anyone is portrayed (`docs/STORY.md`).
What would need that is in "Questions for the author" at the end, not in a task.

The order is value for effort. Sizes are agent-hours. **(taste)** marks a task whose result the
author must choose by playing; do not land one of those on by default without his word.

## Rules for every task here

**Guardrails for a change of feel** (the author's, after the "Mr Soft" regression):

1. **A baseline first.** F1 takes it. Before a task changes anything, run `harness/remote.sh
   animq --batch combat --name <task>` and the scenarios `boxing`, `fair-fight`, `fight-feel`
   on the build before, and keep the numbers in the commit message.
2. **Narrow scope.** One thing a task. A task that changes how a punch is drawn does not change
   who wins; a task that changes who wins does not change a pose. Each task says what must not
   change, and a test or a compared number holds it.
3. **A switch.** Each change is a `compare.rs` rule (a line in `Rule` and `NAMES`, read with
   `compare::on(Rule::...)`, a switch in `executor-wasm/dev.js` and `main.js`): `rule <name> 0`
   and `?<name>=0` give the fight as it was. The rule's name is given in each task. A **(taste)**
   task's rule starts **off** in the page's defaults if the author has not played it.
4. **Done** is: its own measure in the band named, the comparison with the baseline showing no
   harm (no check outside its subject lower, nothing slower by more than a fifth), the three
   scenarios still passing their `expect` lines, and then the author playing it.

**Where the code goes** (the codebase is mid-way to deep modules; a fight task must not add to
the knot):

- **Fight rules are functions of fighters, not methods of `Sim`.** The models are `resolve`
  (`boxing/contact.rs`) and `fighter_decide` (`fight.rs`): free functions of `&mut Fighter`, the
  other `&Fighter`, plain values (a distance, a direction) and the fight's own dice
  (`sim.rngs.fight`). (Since M34 the fight is not `Sim`'s: its state, `Boxing`, is `fight.rs`'s
  own, kept in `sim::Parts` and reached with `fight::of`, `mine` and `with`; `box_input`,
  `update_boxing`, `fighter_update` are methods of `Boxing`, not of `Sim`; the step reaches the
  fight through `sim::Fighting` / `fight::Hands`, and nothing in `sim/` names it.) New rules go the
  same way, each in a file of its own under `core/src/boxing/` (`buffer.rs`, `aim.rs`,
  `mind.rs`, `contact.rs`, `footwork.rs`, `ring.rs`, `tune.rs`), with a narrow `pub(crate)`
  interface and its unit tests beside it. `fight.rs` only gathers what they read and applies what
  they return.
- **Nothing new on `Sim`.** No new field of `Sim`, no new `impl Sim` method, nothing in `sim/`
  that names the fight. New state is a field
  of `Fighter` (a man's) or of `Boxing` (the fight's), or a struct of its own held by one of
  them. Do not edit `Sim::step` or `Render::sync`: a new system is a `(Phase, fn)` in
  `fight::STEPS`, posing a `(Pass, fn)` in a `POSES` list.
- **Ask, do not special-case.** Whether he is on foot is `sim.mount() == Mount::Foot` (with the
  ragdoll and dead checks `fight::on_foot` has), not a new test of `player.car`; what he stands
  on is `footing::at`; commands and snapshot fields go through the feature (`Fists` in
  `fight.rs`, its `Cx`).
- A new snapshot field names its channel in the same commit (`app/tests/told.rs`); a golden
  re-bless is explained in the commit message. Do not reformat or move what you are not changing.

## Baseline (main at the time of the report)

| Where | Number |
| --- | --- |
| `guard-punch` | `snaps` 4; "jab" `t90_s` 0.383; "cross" `t90_s` 0.617; "guard up" `start_kick` 1, `shaped` 0; `intersect_max_cm` 1 |
| `be-hit` | `head_yaw_max_deg` 119.9; `limit_worst_deg` 34.9 (neck); `snaps` 3 (task AN18 in `animation.md`) |
| `npc-knockdown` | `intersect_max_cm` 6.7 (feet crossed); `snaps` 5 |
| a punch (AN5's note) | `hand_off_cm` 23 |
| every combat movement | foot slide not measured (`feet` has `penetration_cm` only); fist to target not measured (until F1: the rows below) |
| `spar-range` `fist_gap_cm` at a punch's moment (F1, `animq/baselines/fight.json`; near edge 0.79 m / middle / far edge of its reach, middle to middle) | jab 10.8 / 11.7 / 29.2; cross 13.7 / 13.3 / 36.9; hook 9.4 / 18.5 / 30.0; body -12.7 (inside him) / 1.8 / 20.2. All twelve count. `hand_off_cm` 23.5, `snaps` 27, `intersect_max_cm` 0.9 |
| `spar-footwork` squared up, `slide_cm_per_step` / `slide_pct` (F1) | in and out 23.6 / 66; round to his left 108 / 107; to his right 110 / 108; behind a guard: in and out 41.6 / 67; left 113 / 115; right 115 / 118 (a steady gait's band: at most 2 cm, 5%) |
| `spar-follow` (F1, for F3) | a cross pressed 8 frames before a jab's hand is back: thrown, `latency_s` 0.033 from the first free frame; a jab pressed 6 frames before a slip is over: not thrown |
| scenarios (F1) | `boxing` 15/15, `fair-fight` 11/11 (`box auto`, `box edge 2.5`: `won` 15.8 s of the game's clock after the `round` state, 4 landed, 0 taken), `fight-feel` 17/17, `smoke` 8/8 |
| code | jab lands at 9 frames, cross 16, hook 18 (× pace 0.92 to 1.28); reach 1.14 to 1.38 m middle to middle; hit pause 2 / 3 / 4 frames; slip safe 0.04 to 0.36 s of 0.44 |

## The tasks

- [x] **F1 A baseline for fights, and two measures the harness lacks.** Done 2026-12-03. The
  probe's `f` (a punch in flight: who, whom at, which, how far to its moment, the frame it lands,
  what became of it, the point thrown at as drawn and how far his surface is from it);
  `measure.mjs` `punches` (`fist_gap_cm`), `analyse.mjs` `squared` (a steady gait's foot checks
  over each part of the footwork) and `follows`; `combat` gains `spar-footwork`, `spar-range` and
  (for F3, a movement of its own so that the four old ones stay as the reference has them, not
  an addition to `guard-punch`) `spar-follow`, last in the batch. `box foe near <s> <d>` puts him
  `d` off and holds him there (`Fighter::held`, the harness's alone: `near` without a distance
  never held him still, he walked to his own range, so two lines of `fighter_update` read it).
  Measured: the four old movements exactly as `reference.json` (92 / 87 / 93 / 93, no check
  moved); two runs of the batch the same in every measure; the numbers are in the table above
  (far edge 20 to 37 cm short, as expected; a body shot from toe to toe 12.7 cm inside him;
  squared up, the feet slide all the way: over 100 cm a step round him). No golden moved.
  As it was written: Nothing in the game
  changes. (a) The probe (`core/src/render/animq.rs`) gives, for the player and for the fighters
  near him, the punch in flight, whether this is the frame it lands and what became of it, and
  the point it was thrown at (the other man's head or ribs as drawn). `harness/animq/measure.mjs`
  gains `fist_gap_cm` (at the landing frame of a punch that counted, the gap between the fist as
  drawn and the surface of the man it hit) and the foot checks (`slide_cm_per_step`,
  `slide_pct`) for a man squared up. (b) `harness/animq/suite.mjs` batch `combat` gains
  `spar-footwork` (squared up to a man held still by `box foe near 20`: in, out, a full circle
  each way at the stance's speed, then the same behind a guard) and `spar-range` (a jab, a
  cross, a hook and a body shot each thrown at the near edge, the middle and the far edge of its
  reach: the man placed by `box foe near`, which gains a distance argument). (c) Take
  `animq/baselines/fight.json` and write the numbers into the table above. Files:
  `render/animq.rs`, `harness/animq/*`, `fight.rs` (`box_foe` only), `harness/docs/animq.md`,
  `harness/docs/fight.md`. Scenario: `boxing` unchanged. Done when: the two movements run twice
  with the same numbers; `fist_gap_cm` and the squared-up foot slide are in the table (expected
  from the code: a gap of 20 to 40 cm at the far edge of reach). Must not change: any pose (the
  feel record byte for byte, the told goldens but for the new probe fields). No rule (nothing
  changes in play). Size 4.

- [x] **F2 One place where a blow lands.** Done 2026-12-02 (maintenance task M33, a move of
  code): `boxing/contact.rs` has `resolve` and `land(att, vic, mv, edge, side) -> Landed
  { outcome, knock, sounds, say, clean }` (no `Sim`); `fight::punch_lands(sim, Thrower, mv)`, a
  free function, finds who is in front and applies it for either side; `Sim::player_punch_lands`,
  `npc_punch_lands` and `box_say` are gone (two tests that called the first call `punch_lands`).
  `boxing/tune.rs` has the one table, `TUNE`: the moves, the styles, `resolve`'s numbers
  (`Rules`), reach, knock, the pause and nudge, and the two sides' sounds and shake (`Blow`).
  Values unchanged; no golden moved. As it was written:
  **F2 One place where a blow lands.** `Sim::player_punch_lands` and `Sim::npc_punch_lands`
  are two near-copies (about 100 lines each): find who is in front, `resolve`, then sounds, the
  hit pause, the shake, the knock, the steps, the toast. Make it one: `boxing/contact.rs` has
  `struct Landed { outcome, knock, steps, sounds, pause_frames, shake, nudge }` and
  `fn land(att: &mut Fighter, vic: &mut Fighter, mv, geom: Geom, edge) -> Landed` (pure: no
  `Sim`), and `fight.rs` has one function that applies a `Landed` to whoever the victim is (a
  human or the player) plus what only one side does (a crime for hitting a bystander, the
  player's `Fx::Hurt`). In the same task the numbers of `Move::spec`, `Style::spec` and
  `resolve` (multipliers 1.45, 1.2, 0.7, 1.4; thresholds 0.09, 0.14, 0.18; the pause's frames;
  the knock's 0.6 + 9 × daze) move to named fields of a `Tune` in `boxing/tune.rs` (AGILE's
  "named `Tune` structs"), values unchanged. Scenario: `boxing`, `fair-fight`, `fight-feel`.
  Done when: every `fight::tests` and `boxing::tests` test passes untouched; the told goldens
  do not move; `player_punch_lands` and `npc_punch_lands` are gone or under 25 lines each; no
  `impl Sim` method was added. Must not change: any number, any outcome, the order of draws from
  `rngs.fight` (the goldens say). No rule (a move of code). Size 4.

- [x] **F3 A press is remembered.** Done 2026-12-03. `boxing/buffer.rs` (`Buffer`, `Ask`,
  `press`, `take`), `Fighter::buf`, `Tune::buffer` (8 frames); `box_input` presses and takes with
  the rule `buffer` on (the old queue, untouched, with it off); `Fists::input` hears his keys
  while the picture is held on a blow, where the world is not stepped and they went unread.
  Measured against `fight.json`: `spar-follow` "jab after a slip" thrown 0 -> 1, `latency_s`
  0.017; "cross after a jab" thrown as before, the cross in flight two frames after the jab's
  last (the frame between is the one the hand comes back in: he is free from the next, as with
  the old queue; 0.033 by the measure, both); every other movement the same (87 / 92 / 93 / 93 /
  85 / 77); in `spar-follow` the pose checks of joint limits fell (`limit_frames_pct` 4 -> 8.1):
  there is one more jab in it, drawn as a jab is. `boxing` 15/15, `fair-fight` 11/11 (`won` 15.8 s
  after `round`, as the baseline), `fight-feel` 17/17, `smoke` 8/8. No golden moved. To know:
  the buffer is stricter than the queue it replaces in one case, as this task's own test
  asks: a follow-up pressed more than 8 frames before the hand is back (the queue kept any
  press after the punch's moment, up to 13 frames for a jab) is now let go; and a follow-up now
  gets the step in behind it and holds his hands up, as a punch pressed when free always did
  (the queue's did not). As it was written: Today a punch pressed during the wind-up of the last one,
  during a slip, a stagger, a stumble or the 0.22 s after a miss is lost; only a press after the
  last punch's moment is queued (`box_input`: `me.mv_t > m.spec().hit`). `boxing/buffer.rs`:
  `struct Buffer { want: Option<(Ask, f32)> }` on `Fighter` (`Ask`: a move or a slip's kind),
  `press(ask)` and `take(free: bool, dt) -> Option<Ask>`: the last press is kept for 8 frames
  (`Tune::buffer`, 0.133 s) and done on the first step he is `free()`; a later press replaces
  it; a guard held is not buffered; the hit pause does not run its clock down (the press made
  while the picture holds is thrown when it lets go). It replaces `Fighter::queue`. Opponents do
  not use it. Files: `boxing/buffer.rs`, `boxing.rs`, `fight.rs` (`box_input`, the top of
  `update_boxing`). Rule `buffer` (off: the old queue). Scenario: `boxing`; new unit tests: a
  cross pressed 5 frames before a jab's hand is back is thrown on the first free step; one
  pressed 12 frames before is not; a second press replaces the first; a slip pressed in the last
  6 frames of a punch happens. Animq: `guard-punch` gains a "jab then cross pressed 0.1 s
  apart" pair: both thrown (`box_last`), "cross" `latency_s` from the first free frame at most
  0.017. Must not change: a punch's times and costs, what opponents do, `box auto`'s fights
  (the harness fighter presses only when free). Size 2.

- [x] **F4 The fist goes to the man.** Done 2026-12-03. `boxing/aim.rs`: the two men as a
  punch has them (`Stood`: place, heading, size, hunch and the trunk, head and knees his
  `BoxPose` gives, worked out as `render/people.rs` draws them: a test in `render/animq.rs`
  holds the two together to 2 cm), `Aim` (his chin and lower ribs in the thrower's space, and
  how much of the punch goes to him: all inside the reach test's range and arc, fading to the
  book's line over 0.25 m and 0.4 rad past it), `reach` and `lean_in` (he leans in up to 0.35
  rad, since 0.42, to get there; the hand of his guard goes with his head). `boxing::pose_aimed` beside
  `pose` (which is `pose_aimed` with no aim: the simulation's callers are as they were);
  `fight::aim_of_him` / `aim_of_man` give the aim to the two hooks, following the man up to the
  punch's moment and keeping where he was from then (kept on the drawn figure: the fist stays
  where it met him and does not go after a man knocked back). Rule `aim` (off: the book's
  goals). Measured against `fight.json`, `spar-range` `fist_gap_cm` near / mid / far: jab 10.8 /
  11.7 / 29.2 -> 0.5 / 1.9 / 23.2; cross 13.7 / 13.3 / 36.9 -> 4.2 / 5.2 / 31.4; hook 9.4 /
  18.5 / 30.0 -> 0.1 / 0.7 / 5.4; body -12.7 / 1.8 / 20.2 -> -0.3 / 0.1 / 10.5. `hand_off_cm`
  23.5 -> 0.92; snaps in `guard-punch` 5 -> 0, `spar-range` 27 -> 6; the player's
  `intersect_max_cm` as the baseline in every movement (0.5 / 1 / 0.9 / 0.8); a fist is never
  inside the head by more than 0.1 cm (`fist_gap_min_cm`). Overall 86 -> 89. With `aim=0` every
  movement measures as before F4. `boxing` 15/15, `fair-fight` 11/11 (`box_landed` 4,
  `box_taken` 0, two knockouts, `won` 15.8 s after `round`, as the baseline: the simulation
  does not read the aimed pose), `fight-feel` 17/17, `smoke` 8/8. No golden moved. After the merge
  of main (the same day; `fight.json` retaken with the three rules off, which measures as the
  first one did but for `spar-follow`, and gains `spar-taken`): the three things left open
  above are closed. (1) The cross, 4.2 / 5.2 cm at the near edge and the middle: at a punch's
  moment the man is looked at once more, as the blow has him, and that had his knees where the
  blow puts them while they are drawn easing there (his head 3.8 cm lower in `aim.rs` than
  drawn): he is now taken on the knees he had (`Stood::on_the_knees_of`); and in the middle
  the shoulder worked out, leant and turned right in, is 3 cm behind the one drawn, so the arm
  stopped short of a man it could touch: the hand is asked 3 cm past the worked-out reach
  (`SHOULDER_OUT`) and the lean in is up to 0.42 rad. Cross 2.0 / 1.9 cm; every punch at the
  near edge and the middle within 2 (`hand_off_cm` 2.3, 5 allowed). (2) A man's own lead hand
  in his head: two punches, neither the one guessed. The body shot at any range: the book's
  own pose (5.5 cm with `aim=0` too, `spar-taken`; it was not in the first baseline because
  `be-hit`'s boxer threw none), the hand held by the chin and the head folded down onto it.
  And the cross from the far edge (`be-hit`, 1.31 m): F4's lean in, the head going further
  than the hand. With `aim` on the hand of his guard is now kept 17 cm off the line up through
  his head (`Trunk::off_his_head`), and a man he would still not reach with the whole lean is
  leant at with half of it. `spar-taken`: 5.2 -> 0; `be-hit`: 0.5 and 2.6 (2.9 with `aim=0`);
  `npc-knockdown` 0; a test in `render/animq.rs` holds it as drawn. (3) `neck_yaw` in
  `spar-range` is 14 degrees past its limit (11 before F4): the head held level against the
  deeper lean; not changed. To know: a man who has slipped is aimed at where he was, not where
  his head went (the miss keeps its line); a body shot's fist is on his ribs at its moment and
  he then folds over it (`fist_gap_min_cm` -12, as before F4); the far edge is F8's (jab 24,
  cross 33 cm). As it was
  written: A punch's hand goal is a fixed point in the thrower's own
  space (`boxing::swing`: jab `(0.03, 1.46, 0.98)`, cross `(0, 1.45, 1.02)`, hook's end
  `(-0.12, 1.46, 0.62)`, body `(-0.02, 1.02, 0.92)`) wherever the other man is and however tall.
  `boxing/aim.rs`: `struct Aim { head: V3, ribs: V3 }` (the other man's chin and lower ribs in
  the thrower's own space, from his place, heading, height and his own `BoxPose`'s lean, side
  and crouch, so a man who has slipped has moved his head) and `fn reach(goal_book: V3, aim:
  Option<V3>, shoulder: V3, arm: f32) -> V3`: the book's goal bent toward the aim point over the
  hand's way out (not in the wind-up), stopped at the surface (a fist's radius short of it, not
  inside it), and never further than the arm with the trunk's lean and twist can reach; with no
  aim (nobody squared up to) the book's goal as now. A punch that is slipped or misses keeps the
  book's line (it goes where he was). `pose` takes the `Aim`; `fight::human_pose` and the
  player's posing hook supply it. Pose only: `resolve` and the reach test are untouched. Files:
  `boxing/aim.rs`, `boxing.rs` (`pose`, `swing`), `fight.rs` (`human_pose`),
  `render/people.rs` (the two hooks that call it). Rule `aim`. Scenario: `fight-feel` shots
  `hit-landed`, `hit-pause`; `boxing` shots `jab cross hook body`. Done when: `spar-range`
  `fist_gap_cm` at most 4 at the near edge and the middle of each punch's reach (the far edge
  is F8's), `hand_off_cm` in a punch at most 5 (23 now), `intersect_max_cm` no worse than the
  baseline, a fist never more than 3 cm inside the head, and the big lad and a short man are
  each hit where their own chin is (a unit test of `Aim` at two heights). Must not change: who
  is hit, when, how hard (`box_landed`, `box_taken`, `box_last` and the bout's length in
  `fair-fight` the same with the rule on and off: the fight's dice are untouched); the poses
  of a punch thrown at nobody. Size 4. After F1.

- [x] **F5 An opponent reacts like a man.** Done 2026-12-03. `boxing/mind.rs`: `think` (what
  was `fight::fighter_decide`, in its two halves `answer` and `attack`, the dice in the same
  order), `watch` (every step of his turn: the player's punch, from the step it starts inside
  its reach and in front of him, is taken in once after `Tune::react`'s time for his style, ×
  1.3 tired, × 1.5 dazed over 0.5, and only then are his `slip` and `block` dice thrown; a
  second jab inside 2 s has a boxer hold his guard 1.2 s: `Fighter::saw_jab`), `Geom` (what
  `fight.rs` gathers: `Boxing::geom`, with `in_view` from the camera's level look, 0.75 rad
  either side, and `quiet` from `Boxing::taken_by`, the last man to land on him and how long
  ago). With the rule on a man whose turn it is starts no punch out of view (he strafes the
  way that brings him into it) or within 0.5 s of another man's landing. Rule `react` (off:
  the dice at his think, as before; animq with `react=0` measures as F4 did). Unit tests: of
  2,000 jabs at each style none is slipped by a slip started after it; a boxer slips 40 to 55%
  of crosses from the far edge and no jabs; a big lad never slips; `fight::tests` pass
  (`several_men_take_turns` on its seeds). `boxing` 15/15, `fair-fight` 11/11 (`won` 16.3 s
  after `round`; 15.8 before), `fight-feel` 17/17, `smoke` 8/8. No golden moved. Changed from
  what is written below: the boxer's and the player's style's time is 0.17 to 0.24 s, not 0.20
  to 0.28: a cross is on him 0.28 s after it starts and a slip is safe from 0.04 s in, so
  with 0.20 to 0.28 a boxer slipped 22% of crosses (437 of 2,000), not the 40 to 55% asked,
  and `fight-feel` failed (no punch was blocked in its minute); 0.17 is still past a jab
  (0.16 s). The other styles' times are as written. After the merge of main: `fight-feel` failed 5 runs of 6 with the rule on (6 of 6 with
  `react=0`): `watch` was called from `fighter_turn`, which is not run while a man is
  staggered or stepping back from a blow, so a man hit clean started his time to take the
  next punch in when he had his feet again and was always too late, each blow leaving him
  nothing for the next, to the floor. `watch` now runs every step of his turn whatever he is
  doing, his time counts from when the punch started, and an answer due while he cannot move
  is given on the first step he can (a unit test holds it). `fight-feel` 6 of 6, twice.
  To know: `fight-feel`'s `until box_last ~ blocked` is met by `you-blocked` as well (the
  player's own guard), which is how some of its runs passed before. Animq `be-hit` is another
  fight with the rule on (in the baseline's 6 s the two boxers throw six crosses from 1.3 m; with the rule on five,
  and a hook from 1.09 m that lands) and scores 93 -> 84 for it: the player's head turned by
  the hook (`head_yaw_max_deg` 72 -> 106 on the frames after it lands: the book's reaction to a
  hook, the same with `aim=0`, and 116 in `spar-taken` with every rule off). What a punch
  taken looks like is measured by `spar-taken`, where the man is told which to throw (`box foe
  throw <move>`): there the rules on are better than off (83 -> 87; `head_yaw_max_deg` 116 ->
  101, a man's hand in his own head 5.2 cm -> 0). As it was written: He decides at his next "think" (0.2 to 0.5 s apart),
  and if the player's punch is then on its way, dice decide a slip or a guard at once: so he
  can answer a jab a frame after it starts, or stand through a slow hook he never "thought"
  during. People need about 0.2 s for one expected thing and 0.4 s to choose (report 4.1).
  `boxing/mind.rs` takes over `fighter_decide` and gains a seen-punch: when the player's punch
  starts within his reach and in front of him, he notices it once, after a delay drawn for his
  style (`Tune`: boxer 0.20 to 0.28 s, the player's own style 0.20 to 0.28, brawler 0.26 to
  0.36, big lad 0.30 to 0.42, coward 0.24 to 0.34, × 1.3 tired, × 1.5 dazed over 0.5), and
  only then rolls his `slip` and `block` chances; a punch that lands before the delay is up was
  too quick for him. So a jab (0.14 s) is never reacted to: a boxer deals with jabs by holding
  his guard when he has seen two in the last 2 s (`saw_jab`, as `saw_block`). In the same file,
  two fairness rules for several men: a man whose turn it is does not start a punch while he is
  outside the camera's view cone (`geom.in_view`, given by `fight.rs` from the camera's yaw:
  he circles into view first), and nobody starts one in the 0.5 s after another opponent's
  landed. Files: `boxing/mind.rs`, `fight.rs` (`fighter_turn` gathers, calls). Rule `react`
  (off: the think-tick dice). Scenario: `boxing` (the three-man part), `fair-fight`. Done when:
  unit tests: of 2,000 jabs none is slipped by a slip started after the jab; a boxer slips 40
  to 55% of crosses thrown from the far edge and under 15% of jabs; a big lad never slips; the
  `fight::tests` pass (`several_men_take_turns` on its 16 seeds); `fair-fight` with `box auto`
  and `box edge 2.5` still ends `won` and takes within a quarter of the baseline's time.
  Must not change: what he throws and when (the picking of punches is moved, not altered), the
  turn tokens. Size 4. After F2.
  Checked 2026-12-04, why `spar-follow` measures 88 with every rule off where the first
  baseline had 86 (`head_yaw_max_deg` 88.1 -> 76.2): not the rules, and not chance. The first
  baseline's build (656344c4) measures 86 again, twice, every number the same; the fight
  branch before it took main (de8610f1, F3 to F5) with `buffer=0&aim=0&react=0` measures it
  exactly, every movement and every number; the 88 came with main merged into the branch
  (51a9e4f1, before the rules were done: `fight.json` was taken there), where the town is
  peopled otherwise (the man in `spar-follow` is person 296, not 290, and the camera stands
  2.98 m off, not 3.32). Main at b86d02bb with the three rules off measures `fight.json` exactly.
  Rules off is the fight as it was; nothing to fix.
  And why `npc-knockdown` `com_out_cm` is 5.56 with `react` on (0.19 off): he is on the floor.
  `npc-knockdown` follows `be-hit` in the batch and starts without `box clear` (it stands him
  on the green, `GREEN`, not `SPAR`), so the boxer of `be-hit` is still after him; with the
  rule on `be-hit` is another fight (as above) and leaves him rocked enough that the boxer's
  next blow puts him down in the settling second before the movement begins (the probe's
  frames: on the floor from frame 30 to 262 of 321, a body shot of person 262's on its way at
  him); his getting up is what the balance checks see (`root_lag_max_cm` 35, `lean_side_max_deg`
  32). With `react=0` the leftover boxer lands a cross and he stays on his feet. Not a fault of
  the rule: the movement measures a fight it does not set up. Not changed (the four old
  movements are kept as `reference.json` has them); the remedy, when that baseline is next
  retaken, is `SPAR` (with `box clear`) in place of `GREEN` for `npc-knockdown`.

- [x] **F6 Punches that can be read, and heard. (taste)** Done 2026-12-04. `boxing/tells.rs`:
  `wind_slower` (how much longer an opponent's heavy wind-up is drawn so the punch lands at his
  style's frames: `Tune::tells`, boxer 20, brawler 22, big lad 26; the hand's way out as quick,
  within a frame of the book), `slipped_open` (0.6 s), and the three sounds `effort` (at a heavy
  wind-up's start, louder by the man's size), `swish` (a miss or a slip), `scuff` (each step of
  a knock-back's feet; the squared-up stance has no stepped feet before F11). `Fighter::mv_wind`
  holds the factor for the move in hand; `tick` spends it in the wind-up only. The coward, the
  bystander and Ladjo keep the book's times (no time is given for them). Rule `tells`
  (`?tells=0`). Numbers (Studio, all rules on, against the build before): animq combat overall
  89 → 89; be-hit 84 → 87, npc-knockdown 98 → 93 (with the leftover be-hit boxer's punches
  later he no longer floors the player before the movement: `com_out_cm` 5.56 → 0.23, and the
  snaps of a man on his feet come back, 8 against `fight.json`'s 4), spar-taken 87 → 85 (the
  blows taken land later: `penetration_cm` 1.08 → 1.4); do no harm all pass. With
  `buffer=0&aim=0&react=0&tells=0` every movement is `fight.json`'s exactly. Scenarios: `boxing`
  15/15, `fair-fight` 11/11 (won at clock 30.27 against 30.4), `fight-feel` 17/17,
  `viaduct-fight` 14/14, `smoke` 8/8. The unit tests: 20/22/26 frames on, the old band off;
  `box_foe_wind` above 0 at least 14 frames before a heavy one lands. Before: opponents' heavy
  punches land 0.25 to
  0.38 s (15 to 23 frames) after they start; fighting-game players call 15 frames "virtually
  unreactable" and 19 near the limit (report 4.1), so only the big lad's can be answered by
  sight. (a) `Tune` gains, by style, how long an opponent's heavy punch takes to land: boxer
  0.33 s (20 frames), brawler 0.37 s (22), big lad 0.43 s (26), the wind-up taking the added
  time (the hand's way out stays as quick: `WIND_UP` by style); jabs and shoves as now; the
  player's own punches as now. (b) A man who has been slipped is open for 0.6 s (0.42 now); a
  plain miss as now. (c) Sound: an effort (a short breath out, by the man's size) at the start
  of a heavy wind-up, a swish for a punch that misses, a scuff for a stepped foot
  (`executor-wasm/main.js` `Sfx`, three new names; `fight.rs` sends them). No voice lines.
  Files: `boxing/tune.rs`, `boxing.rs` (`Move::spec` read through `Tune` by style), `fight.rs`,
  `main.js`. Rule `tells` (off: today's times and no new sounds). Scenario: `fight-feel` shot
  `telegraph`; `viaduct-fight` `telegraph`. Done when: the unit test
  `a_heavy_punch_shows_its_wind_up_before_it_lands` holds the new bands with the rule on and
  the old with it off; in `fight-feel`, `box_foe_wind` is above 0 for at least 14 frames
  before a heavy punch lands; `fair-fight` under `box auto` ends within a quarter of the
  baseline's time (the harness fighter does not use the longer tell, so it should). Must not
  change: daze, costs, reach; the player's timings. The author judges whether the fight got
  better or only slower. Size 3. After F2.

- [x] **F7 The weight of a blow. (taste)** Done 2026-12-04. `boxing/weight.rs`: `pause`
  (round(2 + daze × 22) frames held 2..7 on a clean blow, 8 on a knockdown, 1 on a guard, 2 on
  a guard broken; the presets `box tune pause a|b|scaled`, `Pause`, kept in `Boxing`, not in
  `Tune`, since it is switched in play) and `Shake` (the fight's own: 0..1, added by a blow,
  falling 0.8 a second, drawn as its square × 0.3 m through smooth value noise, a channel an
  axis); `Boxing::impact` takes the outcome and gives the frames; a held blow sends the sound
  `hold` (frames / 10), which `gamepad.js` turns into a pulse as long as the hold. With the
  fight camera off (the follow camera has the picture) a blow still shakes the follow camera.
  Rule `weight` (`?weight=0`). Numbers (Studio, all rules on, against F6's build): animq combat
  overall 89 → 87; spar-follow 100 → 95: the movement's cross is pressed at a fixed time, 8
  frames before he is free with the old 2-frame hold, at the buffer's very edge; a jab's hold
  of 4 puts it 10 before and it is let go (`buffer` keeps 8 frames of steps; a press made in or
  after the hold is kept as F3 says: the app test's press in the hold is thrown after it with
  the hold at 8). spar-range 80 → 79 (the hook from the middle no longer counts: the held
  frames move the scripted presses against the other man), be-hit 87 → 86, npc-knockdown 93 →
  92, spar-taken 85 → 84 (the head turned further on a blow held longer); do no harm all pass.
  With all five rules off every movement is `fight.json`'s exactly. Scenarios: `boxing` 15/15,
  `fair-fight` 11/11 (won at clock 30.65), `fight-feel` 21/21 (its hold lines are now `<= 8`
  and `<= 2` on a guard, and a pass with `rule weight 0` keeps `<= 4` and `== 0`),
  `viaduct-fight` 14/14, `smoke` 8/8. Second pass 2026-12-04: a press no longer ages in the
  hold already (the buffer's clock is the steps'); what lost the cross was that a longer hold
  puts off the moment his hand is back by as much as he sees it, so the same press, as he
  sees it, came 9 stepped frames before he was free, not 7. With the rule on a press is now
  kept 8 frames and as long again as the picture has been held since he was last free
  (`Buffer::hold`, from `Boxing::impact`); spar-follow 95 → 100. spar-range stays 79: the
  hook from the middle is blocked, the brawler's guard drawn by his dice (`mind::watch`, a
  block chance of 0.3), which the holds (no steps, so no draws) bring to another draw; not a
  buffer or a window, and not narrowly fixable. Before: the hit pause is 2 frames (a jab), 3 (heavy), 4 (a
  knockdown), none on a guard; published fighting games hold 8 to 13, and one formula gives
  about 8 to 15 for a heavy blow (report 4.9). (a) `Tune::pause`: frames = clamp(round(2 +
  daze × 22), 2, 7) for a clean blow (a 0.07 jab 4, a 0.165 cross 6, a counter hook 7), 8 for
  a knockdown, 1 for a punch on a guard, 2 for a guard broken. (b) The fight's shake becomes
  its own number in `Boxing` (0 to 1, added by a blow, falling 0.8 a second, drawn as its
  square, smooth noise with a channel an axis: report 4.9), no longer `cam.shake` which the
  rest of the game writes to. (c) Rumble follows the pause's length (`gamepad.js` `RUMBLE`:
  the pulse as long as the hold). Files: `boxing/tune.rs`, `fight.rs` (`Boxing::impact`,
  `box_camera`), `gamepad.js`. Rule `weight` (off: 2 / 3 / 4 and the old shake). Scenario:
  `fight-feel` shots `hit-pause`, `after-the-pause`, `blocked` (its `expect box_hitstop <= 4`
  and `== 0` lines become the rule's values, and a second pass with `rule weight 0` keeps the
  old ones). Done when: `box_hitstop` shows the frames above; `app::tests`'s hit-pause test
  passes for both; a press made during the hold is thrown after it (F3). Must not change: the
  game clock's total over a fight by more than the frames held; the follow camera's shake out
  of a fight. The author chooses the numbers by playing: bring 3 / 5 / 7 and 4 / 6 / 8 as
  `Tune` presets he can switch (`box tune pause a|b`). Size 3. After F2.

- [x] **F8 A step that closes the distance.** Done 2026-12-04, short of two bands (below).
  `boxing/footwork.rs`: `lunge(d, mv, held_back)` (the step wanted, `d` less the punch's best
  distance, 0 .. 0.45 m; none behind a guard, half tired; none for a shove), `reach(mv)` (where
  a punch now counts: best + 0.10 m) and `Lunge` on `Fighter` (begun when the punch is thrown,
  spent as a knock along his heading, eased, over the punch's whole way to its moment; it
  follows a man who walks off, up to the most, and stops if the punch is stopped). The player's
  goes through `Sim::shove` from `Fists::hands` (`lunge_his`), an opponent's into his knock in
  `fighter_update`; the old 1.3 m/s push runs only with the rule off. `fight.rs` counts a punch,
  aims it (`aim_of_him`, `aim_of_man`) and tests a man's punch on the player by `reach_of`.
  Rule `lunge` (`?lunge=0`). Not as the task has it: the cross's best distance is 1.02, not
  1.10 (at 1.10 the fist was drawn 4.5 cm short of his head: `render::animq`'s test); the slack
  is 0.10, not 0.15 (at 0.15 a cross counted from 1.17 m was 13.6 cm short; at 0.08 the
  harness's fighter lost `a_fair_fight_is_counted_and_pays_a_purse`); the step runs the whole
  way to the punch's moment, not only the wind-up, so a man who moves is followed; and his feet
  glide as under the old push: stepping them by `shuffle` put a planted foot through the ground
  on the green's slope (`spar-follow` penetration 0.65 to 5.7 cm) and lowered the drawn hips by
  up to 9 cm that `aim.rs` does not know of (the fist then 4.5 cm off his head), so planted feet
  wait for F11. Numbers (Studio, all rules on but `glance`, against `ed5784cd`): `spar-range`
  `fist_gap_cm` near / mid / far, jab 0 / 1.3 / 23.8 → 1.2 / 1.1 / 0.6, cross 2.0 / 4.7 / 31 →
  0.9 / 3.7 / misses, hook -0.2 / 6.2 (on his guard) / 2.3 → 0.2 / 7.9 (on his guard) / misses,
  body 0.2 / 0.3 / 6.9 → 0.3 / -0.1 / 0; every clean punch within 6 cm. The movement's far cross
  and far hook are set at the old reach + push (1.60 and 1.38 m off): 0.45 m of step leaves them
  past where a punch now counts, so they miss (`counted` 1 → 0, missed band). `be-hit`: the
  boxer's crosses, 22 to 31 cm short from 1.32 m before, now arrive (0 to 8 cm) and the player's
  head is turned by them up to 140° (`head_yaw_max_deg` 100 → 140: AN18's, now that the blows
  land; held to 75° since by the rule `neck`, AN18: 74.9). `spar-follow` `hand_off_cm` 1.65 → 16.7: the jab after the slip is at nobody (the
  cross before knocks the man to 1.84 m and nothing creeps the player after him now), and its
  book line is out of reach of a shoulder still back from the slip (missed band). `guard-punch`
  `jab:` latency 0.017 s and t90 0.05 s as measured, unscored at first (its curve was called
  `none`: the pose ends next to where it started with no push after it, so its progress went
  from a tenth to nine tenths in one frame; `measure.mjs` `shape` now calls that front-loaded,
  and it is scored again: latency 100, t90 50). Squared-up slides (`spar-footwork`)
  23.57 / 65.84 cm a step against 23.56 / 65.85. Combat batch 89 → 88. In the unit test's fair
  fights (`box auto`) every punch that counted landed 0.77 to 1.09 m off, at or just past its
  best distance (`fair-fight`'s fist gaps are not measured by animq). A jab from 1.6 m arrives
  1.15 m off, the very edge (with F9 a glancing blow); from further it misses. `fair-fight`
  11/11, won at clock 30.72 against 30.67, `boxing` 15/15, `fight-feel` 21/21, `viaduct-fight`
  14/14, `smoke` 8/8. With every rule off the combat batch is `fight.json`'s exactly.
  Before: a punch counts out to `reach + 0.05` m between the
  two men's middles, but a jab's fist is drawn 0.98 m ahead of the thrower and the other man's
  face is about 0.1 m ahead of his middle: at the far edge of reach the fist stops 20 to 40 cm
  short (the hook worst). The player gets a fixed push of 1.3 m/s behind every punch whatever
  the distance; opponents get none. `boxing/footwork.rs`: `fn lunge(d: f32, mv, tune) -> f32`:
  the step wanted is `d` less the punch's best distance (`Tune`: jab 1.05, cross 1.10, hook
  0.75, body 0.95: where F4's fist meets him with the arm not locked), held to 0 .. 0.45 m, and
  nothing if he is being held back (a guard up, tired: half). It is spent as a knock along his
  heading over the wind-up (so that he has arrived when the hand goes out), with the lead foot
  stepped by `Fighter::shuffle`'s feet (one step, the lead foot, then the rear dragged up), for
  the player and opponents alike. With it the reach test's slack comes down: a punch counts when
  `d` at its moment is within the best distance + 0.15 m. Files: `boxing/footwork.rs`,
  `boxing/tune.rs`, `fight.rs` (the push in `box_input`, a call where an opponent throws).
  Rule `lunge` (off: the fixed push and today's reach). Scenario: `boxing`, `fair-fight`;
  animq `spar-range`. Done when: `fist_gap_cm` at most 6 at every distance a punch counts
  from; of punches that count in `fair-fight`, none has a gap over 8; squared-up
  `slide_cm_per_step` during a lunge no worse than the baseline; a punch thrown from 1.6 m
  misses and looks it (shot). Must not change: a punch's time and worth; `fair-fight` under
  `box auto` still `won`, its length within a quarter of the baseline. Size 4. After F4.

- [x] **F9 Clean, glancing, and each punch's distance.** Done 2026-12-04, short of one band
  (below). `boxing/contact.rs`: `Contact { Clean, Glancing }`, `Quality` (the contact and its
  worth), `quality(d, off, mv, far)`, `Outcome::Glanced { down, daze }`; `resolve_at` and
  `land_at` take the quality (`resolve` and `land` are them at full worth, so their callers are
  as they were). A glancing blow: its daze and body wind by its worth, `take` at 0.4 of a clean
  one's, no stagger, stumble or stop, the block's knock, no hit pause (`weight::pause` 0) and no
  shake; it counts in `box_landed` (and can put a man down if it brings his daze to the line)
  and in the new `box_glanced`; `box_last` `jab:glancing` (on the player `you-glanced`).
  `fight.rs` `met` asks `quality` with the rule on. Rule `glance` (`?glance=0`). Not as the
  task has it: on the far side full worth is kept only 0.05 m past the best distance, not 0.12:
  with F8's slack of 0.10 no punch that counts would ever be short of full worth by distance.
  New scenario `fight-range` (the man held with `box foe near`; `rule react 0` so he neither
  slips nor guards): a jab from 1.595 m (the step of 0.45 leaves it at the far edge) glancing,
  from 1.05 clean, from 0.62 glancing (smothered); a hook from 1.295 glancing, from 0.75 and
  0.62 clean; 8/8. Unit tests: the factor at the far edge (0.55), between (0.7 .. 1), the best
  distance (1), toe to toe (0.6 for the jab and the cross, 1 for the hook and the body shot)
  and wide (0.6); a glancing blow's daze is its worth of a clean one's, it shows less, with no
  stagger or stumble, and at full worth a blow is the clean one it was. Numbers (Studio, all
  rules on, against F8): `fair-fight` won at clock 30.78 against 30.72 (and 30.67 before F8),
  11/11; glancing 0 of 4 landed, short of the band of a tenth to a third (missed). In eight
  fair fights of the unit test's kind (each style, `box edge` 1 and 2.5) 3 of 121 landed
  punches glanced: with F8 the step brings nearly every punch to its best distance (the jab
  1.05 to 1.09 m, the cross 1.00 to 1.05), so a punch
  glances only when the step falls short (a hook from 0.84, a body shot from 1.04) or the man
  is on top of him; a player who throws from anywhere will meet more. The band was not chased
  by narrowing full worth round the best distance: that would take worth from a clean punch at
  its best distance, which must not change. The combat batch 88 (the same as F8's but for the
  head's turn in `spar-taken`, 117° → 107°, and `spar-follow` `snaps` 1 → 0, run to run);
  `boxing` 15/15, `fight-feel` 21/21, `viaduct-fight` 14/14, `smoke` 8/8. With every rule off
  the combat batch is `fight.json`'s exactly. Blocked and slipped outcomes are untouched code.
  Before: every punch that counts is worth the
  same wherever it is thrown from. `boxing/contact.rs` gains `fn quality(d, off, mv, tune) ->
  Contact { Clean, Glancing }` and a factor: full worth within 0.12 m of the punch's best
  distance (F8's table), falling to 0.55 at the far edge and, for the straight punches, to 0.6
  smothered (closer than 0.7 m: no room; hooks and body shots are at their best there); 0.6
  also when he is more than 0.6 rad off the thrower's front. Under a factor of 0.7 it is
  `Glancing`: `resolve` gives the reduced daze, the reaction is `Hit`'s at 40% with no stagger,
  no stumble and no hit pause, the sound the block's knock, and `box_last` says `jab:glancing`.
  Files: `boxing/contact.rs`, `fight.rs` (`resolve` takes the `Contact`), `harness/docs/fight.md`.
  Rule `glance` (off: every hit clean). Scenario: `boxing`; new scenario `fight-range` (a jab
  from the far edge, the best distance and toe to toe; a hook the same: `expect box_last ~
  glancing`, `~ clean`). Done when: unit tests for the factor at the five distances; in
  `fair-fight` under `box auto` between a tenth and a third of landed punches are glancing
  (a new snapshot field `box_glanced`); the fight still ends `won` within a third of the
  baseline's time (retune `box edge` in the scenario, not the book, if not). Must not change:
  blocked and slipped outcomes; a clean punch's worth at its best distance. Size 3. After F8.

- [x] **F10 A ring-side camera for the fair fight. (taste)** Done 2026-12-04, short of one band
  (below). `boxing/ring.rs`: `ring_view(sep, base, side, orbit)` (the side, 1 or -1, in place of
  `cur`: it is kept, not worked out afresh each frame), `Side` (taken first from where the
  camera is; given up only when the heading it wants has been blocked a second and the other
  side's is clear), `turn` (eased, never over a quarter turn a second). In `box_camera`, with
  the rule on, of the clear headings round the one wanted the one nearest side-on is taken (not
  the one nearest where the camera is: that held it end on, by the onlookers behind its own
  place). The distance is 2.3 m + 0.6 × their separation, not 3.2 m: with the camera's 58°
  picture the task's 3.2 m + 0.6 puts 1.2 m between them across a seventh of the picture's
  width, not a fifth. Rule `ringcam` (`?ringcam=0`). New animq movement `bout-camera` (a bout
  with the brawler at the Fair Field, the man held 1.3 m off, round him 3.4 s each way) and its
  measures `pair` (`harness/docs/animq.md`); `fight.json` retaken with it (all rules off; the
  other eight movements the same in every number). Numbers (Studio, `bout-camera`, the rule off
  → on): `other_off_screen_pct` 0 → 0, `off_screen_pct` 0 → 0, `occluded_pct` 0 → 0,
  `cam_turn_max_dps` 218 → 90, `pair_span` 0.127 → 0.138 (band: at least 0.18), the movement
  88 → 91; the eight other combat movements the same in every number as F7's build. The band
  not met: circling him at the stance's 2.5 m/s, 1.3 m off, turns the line between them about
  108° a second, faster than the camera may turn, so over a full turn it falls 60° behind:
  side-on (72°) at the start, nearly end on by the end of one way round (`pair_span_min`
  0.01), and well round (120°) at the end of the other. The two asks cannot both be met at that
  speed; the author chooses (a faster turn, or the drift). Scenarios: `boxing` 15/15,
  `fair-fight` 11/11 (won at clock 30.63), `fight-feel` 21/21, `viaduct-fight` 14/14 (the set
  piece's camera untouched), `smoke` 8/8. Before: the fight camera stands 0.75 rad
  (43 degrees) off the line between the men, over his right shoulder: the gap between them,
  which is what he must judge, runs mostly into the picture, where distance is hardest to see
  (report 4.12). In a bout (`Boxing::bout` is some, not a story's set piece, one opponent) the
  wanted heading becomes the line's + 1.25 rad on the side the camera is already on (never
  swapping sides while the men circle: the side changes only when the wanted heading is blocked
  for more than a second), the distance 3.2 m + 0.6 × their separation, the height 1.45 m, the
  look-at the midpoint; the mouse still swings it ± 1.5 rad and the onlooker and wall rules
  stand. The controls do not change (forward is towards him), so left and right circle. Files:
  a `fn ring_view(sep, base, cur, orbit) -> (yaw, dist, high)` in `boxing/ring.rs`, called from
  `box_camera` in place of the tuple it builds. Rule `ringcam`. Scenario: `fair-fight` shots
  `round`, `count`; `fight-feel`. Done when (animq `camera` measures on a new `bout-camera`
  movement: a bout, both men circling a full turn each way): both men on screen every frame
  (`off_screen_pct` 0 for each), the gap between them at least 18% of the picture's width at
  1.2 m apart (a new measure `pair_span`), `occluded_pct` no worse than the baseline, the
  camera's yaw never turning faster than 90 degrees a second. Must not change: the street
  fight's camera, the viaduct's set piece, `rule camera`. The author plays both and chooses the
  default. Size 3.

- [ ] **F11 A boxer's feet.** Squared up, the legs are the walking gait with the knees bent and
  the thighs offset (`render/people.rs` `leg_angles`: `bx_stance`), at up to 2.5 m/s: the feet
  swing through and pass each other as in a walk. Boxers step and drag: the foot nearer the way
  he goes steps first (the lead foot going forward, the rear going back), the other follows by
  the same amount, the feet never cross or come together, a foot that is down stays where it
  is, the hips stay low (report 4.5). `boxing/footwork.rs`: `struct Stance { planted:
  [(f32, f32); 2] in the world, phase, moving foot }` held by the fighter's drawn figure (with
  `HumanGfx::guard`, not `Sim`), stepped from his capsule's travel: when the capsule has moved
  more than a step's trigger (0.12 m) from where the planted feet put his middle, the foot on
  that side steps (0.14 s, lifted 4 cm) to its place in the stance about where the capsule will
  be when it lands (its velocity × the step's time), then the other; a pivot when his heading
  has turned more than 12 degrees from the feet's (the rear foot swings round the lead). The
  legs are solved to the planted points (two-bone IK, as AN7 plans for the gait: share its
  solver if it has landed, else a local one behind the same function), the pelvis kept between
  the feet. The blow's knock-back steps (`Fighter::feet`) and F8's lunge use the same planted
  feet. The stance's top speed comes down to what the steps can cover without the hips leaving
  the feet (`Tune::stance_speed`, to be found: start at 1.8 m/s, 2.4 with run held): that is
  the one number of play this task changes, and it is behind the rule. Files:
  `boxing/footwork.rs`, `render/people.rs` (one hook in `leg_angles`, one where the figure is
  kept), `fight.rs` (`box_speed` reads `Tune`). Rule `shuffle` (off: the gait and 2.5 m/s).
  Scenario: `boxing`; animq `spar-footwork`, `guard-punch`, `be-hit`. Done when:
  `spar-footwork` `slide_cm_per_step` at most 1.5 and `slide_pct` at most 5 (walking's bands),
  `intersect_max_cm` "feet crossed" 0, the feet never nearer than 20 cm or further than 75 cm
  apart, `com_out_cm` at most 2, `root_lag_max_cm` 0 (the capsule is the truth: the feet
  follow it, he is not drawn elsewhere), `snaps` no more than the baseline. Must not change:
  the gait out of a fight; punches' poses above the hips; the three scenarios' results. Size 8.
  After F1; best after AN7 (`animation.md`).

- [x] **F12 A ring that holds both men, and an opponent who uses it.** Done 2026-12-04.
  `boxing/ring.rs`: `edge` (the line 3.5 m from the middle, `LINE`, where the clamp held the
  other man; the soft band 0.7 m inside it; past the line a man going along it is drawn back to
  it at no more than a tenth of his pace across, since a step along a circle ends a hair outside
  it and walking round the edge for 5 s put the player 0.1 m out; a man stood still where a blow
  put him is left there), `Jumps` (the snapshot's `box_ring_jump`). The player's limit is a
  new method of the step's `sim::Fighting` hook beside `top` (`edge`, `Boxing::box_edge`), called
  in `sim/moves.rs` `foot` on his velocity after `move_state`, not in a roll: `top` is a speed,
  and a limit by the way out needs the velocity. `boxing/mind.rs`: `corner` (every step of his
  turn in a bout), `Mind::circling_out` (no punch of his own while he is: `think`), `RingTune`.
  He circles out for 1.5 s at the most and then, pinned, fights his way out; the time comes
  back at half the pace while he is away from the edge, so the spell does not re-arm at once.
  Knocked past the line he goes round toward the middle and steps back in (`back_in`, 0.8 of
  his pace). `box auto` past the line walks back to the middle first (`auto_back_in`). Rule `ring` (`?ring=0`: the clamp, the player loose
  to 6.9 m, the dice's drift). Numbers (Studio, the same build, `ring=0` → on; every other
  rule on): `fair-fight` 12/12 → 12/12 with its new check `expect box_ring_jump < 1`: 76.8 cm
  → 0 (with the rule off the clamp set the other man's place 0.77 m in one step; with it off
  the check fails, which is what it is for), won at clock 30.62 → 30.77, 4 landed and 0 taken
  both; `boxing` 15/15, `fight-feel` 21/21, `viaduct-fight` 14/14, `smoke` 8/8 both ways; the
  story's bout (`story-06-the-horse-fair`, the dealer, `box auto`, `box edge 4`) won 6 runs of
  6 at clock 57.75 to 58.32 (58.0 with `ring=0`), 4 knockdowns, 11 landed, 0 taken; `fair-fight`
  three times more, won at 30.48 to 30.62, jump 0. The combat batch with every rule on: the same in every check
  with the rule on and off (overall 89; four numbers of `bout-camera` in the second decimal,
  `slide_total_cm` 2399.53 → 2399.55); with every rule off (`ring=0` added) `fight.json`'s in
  every number; do no harm passes. Unit tests: `ring::tests` (walking out stops at the line,
  no step longer than his speed; a set of his place shows as a jump), `ring::bout` (on the
  simulation: the player backing away and round at a sprint stays inside the line, with the
  rule off he goes 1 m past it; knocked through 4 m, or out by a roll with his hands down, he
  has walked out after 3 s and not before; a man started between the player and the edge is on
  the middle's side within 4 s, four styles), `mind::tests::he_cuts_the_ring_off...`.
  Changed from what is written below: the player has walked out past the onlookers' line (4.4
  m), not 6.9 m, with the rule on (held at 3.5, he could never walk to 6.9; only a roll or a
  blow takes him past 4.4). Found: the referee stands 3.4 m out, inside the soft band: a man
  going round the edge into him is shouldered round him past the line (to 3.7 m, then drawn
  back); the unit test moves him aside. The first try of (b) stuck the story's bout for good: the
  dealer, knocked past the line and resting, stood straight out from the player, where "the
  side between him and the middle" is neither; now on the far side he goes round either way,
  and past the line he keeps circling in. That version still won the story's bout late (clock
  101.5) and on the merge slot lost it one run in three: the circling re-armed each time the
  dealer stepped 1.2 m in, the dealer knocked past the line stayed out of the player's reach (the
  player held at the line, `box auto` pressing forward into it), and (the likely loss: not
  caught in a run here) the player knocked past the onlookers, resting under `box auto`, stood
  there until he had walked out. The three fixes above answer each. Before: In a bout the opponent's
  place is clamped to 3.5 m from the middle each step (`fighter_update`: a hard set of `h.x`,
  `h.z`), the player is not held at all and loses by standing 6.9 m out for 3 s. (a)
  `boxing/ring.rs`: `fn edge(pos, centre, r, v) -> v`: within 0.7 m of the onlookers' line the
  part of a man's velocity that goes outward is taken off in proportion, to nothing at the
  line: the same for the player (through `box_speed`'s hook, as a velocity limit, not a set of
  his place) and the opponent, replacing the clamp. Leaving is still possible by the roll or by
  being knocked through, and still loses after 3 s. (b) `mind.rs`: cutting off the ring: when
  the player is within 1.5 m of the edge the opponent's sideways drift is no longer dice
  (`strafe` every 1.2 to 2.8 s) but the side that keeps him between the player and the middle;
  and when he himself is within 1.2 m of the edge he circles out toward the middle before he
  throws. Files: `boxing/ring.rs`, `boxing/mind.rs`, `fight.rs`. Rule `ring`. Scenario:
  `fair-fight`; new unit tests (a man walking outward stops at the line without a jump in his
  place; an opponent started between the player and the edge is on the middle's side within
  4 s). Done when: in `fair-fight` neither man's place moves by more than his speed × dt in any
  step (no clamp jump: a snapshot check), the player holding forward at the edge stays inside,
  `onlookers` and the count as before. Must not change: street fights; the onlookers (they do
  nothing new: see the questions). Size 3. After F5.

- [x] **F13 A fight that wears. (taste)** Done 2026-12-04. `boxing/wear.rs`: `wear` (a body
  shot taken, a punch of his own that met nothing or was slipped, one blocked, a knockdown: the
  numbers below, as `Tune::wear`), `rested`, `rocked` (power × 1 − 0.3 × his daze over a half),
  `cost`; `Fighter::wind_top`, under which `tick` keeps his wind. The player's own punch at
  nobody wears him only while a fight is on (a bout, or a street fight not yet quiet): punching
  the air alone would wear a top nothing makes whole again. Made whole in `begin_bout`,
  `end_bout` and `street_over`; an opponent's top is his for as long as he is a fighter. The
  panel gains `top` (with the rule on), his bar as long as it (`main.js` `drawFight`); in a fair
  fight that is not a story's the other man's `st` is left out and his bar hidden. Rule `wear`
  (`?wear=0`). Numbers (Studio, all rules on, against F10's build): the combat batch the same
  in every number (87; no movement lasts long enough to wear); a fair fight against the big
  lad under `box auto` (`box bout big`, `box edge 2.5`) won at clock 44.12 against 44.10;
  `fair-fight` 11/11 (won at clock 30.68), `boxing` 15/15, `fight-feel` 21/21,
  `viaduct-fight` 14/14, `smoke` 8/8; `opponents_tire` and the unit test pass. With every rule
  off the combat batch is `fight.json`'s exactly. Before: wind comes back in full in 12 s with the hands up, so
  the tenth exchange is like the first, and being dazed does not weaken a man's own punches.
  `Fighter` gains `wind_top` (1.0 at the start; stamina cannot rise above it), worn by: a body
  shot taken (0.03 × power), a punch of his own that missed or was slipped (a quarter of its
  cost; one that landed nothing, one blocked an eighth), a knockdown (0.08); never under 0.45;
  restored when the fight is over (the bout ends, or the street has been quiet). And `power()`
  is × (1 − 0.3 × how dazed he is over 0.5). The body shows it by what is already there (the
  tired pose is driven by `stamina / 0.5`: a low top keeps him in it); the HUD's bar shows the
  top as its length. Files: `boxing.rs` (`Fighter::tick`, `throw`, `power`), `boxing/tune.rs`,
  `fight.rs` (`resolve`'s body shot, `street_over`, `begin_bout`), `main.js` (`drawFight`).
  Rule `wear`. Scenario: `fair-fight` against the big lad (`box bout big`). Done when: unit
  tests (thirty missed hooks leave a top under 0.7; ten landed leave it at 1; it is back after
  the bout); `opponents_tire` passes; `fair-fight` under `box auto` still `won`, within a third
  of the baseline's time. Must not change: a fresh man's first exchanges (identical until
  something wears). The author judges whether long fights now have a shape. Size 3. After F2.

- [ ] **F14 The fist is what hits.** Only after F4, F8 and F11, and only kept if it passes.
  Replace the reach-and-cone test at a punch's instant by the fist's own path: `boxing/contact.rs`
  `fn sweep(att_pose_prev, att_pose_now, vic_pose, rel) -> Option<Where>`: a sphere of 7 cm
  swept from the fist's place last step to this step (both from `boxing::pose`, in the core)
  against the other man's head (a sphere of 11 cm at his drawn head, moved by his slip, duck
  and lean) and trunk (a capsule), from 2 steps before the book's moment to 3 after; the first
  touch is the hit, and what it touched says head or body. A slip then works because the head
  is not there (the table of what beats what goes), and a guard because the forearms are (two
  more capsules, only while `block`). A per-punch "already hit" stops a second touch. Files:
  `boxing/contact.rs`, `fight.rs`. Rule `sweep` (off: reach and cone, the table). Done when:
  a unit test of 10,000 dice-made exchanges (distances, headings, slips, guards) agrees with
  the old rules in at least 95%, and every disagreement is one the picture supports (listed by
  kind in the commit message); no punch counts with the fist's nearest approach over 8 cm from
  him; `fair-fight`, `boxing`, `fight-feel` pass; a step costs no more than 0.05 ms more with
  six fighters. If the agreement is under 95% or the fights feel random to the author, leave
  it off and write what was learnt here. Size 6.

- [ ] **F15 (dropped 2026-12-03: the author keeps the buttons) The right stick is his body (gamepad). (taste)** Squared up, the right stick only
  swings the camera. Try it as the upper body: pushed left or right past half is a slip that
  way, pulled back a duck (the same `Fighter::evade`, through F3's buffer), each once a push
  (the stick must come back inside a third before another); the camera's swing moves to the
  d-pad's left and right while squared up. B stays a slip. Files: `executor-wasm/gamepad.js`,
  `controls.js` (the list of keys). Page switch `?padlean=0` (the page's own, not a core rule:
  nothing in the core changes). Scenario: none in the harness (a pad's sticks are not scripted
  beyond `gp.state()`): a unit check in `gamepad.js`'s self-test that a push past half sets
  `c` with `a` or `d` once. Done when: the author has played a bout on a pad both ways and
  chosen. Must not change: keyboard and mouse; the pad out of a fight. Size 2. After F3.

- [ ] **F16 A guard raised at the right moment. (taste)** A guard held soaks a head punch at a
  cost. Add the timed one: a guard raised in the 7 frames (`Tune::parry`, 0.117 s) before a
  head punch's moment turns it aside: no guard lost, no daze, the thrower's hand knocked wide
  (the `landed == 2` recoil, larger) and him open (`whiff`) for 0.5 s; body shots cannot be
  turned (as now they go under). Holding the guard down from earlier is the plain guard.
  Opponents do it by `mind.rs` only for a punch they have seen in time (F5), at half their
  `block` chance, boxers only. `resolve` gains `Outcome::Turned`; `box_last` `cross:turned`.
  Files: `boxing.rs` (when the guard went up: `Fighter::block_at`), `fight.rs` (`resolve`),
  `boxing/mind.rs`, `harness/docs/fight.md`. Rule `parry`. Scenario: new `fight-parry` (the
  foe's cross wound up by `box_foe_wind`, Space pressed at 0.8: `expect box_last ~ turned`;
  pressed at 0.2 and held: `~ blocked`). Done when: the unit tests of the window's two edges;
  `fair-fight` under `box auto` unchanged in result (the harness fighter holds, never times).
  Must not change: the held guard. Size 3. After F5, F6.

- [ ] **F17 Getting up is his to do. (taste; needs the author's answer to question 4)** On the
  floor in a bout the player waits 4.4 s and stands, or 12.5 s and is counted out, with nothing
  to do. If the author wants it: the time down is no longer fixed; he is up when a "gather"
  number reaches 1, raised by presses in a steady beat (a press within 0.15 s of the beat, once
  a second, adds a quarter; off the beat a tenth), started lower each time he has been down
  (0, −0.4, −0.8) and by his wind's top (F13), so that a third knockdown can be got up from,
  barely. No new screen: the referee's count is the clock, his breathing the beat (the sound of
  it, and the chest). Files: `boxing/ring.rs` (`struct GetUp`), `fight.rs` (`player_down`,
  `update_bout`). Rule `getup` (off: the fixed times). Scenario: `fair-fight` gains a part
  where he is put down (`box daze 0.99`) and the harness taps on the beat: `until bout ==
  round`. Done when: on the beat he is up by a count of 5 the first time and 8 the second; with
  no presses he is up at 9 the first time (never worse than now for a player who does not know)
  and counted out the third. Must not change: opponents' get-ups; street fights. Size 3.

- [ ] **F18 (dropped 2026-12-03: no touch) Fists on a touch screen (blocked: the game has no touch controls yet).** When the
  touch controls exist (`mobile.js` says they are not ready), the fight's layer over them:
  squared up, the game already owns his facing, so the right half of the screen is the hands
  and body, with no pretend buttons for punches: a tap on its left or right side is the lead or
  the rear hand (jab, cross), a swipe sideways the hook, a swipe down the body shot, a swipe
  down with two fingers a duck, a two-finger hold the guard, a quick swipe left or right on the
  left half over the move stick a slip (report 4.13). Through F3's buffer. Files:
  `executor-wasm/` only. Page switch `?touchfight=0`. Done when: the touch controls' own task
  lands and names its test. Size 3 then.

- [x] **F21-F23 Mallone goes down: Ladjo's bottle, how hurt a man is, a winded man.** Done
  2026-12-05, at the author's word after "he won't go down" in the viaduct fight
  (`viaduct-close`, from commit dd86e0f2: pressing in and punching left Ladjo blown, his punches
  at 0.6 of their power and 1.4 times slower, and the HUD's bar of Mallone's wind read as his
  health). The author's choices: "Ladjo should not get tired fighting, thats always been our
  advantage"; "Show his hurt"; "Winded = easier to hurt". Three rules, each on by default:
  **`bottle` (F21)**, `boxing/bottle.rs` `keep`: while a fight is on (a bout, a street fight not
  yet quiet, or squared up) the player's wind and its top are kept full at the end of
  `update_boxing`, so he is never tired in one and his punches keep their power and pace; his
  head is not his wind (dazed and put down as before); opponents tire as they did; wear (F13)
  is left for them. No line or text says so. **`hurt` (F22)**: the panel gains `hurt` (the
  channel `panel_fight`), and with it the page draws a thin red bar of each man's daze under
  his name (`main.js` `drawFight`, `index.html`, `styles.css`), Ladjo's under his wind; the
  other man's `st` is left out in every fight (as F13 did for fair fights), his body showing
  his wind. **`winded` (F23)**, `boxing/winded.rs`: the player's punch does more daze to a man
  out of wind, from a wind of 0.5 down (where the tired pose begins) to 2.5 times at the tired
  line and under (`Tune::winded`); an opponent's head does not clear while he is blown (under
  the line, or backing off until 0.55); a glancing blow resets `since_hit` as a clean one does.
  1.5 at the tired line alone, as first asked, did not shorten either viaduct scenario (a man
  is under the line only a moment before he backs off). New scenario `viaduct-steady`: the
  same close fight at 3.7 s a round (jab, cross, hook, body, then a breath) where
  `viaduct-close` takes 2.2. Numbers (Studio, every rule on, against the same build with the
  three off, which is main 04749f63's fight): `viaduct-close` Mallone down for good between
  28.9 and 36.2 s (states 7.5 s apart; its per-round twin 31.0 s, and 28.4 to 31.3 s with the
  start moved a frame or three), first down at 12.8 s; before, no knockdown in 76 s (one in
  the per-round twin, at 33.9 s). `viaduct-steady` down for good between 22.8 and 33.9 s; its
  per-round twin 60.2 s, and 44.0, 63.9, 35.5 s with the start moved: the second knockdown
  at a steady pace swings with a frame's timing and is over the band of 30 to 45 s in half
  the runs (a man backing off behind his guard is hard to reach at that pace); before, no
  knockdown in 95 s. Ladjo's `box_stamina` 1.00 in every state squared up (before 0.00 to
  0.12 in `viaduct-close`). `fair-fight` (`box auto`, `box edge 2.5`) won 18.9 s after
  `round` three times, against 18.9 s (Ladjo did not tire there before either: 0.97 left);
  the horse fair's bout (`story-06`, `box edge 4`) 40.1 s from round to won three times,
  against 48.6 s (a sixth shorter: 10 landed against 13). Passing: `viaduct-close` 7/7,
  `viaduct-steady` 7/7, `fight-feel` 21/21, `boxing` 15/15, `fair-fight` 12/12 (3 times),
  `fight-range` 8/8, `viaduct-fight` 14/14, `story-06-the-horse-fair` 20/20 (3 times),
  `story-05-crossing-over` 29/29, `smoke` 8/8; no story fight changes its winner. With every
  rule off the combat batch is `fight.json`'s exactly. Unit tests `he_does_not_tire_in_a_fight`,
  `a_winded_man_takes_more_daze`, `a_blown_mans_head_does_not_clear`,
  `a_glancing_blow_keeps_his_head_from_clearing`; `stamina_and_guard_run_down_in_a_fight_and_come_back`
  runs with `bottle` off. The author plays it: the viaduct fight pressed in close, and at an
  easier pace.

## Order and what can run together

| Batch | Tasks | Together? |
| --- | --- | --- |
| 1 | F1; F2 | the two in parallel (harness and probe; `fight.rs`) |
| 2 | F3; F4; F5 | in parallel after F2 (F4 also after F1): different files under `boxing/` |
| 3 | F6; F7; F10; F13 | in parallel; each waits for the author to play it |
| 4 | F8 → F9; F12 | F8 then F9 (one agent); F12 beside them |
| 5 | F11 | alone (it is the big one; after AN7 if that is near) |
| 6 | F14; F15; F16; F17 | as the author answers; F14 last of all |
| later | F18 | when touch controls exist |

About 62 agent-hours without F18. The first batch is 8, the first five tasks 18.

Belongs elsewhere, not repeated here: the head turned 120 degrees by a blow (AN18), the get-up's
tail and the ground penetration out of the ragdoll (AN4 in `animation.md`),
the guard going up with no shape (AN11), the viaduct fight's own one-on-one rules and Mallone's
way of fighting (S23 in `story.md`).

## Questions for the author

1. **Hit pause** (F7): 2 / 3 / 4 frames now. Longer, scaled by the blow, and a frame on a
   guard? You choose between presets by playing.
2. **Slower heavy punches for opponents** (F6): 20 to 26 frames so they can be answered by
   sight, and a longer opening after a slip. Better, or only slower?
3. **The camera in the ring** (F10): nearer side-on in fair fights so the gap shows, the
   shoulder view kept for the street?
4. **Getting up** (F17): should the player have something to do on the floor, or is waiting for
   the count right for this game?
5. **A timed guard** (F16): a guard raised just in time turns a punch aside and opens the man.
   Wanted, or one thing too many?
6. **Wear** (F13): should long fights grind a man down (a top to his wind that body shots and
   misses lower)? And should the other man's wind bar go from the screen in fair fights once
   his body tells it?
7. **The pad's right stick as his body** (F15), with the camera's swing moved to the d-pad?
8. **Bare knuckles: does a head punch cost the hand?** It is the mechanic that would most set
   this apart from gloved boxing (the head hurts him more, your hand pays, the body is the safe
   work). It adds a thing to track and show. No task until you say.
9. **Rounds or to a finish.** The report recommends what we have: no rounds, a knockdown is the
   break. Open: is the break a count of ten (now), or the older form (half a minute, then both
   men back to a mark in the middle)? That changes how the fair fight is presented, so it is
   yours and may be the story's.
10. **Giving in.** Traditional fair fights end by a man going down for good or by one saying he
    has had enough. Should an opponent (by style, when worn and dazed) be able to give in, and
    should the player? It would need a gesture and perhaps a line: story, not a task here.
11. **The onlookers.** In some games the crowd pushes a fighter back in. F12 holds both men at
    the edge without the onlookers doing anything new. Should they react at all (step back,
    lean in, a noise on a clean blow)? How they behave is portrayal: yours to say.
12. **Holding and wrestling.** Real fights have clinches, and the referee parts them. We have a
    shove only. A clinch would need new poses for two bodies together and a referee who moves:
    a large piece of work, and how the referee acts is portrayal. Wanted at all?
13. **Touch** (F18): when touch controls come, taps and swipes for the fists as sketched, or
    on-screen buttons like the pad's?
14. **A man who waits.** The styles are brawler, boxer, big lad and coward; boxing also knows
    the counter-puncher, who waits for a miss. A fifth style is a row in a table, but who in
    the story fights that way is the story's: no task until you say.

## The author's answers (2026-12-03)

The story stays as it is: these improve the fight's play and mechanics only. No new scene, no
change to who fights whom or why, no new line of dialogue without the author asking.

1. Hit pause (F7): as the report recommends (longer, scaled by the blow, a frame on a guard).
2. Slower heavy punches for opponents (F6): yes.
3. Ring-side camera in fair fights, the shoulder view kept for the street (F10): yes.
4. Getting up (F17): bashing the button gets him up.
5. A timed guard (F16): yes.
6. Wear (F13): yes, and the other man's wind bar goes once his body tells it.
7. The right stick as his body (F15): no, keep the buttons. F15 is dropped.
8. A head punch costing the hand: no. Punches do not hurt the hand.
9. Rounds or to a finish: as it is now (no rounds, a knockdown and a count of ten).
10. Giving in: yes, for an opponent and for the player. A gesture; no new line unless the author
    asks. Needs a task (F19).
11. The onlookers reacting (step back, lean in, a noise on a clean blow): yes. Needs a task (F20),
    within `docs/STORY.md`'s rules for how people are shown.
12. Holding and wrestling: no holds.
13. Touch (F18): no touch. F18 is dropped.
14. A fifth style (the man who waits): no; do not over-complicate.

