# Visual, sweep 1: Roads, rail and street furniture

Sweep 1 (2026-11-26): how the tasks were found, and the size and priority each carries, are
in [README.md](README.md); the summary is `harness/tasks/sweep1.md`.

- [x] **V36 Traffic signals show red, amber and green all at once.** Done: `core/src/signals.rs`
  runs each signalled junction's UK cycle (red, red and amber, green, amber; 17 s green, 3 s
  amber, 2 s red all round with the next group's red and amber; the pair of arms that run on
  through each other one group, the rest the other), offset by where the junction is, on the
  simulation's clock. The tile's heads keep only the model's dark lenses; `render/signals.rs`
  puts a lit face in front of the lens that is on, near the camera. The traffic keeps to it
  (`Sim::stop_line`: it slows to the new solid stop line on red, and on amber when it can
  stop, and stands there without ever "pushing on"; at signals it no longer gives way by rank,
  nor to cars held at a red). Tests `signals_run_the_uk_cycle_and_the_crossing_roads_take_turns`,
  `the_traffic_stops_at_red_and_goes_on_green` (0 of 13 went over the line on red, 15 stood at
  it); snapshot `signal`; scenario `signals` (day and night: one lamp per head).
  Was: Every signal head has its Every signal head has its
  three lenses glowing together, by day and at night: there is no phase. Every signalled junction
  in the town centre (High Street x Carr Lane x Church Street, -640, -556; Moor Road x High Street,
  -880, -560; High Street x Staithe Bank, -320, -552). Repro: `--repro sweep1
  signals-high-street-x-carr-lane-x-church-street night` (`sweep1/shots/065-...-night.jpg`, also
  `065-...-eye-a`, `083-...-eye-a`). Likely `core/src/town/furniture.rs` `signal_head` (three
  static `glow` lenses baked into the tile); the phase would come from the junction's control in
  the sim and be posed in `render.rs` (or the lenses become nodes the client lights). Fixed when:
  one aspect lit per head, the crossing roads' heads opposite, and the night shot shows one colour
  per head. Size M. Priority **High**.
- [x] **V37 Level crossings have no barriers, signs or lights; the track lies on a slab over the
  road.** Done: `signals::crossings` finds every road below an A-road that crosses a `rail` line
  (Beck Lane, Howe Lane, Mine Road); `town/graph/lxing.rs` builds automatic half barriers there:
  dark rubber panels flush with the carriageway and the pavements or verges, the rails' heads
  and flangeways in them; the ballast stops at the road and the track sinks to road level over
  the last 9 m (`graph::rails`); on each approach a solid stop line, the lines along the road
  stopping short of it and starting again beyond; the barrier machine and its red-and-white
  boom on the left; a light unit each side (two red lamps on a black backboard with a white
  edge, an amber under them, "STOP WHEN LIGHTS SHOW"); and the red triangle with the gate over
  a "LEVEL CROSSING" plate 45 to 60 m back. There are no trains, so a crossing closes for the
  harness command `crossing [seconds]` (the hook a train would call, `Closings::close`): amber,
  the reds flashing in turn, the booms down, held, up, lights out (`render/signals.rs`); the
  traffic stops at the lines. Tests `the_level_crossings_are_where_the_lanes_cross_the_lines`,
  `every_level_crossing_has_its_barriers_lights_and_signs`,
  `a_closing_runs_amber_reds_booms_down_and_up`; snapshot `crossing`, `crossing_boom`,
  `crossings_closed_cars`; scenario `signals`, `landmarks` (`beck-lane-level-crossing`). No
  "KEEP CROSSING CLEAR" or yellow box: no junction is near enough to any of the three to queue
  back over it. Was: Where a road crosses the Beckfoot Branch or the Skelby and Moors Line the track runs
  across the carriageway on its raised ballast bed, sleepers standing proud of the tarmac, and the
  lane lines and hatching run straight through; no half barriers or gates, no flashing lights, no
  warning signs on the approaches, no crossing panels (Beck Lane, -900, -1200; Howe Lane, -1064,
  -1630; Mine Road, -1253, 914). Repro, closer than the patrol's:
  `node hw.mjs do "hud off; time 11; seed 4390; tp -884.5 -1176.9 -2.92; wait 3; photo -897 1.6
  -1190 -900 0.5 -1200; wait 0.8; shot close; photo -905 6 -1192 -900 0 -1200; wait 0.6; shot above"`
  (`sweep1/evidence/verify1-01-crossing-close.jpg`, `-02-crossing-above.jpg`; patrol `037`, `041`,
  `158` aerial). Likely `core/src/town/graph.rs` `rails` (flush panels where the line is in a
  carriageway, the ballast stopped at the kerb lines) and `town/furniture.rs` (barriers, lights,
  warning signs; the road markings stopped short). Fixed when: the road is level across the
  rails with panels between them, barriers and lights each side and signs on the approaches, at
  all three. Size M. Priority **High**.
- [x] **V40 A lamp column stands in the railway cutting under the bypass.** Done: lamps, signs,
  name plates, fingerposts, shop boards (`signs::off_carriageway`) and telephone poles
  (`furniture::pole_spots`) keep 4 m off the railway's middle and out of the way kept clear
  under any bridge (`signals::off_railway`); the bypass lamp in the cutting is gone. Test
  `nothing_beside_the_roads_stands_on_the_railway_or_under_a_bridge`; scenario `signals`
  (`rail-under-bypass`). (The hedge that runs on through the cutting under the deck in the same
  shot is a field boundary, not street furniture: left for its own task.) Was: Under the Skelby
  Bypass bridge over the Skelby and Moors Line (-1310, 251) a bypass lamp column rises from the
  ballast beside the rails into the soffit. Repro: `--repro sweep1 railbridge-under-skelby-bypass
  eye-a` (`sweep1/shots/143-...-eye-a.jpg`, `-low.jpg`). Likely `core/src/town/graph.rs`
  `lamp_spots` / `lamp_to` (a dual's lamp stood on the ground where the road is on a deck; skip
  spots on a deck span or stand them on the deck). Fixed when: no lamp, post or sign foot under any
  deck (a test over the bridges), and the shot shows a clear cutting. Size S. Priority Med.
- [ ] **V53 The roundabout advance sign is blank.** On the Skelby Bypass approaching the Coast Road
  x South Road roundabout (30, 640) the green map-type sign shows the junction symbol but no
  destinations. Repro: `--repro sweep1 roundabout-coast-road-x-south-road-x-skelby-bypass eye-b`
  (`sweep1/shots/176-...-eye-b.jpg`). Likely `core/src/town/furniture.rs` `road_sign("primary")`
  and the Signs atlas (paint the arms' destinations, as the fingerposts have them). Fixed when:
  each arm names where it goes. Size S. Priority Low.
  Left open (sweep 1 moor pass): the sign is one Blender-built part (`assets/furniture.py`
  `sign_primary`) shared by every advance sign; naming each arm means painting per-junction text
  into an atlas cell and mapping it onto the face, as the fingerposts do: size M.
