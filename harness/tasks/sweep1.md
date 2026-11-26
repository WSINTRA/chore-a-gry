# Sweep 1: a fresh look round Skelby (2026-11-26)

What was run, at `175c09a`, on the build machine in slot `patrol` (WebGPU):

- the full patrol: `node patrol.mjs --client webgpu --batch sweep1` (262 locations, 1243 shots
  with the night and rain subset, 41 minutes, no failures), then `--report sweep1`;
- the close-in scenarios: `landmarks districts shopfronts stadium sitepave supermarket-doors veg
  night townsfolk strays parked driving quarry map-aerial docks` (all ok);
- a story sample: `story-01-out story-04-the-old-man story-06-market-day story-09-the-exchange
  story-12-home days` (all ok);
- one check of my own (`verify1`: a level crossing close and from above, the landmarks station
  camera).

The tasks are V36 to V55 in [visual/](visual/README.md), the `sweep1-*.md` files.

## Counts

| Priority | Tasks |
| --- | --- |
| High | 4 (V36, V37, V38, V42) |
| Med | 10 (V39, V40, V41, V43, V44, V45, V46, V47, V48, V49) |
| Low | 6 (V50, V51, V52, V53, V54, V55) |

| Area | Tasks |
| --- | --- |
| Roads, rail and street furniture | 4 (V36, V37, V40, V53) |
| Buildings and places | 7 (V38, V39, V42, V43, V44, V45, V47) |
| Ground | 1 (V46) |
| Vehicles and HUD | 2 (V41, V48) |
| Characters and animals | 3 (V49, V50, V55) |
| Polish and harness | 3 (V51, V54, V52) |

## Do these first

1. V36: traffic signals show red, amber and green at once, at every signalled junction (S/M).
2. V37: level crossings are rails on a slab across the road, no barriers, lights or signs (M).
3. V38: all eight farms are one blank barn and a town terrace pair on a concrete square (M).
4. V42: "Cheggs family bakers" is one letter off a real chain: the author's call (S).
5. V43: TO LET boards bay after bay and "NE NE" on every tower base (S).
6. V39: the stadium car park is full of box cars (S).
7. V41: wrecks are black silhouettes (S).
8. V48: speedo in km/h in a 1998 British town (S).
9. V40: a lamp column in the railway cutting under the bypass (S).
10. V44: place boards and street plates in a dot-matrix font (M).

## Themes

- **Copy-paste you notice at once.** One farm layout eight times, one TO LET board and one tag
  repeated bay after bay, identical match kit. Each is a hash-picked variant away from fixed.
- **Stand-in geometry left in the near world.** Box cars at the stadium, the plain gasholder and
  cooling towers, blank barns, toy cairns, a black wreck: things built from palette boxes that sit
  next to the textured, modelled town and give themselves away.
- **Street furniture that does not work.** Signals with every lamp lit, crossings with no
  barriers or signs, a blank roundabout sign, a lamp foot under a bridge: furniture is placed but
  not finished where roads meet rails, decks and junctions.
- **Era and locale.** The km/h speedo and the pixel-font name boards read modern or foreign; the
  rest (cars, plates, phone boxes, signage) holds up for 1998.
- **The countryside from above.** Moor and crop textures tile; the pasture fix (V18) wants doing
  for them too.
- What looked good: the town centre parades, the pubs and beer garden, Kwik Valu's doors, the
  station, the estates' streets and verges, night lighting on the estates, the camp at dusk.

## Evidence

- On the build machine: `eggbox/cag-work/patrol/harness/out/patrol/sweep1/` (`report.html`,
  `findings.json`, `sheets/sheet-001..066.jpg`, every shot in `shots/`, the scenario frames used
  in `evidence/`); the scenario runs in `.../harness/out/webgpu/<scenario>/` (each with
  `contact.png`).
- Copied to the laptop: `report.html`, `findings.json` and the 41 shots it links, in the session
  scratchpad folder `sweep1/`.
