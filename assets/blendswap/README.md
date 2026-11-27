# Third-party models (Blendswap)

Free Blender models from blendswap.com can stand in for, or sit beside, the town's own buildings
and street furniture. `assets/blendswap.py` turns a downloaded `.blend` into a game model the
same way `assets/props.py` makes the props: real size, standing on its origin, decimated to a
budget, one baked atlas (colour with occlusion, plus `_n` and `_r` maps), exported as
`game/assets/bs_<name>.{hwm,png,json}`.

## Licences

The game is given away free, so these licences are usable:

- CC0;
- CC-BY;
- CC-BY-SA;
- CC-BY-NC and CC-BY-NC-SA.

Never use ND (no-derivatives). Decimating and re-baking a model makes a derivative.

Every model that ships is listed in `CREDITS.md` with:

- its title;
- its author;
- its page URL;
- its exact licence, as its Blendswap page states it.

For SA models, our changed version carries the same licence. NC models are marked in the
credits. Each one stays behind its own on/off switch, so it can be taken out cleanly if the
game is ever sold.

## Downloading

Blendswap downloads need a signed-in account. Nothing here was downloaded by a script, and no
account was made or used. Save each file from its page's Download button as
`assets/blendswap/incoming/<id>.zip` (or unpack it into `incoming/<id>/`). `<id>` is the number
in the page's address. The shortlist, with pictures, fit notes and priorities, is
https://claude.ai/artifact/GtzZQEzhJtSFSUX8ynkDUL.

Download these first. Each has a recipe in `blendswap.py`:

| recipe | page | licence | author | what |
|---|---|---|---|---|
| `bs_busstop` | https://blendswap.com/blend/25638 | CC0 | singroff | Russian bus stop: the shelter where the 12 Circular stops |
| `bs_shelter` | https://blendswap.com/blend/11310 | CC-BY | oparaskos | Bus shelter with a curved glass roof and an ad panel |
| `bs_lamp` | https://blendswap.com/blend/25810 | CC0 | colkaih | UK street lights on a 6 m column |
| `bs_railing` | https://blendswap.com/blend/25813 | CC0 | colkaih | UK pedestrian guard railings |
| `bs_cabinet` | https://blendswap.com/blend/25814 | CC0 | colkaih | Green roadside telecoms cabinets |
| `bs_pole` | https://blendswap.com/blend/9220 | CC0 | farcgs | Wooden telegraph pole |
| `bs_pylon` | https://blendswap.com/blend/25938 | CC-BY | biwochan | Power-transmission pylon |
| `bs_flats` | https://blendswap.com/blend/6198 | CC-BY | squat_kromera | 1970s tower block (The Heights) |
| `bs_factory` | https://blendswap.com/blend/2742 | CC-BY | Inlite | Sawtooth-roof factory shed |
| `bs_rollerdoor` | https://blendswap.com/blend/30220 | CC0 | craggle | Scanned brick wall with a roller shutter (a lock-up) |
| `bs_allotshed` | https://blendswap.com/blend/23529 | CC-BY | svidal | Tumbledown shed with a corrugated roof |
| `bs_dockcrane` | https://blendswap.com/blend/9893 | CC0 | yazjack | Shipyard gantry crane for the Staithe |
| `bs_prison` | https://blendswap.com/blend/6093 | CC-BY | nathanblanchard12 | Prison: inner wings for HMP North Sands |

More are worth a look: 25808 traffic lights, 25809 armco and 8587 UK road signs; 7008 and
27219 blocks of flats; 9928 corrugated sheets.

The simple street furniture is now modelled in the project (`assets/furniture.py`: lamps, guard
railings, green cabinets, telephone poles, signals, the bypass barrier, road signs), so
`bs_lamp`, `bs_railing`, `bs_cabinet`, `bs_pole`, 25808, 25809 and 8587 need no download. Where
the bigger models can be had without spending Blendswap downloads (Poly Haven, Sketchfab), and a
day-by-day plan for the rest, is `harness/out/alternatives/index.html`
(`node harness/alternatives/page.mjs`, from `harness/alternatives/candidates.json` and
`trials.json`). Any `.blend` works with `file=`: a Poly Haven model downloaded into
`incoming/_ph_<slug>/` is trialled with
`only=ph_<slug> file=incoming/_ph_<slug>/<slug>_1k.blend quick=1`.

## Making one

The heavy work runs on the build machine, in the slot `blendswap`:

    CAG_SLOT=blendswap harness/remote.sh blender run assets/blendswap.py only=bs_busstop quick=1   # look first
    CAG_SLOT=blendswap harness/remote.sh blender run assets/blendswap.py only=bs_busstop            # bake and export
    CAG_SLOT=blendswap harness/remote.sh sh 'cargo run --release --manifest-path tools/maps/Cargo.toml'

`quick=1` prints a report and renders `assets/out/bs_<name>_q_sheet.png` without baking. The report
gives:

- the objects it took, with their face counts;
- its size before and after scaling;
- its materials, with any missing pictures;
- the triangle count before and after decimating.

It also saves every picture the model uses as `assets/out/bs_<name>_img_*.png`. Look at them
before shipping: a CC0 file can still carry somebody else's posters, maps or logos. List those
materials in the recipe's `plain`, and they bake as a flat colour without the picture.

Use it to set `keep` / `drop`, `yaw` and the size in the recipe. You can also pass any of them
on the command line, along with `tris=`, `tex=`, `file=`, `planar=`, `delimit=`, `clip=` and
`zscale=` (the comment over `RECIPES` says what each does).

What the import does:

- Only what the file's own first scene shows is imported. Hidden spare copies, levels of detail
  and switched-off collections stay out.
- Each material's colour is baked through the model's own UVs, so photo textures carry over.
- A picture the file names but does not contain bakes as the material's plain colour, not
  magenta.

Downloads are untrusted. Their scripts never run, and the files are only appended from, never
opened as the main file.

The pipeline was proven on a CC0 scanned model from another site. A 23,822-triangle concrete
barrier came out at 1,498 triangles, with its photo texture baked into a 256 atlas. That model
is not shipped.

## Putting one in the game, behind a switch

A model only becomes part of the build once its files exist, because `meshgen.rs` compiles every
shipped model in. For each model:

1. Add `"bs_<name>"` to the `shipped!` list, in order of name, a variant to `PropModel` and its
   file to `PROP_FILES` (`core/src/meshgen.rs`). Its atlas is the texture of the same name.
2. Add a `const BLENDSWAP_<NAME>: bool` beside its builder in `core/src/town.rs`. The bus shelter
   builder is `bus_shelter0`. When the const is on, it places the model with `self.model0(...)`.
   When it is off, it keeps the old geometry.
3. Run `tools/maps` and rebuild both clients. Then shoot the same places with the const on and
   off: `bus`, `landmarks` and `districts`, at morning, noon, dusk and night.
4. Credit the model in `CREDITS.md`, and add it to the props table in `assets/PEOPLE.md`.
