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
turns onto the thing (`act.rs` `act_camera`); it goes back to play's own as he gets up. Space skips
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

The actions are gestures as well (`gesture <cast> examine` in a cut scene plays the body without the
walk-up or what it leaves); `gesture::action` says which.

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
- `core/src/gesture.rs`: the bodies (`examine`, `peer`, `kindle`, `lift`, `setdown`): hand targets
  above the ground (`Body::ground`), the legs as a pose of their own (`Body::legs`), up a step
  (`Body::rise`, `Body::fwd`), what is in the hand (`Body::hold`), the match (`Tab::stick`).
- `core/src/render/people.rs`: the legs and hands set from them, the bale hung from his hands, the
  match; `core/src/render.rs` `sync_rope`: the rope.
- `core/src/act.rs`: where a tether's rope lies and hangs.
- `core/src/animals.rs` (`feed_horses`, `Horse::feed`), `core/src/beasts.rs` (`HorseAnim::feed`):
  a horse at the hay.
- The scenario `story-02-the-green` shoots each action halfway through.
