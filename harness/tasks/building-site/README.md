# The building site (a volume builder's new estate on Whinney Ings)

**The rule (the author, 2026-11-30): the site is scenery and ambient life only; no theft, no
suspicion, no story.** "Keep the building site and its props but remove any kind of degenerate
story from the gameplay." Nothing on the site is to be taken, carried off, sold or weighed in;
nobody on it (the watchman, his dog, the workmen, the negotiator) watches the player, grows
suspicious of him or calls the police; no Gazette page, line of Abraham's or hoarding copy makes
anything of the site or of the families' old stopping ground; no job's pay is docked "for the
risk". Agents added a theft mechanic here unasked (a Romani protagonist lifting copper and cable
to weigh in at the scrapyard, a watchman who reported him): it fed a real stereotype about
Travellers and scrap, and it was taken out. Do not add any of it back, in any form, without the
author asking for it in so many words. The honest labouring job (NB11) stays.

A late-90s private housing estate being built on the open field east of Garth Road: hoarding and
flags on the road, a show home and sales cabin at the gate, half-built semis and detached houses
at every stage behind them, plant, mud, and the topsoil of the second phase already stripped.
The author asked for it ("research images of Barratt Homes building construction sites, then plan
to implement it") and chose the field from a screenshot ("This would be a good area").

**No real brands.** Nothing in the game names, draws or imitates Barratt, Wimpey, Persimmon,
Bellway or any other real builder: not the name, logo, colours, slogan, helicopter or house-type
names. The developer is ours (`research.md`). The pictures in the research are reference only; none is
downloaded, traced or committed.

**Before you start.** Features are open again (the freeze ended 2026-11-25), but the author still
has to settle the open questions at the foot of this file. **Decided (11-27): the developer is
Harker Properties and the estate is Duck Pond Meadow.** Where these tasks say "the developer" and
"the Meadows", read Harker Properties and Duck Pond Meadow.

**Checks for every task** (`map/MAP.md`):

    cargo test -p chore_map --release roads:: plan graph_ places::
    CAG_SLOT=<yours> harness/roads-picture.sh      # harness/out/roads/close-home.png covers the site
    cd harness && node hw.mjs build && node hw.mjs run newbuild

Run heavy work on the Mac Studio through `harness/remote.sh` with a slot of your own. The author
judges feel and look by playing (`place duck pond` once NB2 is in), so the shots are for agents to
compare before and after, not a review pack.

## The files

One file per lane of tasks, so that agents in different lanes do not edit the same file. Find
a task by its id: `grep -rn "\*\*NB4 " harness/tasks/building-site/`. A new task takes the next free
number and goes in a new file of its own here, with a line in this table.

| File | What |
| --- | --- |
| [research.md](research.md) | the research, the developer, the site (Whinney Ings, east of Garth Road) |
| [layout.md](layout.md) | the scenario and the layout (first, one agent): NB1, NB2 |
| [map.md](map.md) | the map lane: textures, the houses, the site furniture, far off and after dark: NB3, NB4, NB5, NB6 |
| [plant.md](plant.md) | the Blender lane: the plant, the dumper as a vehicle: NB7, NB8 |
| [life.md](life.md) | the core lane: people and the time of day, the job: NB9, NB11 (NB10 dropped) |
| [last.md](last.md) | last: the story round it, the frame and the patrol: NB12, NB13 |

## Tasks

The order matters. NB1 and NB2 go first, one agent. Then three lanes can run in parallel, each
agent in its own worktree and slot:
- the map lane: NB3, NB4, NB5, NB6;
- the Blender lane: NB7, then NB8;
- the core lane: NB9, NB11 (NB10 dropped), which can start on NB2's stubs.
NB12 and NB13 come last. Sizes are an agent's working hours.

**Size.** About 50 to 60 agent hours: roughly 7 agent-days. That is 3 to 4 days with the three
lanes in parallel, and less without the optional plant.

**Goldens that will move** (re-bless with `TILE_GOLDEN=1` and say why in the commit, not in the
test):
- `tex.rs` `every_texture_slot`, for the new textures.
- The landmarks' golden tile `pigeon bank allotments` (-110,343) in `town/places/tests.rs`: its
  ground and far layers if the area's south edge or its stand-in reaches the tile. Also its
  carriageway, pavements and furniture, because the new junction on Garth Road splits Garth
  Road's edge. Lamps and kerb cars are keyed by an edge's ends and middle (`Net::ekey`), so
  those along Garth Road between the Ings Road junction and the next one may move.
- `core/src/app/golden/*.told`, for the dumper, the job, the watchman and any new snapshot
  fields.
- `the green`, `start` and the other street tiles should not move. If they do, find out why
  before re-blessing.

**Risks.**
- **The `unadopted` flag touches every road builder:** carriageway, lines, lamps, kerb cars, and
  the traffic's dead-end rules. Keep it to a flag that switches parts off rather than a new road
  class.
- **The Garth Road junction moves things up the road** (the goldens, above). Check the placement stability
  test and the allotment tile.
- **Performance.** Scaffold and Heras are many small parts. Budget them early (NB13 can run as
  soon as NB4a lands).
- **The story.**
  - Scene 05's chase and the allotments' cut cameras run right past the site.
  - ~~The stopping-place satire~~ **Dropped by the author on 2026-11-30: the site is scenery and ambient life only; no theft, no suspicion, no story.**
- **Brand drift.** Every texture and bake must be checked for an accidental likeness to a real
  builder (colours, a bird, a roofline mark).
- **A weekday is a new concept** outside the story's days (NB9).
- **Bake order.** NB7 and NB8 need the Studio's Blender. `tools/maps` must be re-run after it,
  or a core test fails.

**Open questions for the author.**
1. ~~Which developer, and the estate's name?~~ **Decided 11-27: Harker Properties, Duck Pond
   Meadow.**
2. Does the site change through the story, with plots advancing act by act and Phase 2 started
   by the epilogue, or is it fixed?
3. ~~Is Whinney Ings the families' old fair-time stopping ground? Whether Abraham or the
   Gazette says anything.~~ The council "NO CAMPING · NO HORSES · BY ORDER" sign is in as a
   sign, no boulders (the author, 11-27). **Dropped by the author on 2026-11-30: the site is scenery and ambient life only; no theft, no suspicion, no story.**
4. ~~Mallone's skips on the site.~~ **Dropped by the author on 2026-11-30: the site is scenery and ambient life only; no theft, no suspicion, no story.**
5. Which plant: the two needed (360 and dumper) or the backhoe, telehandler and mixer as well?
   Is the 360 drivable too?
6. Is there a gate onto the Coast Road for plant, or is Garth Road the only way in?
7. Keep a few sheep in a corner of Phase 2 for the joke, or clear them all?
8. Harker's slogan (none is printed on the hoarding yet) is the author's to write. ~~A "Rural
   Living" line over the old stopping ground.~~ **Dropped by the author on 2026-11-30: the site is scenery and ambient life only; no theft, no suspicion, no story.**
