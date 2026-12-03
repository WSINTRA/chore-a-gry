# Plan: make the warehouse cut-scene look good (scene 09, "The exchange")

Nothing was built, run or changed. Everything below is from reading code and docs. One finding (which camera try the solver took) is inferred, not confirmed; it is marked.

## 1. What the scene is and should feel like

- **Scene:** `story/scenes/09-the-exchange.txt`, cut `exchange`, at **23:00** (`time 23.0`), inside Mallone's warehouse on Skel Beck staithe (`place docks`). Not scene 10, which has no cut with people in it.
- **Intent** (`docs/STORY.md` beat 9, and the table at line 343): "Wide, slow; she passes him; the thing she leaves him". Ladjo walks in unarmed, Mallone appears for the first time, Sophi is let go, the door shuts.
- **Which shot:** almost certainly the one at 51 s, `shot 6 medium on ladjo angle 90 lens 40 height 1.5` (harness shot `04-exchange-exchange-11-medium-ladjo`). The blond foreground man is lad-one at `grab1`, the man in black is lad-two at `grab2`, the tan jacket in the office doorway is Mallone, and the heads over the pallet are Garbo and Sophi.
- **Art direction:** a 1960s steel shed gone shabby, at night. The eye should land on Ladjo, alone in a pool of cold fluorescent light on the loading floor, with warm sodium light and the dark quay behind him through the open bay he walked in by. Palette: cold green-white tubes inside, orange sodium outside, dark racking aisles falling away to black; worn concrete, chipped blue-and-orange racking, hazard yellow. Signage stays the fictional "MALLONE HAULAGE" and generic notices only.

## 2. Diagnosis

**1. Empty and flat room: partly true.** The room is dressed, but only with flat-colour boxes, and the loading floor where the scene plays is the barest part.
- The floor is one flat-colour box: `map/src/town/docks.rs:222`. The yellow lines are two more: `:224-225`. `T_CONCRETE` exists and is not used.
- Columns, ties and rafters are flat `STEEL` boxes: `docks.rs:309-326`.
- The east partitions are blank `T_RENDER` both faces, and the doorways have no door leaf or frame detail: `docs.rs:410-442`. The store and office "partition slabs" in the screenshot are these.
- Every `cbox` goes to one shared palette material, roughness 0.88, no texture or normal map: `map/src/town.rs:616`, `webgpu/src/mats.rs:713-717`.
- Racking and pallet loads exist (`docks.rs:355-393`) but sit north of z 3.6; the camera in this shot looks east along the bare south strip.

**2. Placeholder props: confirmed.**
- The black box and red slab are the pallet truck, two boxes: `docks.rs:395-396`.
- The grey box on a pallet is `load()`, three boxes: `docks.rs:116-122`, placed from `PALLETS` in `map/src/docks.rs:63`.
- No pallet, drum, crate or truck model exists. `PropModel` (`map/src/meshgen.rs:662`) has only street and farm props.

**3. Even, sourceless light: confirmed, with four causes.**
- Fittings do exist (`docks.rs:327-337`, from `STRIPS` in `map/src/docks.rs:80`) but hang at 7.1 m, out of this shot.
- Each strip is a spot light with an 86-degree half-angle and 14 m range (`webgpu/src/lights.rs:163`, `:103`), so every point on the floor sits under four or more. The stealth model in `docks::light_at` (`map/src/docks.rs:340-349`) says a strip's light is gone 6.5 m to the side; the picture is far wider than the gameplay it should show. `harness/tasks/playthrough/light.md` P36 records "the warehouse floor's even lighting is unchanged".
- No shadows indoors at all: strips never get a shadow map (`lights.rs:171`), contact shadows are only for `Lamp | Head` (`lights.rs:180`, and the filter at `:83`), and the sun's cascades are off at night (`webgpu/src/sky.rs:401`). Ambient occlusion is on at `high` only (`webgpu/src/quality.rs:74`).
- No colour contrast: the sodium lamps outside are cut by 85% when the camera is indoors (`lights.rs:141`), so no orange comes through the open bay, though a lamp stands right outside bay B (`LAMPS`, `map/src/docks.rs:93`).
- No haze: there is no fog volume or volumetric code in `webgpu/src`; mist is outdoor atmosphere only (`air.rs`).
- The jacket sheen is those overlapping overhead lights on glossy cloth. The leather fix V50 (`sky.rs:213`) was never re-shot.

