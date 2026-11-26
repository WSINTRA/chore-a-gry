# The story pipeline

How the story of `docs/STORY.md` becomes playable scenes: text files a writer edits, fixed steps
that check them and turn them into game content, voice scripts and test scenarios, and the
director in the core that plays them. Read `docs/STORY.md` (above all its representation rules)
before writing anything.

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
| (c) voice scripts | One script per scene, one block per line of dialogue: its take id and file name, speaker, the line as spoken, a respelling for each Romanes word, the delivery note, whether it is recorded. And one per voice across all scenes. Take ids are `<scene>.<line key>`: never a number from the order, so adding, cutting or moving lines leaves the other takes matched. Also `voice/manifest.json`, the list of recorded takes and music files the game may play, and a mouth track per take (its loudness every 10 ms from ffmpeg, scaled to the take's own range, one character a frame; compiled in, `story/mouth.rs`): run the pipeline again when a take changes. The viseme tracks beside them (the mouth shapes of each take, from Rhubarb Lip Sync) are made by `harness/remote.sh lipsync` (`harness/README.md`), not by this step, which says which takes lack one; run it after new takes come in. | `voice/scripts/<scene>.txt`, `voice/scripts/_by_actor/<voice>.txt`, `voice/manifest.json`, `story/mouth/tracks.txt` (and `story/mouth/visemes.txt` by `remote.sh lipsync`) |
| (d) scenarios | One harness scenario per scene that plays it start to finish with scripted input (the first option of each choice), shoots every cut-scene shot and every stage, and checks that the scene is done, that its flags are set and its words learned, and that the director met no errors. | `harness/scenarios/story-<scene>.hw` |
| (e) run | Plays the scenarios on the build machine. Each makes a contact sheet. | `harness/out/[webgpu/]story-<scene>/`, `harness/out/story/<scene>.png` |
| (f) report | The status table: per scene, validated, compiled into which client, scenario passing, lines recorded, shots looked at; the places the story needs that the map lacks; the checker's output. | `harness/out/story/status.md` |

(a), (c) and (d) are one program (`cargo test -p chore_core --release --lib story_pipeline --
--ignored --nocapture`, which `harness/remote.sh story` runs and fetches back). It writes nothing
unless the check is clean, and it always writes the same bytes for the same story files (and the
same recorded takes): everything is generated in a fixed order from the files alone.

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
| `music <cue> [hold]` | music when it begins (the score: it fades two seconds into play, or with `hold` plays on until a `music stop`; see "Voice and music" below) |
| `play <cast>` | the scene is played as this cast member (one with a model of their own, `person:<name>`), not as Ladjo: she walks, drives and is the HUD's, the camera's and the stages' as he is, and her lines, moves and shots are the player's (`ladjo` in the scene's lines is then nobody). The switch is made as the scene begins, under its dip to black (a scene played as somebody else, or the first as Ladjo again after one, always begins under one); Ladjo's money, guns, health, police heat and place are kept and given back when the next scene is his (`Sim::play_as`). A `cast` line for her only sets her start pose, as one for Ladjo does. Used by `09-the-horsebox` (Sophi) |
| `start <mark> [teleport]` | where the player is put when the scene is jumped to (harness, reload); with `teleport`, also when it follows on in play |
| `place <alias> "<name>" [fallback "<name>"]` | a named place, found at run time exactly as `place <name>` finds it (any part of the name). Never coordinates. A place the map lacks needs a fallback and is listed in the status table |
| `mark <id> <place> front <right> <forward>` | a point in metres from the pavement in front of the place, facing it (for a front door, a `door` place, the pavement straight out from the door past its front garden, 6.5 m from it: `front 0 5` is on its path a step from the door) |
| `mark <id> <place> centre <east> <south>` | a point in metres from the place's middle (the green's wagon and horses are laid out this way in both towns) |
| `cast <id> at <mark> [face <target>] [face <expression>] [pose <pose>] [gesture <g>] [hand <pose>] [on <vehicle>]` | someone in the scene, on a mark from its start. `face` followed by a target is where they turn: `place`, `away`, `bearing <deg>`, or a mark, cast member or vehicle; followed by an expression (below) it is the face they pull. `pose`, `gesture`, `hand`: see "Performance" below. `on`: Ladjo only, sat on a scene vehicle |
| `vehicle <id> <kind> at <mark> [face <target>] [colour <n>\|coat <n>]` | a vehicle for the scene: `hatch mini sedan sports jeep van police swat trap bus`. A `bus` is the town's bus (the 12: a 9 m midibus, `assets/bus.py`; its entrance is 3.7 m ahead of its middle on the nearside) with a driver at the wheel, held for the scene: nobody else gets in, it moves only when a cut scene drives it, and it is not put out when the scene begins but when a cut scene first drives it (on the drive's `from`, or its mark) |
| `prop <id> <kind> at <mark> [face <target>]` | a loose thing: `bin postbox cone bench trolley fridge washer cooker bale stall`, and things a scene's lines are about, built in code (`models.rs`): `brazier` (an allotment brazier with the kettle on), `butt` (a water butt), `patrin` (sticks laid pointing the way, `face` the way, and a stick with a red rag), `fire` (a camp fire, alight). A scene's props stay while it runs, wherever he goes |
| `clear <mark> <radius>` | the road round a mark is the scene's while it runs: no traffic, traps or passers-by are sent onto a road that passes within `radius` metres of it, and those already there go once out of sight, or all at once when a cut scene begins (`Sim::closed`, `sight.rs`). The cars at the kerbs, his own motor and the scene's own stay |
| `clear <mark> <radius> traps` | the same for horses and traps only: the town's traps are kept off the roads within `radius` metres and those on them go (out of sight, or at a cut); cars and people come and go as ever (01-out's prison road) |
| `backdrop <mark>` | the scene's `fight` is a set piece: its camera comes in lower and closer and looks towards the mark, past the nearer man, so that what is there stands behind the far one, whichever of them that is (11-the-viaduct: the town's lights below the deck). The page leaves the map and the rest of the HUD out of any story fight, set piece or not (`fight.rs` `box_camera`, snapshot `box_set`) |
| `done <effects>` | when the last stage is done |
| `errand` | one of the things a day of the week before the fair offers (below, "The days before the fair"): it never begins on its own; it is offered while its `needs` hold, once a day, and begins when he presses F on its `start` mark (under a dip when its `time` is later) |
| `hours <from> <to>` | an errand is offered only between these hours (the morning's chores: `hours 5 17`) |
| `barks` | never played: its dialogues are lines said in passing, one per speaker and named after them (the boards' regulars, `days-neighbours`); no `start`, marks or stages |

Stages run one after another (a stage whose `if` does not hold is passed over):

    stage <id> <verb> <arguments>
      text "<objective>"        # what the HUD says; {word|english} shows the English until the word is known
      if <flag> | if !<flag>
      start <effects>           # when the stage begins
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
| `bout <cast> <style> <mark>` | a fair fight with one of them in a ring of onlookers on a mark, with a referee and a count; lost, it is fought again | `Sim::bout_with` |
| `chase <cars> <mark> [radius]` | gets there in a vehicle with that many of Mallone's motors after him; they are called off when he arrives. Lost (flogged, nicked), they are called off at once, and once he is on his feet it is set up again as it began, behind a fade: he is put back where the stage started, in a motor of the kind he was in then (or on foot), and fresh motors come after him | `Sim::gang_chase`, a job target, `Mode::Drive` |
| `passenger <vehicle> <driver> <mark> [dialogue]` | is driven there by one of them in the scene's vehicle (she takes the shortest way by road; his keys do nothing); the dialogue plays over the ride like narration; she gets down at her door when it pulls up | `driven.rs` |
| `job <kind> [seed]` | does one of the game's jobs (`gry`, `hay`, ...) | `Sim::job_start` |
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

Cut scenes are timelines. Every line starts with its time in seconds:

    cut <id>
      letterbox off                     # (on by default)
      0    shot 6 wide on ladjo from wallend lens 135 height 1.5
      0.8  line n1
      6    shot 4 close on abraham angle 20 lens 85 push 0.5
      6.2  move ladjo to stand [walk|stroll|run]
      7    face ladjo abraham               # turn to face someone or something
      7    face abraham warm                # an expression (see Performance)
      7    pose abraham sit-bale
      7    gesture abraham explain
      7    hand abraham mug left            # a hand pose: left, right or (no word) both
      7    look ladjo ahead                 # whom they look at: a cast member, mark or vehicle, ahead, or auto
      8    sound creak
      8    music <cue> [hold]|stop
      9    fade out 1.5    /    fade in 1.5
      9    title "<big>" "<small>" 4
      9    paper "<headline>" "<standfirst>" 4   # the Skelby Gazette's front page over the picture
      9    gazette 2 6                       # the Gazette's 2nd front page about this run (below)
      15   answer 2                          # Abraham's answer to it: the line the run chose
      9    do <effects>
      9    drive bus from busin to busstop 7  # a vehicle of the scene, in a straight line
      9    door bus open|shut
      10   end

Shots must follow one another from 0 to `end` with no gap. `shot <secs> <framing> on <subject>`:
framings `xclose close mclose medium full wide xwide` set how much of the subject fills the frame;
the subject is a cast member, a mark or a vehicle, or two joined by `+` for a two-shot. Options:
`lens <mm>` (35 mm-equivalent focal length: it sets the field of view, and the camera stands as
far off as the framing needs), `angle <deg>` round the subject from in front of it (90 its left,
180 behind), `height <m>` above the ground, `from <mark>` (the camera stands on a mark and looks
at the subject), and one move over the shot: `push <m>`, `pull <m>`, `pan <deg>`, `rise <m>`.
`line <key>` shows a line of any dialogue of the scene and plays its take. A take is not cut
short by the timeline: give the next line a time after the take has ended (step (a) warns, from
the recorded file's length, when a line would start while the one before is still being said);
a cut that ends while its last take plays holds its last picture until the take is done (up to
four seconds), so the next stage does not talk over it.

A shot's camera must see its subject: where the shot puts it is checked when the shot begins
(a wall or anything built, a vehicle, somebody else or a horse between it and the faces of the
subjects, or the middle of a vehicle or mark), and if it cannot it goes further round the
subject at the shot's own height (20, 40, 60 degrees either way), then a little higher (0.35 m),
then further round (90, 125), and only last well above (0.9 m: at the 2 m of a long-lens
close-up that looks down over the face at the ground behind it), or from a mark steps aside and
up, to the first place that can, and keeps there for the shot (`camera.rs`, `clear_view`). A
shot `on` a thing (a fire, a brazier) with somebody speaking over it should still have the
speaker in the picture: stand its `from` mark so the thing is in front of them. The test
`the_story_cameras_have_their_peoples_heads_in_the_picture` plays 02 to 08 and fails on any shot
or line where the head of whoever a shot is on (or of the speaker, for a shot on a thing or a
conversation's camera) is out of the letterboxed picture, or where a close shot at its framing's
own height looks down on the face by 15 degrees or more.
When a cut scene begins its set is the scene's: the roads within 14 m of where he and the
scene's people stand and of the marks it uses are closed while it plays (as `clear` does), and
the traffic, traps and passers-by on them and anybody else stood about there go. Nobody stands
in a vehicle: a mark under one parked there is a step clear of its side. The loose horses keep
away from the scene's people and from the camera. When it is over the game's camera comes back
on a side of him with room for it.

**The two narrators** (12-the-papers): the game keeps a run record (`core/src/record.rs`: people
he hurt or killed and by what, police chases, arrests, cars wrecked, honest and horse jobs, the
fight on The Green, the fair, Mallone's van, the viaduct; saved with the game; harness `record`,
`harness/docs/record.md`), and the Skelby Gazette makes four to six front pages of it from
templates, slanted and often wrong (`RunRecord::pages`). `gazette <n> <secs>` puts up the run's
n-th page as `paper` does (nothing if it has fewer); `answer <n>` plays the line of the scene the
page's template chose for Abraham's answer, by what really happened. A scene with `answer` must
have a line for every key in `record::ANSWER_KEYS`, with no `if` or `then` (the checker says
which is missing). The effect `gazette` sets the flags `gazette.1` to `gazette.<n>` for the pages
the run has, so that stages showing the fifth and sixth can be `if gazette.5`; the generated
scenario sets up a six-page run first (`record demo chaotic`).

`drive <vehicle> [from <mark>] to <mark> <secs> [on]` drives one of the scene's vehicles in a
straight line to a mark, there `secs` later: braking evenly to a stop on it, or with `on` at a
steady speed through it (it stops there when the time is up, so end the shot first). Its wheels
turn and it faces the way it goes. `from` puts it on that mark first (across town if need be:
the ground there is made), so a drive that starts a shot can jump it behind the cut; without
it, it goes on from where it is. A shot `on` the vehicle follows it (a tracking shot, at `angle`
round its heading); a shot `from` a mark watches it go by. `door <vehicle> open|shut` swings its
nearside front door (the bus's entrance folds in two). With the effect `board <vehicle>` Ladjo is sat in it beside whoever is
driving, or on a bus in the first seat behind the entrance (a shot `on ladjo` then frames him in his seat; through the window at `angle 90` only on WebGPU, as WebGL's glass is not
clear), and
goes where it is driven; `teleport` gets him out again (a bus keeps its driver). A bus left
standing when the scene ends goes once it is out of sight (`sight.rs`).

### Performance

Everybody in a scene, Ladjo included, acts on their own without being told: their head and eyes
turn to whoever is speaking (the speaker to whom he speaks to, Ladjo to the last to speak), within
what a neck allows and easing there, the eyes leading and the lids following them; they blink;
stood still they breathe and shift their weight; the speaker's jaw and lips move: with a
recording, to the mouth shapes Rhubarb heard in the take (`story/mouth/visemes.txt`: lips
pressed on m, b and p, rounded on oo and w, the lower lip tucked on f and v, blended over 70 ms),
read at the take's own clock 50 ms ahead, the jaw opening further on its loud syllables (its
loudness track); a take with no viseme track yet follows its loudness alone; with no recording,
the rhythm of the line's syllables. Shut before a take starts and after it ends. A scene says the rest:

| Word | Values | Where |
| --- | --- | --- |
| expression | `neutral wary warm amused angry afraid grief` (blended over a third of a second) | `cast ... face <e>`, `say ... face <e>`, timeline `face <cast> <e>` |
| gesture | held: `none pockets fold point mug reach wave explain search horse` (a hand on a horse's neck in front of him) `gate` (leaning on a gate, forearms on the rail) `reins` `phone` (a telephone receiver to his right ear: Ladjo has the receiver in his hand); played once and let go: `nod shake shrug tab` (lights a cigarette: the tab from his pocket to his lips, the lighter, the flame at 1.4 to 2.2 s, a drag, the tab out of his lips at 4 s and down by his side, 5 s in all; Ladjo has the tab and the lighter, and keeps the lit tab in his hand while the gesture is his) `cap` (tips his cap). A gesture asked for while he walks waits until he stands, except `nod shake shrug tab cap`, which he does on the move; each is taken up and let go over about a third of a second | `cast ... gesture <g>`, `say ... gesture <g>`, timeline `gesture <cast> <g>` |
| hand pose | `auto` (what the gesture or what he holds wants) `relaxed fist point open reins mug pockets` | `cast ... hand <h>`, timeline `hand <cast> <h> [left\|right]` |
| pose | `stand sit` (a bench or a chair; also `sit-bench`) `lean sit-step` (a low step, forearms on his knees: put the mark on the step itself) `sit-bale` (a bale of hay: one is put under them if the scene has none there) `sit-seat` (up on a trap's box: put the mark on the seat) `sit-ground` (on the ground itself, knees up) | `cast ... pose <p>`, timeline `pose <cast> <p>` |
| look | a cast member, mark or vehicle; `ahead` (looks nowhere in particular); `auto` (back to the speaker) | timeline `look <cast> <at>` |

Ladjo's gestures, hands and poses apply only while the scene has control of him (cut scenes,
conversations); his face and his look apply whenever he is in a scene. A cast member cannot be
called by the name of an expression. All of this is drawn near the camera only: beyond 25 m the
face rests and the fingers hold still (`core/src/face.rs`, `core/src/gesture.rs`).

Effects (separated by `;`): `flag <f>`, `unflag <f>`, `learn <word>`, `hear <word>`,
`standing <who> <+n>`, `item <name> <+n>`, `unlock <what>`, `cash <+n>`, `rep <+n>`,
`music <cue> [hold]|stop`, `goto <stage>`, `toast "<text>"`, `clock <hours>`, `teleport <mark>`,
`put <cast> <mark>`, `play <cast>` (the player is somebody else from now, or `play ladjo` himself
again where he was: under a fade, as he comes back where he was), `lead cob|mare <mark>` (his cob
or Maureen's mare walks off its tether on The Green to the mark, a horsebox's back, and is shut
in there; `flag cob.gone` / `flag mare.gone` keep it away after), `label <word> <subject> <secs>` (the word floats over the thing and is
*met*), `park <vehicle> <mark> <bearing>`, `board <vehicle>` (Ladjo gets in beside its driver:
see `drive` above), `burn <subject> [secs]` (flames and smoke for that long
over a vehicle, mark or cast member: a trap is left with a wheel off, a car a burnt-out wreck;
`burn <mark> <secs> low` is a camp fire lit in a hearth, low flames and pale smoke, nothing harmed),
`gazette` (the flags `gazette.1` .. `gazette.<n>` for the run's n front pages: see "The two narrators").

Nothing pops in or out in view (`core/src/story/director/sight.rs`). A scene that follows on from
the last one, with Ladjo where it left him, puts out its cast, props and vehicles only where he
is not looking; the rest wait until their marks are out of sight, and someone a stage needs
before then walks in from out of sight. What a finished scene leaves in view stays until he looks
away. `put` on someone in view is a walk, finished once out of sight (in a cut scene it is at
once: the cut frames it, and someone knocked down is lifted off the floor onto the mark, for
the cut to pose: a man beaten in a `fight` sat up on the road with `pose <cast> sit-ground`). A cut scene, a `teleport` or a jump puts everything out at once. The
cob's tether (`flag cob.gone`, the gry job) changes only out of sight too, so set the flag before
he can see the wagon (01 sets it as it begins). The cob and trap he brings home on the gry job
stand where he got down until out of sight, and the cob is back on his tether only after that.

The hour never changes in view (`core/src/story/director/dip.rs`). A scene that follows on at
another hour (more than a quarter of an hour from the game's), or with `start <mark> teleport`,
begins under a dip to black (1 s out, held, 1.2 s in; after a take still playing has finished):
at black the hour is set, everything finished scenes and jobs left about goes, he is moved if the
scene says, and its cast, props and vehicles are put out at once. A `clock` outside a cut scene
waits for the next cut scene or dip; an hour or more gets a dip of its own, after any
conversation it was said in.

### The days before the fair

Garbo gives him "till the fair" (03); the player lives the days between, one at a time
(`core/src/story/director/days.rs`). A calendar on the HUD under the money ("Tuesday, three days
till the fair"): Monday is the day of the offer and of the old man (03, 04), the fair is on
Friday. The day moves on only when he sleeps: F at the back of the varder (the chores' `bed`
mark), a dip to black, seven in the morning at the varder. Turning in early just moves on. Each
day offers, in any order or not at all, the `errand` scenes `story/scenes/days-*.txt`: the
morning's chores at the hearth (`days-chores`: fire, water, hay for the cob, as in 02; a point
of standing and "kushti"), a day's graft from the boards (the game's own jobs, no scene), and the
evening with Abraham on its day (`days-tue`, `days-wed`, `days-thu`: one word each). The boards'
regulars greet him once a day (`days-neighbours`, a `barks` scene; `jobs.rs` `REGULARS`).

The calendar is flags, so scenes wait on it with `needs`: `days.on` (04 sets it as it ends),
`today.<mon|tue|wed|thu>` (one at a time), `evening.<day>` (the hour has reached 17 that day, or
he went to bed: the evening comes before the night), `days.out` (he has slept the last day). 05
`needs ... flag:evening.wed` (Mallone stops waiting after Wednesday's lesson, or when he turns in
without it); 06 `needs ... flag:days.out`. With no scene playing, a scene the calendar or an
errand has made ready begins at once (or under the night's dip). Hooks: each evening with Abraham
sets `hook.evening-<day>` as it ends, so a scene of its own (a telling) slots in after that
evening with `needs flag:hook.evening-tue`; an errand added for a day is a new `days-*` file
with `errand` and `needs flag:today.<day>`.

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

`core/src/story/director.rs` plays the scenes. What it does:

- **Story state** (saved with the game's progress): scenes done, flags, words (heard, met,
  known), standing with people, items, the scene under way. A reload starts that scene again
  from its beginning (scenes are the checkpoints).
- **Scenes in order**: a fresh game opens on the first scene (not under the harness, and not with
  `?story=0`); each scene starts as soon as its `needs` are met. `?story=<scene>` in the page's
  address jumps to one.
- **Stages** on the jobs machinery: a place to reach is a job (`JobKind::Story`, made by
  `Sim::job_story`) with the jobs' own marker, panel, map ring and failure handling; a `job`
  stage is one of the game's jobs as it is.
- **People on marks**: the scene's characters are their own models (or townspeople models)
  placed on their marks, walking to new marks, facing, sitting, with gestures; the simulation
  leaves them alone (`Human::actor`).
- **Performance**: look, blink, breath, expressions, speech, gestures and hand poses
  (`Director::perform` decides, `face.rs` and `gesture.rs` draw, `render.rs` hooks them in).
- **Cut scenes**: the camera (position, target, field of view from the lens: both clients follow
  `Cam::fov`), moves, poses, gestures, subtitles, sounds, music, fades, titles and letterbox,
  played in the world itself. Space skips (everything still to happen happens at once).
- **Conversations**: the player stops, he and those who speak in it turn to each other, the
  camera looks at whoever speaks over the other's shoulder (when he speaks, over the shoulder
  of the last of the others in the conversation to speak, else the nearest of them; on the side
  that sees the speaker's face clear of walls, vehicles and other people, else closer in, higher,
  or from the side of the two of them),
  subtitles carry the speaker's name and colour and highlight the Romanes, choices on
  1-4. Narration plays over the game without taking it.
- **Words**: known words replace their English on the HUD (prompts, the job panel, the board,
  toasts); a word floated over a thing (`label`) is met; the pause menu has a wordbook page with
  every word heard so far (`story book on` shows it in the game).
- **Voice and music**: a line whose take is listed in `voice/manifest.json` plays it (music ducks
  under it, and the subtitle stays up as long as the take); otherwise subtitles only. Music cues
  play the author's files from `assets/music/` (served as `music/`) when the manifest lists them.
  The score is for staged moments (`docs/STORY.md` section 7): a cue plays over cut scenes,
  conversations, narration and a `passenger` ride, and fades two seconds after play comes back
  (he has the controls and nothing is being said: a `go`, `job`, `chase`, `fight`, `ride`, `wait`,
  the walk up to someone a `talk` begins with, or the scene's end), whichever stage or line
  started it (`Director::score_clock`, `SCORE_TAIL`). So start a cue on a cut, a narration or a
  line (`say ... then music <cue>`), not on a stage he plays. `music <cue> hold` keeps it playing
  through play until a `music stop` or the next cue (01-out holds the release's track over the
  walk to the bus stop and the ride). From then on music is the car radio's.

Not yet: props in
hands (the mug, the cigarette and the reins are hand poses round nothing; only the call box's
receiver is in his hand, gesture `phone`), the
narrator's voice over the title screen, stealth, props for scenes beyond the few loose
things the game has (a newspaper),
cutting a conversation's camera between more than two people, lines that play while walking.
See `harness/tasks/story.md`.

## Harness

Commands (`story ...` in a scenario or `do`): `start <scene>` (jump to it), `reset` (forget the
story), `stop`, `flag <f> [0]`, `learn <word>`, `skip` (finish the stage, or play out a cut),
`seek <secs>` (the cut scene from its start to that time, held there), `play` (let it run on),
`next` (the next line), `choose <n>`, `goto` (to what the stage wants), `mount <vehicle>` (onto a
scene vehicle), `book on|off` (the wordbook in the game), `linedur <take> <secs>`; for the days
before the fair `days <mon|tue|wed|thu>` (the calendar on that morning, 01 to 04 done), `errand
<id>` and `sleep` (as F at their places does, where he stands), `want <errand|bed|board>` (where
`goto` goes with no scene on). Scenario `days` plays the week. Outside a scene
the game command `act` makes anybody perform for a close-up (`harness/README.md`; scenario
`faces`).

Snapshot fields: `story_scene story_stage story_stage_id story_n` (stages done in this scene)
`story_mode` (`none play job approach talk narrate choose cut`) `story_cut story_shot story_line
story_text story_flags story_known story_words story_done story_control story_errors story_me`
(whom the player is: `ladjo`, or whom the scene is played as), and for the days `story_day
story_daytext story_offer story_offers story_want story_want_x story_want_z story_bark`.

## Where the code is

- `story/` the story; `voice/` scripts, takes and the manifest.
- `core/src/story.rs` the module and its tests (parser, checker errors with lines, stable take
  ids, the same output every time, the director playing scenes through their stages, HUD words,
  saves); `story/data.rs` the files read; `story/check.rs` step (a); `story/gen.rs` steps (c) and
  (d); `story/places.rs` places by name; `story/mouth.rs` the takes' mouth tracks (loudness made in
  step (c), visemes by `harness/remote.sh lipsync`; read while a take plays); `story/director.rs` the runtime.
- Hooks, each marked `STORY HOOK`: `app.rs` (the director in the frame, the HUD
  words, the save, where the page is in the take), `story.rs` (`Scenes`: the commands, the snapshot, its page, what the director asks for), `sim.rs` (`Human::actor`, `Human::gesture`,
  `Human::perf`, `Player::perf`, `Cam::fov`), `jobs.rs`
  (`JobKind::Story`, `Job::label`, `Sim::job_story`), `render.rs` (`stay_pose`, `pose_face`), `js.rs` and
  `executor-wasm/main.js` (`hw.panel` with the `story` panel, `hw.voice`, `hw.voicePos`, `hw.music`, the overlay, the wordbook),
  `game/src/lib.rs` and `webgpu/src/lib.rs` (the field of view).
- `harness/story.mjs` the command; `harness/remote.sh story` steps (a), (c), (d) on the build
  machine.
