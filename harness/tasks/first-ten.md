# The first ten minutes: onboarding, controls when they are needed, a clear first goal, saves and a gentle fail state

The author chose this aim (2026-12-05) in these words: "onboarding, controls shown at the right
moment, a clear first goal, and saves that work with a gentle fail state." This file is the audit
of what a new player meets now, and the plan. Nothing here changes the story: scenes 01 and 02
stay as written (`story/scenes/01-out.txt`, `02-the-green.txt`; `docs/STORY.md`) unless the
author says otherwise (question 5). It supersedes G9 ("The first minute", `gameplay.md`), whose
note is out of date: a new game now opens on scene 01, not at the wagon.

How it was audited (2026-12-05, `main` at 04749f63, WebGPU, on the Studio):

- A first visit with no save, as a player gets it: the page served without `?auto`, the title
  screen while loading and when ready, the click, a minute with no input, Space, W, a reload, the
  save in localStorage at each step (a throwaway script, not kept: FT10 proposes a real one).
  Headless Chromium refuses the pointer lock, so the lock was faked for the run; without the fake
  it found the bug fixed below.
- `node playthrough.mjs --continuous --scene 01 --until 03 --batch firstten`: 01 and 02 played at
  real speed by keys (no tool fallbacks, 0 high or medium findings, 6 low). Times below are game
  time from the click, with the opening cut watched, not skipped.

## Questions for the author

Each has a recommendation; the tasks below say which answer they wait on.

1. **Tutorial style.** In-world prompts at the moment a control is first needed, or a separate
   tutorial (a scene or a yard where the keys are taught before the story)?
   *Recommended: in-world.* The game already does it well in one place: when he finds the cob
   the toast says "THERE'S THE LAD. WALK ON: W TROTS, SPACE HOLDS HIM TO A WALK" just as he
   gets on. Do the same for the handful of controls the first ten minutes need (FT1), each once,
   in the HUD's own words, and never during a cut or a line. No separate tutorial: the opening
   is already slow, and a tutorial yard would put a non-story place before the gate.
2. **Can hints be turned off?** *Recommended: yes*, a "Hints: on / off" button on the menu beside
   "Graphics", on by default, kept in the browser (FT2). Off hides the first-time key prompts and
   the first-steps strip; it never hides the objective, the F prompt or the story's own "SPACE
   SKIPS" / "1-4 TO ANSWER".
3. **Autosave frequency and slots.** Now: one slot in localStorage, written when the story moves
   (a scene or stage begun, a word learnt, a flag), when his cash or the places found change
   (checked every 4 s), on each game hour and when a fight or a job ends; "Export save" and the
   import in the menu are the only copies. A reload restarts the scene he was in **from its
   beginning** (scene 01: the 39 s opening cut and the 1.2 km walk again).
   *Recommended:* keep one autosave slot and Export/Import (no slots for the beta), but save the
   **stage** he is on and resume there (FT3), and let the title screen say there is a save and
   what it is ("Continue: Out, the walk home") with "New game" beside it (FT4). Ask: do you want
   more than one slot (say three, for people sharing a browser)? Recommended no, not before the
   beta is out.
