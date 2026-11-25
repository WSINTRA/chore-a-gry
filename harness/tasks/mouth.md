# Mouth (lip sync: Ladjo's and everyone's mouth when they speak)

Found by `node mouth.mjs` and scenario `lips` (`harness/docs/story.md`, "Lip sync") on the build
machine, 2026-11-24, on main as of the fights and travel merge, on WebGPU and WebGL. The recorded
takes (`voice/takes/*.opus`) are the ground truth for timing. Paths are under `harness/out/`
(not in the repository; re-run to get them): `mouth/report.html` has every measured line with
its plot (the take's loudness over the jaw), a strip of frames and a clip with the take on the
sound track; `mouth/summary.json` has the numbers; `mouth/img/` the frames quoted below;
`webgpu/lips/` and `lips/` are the scenario's shots on each client (`NN-label.png`; the
labels are quoted, the numbers move when the scenario changes).

Repro: `CAG_SLOT=<yours> harness/remote.sh sh 'cd harness && node mouth.mjs 01-out 04-the-old-man
&& node mouth.mjs --analyse && node mouth.mjs --report'` (about 10 minutes a scene), and
`CAG_SLOT=<yours> harness/remote.sh run lips --client webgpu`. Each task says which number or
shot shows it fixed.

## How it works today

The face rig (`core/src/face.rs`, bones from `assets/hwm.py` `HumanSkeleton`) has a jaw (`jaw`,
a hinge), the two mouth corners (`lip_l`, `lip_r`: they go half way down with the jaw, up and out
for a smile, out for a spread vowel, in for a round one or pressed lips), brows, eyelids and eyes.
Nothing else of the mouth moves: no upper or lower lip of its own, no tongue, no blend shapes
(the clients have none). The player's head (`assets/player.py` `mouth`) has the lips parted by a
boolean cut into a dark cavity, upper teeth fixed to the head and lower teeth on the jaw.

Speech sets `Want::talk` 0..1 and `wide` -1..1, and `Rig::pose` turns the jaw `talk * 0.24` rad
(13.75 degrees, plus up to 4 more from an expression), low-passed at 22 a second. A story line
drives it in `story/director/cut.rs` `perform` (`mouth`):

- while the page says a take is playing (`hw.voiceLevel` >= 0; `executor-wasm/main.js`
  `media.level`: an AnalyserNode's RMS over the last 512 samples as `(dB + 50) / 38`, instant
  attack, a release of 0.82 a frame), from that loudness (`face::loudness`:
  `smooth(level, 0.03, 0.42)`; the spread wanders on a slow sine, loudness says nothing of shape);
- otherwise (no take; the take not playing yet; the take ended while the line is still held up)
  from the text (`face::rhythm`: one opening per vowel group, wider for a, rounder for o and u,
  shut at punctuation, at most five a second) spread over `line_secs(text)` from the line's start.

Line start and end come from the director (`line_secs`, held longer for a longer take); the
amplitude from the page; nothing is random but the blinks, the eye darts and the spread's sine.
Faces more than 25 m from the camera rest. Scenario `act <who> say` uses the text rhythm only.
WebGL and WebGPU skin the same core bones, so the face moves the same on both.

Snapshot fields `mouth` (Ladjo's jaw, degrees) and `mouth_other` (the widest other face) were
added for this (read only).

## Measured

On WebGPU, close on the face (`mouth/webgpu-close/`), 39 line plays from 01-out (cut line l1,
the constable conversation), 02 (Maureen), 04 (the lesson cut and the words conversation) and 05
(the burning cut); 14 of them Ladjo's (01 and 04 were filmed twice, the first films lost to a clash of
output folders: the numbers held to within 10 ms and a few per cent). One of the others' lines,
Maureen's `05-crossing-over.b4`, had her more than 25 m from the camera, so her face rested. The page did play every take (headless Chromium, its
analyser working: the level the game read matches the take). 60 frames a second throughout.

| | Ladjo (14 lines) | the others (25) |
| --- | --- | --- |
| lag of the jaw behind the take (best shift, ms) | 100 (80 to 130) | 100 (80 to 130) |
| correlation of jaw and loudness at that shift | 0.84 | 0.75 |
| speech frames with the jaw at 85 % or more of full speech opening | 92 % (82 to 97) | 94 % |
| speech frames with the mouth shut (under 2 degrees) | 3 % | 1 % |
| frames in the take's own pauses (closures, breaths) with the mouth open over 3 degrees | 50 % | 67 % |
| jaw openings / syllables | 20 / 94 | 56 / 297 |
| lines whose mouth goes on after the take has ended (more than 0.2 s) | 3 (up to 1.05 s, to 9.6 degrees) | 19 (up to 2.1 s, to 13.5 degrees) |
| the take's start against the line's start | 19 ms early to 2 ms late | 19 ms early to 13 ms late |

