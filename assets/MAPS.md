# Material maps for the Blender-built models

Every model exported by `assets/hwm.py` (`Kit.finish()`) now ships three textures in one UV layout,
next to the unchanged mesh file:

| file | what | colour space | channels |
|---|---|---|---|
| `<name>.png` | base colour, ambient occlusion multiplied in (as before) | **sRGB** | RGB, 8 bit, opaque |
| `<name>_n.png` | tangent-space normal map | **linear data** | RGB = x, y, z as `n * 0.5 + 0.5`; unit length; z > 0 |
| `<name>_r.png` | occlusion / roughness / metallic | **linear data** | R = ambient occlusion, G = roughness, B = metallic (the glTF packing) |
| `<name>.hwm`, `<name>.json` | mesh and pivots: format, parts, pivots and UVs **unchanged** ("HWM2") | | |

Coat variants (`horse_bay.png`, `horse_skewbald.png`, `horse_grey.png`) are colour only: they share
`horse_n.png` and `horse_r.png`, because only the colour differs. `trees.py` writes `trees_n.png`
and `trees_r.png` in the layout of `trees.png` (see "Trees"). `prop_beacon` has no maps (one flat
colour, meant to be drawn unlit). The cars are baked by `carkit.CarKit.finish()` (another script,
same file names and conventions: `car_<kind>_n.png`, `car_<kind>_r.png`).

Load `_n` and `_r` as **linear** (non-sRGB) textures, with mip-maps, repeat or clamp either way
(UVs stay inside 0..1), and the same sampler as the colour.

## Sizes

The normal map is the size the colour was baked at; the packed map is the same up to 1024.

| models | colour | `_n` | `_r` |
|---|---|---|---|
| `player`, `vardo`, `horse` | 2048 | 2048 | 1024 |
| `cart` | 1024 | 1024 | 1024 |
| `hound` | 512 | 512 | 512 |
| `hare` | 256 | 256 | 256 |
| `person_*` | 512 | 512 | 512 (all baked at 1024 and box-filtered down) |
| `prop_*` | 256 or 512 as before | same | same |
| `trees` | 2048 x 1024 | 2048 x 1024 | 2048 x 1024 |

`finish(normal_tex=..., orm_tex=...)` overrides them; `finish(maps=False)` writes colour only.

On disk the maps add about 29.5 MB to `game/assets/` (cars not counted): player 5.4, wagon 3.4,
trees 3.3, horse 3.1, trap 2.1, the thirteen people 7.2, the fifteen props 4.3, hound and hare 0.7.
The biggest single saving, if the download matters more than close-ups, is `normal_tex=1024` on the
player, wagon and horse (about 6 MB). All PNGs are now written by `hwm.write_png`, which made the
colour textures about 8% smaller than before.

## The normal map: convention, and what the game must do

- Tangent space, **OpenGL convention: +Y (green) is up the image**, +X (red) is to the right of the
  image, +Z (blue) out of the surface. This is what Blender bakes and what glTF specifies.
- "Up the image" matters because the game's v runs **down** the image (`.hwm` stores
  `v = 1 - v_blender`, row 0 of the PNG is v = 0). So, per triangle, from positions and the UVs as
  stored in the `.hwm`:

      T = dP/du                      (tangent, towards increasing u: right in the image)
      B = -dP/dv                     (bitangent, towards DEcreasing game v: up in the image)
      n_world = normalize(T * x + B * y + N * z)      with x, y, z = texel * 2 - 1

  In the usual `tangent.xyzw` form, `B = cross(N, T) * w`, that is **`w = -1` where
  `cross(N, T) . (dP/dv) > 0`, else `+1`**: the opposite sign to the one `Geo::quad_n` in
  `core/src/meshgen.rs` computes for the game's own quads (those follow v downwards).
