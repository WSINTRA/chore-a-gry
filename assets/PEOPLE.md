# Townspeople, police and job props (Blender assets)

Built by `assets/people.py` and `assets/props.py` with the shared module `assets/person_kit.py`
(which repeats the building blocks of `assets/player.py` in lighter, parametrised form, and uses
`assets/hwm.py` for unwrapping, baking and export). The people are **skinned**: each is one mesh
weighted to the skeleton's joints ("HWM3", see "Skinned characters" in `assets/MAPS.md`); the props
are rigid ("HWM2").

## Files and format

Every model is these files in `game/assets/`:

- `<name>.hwm`: as written by `hwm.Kit.finish()` and read by `parse_hwm`. Props are "HWM2": u32 mesh
  count, then per mesh a 16-byte name, u32 vertex count, u32 triangle count, 3 f32 pivot (game
  space), vertices as 8 f32 (position relative to the pivot, normal, uv), u32 indices. People are
  "HWM3": the skeleton, then one mesh `skin` whose vertices also carry four bone indices and
  weights (layout in `hwm.py`'s header). Game space is y-up: Blender (x, y, z) -> game (x, z, -y).
  People face game +z (Blender -y), +x is their left.
- `<name>.png`: one baked atlas (colour x ambient occlusion), opaque, no alpha. Baked at twice the
  shipped size and box-filtered down, so painted stripes, lettering and faces have clean edges.
- `<name>_n.png`, `<name>_r.png`: tangent-space normal map and occlusion / roughness / metallic,
  same layout and size as the colour (also baked at twice the size and filtered down). Conventions
  in `assets/MAPS.md`. `person_kit.paint(..., surf=)` says what a material is made of; left out, it
  is guessed from the name, then cloth for people (nylon if it is smooth) and paint for props.
  `prop_beacon` has no maps.
- `<name>.json`: part names and pivots (game space), and for people the bones, for reference.

People are `person_<name>`, props are `prop_<name>`.

## People: bones, and what is built for each

The same eleven joints as `player.hwm`, now as the bones of one skinned mesh, so `pose_human`
drives them unchanged (pivots in game space, metres; they are the constants in `models.rs`). The
part name a piece is built under (`k.set_part`) decides how it is weighted (`hwm.HumanSkeleton`):

| part / bone | pivot (x, y, z) | what is built under it, and how it moves |
|---|---|---|
| `body` | 0, 0, 0 | torso, pelvis, collar, anything worn on the trunk (belt, radio, bag). Rigid, but the seat and any hem below the hip line follow the thighs, and the cloth round the shoulder joint follows the arm |
| `head` | 0, 1.545, -0.012 | head, eyes, hair, hat (hood included): rigid. The neck is the lower end of the head's skin, running down inside the collar; it turns with the head at the top and stays with the shoulders at the foot |
| `thigh_l` / `thigh_r` | +-0.1, 0.82, 0 (`HIP_Y`) | shorts; the coat's skirt halves; the armed officer's holster (right, rigid) |
| `shin_l` / `shin_r` | +-0.1, 0.40, 0 (`HIP_Y - KNEE`) | **the whole leg**, one tube from inside the seat to the hem or ankle, weighted hip to knee to shin by height; and the shoe (sole underside at y = 0) |
| `upper_l` / `upper_r` | +-0.196, 1.385, 0 (`SHOULDER_X`, `SHOULDER_Y`) | a short sleeve (football shirts) |
| `fore_l` / `fore_r` | +-0.196, 1.075, 0 (`SHOULDER_Y - ELBOW`) | **the whole arm**, one tube from inside the shoulder to the cuff or wrist; on the left also the open hand |
| `hand_r` | -0.196, 0.74, 0 (`... - HAND`) | right palm (`person_kit.hand_parts`); the fingers are their own bones (below), so the game closes it round a pistol |

Besides these the file lists nine helper bones the game derives (`hip_l/r`, `knee_l/r`,
`shoulder_l/r`, `elbow_l/r`, `neck`: each turned halfway between the two bones it joins), which
keep a bent joint from pinching. Hats, hair and anything marked `k.rigid(...)` do not deform;
shoes bend at the ankle and the ball of the foot (skeleton v2, below).

After those twenty (whose order the game relies on) come the face and the hands
(`hwm.HumanSkeleton`; a file from before has only the twenty, and still loads). Pivots are in
Blender space at life size (x his left, y back, z up) and are moved with the head's enlargement
about the neck and the hand's scale about the wrist (`HumanSkeleton.fit`):

| bone | parent | pivot (life size) | what follows it |
|---|---|---|---|
| `hand_l` | `fore_l` | 0.196, 0, 0.74 | the left palm (the right is `hand_r`, above) |
| `eye_l` / `eye_r` | `head` | +-0.032, -0.063, 1.655 (the eye's centre) | the eyeball, rigid. Turn it about its centre: y (game) to look left/right, x up/down |
| `lidu_l/r`, `lidd_l/r` | `head` | the eye's centre | the upper and lower lid: the edge follows the bone, the root stays with the head. A turn about x (game) closes the upper lid (positive, about 0.52 rad shuts it) and raises the lower (negative) |
| `brow_l/r` | `head` | +-0.031, -0.086, 1.678 | the skin over each brow; moved (not only turned) by the game |
| `jaw` | `head` | 0, 0.010, 1.630 (the hinge) | everything of the face below the line of the mouth, and the lower teeth. Turn about x opens the mouth |
| `lip_l/r` | `head` | +-0.0245, -0.088, 1.5846 (the corners) | the corners of the mouth; moved and turned |
| `idx1_*`, `idx2_*` | `hand_*`, `idx1_*` | knuckle 0.086 below the wrist, second joint 0.120 | the index finger. Curl is a turn about z (game); his left hand curls with negative z, the right with positive |
| `fng1_*`, `fng2_*` | `hand_*`, `fng1_*` | as above | the other three fingers together |
| `thumb_*` | `hand_*` | under the palm, forward | the thumb |
| `wrist_l/r` (helper) | | the hand's pivot | derived halfway between forearm and hand, so the cuff turns with the wrist |

Last come the trunk and the feet (skeleton v2; bones, pivots and weights in `assets/MAPS.md`
"Skinned characters"): the back in four (`spine`, `spine2`, `chest`, `chest2`), `clav_l/r`,
`foot_l/r`, `toe_l/r` and the helpers `waist`, `mid`, `back`, `upback`, `ankle_l/r`, `ball_l/r`,
Nothing in a builder changes: the trunk is shared out over the pelvis, the four
pieces of the back and the collarbones by height, and the shoe, still built
under `shin_*`, over shin, foot and toe. Until the game drives them they hang from their parents.

Then the mouth (skeleton v3, `harness/tasks/mouth.md` M4-M6), 65 bones in all:

| bone | parent | pivot (life size) | what follows it |
|---|---|---|---|
| `lip_u` | `head` | 0, -0.096, 1.5905 (the middle of the upper lip) | the upper lip between the corners, fading out under the nose; moved up (the upper teeth show), down (pressed) and forward (rounded) |
| `lip_d` | `jaw` | 0, -0.094, 1.5785 (the middle of the lower lip) | the lower lip, fading out over the chin; it rides the jaw and is moved in the jaw's frame: up to meet the upper lip with the jaw open (m, b, p), up and in under the upper teeth (f, v), down off the lower teeth |
| `tongue` | `jaw` | 0, -0.056, 1.5766 (its root) | the tongue, rigid; a turn about x (negative) lifts its tip behind the upper teeth (l, th) |

`core/src/face.rs` drives them from a `Shape` (jaw, `lip_u`, `lip_d`, press, tuck, round, the
corners' spread, tongue), which each `Viseme` names (rest, m-b-p, ee, ah, oo, f-v, l).

The head's own skin is built as a piece marked `k.face(ob)` and weighted as "face": to the jaw
below a slit cut along the mouth (`person_kit.mouth`, which Ladjo's head shares), to the corners
and the lips' middles and the brows round them, to the head elsewhere. The slit parts the lips
by 0.8 mm, which the game closes at rest (they meet). Behind it the cut opens into a cavity of its
own material, `mouth` (pink inside the lips, dark red over the gums, near black down the throat,
and taking 15 % of the bake's occlusion, `m["hwm_ao"]`, so it does not bake black), with an
upper arch of teeth on the head whose edge shows under the lip when the mouth opens, a lower arch
on the jaw a little behind it, and a tongue on its own bone (about 170 triangles in all). `hwm.face_preview(name)` renders the
exported file in the poses of `hwm.FACE_POSES` (rest, blink, look left, look down, mouth open,
smile, frown, brows up) and `HAND_POSES` (rest, fist, point, open, wrists turned):
`assets/out/<name>_face_{front,3q}.png`, `<name>_hands_{l,r}.png`. Every bake ends with them.

Notes for wiring:

- Everybody stands 1.78-1.86 m to the top of the head or hat because the skeleton is shared. The
  women are built with their own torso, limb, hand, foot and head proportions (see below) but on the
  same joints; scaling `person_puffer` and `person_coat` uniformly by about 0.93 in the game gives
  them a believable height without touching the animation.
- Heads are enlarged about the neck pivot (men 1.09, women 1.06; the player uses 1.10).
- `person_coat`: the long coat is the body down to the hips plus one half-skirt on each thigh, so the
  skirt opens along the centre line when she walks instead of the legs poking through a rigid tube;
  skinned, the top of each half blends into the coat above it.
- `person_hoodie`: the hood is part of `head` and turns with it; its neck roll is part of `body`.
- No gun is modelled. Every hand (the player's too) is built open in pieces on the finger bones;
  the game curls them (`armed`'s gloved right hand into a grip fist when he holds a gun). `armed`
  has an empty holster shape on the right thigh.
- Atlases are 512 x 512. `assets/out/person_tex_compare.png` shows the striped shirt at 512 baked directly
  (ragged stripe edges), 512 supersampled (what ships) and 1024: the supersampled 512 is clean and
  1024 adds very little. `tex=1024` rebuilds any of them larger (see "Rebuilding").

Nothing see-through: the game draws people with the backs of their faces culled (only vehicles
are drawn from both sides), so wherever no face is turned towards the camera, what is behind the
figure shows through. The clothes are open shells over a trunk that is not modelled under them,
so:

- the layer next to the body (`Body.under`, the shirt) must reach below the foot of any opening
  over it. Its `keep(a, z)` is asked at the middle of each band of the under-layer (bands at
  0.975, 1.06, 1.14, 1.24, 1.33, ...), so a waistcoat whose V opens from 1.27 needs the shirt kept
  down to the band 1.24-1.33 (`z > 1.18` keeps it). Abraham's was trimmed at `z > 1.30` and the
  allotment showed through his chest at the foot of the V; the lieutenant's polo under his zip and
  Maureen's blouse between her cardigan's buttons were the same;
- an open top (`Body.garment` without `closed`) has a facing inside each front edge
  (`person_kit.FACING` of the way round) and every collar (`stand_collar`, `fold_collar`) is lined
  (`surface(lining=)`), facing in: past the edge of an open jacket or a collar its inside is
  seen, not the street;
- a hat's brim (`person_kit.brim`: the trilby, the custodian helmet) has an underside, and the
  trilby's crown a lining across it at the band; a flat top (`dome(cap=True)`: the shell suit's
  flat-top hair) is closed;
- looking down past a collar or the top of a jacket, into the gap between it and the neck (or the
  layer under it), the inside of the back of the top was seen and nothing in front of it. Where a
  top stands off the neck or off the layer under it, `Body.neck_fill` floors that gap: a ring just
  under the top's upper edge, from inside the neck out to just inside the outermost top (its
  `off` and `yoke`), facing up, round the back from the top's front opening (`gap`). The puffer,
  the cagoule (lad one), the shell suit, the hoodie, the jumper (`bobby_jumper`), Brenda's gilet
  and the headscarf's cardigan have one; Ladjo's neckerchief band is turned in to his neck at its
  top (`kerchief_top`) and his cap's crown is lined (`cap_lining`).

`cargo test -p chore_map --release shipped_people_are_not_see_through` looks at every shipped
skinned figure from all round, level, from a little below and from above, and fails on more than
a few pixels of 4 mm inside the outline from the hips up with no face turned to the viewer (16
level or from below; 8 from above). To see
where, render the figure close up in a few poses with the backs culled, on a flat sky (gaps show
as sky): `node harness/blender.mjs run assets/people.py --port 9879 chest=1 only=abraham
[poses=rest,sit,flex,aim]` (`assets/out/person_<name>_chest_{front,3q,3qr,back,above}.png`). The
skinned previews every bake ends with cull the backs too.

## People: who is who

Every head, the player's included, is one sculpt (`person_kit.head_mass`, `head_detail`,
`head_post`) with its own proportions (`person_kit.HEADS`; Ladjo's are `HEADS["ladjo"]`, used by
`player.py`). The big forms (skull, forehead, midface, cheekbones, cheeks, jaw and its angles,
chin, neck) are ellipsoids whose voxel union is projected onto their smooth union
(`person_kit.Implicit`: a polynomial smooth minimum of their distance functions, each form with
its own blend radius), so they meet in clean fillets and keep their size; they used to be
Laplace-smoothed, which wore the jaw, chin and cheeks away and left every face long, narrow and
hollow. Nose (root, bridge, `nose_hump`, tip lifted or dropped by `nose_tip`), lips and ears are
fused on after; `head_post` sets the sockets, creases, nostrils, lip volume, the front of the
cheek under the eye (`malar`) and the floor under the jaw (`jawline`). The face bones (eyes,
brows, mouth corners, jaw hinge) stay where `hwm.HumanSkeleton` puts them, so every head shares
the rig. An average man is about 0.14 m across the cheekbones and 0.12 m at the angles of the
jaw; `cheek` is 0 for a hollow face and about 1 for a full one (Mallone's, the fullest, is 1.45,
with jowls, a double chin that `chin2_w` widens back to the jaw, and a thick neck, `neck_r`).

Hair is geometry (`person_kit.style`): a close under-layer over the scalp (`hair_cap`) along a
hairline, and over it a few dozen locks (`locks`): tapered three-sided clumps rooted on the scalp,
laid along a combing direction (from the crown whorl, straight back, from a parting, towards a
band or a bun), pulled by gravity and kept off the head's own mesh, their tips lifted so the
outline breaks. The kinds are `crop`, `back`, `bob`, `curtains`, `pony`, `bun`, `curls`,
`flattop`, `number2`, and `under` (only what shows under a hat: `person_kit.RIM` keeps it out of
each hat). The under-layer is the head's own skin inside the hairline, copied, rounded and lifted
a millimetre (`Scalp.layer`), so the hairline thins to nothing instead of ending in a shell's
edge. Locks are rigid with the head. Hair pieces are marked `ob["hwm_dens"] < 1`, and
`hwm.Kit.finish` leaves them out of the unwrap: they share a strip down the right-hand edge of
the atlas (one band per material: hair, brows), mapped from their position, so hundreds of locks
do not crowd the face out of a 512 atlas. `person_kit.brows` gives eyebrows volume: two rows of
short tufts on the brow found on the head's mesh, weighted as the face so they follow the brow
bones (Abraham, the old lad, Mallone). The painted crop stays under all of it as the scalp's
shadow. Alpha cards were not used: both clients would cut them out at a half, which at 512
pixels leaves hair ragged and thin at a distance; locks look the same in both.

Six sculpts are shared across the townspeople: `lad` (lean young man, short nose), `wiry` (lean
cheeks, strong nose with a bump), `bloke` (broad jaw, full cheeks, broad nose, thick neck), `old`
(jowls, double chin, big nose and ears, bags under the eyes), `lass` (young woman: narrow jaw, full
high cheeks, small nose), `woman` (middle-aged woman, rounder). The named cast of the story
(`abraham sophi maureen lieutenant mallone constable`, after `armed` in `people.PEOPLE`, and
`lad_one lad_two dealer brenda` after them: Mallone's two lads, the horse-dealer and Brenda the
stallholder, who wore townspeople's models until 2026-11-25, so a stranger in the street looked
like them; their rows come after the first cast's in `look::PEOPLE`, see `look::CastId`) each have
a sculpt of their own, keyed by their name; `person_kit.trilby` is Abraham's hat. Skin tone, hair,
stubble, freckles, lines, lipstick and eye colour are painted per character; every face also has
blotches of warmer and cooler skin, and `weather=` (Abraham, the workman, the old lad, the
constable, the striped shirt) browns and reddens forehead, nose and cheekbones. Tones (`people.py`)
run fair and pink (`PALE`), fair and warm (`FAIR`), high-coloured (`RUDDY`), yellowish (`SALLOW`),
weathered (`TAN`), olive (`OLIVE`, `OLIVE_OLD`: Sophi a shade lighter than her father), brown and
dark; the first set were all one pink that burnt out to white in the sun.

<!-- people -->
| model | tris | head | skin and hair | hat / hair geometry | build | clothes |
|---|---|---|---|---|---|---|
| `person_trackie` | 14844 | `lad` | pale, freckled; mousy crop | white baseball cap; short locks at the sides and nape under it | slim | navy tracksuit, two white stripes down arms and legs, zip, funnel collar; white T-shirt; white trainers |
| `person_shell` | 13325 | `wiry` | black; black flat-top fade | flat top with a sharp edge-up (shaped mesh), sides a painted fade | average | purple and teal shell suit with a white diagonal flash; white trainers with teal flashes |
| `person_stripes` | 14015 | `bloke` | ruddy; dark crop, stubble | `crop`: locks from the crown whorl | heavy, belly | black-and-white striped football shirt worn loose, short sleeves; faded jeans; white trainers |
| `person_redwhite` | 14796 | `lad` | fair, freckled; ginger crop | dark baseball cap; locks under it | average | red-and-white striped football shirt; black shorts over bare legs; white socks with a red band; white trainers |
| `person_oldlad` | 15863 | `old` | ruddy, weathered, lined; grey, receding | tweed flat cap; grey locks under it; grey brows with volume | heavy: belly, wide waist | beige zip anorak with pocket flaps over a check shirt; grey creased trousers; brown shoes |
| `person_puffer` | 15576 | `lass` | fair; blonde, scraped back | `pony`: locks drawn to a high ponytail of hanging locks, scrunchie, gold hoops | female | pink quilted puffer jacket with a deep collar; black leggings; white trainers, white socks |
| `person_coat` | 18628 | `woman` | pale; brown bob with a fringe | `bob`: locks to the jaw, cut square, fringe | female, fuller | camel long coat (belt, buttons, back vent; skirt halves on the thighs) over a striped scarf; dark tights; black court shoes; shoulder bag |
| `person_workman` | 15664 | `bloke` | tanned, stubbled; dark | dark ribbed beanie with a turned cuff; locks under it | broad | orange hi-vis jacket with two reflective bands, braces and sleeve bands, grimy; dark fleece collar; navy work trousers, dusty knees; tan boots |
| `person_hoodie` | 12926 | `lad` | sallow, stubble; dark | hood up (part of the head), a fringe of locks under it | slim | grey marl hoodie with pouch pocket and drawstrings; faded jeans; grey trainers |
| `person_denim` | 17046 | `wiry` | brown (South Asian); black curtains | `curtains`: locks parted in the middle, falling forward and aside | average | denim jacket open over a white T-shirt, brass studs, pocket flaps; black jeans; black boots |
| `person_bobby_hivis` | 16879 | `bloke` | fair; brown crop | custodian helmet, plain star plate, boss; locks under it | solid | hi-vis yellow jacket with reflective bands over white shirt and black tie; epaulettes with numerals; lapel radio and lead; black trousers; boots |
| `person_bobby_jumper` | 16789 | `wiry` | pale; ginger crop | custodian helmet; locks under it | average | dark ribbed NATO jumper with shoulder and elbow patches over white shirt and black tie; epaulettes; radio; duty belt with pouches and baton; black trousers; boots |
| `person_armed` | 18696 | `bloke` | tanned, stubble; dark | dark ballistic helmet with a short lip; locks under it | big: chest, thick neck | navy overalls, knee and elbow patches; black body armour with pouches and POLICE patches front and back; radio; duty belt; thigh holster (right); gloves, right hand a grip fist; tall boots |
| `person_abraham` | 19714 | `abraham` | olive, weathered (forehead, nose, cheekbones), deeply lined; white hair, white stubble | soft dark felt hat with a band, brim down at the front, sat down to a finger over the brows; white locks over the ears and to the collar; white brows with volume | spare, slight belly | brown tweed jacket over a dark waistcoat with buttons and a striped collared shirt; dark green neckerchief knotted at the throat; dark trousers; brown boots |
| `person_sophi` | 17024 | `sophi` | olive; dark hair drawn back from a side parting into a low bun | `bun`: locks swept from the parting to a bun of wound locks, a strand loose at the temple | female | navy cotton work jacket open over a grey jumper; jeans; short brown boots |
| `person_maureen` | 18071 | `maureen` | pale, rosy, lined; grey hair set in soft curls | `curls`: curled locks over a close layer | female, fuller | lilac cardigan with buttons over a print blouse; slate slacks; brown flat shoes |
| `person_lieutenant` | 15610 | `lieutenant` | sallow, high colour, stubbled; brown number-two crop | `number2`: a close layer with short flat tufts | broad, thick neck | olive flight jacket with ribbed hem and collar, half zipped over a black polo shirt; black jeans; black boots |
| `person_mallone` | 24540 | `mallone` | pale with high colour, a full fleshy face, jowls, a soft double chin; short greying hair going back at the temples; brows with volume | `crop`: short back and sides, a little more on top | big and soft all through (waist 1.16, hips 1.12, depth 1.42, a 16.5 cm belly, chest, seat): the width in the flanks, against which the arms hang on the shared skeleton, and the rest forward; thick neck and limbs, soft hands | long camel cashmere overcoat (skirt halves on the thighs) open over a charcoal suit whose jacket no longer meets over the belly, and a pale blue shirt with a fine stripe and buttons, open at the neck; gold chain at the throat, heavy gold watch (left wrist), gold signet ring (right hand, third finger, on its bone); polished black shoes |
| `person_constable` | 16857 | `constable` | ruddy; brown crop | custodian helmet; locks under it | solid | as `person_bobby_hivis` |
| `person_lad_one` | 14250 | `lad_one` | fair, freckled; bleached number-two crop | `number2` | slim | bottle-green and navy two-tone cagoule zipped to a stand collar; grey joggers; black trainers |
| `person_lad_two` | 15563 | `lad_two` | ruddy-fair, stubbled; dark brown crop | `crop` | average, a little chest | black leather jacket open over a burgundy polo shirt; stonewashed jeans; white trainers |
| `person_dealer` | 16762 | `dealer` | ruddy, weathered, lined; grey, receding | brown check flat cap; grey locks under it; grey brows with volume | solid, a little belly | olive-brown waxed cotton jacket with bellows pockets, buttons and a corduroy collar over a green-check shirt; fawn cords; brown boots |
| `person_brenda` | 19962 | `brenda` | fair, rosy, lined; dyed auburn bob | `bob` | female, fuller | navy quilted body-warmer over a raspberry fleece with a stand collar; canvas money pouch at the waist; dark slacks; black flat shoes |
| `person_pensioner` | 18104 | `woman` | pale, rosy, deeply lined; white hair set in soft curls | `curls`; thin-rimmed glasses | female, fuller, small (drawn 0.90) | pale blue belted raincoat to below the knee (skirt halves on the thighs) over a print blouse; tan tights; brown flat shoes; pulls the tartan shopping trolley (`prop_folk` `shoptrolley`) |
| `person_mum` | 15806 | `lass` | light brown; dark curly hair in a ponytail, gold hoops | `pony` with a black scrunchie | female | teal zip fleece with a purple yoke over a white T-shirt; black leggings; white trainers; pushes the pram (`prop_folk` `pram`) |
| `person_postie` | 13670 | `bloke` | dark brown, lined; grizzled number-two crop | `number2` | solid, a little belly | pale blue short-sleeved shirt; navy shorts, dark socks, black shoes; a big red canvas bag on his left hip, its strap over his right shoulder (no badge or lettering) |
| `person_headscarf` | 16614 | `woman` | brown (South Asian), lined; black hair under the scarf | a dark red print headscarf (`hood`) tied under the chin, its ends wrapped round the neck | female, fuller | long oatmeal cardigan open over a long print kameez (skirt halves) and loose cream trousers; flat shoes; a carrier bag of shopping in each hand (rigid on the forearms) |
| `person_goth` | 19388 | `lass` | very pale; long black hair with a heavy fringe; kohl, plum lips | `bob` to the shoulders; Walkman headphones over it | female, slight | black jumper with long sleeves over her hands; short dark tartan skirt (skirt halves); purple and black striped tights; tall black boots; the Walkman at her waist and its lead |
| `person_dazza` | 21798 | `dazza` | pale, a few freckles; mousy brown crop, gelled | `crop` | slim | royal blue tracksuit open down the chest over a white T-shirt, two white stripes, white piping; a chunky gold curb chain over both; a sovereign ring on each hand's third finger and a smaller one on his right index finger; a gold ID bracelet (right wrist); a gold sleeper in his left ear; white trainers |
| `person_kev` | 18287 | `kev` | fair, freckled; blond | red baseball cap; locks under it | slight, a boy (hands 0.94) | black shell suit two sizes too big (it stands off him, bags at the hem, long in the sleeve), jade and hot pink flashes, zipped to the collar; a thin gold chain over it, lying on the collar's foot; one sovereign, too big, on his right hand; white trainers |
| `person_shaun` | 19755 | `shaun` | fair to ruddy; brown | navy baseball cap; locks under it | slim | white T-shirt with a crew neck; a chunky gold belcher chain over it; a big gold-look watch (left wrist); grey marl trackie bottoms; white trainers |
| `person_busker` | 17390 | `wiry` | fair and ruddy, weathered; brown hair to the collar, a week's stubble | `curtains` | average | dark red and black check shirt open over a grey T-shirt; faded jeans; brown boots; plays the guitar (`prop_folk` `guitar`), its case open on the pavement (`case`) |
| `person_genie` | 11006 | `bloke` | kiln-ash grey, white dust on the tops of the shoulders; bald, clean-shaven | none | a strongman: very broad shoulders and chest, narrow waist, thick arms and neck (hands 1.12) | bare trunk and arms with the muscle modelled and its shadows painted; oxblood cloth wraps round the wrists and knuckles; a tarred rope three times round the waist; no legs: a fluted funnel of smoke, soot going to sulphur yellow at its point (part `body`) |
| `person_yardman` | 16064 | `abraham` | Abraham's own (olive, weathered; white hair) with a short full white beard and moustache (a rigid blob on the head) | grey tweed flat cap; locks under it | Abraham's | green tweed sweater with a ribbed crew neck; plain dark grey trousers; plain brown shoes |
| `person_ben` | 16748 | `ben` | ruddy, a day's stubble; dark brown crop; a thick dark moustache (a rigid blob on the head) | `crop` | big and heavy (hands 1.06; drawn 1.05) | red judo gi: a heavy rice-grain jacket to mid-thigh crossed in a V over the bare chest, a thick lapel band, three-quarter sleeves; a black belt twice round, knotted, its ends hanging; wide red trousers; bare feet |
| `person_whyyou` | 14453 | `whyyou` | brown, lined; shaved head; a short close black beard and moustache (a rigid blob on the head) | none | lean | white karate gi of light cotton, the same cut; a black belt worn grey at its edges; white tape round the knuckles and wrists; bare feet |
<!-- /people -->

`person_ben` and `person_whyyou` are the arcade egg's pair (`core/src/eggs/arcade.rs`;
`look::CastId` `Ben`, `WhyYou`): a fighting game of the arcades breaking in behind a pub, an
affectionate parody of the genre and nobody's characters (no headband, no blond hair; their own
faces, `HEADS` `ben`, `whyyou`). Both are dressed by `people.py`'s `gi`.

`person_genie` and `person_yardman` are the eggs' (`core/src/eggs/genie.rs`, `yardman.rs`;
`look::CastId` `Genie`, `Yardman`): what Ladjo is drawn as when he has taken the bag of white
dust (an original figure: not any film's, programme's or game's genie), and the man who stands by
Hartwell's Yard, built as the author described him (his likeness to Abraham is deliberate and
unexplained: leave it so). The three before them are the lads on the scramblers (`look::CastId` `Dazza`, `Kev`, `Shaun`;
`scramblers::LADS`; their fourth, who does not talk, is a passer-by in the red-and-white shirt).

The six before them are the townsfolk (`look::FolkId`; each person model is one row of `map/src/look.rs`'s `PEOPLE`: its file, size, stoop, pace and gun):
the game makes passers-by and people at places into the five who walk the town by district
(`sim::folk_look`: pensioners and women with their shopping about the shops, mums with prams on
the estates and terraces, the postman where houses are, teenagers on the estates and in town; at
the docks and the works more working men, `person_workman`), and walks the pensioner, the mum
and the woman with her shopping slower (`Person::pace`). The busker only plays in Skelby
Market Place, from eight until dusk (`crowd::Act::Busk`, the gesture `strum`).

## Gold

The estate lads' gold (late nineties; `people.py`, after `jeans_mat`) is built by a few helpers
any builder can call once the clothes are on:

- `gold_mat()`: bright yellow gold (0.95, 0.66, 0.20 linear), roughness 0.16, `surf="metal"`, so
  `_r.png` carries metallic 1 there and the WebGPU client (which takes metallic and roughness
  per texel from it, `mats.rs` `apply_maps`) shades it as polished metal lit by the sky;
- `neck_loop(B, front_z, back_z, r)`: where a chain round the neck lies: rays from above and
  outside round the back (so it settles where the collar or the neck meets the shoulders), level
  at the front (so it hangs on the chest), against everything on the trunk and head built so far
  but the hair; then smoothed and kept `r` plus 2.5 mm off the cloth. On the trunk, it is skinned
  as the cloth under it is, so it moves with it and does not fight it;
- `chain_links(name, loop, mat, L, W, wire, twist, belcher)`: real links in one mesh (64 triangles
  a link): a curb (Dazza's, links lying nearly flat, leaning in turn) or a belcher (Shaun's, every
  other link stood up); `loop_tube` a fine chain (Kev's);
- `sovereign(B, s, finger, mat, face)`: a heavy band and a big round face on the back of the
  finger (a boss, a sunk field, a raised rim: no coin's design), rigid on the finger's bone. Two
  faces this size on fingers side by side would touch, so no more than one a hand on the
  middle three fingers;
- `sleeper(H, s, mat)` (in `Head.build`'s extras): a plain hoop through one lobe;
- `id_bracelet(B, s, mat)`, `watch(B, s, mat)`: rigid on the forearm at the wrist, as Mallone's
  watch is.

All of it is a little bigger than life (Dazza's chain is 2.4 cm links of 2.8 mm wire; a sovereign's
face is 2.2 cm across), so it reads at game distance. Who wears gold follows `docs/STORY.md`: it
is a send-up of the estate lads' fashion and Mallone's vanity, and none of the Romani characters
is given any.

Bodies (`person_kit.Body`): `sh`, `waist`, `hip` scale shoulder, waist and hip widths of the
player's torso; `depth` scales front-to-back; `belly`, `bust`, `seat`, `chest` add to the front or
back; `limb` scales arm and leg thickness; `foot`, `hand`, `neck` likewise. The female build
(`people.FEMALE`) is shoulders 0.90, waist 0.83, hips 1.02, depth 0.86, a bust, limbs 0.84, hands
0.86, feet 0.88, neck 0.80.

## Props

Origin on the ground under the middle; +z game (Blender -y) is the front (fridge door, washer
porthole, cooker door, stall sign, board face, phone box door, post box slot, bin front, trolley
front). One part `body` unless stated. Sizes are the bounding box in metres (width x, height y,
depth z, game space).

<!-- props -->
| model | tris | atlas | size x, y, z (m) | what |
|---|---|---|---|---|
| `prop_fridge` | 380 | 512 | 0.57, 1.56, 0.79 | old white fridge-freezer, lower door ajar, rust at the foot, condenser grille on the back |
| `prop_washer` | 814 | 512 | 0.68, 0.90, 0.68 | front-loading washing machine: chrome porthole, dark glass, fascia with dial and buttons, hoses at the back, scuffs and rust |
| `prop_cooker` | 940 | 512 | 0.60, 1.01, 0.71 | free-standing gas cooker: four burners with pan supports, five knobs, oven door with window and bar handle, upstand, gas pipe |
| `prop_bale` | 836 | 256 | 0.92, 0.42, 0.52 | small rectangular hay bale, two blue twine strings, loose stalks |
| `prop_roundbale` | 484 | 512 | 1.20, 1.25, 1.24 | big round bale in black wrap, lying on its curved side (axis along x) |
| `prop_roundbale_hay` | 1392 | 512 | 1.18, 1.25, 1.25 | the same bale unwrapped: straw, rolled rings showing on the ends |
| `prop_stall` | 3125 | 512 | 1.80, 1.19, 0.69 | pasting table on trestles, tartan blanket, bric-a-brac (books, video cassettes, teapot, plates, cups, lamp, wireless, box of records, toy car, vase), cardboard sign "ALL 50p" |
| `prop_board` | 875 | 512 | 1.53, 2.14, 0.22 | wooden noticeboard on two posts with a little roof, cork face, header "WORK GOING", twelve pinned cards |
| `prop_phonebox` | 2906 (body 2618, glass 288) | 512, RGBA | 0.99, 2.47, 0.99 | red telephone kiosk of our own design: glazed on three sides with real glass (part `glass`: see-through in the atlas's alpha, `assets/MAPS.md` "Glass") between slim glazing bars, panelled back, lettered fascia, squared dome; inside a telephone (cabinet, dial plate, coin slot, handset on its cradle, cord), a shelf with a directory, a ceiling lamp |
| `prop_postbox` | 740 | 256 | 0.53, 1.56, 0.52 | red pillar box: black base, slot under a hood, collection plate, painted door outline; no cypher |
| `prop_wheelie` | 834 (body 312, body_paint 522) | 256 | 0.62, 1.07, 0.87 | wheelie bin; parts `body_paint` (tub and lid, neutral grey, tint this) and `body` (wheels, axle, handle, hinges) |
| `prop_trolley` | 940 | 256 | 0.56, 1.05, 1.04 | shopping trolley: wire basket modelled as thin bars, tube chassis, red plastic handle and seat flap, castors |
| `prop_cone` | 298 | 256 | 0.40, 0.76, 0.40 | traffic cone with a reflective sleeve |
| `prop_bench` | 760 | 256 | 1.80, 0.89, 0.68 | park bench: cast-iron ends, five seat slats, three back slats |
| `prop_skip` | 1834 | 512 | 3.51, 1.70, 1.95 | yellow builder's skip, rusty, stencilled "SKELBY SKIPS", full of rubble, bricks, plasterboard, planks and a pipe |
| `prop_beacon` | 832 | 256 | 3.00, 0.70, 3.00 | job destination marker: ground ring 3 m across with four short posts, one flat amber colour |
| `prop_folk` | 3188 (four parts) | 512 | pram 0.55, 1.10, 1.0; trolley 0.40, 0.95, 0.85; guitar 1.0 long; case 1.2, 0.5, 0.4 | what the townsfolk carry, each a part about its own origin (`meshgen::folk_props`, placed by `core/src/render/folk.rs`): `pram` (navy, chrome frame, hood up, a blanket; the origin under its bar, the pram ahead), `shoptrolley` (a tartan shopping trolley tilted back on its wheels as it is pulled: the origin under the grip), `guitar` (an acoustic guitar and strap where the busker holds it, in his own space), `case` (its case lying open, red plush, a few coins in it) |
<!-- /props -->

Street furniture of our own (`assets/furniture.py`, placed by `map/src/town/furniture.rs`, each
family behind a `FURN_*` switch in `map/src/town.rs`). A family with several kinds keeps each as a
part about its own foot; the game places one part at a time (`Gen::model0_part`). Front (+z game)
as above: the lantern's reach, the signal's lenses, the sign faces, the cabinet doors.

| model | tris by part | atlas | size x, y, z (m) | what |
|---|---|---|---|---|
| `prop_lamp` | steel 466, concrete 378 | 512 | 0.30, 8.21, 1.45; 0.50, 7.58, 1.37 | `steel`: 8 m galvanised column, bitumen root, door, upswept bracket, a 90s low-pressure sodium side-entry lantern (its lit bowl is the game's); `concrete`: a 1960s precast octagonal column with a cast swan neck and an older hooded lantern, stained and lichened |
| `prop_railing` | panel 240, post 24 | 256 | 2.01, 1.10, 0.06 | pedestrian guard railing: 2 m painted steel panel, post at its -x end, flat bars between the bottom and mid rails, the band under the top rail left open (the visibility gap); `post` closes a run |
| `prop_cabinet` | bt 233, signal 179 | 512 | 1.11, 1.19, 0.48; 0.88, 1.40, 0.58 | `bt`: dark green telephone cross-connection cabinet, hipped lid, two doors, louvres, stencilled "PCP 14", a scrap of fly-poster, no badge; `signal`: the olive signal controller, louvred sides, a label "J 3" |
| `prop_pole` | 738 | 256 | 1.30, 8.86, 0.31 | creosoted wooden telephone pole weathering grey, crossarm with four white insulators (wires leave the outer two at 8.33 m), distribution point and ring at 7.6 m, steps from 2.6 m, cable duct, number plate |
| `prop_signal` | 514 | 256 | 0.62, 3.67, 0.48 | 3-aspect signal head on a grey pole: hooded aspects (lenses at 3.25, 2.95, 2.65 m, dark: the game lights them), black backboard with a white border, push-button unit with WAIT on the pavement side (-x) |
| `prop_armco` | 160 | 256 | 4.05, 0.79, 0.36 | 4 m of double-sided corrugated steel beam on two posts, galvanised and road-dirtied (central reservation) |
| `prop_signs` | roundabout 105, school 153, limit30 213, mini 209, primary 603 | 512 | 0.75, 2.30, 0.09 ... 2.60, 2.85, 0.11 | road signs on grey posts with aluminium backs: roundabout ahead (red triangle), school with its plate, 30 limit roundel, blue mini-roundabout roundel, a green primary-route map-type direction sign ("Skelby / Town Centre", "Howe Bank", "Langrigg", a yellow "(A1099)"); lettering in Blender's built-in font, an approximation of the road-sign alphabet in mixed case |
Third-party models, made game-ready by `assets/blendswap.py` (each behind its `BLENDSWAP_*`
switch in `map/src/town.rs`; authors and licences in `assets/blendswap/CREDITS.md`). Same
conventions as the props:

| model | tris | atlas | size x, y, z (m) | what |
|---|---|---|---|---|
| `bs_busstop` | 3000 (body 2351, glass 649) | 512, RGBA | 3.12, 2.46, 1.32 | open bus shelter: brown steel frame, curved translucent roof, slatted bench, blank timetable frame, litter bin (the file's Russian sign, advert stand and Moscow posters left out) |
| `bs_shelter` | 2500 (body 2392, glass 108) | 512, RGBA | 3.40, 2.70, 1.80 | glass bus shelter: blue painted posts, glass back and side panels on clips, curved roof |
| `bs_dockcrane` | 26234 | 1024 | 9.72, 25.94, 35.84 | slewing crane on a lattice gantry over three trestles; the gantry runs along z |
| `bs_prison` | 14470 | 1024 | 47.0, 15.78, 44.89 | cell block: a two-storey wing with two bands of barred windows behind a three-storey entrance block and brick tower at its front (+z); grey render, felt roofs |

Tinting: only `prop_wheelie` is made for it. Its part `body_paint` (tub, lid, ribs, axle housing) is
a neutral 50% grey with grime and scuffs baked in: multiply it by the council's bin colour. Its part
`body` (wheels, hubs, axle, handle bar, hinges) is finished black rubber and plastic and should not
be tinted. `prop_beacon` is a single flat colour (amber, no shading baked in) so the game can draw
it unlit / additive / pulsing, or multiply it to another colour.

Lettering is invented and generic: "POLICE" (armed officer's patches), "TELEPHONE" (kiosk),
"WORK GOING" (noticeboard), "ALL 50p" (stall sign), "SKELBY SKIPS / TEL 55 0139" (skip). There are no
crests, cyphers, logos or brand marks; the constable's helmet plate is a plain eight-pointed star,
the football shirts are plain stripes, the tracksuit has two stripes.

The trolley's basket is real geometry (thin three-sided bars), not an alpha-cut texture: `finish()`
bakes opaque atlases unless it is asked for an alpha (`alpha=`, the phone box's glass), and props are
built without the people's skeleton (`k.skeleton = None` in `props.build`), so they stay "HWM2".

## Animals

The cob (`horse.py`), the running dog (`hound.py`), the hare (`hare.py`) and the sheep
(`sheep.py`) are rigid parts hinged at pivots, posed by `core/src/beasts.rs`, not skinned.

The sheep is a hill ewe as seen round Teesside, a North Country Mule near enough: a round, lumpy
fleece (a loft pushed in and out at random, soft dirty-cream with weathered blotches, dirtier
underneath, a crimped relief in the normal map), a long speckled face with a Roman nose and long
ears held out sideways, slim speckled legs, a docked tail. Parts: `body`, `neck` (hinged low in
the chest so that grazing she gets her nose to the grass), `head`, `ear_l`, `ear_r`, `horns`
(shown on the Swaledale only), `fl fr hl hr` (one piece each: a leg in the air is drawn up a
little shorter so the hoof clears the grass) and `tail`. 4,568 triangles with the horns, one
512 atlas. Colours (same mesh and unwrap): `sheep.png` the Mule, `sheep_swale.png` a Swaledale
(black face, white nose and eye rings, greyer fleece, horns), `sheep_dark.png` a muddy fleece and
darker face, `sheep_lamb.png` a clean white lamb (drawn at 0.6-0.7 the size). Far off, the game
draws each sheep as one mesh put together from the parts standing or grazing
(`beasts::sheep_whole`).

    node harness/blender.mjs run assets/sheep.py --port 9877     # then tools/maps

## Rebuilding

A headless Blender with the bridge must be listening (`node harness/blender.mjs serve 9879`).

    node harness/blender.mjs run assets/people.py --port 9879 only=trackie           # bake and export one (about a minute)
    node harness/blender.mjs run assets/people.py --port 9879 only=trackie quick=1   # unbaked preview sheet in seconds
    node harness/blender.mjs run assets/people.py --port 9879 count=1                # triangle counts, no bake
    node harness/blender.mjs run assets/people.py --port 9879 lineup=1               # render the exported files together
    node harness/blender.mjs run assets/people.py --port 9879 lineup=1 pose=walk out=person_walk
    node harness/blender.mjs run assets/people.py --port 9879 skin=1 only=player,trackie      # posed previews of the skinned files, no bake
    node harness/blender.mjs run assets/people.py --port 9879 skin=1 only=coat skinviews=knees,arms,neck,crouch
    node harness/blender.mjs run assets/props.py  --port 9879 only=fridge
    node harness/blender.mjs run assets/props.py  --port 9879 lineup=1

Bake people one per call (`for n in trackie shell ...; do ... only=$n; done`): a single call that
bakes all of them runs past the bridge client's ten-minute timeout. Other arguments: `views=front,head_3q`
(which previews), `tex=1024` (shipped atlas size), `ss=1` (no supersampling), `w=`, `h=` (preview size).

A bake ends by reading the exported file back and rendering it in six poses (rest, walk, run, sit,
aim, crouch), skinned in numpy exactly as the game skins it: `person_<name>_skin_{front,3q,back,side}.png`
(`noskin=1` skips it; `skin=1` renders it again without baking, and with `skinviews=` the close views
`person_<name>_skinc_{knees,arms,neck,crouch}.png`). Look at these before building the game.

Previews land in `assets/out/`: `person_<name>_sheet.png` / `prop_<name>_sheet.png` (rendered inside
the bake, so with the full-size texture), and the line-ups, which load the exported `.hwm` and
`.png` back from `game/assets/` and so show exactly what the game will get:
`person_lineup.png`, `person_lineup_back.png`, `person_walk.png` (parts rotated about their pivots),
`prop_lineup.png`.

To add a character, write a function in `people.py` (copy `trackie`), register it in `PEOPLE`, and
build it with `only=<name> quick=1` until it looks right.
