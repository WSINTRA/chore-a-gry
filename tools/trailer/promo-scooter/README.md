# The scooter promo

About 45 seconds for social media: the mobility scooters and the Pavement Proficiency, cut as a
big film's trailer over an old lad on a mobility scooter. A wide cut (1920x1080, the picture in a
2.39:1 band) and an upright one (1080x1920, the picture in a 3:2 band, titles in the black). It
uses the launch trailer's machinery (`../README.md`) with its own shot list and edit; the
trailer's `shots.txt` and `edit.txt` are not touched. Everything in it is made here from the
current build: the game's own pictures and sounds, the author's music.

    tools/trailer/promo-scooter/make.sh     # build, film, sounds and cards, cut both
                                            # -> ../trailer/promo-scooter-1920x1080.mp4, -1080x1920.mp4

Steps one at a time: `make.sh build`, `make.sh capture [shot ...]`, `make.sh extras`,
`make.sh assemble`. It runs in slot `promo` (never `play`). The videos are not committed.

The edit lays the song's vocal and instrumental stems (`stems/vocals.wav`, `stems/no_vocals.wav`,
split from the .opus with Demucs htdemucs) under and over the picture so every sung phrase is
whole. They are not in the repository: put them in `harness/out/promo-scooter/stems/` on the
build machine (`assemble.mjs` takes a music file from `assets/music`, else from the set's output).

| File | What it is |
| --- | --- |
| `shots.txt` | the shots, staged with the scooter, Proficiency and race-route commands, with `mark`s where the action is |
| `edit.txt` | the cut: pictures by mark, the band, the grade and grain, the titles, the music and the game's sounds, and how the music was cut |
| `cards.mjs` | the titles: small white capitals, widely spaced, on black or in the black under the band; one orange rule on the end card |

What the shared tools gained for it: `capture.mjs --set <dir> --size WxH`, `ui css`, `mark`;
`extras.mjs --set --size` (a set's own `cards.mjs`) and the scooter's sounds (`whine`,
`whineflat`, `beep`, `clank`, `click`, `discover`, `coin`, `town`); `assemble.mjs --set --size
--clips`, in points by mark, `band`/`vband`, `grade`, `peak`, `crf`, `bx`/`by` and `v`-prefixed
framing for the upright cut, music from the set's own output (stems), and a film with no voices. Run with no flags they do what they did
for the launch trailer.
