# Playthrough: HUD and sound

How these were found, where the runs' videos and frames are and how to re-run a scene: see
[README.md](README.md).

- [x] **P38 The subtitle runs into the minimap; prompts and banners on top of subtitles; the
  objective's second line prints over the job line.** The automatic `overlap` finding (subtitle over
  `#map` and `#district`) in 02, 03, 04, 05, 06, 07, 08, 09, 10; the NICKED banner over a cut's
  subtitle (`09` 7:33); "F Get down" and "F Enter vehicle" on narration (`03` 6:10, `09` 0:04); in
  03 the objective wraps and overprints the job line through the whole work stage
  (`03-graft/frames/t00116.jpg`); the job toast over the objective (`02` 1:28). Likely
  `executor-wasm/styles.css` (#sub, #sobj, #job, #toast), `core/src/app.rs` (no banners or prompts
  in cuts and narration). Fixed when: no `overlap` finding and no overprinting in a re-run.
  **Done.** Cause: the page placed everything by fixed CSS: the subtitle 900 px wide at 13vh ran
  into the 180 px map block, the prompt (22%) and choices sat at fixed heights over a two-line
  subtitle, the objective (`#sobj`) at the job panel's own corner, the toast unwrapped across the
  top. Fix: `executor-wasm/main.js` `layoutHud` measures the fixed blocks every frame and places
  the rest round them (objective under the job panel; toasts, banner, search below what is in their
  way; subtitle narrowed between the corner blocks or lifted above them; choices and prompt stacked
  above it; on a too-small screen the job panel, objective, toast or banner give way); smaller
  corner blocks under 640 px; no F prompt while a cut or conversation has him (`app.rs`); the big
  WASTED/BUSTED message hidden in cuts. Proof: scenario `hud-layout` (`layout play|talk|cut` at
  1280x720, 1920x1080, 1024x768, 800x600, 844x390, 390x844, 360x640; `hud_overlap == none`) passes
  on WebGPU and WebGL; `fix-hud` (02, 05, 08, 10): no `overlap` finding (gpu-1 had one in each).
- [x] **P39 The score plays on into play.** `02-the-green` 1:28 "Take What Is Yours" through the
  cob job; `05-crossing-over` 1:52 "The Boot..." through the chase; `08-the-ordeal` 3:44 "Gigatronic
  Message" after the call; `10-the-warehouse` 1:37 "Darkest Night" into the getaway, where the car
  radio also comes on over it (2:42). The author's rule: score only over staged moments. Likely
  the scenes' `music` and `stop` cues, `core/src/story/director.rs`, the radio in `main.js`. Fixed
  when: no `music` findings.
  **Done.** Cause: the cues were started on stages he plays (the cob job, the chases, the walk to
  the phone box, the getaway) or as a scene began (12), and only 01, 06 and 10 stopped theirs
  after a `wait 2`. Fix: a general rule in the director (`Director::score_clock`, `SCORE_TAIL`):
  the score plays over cuts, conversations, narration and a passenger ride and fades 2 s after
  play comes back or its scene ends; `music <cue> hold` keeps it (01-out's release track over the
  walk and the bus). Cues moved to the nearest staged moment: 02 on "You found him, then", 05 the
  burning cut, 08 the call, 10 the store-room narration, 11 the tip-off, 12 the homecoming cut
  (docs/STORY.md section 7, docs/story/runtime.md). The radio already stays off under the score.
  Proof: `fix-hud`: no `music` findings (02 plays 282-302 s over the talk; 05 11-45 s, faded 2 s
  into the fight; 08 334-399 s, call to the `silent` cut; 10 0-25 s).