So the mouth opens once (sometimes twice or three times) a line and stays wide open: a gate on
loudness, about a tenth of a second late, not syllables. The takes are trimmed (about 0.12 s of
lead-in, 0.1 s of tail) and normalised to about -18 dBFS RMS; the page's mapping is full open at
-34 dBFS, so anything voiced is "wide open" (worked from the takes alone: 74-88 % of each take's
10 ms frames give a full opening). Even the closure of a b or a p, a 10 dB dip lasting 50-80 ms,
does not show through the release and the low-pass. Through the game's own cameras
(`mouth/webgpu-game/`) the same numbers hold; his full opening is about 21 px tall in 01's mclose
(720p) and 9 px in a conversation (40 mm lens at 3.75 m), so in conversations only "open" and
"shut" read; the cut-scene close-ups are where shapes would show. WebGL (`mouth/webgl-close/`,
01 and 04, 9 of Ladjo's lines) measures the same: lag 100 ms (80 to 120), wide open for 93 % of
speech, 13 openings for 62 syllables, two lines talking on after the take. Its shots (`lips/`)
show the same geometry, the same slit at rest and the same black hole open
(`mouth/img/webgl-vs-webgpu.jpg`: WebGL shut, open and three-quarter, then WebGPU open), so
nothing below is for one client only.

The text rhythm (no take, `act ... say`, the `lips` bursts) articulates more than the takes do:
"Take your hand off my trap, Garbo" opens and closes on most syllables
(`mouth/img/rhythm-trap-strip.jpg`), though the lips still never meet.

## Tasks, in the order to do them

The sequence: stop the worst of it now (M1), give every take a track made once, offline (M2,
M3), give the rig lips that can close and a mouth that is not a hole (M4-M6), then play the tracks
(M7-M9), then the acting round it (M10-M12). M1 alone, and M2 + M7 together, are each worth doing
even if visemes (M3, M8) wait.

### Data

- [x] **M1 The mouth goes on talking after the take has ended.** When the take ends the page's
  level goes to -1 and `perform` falls back to the text rhythm while the line is still held up
  (`line_secs` is longer than most takes), so the speaker mouths words nobody says. 3 of Ladjo's 14
  lines and 19 of the others' 25: `01-out.l3` 0.99 s after the take (to 9.6 degrees),
  `04-the-old-man.k5` 1.05 s, `05-crossing-over.b6` 0.6 s, Abraham's `04-the-old-man.w2` 2.1 s,
  Maureen's `02-the-green.m5` 1.9 s. Frames: `mouth/img/close-01-out.l3_2.8.jpg` (0.35 s after
  the take: mouth half open), `close-04-the-old-man.k5_4.2.jpg`; the plots in `mouth/report.html`
  (the blue line after "take ends"). The same fallback runs for the frames before a take starts
  playing (none here on a local server; on a slow host the mouth would start on the rhythm and jump
  to the take). Likely `core/src/story/director/cut.rs` `perform` (`mouth`): when the line has a
  take (`self.takes` knows its length, or the page has been asked to play it) use only the take,
  shut before it starts and after it ends; `executor-wasm/main.js` `media.level` could return 0,
  not -1, for a take that is loading or has ended. Fixed when: `node mouth.mjs --analyse` gives
  `movesAfterEnd` under 0.15 s for every line with a take.
  **Done** (2026-11-24): `perform` treats a line as recorded when it has a mouth track (M2) or the
  page has reported the take's length, and then moves the mouth only while the take plays (M7:
  by the take's own clock); before and after, the mouth is shut. Lines with no take keep the
  text rhythm.
