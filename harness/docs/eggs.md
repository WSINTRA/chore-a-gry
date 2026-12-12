# The eggs: the mushroom, the bag of dust, the man by the yard, the arcade pair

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
- **The arcade pair** (`eggs/arcade.rs`, drawn by `render/eggs/arcade.rs` and the page's panel
  `arcade`; `person_ben`, `person_whyyou`): win three fair fights on the trot in pubs' yards (the
  `Behind <pub>` venues) and, once the third is settled (the result has stood its 5 s and the
  ring has gone: `Event::BoutSettled`), the yard's light flickers (1.8 s), lightning comes down by
  him with a white flash and thunder, and Ben (red judo gi) and Why You? (white karate gi) are
  stood there. A fair fight lost in a yard ends the run; the Fair Field's, a scene's
  (`Bout::story`) and street fights neither count nor end it. The run is kept with the world and
  not saved. Nothing on the HUD says any of it. Then a fighting game of the arcades: the picture
  side on (`Sim::frame`) to a stage, set under the first strike's flash: the nearest clear lane
  within 9 m of where he stood (level, nothing in the way along it or 0.9 m either side, no
  tree's crown or eave over it, nothing above 1.1 m between it and the camera's side), him put
  on its end facing along it, and the town's passers-by within 15 m of it gone in the flash and,
  while it goes on, as soon as they are out of sight (nobody comes to stand round and watch:
  `Boxing::unwatched`); the two are held to the lane, free along it, and kept 0.7 m off him and
  each other; he is eased back to it; the camera slides along with them and backs off when they
  come its way, and once he is down looks down over him from higher, so that he lies low in the
  picture under the cards; the bars slam in with the names, ROUND 1, FIGHT! (5 s); the fight
  (15 s): the two are the fight's own hostile fighters, his blows on them land and show, but take
  only 2.5% off a bar, and a bar under 90% has its man stand back, smug, while it fills again;
  everybody's daze is held under nothing (`DAZE_HELD`), so the fight's own blows put nobody
  down (the harness's `box_daze` and `box_foe_daze` read -3 meanwhile) (nobody rings the police either: `Boxing::unreported`); Ben throws a ball of light at 3 s
  and 10.5 s from both hands, stepping back off him while he winds it up and holding him off
  with the charge of it, so that it flies at least a couple of metres (6 m/s; it hits if it passes
  within 0.75 m of him), Why You? rushes in and spins a kick at 7 s (its foot where he is: 1 m
  off him, middle to middle) and at the end goes in after him and comes up off the ground in an
  uppercut under his chin (a jump of 0.4 m, and down again) and puts him on the floor
  (`Sim::floor`); K.O. and
  PERFECT! (3.6 s), CONTINUE? and a count from nine (10 s); a second strike and they are gone,
  and he gets up a moment later. Nothing is taken from him. Their lines are barks
  (`story/scenes/arcade.txt`). A scene, his death or a car ends it at once.

## Commands

| Command | What it does |
| --- | --- |
| `eggs mushroom [dist]` | stand `dist` m (1) south of the nearest mushroom not yet picked, facing it. `eggs soft <hours>`: the clock trees for that many hours of the game's clock (3; 0 ends them now). `eggs bag [dist]`: stand `dist` m (1) from the bag of dust. `eggs genie on\|off`: the Genie, or Ladjo again. `eggs flog`, `eggs nick`: he goes down (FLOGGED) or is arrested (NICKED) now, as in play (`Sim::end_run`). `eggs yard [dist]`: stand `dist` m (6) in front of the man by Hartwell's Yard, facing him |
| `eggs arcade streak <n>` | the run of pub fights won on the trot set to `n` (0..2): win one more in a pub's yard (`box venue behind <pub>`, `box bout`) and the pair come once it is settled |
| `eggs arcade fire` / `eggs arcade off` | the pair come now, where he stands (the flicker first) / it is over now, the two gone |

## Snapshot fields

`eggs_soft` (hours of the game's clock the clock trees have left; 0: the trees are trees),
`eggs_trees` (loaded map cells whose trees are drawn as clock trees now), `eggs_far` (chunks of
the far map whose woods are), `eggs_mush_d` (metres to the nearest mushroom in the tiles round
him, -1 if none or while the trees are soft), `eggs_picked` (mushrooms picked this game),
`eggs_genie` (he is the Genie), `eggs_bag` (the bag lies where it is left), `eggs_bag_d` (metres
to it), `eggs_yard_d` (metres to where the man by the yard stands), `eggs_yard_said` (times he has
said his line), `eggs_arcade` (where the arcade pair's set piece is: `idle`, `flicker`, `intro`,
`fight`, `down`, `count`, `gone`), `eggs_streak` (pub fights won on the trot, 0..2),
`eggs_arcade_men` (how many of the two are stood about), `eggs_arcade_me` (his bar, 0..1),
`eggs_arcade_them` (the lower of theirs), `eggs_arcade_ball` (Ben's ball of light is in the air), `eggs_arcade_move` (which of their moves is under way: `ball`, `whirlygig`, `bank`, or empty). Scenario `arcade`.
