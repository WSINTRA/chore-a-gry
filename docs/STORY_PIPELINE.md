# The story pipeline

How the story of `docs/STORY.md` becomes playable scenes: text files a writer edits, fixed steps
that check them and turn them into game content, voice scripts and test scenarios, and the
director in the core that plays them. Read `docs/STORY.md` (above all its representation rules)
before writing anything.

This file is the pipeline and the scene files' syntax. Each feature of a scene has its own page
in `docs/story/`, so that work on one does not touch the others (add a page there for a new one
and a line here):

- [cuts.md](story/cuts.md): cut scenes, their shots and camera, their set, driving vehicles
- [performance.md](story/performance.md): faces, gestures, hand poses, poses, looks
- [narrators.md](story/narrators.md): the run record and the Skelby Gazette's front pages
- [sight.md](story/sight.md): nothing pops in view; the hour never changes in view
- [days.md](story/days.md): the days before the fair
- [runtime.md](story/runtime.md): what the director does with the scenes in the game
- [actions.md](story/actions.md): what he does when a stage gets him somewhere (`act`): examine,
  peer, kindle, lift, set down; the tether prop

## The steps

One command runs them all, in order, from the repository root:

    node harness/story.mjs                 # every scene, on the WebGPU client
    node harness/story.mjs 03-graft        # the same, playing only that scene's scenario
    node harness/story.mjs --no-build      # story files unchanged since the last build
    node harness/story.mjs status          # only the status table, from what is on disk
    node harness/story.mjs looked 03-graft # you have looked at that scene's contact sheet

The heavy work runs on the build machine (`harness/remote.sh`, slot `CAG_SLOT`, default
`story`); `--local` runs it here instead.