- [x] **M2 A loudness track per take, made when the takes come in.** The jaw is a gate: the
  page's mapping (`(dB + 50) / 38`, full at 0.42, which is -34 dBFS) is fixed while the takes sit at
  about -18 dBFS RMS, so the jaw is at 85 % or more of full for 92 % of Ladjo's speech, shut for
  3 %, and opens 20 times in 94 syllables (`01-out.l1` "Nobody, then.": once for 4; `01-out.l4`:
  once for 11; the strip `mouth/webgpu-close/04-the-old-man/clips/04-the-old-man.k5-strip.jpg`,
  twelve frames across "Nobody taught me. My dad had a few words...", is the same black O in ten
  of them). Make the envelope offline in the story pipeline (the voice step in `core/src/story`,
  or a small script it calls; ffmpeg is on the build machine): per take, the RMS every 10 ms over
  20 ms windows, scaled to the take's own range (open from about 26 dB under its peak, full at about
  4 under), one byte a frame (a 3 s take is 300 bytes), in `voice/manifest.json` (`env` per take,
  base64) or a `voice/tracks/<take>.bin` beside it. The orange dashed line in each plot of
  `mouth/report.html` is that envelope read 50 ms ahead with a 30 ms attack and 60 ms release: it
  already gives 3 openings for "Nobody, then." where the game gives 1. Fixed when: the manifest
  carries a track for every take and the pipeline makes it again when a take changes.
  **Done** (2026-11-24): `core/src/story/mouth.rs` `make`, called by the pipeline's step (c)
  (`story_pipeline`), decodes each take with ffmpeg and writes `story/mouth/tracks.txt` (outside
  `voice/`, compiled in): the RMS over 20 ms every 10 ms, scaled from the take's noise floor + 6 dB
  (or 30 dB under its peak) to 2 dB under its peak, one printable character a frame (`'0'`..`'o'`),
  about 300 bytes a take (91 KB for 231 takes). `remote.sh story` fetches it back; the test
  `the_compiled_tracks_read` fails if a take in the manifest has no track.
- [x] **M3 Viseme tracks from the takes (Rhubarb Lip Sync).** Loudness cannot close the lips on
  m, b, p (an m is as loud as a vowel) or round them on oo and w. Rhubarb Lip Sync is MIT-licensed
  (its dependencies MIT, BSD or alike; the macOS release is 87 MB with its English models). It reads
  a WAV or Ogg Vorbis file (convert the opus with ffmpeg) and, given the line's text (`-d`, with the
  voice script's respelling for the Romanes words), writes the Preston Blair mouth shapes A-F plus
  G, H, X with their times (`-f json` or `tsv`). Run it in the same pipeline step as M2, on the build
  machine, and store a compact track per take: (time in 10 ms, shape letter) pairs, a few dozen per
  line. Not run in this assessment: running the downloaded binary on the build machine was not
  permitted, so its speed and quality on these takes are still to be seen. Try it first on
  `01-out.l1`, `03-graft.a1` and `04-the-old-man.k5`, and check the shapes against the words.
  Fixed when: every take has a track and the pipeline makes it on its own.
  **Done** (2026-11-25): `harness/remote.sh lipsync` (`harness/README.md`) fetches Rhubarb
  1.13.0 for macOS once on the build machine, checks the zip's pinned SHA-256, and runs
  `harness/lipsync.mjs`: each take to 16 kHz WAV, its line from the voice script (Romanes words by
  their respelling) as the dialogue, `rhubarb -q -f tsv --extendedShapes GHX`, into
  `story/mouth/visemes.txt` (231 of 231 takes, 26 KB; each line keeps the hash of the recording it
  was made from, so a new take is done again on the next run and `--check` finds a stale one).
  About 12 minutes for all, 8 at a time. Compiled in beside `tracks.txt`, in the story hash;
  the story pipeline's step (c) names any take without one; test `every_take_has_a_viseme_track`.
  The three named takes read right: `01-out.l1` "Nobody, then." has its A (lips together) at
  0.41 s on the b; `04-the-old-man.k5` has five A (Nobody, me, kept, them, himself; it misses the
  m of "My"), G on the f of "few" and "himself", F on its w; `03-graft.a1` "Take your hand off my trap, Garbo." G on the f of "off", then A
  on the m of "my", the p of "trap" and the b of "Garbo".

### Rig

