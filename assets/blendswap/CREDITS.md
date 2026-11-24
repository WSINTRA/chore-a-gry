# Credits: third-party models

Every model from outside the project that ships in the game is listed here, with:

- its title;
- its author;
- its page;
- its exact licence, as its page states it on the day it was downloaded.

CC-BY and CC-BY-SA models must be credited. CC0 models are listed too, so we always know where
a file came from. For SA models, the changed version we ship (decimated, re-scaled, re-baked)
carries the same licence. NC (non-commercial) models are marked **NC**. Each one is behind its
own switch in `core/src/town.rs` and can be removed if the game is ever sold. ND
(no-derivatives) models are never used.

## In the game

Downloaded by the author on 2026-11-24; each licence checked against the licence file inside
its download (the Russian Bus Stop came as a bare `.blend`, so its page is the record). The
models are decimated, re-scaled and re-baked by `assets/blendswap.py`; what was left out of each
is said in its recipe there. The CC-BY credits are also shipped with the game, in
`game/assets/CREDITS.txt` (served beside the game files as `assets/CREDITS.txt`).

| model file | title | author | page | licence | switch |
|---|---|---|---|---|---|
| `bs_busstop` | Russian Bus Stop | singroff | https://blendswap.com/blend/25638 | CC0 | `BLENDSWAP_BUSSTOP` |
| `bs_shelter` | Bus Shelter | oparaskos, as the page names the author; the licence file in the download names "Jok3r098" (old page http://www.blendswap.com/blends/view/71826), so both are credited | https://blendswap.com/blend/11310 | CC-BY 3.0 | `BLENDSWAP_SHELTER` |
| `bs_dockcrane` | Crane | yazjack | https://blendswap.com/blend/9893 | CC0 | `BLENDSWAP_DOCKCRANE` |
| `bs_prison` | Prison | nathanblanchard12 (old page http://www.blendswap.com/blends/view/50374, as its licence file names it) | https://blendswap.com/blend/6093 | CC-BY 3.0 | `BLENDSWAP_PRISON` |

Left out on purpose:

- **Russian Bus Stop**: the pictures packed in the file are a Russian pharmacy chain's
  advert, Moscow's night-bus map and a Moscow timetable. They are other people's work, which
  the author's CC0 cannot give away, and they are wrong for Skelby. The advert stand and the
  Russian stop sign are not imported, and the timetable frame bakes as a blank card.
- **Bus Shelter**: the download carries two Flickr photos, `GraffitiStencil.png` (markrutley)
  and `paint_flake_1.png` (littlethingscreatecharacter), which its page says are CC-BY. The
  graffiti is a photo of somebody else's street art, so its provenance is not clear. Neither
  picture is wired into the file's materials, so neither is baked into, or shipped with, our
  model. The shelter's own seat (hidden in the file) is not imported either.
- **Warehouse Array** (Inlite, https://blendswap.com/blend/2742, CC-BY 3.0): rejected in
  trial: no better than the game's own sheds. Its baked files and switch were taken out of the
  game; its recipe `bs_factory` stays in `assets/blendswap.py`, so it can be tried again.
- **Prison**: the file has no textures and packs no pictures. Its fences (300,000 triangles),
  garden plants, street, ground, front steps, air conditioner and the "PRISON" lettering over its
  door are not imported. Ours is painted in `blendswap.py` (render, brick, felt, steel), not the
  author's grey.

## Licences of the shortlisted models

Taken from each model's page on 2026-11-24, so that the credit is ready when a model is
downloaded:

| title | author | page | licence |
|---|---|---|---|
| Russian Bus Stop | singroff | https://blendswap.com/blend/25638 | CC0 |
| Bus Shelter | oparaskos | https://blendswap.com/blend/11310 | CC-BY (its graffiti photo is from Flickr: check before shipping it) |
| Street Lights | colkaih | https://blendswap.com/blend/25810 | CC0 |
| Pedestrian Railings | colkaih | https://blendswap.com/blend/25813 | CC0 |
| Green roadside cabinets | colkaih | https://blendswap.com/blend/25814 | CC0 |
| Telephone Pole | farcgs | https://blendswap.com/blend/9220 | CC0 |
| Corset power transmission tower | biwochan | https://blendswap.com/blend/25938 | CC-BY |
| High poly scalable model of Sedesowiec a real building in Wroclaw Poland. | squat_kromera | https://blendswap.com/blend/6198 | CC-BY |
| Warehouse Array | Inlite | https://blendswap.com/blend/2742 | CC-BY |
| Industrial Roller Door with Grafitti | craggle | https://blendswap.com/blend/30220 | CC0 |
| Deteriorated shed | svidal | https://blendswap.com/blend/23529 | CC-BY |
| Crane | yazjack | https://blendswap.com/blend/9893 | CC0 |
| Prison | nathanblanchard12 | https://blendswap.com/blend/6093 | CC-BY |
| Bus stop | DmitryJDS | https://blendswap.com/blend/11337 | CC-BY-NC-SA (**NC**) |
| Residential Building Set | 3DHaupt | https://blendswap.com/blend/11697 | CC-BY-NC-SA (**NC**) |
| Graveyard chapel | ahedov | https://blendswap.com/blend/9865 | CC-BY-SA |

Downloaded from Poly Haven on 2026-11-24 and trialled through `blendswap.py` (not shipped; the
files stay in the uncommitted `incoming/_ph_*`):

| title | author | page | licence |
|---|---|---|---|
| Rollershutter Door | Poly Haven | https://polyhaven.com/a/rollershutter_door | CC0 |
| Modular Industrial Pipes 01 | Poly Haven | https://polyhaven.com/a/modular_industrial_pipes_01 | CC0 |
| Large Iron Gate | Poly Haven | https://polyhaven.com/a/large_iron_gate | CC0 |
| Utility Box 01 | Poly Haven | https://polyhaven.com/a/utility_box_01 | CC0 |

The street furniture (`prop_lamp`, `prop_railing`, `prop_cabinet`, `prop_pole`, `prop_signal`,
`prop_armco`, `prop_signs`) is the project's own, built by `assets/furniture.py`: no credit owed.
