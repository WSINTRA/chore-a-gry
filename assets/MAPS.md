# Material maps for the Blender-built models

Every model exported by `assets/hwm.py` (`Kit.finish()`) now ships three textures in one UV layout,
next to the unchanged mesh file:

| file | what | colour space | channels |
|---|---|---|---|
| `<name>.png` | base colour, ambient occlusion multiplied in (as before) | **sRGB** | RGB, 8 bit, opaque (RGBA where a model has glass: see "Glass") |
| `<name>_n.png` | tangent-space normal map | **linear data** | RGB = x, y, z as `n * 0.5 + 0.5`; unit length; z > 0 |
| `<name>_r.png` | occlusion / roughness / metallic | **linear data** | R = ambient occlusion, G = roughness, B = metallic (the glTF packing) |
| `<name>.hwm`, `<name>.json` | mesh and pivots: "HWM2" (rigid parts, unchanged) or, for the player and the people, "HWM3" (one skinned mesh and its skeleton, see "Skinned characters") | | |

Coat variants (`horse_bay.png`, `horse_skewbald.png`, `horse_grey.png`, and since 2026-11-26
`horse_chestnut.png`, `horse_chestnut_flaxen.png`, `horse_black.png`, `horse_blueroan.png`,
`horse_dun.png`, `horse_palomino.png`, `horse_dapple.png`, `horse_spotted.png`,
`horse_tricolour.png`) are colour only: they share `horse_n.png` and `horse_r.png`, because only
the colour differs; the horse's markings are laid over any of them (see "Markings"). The sheep's likewise
(`sheep_swale.png`, `sheep_dark.png`, `sheep_lamb.png` share `sheep_n.png` and `sheep_r.png`). `trees.py` writes `trees_n.png`
and `trees_r.png` in the layout of `trees.png` (see "Trees"). `prop_beacon` has no maps (one flat
colour, meant to be drawn unlit). The cars are baked by `carkit.CarKit.finish()` (another script,
same file names and conventions: `car_<kind>_n.png`, `car_<kind>_r.png`).

Load `_n` and `_r` as **linear** (non-sRGB) textures, with mip-maps, repeat or clamp either way
(UVs stay inside 0..1), and the same sampler as the colour.

## Glass

One model has real glass: `prop_phonebox`. Its colour atlas is **RGBA**: the panes (the part
`glass`, written after `body` so it is drawn last) have an alpha of 0.34 and the smoky tint of the
glass as colour; everything else is 1. A script asks for it with `Kit.finish(alpha={material
name: opacity})` (`props.ALPHA`). The game keeps the part `glass` apart: `Gen::model0` puts it in
the tile's glass (`Parts::glass`), handed to the clients as its own surface with `gfx::Mat::Glass`
of the model's atlas, and the rest of the model as `Mat::Tex` as ever. Then:

