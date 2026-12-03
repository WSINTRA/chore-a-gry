# Playthrough: Continuous run with the days played (batch `ptE`, 2026-11-26)

How these were found, where the runs' videos and frames are and how to re-run a scene: see
[README.md](README.md).

`node playthrough.mjs --continuous --batch ptE` on main `175c09a` (the author's voice in), WebGPU,
on the build machine: 01 to 12-the-papers in one run (2 h 14 min of play), with the week before
the fair played a block at a time (`days-1`: Monday's night, Tuesday's chores, the hay job, the
evening with Abraham, Tuesday's night, Wednesday's evening into 05; `days-2`: Wednesday's night,
Thursday's evening, the last night into 06). Every block of the days reached its goal on its first
try: no day skipped, no errand left, no game fault found in the days. `ptE/06-market-day` is 06
played again alone after the tool learned to go on with a job (the stall's fourth sale). Report,
videos and sheets on the build machine (`eggbox/cag-work/pt/harness/out/playthrough/ptE/`).

- [x] **P60 A new subtitle's first frame lies over the minimap and the district.** `ptE/continuous`
  92:34 (08's `call`, narration over play) and `ptE/06-market-day` 0:32 (Sophi's line on the
  drive in): the `overlap` check finds the subtitle box at x 190-1090 over `#map` and `#district`
  for 0.25 s, then it is narrowed (`06-market-day/frames/t00032.jpg`). P38's `layoutHud` places a
  subtitle the frame after it appears, not the frame it does. Low. Likely `executor-wasm/main.js`
  (`layoutHud` / `drawStory`: lay out before the box is shown). Fixed when: no `overlap` finding in
  a re-run of 06-market-day and 08.
  **Done.** drawStory lays the HUD out as soon as a subtitle, the choices or the letterbox change
  (main.js), so a line coming out of a letterbox is narrowed before its first frame.
- [x] **P61 Somebody stands inside a wall on the Market Place for eight minutes (08), and on the
  Green (07).** `ptE/continuous` 85:41-93:38, 08's `saturday` stage about Skelby Market Place
  ((-595, -581)): `humans_in_walls` 1 the whole time; 67:57-69:08, 07's `decide` on The Green
  ((-64, -48)), 71 s. The frames do not show who (`frames/t05141.jpg` is the fade; the count has no
  position). Med. Likely a market trader or a scene's cast put on a spot inside a stall or a
  wall (`core/src/sim/crowd.rs` `place_spots`, `world::inside_solid`; the cast's marks in
  `story/scenes/08-the-ordeal.txt`, `07-the-approach.txt`). Fixed when: `humans_in_walls` stays 0
  through 07 and 08 (and a snapshot field saying where the one inside is would make it findable).
  **Done.** `in_wall` names who and where. Brenda (08) was in her stall's table and Abraham (07)
  in the wagon's collider: marks moved. Story people walking to a far mark go round solids. Tests
  nobody_stands_in_a_wall_on_the_market_or_the_green, no_scene_starts_its_people_in_a_wall.
