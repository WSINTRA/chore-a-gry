# The launch trailer

About 75 seconds of the game itself, cut to the author's music, for choreagry.com. Everything in
it is made here from the current build: no footage, music, voices or sounds from anywhere else.

    tools/trailer/make.sh            # on the build machine: build, film, sounds and cards, cut
                                     # -> ../trailer/chore-a-gry-trailer-720p.mp4 (outside the repo)

Steps one at a time: `make.sh build`, `make.sh capture [shot ...]`, `make.sh extras`,
`make.sh assemble`. The video is not committed.

| File | What it is |
| --- | --- |
| `shots.txt` | the shot list: each shot staged with harness steps (place, hour, camera, vehicle, story jump) and filmed from `roll` |
| `edit.txt` | the edit decision list: the pictures in order with their in points and lengths, the cards, the captions, the music, the voice lines and the game's sounds, each at its time |
| `capture.mjs` | films the shots on the game clock -> `harness/out/trailer/clips/<shot>.mp4` and a sheet of frames to pick in points from |
| `extras.mjs` | renders the game's own sound effects from `executor-wasm/main.js` (its `Sfx` class in an offline audio context) and the cards (Open Sans from the build machine's `/Library/Fonts`) |
| `assemble.mjs` | cuts it with ffmpeg: H.264 high, CRF 14, 1280x720, 30 fps, AAC 192k, -14 LUFS, true peak under -1 dBTP |

Other films use the same tools with a folder of their own (`--set <folder>`): the scooter promo,
`promo-scooter/` (its README says what the tools gained for it).

## The shape

A hook before any title (a slow-motion cob and trap, a policeman's question, "Home."); the world
in three cards (one town, one man, one horse); the trouble (Abraham's first lesson, Mallone's
offer and the answer); the escalation into a break in the music, a breath (Sophi: "don't thump
anybody"), then the climax, its cuts getting shorter to the beat, "One horsepower."; a hard cut
to silence, the title, a button (a lift on somebody's trap), and the end card held for four and
a half seconds. The joke is the blockbuster grammar over a horse and trap in a small North East
town.

## Choices

- Music: *The Boot That Kicks In Your Face* (The Darkest Night), the track the story gives
  Mallone's motors: its quiet intro under the hook, the body from its first hit (6.93 s), a jump
  on the beat (69.5 bpm) into the last bars of its quiet middle for the breath, back in on its
  return (79.49 s) for the climax, and its last chord (195.2 s) under the end card.
- Voices: the cast's recorded takes only (`voice/takes/`), whole takes, never trimmed: the
  constable and Ladjo from 01, Abraham from 04, Mallone, Ladjo and Garbo from 09, Sophi and
  Ladjo from 06, the man on the trap from the ride-along (`ride-along.g1-trapman`, to match the
  driver the game draws on seed 3). Nothing from 11 or 12. The captions are the lines as the
  voice scripts have them.
- Sounds: the game's own synthesised ones (hooves, the engine, the siren, a punch, the boom).
  The game has no horn, so there is none.
- Representation (docs/STORY.md): no card or cut makes Ladjo or his people thieves; the
  building site is scenery; no slurs; the gloss of the title is left out.