- the WebGL client (Fyrox's standard material) draws both with the atlas and cuts out every texel
  under a half, so the panes are open: the glazing bars stand in the frame and the inside of the
  kiosk is seen through them;
- the WebGPU client (`webgpu/src/mats.rs`) sees texels between about 0.1 and 0.5 in the atlas
  (`make_shipped`), draws the body with the atlas as an ordinary opaque material (the alpha is
  ignored there, so the panes' alpha spread over the edges of the body's parts by the mips does
  not show), and the glass with `paint.wesl`'s glass (`atlas_glass_of`): the windscreen's,
  tinted by the texel, as clear as its alpha, mirroring the sky and the town at a grazing angle.

An atlas whose alpha only cuts out (all 0 or 1) is drawn as an alpha mask by both.

## Skinned characters ("HWM3")

The player and the thirteen `person_*` models are exported as **one mesh weighted to bones**, not as
eleven rigid parts. The bones are the old parts: the game already computes a transform for each of
them every frame, so the animation, ragdoll, seated and aiming code is unchanged and now drives
joint matrices. `hwm.py`'s header has the byte layout; in short, after `"HWM3"` and the mesh count
come the bones (name, parent, pivot in game space, kind, a, b, bulge), and each mesh gains a flags
word; when bit 0 is set every vertex is followed by four bone indices and four weights (bytes,
summing to 255). Older files ("HWM1", "HWM2") read as before.

| bone | pivot (game x, y, z) | kind |
|---|---|---|
| `body` | 0, 0, 0 | 0: the game's part of that name |
| `head` | 0, 1.545, -0.012 | 0 |
| `thigh_l` / `thigh_r` | +-0.1, 0.82, 0 | 0 |
| `shin_l` / `shin_r` | +-0.1, 0.40, 0 | 0 |
| `upper_l` / `upper_r` | +-0.196, 1.385, 0 | 0 |
| `fore_l` / `fore_r` | +-0.196, 1.075, 0 | 0 |
| `hand_r` | -0.196, 0.74, 0 | 0 |
| `hip_l/r`, `knee_l/r`, `shoulder_l/r`, `elbow_l/r`, `neck` | the joint of bone `b` | 1: derived by the game |

After these and the face and hand bones (`assets/PEOPLE.md`) comes **skeleton v2**, the trunk and
the feet. They are appended, so no earlier bone moves in the list; a game that does not drive them
yet hangs each from its parent (`render.rs` does that for any bone it has no part for), so a file
with them moves exactly as one without.

| bone | parent | pivot (game x, y, z) | kind |
|---|---|---|---|
| `spine` | `body` (now the pelvis) | 0, 0.98, -0.025 | 0: lower back |
| `spine2` | `spine` | 0, 1.08, -0.03 | 0: middle of the back |
| `chest` | `spine2` | 0, 1.18, -0.035 | 0 |
| `chest2` | `chest` | 0, 1.29, -0.04 | 0: upper back, which the head and collarbones hang from |
| `clav_l` / `clav_r` | `chest2` | +-0.03, 1.40, 0.04 | 0: collarbone, from the top of the breastbone |
| `foot_l` / `foot_r` | `shin_*` | +-0.1, 0.085, -0.015 | 0: ankle |
| `toe_l` / `toe_r` | `foot_*` | +-0.1, 0.025, 0.115 | 0: ball of the foot |
| `waist`, `mid`, `back`, `upback`, `ankle_l/r`, `ball_l/r` | | the joint of bone `b` | 1: up the back piece by piece (body to spine, spine to spine2, spine2 to chest, chest to chest2), shin to foot, foot to toe |

With them the `neck` helper turns halfway from `chest2` (not `body`) and each `shoulder` helper
halfway from its `clav`.

A kind 1 bone is a helper: it sits at bone `b`'s joint and is turned exactly halfway between bones
`a` and `b` (body and thigh for a hip, thigh and shin for a knee, body and head for the neck).
The band of vertices round a joint is weighted `a` -> helper -> `b`, so the ring at the joint itself
turns by half the bend and keeps its girth: without the helper a knee bent to 120 degrees pinches to
half its width; with it the worst loss is about an eighth. `bulge` (metres, zero in every file so
far) lets a helper also move outwards as the joint closes.

The skinned position is `sum(w_i * Bone_i * translate(-pivot_i) * position)`: positions are in the
model's rest pose and every inverse bind matrix is just a translation. Normals and tangents are
turned by the same blend (the clients do this), and the normal map stays valid because it is in
tangent space.

Weights come from `hwm.HumanSkeleton.weights`: a function of where a vertex is in the rest pose
and of which limb its piece was built for (the part name given to `k.set_part`), not painted:

- a leg (`thigh_*`, `shin_*`): by height. Body above the hip line, through `hip` to the thigh over
  13 cm, thigh to shin through `knee` over a band that is 18 cm wide over the kneecap (a round
  knee) and 8 cm behind it (a crease);
- an arm (`upper_*`, `fore_*`): the same, through `shoulder` and `elbow` (the elbow's band is wide
  behind, narrow in front);
- `head`: rigid (face, eyes, hair, hat), except the neck column under the jaw, which runs down
  inside the collar and blends through `neck` into the body;
- `hand_r`, and anything marked `k.rigid(ob)` (bag, baton, holster): rigid to its part;
- `body`: the trunk, except that below the hip line it follows the thighs by the leg's own rule (the
  seat, jacket hems, coat skirts) and close round the shoulder joint it follows the upper arm;
- the trunk (whatever share of a vertex any of the rules above give it, `HumanSkeleton._trunk`):
  by height up the back, pelvis (`body`) through `waist` (a band 10 cm tall at 0.98 m) to
  `spine`, through `mid` (8 cm at 1.08 m) to `spine2`, through `back` (8 cm at 1.18 m) to `chest`,
  through `upback` (9 cm at 1.29 m) to `chest2`, and over the top of each shoulder to its `clav`. A rigid
  piece on the trunk goes wholly to whichever of these bones (not helpers) has most of its middle;
- the shin's share of a leg (`_foot`): through `ankle` (9 cm at 8.5 cm up, and over the instep in
  front of it) to `foot`, and through `ball` (4 cm across the ball of the foot) to `toe`;
- a piece less than 13 cm across (button, stud, pouch) takes one set of weights from its middle,
  so it rides the cloth without bending.

