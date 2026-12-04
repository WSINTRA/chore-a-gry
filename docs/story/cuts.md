# Cut scenes

Part of the story pipeline's guide, `docs/STORY_PIPELINE.md` (the scene files' syntax is there).

Cut scenes are timelines. Every line starts with its time in seconds:

    cut <id>
      letterbox off                     # (on by default)
      0    shot 6 wide on ladjo from wallend lens 135 height 1.5
      0.8  line n1
      6    shot 4 close on abraham angle 20 lens 85 push 0.5
      6.2  move ladjo to stand [walk|stroll|run]
      7    face ladjo abraham               # turn to face someone or something
      7    face abraham warm                # an expression (performance.md)
      7    pose abraham sit-bale
      7    gesture abraham explain
      7    hand abraham mug left            # a hand pose: left, right or (no word) both
      7    look ladjo ahead                 # whom they look at: a cast member, mark or vehicle, ahead, or auto
      8    sound creak
      8    music <cue> [hold]|stop
      9    fade out 1.5    /    fade in 1.5
      9    title "<big>" "<small>" 4
      9    paper "<headline>" "<standfirst>" 4   # the Skelby Gazette's front page over the picture
      9    gazette 2 6                       # the Gazette's 2nd front page about this run (narrators.md)
      15   answer 2                          # Abraham's answer to it: the line the run chose
      9    do <effects>
      9    drive bus from busin to busstop 7  # a vehicle of the scene, in a straight line
      9    door bus open|shut
      9    ramp box down|up                  # a horsebox's ramp, let down or put up
      10   end

Shots must follow one another from 0 to `end` with no gap. `shot <secs> <framing> on <subject>`:
framings `xclose close mclose medium full wide xwide` set how much of the subject fills the frame;
the subject is a cast member, a mark or a vehicle, or two joined by `+` for a two-shot. Options:
`lens <mm>` (35 mm-equivalent focal length: it sets the field of view, and the camera stands as
far off as the framing needs), `angle <deg>` round the subject from in front of it (90 its left,
180 behind), `height <m>` above the ground, `from <mark>` (the camera stands on a mark and looks
at the subject), and one move over the shot: `push <m>`, `pull <m>`, `pan <deg>`, `rise <m>`.
`line <key>` shows a line of any dialogue of the scene and plays its take. A take is not cut
short by the timeline: give the next line a time after the take has ended (step (a) warns, from
the recorded file's length, when a line would start while the one before is still being said);
a cut that ends while its last take plays holds its last picture until the take is done (up to
four seconds), so the next stage does not talk over it.

A shot's camera must see its subject: where the shot puts it is checked when the shot begins
(a wall or anything built, a vehicle, somebody else or a horse between it and the faces of the
subjects, or the middle of a vehicle or mark), and if it cannot it goes further round the
subject at the shot's own height (20, 40, 60 degrees either way), then a little higher (0.35 m),
then further round (90, 125), and only last well above (0.9 m: at the 2 m of a long-lens
close-up that looks down over the face at the ground behind it), or from a mark steps aside and
up, to the first place that can, and keeps there for the shot (`camera.rs`, `clear_view`). A
shot `on` a thing (a fire, a brazier) with somebody speaking over it should still have the
speaker in the picture: stand its `from` mark so the thing is in front of them. The test
`the_story_cameras_have_their_peoples_heads_in_the_picture` plays 02 to 08 and fails on any shot
or line where the head of whoever a shot is on (or of the speaker, for a shot on a thing or a
conversation's camera) is out of the letterboxed picture, or where a close shot at its framing's
own height looks down on the face by 15 degrees or more.
When a cut scene begins its set is the scene's: the roads within 14 m of where he and the
scene's people stand and of the marks it uses are closed while it plays (as `clear` does), and
the traffic, traps and passers-by on them and anybody else stood about there go. Nobody stands
in a vehicle: a mark under one parked there is a step clear of its side. The loose horses keep
away from the scene's people and from the camera. When it is over the game's camera comes back
on a side of him with room for it.

`drive <vehicle> [from <mark>] to <mark> <secs> [on]` drives one of the scene's vehicles in a
straight line to a mark, there `secs` later: braking evenly to a stop on it, or with `on` at a
steady speed through it (it stops there when the time is up, so end the shot first). Its wheels
turn and it faces the way it goes. `from` puts it on that mark first (across town if need be:
the ground there is made), so a drive that starts a shot can jump it behind the cut; without
it, it goes on from where it is. A shot `on` the vehicle follows it (a tracking shot, at `angle`
round its heading); a shot `from` a mark watches it go by. `door <vehicle> open|shut` swings its
nearside front door (the bus's entrance folds in two). `ramp <vehicle> down|up` lets a
horsebox's ramp down onto the ground behind it or puts it up (over three and a half seconds; the
check refuses it for any other kind). A horse led (`lead`) to a mark in the box, on its ramp or
near the ramp's foot walks round behind the box, lines up on the ramp and goes up it into a free
stall (it waits at the foot while the ramp is up), and one in the box led anywhere comes down it;
so let the ramp down first and put it up once they are in (a box driven off puts its ramp up).
With the effect `board <vehicle>` Ladjo is sat in it beside whoever is
driving, or on a bus in the first seat behind the entrance (a shot `on ladjo` then frames him in his seat; through the window at `angle 90` only on WebGPU, as WebGL's glass is not
clear), and
goes where it is driven; `teleport` gets him out again (a bus keeps its driver). A bus left
standing when the scene ends goes once it is out of sight (`sight.rs`).