**4. Composition: confirmed, and it is a general camera gap.**
- `aim_shot` (`core/src/story/director/camera.rs:292-318`) picks the camera once, when the shot begins, and only tests a clear line to the subject's face (`clear_view`, `:59`).
- It does not know that the timeline moves the lads to `grab1` and `grab2` 0.1 s later (scene file lines `51.1 move lad-one…`), and it has no test for a bystander filling the foreground or overlapping the subject.
- Inferred: the solver rejected the written camera (to Ladjo's left) and went to the 90-degree fallback behind him, which is exactly where lad-one then walks. The implementer should confirm which try was taken.
- No over-the-shoulder rule exists for cut shots. The approved talk camera (`camera.rs:433-512`) is for conversations only.

**5. Faces: real, but mostly a separate matter.** Skin shading already exists (`webgpu/src/character.rs`, `character.wesl`, tunables at `sky.rs:188-201`). Here they read waxy because the light is flat, shadowless and cold. Lighting tasks below will help; the rest belongs to the open face task P75 in `light.md`.

**Other interiors:** there are none. `Scene::indoor` is fed only by `docks::indoor` (`core/src/render.rs:236`); pubs, shops and houses are fronts, and the superstore has a lobby only. So the general rule is worth building once, but it has one customer today.

**Stale evidence:** `harness/out/story-09-the-exchange/` is from 23 November, stops at shot 10 and shows daylight. It is not a usable "before".

## 3. Options and recommendations

**Set dressing**
- A. A data table `DRESS` in `map/src/docks.rs` (kind, x, z, turn), drawn by small builders in `town/docks.rs`, reusing what exists: `load`, `container` ribs, `chain_fence` (a caged store), `PropModel::Wheelie`, `Cone`, `Cabinet`, `Trolley`, boxed white goods from `Fridge`/`Washer`/`Cooker`, textures `T_OSB`, `T_HERAS`, `T_GARAGE_DOOR`, `T_CORRUG_RUST`. No bake.
- B. A Blender "warehouse kit" (pallet truck, pallet, drum, sack barrow) in `assets/props.py`. Best close up, but needs a bake, `tools/maps` and new `PropModel` lines.
- **Recommend A first, B only for the pallet truck and pallet**, since those two sit a metre from the lens. Dressing gets no colliders and must stay clear of guard paths, cover pallets and scene marks, which are gameplay.

**Surfaces**
- A. Put `T_CONCRETE` on the floor. Cheapest; mesh only.
- B. A new shed-floor tile (saw-cut joints, tyre arcs, oil, worn yellow paint) in `map/src/tex/`. Needs `tools/maps`.
- C. Forward decals (GP12 in `harness/tasks/gpu.md`). Not built yet, cost unknown on the Air.
- **Recommend A now, B next, not C.** Add door leaves, a notice board, conduit and a fire point to the partitions as geometry.

**Lighting and atmosphere**
- A. One interior rule in `webgpu/src/lights.rs`: narrow the `Strip` cone to match `light_at` (about 0.45 inner, 0.75 outer), give the nearest strip a shadow map at `high` and `medium`, and allow contact shadows from the nearest two strips at `high`. At night the sun's cascades are off, so the shadow map replaces a cost rather than adding one.
- B. Let sodium light in through openings: a `Spill`-style light at each open bay, sodium colour, as data in `docks.rs`.
- C. Haze: real volumetric fog (needs shadowed lights, unmeasured on the Air) or a few faint glow cones under the fittings plus existing bloom.
- **Recommend A and B. For C, the cheap cones, and only after A and B are judged.** Do not move or add to `STRIPS`: it is stealth data.

**Camera and blocking**
- A. Re-author the one shot line in scene 09, same time and length: camera from a new mark north-east of Ladjo, looking back at him against the open bay.
- B. A general rule in `camera.rs`: test the camera against where the shot's `move` lines will put people, and reject a camera where a non-subject fills more than a set share of the frame.
- **Recommend A first (two lines of data), then B** so it cannot recur. B may move cameras in other scenes, so it needs every scene's shot list compared.

## 4. Tasks, cheapest big wins first

Each is one commit. Build and shoot on the Studio with `harness/remote.sh`; before/after from scenario `story-09-the-exchange`, plus `warehouse` for the room.

1. **Fresh "before".** Run `story-09-the-exchange` and `warehouse` on the Studio, keep the shots, and note the frame time at the 51 s shot on the Air at `high` and `medium`. Done when: all 15 cut shots exist at night.
2. **Pools of light.** `webgpu/src/lights.rs` only: narrow the `Strip` cone. Shots: `04-…-01-wide`, `-11-medium-ladjo`, `warehouse/night-inside-wide`. Done when: the floor shows light and dark, and the racking's unlit aisles are dark. Frame time within 0.5 ms. Must not change: any street shot (`night`, `phone-box`).
3. **Shadows under people.** `lights.rs`: shadow map for the nearest strip at `high`/`medium`; `Strip` added to contact shadows at `high`. Done when: every figure in shots 01, 11 and 12 has a shadow at the feet. Air frame time within 1.5 ms at `high`, 1 ms at `medium`; `expect fps > 50` in `warehouse.hw` still passes.
4. **Sodium through the bays.** `map/src/town/docks.rs`: one inward light per open bay. Mesh unchanged; the cell's light list grows. Done when: shot 15 (`xwide`) shows an orange wedge on the floor at bay B. Must not change: `light_at` and the `stealth` scenario.
5. **Re-frame the 51 s shot.** `story/scenes/09-the-exchange.txt`: one new `mark`, one changed `shot` line. Regenerate the scenario with `node harness/story.mjs`. Done when: Ladjo's face is clear, no body fills more than about a fifth of the frame, the bay is behind him. Must not change: any time on the timeline, any line.
6. **Floor and partitions.** `town/docks.rs`: `T_CONCRETE` floor; door leaves, notice board, conduit, fire point. The docks tile's mesh golden moves ("the map moved"). Done when: no blank wall or floor larger than a few metres in shots 02 to 14.
7. **Dressing table.** `DRESS` in `map/src/docks.rs`, builders in `town/docks.rs`, and a test that nothing in it stands within 0.8 m of a guard path edge, an opening, a `PALLETS` entry or a scene mark. Rebuild the pallet truck and loads from more parts. Mesh golden moves again. Done when: no bare box is visible in any of the 15 shots.
8. **Shed-floor texture** (optional). New tile in `map/src/tex/`; re-run `tools/maps`; the texture bake test fails until then.
9. **Camera rule.** `camera.rs` plus the heads-in-picture test extended to 09. Done when: the test passes and a diff of every scene's shot stills shows only intended moves.
10. **Pallet truck and pallet models** (optional). `assets/props.py`, `meshgen.rs`, bake, `tools/maps`.
11. **Haze cones** (optional). After the author has judged 2 to 4.

## 5. Out of scope or separate

- **Faces and cloth sheen:** separate, under P75 and the characters backlog. Re-shoot after tasks 2 and 3 before deciding anything.
- **Indoor reflections (GP13) and street decals (GP12):** separate.
- **No story, dialogue, gameplay or character changes.** `STRIPS`, `PALLETS`, `RACKS`, `OPENINGS`, `NODES` and `light_at` stay as they are.
- **Relation to the phone-box plan (scene 08):** both edit `webgpu/src/lights.rs::apply`. The shared piece is the per-kind light settings, now two `match` blocks at `lights.rs:94-104` and `:157-168`, plus a rule for how bright a local light may be on a face a metre away. **Recommend the phone-box plan owns that refactor and the face rule**, since it is already in progress and the kiosk is the acute case. This plan then changes only the `Strip` row and reuses the face rule. I have not seen that plan, so this split needs confirming with whoever holds it.

## 6. Open questions for the author

1. Cold fluorescent inside against orange sodium outside, or warmer high-bay lamps over the loading floor?
2. How dark may the aisles go: readable shapes, or near black?
3. What does "Mallone Haulage" store: anonymous wrapped cartons, or recognisable ordinary goods such as boxed white goods?
4. Haze in the air: yes, a little, or none?
5. For the grab at 51 s: Ladjo's face to camera with the bay behind, or keep a view from among the lads?

### Critical Files for Implementation
- /Users/Apple/Development/3d_game/heatwave/map/src/town/docks.rs
- /Users/Apple/Development/3d_game/heatwave/map/src/docks.rs
- /Users/Apple/Development/3d_game/heatwave/webgpu/src/lights.rs
- /Users/Apple/Development/3d_game/heatwave/story/scenes/09-the-exchange.txt
- /Users/Apple/Development/3d_game/heatwave/core/src/story/director/camera.rs