Because a leg and the seat it runs into use the same rule, the surfaces that pass through each
other there move together, and the line where they meet does not slide. For this to read as one
body the geometry is continuous across the joints: a leg is one tube from inside the seat to the
hem, an arm one tube from inside the shoulder to the cuff, and the neck is the lower end of the
head's own skin (so there is no step under the jaw). Only the junctions with the trunk (hip,
shoulder) are still two surfaces passing through each other, moving together.

No single triangle may take a whole bend: before the unwrap `finish()` cuts every edge whose two
ends are weighted very differently (more than about a third of a joint's band apart; `_refine_joints`)
and weights the new vertices by the same rule. That is what keeps a decimated neck from folding into
dark shards when the head turns, and puts rings where a hem or a knee needs them; it adds
a few percent to the triangle count. `assets/skin_check.py <file>`
turns the head of an exported file and counts folded triangles and over-long edges, without Blender.

`finish()` writes HWM3 when `k.skeleton` is set (`person_kit.begin()` and `player.py` do). The
unwrap, the three maps and their conventions are unchanged. Afterwards `hwm.skin_preview(name)`
reads the exported file back, deforms it in numpy exactly as the game will (same helper bones) and
renders six poses side by side: `assets/out/<name>_skin_{front,3q,back,side}.png` (rest, walk,
run, sit, aim, crouch). Judge weights there before building the game.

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

## The ID pass (skinned characters, WebGPU)

`finish(ids=True)` (today only `player.py`) also bakes `<name>_id.png` at the size of `_r.png`
(`Kit.bake_ids`): per texel what it is made of and how a tiling detail lies on it.

| channel | what |
|---|---|
| R | class x 32: 0 other (the standard material), 1 skin, 2 cotton, 3 tweed, 4 leather, 5 metal, 6 hair, 7 eye (`hwm.CLASSES`). A material's class is `m["hwm_class"]` if the script set it, else it follows from its surface kind (`hwm.class_of`: skin; cloth, canvas, nylon, fibre are cotton; leather and rubber are leather; metal and iron; hair and fur; a material named `eye*` is an eye) |
| G | the way up the model (Blender +z) in the island's uv, as a turn 0..255, in the game's uv (v down). One value per uv island (area-weighted), so a pattern laid with it has no seams inside an island |
| B | for a material with `m["hwm_detail"]` (the repeat of its woven detail, metres): repeats per unit of uv / 4, one value per island; for skin: how much light it lets through from behind (`Kit.translucency(positions)`: the player's ears, nostrils and fingers), x 255 |

`tools/maps` (`src/ids.rs`) puts it into the shipped `assets-webgpu/<name>_r.png`, which becomes
RGBA: **R = class << 5 | the way up in 32nds of a turn** (in place of the occlusion, which the client
did not read), G and B as before, **A = B of the ID pass**. The pass is halved to the roughness map's
size keeping whole texels (the commonest class of each 2 x 2), never averaging. It also writes
`assets-webgpu/skin_lut.png`, the skin's scattering table (64 x 64, sRGB; compiled into the WebGPU
client). The WebGPU client turns R and A into a nearest-sampled texture with class-preserving mips
and shades the player with it (`webgpu/src/character.rs`, `character.wesl`); the WebGL client
never loads the file. The ID pass adds about 0.1 MB to the player's download.

## Markings (the horse, WebGPU)

`finish(mask=(fn, materials))` (today only `horse.py`) bakes where every texel lies in model space
and whether it is on one of those materials, and writes what `fn` makes of that as the grey
`<name>_mk.png`, at twice the size of `_r.png`. The horse's (`marks_mask`) is one number a texel
that the game compares with a level for each part, so white can be laid over any coat:

| where | value | levels (`core/src/coats.rs`) |
|---|---|---|
| the legs, both pieces (on the coat and the lower legs' material) | height above the ground, metres, a little uneven round the leg | 0.13 coronet (and the feather over the hoof), 0.21 pastern, 0.31 sock, 0.42 half stocking, 0.6 stocking |
| the face (coat and blaze strip on the head) | 0.1 in a star, 0.2 in a stripe, 0.3 in a blaze, 0.4 in a bald face, each a little bigger inside the next | the same numbers: a level of 0.2 is a star and stripe |
| everything else, and the eyes, nostrils, muzzle, hooves, hair and head collar | 1 | never white |

`tools/maps` halves it to the roughness map's size and puts it in the red of
`assets-webgpu/horse_r.png` (in place of the occlusion, which the client did not read), so it
costs no download or texture of its own and comes compressed with the map. The core gives a part
with markings `gfx::Mat::Marked(coat, level)`; the WebGPU client draws it with the coat's
material and `webgpu/src/marks.wesl`, which makes the coat white where the red is under the level
(and never binds the horse's red as occlusion). The coats bake no white of their own on the face
or legs except the coloured ones (piebald, skewbald, tri-coloured, spotted), whose white is the
coat's; a bay or grey given no markings gets the blaze it used to have baked in.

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

## Photographic surfaces

The town's tiling surfaces (`T_BRICK`, `T_SLATE`, `T_CORRUG` ...: `core/src/tex.rs`) are generated
in code, but any of them can instead be backed by a photographic PBR set: colour, normal,
roughness, and optionally ambient occlusion and metallic. The starter sets are CC0, from
ambientCG and Poly Haven (`assets/textures/CREDITS.md` lists each one's source and author).

### Adding or replacing a set

1. Make a folder `assets/textures/<set>/` and drop the maps in it, named by what they are:
   `color`, `normal` (**OpenGL convention**, green up: ambientCG's `NormalGL`, Poly Haven's
   `nor_gl`), `rough`, and if the set has them `ao` and `metal` (`.jpg` or `.png`; greyscale or
   RGB). Commit them at 1K (1024 px); the 2K-8K originals are not needed. Add a line to
   `assets/textures/CREDITS.md`.
2. In the texture table of `core/src/tex.rs` (`textures!`), give the surface's line the source
   `photo!("<set>", u, v, <stand-in>)`: the set, the metres one repeat covers across and down
   (measure it: a brick course is 75 mm, a concrete block course 225 mm, a pantile about 0.27 m
   across; Poly Haven gives each set's size) and the generator that stands in for it. A new kind
   of surface is a new line, in order of name, and a builder that uses it (`core/src/town*.rs`,
   `g.wall(f, T_<NAME>, ...)`).
3. `cargo run --release --manifest-path tools/maps/Cargo.toml -- --surf` (seconds). It writes
   `game/assets/surf_<set>.png` and `game/assets-webgpu/surf_<set>_n.png`, `_r.png`.
4. Rebuild both clients. Re-bless the texture goldens (below) and look at scenario
   `photo-mats` on both.

A surface whose source is `Gen(..)` stays generated (`tex::generate`), and every photographic
one keeps its generated stand-in for when its set is taken out.

### What `tools/maps` makes of a set (`tools/maps/src/surf.rs`)

| file | what |
|---|---|
| `game/assets/surf_<set>.png` | colour, sRGB, `ao` multiplied in (strength `ao`, 0.6 by default), graded by `gain` and `sat`; 512 px (`size`) |
| `game/assets-webgpu/surf_<set>_n.png` | normal map in the convention of the game's own quads (`Geo::quad_n`: green runs **down** the image, as the generated maps): the source's green is flipped. Blue is the real z (the WebGL client binds the file as it is); 512 px |
| `game/assets-webgpu/surf_<set>_r.png` | R 255, G roughness (times `rough`), B metallic (`metal` map or constant); at most 256 px |

Optional `set.txt` in the folder, `key = value` a line: `size`, `ao`, `gain`, `sat`, `rough`,
`metal`, `bump` (normal strength). `--surf` redoes only the sets (only those whose files are
older than their folder; `--all` forces).

### How the clients use them

- `tex::photo` (from the line's `photo!`) gives each surface its file and size; `tex::tile_m`
  answers the set's metres, so every builder's UVs follow; `tex::shipped_png` names the colour
  file as for a model's atlas.
- WebGPU: the slot is loaded like a model's atlas (`webgpu/src/lib.rs`, `load_step`): colour
  from `assets/`, the maps from `assets-webgpu/` by `mats::maps_name` (`surf_<set>`), full PBR
  through `mats::apply_maps` (roughness and metallic from the map, the normal map's spread
  roughening the far mips). Ground slots (`surfaces::is_ground`: the setts) still get the wet
  ground material on top. `gfx maps 0` shows them flat, as for the models.
- WebGL: colour and normal map compiled in (`tex::photo_embedded`, feature `embed-textures`),
  with a flat roughness (`tex::shipped_rough`, 0.85).

### The goldens

`tex.rs`'s `every_texture_slot_is_as_it_was` hashes, for each slot, either what `generate` makes
or, for a photographic slot, the bytes of its three files. Replacing or re-grading a set changes
its line: `TEX_GOLDEN=1 cargo test -p chore_core --release every_texture_slot -- --nocapture`
prints the table to paste.
