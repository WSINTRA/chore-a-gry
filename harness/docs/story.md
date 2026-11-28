# The story

The story director (`core/src/story/director.rs`, `docs/STORY_PIPELINE.md`) and the figures the harness makes act (`core/src/gesture.rs`). Part of the harness's reference: `harness/README.md`.

## Commands

| Command | Meaning |
| --- | --- |
| `act <who> <what> ...` | make a figure perform, for close-ups (`core/src/gesture.rs`, `Puppets`). `who`: `player`, `ped` (the townsperson nearest the player, who then stands still), `all` (everyone made to act so far), `off` (let them all go). `what`: `face <expression>`, `gesture <g>` (again from its start), `hand <pose> [left\|right]`, `pose <pose>`, `look player\|cam\|ped\|left\|right\|up\|down\|ahead\|off`, `say "<text>" [secs]` (the mouth to the line's rhythm), `open <0-1>` / `shut` (the mouth), `viseme rest\|mbp\|ee\|ah\|oo\|fv\|l` (a mouth shape held: `core/src/face.rs` `Viseme`; `shut` lets go), `eyes shut\|open`, `cam <deg> <dist> [height] [x z]` (a camera on them: 0 in front, 90 their left; height above their feet, 1.62 the eyes; `x z` moves what it looks at off their middle, x to their left and z ahead, for a hand; `cam off`). Names as in `docs/story/performance.md` |
| `story start\|reset\|stop\|skip\|seek <s>\|play\|next\|choose <n>\|goto\|mount <vehicle>\|flag <f> [0]\|learn <word>\|book on\|off` | the story director (`docs/STORY_PIPELINE.md`, "Harness"): jump to a scene, skip a stage, hold a cut scene at a time, answer, go where the stage wants |
| `story days <day>` | the week before the fair (`core/src/story/director/days.rs`): the calendar on `mon tue wed thu`, that morning, at the varder, with 01 to 04 done as if played |
| `story errand <id>` | begin one of the days' errands where he stands (as F at its start does; the evening with Abraham under a dip to its hour) |
| `story sleep` | turn in for the night (as F at the foot of the varder's steps does): he walks to the foot of the steps (put there if he is further than 6 m or in a vehicle), goes up and in, the night's beat, a dip, and the next morning he comes out (`core/src/story/director/bed.rs`) |
| `story jump <scene> [<stage>\|- [keep]]` | the dev menu's jump (`core/src/story/director/jump.rs`, `executor-wasm/dev.js`): the story as a playthrough leaves it when the scene begins (the scenes it needs replayed in story order along the scenario's way, the first answer to every question: flags, words, standing, items, money; the calendar of the days as far as its `needs` say), the scene from its start mark at its hour, and with a stage, the stages before it played out at once (conversations to their end, cut scenes skipped, Ladjo put where each leaves him; on the trap for a `ride`, in a hatch for a `drive` or `chase`). `keep`: the story as it stands is kept (a dev save loaded back mid-scene) |
| `story tp <mark>` | Ladjo on one of the marks of the scene under way |
| `story list` | the scenes for the dev menu, as its `dev` panel (`hw.panel`): each scene's act, beat, title, draft, kind (`story errand barks`), needs and whether they are met, done, stages, marks and places; the scene and stage under way and where its marks are |
| `story want <errand\|bed\|board>` | with no scene on, `story goto` goes there (the playthrough walks it and presses F); `none` forgets it |

## Snapshot fields

The story (`core/src/story/director.rs`): `story_scene story_stage story_stage_id story_n story_mode
story_cut story_shot story_line story_text story_flags story_known story_words story_done
story_control story_errors story_mouth_px story_me story_day story_daytext story_offer story_offers
story_want story_want_x story_want_z story_bark story_bed story_door story_inside story_lamp
story_bed_marker` (see `docs/STORY_PIPELINE.md`; the days' in
`docs/story/days.md`). `story_mouth_px`
is how tall the speaker's full speech opening (2.8 cm) is on a 720-line picture through the
story's camera (cut shot or conversation) this frame, in pixels, worked out from the camera's
distance to the speaker's face and its lens (0 with nobody speaking or with the game's own camera;
it does not check the face is in frame). `story_me` is whom the player is, `ladjo` or the cast
member a scene has him play (`play`). The week before the fair (`director/days.rs`): `story_day` (`mon tue wed thu`, `fair` once the days have run out, `""`
outside them), `story_daytext` (the HUD's line, "Tuesday, three days till the fair"),
`story_offer` (what F does where he stands: an errand's id or `bed`), `story_offers` (the errands
offered now), `story_want story_want_x story_want_z` (`story want`), `story_bark` (the key of a
regular's greeting being said at a board). His varder (`director/bed.rs`, `core/src/varder.rs`):
`story_bed` (`up` going to bed, `night` shut in for the night's beat and the dip, `wake` coming
out in the morning, `""` neither), `story_door` (how far open its doors are, radians: 0 shut,
1.75 wide open), `story_inside` (he is in it behind its doors and not drawn), `story_lamp` (its
lamp is lit), `story_bed_marker` (the small marker at the foot of its steps is up). Scenarios `story-<scene>` are made by
the story pipeline (`node harness/story.mjs`); edit the scene file, not the scenario.

Faces (`core/src/face.rs`, read only): `mouth` is how far Ladjo's jaw is turned open this frame,
in degrees (0 shut or at rest; speech reaches about 14, an expression's open mouth adds to it),
and `mouth_other` the widest open of anybody else's face being animated (within 25 m of the
camera); `lips` is how far apart the middles of Ladjo's lips are (mm, from the rig: 0 when they
meet, as at rest and on an m, b or p) and `lips_other` the same for whoever else's mouth speech
moved in the last half second (-1 for nobody). `node mouth.mjs` reads them every frame to measure lip sync (below).

Lip sync (`harness/tasks/mouth.md`). Scenario `lips` holds Ladjo's mouth open in steps from the
front, three-quarter and side, holds each viseme (`ladjo-viseme-<name>-front`, `-3q`, 0.7 m off), films him talking close on the mouth (the syllable rhythm of `act
... say`, no take), under each expression, and Abraham, the constable and Garbo the same; each
shot's `mouth` / `mouth_other` is in `report.json`. A shot takes game time (the game runs on
while the picture is read back: about a tenth of a second of the clock for a clipped shot), so
its bursts are clipped to the face and slow the world with `speed` (0.15 for Ladjo, about 60
pictures a second of face time over the first second or so of each line; 0.3 for the others).