| Step | What it does | Where its output goes |
| --- | --- | --- |
| (a) check | Reads every file of `story/` and stops the pipeline with `file:line: error: ...` for anything wrong: unknown characters, places, marks, words, dialogue or cuts; a stage that can never be reached; a `needs` on a scene that does not exist or comes later, or on a flag nothing sets; dialogue spoken by someone who is not in the scene; a cut-scene timeline whose shots leave a gap or overlap or do not end with it; banned words in narration or HUD text (`story/rules.txt`); a scene file not compiled in. Warnings (not fatal): a Romanes spelling used without its `{word}` markup, words that suggest mysticism, dialogue or cuts nothing plays. | `harness/out/story/check.txt` |
| (b) compile | Builds the game. The story files are compiled in with `include_str!` (`core/src/story/data.rs`, `embedded`), so a build always carries the files as they are. | `executor-wasm/pkg*`, `harness/out/story/build.json` |
| (c) voice scripts | One script per scene, one block per line of dialogue: its take id and file name, speaker, the line as spoken, a respelling for each Romanes word, the delivery note, whether it is recorded. And one per voice across all scenes. Take ids are `<scene>.<line key>`: never a number from the order, so adding, cutting or moving lines leaves the other takes matched. Also `voice/manifest.json`, the list of recorded takes and music files the game may play, and a mouth track per take (its loudness every 10 ms from ffmpeg, scaled to the take's own range, one character a frame; compiled in, `core/src/story/mouth.rs`): run the pipeline again when a take changes. The viseme tracks beside them (the mouth shapes of each take, from Rhubarb Lip Sync) are made by `harness/remote.sh lipsync` (`harness/README.md`), not by this step, which says which takes lack one; run it after new takes come in. | `voice/scripts/<scene>.txt`, `voice/scripts/_by_actor/<voice>.txt`, `voice/manifest.json`, `story/mouth/tracks.txt` (and `story/mouth/visemes.txt` by `remote.sh lipsync`) |
| (d) scenarios | One harness scenario per scene that plays it start to finish with scripted input (the first option of each choice), shoots every cut-scene shot and every stage, and checks that the scene is done, that its flags are set and its words learned, and that the director met no errors. | `harness/scenarios/story-<scene>.hw` |
| (e) run | Plays the scenarios on the build machine. Each makes a contact sheet. | `harness/out/[webgpu/]story-<scene>/`, `harness/out/story/<scene>.png` |
| (f) report | The status table: per scene, validated, compiled into which client, scenario passing, lines recorded, shots looked at; the places the story needs that the map lacks; the checker's output. | `harness/out/story/status.md` |

(a), (c) and (d) are one program (`cargo test -p chore_core --release --lib story_pipeline --
--ignored --nocapture`, which `harness/remote.sh story` runs and fetches back). It writes nothing
unless the check is clean, and it always writes the same bytes for the same story files (and the
same recorded takes): everything is generated in a fixed order from the files alone.

It also prints, as warnings, every staged walk (a cut's `move`) that goes wrong on the town as
built (`core/src/story/director/walks.rs`): `blocked`, something solid across the straight line
from where the cast member stands to the mark (a cut's walker steps straight at it and treads on
the spot there), or `unroutable`, no way to the mark at all; each with its scene file and line.
The test `every_staged_walk_has_a_clear_way` holds them to the list
`core/src/story/director/walks.txt`, which only shrinks (`WALKS_BLESS=1` to write it).

"Shots looked at" counts only when the contact sheet you looked at is the one on disk now: run
`node harness/story.mjs looked <scene>` after looking (it records the sheet's hash in
`story/looked.txt`); a new run makes it stale.

## Adding a scene

1. Read `docs/STORY.md`: the beat, its Play / Scene / Words / Where, section 2's rules.
2. Copy the nearest scene in `story/scenes/` to `NN-name.txt` (the id is the file name), and
   add the file to `embedded::SCENES` in `core/src/story/data.rs` (the checker tells you if you
   forget).
3. Write `needs`, the places (by name, with a `fallback` for any the map lacks), the marks, the
   cast, the stages, the dialogue and any cut scenes. Mark it `draft` until the author signs the
   lines off. New characters go in `story/cast.txt`, new words in `story/words.txt` (from the
   Lav wordbook only), new music cues in `story/music.txt`.
4. `node harness/story.mjs <scene>`. Fix every error it names; read the warnings.
5. Look at `harness/out/story/<scene>.png` (and single shots in
   `harness/out/webgpu/story-<scene>/`). Change camera framing, marks and timings until the cut
   scenes read as scenes; run again. Then `node harness/story.mjs looked <scene>`.
6. Tell the author the scene's voice script is ready (`voice/scripts/<scene>.txt`). Recordings
   come back as `voice/takes/<take>.wav` (or `.ogg .opus .mp3 .m4a .flac`); run the pipeline
   again so the manifest lists them.
7. Add or close the scene's task in `harness/tasks/story.md`.

## The files

All of them are plain text, one thing per line. `#` at the start of a line, or followed by a
space, starts a comment. Words are separated by spaces; "double quotes" hold a word with spaces
(`""` is an empty one). An indented line belongs to the `stage`, `dialogue` or `cut` above it.

### `story/cast.txt`

    id   "Display name"   look   voice   #colour
    abraham  "Abraham"  ped:4  abraham  #9fd0ff

`look`: `player` (Ladjo), `ped:<n>` (townsperson model `n % 10`, height from the tens; see `ped`
in `harness/README.md`), `cop:<n>`, `none` (heard, not seen: the narrator). `voice` names the
by-actor script. `colour` is the speaker's name in subtitles. `ladjo` and `narrator` must exist.

### `story/words.txt`

    id   "spelling"   "meaning"   "respelling"   theme   "HUD words"   source
    gry  "gry"  "horse"  "GRY, to rhyme with dry"  animals  "horse,cob"  docs

The only Romanes a scene may use. `HUD words` are the English words on the HUD this one replaces
once known ("Horse" becomes "Gry"), `-` for none. `source`: `docs` (named in `docs/STORY.md`) or
`lav` (checked against the Lav wordbook).

### `story/rules.txt`

    ban-in-narration-and-hud <words...>   # never in narrator lines, objectives, choices, titles, toasts
    warn-anywhere <words...>              # a warning wherever they appear

### `story/music.txt`

    cue   "file under assets/music"

### `story/scenes/NN-name.txt`

Header lines:

| Line | Meaning |
| --- | --- |
| `scene <id>` | must match the file name |
| `title "<text>"`, `act <n>`, `beat <n>` | as in `docs/STORY.md` |
| `draft` | the lines are a first draft (the voice script says so) |
| `needs <scene-id>... flag:<flag>...` | what must be done first; the scene starts on its own once it is |
| `time <hour>` | the hour the scene begins at |
| `music <cue> [hold]` | music when it begins (the score: it fades two seconds into play, or with `hold` plays on until a `music stop`; see "Voice and music" in `docs/story/runtime.md`) |
| `play <cast>` | the scene is played as this cast member (one with a model of their own, `person:<name>`), not as Ladjo: she walks, drives and is the HUD's, the camera's and the stages' as he is, and her lines, moves and shots are the player's (`ladjo` in the scene's lines is then nobody). The switch is made as the scene begins, under its dip to black (a scene played as somebody else, or the first as Ladjo again after one, always begins under one); Ladjo's money, guns, health, police heat and place are kept and given back when the next scene is his (`Sim::play_as`). A `cast` line for her only sets her start pose, as one for Ladjo does. Used by `09-the-horsebox` (Sophi) |
| `start <mark> [teleport]` | where the player is put when the scene is jumped to (harness, reload); with `teleport`, also when it follows on in play |
| `place <alias> "<name>" [fallback "<name>"]` | a named place, found at run time exactly as `place <name>` finds it (any part of the name). Never coordinates. A place the map lacks needs a fallback and is listed in the status table |
| `mark <id> <place> front <right> <forward>` | a point in metres from the pavement in front of the place, facing it (for a front door, a `door` place, the pavement straight out from the door past its front garden, 6.5 m from it: `front 0 5` is on its path a step from the door) |
| `mark <id> <place> centre <east> <south>` | a point in metres from the place's middle (the green's wagon and horses are laid out this way in both towns) |
| `cast <id> at <mark> [face <target>] [face <expression>] [pose <pose>] [gesture <g>] [hand <pose>] [on <vehicle>]` | someone in the scene, on a mark from its start. `face` followed by a target is where they turn: `place`, `away`, `bearing <deg>`, or a mark, cast member or vehicle; followed by an expression (`docs/story/performance.md`) it is the face they pull. `pose`, `gesture`, `hand`: see `docs/story/performance.md`. `on`: Ladjo only, sat on a scene vehicle |
| `vehicle <id> <kind> at <mark> [face <target>] [colour <n>\|coat <n>] [unhitched]` | a vehicle for the scene: `hatch mini sedan sports jeep van police swat trap bus horsebox`. A `trap` comes with a horse in its shafts (`coat`: its coat, `map/src/coats.rs`) unless it is `unhitched`: then it stands empty, tipped forward with the shaft tips on the ground, nobody can get up on it and a `ride` cannot use it (the trap Mallone's lads burn in 05, the cob away with Maureen's mare). A `bus` is the town's bus (the 12: a 9 m midibus, `assets/bus.py`; its entrance is 3.7 m ahead of its middle on the nearside) with a driver at the wheel, held for the scene: nobody else gets in, it moves only when a cut scene drives it, and it is not put out when the scene begins but when a cut scene first drives it (on the drive's `from`, or its mark). A `horsebox` is a 7.9 m horsebox lorry (`assets/horsebox.py`, `sim/horsebox.rs`) with two stalls and a ramp at the back that a cut scene lets down and puts up (`ramp`); a horse led (`lead`) to a mark at its ramp's foot or in its box walks up the ramp into a stall and stays in the box, and `unload` brings them down again |
| `prop <id> <kind> at <mark> [face <target>]` | a loose thing: `bin postbox cone bench trolley fridge washer cooker bale stall`, and things a scene's lines are about, built in code (`models.rs`): `brazier` (an allotment brazier with the kettle on), `butt` (a water butt), `patrin` (sticks laid pointing the way, `face` the way, and a stick with a red rag), `fire` (a camp fire, alight); `tether` (the rope cut from his cob's tether stake on The Green, lying towards `face`: [docs/story/actions.md](story/actions.md)). A scene's props stay while it runs, wherever he goes |
| `clear <mark> <radius>` | the road round a mark is the scene's while it runs: no traffic, traps or passers-by are sent onto a road that passes within `radius` metres of it, and those already there go once out of sight, or all at once when a cut scene begins (`Sim::closed`, `sight.rs`). The cars at the kerbs, his own motor and the scene's own stay |
| `clear <mark> <radius> traps` | the same for horses and traps only: the town's traps are kept off the roads within `radius` metres and those on them go (out of sight, or at a cut); cars and people come and go as ever (01-out's prison road) |
| `backdrop <mark>` | the scene's `fight` is a set piece: its camera comes in lower and closer and looks towards the mark, past the nearer man, so that what is there stands behind the far one, whichever of them that is (11-the-viaduct: the town's lights below the deck). The page leaves the map and the rest of the HUD out of any story fight, set piece or not (`fight.rs` `box_camera`, snapshot `box_set`) |
| `done <effects>` | when the last stage is done |
| `errand` | one of the things a day of the week before the fair offers (`docs/story/days.md`): it never begins on its own; it is offered while its `needs` hold, once a day, and begins when he presses F on its `start` mark (under a dip when its `time` is later) |
| `hours <from> <to>` | an errand is offered only between these hours (the morning's chores: `hours 5 17`) |
| `barks` | never played: its dialogues are lines said in passing, one per speaker and named after them (the boards' regulars, `days-neighbours`); no `start`, marks or stages |

Stages run one after another (a stage whose `if` does not hold is passed over):

    stage <id> <verb> <arguments>
      text "<objective>"        # what the HUD says; {word|english} shows the English until the word is known
      if <flag> | if !<flag>
      start <effects>           # when the stage begins
      act <action> <mark>       # (go, fetch, deliver) what he does there: docs/story/actions.md
      then <effects>            # when it is done

| Verb | The player | Built on |
| --- | --- | --- |
| `go <mark> [radius]` | gets there, any way | a job target (`Mode::Any`): marker, panel, map ring |
| `drive <mark> [radius]` | gets there in a vehicle and stops | job target, `Mode::Drive` |
| `ride <vehicle> <mark> [radius]` | gets there on the scene's vehicle (the trap) and stops | job target with the job's vehicle |
| `talk <cast> <dialogue>` | walks up to them (a job target that follows them), then the conversation | dialogue |
| `say <dialogue>` | a conversation where he stands | dialogue |
| `narrate <dialogue>` | plays on while the lines run (no control taken) | dialogue |
| `cut <timeline>` | watches a cut scene (Space skips it) | the timeline |
| `wait <secs>` | waits | |
| `fetch <item> <mark>` / `deliver <item> <mark>` | goes there on foot and stays a second | job target, `Mode::Foot` |
| `follow <cast> <mark>` | keeps up while they walk to the mark (they wait if he falls behind) | |
| `escape` | gets the police heat to nothing | `Sim::heat` |
| `fight <cast>[:<style>]...` | a street fight with those of the scene's people (styles `brawler boxer big coward`; brawler by default): they come at him with their fists, take turns, and it is done when every one has had enough (a man of a story gets up once if his style has it in him, and a coward has his go before he runs); if they leave him on the floor they come again a few seconds later. When it is done they let him be: one on the floor stays down a while, the rest walk off | `fight.rs`, `boxing.rs` |
| `bout <cast> <style> <mark>` | a fair fight with one of them in a ring of onlookers on a mark, with a referee and a count; lost, it is fought again | `fight::Boxing::bout_with` |
| `chase <cars> <mark> [radius]` | gets there in a vehicle with that many of Mallone's motors after him; they are called off when he arrives. Lost (flogged, nicked), they are called off at once, and once he is on his feet it is set up again as it began, behind a fade: he is put back where the stage started, in a motor of the kind he was in then (or on foot), and fresh motors come after him | `GangCue::Chase`, a job target, `Mode::Drive` |
| `passenger <vehicle> <driver> <mark> [dialogue]` | is driven there by one of them in the scene's vehicle (she takes the shortest way by road; his keys do nothing); the dialogue plays over the ride like narration; she gets down at her door when it pulls up | `driven.rs` |
| `job <kind> [seed]` | does one of the game's jobs (`gry`, `hay`, ...) | `Jobs::job_start` |
| `work <n>` | does n jobs of his choosing from the boards | `Jobs::done` |
| `goto <stage>` / `end` | jumps / ends the scene | |

A failed or abandoned job target is set up again after two seconds: every stage is its own retry
point. A `ride` whose vehicle has gone or is a write-off gets the scene's vehicle back on its mark
when it is set up again, so it fails once, not on every retry (once he cannot see the mark: until
then the stage waits). A `ride` with him not on its vehicle first asks him to get up on it (the
marker on the vehicle). A `talk` he drives or rides up to, or a `fetch` or `deliver` he pulls up
at, gets him down of his own accord once he has stopped within 9 m; the talk begins when he is
down. A cut scene that walks him (`move ladjo`) stands him down off a vehicle first.

Dialogue:

    dialogue <id>
      say <key> <speaker> "<text>" [note "<delivery>"] [face <expression>] [gesture <g>] [if <flag>] [then <effects>]
      choose <key>
        option <key> "<label>" [then <effects>]

`face` and `gesture` on a line are what the speaker does from that line on (the expression
stays until another changes it; a held gesture stays, a nod or a shrug plays once). `<key>` names the take (`<scene>.<key>`): letters, digits, `-`, `_`, unique in the scene. Romanes
is marked `{id}` (`{gry}s` for a plural); the subtitle shows it highlighted, with its meaning
until the player knows it; the line marks the word *heard*. Picking an option sets the flag
`<dialogue>.<option>` and runs its effects; later lines can be shown only on one branch with
`if <dialogue>.<option>`. F moves a conversation on; 1-4 answer.

Cut scenes are timelines (`cut <id>`, a line a time): the syntax, the shots and their camera, the
set a cut closes, and driving the scene's vehicles are in [docs/story/cuts.md](story/cuts.md).
The Skelby Gazette's front pages (`gazette`, `answer`) are in
[docs/story/narrators.md](story/narrators.md). How everybody in a scene acts (faces, gestures,
hand poses, poses and looks) is in [docs/story/performance.md](story/performance.md).

Effects (separated by `;`): `flag <f>`, `unflag <f>`, `learn <word>`, `hear <word>`,
`standing <who> <+n>`, `item <name> <+n>`, `unlock <what>`, `cash <+n>`, `rep <+n>`,
`music <cue> [hold]|stop`, `goto <stage>`, `toast "<text>"`, `clock <hours>`, `teleport <mark>`,
`put <cast> <mark>`, `play <cast>` (the player is somebody else from now, or `play ladjo` himself
again where he was: under a fade, as he comes back where he was), `lead cob|mare <mark>` (his cob
or Maureen's mare walks off its tether on The Green to the mark, a horsebox's back, and is shut
in there; `flag cob.gone` / `flag mare.gone` keep it away after), `label <word> <subject> <secs>` (the word floats over the thing and is
*met*), `park <vehicle> <mark> <bearing>`, `board <vehicle>` (Ladjo gets in beside its driver:
see `drive` in `docs/story/cuts.md`), `burn <subject> [secs]` (flames and smoke for that long
over a vehicle, mark or cast member: a trap is left with a wheel off, its horse in the shafts
until it is charred (place it `unhitched` if no horse should be seen by it), a car a burnt-out wreck;
`burn <mark> <secs> low` is a camp fire lit in a hearth, low flames and pale smoke, nothing harmed),
`gazette` (the flags `gazette.1` .. `gazette.<n>` for the run's n front pages: see `docs/story/narrators.md`).

What is put out, taken away or moved is never seen to pop, and the hour never changes in view:
[docs/story/sight.md](story/sight.md).

The week between the offer and the fair (its calendar flags, errands and hooks) is in
[docs/story/days.md](story/days.md).

A short example (beat 3's offer, abridged):

    scene 03-graft
    title "Graft"
    needs 02-the-green
    start edge
    place green "The Green"
    place shops "Whinney Garth Shops"
    mark edge      green centre -30 -6
    mark kerbgreen green centre -35 -3
    mark shopfront shops front 0 -6
    mark lean      shops front -0.4 -4.3
    vehicle cart trap at kerbgreen face bearing 0
    cast garbo at lean face cart gesture reach

    stage shops ride cart shopfront 7
      text "Take the trap down to Whinney Garth Shops"
    stage offer cut offer
    stage answer say answer

    dialogue answer
      choose reply
        option quiet "Say nothing. Keep your eyes on the road." then standing estate 1
        option hard "Tell him to take his hand off the trap" then standing mallone -1
      say a1 ladjo "Take your hand off my trap." if answer.hard
      say a4 ladjo "I'll earn my {poshes} straight." then learn poshes

    cut offer
      0    shot 5 wide on cart angle -90 lens 35
      5    shot 5 close on ladjo angle 90 lens 85
      5.2  line a4
      10   end

## In the game

What `core/src/story/director.rs` does with the scenes (story state, stages, people on marks,
conversations, words, voice and music): [docs/story/runtime.md](story/runtime.md).

## Harness

Commands (`story ...` in a scenario or `do`): `start <scene>` (jump to it), `reset` (forget the
story), `stop`, `flag <f> [0]`, `learn <word>`, `skip` (finish the stage, or play out a cut),
`seek <secs>` (the cut scene from its start to that time, held there), `play` (let it run on),
`next` (the next line), `choose <n>`, `goto` (to what the stage wants), `mount <vehicle>` (onto a
scene vehicle), `book on|off` (the wordbook in the game), `linedur <take> <secs>`; the days'
commands are in [docs/story/days.md](story/days.md). Outside a scene
the game command `act` makes anybody perform for a close-up (`harness/README.md`; scenario
`faces`).

To try a scene without playing up to it, open the game with `?dev=1` and press F9: the dev menu
(`harness/docs/dev.md`) lists every scene and its stages and jumps to any of them, with what the
scenes before it set worked out from the files (`story jump <scene> [stage]`,
`core/src/story/director/jump.rs`): a new scene needs nothing added there.

Snapshot fields: `story_scene story_stage story_stage_id story_n` (stages done in this scene)
`story_mode` (`none play job approach act talk narrate choose cut`) `story_cut story_shot story_line
story_text story_flags story_known story_words story_done story_control story_errors story_me`
(whom the player is: `ladjo`, or whom the scene is played as); the days' fields are in
[docs/story/days.md](story/days.md).

## Where the code is

- `story/` the story; `voice/` scripts, takes and the manifest.
- `core/src/story.rs` the module and its tests (parser, checker errors with lines, stable take
  ids, the same output every time, the director playing scenes through their stages, HUD words,
  saves); `core/src/story/data.rs` the files read; `core/src/story/check.rs` step (a);
  `core/src/story/gen.rs` steps (c) and (d); `map/src/roads/named.rs` places by name;
  `core/src/story/mouth.rs` the takes' mouth tracks (loudness made in
  step (c), visemes by `harness/remote.sh lipsync`; read while a take plays); `core/src/story/director.rs` the runtime.
- Hooks, each marked `STORY HOOK`: `app.rs` (the director in the frame, the HUD
  words, the save, where the page is in the take), `story.rs` (`Scenes`: the commands, the snapshot, its page, what the director asks for), `sim.rs` (`Human::actor`, `Human::gesture`,
  `Human::perf`, `Player::perf`, `Cam::fov`), `jobs.rs`
  (`JobKind::Story`, `Job::label`, `Jobs::job_story`), `render.rs` (`stay_pose`, `pose_face`), `js.rs` and
  `executor-wasm/main.js` (`hw.panel` with the `story` panel, `hw.voice`, `hw.voicePos`, `hw.music`, the overlay, the wordbook),
  `webgpu/src/lib.rs` (the field of view).
- `harness/story.mjs` the command; `harness/remote.sh story` steps (a), (c), (d) on the build
  machine.
