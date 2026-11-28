# Actions

Part of the story pipeline's guide, `docs/STORY_PIPELINE.md` (the scene files' syntax is there).

A stage that ends at a place (`go`, `fetch`, `deliver`) can have him do something there when he
arrives, instead of the stage just being ticked off:

    stage tether go tether 3
      text "The {gry|cob}'s tether"
      act examine tether
      then learn gry

`act <action> <mark>`: once the stage's target is reached, the scene takes the controls. He walks
the last step to where the thing is done from (slowing into it), turns square to it, and does it:
a gesture of the whole body, knees and all (`core/src/gesture.rs`), his head on what his hands are
doing rather than where the camera looks. The camera draws in a little from where play had it and
turns onto the thing (`act.rs` `act_camera`), from the side of him play's camera was on; where
there is no room for a camera on that side (the wagon itself, at its door) it goes the least
way round him to where there is (`act_bearing`). When the action is over the picture is handed
back to play's camera (below). Space skips
it (the hint says so): whatever it leaves is left, and he is put where it would have left him. The
stage's `then` follows. `story skip` on the stage leaves what its action leaves too. Snapshot
`story_mode` is `act` while it plays.

| Action | At the mark | What he does | How long | What it leaves |
| --- | --- | --- | --- | --- |
| `examine` | something on the ground; a `tether` prop (below) by its rope's cut end | down on one knee by it, the left hand to his knee; bows and takes it up in his right hand; brings it before his chest and turns it over, the left thumb to the end, head down to it; looks off across the ground a moment; lets it drop and gets up | 4.8 s | nothing |
| `peer` | a wagon's doorway, the mark at the door itself (he starts 1.4 m short of it, at the foot of its steps: put the stage's own mark further out along the steps, so he comes at it straight) | a foot up onto the second tread and up, the other foot to the tread above; a hand on the door frame and the other lower on it; a lean in and a look round inside; down the way he came | 3.8 s | nothing |
| `kindle` | the middle of a hearth (he kneels a metre from it, clear of its stones) | down on one knee; a stick laid with each hand; the matchbox and a match, struck (its flare at his fingers), cupped in both hands down to the kindling; the match let go in; a lower bow and a blow to coax it; back on his heel to watch, and up | 7.4 s | a fire, lit as the kindling catches (3.9 s in): a flicker of small flames and smoke that takes hold over the next six seconds into a camp fire, with its light, its smoke and a crackle close to. **It is kept going from then on**, over the scene's end and a reload: the flag `lit:<scene>:<mark>` (set it, or `unflag` it to put the fire out) |
| `lift` | a `bale` prop (he comes at its long side, from the side he is on) | squats to it, a hand to each string, and up with it (0.95 s in) | 2.1 s | the bale in his arms: held in front by its strings, he walks with it no faster than 1.45 m/s, leaning back against it (`Player::carry`) |
| `setdown` | where the bale is to go (he puts it 0.52 m ahead of him, its length across him) | squats with it, lets go on the ground (1.05 s in), up empty-handed | 2.0 s | a bale on the mark (the scene's, taken away with it); a horse within 5 m of it, tethered or loose, goes to it (a tethered one as far as its tether lets it) and eats, head down in it, now and then lifting its head to chew, until it is gone (`Horse::feed`) |
| `bed` | his varder's doorway (02-the-green's `doorway`: the front of the wagon; he starts 1.4 m out from it, at the foot of the steps) | up the four treads a foot to each (to 1.1 s); from the top one takes both knobs and draws the doors open (they swing on, outwards over the footboard); a step onto the footboard, a leg over the sill and the other, a pace or two in; the doors close behind him (he is not drawn from 3.15 s) | 3.4 s | him in the varder, not drawn, until the scene's `act rise`, its end or a dip (then he is at the foot of the steps) |
| `rise` | the same doorway (he ends 1.7 m out from it, facing away) | no walk up: he is in the varder; the doors open (0.9 s) and he is in the doorway (1.12 s); over the sill, onto the top tread pushing the doors to behind him with the backs of his hands (they swing shut), down the steps and a pace on (3.45 s); a stretch: arms up over his head, back, a roll of the shoulders as they come down, a look up at the sky | 4.75 s | him at the foot of the steps, facing out, the doors shut |

