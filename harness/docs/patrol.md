# Patrol: sweeping the map for visual bugs

`harness/patrol.mjs` stands at a few hundred places round the map, shoots each from the same
fixed cameras, and lays the shots out on contact sheets with a manifest, so that rendering bugs
(seams and z-fighting on the roads, stepped or floating kerbs, see-through vehicles, floating or
buried geometry, pop-in) can be looked for in one sitting and found again in the next. It uses
only the harness's game commands (`tp`, `place`, `goto plate`, `photo`, `time`, `gfx`, `seed`)
and drives the page the way `hw.mjs` does, under `?auto=test` (fixed steps, one seed): the same
command line shoots the same frames.

    cd harness
    node patrol.mjs --list                                   # the locations, without running
    node patrol.mjs --client webgpu --batch gpu-1            # the full sweep -> out/patrol/gpu-1/
    node patrol.mjs --client webgl --limit 30 --batch gl-1   # 30 locations spread over the list
    node patrol.mjs --only viaduct --batch viaduct           # only what matches (see below)
    node patrol.mjs --report gpu-1                           # findings.json -> report.html
    node patrol.mjs --repro gpu-1 place-skelby-bus-station front > scenarios/patrol-bus-station.hw
    node patrol.mjs --sheets gpu-1 [--per-sheet 4]           # redo the contact sheets
    PATROL_OUT=/elsewhere/out/patrol node patrol.mjs --report gpu-1   # batches kept in another folder

To re-shoot one spot: `--repro <batch> <location id or slug> [view]` prints its steps as a
scenario; save it under `scenarios/` and run it with `hw.mjs` (the `patrol-*.hw` scenarios next to
`tasks/visual/` were made this way). `--only <slug>` re-runs one location with all its views.

On the build machine (build first; the full WebGPU sweep, 252 locations and ~1200 shots, takes
about 35 minutes and ~160 MB; 30 locations on WebGL about 4 minutes):

    CAG_SLOT=patrol harness/remote.sh build --client all --no-test
    CAG_SLOT=patrol harness/remote.sh sh 'cd harness && node patrol.mjs --client webgpu --batch gpu-1'
    rsync -az -e "ssh -p 2323 -o BatchMode=yes" ws@192.168.1.120:eggbox/cag-work/patrol/harness/out/patrol/ harness/out/patrol/

## Options

| Option | Meaning |
| --- | --- |
| `--client webgpu\|webgl` | which build (default webgpu; `HW_CLIENT` works too). Night and rain shots are taken on WebGPU only (the WebGL client has one light and no weather) |
| `--batch <name>` | the output folder under `out/patrol/` (default `<client>-<date>`); it is cleared first |
| `--only <text>` | only locations whose slug, name, kind or district contains the text: `--only bus-station`, `--only "kiln garth"`, `--only roundabout`, `--only viaduct` |
| `--limit N` | N locations spread evenly over the (filtered) list |
| `--size 1280x720`, `--jpeg 80` | shot size and JPEG quality (a sweep of ~1200 shots is ~150 MB) |
| `--per-sheet 4` | locations per contact sheet |
| `--no-weather` | no night or rain shots |
| `--reload-every 40` | open a fresh page after this many locations (a failed location also gets one) |
| `--headed` | show the browser |

A run with `--only` or `--limit` visits a different list in a different order, so its frames
differ from the full sweep's (traffic and people are wherever they have got to); every location
starts with its own `seed`, from its slug, to keep the difference small. To re-shoot exactly one
spot, use `--repro` (below) and run that with `hw.mjs`.

## Locations

Read from `core/map/network.txt` (and `height.txt` for slopes), in a tour that goes to the
nearest next one so that little streams in between:

