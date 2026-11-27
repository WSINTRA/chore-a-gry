# The story in the game

Part of the story pipeline's guide, `docs/STORY_PIPELINE.md` (the scene files' syntax is there).

`core/src/story/director.rs` plays the scenes. What it does:

- **Story state** (saved with the game's progress): scenes done, flags, words (heard, met,
  known), standing with people, items, the scene under way. A reload starts that scene again
  from its beginning (scenes are the checkpoints).
- **Scenes in order**: a fresh game opens on the first scene (not under the harness, and not with
  `?story=0`); each scene starts as soon as its `needs` are met. `?story=<scene>` in the page's
  address jumps to one.
- **Actions**: a stage that ends at a place can have him do something there (`act`: examine,
  peer, kindle, lift, set down), the controls the scene's while he does, Space to skip
  ([actions.md](actions.md)); the fires he lights are kept going from then on.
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