- With Bevy: `Mesh::generate_tangents()` (mikktspace) on the `.hwm` positions, normals and UVs gives
  exactly this frame (Bevy negates mikktspace's sign for the same reason), and `StandardMaterial`
  needs **no** `flip_normal_map_y`. If instead the tangents are computed with `quad_n`'s sign, set
  `flip_normal_map_y = true` (or negate `w`) for these textures. Do one or the other, not both.
- `parse_hwm` currently gives every vertex the placeholder tangent `(1, 0, 0, 1)`: real tangents are
  needed before the maps are switched on. Per-triangle tangents are fine; averaging them over a
  vertex's triangles (weighted by area or angle), then making them perpendicular to the vertex
  normal, is smoother and is what mikktspace does. Vertices are already split along UV seams and
  hard edges, so no tangent has to serve two islands.
- Checked numerically (not just by eye): a test bake with a height that rises with game +y was
  decoded with the frame above from the exported `.hwm`, and the decoded normals lean towards -y on
  97% of the surface, as they must; with green flipped it is 52% (chance). The game space
  conversion (x, y, z) -> (x, z, -y) is a rotation, so it does not flip the handedness. A part that
  the game draws mirrored (negative scale) would flip it: none of these models needs that.
- The mesh normals in the `.hwm` are the ones the map was baked against (hard edges are split);
  use them as they are. Do not recompute smooth normals in the game, or the rounded edges baked
  into the map will be wrong.

## The packed map

- **G: roughness** (perceptual, as glTF / Bevy's `perceptual_roughness`). Baked from each material's
  roughness plus variation: worn and faded patches rougher, rubbed edges of metal brighter, rust
  dull, grain, weave and hair breaking up the highlight.
- **B: metallic**. 1 on brass, gilt, steel, chrome and silver; about 0.85 falling to 0.3 in the
  rust on blacked iron; 0 elsewhere. Metals keep their own colour in `<name>.png` (the colour is now
  baked as the base colour, not the diffuse pass, so gilt and brass are no longer darkened), which
  is what a metallic workflow wants: base colour is the reflectance.
- **R: ambient occlusion**, the raw bake (white = open), slightly blurred. The same occlusion is
  still multiplied into `<name>.png` at the strength each script always used (0.6-0.8).

Recommendation: keep using the colour texture as it is and **do not also apply R as an occlusion
map** at full strength: that darkens the crevices twice. With `metallic_roughness_texture` bound to
this file Bevy reads only G and B, which is right. R is there for a later step: if the renderer
gains good ambient occlusion of its own (SSAO, or sky-only occlusion), rebuild with the occlusion
taken out of the colour (`finish(ao_strength=0)` in the script) and bind R as `occlusion_texture`
instead, so sunlit crevices stop being dark. (That alternative has not been rendered here; the
multiplied colour is what every preview in `assets/out/` shows.)

Suggested material settings: `perceptual_roughness = 1.0`, `metallic = 1.0` (the texture is
multiplied by them), `reflectance` at Bevy's default 0.5.

## Where the detail comes from

The game meshes are the meshes the maps are baked from, so the normal map carries what the mesh does
not have:

- **relief from the materials**: every kit material has a "surface" (`Kit.surface`, chosen with
  `surf=` or guessed from the material's name by `hwm.guess_surf` / `person_kit.guess`). It builds a
  height in millimetres from procedural patterns and feeds a Bump node; the tangent-space `NORMAL`
  bake turns that into the map. The same patterns vary the roughness. Kinds: `cloth` (twill weave
  at the cloth's own thread period, the lie of the cloth, soft creasing), `nylon` (shell suits,
  puffers, bale wrap: crinkles and sheen), `canvas`, `leather` (grain, creases), `skin` (pores),
  `hair`, `fur` (lies along the body, hangs down the legs), `horn`, `wood` and `paint_wood` (grain
  along each board, which now also runs the right way in the colour), `paint` (chips), `metal`
  (scratches, smears), `iron` (pitting, rust that is rougher and less metallic), `rubber`,
  `plastic`, `stone`, `fibre` (rope, straw), `paper`, `glass`, `gloss`, `plain`.
- **rounded edges**: on the hard kinds a Bevel shader node rounds every hard edge by `Kit.bevel_r`
  (4 mm on the wagon, trap and props, 1.5 mm on people and the player) in the normal map only, so
  box-built joinery catches a highlight along its arrises. The same edges are worn: paint rubbed
  pale and rougher, metal brighter.
- **painted layers with depth**: a colour layer (`mat_paint(layers=...)`) may carry `"h"`,
  millimetres proud or cut in: the seams of the player's boots are cut in this way.
- There is no high-to-low bake: no script keeps a denser version of a mesh than the one it exports
  (the blobs are remeshed and decimated before any detail exists), so there is nothing to project.

## Rebuilding

A headless Blender with the bridge must be listening (`node harness/blender.mjs serve 9877`).

    node harness/blender.mjs run assets/cart.py  --port 9877                     # 3-6 min
    node harness/blender.mjs run assets/horse.py --port 9877                     # 8 min (four coats)
    node harness/blender.mjs run assets/player.py --port 9877                    # 7-8 min
    node harness/blender.mjs run assets/hound.py --port 9877                     # 1.5 min
    node harness/blender.mjs run assets/hare.py  --port 9877                     # 1 min
    node harness/blender.mjs run assets/people.py --port 9877 only=trackie views=front,back,3q,head_3q   # 1.5-2 min each
    node harness/blender.mjs run assets/props.py  --port 9877 only=fridge        # 1-2 min each
    node harness/blender.mjs run assets/trees.py  --port 9877                    # 2 min
    node harness/blender.mjs run assets/maps.py   --port 9877 only=vardo         # re-render the comparison only, 1-2 min

Those are times with the machine otherwise quiet. With two other Blenders baking at the same time
everything took three to four times as long (a person 7 min, a 512 prop up to 6 min), and
`vardo.py` took 17 min, which is **longer than `blender.mjs`'s ten-minute socket timeout**: the
bake still finishes inside Blender and the files are written, but the command reports "timed out"
and the next command waits behind it. If that happens, watch for `assets/out/<name>_maps.png`, or
call `execute()` from `harness/blender.mjs` with a longer timeout (its third argument) from a
three-line node script. Where the time goes for a 2048 atlas: occlusion 1-4 min, normals and
roughness about 1 min, colour seconds, the rest is preview renders (the wagon renders four previews
and three comparisons).

Bake one model per call. A script can be told to skip the comparison render with
`finish(maps_view=False)` and to skip the maps with `finish(maps=False)`.

## Looking at the result

`finish()` ends by loading the files it has just written back from `game/assets/` (positions,
normals, UVs from the `.hwm`; the three PNGs) and rendering them twice under a low sun (20 degrees)
and a sky: **left, colour only** (one roughness, no metal: the look before), **right, colour +
normal + roughness / metallic**. That is `assets/out/<name>_maps.png`; scripts that pass several
`maps_view`s also write `<name>_maps_<label>.png`. `assets/maps.py` renders the same comparison for
any shipped model without rebuilding it, from any camera, or with a coat variant's colour.

## Trees

`trees.py` has its own exporter and atlas (top half: four leaf sprays with alpha; bottom half: four
bark tiles). It now also writes:

- `trees_n.png`: bark: normals from the same fissure height field as the colour (tiles wrap round
  the trunk). Leaves: the spray is rendered a second time showing which way each leaf faces, softened
  towards the card's own normal. Same convention as above. Texels outside the leaves are flat.
- `trees_r.png`: G = 0.45 for leaves (0.6 for pine needles), 0.8-0.95 for bark; R = 1; B = 0.

`trees.hwm` holds 24 meshes: the eight trees (two each of oak, ash, thorn, pine) in full, then the
same eight at a middle level of detail (`oak0_l1` ...), then as a few large cards (`oak0_l2` ...).
The game indexes them `i`, `i + 8`, `i + 16` (`core/src/town/dress.rs` `tree_lods`): the WebGPU
client cross-fades the three by distance, the WebGL client draws the middle one. Leaf UVs lie
in the top half of the atlas (v < 0.5 as the game reads it) and bark in the bottom half, which is
how the WebGPU foliage shader (`webgpu/src/leaf.wesl`) tells what moves in the wind; the thorn's
spray tile is also what hedges are fringed with. Each card is emitted with both windings and one
soft normal (out from the crown, out from its clump, and up), so both sides shade alike and the
mapped normal is used as it is on either side.

## For script authors

- `k.mat(name, colour, rough=, metal=, grain=, wear=, surf="leather", bump=1.0, ...)`: `surf` names the
  kind; `bump` scales its relief; extra keywords go to `Kit.surface` (`weave`, `period`, `fold`,
  `flow_z`, `strand`, `bevel`, `edge`, `rough_var`, `metal`). `mat_paint`, `mat_cloth`,
  `mat_patches` and `person_kit.paint` take the same.
- A material made outside the kit still bakes (flat normal, its constant roughness and metallic).
- `Kit.bake_maps(mesh, name, normal_tex, orm_tex)` bakes the two maps for any unwrapped mesh that
  still wears kit materials and returns the pixel arrays; `hwm.write_png(path, array)` writes them
  (exact values, no colour management, 10-17% smaller than Blender's PNG writer).
- Patterns are in model space (`Kit._pos`), which now subtracts the attribute `hwm_shift`, so
  parts can be moved apart for a bake (`explode_ao`) without their patterns sliding.