The actions are gestures as well (`gesture <cast> examine` in a cut scene plays the body without the
walk-up or what it leaves); `gesture::action` says which. `bed` and `rise` move the whole figure
over the varder's steps, footboard and sill from where he stands (`Body::fwd`, `Body::rise`, the
measurements in `core/src/varder.rs`, taken from assets/vardo.py), so they are for the foot of his
varder's steps only; wherever they are played the varder's doors swing with them and he is not
drawn while he is inside (`gesture::varder_door`, `gesture::in_varder`, `render/vardergfx.rs`).
The days' bed plays them without a scene (`story/director/bed.rs`, [days.md](days.md)).

## Handing the picture back

When an action or a cut scene is over, play's follow camera has the picture again
(`Director::hand_back` in `story/director/camera.rs`, `Sim::camera_hand_back` in
`sim/camera.rs`). He may have been walked, turned or put somewhere while the story had it, so
the follow camera is first put to its own framing where he now stands, at once: it carries
nothing over of how close in or how high it last followed him, and if on the side of him it is
on it would not have three metres clear behind him, or would have to look down on him from
higher for want of room, it is turned the least, either way round him, to where it has (judged
by the follow camera's own rules, so what counts as room is what it will get). Then:

- after an action the picture is eased from the action's camera to the follow camera over 0.6 s
  (`RETURN`): one move with a start and an end, on the side of him the action's camera was;
  it stops at once if the story takes the camera again (the next stage is a cut scene or a
  conversation);
- after a cut scene it is a cut, as it always was.

Nothing of this touches the follow camera while he walks, runs or drives: it is the same
camera, started from the right place. The tests:
`sim::camera::tests::handed_the_picture_back_the_follow_camera_has_room`, `app::tests::handback`
(02 walked: a second after every action the follow camera is at its own framing, and no jump on
the way), `story::director::tests::after_a_cut_the_games_camera_has_room_behind_him` (08's phone
box); `app::tests::feel::camera_record` writes the follow camera of walking, running and
driving frame by frame, to compare two builds with.

A tethered horse that is away (his cob while it is chored) takes its box in the town with it
(`animals.rs` `tether_boxes`): the follow camera, and his feet, were kept out of a cob that was
not there, at the cut tether in 02.

## The varder's doors

The baked wagon (assets/vardo.py) is an open-lot bow-top: its front is open, the curtains tied
back. The doors are drawn by the renderer, not baked (`render/vardergfx.rs`): a pair of leaves in
the varder's paint (a maroon leaf with a yellow frame, a red panel below, glass above, a brass
knob), each hinged at the inner edge of a wing board and opening outwards over the footboard, with
a planted maroon frame filling the opening either side of them up under the crown board. They are
shut unless `bed` or `rise` is opening them; the lamp behind their glass and in the back window is
the days' (days.md).

## The tether prop

`prop <id> tether at <mark> face <target>`: a length of hemp rope knotted to the ring of his cob's
iron tether stake on The Green, lying in the grass away from the stake towards `face`, its end cut
clean and square (the pale fresh fibres of the cut face, no fraying: cut, not slipped or worn
through). The stake itself is the town's (`town.rs` `horse`, assets/props.py `tether` part
`stake`): put the mark on it, 2.4 m east and 1.6 m south of the cob's own spot (02-the-green's
`tether`). `examine` at it kneels at the rope's end and takes it up in his hand: the rope hangs from
the knot to his hand while he has it (`core/src/act.rs` `rope_points`).

## Where the code is

- `core/src/story/director/act.rs`: the phase (`Phase::Act`): the walk-up, the turn, the gesture's
  clock, its moments (the fire caught, the bale taken up or put down, their sounds), skipping,
  the camera; and the fires kept going (`kept_fires`).
- `core/src/gesture.rs`, `core/src/gesture/varder.rs`: the bodies (`examine`, `peer`, `kindle`,
  `lift`, `setdown`; `bed`, `rise` and when the doors swing): hand targets
  above the ground (`Body::ground`), the legs as a pose of their own (`Body::legs`), up a step
  (`Body::rise`, `Body::fwd`), what is in the hand (`Body::hold`), the match (`Tab::stick`).
- `core/src/render/people.rs`: the legs and hands set from them, the bale hung from his hands, the
  match; `core/src/render.rs` `sync_rope`: the rope.
- `core/src/act.rs`: where a tether's rope lies and hangs. `core/src/varder.rs`: where the
  varder's steps, footboard, sill, doors and windows are.
- `core/src/animals.rs` (`feed_horses`, `Horse::feed`), `core/src/beasts.rs` (`HorseAnim::feed`):
  a horse at the hay.
- The scenario `story-02-the-green` shoots each action halfway through.