4. **The fail state.** Now (`core/src/sim/hazards.rs`): going down ("FLOGGED: Patched up at the
   General") or arrest ("NICKED: The muskra's took £N off you") fades to black for about 4.5 s,
   takes a tenth of his cash, clears the heat and the police, and puts him on a pavement about
   90 m away (north when knocked down, south when nicked); any job and its stake are lost. In a
   story scene he wakes where the stage began and the stage is set up again. There is no hospital
   or police station on the map, so "the General" is said but never seen.
   *Recommended:* keep it gentle and as it is in kind (a tenth of the cash, the job lost, the
   story stage set up again, no game over), but make it honest and clear (FT7): the message says
   where he wakes and what went (the cash, the job, the stake, a gun); knocked out, he comes to
   where he fell, a little later, with a passer-by's line or nothing (drop "at the General"
   unless you want a hospital); nicked, he is let out at the town's police station door two
   game hours later (needs a place: a new task for the map, or keep "90 m away" and say "Let go
   with a caution"). In the first ten minutes nothing fails him unless he starts trouble; keep it
   that way. Ask: should being nicked inside the story keep the scene's place (as now) or put
   him at the station?
5. **Does the first goal change?** The story must stay. Now the first thing asked of him is "The
   bus stop, down the road" (30 yd, 6 s, between two cuts), then "Walk home to Whinney Garth":
   **1.26 km on foot, about four and a half minutes of holding W** past rows of parked cars, with
   no route on the map, nothing said and nothing to do. The first goal with a choice in it ("Find
   the cob") comes at 8:53; the first paid work at 11:20.
   *Recommended:* keep both scenes and their order; change only how the walk is played (FT5):
   (a) the objective's route drawn on the minimap (as G5 wants for jobs), (b) after the first
   half minute of the walk, an offer to skip it ("Hold Space: on home", the "ride on" idea),
   which puts him at the stop-and-search corner behind a fade, and (c) Shift's run taught on the
   walk (FT1). Ask: would you rather the bus put him down nearer the estate (staging, not story,
   but `docs/STORY.md` says "bus to the bus station, on foot to Whinney Garth"), or a line or two
   of narration on the walk (new lines: yours to write)?
6. **"F: ON".** During a conversation the hint at the foot of the screen says "F: ON" (press F
   for the next line). It reads like a switch. *Recommended:* "F: NEXT" (pad: "X: NEXT"); one
   word in `core/src/story/director.rs`, but it is the HUD's wording, so yours to choose.
7. **Taking a car on the walk home.** Every parked car he passes on the walk home offers "F Enter
   vehicle". The genre's freedom says leave it (STORY.md, "Mayhem"); a new player who takes one
   on minute two has heat and the "half as much again" from the police before he is home.
   *Recommended:* leave it, and make sure FT7's message is clear when it goes wrong.

## The first ten minutes as found

Times are from the click on CLICK TO PLAY (the playthrough's clock, the cut watched).

| When | What the player sees and does | Problems |
| --- | --- | --- |
| before | The title screen: the hook line, the logo, LOADING… n% on the button (7 s on the Studio's local server; up to 150 MB on the live site, minutes on a slow line), the first five rows of keys (WASD and mouse, F, the trap, talking, M and Esc), "More controls", Graphics, credits. Then CLICK TO PLAY. | Nothing says how long it will take or that it is kept after. A returning player sees the same CLICK TO PLAY and no sign of a save; "Reset saved progress" is the only hint, below the fold. Shift (run) and Space (jump) are under "More controls". **Fixed:** a refused pointer lock (Chrome refuses it for about a second after Esc, and some browsers always) hid the menu over a game that does not run without the lock, with an uncaught error: the screen sat still with no way on but Esc. |
| 0:00 | The opening cut (01 "release"): the gate in the long lens, the narrator's three lines, the title, "Nobody, then.", the tab lit, 39 s. "SPACE SKIPS" at the foot. The save is written at once (`sc=01-out`). | Fine. The skip hint is the only control shown. |
| 0:40 | Control. Objective "The bus stop, down the road · 30 yd", a beacon; the first-steps strip ("W A S D walk · Mouse look · F get on, get in · Esc pause and the controls") for 15 s or until he walks. | In the first-visit run the camera came back behind him facing over the road, the stop off screen to the left (an edge marker only): W walked him away from it (30 yd became 40). The strip's "F get on, get in" is for later. |
| 0:46 | At the stop: the bus cut, 31 s, the title "SKELBY / The bus station, half past eight". | 6 s of play between two cuts. |
| 1:20 | "Walk home to Whinney Garth", 1.26 km. Forge Street, Tide Street, Seam Row, Garth Road. | **Dead time: 4 min 26 s of walking** (4.2 m/s walking, 5.9-6.9 running while breath lasts). No route on the minimap; nothing said; "F Enter vehicle" by every parked car. The playthrough's own walker doubled back at the bus station for a minute (finding "distance did not go down for 60 s"), as a player who reads the beacon wrong would. Shift's run is never mentioned. |
| 5:47 | The stop and search (a talk): lines, then a choice with "1-4 TO ANSWER", 36 s. | "F: ON" under the lines reads like a switch (question 6). |
| 6:23 | "Home: The Green", 74 m; "OUT · DONE"; a fade; 02 follows on with him where he is (6:41). | Good. |
| 6:43 | 02's chores, each a few metres apart: the wagon's door (VARDER), the tether (GRY), Maureen (37 s talk), the fire (YOG), a bale from behind the wagon, hay and water for the mare (PANI). Each is "walk to the beacon, a short act plays, a new word". | Clear and quick (2 min 10 s for six steps). **Fixed:** the new word PANI and "SOMEONE'S CHORED THE GRY" came in the same frame and the second wiped the first: PANI's toast was never seen. |
| 8:53 | "Find the cob": seen round the garages on Beck Drive, 299 m (1 min on foot), "F Get on the trap", then the trap's keys told by a toast as he sets off; home to the kerb by the wagon (35 s). | The best-taught minute in the opening (the model for FT1). The beacon's edge marker ("100 yd") sits over the "NEW FACE" label at the right edge (`story-02-the-green` shot 17). The trap is left at the kerb and Maureen is across the green: a 161 m walk back (32 s). |
| 11:01 | "Tell Maureen" (KUSHTI), "THE GREEN · DONE", then the first open goal: "A day's graft: the board at the varder, or any board in town" (11:20). | £0 and the "NEW FACE" tier on the HUD for the first eleven minutes with nothing to spend on or earn: fine for the story, but the HUD's money and heat diamonds are never explained. |

Controls a player must use in the first ten minutes, and whether the game tells them:

| Control | Needed for | Told? |
| --- | --- | --- |
| Mouse (look) | facing the beacon from 0:40 | first-steps strip at 0:40 (15 s) |
| W A S D | every walk | first-steps strip at 0:40 |
| Shift (run) | the 1.26 km walk (optional) | only under "More controls" |
| Space (skip a cut or act) | optional | "SPACE SKIPS" at the foot of every cut and act |
| 1-4 (answer) | the stop and search, 5:47 | "1-4 TO ANSWER" at the choice |
| F (next line) | optional in talks (lines run on by themselves) | "F: ON" (unclear) |
| F (get on the trap) | 9:50 | the F prompt "Get on the trap" |
| W / Space / Shift on the trap | 9:52 | toast as he sets off: good |
| M (map), Esc (pause) | optional | first-steps strip (Esc), title screen (M) |

What happens on failing: in 01 and 02 nothing can fail him unless he starts it (hits someone,
takes a car, walks off from the stop and search: "FAILING TO STOP", heat). Then, from the code
(`sim/hazards.rs`, not played here): FLOGGED or NICKED, a tenth of £0, back on his feet where
the stage began (in a scene) or about 90 m away (in free play). A job's stake is lost.

Whether progress survives: the save is in this browser's localStorage, so it survives a reload
and closing the tab alike (checked: the same save string before and after a reload). But a
reload restarts the scene from its start: after a reload at 1:30 the first-visit run was back at
the prison gate watching the narrator again. The save holds which scenes are done, the flags,
the words, the standing, the items, cash, rep, jobs done, the motors and the kit, the hour, and
the features' `KEPT` keys (`app::systems`), not the stage within a scene nor where he stands.

## Fixed in this pass (each its own commit)

- [x] **The menu comes back when the pointer lock is refused** (`executor-wasm/main.js` `start`,
  `lockPointer`): before, the menu was hidden and the request's failure was not caught, so the
  page sat on a frozen frame (`WrongDocumentError` / "The user has exited the lock before this
  request was completed" uncaught). Now the pause menu (CLICK TO RESUME) is put back up.
- [x] **Two toasts in one moment are both shown** (`executor-wasm/main.js` `hw.toast`): a second
  toast within half a second of the first is put on a second line instead of replacing it (at
  most two; the same text is not repeated). The case found: 02's "A NEW WORD: PANI, WATER" and
  "SOMEONE'S CHORED THE GRY".

## Tasks

Sizes are agent-hours. Each waits on the question named; the order is value for effort.

- [x] **FT1 Controls when they are first needed** (question 1). One line a control, shown once
  (kept in the save as a feature's `KEPT` key, `ft=`), at the moment it is needed, in the HUD's
  toast or the foot-of-screen hint, never in a cut or a line: Shift runs, after 20 s of walking
  a long objective (01's walk home); the mouse turns him, if the beacon is behind him 3 s after
  control comes back; M, the map, on the first objective over 300 m; F at a parked car only once
  he has walked past three without taking one (or never: question 7). The first-steps strip
  (`beta.js` `firstSteps`) loses "F get on, get in" (taught at the trap).
  Files: a new feature `core/src/firsts.rs` (its state, its `STEPS` and `KEPT` lines in
  `app/systems.rs`), `executor-wasm/beta.js`. Scenario: `first-ten` (new: 01 from the gate
  to the walk, 30 s held W, `expect toast ~ SHIFT`; a second run with `ft=` set expects none).
  Done when: each hint shows once at its moment in the playthrough of 01-02 and never again
  after a reload. Must not change: the story's own hints, the trap's toast, any cut or line,
  `story-01-out` and `story-02-the-green`. Size 4.
- [x] **FT2 Hints off** (question 2). A "Hints: on" button on the menu beside Graphics
  (`index.html`, `main.js` or `beta.js`), kept in localStorage (not the save: it is the
  browser's), told to the core as a page call (`js.rs`, its channel named in `app/tests/told.rs`).
  Off: FT1's hints and the first-steps strip are not shown. Scenario `first-ten` with
  `?hints=0`. Done when: off, no FT1 hint in a 01-02 playthrough; on, all. Must not change:
  objectives, prompts, "SPACE SKIPS", "1-4 TO ANSWER". Size 1.5.
- [x] **FT3 Resume at the stage, not the scene** (question 3). Save the stage index with the
  scene (`sn=` beside `sc=` in `story/director.rs` `save`/`load`), and on load start the scene
  at that stage from its retry point (`start_at` with a stage; the stage's own `start` effects
  run again, those before it are not: their flags and items are already in the save). A stage
  that cannot be begun cold (a cut in the middle of a ride, a chase) falls back to the last
  stage that can: mark them in the scene data or by verb. Files: `core/src/story/director.rs`,
  `director/stage.rs`, `app.rs` (`App::new`). Unit test in `director/tests.rs`: run 02 to the
  fire, save, `Director::new(&saved)`, the run is at `fire` with the bale not yet fetched; an
  old save without `sn=` starts the scene from the beginning. Scenario: `first-ten` with a
  `story reload` step if the harness can, else the unit test only. Done when: a reload during
  01's walk home puts him at the bus station with "Walk home to Whinney Garth", not at the gate.
  Must not change: old saves load as before; `story-01-out`, `story-02-the-green` and the
  told goldens (re-bless only the save line, with the reason). Size 4.
- [x] **FT4 The title screen knows there is a save** (question 3). With a save: the button says
  "CONTINUE" with one line under it from the save (`beta.js` `summary` already has "£n, n jobs
  done, n story scenes done"; add the scene's title), and a small "New game" link that does what
  "Reset saved progress" does (with its confirm). Without: as now. Files: `index.html`,
  `main.js` (the button's text at `moduleGame.then`), `beta.js`. Done when: `title.mjs` shots
  show both states. Must not change: a click anywhere on the title plays; the beta row; the
  feedback form (another agent's work: touch the fewest lines). Size 1.5.
- [x] **FT5 The walk home is not four minutes of nothing** (question 5). (a) The route to a
  story objective on the minimap (`main.js` `drawMap`, the road graph it already has from
  `prepNet`; the same line G5 wants for jobs). (b) After 30 s on a `go` stage over 800 m on
  foot, "Hold Space: on home" (a hold bar as `ride_on.rs` draws it) puts him at the stage's mark
  behind a fade (a `Cue` the story already has for a jump: `dip.rs`). (c) FT1's Shift line.
  Files: `executor-wasm/main.js`, `core/src/story/director/stage.rs` or `ride_on.rs`.
  Scenario `story-01-out` plus the playthrough of 01: time from 1:20 to the corner. Done when:
  a player who holds Space reaches the search within 45 s of the bus; one who walks has a line
  on the map to follow. Must not change: the scene's text, marks, lines and order. Size 3.
- [x] **FT6 Control comes back facing the goal.** At the end of a cut, when the next stage is a
  `go`, point the follow camera along the way to its mark (`look_along`), so W walks toward it.
  Files: `core/src/story/director/camera.rs` (`hand_back`). Evidence: the first-visit run at
  0:40, the stop 30 yd off to the left and W walking away. Done when: at the hand-back in 01
  (twice) and 02 the beacon is on screen in the first frame. Must not change: the camera in
  free play; P68's fix (the camera after an act). Size 1.
- [x] **FT7 A fail state that says what happened** (question 4). The big message says where he
  is and what went: "FLOGGED · You came to on Tide Street. −£12, the job" / "NICKED · Let go
  with a caution. −£12, the job and the stake". Where he wakes per the author's answer (a police
  station is a new map place: its own task in `map.md` if wanted). Files:
  `core/src/sim/hazards.rs` (`end_run`, `respawn`), `jobs.rs` (what was lost), the told golden
  for `big`. Unit test: each case's text names the loss. Scenario `job-progress` (fail) and a
  new step in `first-ten`: put him down in free play (the harness's command for it, or a new
  one), `expect big ~ came to`. Must not change: a
  tenth of the cash, the job lost, the story's retry point. Size 2.
- [x] **FT8 "F: ON"** (question 6): the conversation hint's word, `core/src/story/director.rs`
  (`hint`); the pad's button by `gp.words`. Re-bless `story_page.told` (the hint field). Size 0.3.
- [x] **FT9 The trap brought home is left by Maureen, or she comes over.** In 02, after "Find
  the cob" the trap stops at the kerb by the wagon and "Tell Maureen" is 161 m by road (60 m
  across the green): either her mark for `back` is by the tether, or the kerb mark is nearer
  her. Staging only (a mark in `02-the-green.txt`: the author's file, so ask). Size 0.5.
  *The author's answer (2026-12-05):* Maureen's mark for `back` moves to the cob's tether; the
  trap's kerb mark stays. Done: a mark `waitback` by the tether, and she is put there as the
  `cob` stage begins (`start ... put maureen waitback`: out of sight she is placed, in view she
  walks), so "Tell Maureen" is a few metres from the wagon. No line changed.
- [x] **FT10 A first-visit run in the harness.** `harness/firstvisit.mjs`: the page without
  `?auto` in a fresh browser, the title while loading and ready, the click (the pointer lock
  faked in headless Chromium), a minute with no input, Space, W, the save, a reload and what
  starts. Writes shots and a log to `out/firstvisit/`, fails on an uncaught page error or on no
  save after the click. Size 1.5. (This audit used a throwaway version of it.)

## Re-timed after FT1-FT8, FT10 (2026-12-05)

`playthrough.mjs --continuous --scene 01 --until 02` (batch `ft-after`; its walker walks every
way and never holds Space, so the walk is timed as walked; the cuts and talks play out):

| | before | after, walked | after, "on home" held |
| --- | --- | --- | --- |
| control (01 `tostop`) | 0:40 | 0:40 | 0:40 |
| the walk home begins | 1:20 | 1:20 | 1:20 |
| the walk (1.26 km) | 4 min 26 s | 4 min 27 s | about 33 s (unit test: the search begins 33 s into the walk) |
| the stop and search | 5:47 | 5:47 | about 1:53 |
| 02 begins | 6:41 | 6:38 | about 2:32 |
| the first open goal (03 "A day's graft") | 11:20 | 11:24 | about 7:30 |

Told on the walk: the map at 1:21, the run at 1:49 (the mouse too, at 1:23, before its last
fix: it is now told only for a near place). FT6: at 01's first hand-back the bus stop is ahead.

## Not here

The parked cars on pavements (P27), passers-by appearing (P59), the stutter at speed (PF1-PF4),
and the staging of 01 and 02 (P53-P56, P65) are in their own files and in B16; they are in the
first ten minutes too.

## The author's answers (2026-12-05)

"Start as recommended": the recommended option of each question above.

1. **Tutorial style:** in-world prompts, each control once at the moment it is first needed.
2. **Hints:** a "Hints" switch on the menu, on by default.
3. **Saves:** one autosave slot plus Export/Import. Save and resume at the stage. The title
   screen shows "Continue: …" and "New game". No extra slots.
4. **The fail state:** gentle, with an honest message. Knocked out, he comes to where he fell;
   "at the General" is dropped. Nicked inside a story scene, he keeps the scene's place, as now.
   Outside the story, "let go with a caution" near where it happened: no police station place.
5. **The first goal:** the scenes and their order stay. The route on the minimap, the "Hold
   Space: on home" skip after 30 s of the walk, and Shift's run taught on the walk. No new
   narration and no change to the bus.
6. **"F: ON"** becomes "F: NEXT" ("X: NEXT" on the pad).
7. **Cars on the walk home:** left takeable; the fail message made clear.
