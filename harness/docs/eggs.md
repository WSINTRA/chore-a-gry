# The eggs: the mushroom, the bag of dust, the man by the yard

Three secrets in the soft clocks' vein, none on the map (`core/src/eggs.rs` and a file each in
`core/src/eggs/`; drawn by `core/src/render/eggs.rs`). Their state is the feature's own, not the
simulation's, and none of it is saved (only "found once", in `fd=`). Scenario `eggs`.

- **The mushroom** (`eggs/mushroom.rs`): a small pale mushroom, its cap a little soft watch face,
  here and there in the woods (`map/src/town/mushrooms.rs`: by hash, the same spots every game,
  about one to every three or four tiles of deep wood). F picks it and every tree is a clock
  tree (silver bark, soft watches for leaves: the atlas `softtrees`, `map/src/tex/softtrees.rs`)
  for `mushroom::LASTS_HOURS` (3) hours of the game's clock, however the clock gets there (a
  night's sleep ends it). The cells' trees change three cells a frame, nearest first; the far
  map's woods one chunk a frame.
- **The bag of dust** (`eggs/genie.rs`): in the south-east corner of the Market Place, at the foot of
  the nearest wall (the brick gable there). F takes it
  and he is the Genie (`person_genie`) until he is flogged or nicked, or a cut scene or a
  conversation takes him. The Genie gets into no car, onto no bike and up on no trap (F there is
  refused: `Genie::refuses`); the farms' tractor and quad he does get up on, and a job can seat
  him. Whenever he is steering anything himself, the heat is the most there is (5, `HEAT x5`) at
  once and is not lost while he steers it (`genie::TOP_HEAT`; raised by `Sim::crime`, so not
  where a scene or `dev noheat` has stood the police down). Up beside a trap's own driver, or
  driven by one of the story's people, he is a passenger and it does not apply. Out of the seat
  the heat is the ordinary heat again and is lost the ordinary way.
- **The man by the yard** (`eggs/yardman.rs`, `person_yardman`): on the pavement by Hartwell's
  Yard. Walked up to (3.4 m, on foot) he says his line (`story/scenes/eggs.txt`, a `barks`
  scene), once a visit. As every line said in passing, it is said only while no story scene is
  under way.

## Commands

| Command | What it does |
| --- | --- |
| `eggs mushroom [dist]` | stand `dist` m (1) south of the nearest mushroom not yet picked, facing it. `eggs soft <hours>`: the clock trees for that many hours of the game's clock (3; 0 ends them now). `eggs bag [dist]`: stand `dist` m (1) from the bag of dust. `eggs genie on\|off`: the Genie, or Ladjo again. `eggs flog`, `eggs nick`: he goes down (FLOGGED) or is arrested (NICKED) now, as in play (`Sim::end_run`). `eggs yard [dist]`: stand `dist` m (6) in front of the man by Hartwell's Yard, facing him |

## Snapshot fields

`eggs_soft` (hours of the game's clock the clock trees have left; 0: the trees are trees),
`eggs_trees` (loaded map cells whose trees are drawn as clock trees now), `eggs_far` (chunks of
the far map whose woods are), `eggs_mush_d` (metres to the nearest mushroom in the tiles round
him, -1 if none or while the trees are soft), `eggs_picked` (mushrooms picked this game),
`eggs_genie` (he is the Genie), `eggs_bag` (the bag lies where it is left), `eggs_bag_d` (metres
to it), `eggs_yard_d` (metres to where the man by the yard stands), `eggs_yard_said` (times he has
said his line).