`node mouth.mjs [scene...] [--cam close|game]` plays story scenes with
their recorded takes (cut scenes from a moment before their first recorded line, conversations at
their own pace, stopping after the last stage with lines), logs every frame the mouths, where
the page told the game it was in the take (`hw.voicePos`, wrapped) and where the take is (its
`currentTime`), and films it with the DevTools screencast. `close` puts an orbit camera 0.7 m in
front of Ladjo's face (nearer, the near plane cuts into his cap and nose); `game` keeps the
scene's own cameras. `--analyse` then measures each line against its take's loudness (the lag of
the jaw behind the take, how much of the speech the jaw is wide open or shut, open in the take's
pauses, moving after the take ends, openings against syllables, and the lips: `closures`, the
times they come together under 0.25 mm after being over 1 mm apart within the take's speech,
against `mbp`, the runs of m, b and p in the line's words, and `aHit`, how many of the take's
Rhubarb A shapes in `story/mouth/visemes.txt` they meet within 60 ms) and cuts a clip with the take on
its sound track and a strip of frames per line; `--report` writes `out/mouth/report.html`
(with `out/mouth/findings.html` put in, if there is one). `--dir <name>` keeps a run's films,
metrics and report under `out/mouth/<name>/` (a before and an after). About ten minutes a scene. On the
build machine: `CAG_SLOT=mouth harness/remote.sh sh 'cd harness && node mouth.mjs && node
mouth.mjs --analyse'`, then fetch `harness/out/mouth/` without `frames/`.

`node cutscenes.mjs [scene...]` films the `story-<scene>` scenarios as videos for voice auditions (cut scenes and
conversations at real speed, the rest fast-forwarded, subtitles burned in, recorded takes on the
sound track) and writes `out/cutscenes/index.html` with every line under its video; `--page`
only rebuilds the page. Run it on the build machine: `CAG_SLOT=cutscenes harness/remote.sh sh
'cd harness && node cutscenes.mjs'`, then fetch `harness/out/cutscenes/`.