- [x] **M4 The lips cannot close: no lips of their own, and Ladjo rests with them parted.** The
  rig has a jaw and two corners and nothing else, so the lips meet only when the jaw is shut, and
  Ladjo's do not even then: at rest his mouth is a slit with the upper teeth showing
  (`webgpu/lips` `ladjo-front-open0`; `mouth/img/ladjo-open-ladder.jpg`, left), where Abraham,
  the constable and Garbo rest with closed lips (`mouth/img/others-open0-100.jpg`). An m, b or p
  needs the lips pressed with the jaw a little open, and an f or v the lower lip under the upper
  teeth. Add an upper and a lower lip bone in the middle (`lip_u`, `lip_d`: up and down, out and
  in) to `HumanSkeleton` in `assets/hwm.py`, with their weights in the face rule (today the step
  across the mouth goes wholly to `jaw`), and close Ladjo's slit at rest in `assets/player.py`
  `mouth` (the cut parts the lips by 0.7 mm at the corners and more in the middle). `face.rs` gets a
  `press` and a `tuck` channel. Rebake every skinned file. Fixed when: `lips` shot
  `ladjo-front-open0` has closed lips, a new shot with `press` shows the lips together with the jaw
  at 3 degrees, and nothing tears at the corners in `ladjo-3q-open100` and `ladjo-side-open100`.
  Done (skeleton v3, 65 bones): `lip_u` on the head and `lip_d` on the jaw weighted over the middle
  of each lip (`HumanSkeleton.weights`, "face"), and `tongue` on the jaw, in the shared kit, so every
  speaker has them (Ladjo's head now cuts its mouth with `person_kit.mouth` too). The slit is
  0.8 mm and `face.rs` closes it whenever the jaw is shut; `Shape::press` meets the lips half way
  with the jaw open (`ladjo-viseme-mbp-*`: jaw 3 degrees, lips together), `tuck` brings the lower
  lip up and in. Every skinned file rebaked.
- [x] **M5 The open mouth is a black hole.** Open, the mouth is flat black with the lower teeth a
  thin white arc at the bottom; the upper teeth hide behind the upper lip, and there is no tongue and
  no colour inside (`ladjo-front-open100`, `ladjo-3q-open100`, `mouth/img/ladjo-angles.jpg`;
  the others are the same). `assets/player.py` says the cavity is "dark, redder towards the lips",
  but under the game's light it renders black. Add a tongue on the jaw, show the upper teeth below
  the lip when open, and give the cavity a lit dark red (an emissive floor or a baked gradient,
  since the sun never reaches it). Do the same in `assets/person_kit.py` for the others. Fixed when:
  `ladjo-front-open50` shows upper teeth, a tongue and a red-brown inside on both clients.
  Done in `person_kit.mouth` (everybody, Ladjo included): the cut's faces are a material of their
  own, `mouth` (pink inside the lips, dark red over the gums, near black down the throat), which
  takes only 15 % of the bake's occlusion (`hwm.Kit.finish`, `m["hwm_ao"]`; teeth 45 %, tongue
  35 %) so it is lit by the sky in the game; the upper teeth come 1 mm lower and 1.5 mm forward
  of the lower ones and show as the upper lip lifts with the opening; a tongue (144 triangles) on
  its own bone. 184 to 206 triangles more a figure (3,866 over the 20 files, +1.2 %).