| Kind | Where |
| --- | --- |
| `place` | every named place, by `place <name>`; the views are taken from where it stands you (the road behind you, the place in front) |
| `junction`, `roundabout` | wherever two roads of the network cross or one ends on another; the stand is 22 m short of it (plus the roundabout's radius), walked back along the more important road (forward where that road starts at the junction), looking in |
| `bridge` | the `bridge` points and the dual and A roads over the railway: one location on the deck (cameras 7 m up) and one under it, along the lower road or the line |
| `crossing`, `beck` | level crossings, and roads over the becks |
| `viaduct` | the viaduct's deck every ~70 m end to end |
| `steep` | the steepest stretch of the ten steepest roads (by the plan's heights) |
| `road`, `lane` | a point every 260 m along every road in the town, every 900 m in the country (out to 4 km) |
| `edge` | the middle of each long side of each district outline, moved onto the road drawn along it |
| `streets` | a generated street in each district: `tp` to its middle, then `goto plate` (the nearest name plate stands you at a corner) |

## Views

`P` is the stand on the road, `D` along the road, `C` what the aerial looks at. The player is
put 10 m to one side, out of the road views.

| View | Camera |
| --- | --- |
| `eye-a`, `eye-b` | 1.6 m up in the left-hand lane, looking 40 m along the road, each way |
| `low` | 0.35 m up, level, looking 20 m ahead along the near kerb: artefacts show at grazing angles |
| `aerial` | 3/4 view from 38 m back and 22 m aside, 30 m up, with the HUD |
| `front` | places only: from the road at 1.7 m, straight at the place |
| `night` | every fourth location (WebGPU): `eye-a` at 22:30 |
| `rain` | every fourth location, offset by two (WebGPU): `eye-b` with `gfx rain 1`, `gfx wet 1` |

The day is 11:00.

## Output (`out/patrol/<batch>/`)

- `shots/<id>-<location>-<view>.jpg`
- `sheets/sheet-NNN.jpg`: four locations a sheet, a band each with its views; look at these first
- `manifest.json`: per location its steps, stand and cameras, errors; per shot the location,
  kind, district, view, camera (`photo` line), hour, rain, client, path, and the snapshot's
  place, street, district and fps
- `batch.hw`: every step of the run as one scenario (`node hw.mjs run out/patrol/<batch>/batch.hw`)
- `findings.json` (written by whoever inspects the sheets) and `report.html` (`--report`)

## Known limits

- The cameras are fixed, so now and then one lands inside a parked or passing vehicle, a hedge or
  a building (the seats of a car fill the frame): not a bug in the game. Look at the other views.
- The stand for `edge` locations is the nearest road point within 35 m, or else the outline
  itself, which can be in a field or a hedge.
- The game's police may stop and search the player during a sweep (a HUD banner in the aerial
  view); it does not move the cameras.
- `front` looks straight out of the stand `place` gives; for a few places (pubs set back behind car
  parks, the post office) that is not square onto the building.
- WebGL shots have no night or rain (that client has one morning and no weather).

## Findings

`findings.json` is `{ "batch", "client", "findings": [...] }`; each finding:

```json
{ "id": "V3", "title": "Kerb floats over the verge", "category": "kerb-pavement", "severity": "med",
  "location": "edge-carr-lane-estate-15-2", "view": "low", "shot": "shots/091-...-low.jpg",
  "where": [ { "location": "...", "view": "...", "shot": "..." } ],
  "description": "one line", "code": "core/src/town/graph.rs kerbs()", "task": "harness/tasks/visual/patrol-gpu1.md V3",
  "scenario": "patrol-kerb-float" }
```

Categories: `road-surface kerb-pavement z-fight floating buried see-through missing-geometry
lod-pop texture lighting hud other`; severity `high med low`. `where` lists every shot of the
same bug (repeats are grouped). The tasks they become are in `harness/tasks/visual/`, each high
or medium one with a `harness/scenarios/patrol-<slug>.hw` made by `--repro`.

`--repro <batch> <location> [view]` prints the steps that shot that location (all its views, or
only the one named) as a scenario: the setting up (`time`, `seed`, `tp` or `place`, the waits)
and the `photo` and `shot` lines.

## Commands

None of its own: a patrol is made of the commands in [game.md](game.md) (`place`, `goto plate`,
`tp`, `photo`, `time`, `gfx`, `seed`).

## Snapshot fields

None of its own. It reads `x z heading place street district fps` after each stand and shot.
