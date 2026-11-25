# The game at large

The player, the camera, the hour, vehicles and people, fire (`core/src/app/commands.rs`: `App::command`; `core/src/app.rs`: `App::snapshot_json`). Part of the harness's reference: `harness/README.md`.

## Commands

| Command | Meaning |
| --- | --- |
| `tp <x> <z> [heading]` | move the player (leaves any car, clears a ragdoll) |
| `face <heading>` | turn the player. Heading 0 faces +z (south), 1.571 faces +x (east, the sea) |
| `look <yaw> [pitch]` | aim the normal follow camera |
| `orbit <deg> <dist> <cam height> <target height>` | camera on a circle round the player: 0 = facing them, 90 = their left side, 180 = behind. `orbit off` to stop |
| `photo <x y z> <tx ty tz>` | fixed camera at a point looking at a point; each y is height above the ground there. `photo off` to stop |
| `aerial <height> [back] [bearing]` | high camera over the player looking down at them: `height` m above the ground, `back` m behind (default 0.6 x height), looking along compass `bearing` (0 north, 90 east, the sea). Cells load round the player, so `tp` first. `aerial off` |
| `place <name>` | stand on the pavement (or verge) of the road in front of a named place, facing it (any part of its name: `place hartwell`, `place market`); follow with `orbit 180 <dist> <height> <target height>` to frame it |
| `street <name>` | stand on the pavement half way along the longest stretch of a named road, looking along it (`street high street`, `street keld road`) |
| `placecam <deg> <dist> <cam height> <target height> <name>` | stand in front of a named place and fix the camera on it: `deg` round from straight out of its front (anticlockwise on the map), `dist` from its middle, the heights above the ground. `photo off` to stop |
| `speed <f>` | time scale: 0.2 = slow motion, 0 = frozen, 1 = normal |
| `seed <n>` | every random choice from here on (traffic, dispatch, people, crowds, fights, the gang, the animals, the effects) comes from seed `n`. Every run opens on the same seed (`app::SEED`), so this is only for trying other draws |
| `time <0-24>` | hour of the day (default 6.25, the low morning sun over the sea). On both clients it decides who is about at the places (`core/src/crowd.rs`: morning 5-11, day 11-17, evening 17-22, night); on the WebGPU client the sun, sky, mist, exposure, lit windows and street lamps follow it too, and on the WebGL client its one light (sun by day, moon after dark), the flat fill, the painted sky's tint and the lit windows. The sun is mid-August's on summer time (`core/src/sun.rs`): night (stars) from about 22.5 to 3.5, first light about 5, sunrise about 5.5, sunset about 20.5 |
| `cap on\|rain\|off` | the cloud cap on The Quarry's top (`core/src/weather.rs`): `on` gathers it over 20 s and rain follows in town 90 s later (the client's `gfx rain`), all clear by 260 s; `rain` skips to the rain; `off` clears both. Out of the harness it comes now and then of an afternoon. Scenario `quarry` |
| `gfx <name> <value>` | WebGPU client only: change a renderer setting while it runs. Names (`webgpu/src/sky.rs`, `Tune`): `ev` (exposure offset in stops), `mist` (per km at noon), `mist_h` (m), `bloom`, `glow`, `window_day`, `window_night`, `lamp_day`, `lamp_night`, `shadow_far`, `shadow_near` (m), `env`, `ambient`, `ssao` (0/1), `taa` (0/1), `cas` (sharpening after TAA, 0-1; 0.5), `grade` (colour grade, `webgpu/src/grade.rs`: 0 off, 1 neutral table, 2 the late-90s print) and `grade_k` (how much of it), `dpr` and `mpix` (render resolution, `webgpu/src/screen.rs`: at most this many device pixels to a CSS pixel and million pixels in all; 0 = the page's `?dpr=` / `?mpix=` or the default 1 / 2.1), `shadow_cull` (1 = flat ground, glowing things and far tree forms cast no sun shadow; 0 = all the core asks for), `probe_gate` (1 = the sky light probe is filtered again only when the sky changes; 0 = every frame), `agx` (1 = AgX tone mapping instead of ACES; off by default: it flattens the day), `morning_cool`, `morning_soft` (the early morning's cooler white balance and lower contrast); characters (`webgpu/src/character.wesl`, the player): `char` (0 = the standard material), skin `skin_refl`, `skin_coat`, `skin_coat_rough`, `skin_curv`, `skin_sss` (0 = no scattering under the skin), `skin_trans` (light through the ears), `skin_pen` (m), `skin_rough`, cloth `sheen_cotton`, `sheen_tweed`, `sheen_rough`, the herringbone on tweed `detail` (relief), `detail_col`, `detail_scale`, and `leather_rough`, `leather_coat`, `metal_rough`, `eye_coat`; materials: `maps` (0 = the Blender models as they were before their normal and roughness maps), `ao` (1 = also bind the maps' occlusion channel; needs maps made with `tools/maps --full`), `nflip` / `nflip_gen` (1 = flip the green of the models' / the generated normal maps, to check the convention), `paint_rough`, `paint_var`, `paint_coat`, `coat_rough`, `flake`, `skyline` (car paint, see `webgpu/src/paint.wesl`), `glass_rough`, `glass_tint`, `ground_refl`, and `r<texture id>` (roughness multiplier of one generated texture, `gfx r0 0.8` = tarmac); weather: `wet` (0 dry .. 1 just rained on: darker, glossier ground with puddles; default 0.3), `puddles`, `rain` (0-1: streaks in the air, rings on the puddles), `ssr` (0 = wet ground and paint mirror the sky only), `ssr_steps`, `ssr_thick`, `ssr_reach`; air: `mist` (haze per km), `mist_h`, `mist_dawn`, `fog` (morning fog on the low ground, per km), `fog_h`; after dark: `lights` (0 = lamps glow but light nothing), `light_n` (multiple of the light budget), `lamp_lm`, `spill_lm`, `head_lm`, `tail_lm`, `blue_lm`, `head_shadow`, `contact`, `contact_n` (how many of the nearest lamps and headlamps cast contact shadows; 2), `lamp_range`, `spill_range` (m), `moon`, `ambient_night`, `stars` (0 = no stars or moon's disc); day colour: `fill_grey` (the flat fill's colour, 0 sky blue .. 1 grey), `wb` and `wb_g` (white balance by day, warmer and greener: what keeps paving in shade grey), `shade_sat` (colour kept in the darker parts by day); vegetation: `wind` (0 still, 1 a breeze), `leaf_glow`, `grass` (0 = no tufts); fire and smoke (`webgpu/src/fire.rs`, `FireTune`): `flame` / `flame_night` (brightness of flames, embers, sparks by day / after dark, screen units: 3 / 1.4), `ember` (embers, multiple of `flame`), `smoke_lit` (sun and sky on smoke, 1 = physical), `smoke_glow` (fire light on the smoke above it), `smoke_alpha`, `soft` (metres over which smoke and flames fade into what they meet), `heat` (shimmer over flames, 0 = off; high quality only), `fire_lm` (a car fire's light, Bevy lumens), `fire_shadow` (1 = the nearest fire casts shadows). On both clients, the effects themselves (`core/src/fx.rs`, `Tune`): `fx_smoke` (puffs a fire gives off, multiple), `fx_smoke_life`, `fx_smoke_size`, `fx_flame` (flame size), `fx_embers`, `fx_wind` (m/s aloft: how far the column leans), `fx_lod` (metres: beyond, fewer larger puffs), `fx_max` (sprites at most), `fx_light` (fire light power) | |
| `lineup` | park one of every vehicle and a row of characters (the ten townspeople, two bobbies, an armed officer) beside the player |
| `show <door 0-1> [steer -1..1]` | hold the doors of every parked car that far open and its front wheels on that lock, for looking at them; `show off` |
| `burn` | burn out the nearest vehicle that nobody is in (a wreck, long burnt out: a last thread of smoke) |
| `ignite [x z]` | set alight the nearest vehicle that nobody is in (to the player, or to a point): it burns from the engine bay for 3.2 s, goes up, burns as a wreck for about a minute, smoulders, and is cleared away after about three (`core/src/fx.rs`) |
| `spawn hatch\|mini\|sedan\|sports\|jeep\|van\|police\|swat` | put a vehicle 5 m in front of the player |
| `mount` | sit the player on the nearest vehicle at once (no getting-in sequence) |
| `goto plate\|fingerpost\|stop\|townsign\|board` | stand 2.6 m in front of the nearest street name plate, fingerpost, 12 Circular bus stop flag, town sign or work board (within 2 km), facing it |
| `goto parked\|wreck` | stand at the driver's door of the nearest car still at the kerb as it was left (`parked`), or of the nearest burnt-out one (`wreck`), facing it (`core/src/sim/parking.rs`) |
| `ped [cop\|swat] [look]` | put a character 3 m in front of the player (several are stood side by side); `look` picks who: for pedestrians `look % 10` is the model (0 tracksuit, 1 shell suit, 2 black-and-white shirt, 3 red-and-white shirt and shorts, 4 old lad, 5 puffer jacket, 6 long coat, 7 workman, 8 hoodie, 9 denim) and the tens pick one of eight heights; for `cop` 0 is the hi-vis jacket and 1 the jumper |
| `heat <1-5> [secs]` | raise the police heat level; with `secs`, the police know where he is for that long before the heat can cool unseen (a reported crime: `smoke` uses it, so that whether they come does not hang on chance) |
| `knock <vx> <vz> <vy>` | knock the player over (ragdoll) |
| `hp <n>` | set the player's health |
| `cash <n>` | set the player's cash |
| `weapon <0-3>` | give the player a gun (0 pistol, 1 SMG, 2 shotgun, 3 launcher: `sim::WEAPONS`) and draw it |
| `cartp <x> <z> [heading]` | move the vehicle the player is in (and stop it) |
| `cartp lane <x> <z> <heading>` | the same, onto the middle of the nearest lane going the heading's way |
| `carhp <n>` | set the health of the vehicle the player is in |

## Snapshot fields

`t clock fps x y z heading speed phase hp armor cash weapon dead ragdoll in_car car_kmh car_hp heat cars
humans humans_in_walls cops props cells district prompt cam[3] cam_yaw cam_pitch time_scale hour nodes fx_stand_ins place street` (`t` =
the simulation's time, slowed by `speed`; `clock` = the game clock the timed steps count; `fps`
= frames per real second; `nodes` =
scene nodes being drawn; `fx_stand_ins` = the plain nodes showing in place of effects sprites on a
client that cannot draw sprites (WebGL: flames, embers, debris, drops as small diamonds; smoke has
none, `core/src/fx.rs`), always 0 on WebGPU; `district` is the plan's named area inside the heartland; `place` the
landmark the player is at, `""` if none; `street` the named road, lane or path he is on or beside (`world::street_at`); `humans` counts the people at places as well as passers-by; `humans_in_walls` how many of them, living and on their feet, stand inside a wall, a shed or a house (`world::inside_solid`): it should always be 0, scenario `backyards`) - refreshed four times a second (`App::snapshot`, `core/src/app.rs`). Add fields there when a task needs to assert on something new.

Cars at the kerb (`core/src/sim/parking.rs`): `parked` (how many cars stand at the kerbs as they were left: they are made within 150 m of the player and taken away past 185 m, so this is what is about him, not the town's), `parked_wrecks` (how many of those are burnt-out shells), `car_parked` (the vehicle he is in came off a kerb), `parked_seen` (how many of those cars may be in the picture: `Sim::in_sight`), `cars_gone_in_sight` (how many parked cars and traffic have been taken away while in view since the start: an untouched kerb car is taken away only once the camera is off it, so this should stay 0). Scenario `parked`.

Bridges: `car_upper` (the vehicle the player is in is on a bridge's deck, not the road under it).

The vehicle the player is in (0 when he is on foot): `car_y` (the height it stands at, `world::road_y`), `car_tilt` (degrees its body leans from upright, from the surface's normal, `world::road_normal`: a slope, never a step such as the harbour's edge) and `car_wet` (metres of water over what it stands on: 0 on land; over 1 it is in the harbour or the sea). Scenario `quay-edge`.

Getting into a vehicle takes about a second now (up to two when the player has to go round to the
driver's door), and `in_car` only turns true once he is in the seat; `until in_car == true 4` still
holds. Under `speed 0.2` allow five times as long.