- [x] **M6 Every opening is the same round "O", and too wide for talk.** The corners go half way
  with the jaw and only the spread's slow sine moves them sideways, so each opening is a gasp
  (`mouth/img/ladjo-open-ladder.jpg`, `close-04-the-old-man.k2_0.3.jpg`). And talk drives the jaw to
  its full 13.75 degrees most of the time, which reads as shouting. Give speech a range: ordinary
  talk 4-8 degrees, open vowels and raised voices more; the width from the viseme (E and C wide, F
  and oo rounded) rather than a sine. Likely `face.rs` (`Rig::pose`, `loudness`). Fixed when: the
  `lips` bursts show wide, round and closed shapes on "Take your hand off my trap, Garbo", and
  the jaw stays under 9 degrees for most of a calm line.
  The rig half is done: `face::Viseme` (rest, mbp, ee, ah, oo, fv, l; `from_rhubarb` maps the
  Rhubarb letters) names a `face::Shape` (jaw, `lip_u`, `lip_d`, press, tuck, round, the corners'
  spread, tongue) that `Want::shape` / `Perform::mouth` carry and `Rig::pose` blends to; the jaw
  opens to the larger of `talk` and the shape's, so the loudness path works as before. `act <who>
  viseme <name>` holds one; scenario `lips` shoots each, front and three-quarter at 0.7 m. A
  tight-lipped expression (wary, angry) gives up its pull on the corners while the mouth is open
  (the small round hole is gone: `ladjo-wary-open60`, `ladjo-angry-open60`), and keeps the lips
  sealed when it is not. Driving the shapes from the takes and the speech range of the jaw are M8.

### Playback

- [x] **M7 Play the tracks by the take's own clock.** Today the jaw follows the page's analyser
  through three smoothers (the analyser's window, the page's release of 0.82 a frame, the rig's
  22 a second) and comes out about 100 ms (80 to 130) behind the sound; on real hardware the sound
  reaches the ear later still. With M2 the game reads the track at the take's position (the page
  reports `currentTime` instead of a level, or the game counts from when the page says the take
  started playing) plus a lead of 40-60 ms, with a short attack and release in `face.rs` only. This
  also removes the guesswork about loading (M1). Likely `executor-wasm/main.js` (`media.level`
  becomes the position), `core/src/js.rs`, `app.rs` (`voice_level`), `story/director/cut.rs`.
  Fixed when: `lag` in `summary.json` is between -20 and +40 ms for every line, the jaw is wide
  for under 40 % of speech, and it opens at least once for every two of three syllables.
  **Done** (2026-11-24): the page's AnalyserNode is gone. Every frame the game asks the page where
  it is in the take of the line being spoken (`hw.voicePos(take)`: its `currentTime`, or -1 when
  that take is not the one playing, or is loading, paused or over); `perform` reads the take's
  track (M2) there plus `mouth::LEAD` (50 ms), and `face::track` maps it to the jaw (shut under 30 %
  of the take's range, then the square of the rest: ordinary talk 4-8 degrees, the loudest
  syllables about 13), through the rig's own low-pass only. A take recorded since the tracks were
  made follows its text over its length by the same clock. Measured numbers: under M9.
- [x] **M8 Shapes from the viseme track.** With M3 and M4-M6, each Rhubarb shape becomes a target
  for the jaw, the lips' press and tuck, and the width (A: lips pressed for m, b, p; B: teeth just
  apart; C, D: open; E: rounded; F: oo, pursed; G: f, v; H: l; X: rest), blended over about 60 ms
  and read at the take's clock (M7). The loudness track (M2) can still scale how far, so that a
  shout opens further. The text rhythm stays for lines with no take. Likely `face.rs` (a viseme
  target beside `Want::talk`) and `story/director/cut.rs`. Fixed when: in the `mouth.mjs` clips the
  lips meet on the b of "Nobody" (`01-out.l1`) and on the m and p of "My dad" and "papers"
  (`04-the-old-man.k5`, `01-out.l4`), and the strips show more than two different shapes a line.
  **Done** (2026-11-25): while a take with a viseme track plays, `perform` reads
  `story::mouth::viseme` at the take's clock plus `LEAD` (50 ms): each Rhubarb letter's
  `face::Viseme` (`from_rhubarb`, as far as `Viseme::amount`), blended into the next over 70 ms
  centred on the change, except that an A (m, b, p) is held whole: the blend into it ends as it
  begins and the blend out starts as it ends, and the rig presses the lips at 45 a second (the
  rest of the shape follows at 22). The loudness track scales the shape's jaw (`face::loud_jaw`:
  0.55 to 1.3 times, and a little more on each loud syllable unless the lips are pressed) so a
  loud syllable opens wider. A take without a viseme track keeps the loudness path; a line with
  no take, the text rhythm. Snapshot `lips` / `lips_other` (the gap between the middles of the
  lips, mm) and `mouth.mjs`'s `closures`, `mbp`, `aHit` and `--compare` measure it.
  Measured (`harness/out/mouth/visemes.html`, `mouth.mjs --cam close` on 01, 02, 04 and
  06-market-day on WebGPU, before and after line by line; Ladjo's 13 lines; the others' 24 after
  the semicolon): the lips meet on 19 of his 21 A shapes (1 before) and 44 of their 45 (2), a
  median 4 ms (10 ms) after the A begins, the latest 25 ms; the lips close 21 (48) times in
  speech against 22 (55) runs of m, b and p in the words: 4 (11) before. "Nobody" (`01-out.l1`) closes on its b,
  `04-the-old-man.k5` on Nobody, me, kept, them and himself (Rhubarb missed the m of "My"),
  `01-out.l4` on 2 of its 3 A (the third, 40 ms long, comes to 0.27 mm). The jaw's lag behind
  the loudness is unchanged (median -10 ms; every line -30 to +40), nothing moves after a take
  that did not before (Ladjo 0 s; the others' held expressions as before), and the strips show
  closed, spread, open and rounded mouths in one line. The cost: fewer openings (his jaw 39 for
  84 syllables against 58, his lips 56 against 71; the others' lips 188 for 300 against 250), as
  Rhubarb's shapes run longer than a syllable, and the widest jaw a median 11.7 degrees (13.2).
  In 04 the lesson cut never ended in either run (held on k9 for 13 minutes with its take over:
  `until story_mode != cut` timed out), not a mouth matter.
- [x] **M9 Nobody's mouth moves in passenger conversations.** `Director::speaking` knows only
  `Phase::Talk` and `Phase::Cut`. The lines of a `passenger` stage's dialogue (a `Phase::Ride` with
  a talk: Sophi driving Ladjo in `06-market-day`) show their subtitles and play their takes with
  every mouth shut. Measured: `mouth/webgpu-close/06-market-day`, lines r1-r6 (Sophi's and
  Ladjo's own r2 and r5, the camera on him) all played their takes with the jaw at 0 throughout,
  where the same scene's conversation lines s1-s5 and l1 open to 14 degrees (`summary.json`,
  `maxJaw`). Likely `core/src/story/director/cut.rs` `speaking` (add the ride's talk). Fixed
  when: `node mouth.mjs 06-market-day` gives `06-market-day.r1` to `r6` a `maxJaw` over 5.
  **Done** (2026-11-24): `speaking` takes the ride's talk as a conversation's; `perform` gives
  the ride's driver her mouth through `Driven::perf`, which `render/cars.rs` puts on the figure
  at the wheel, and the passenger seat in `render/people.rs` now carries his performance and
  animates his face near the camera (it did neither); the snapshot's `mouth_other` counts the
  drivers. Test `whoever_speaks_on_a_ride_moves_their_mouth`.

**Measured after M1, M2, M7, M9** (2026-11-24, `mouth.mjs --cam close` on 01, 02, 04, 05 and
06-market-day on WebGPU, 01 and 04 on WebGL; `harness/out/mouth/after.html`, before against
after line by line, its runs in `mouth/after/`). WebGPU, Ladjo's 14 lines (the others' 25 after
the semicolon):

| | was | now |
| --- | --- | --- |
| lag of the jaw behind the take (median) | 100 ms; 100 | 0 ms; 0 (every line -20 to +20 but `05.b4`, Maureen at rest 25 m off) |
| speech frames at 85 % of full opening or more (median) | 92 %; 94 % | 16 %; 9 % |
| openings / syllables | 20/94 (0.21); 0.19 | 65/94 (0.69); 164/297 (0.55) |
| take's pauses with the mouth open over 3 degrees (median) | 50 %; 67 % | 0 %; 0 % |
| the jaw still moving after the take ends (longest; lines over 0.15 s) | 1.25 s; 20 lines | 0 s; none |
| 06's ride, r1-r6, `maxJaw` | 0 throughout | 12.5 to 14.2 |
| the jaw in speech (median, everyone) | 13.8 degrees | 7.8 |

WebGL (Ladjo's 9 lines): lag 100 to -10 ms, wide 93 % to 10 %, openings 13/62 to 39/62, open in
pauses 51 % to 6 %, moving after the take 1.23 s to 0. `mouth.mjs`'s own `movesAfterEnd` (the
jaw over 2 degrees after the take) still reads up to 4 s on 11 lines: each is a still 2.8 degrees
(the held expression's open mouth: Abraham, Sophi, the lads) or Maureen's `afraid` at 7.2, not
talk. The others open less often than Ladjo (0.55 a syllable): their takes are faster and run
syllables together; visemes (M3, M8) are the next step.

### Polish

- [x] **M10 Expressions and speech fight over the corners.** Talking under `wary` or `angry` (the
  expression's `TIGHT`) pulls the corners in while the jaw drops, so the mouth becomes a small
  round hole and the two read alike; `warm` and `grief` barely change the talking mouth
  (`mouth/img/ladjo-expressions-open60.jpg`: wary, angry, warm and grief at 0.6 open, then amused
  shut). Let speech take the corners' in and out, keep the expression's up and down with the brows
  and lids, and let a pressed-lip expression narrow the jaw rather than the corners. Likely
  `face.rs` `Rig::pose`. Fixed when: the `lips` shots `ladjo-*-open60` read as five different
  moods while talking.
  **Done** (2026-11-25, `face.rs` `Rig::pose`): while talking, speech owns the corners' in and
  out (a smile's pull out eases by half, a tight expression's pull in by 85 %), the expression
  keeps their up and down (a smile's lift and a grief's droop each hold a third more against the
  jaw's pull), its brows and its lids; a pressed-lip expression narrows the jaw instead (by up to
  a third: `wary` and `angry` talk through their teeth); talking angry lifts the upper lip off the
  teeth, a smile shows them, grief draws the lower lip down. `webgpu/lips` 160-165
  (`ladjo-{wary,angry,warm,grief,afraid}-open60`, `ladjo-amused-shut`): wary narrow-eyed with a
  part-open mouth, angry a narrow jaw and bared teeth under the frown, warm a broad open smile,
  grief the corners down under raised inner brows, afraid wide-eyed and open. All subtle.
- [x] **M11 The head and eyes do not speak with him.** Blinks (every 2-6 s, sometimes a double),
  eye darts and the eyes turning to the speaker are there (`face.rs`; blinks show in the
  `mouth.mjs` strips).
  But the head holds still through a line and the brows never move with stress, which, with a jaw
  that only gates, leaves him a ventriloquist's doll in close-ups. With M2 or M3: small nods and
  brow lifts on the loudest syllables, a blink at the end of a phrase, and a breath before a line
  (a slight lift of the chest and a parting of the lips). Likely `face.rs`, `gesture.rs` (`Body`)
  and `story/director/cut.rs`. Fixed when: a close-up line in `mouth.mjs` shows the head moving with
  the phrase and a blink at its end.
  **Done** (2026-11-25, `face.rs` `Beat`, read by `render/people.rs`): the stress of the syllable
  now is the opening run well past what the speech has been running at (a slow follower over
  0.4 s); on it the head nods down up to 2.6 degrees (`Rig::nod`, added to the head's tip) and
  the brows lift 2.6 mm, coming on in about 0.1 s and going in a third of a second; at the end
  of a phrase (0.9 s of speech or more, then 0.16 s of quiet) the eyes blink, unless a blink has
  just been. Works from either mouth driver (track or text rhythm), so for every speaker near the
  camera. The breath before a line is not done (no chest bone of the face to lift; left).
- [x] **M12 How close the cameras get.** Through the game's cameras his whole speaking range is
  about 21 px tall in 01's `mclose` cut shot (`mouth/img/game-cameras-l1-l3.jpg`, left) and 9 px in
  a conversation (right: a 40 mm lens 3.75 m off, over the constable's shoulder). In conversations
  nobody can see lips, only an open or a shut mouth, so M4-M8 matter for the cut scenes' `close`
  and `mclose` shots and for the `faces` and `lips` close-ups. If the author wants the
  conversations to show acting, a longer lens on the speaker (60-85 mm) in `talk_camera`
  (`core/src/story/director/camera.rs`) would double it. Decide first; no code until then. (The
  orbit camera at 0.5 m in `mouth.mjs` also cuts into his cap at the near plane, as in
  `close-01-out.l3_0.5.jpg`: a harness framing, not a game bug.)
  **Done** (2026-11-25; the author chose "closer on lines"): `talk_camera` keeps its places (both
  shoulders, closer, higher, side-on; the choice kept while the same one speaks to the same one;
  the line-of-sight checks), and while a line is being said it frames a medium close-up of the
  speaker: the lens is chosen for 0.92 m of picture at their face (`TALK_FRAME`, `talk_lens`,
  40-110 mm; about 85-95 mm from over a shoulder), the face a little above the middle. Between
  the exchanges it is the wider 40 mm from the same place: the first 1.6 s of a talk (all of a
  short first line), the quiet after a take that has ended when the line holds on 1.2 s or more
  after it, and a choice; a sat speaker's wider shot takes in the seat (P17). New snapshot field
  `story_mouth_px` (the speaker's full opening on a 720-line picture through the story's camera)
  and `mouth.mjs` reports it for every speaker in `--cam game` runs. Test
  `a_talk_goes_in_close_on_whoever_speaks` (11's hide talk: opens wide, every later line closer
  than 40 mm with the mouth 20 px or more). The mouth.mjs numbers through the game camera on 02 and 04 are still to be measured (the Studio disk was full).