- [x] **P40 Voice takes cut off, and long silences in cuts.** Take `04-the-old-man.k9` cut by `w1`
  (0:56); `07.n3` by `a1` (13:00); `08.c6` by `c7` (6:22); `09.n3` by the next scene's `10.n1`;
  7.9 and 8.2 s silences in 08's `silent` cut; 3.3 s in 01's release. Likely the cut timelines in
  `story/scenes/` against the takes' lengths (`story linedur`). Fixed when: no `voice` findings.
  **Done.** Cause: a cut's lines start on fixed times and a take stops when the next starts; a
  cut ended on its time with its last take still playing (04.k9, 09.n3), and 07's a1 and 08's
  c4 and c7 were timed before the take before them was done. Fix: a cut holds its last picture
  until its last take is done (`stage.rs`, at most 4 s); 07 a1 11.3 s, 08 c4 19.5 s and c7 39.6 s,
  01 l1 29.4 s; the pipeline's step (a) reads each Opus take's length and warns of a cut line
  that would cut one off (`check::take_timing`, now clean). Proof: `fix-hud`: no cut-off takes.
  Left, as staged: 08's `call` 4.1 s (the fade to black before `found`) and the `silent` cut's
  7.9 and 8.2 s (the old man with nothing to say: the cut's point); 09's exchange and
  11-viaduct's gaps are action under the camera owners' shots (P13-P21).
- [x] **P41 Toasts that are wrong for the moment.** "MUSKRA'S LOST" in a chase against Mallone's
  motors (`05` 2:42, 3:12); "OUT. THE PURSE IS YOURS" when the stake is the mare (`06-the-horse-fair`
  1:18); "NEW PATCH" and "LOOKING FOR WORK?" over the captive narration and the stage title toasted
  at every stage (`10` 0:02); district names toggling at a boundary ("THE GREEN" / "BACK GREEN"
  four times in 30 s, `05` 2:04); a 10 s empty objective at 04's start in continuous play;
  "gry (horse)s" splitting a plural (`gl-1/08` 7:08); "They took his money" with £142 on the HUD
  (`09` 9:01). Fixed when: each reads right in a re-run.
  **Done** (but the last). Cause: the sim's free-play toasts ran through the story, and a few
  texts were wrong. Fix: while a scene runs no district toasts, no work hint, no job toast naming
  the scene at every stage, no pickups during a cut or conversation; a district's name changes
  only 8 m into it (no flicking at a boundary); a purse-less bout is "OUT. HE STAYS DOWN";
  `{gry}s` is "grys (horses)"; a new word's toast keeps its English meaning ("VARDER, WAGON", not
  "VARDER, VARDER"). MUSKRA'S LOST went with P42's stand-down. Proof: `fix-hud`: 05 and 10 toast
  only story things (words, the scene's own lines, DONE, money picked up in play); 08 shows
  "grys (horses)". The 04 empty objective is its opening narration (no stage to do yet). Not
  done: "They took his money" with cash on the HUD needs a scene effect that takes it (09/10's
  story owner).
- [x] **P53 The radio's caption over story narration; the title screen sells the genre.** The
  review (consultant report, #4 and #6): "North Wind Saviour" captioned under 11's tip-off
  narration after 10's getaway; the title screen a synthwave gradient with guns in its key list.
  **Done.** Cause: the page ducked the radio only under a named speaker's line (`!j.sub.narr`)
  and always showed its caption; a take that had ended still ducked it (`media.cur` was kept).
  Fix: the director's story panel says `staged` through a cut, a conversation, narration or talk
  on a ride (`Director::ui`); while that or the score is on the radio is silent, shows no caption
  and counts as not heard, so it comes back with its ident; only a playing take ducks it. The
  title screen (`index.html` #menu, `styles.css`): the hook line first, a red-top masthead
  lettered in wagon gold over a still of the wagon on the green at first light
  (`executor-wasm/title/`, scenario `title-still`), five lines of controls (walking, the trap,
  talking) with the rest and the guns under "More controls", "Free. In your browser." and the
  credits; PLAY is a button with the focus. The loading count no longer shows 99% before the
  texture index is in (`webgpu/src/lib.rs`). Proof: `radio-story` (no caption, silent through
  the tip-off in a motor; the score off 2 s into the chase; then the ident), `radio`,
  `hud-layout`, `smoke`, `story-10-the-warehouse`; `harness/title.mjs` (through tools/serve,
  compressed) at 1280x720, 1920x1080 and 390x844. Seen, not done: "F Exit vehicle" shows over
  narration in a motor (`01-tipoff-narration-in-a-motor`).
- [x] **P77 The HUD's watch and day line cannot be read by day.** Scenario `clock` (2026-11-27,
  main `0cf9068`, `out/webgpu/clock`): 01 (07:00), 02 (12:40), 03 (17:28), 04 (20:25): the watch
  ("12:40"), the day ("Monday, four days till the fair") and the line under it ("Time to turn in
  at the wagon") are thin pale italics over a pale sky, near invisible at 07:00 and 12:40; at night
  (05, 06) they read well. The watch is new and the clock runs in play, so a tester looks for it.
  Likely `executor-wasm/styles.css` (the day line and the watch: a shadow or plate like the
  money's). Fixed when: the watch and day line read in the clock scenario's 01 and 02.
  (Done 2026-11-28, `executor-wasm/index.html`, `styles.css`: the day, the watch and the hint
  are together on one dark plate (`#diary`: the job panel's plate mirrored, its gold edge on the
  right), the watch a little larger and white; the plate is not there when all three are empty.
  Scenario `clock`: they read in all seven shots, 07:00, 12:40, 17:30, 20:27, 22:34, 02:19 and
  Tuesday 07:46; `hud-layout` still has no box on another at any of its sizes, 19 of 19 checks.)
- [x] **P78 The HUD over the menu and the story: the objective through the pause menu, prompts
  over narration, the board flashing in a fade.** Scenario `gamepad` 07-pause-pad (2026-11-27):
  the objective panel ("HAY FOR THE COB / Drive out to the gate of Carr House Farm") shows
  through the pause menu behind its hook line and masthead (the same in 08 and 09). Batch
  `gpu-2026-11-27`: "F Enter vehicle" over the narration in `04-the-old-man` 0:04
  (`frames/t00004.jpg`), `09-the-exchange` 0:00-0:18 and `09-the-horsebox` 0:00-0:16, and "F Exit
  vehicle" in `05-crossing-over` 2:32-2:46 (`frames/t00154.jpg`) (P53's "seen, not done");
  `01-out` 6:36 (`frames/t00396.jpg`) the wagon's job list (Hay for the cob, Scrap round ...)
  flashes up for a second in the scene's end fade. Likely `executor-wasm/main.js` (the pause menu
  hides the HUD's panels; prompts hidden while the story is `staged`; no board panel under a
  fade). Fixed when: none of these frames shows them. Done on the page (styles.css, main.js
  `menuUp`, `drawStory`): while the title screen or the pause menu is up (`body.menu-up`,
  however it was put up) the panels that come and go, the story's words and the crosshair are
  not drawn (the corner blocks, the letterbox and a fade stay); no F prompt while the story has
  the floor (`staged`: narration, talk on a ride; F still works) or under a fade; no work board
  under a fade. Checked by `gamepad` 07-pause-pad; the story frames want the next playthrough
  batch.
- [ ] **P79 A job marker the size of the cob, close to the camera.** Batch `gpu-2026-11-27`,
  `days-chores` 0:16-0:17 (`frames/t00016.jpg`): for "Hay and water for the cob" a flat yellow
  diamond as big as the horse hangs over its head for about a second as he walks up, beside the
  stage's ring and beam. P20 (done) kept markers out of cuts and within 3.5 m of the camera; this
  one is in play, a little further. Likely the marker's scale near the camera (the page's marker
  drawing, or `jobs_json` `mk`). Fixed when: no marker grows beyond its usual size as he comes
  up to it.
