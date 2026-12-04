# Fists

`core/src/boxing.rs`, `core/src/fight.rs`. Part of the harness's reference: `harness/README.md`.

## Commands

| Command | Meaning |
| --- | --- |
| `box spar <brawler\|boxer\|big\|coward\|mixed> [n]` | put `n` men 4 m in front of the player who are after him (fists; `core/src/fight.rs`) |
| `box venue [name]` / `box bout [style] [name]` | stand in the ring of a fair-fight venue (the Fair Field, `behind <pub>`; the nearest without a name) / and start the fight on the bill there (or with a style) |
| `box tune pause scaled\|a\|b` | how long the picture holds on a clean blow with the rule `weight`: by the daze it did (the default), or the sets 3 / 5 / 7 and 4 / 6 / 8 frames (a jab, a heavy punch, a knockdown) |
| `box auto on\|off` / `box edge <f>` | the player fights by himself (walks in, jab, cross, hook, body, guard up for what he sees coming) / what his punches are worth, as a factor |
| `box lock` / `box ko [back\|front\|left\|right]` / `box gun 0\|1` / `box wind <f>` / `box daze <f>` / `box foe wind\|daze\|guard <f>` | square up to the nearest / put the man he is squared up to on the floor (the way a blow would: back off a straight punch, front off a body shot, to his left or right off a hook) / give or take a gun / set his own or his man's wind, head (0 clear .. 1 down) or guard |
| `box foe near [s] [d]` / `box foe block [s]` / `box foe up [s]` / `box foe throw <move>` | (for looking at the moves) the man he is squared up to stood a step in front of him, facing him, throwing nothing and reading nothing for `s` seconds (his feet are his own: he comes to his own distance); with a distance `d`, stood `d` metres off (middle to middle) and held there for the `s` seconds, turning to face him and no more / holding his guard up for `s` seconds / getting up off the floor in `s` seconds / throwing that punch (`jab`, `cross`, `hook`, `body`, `shove`) now, if he is free to (which he throws is else his dice's: `spar-taken` in `harness/animq/suite.mjs`) |
| `box ped [look]` | a passer-by (`ped`'s looks) a step in front of him, facing him, and him squared up to them: somebody who was never in it, to be hit |

## Rules

Rules of the fight that can be turned off to compare (`rule <name> 0`, the page's `?<name>=0`, the
dev menu; `harness/docs/blend.md`), each a task of `harness/tasks/fight.md`:

| Rule | On (the default) | Off |
| --- | --- | --- |
| `aim` (F4) | a punch's hand goes to the man it will land on: his chin, or his lower ribs for a body shot, as he stands and as tall as he is, a fist short of his surface and no further than the arm reaches with the trunk leant in behind it; it follows him up to the punch's moment and stays where it met him; a punch at nobody, or at a man out of its reach or arc, keeps the book's line (`core/src/boxing/aim.rs`). Drawing only: who is hit, when and how hard are the same | the hand goes to the book's fixed point in the thrower's own space |
| `react` (F5) | an opponent takes the player's punch in a moment after it starts (by style, `boxing/tune.rs` `react`: boxer 0.17 to 0.24 s, brawler 0.26 to 0.36, big lad 0.30 to 0.42, coward 0.24 to 0.34; longer tired or rocked) and only then slips it or gets his hands up, so a jab is never answered by sight (a boxer who has seen two in 2 s holds his guard); a man whose turn it is starts no punch from outside the camera's view (he comes round into it) or within 0.5 s of another man's landing (`core/src/boxing/mind.rs`) | if the player's punch is on its way when he next thinks (0.2 to 0.5 s apart), dice decide a slip or a guard at once; view and other men's blows are not asked |
| `tells` (F6) | an opponent's heavy punch (cross, hook, body shot) lands 20 frames after it starts for a boxer, 22 for a brawler, 26 for the big lad (`boxing/tune.rs` `tells`; the coward, a passer-by and the player as the book), the time added all wind-up and the hand's way out as quick, so it can be answered by sight; a man whose punch was slipped is open 0.6 s (0.42 off); a breath out as a heavy one is wound up (by the man's size), a swish for a punch that meets nothing or is slipped, a scuff for each foot stepped back from a blow (`core/src/boxing/tells.rs`; the page's `Sfx`: `effort`, `swish`, `scuff`) | the book's times by the man's pace (0.25 to 0.38 s), 0.42 s open after a slip, none of the three sounds |
| `weight` (F7) | the picture is held on a blow as long as it was hard: a clean one round(2 + daze × 22) frames, 2 to 7 (a jab about 4, a cross 6, a counter hook 7), a knockdown 8, a punch on a guard 1, a guard broken 2 (`box tune pause a\|b\|scaled`: the fixed sets 3 / 5 / 7 and 4 / 6 / 8 for a jab, a heavy punch, a knockdown, or the scaled one); a pad rumbles as long as the hold (`gamepad.js`, the sound `hold`); the fight camera is shaken by a number of its own, added to by a blow and falling 0.8 a second, drawn as its square through smooth noise (`core/src/boxing/weight.rs`); a press of his is kept as much longer as the picture has been held since he was last free (the hold puts off the moment his hand is back, as he sees it: `boxing/buffer.rs`) | 2 / 3 / 4 frames for a jab, a heavy punch, a knockdown, none on a guard; the follow camera's shake |
| `ringcam` (F10) | in a fair fight with one man (a bout, not a story's, nobody else squared up within 8 m) the fight camera stands side-on to the two of them: looking 1.25 rad off the line between them, 2.3 m + 0.6 × their distance apart off their middle (3.0 m at 1.2 m apart), 1.45 m up, so that the gap between them runs across the picture; it keeps to the side it took first (the one the camera was already on) as they circle, going round to the other only when its heading has been blocked by someone for more than a second and the other side is clear, and never turns faster than a quarter turn a second; the mouse still swings it and the onlooker and wall rules stand (of the clear headings round the one wanted it takes the one nearest side-on, not the one nearest where it is) (`core/src/boxing/ring.rs`) | over his right shoulder, 0.75 rad off the line, as in the street |
| `wear` (F13) | a man's wind comes back no higher than a top (`Fighter::wind_top`, 1 fresh), worn by the fight: a body shot taken 0.03 × its power, a punch of his own that met nothing or was slipped a quarter of what it cost him, one blocked an eighth, a knockdown 0.08; never under 0.45; whole again when the bout ends or the street fight is over (`boxing/tune.rs` `wear`). A man rocked past a half of daze punches softer, down to 0.7 at a daze of 1. His bar is as long as his top (the panel's `top`); in a fair fight (not a story's) the other man's bar is gone, his body showing his wind by the tired pose (the panel's `foe` has no `st`) (`core/src/boxing/wear.rs`) | the wind comes back in full whatever the fight has been; a dazed man punches as hard; both bars |
| `ring` (F12) | in a fair fight's round both men are held inside a line 3.5 m from the ring's middle (the onlookers stand at 4.4) by how they may move, never by a set of their place: within 0.7 m of it the part of a man's velocity that goes out is taken off in proportion, all of it at the line and past it (where one going along it is drawn back to it at no more than a tenth of his pace), the player's (his steps on foot; a roll goes through) and the other man's alike; a blow's knock still carries a man through, and the player out past the onlookers' line (4.4 m) for 3 s has walked out (`core/src/boxing/ring.rs` `edge`). The other man uses the ring: himself within 1.2 m of the line he circles round the player toward the middle and starts no punch while he does (1.5 s at the most, then he fights his way out; the time comes back at half the pace away from the edge; knocked past the line he also steps back in at 0.8 of his pace; `box auto` past it walks back to the middle); the player within 1.5 m of it, his drift is to the side that keeps him between the player and the middle (`core/src/boxing/mind.rs` `corner`) | the other man's place is clamped to 3.5 m each step, the player is not held (he has walked out at 6.9 m), the other man's drift is the dice's (a side every 1.2 to 2.8 s) |
| `lunge` (F8) | a punch thrown from further off than its best distance (middle to middle: the jab 1.05 m, the cross 1.02, the hook 0.75, the body shot 0.95; `boxing/tune.rs` `lunge`) has the man who throws it, the player or an opponent, step in behind it to that distance, at most 0.45 m (0.225 tired; none for a shove), along the way he faces, over its way to its moment, following a man who walks off (his feet glide, as under the old push, until task F11 plants them); the punch then counts only to its best distance + 0.10 m (`core/src/boxing/footwork.rs`) | the player is pushed on at 1.3 m/s behind every punch whatever the distance, opponents not at all, and a punch counts to the book's reach + 0.05 m (jab 1.37, cross 1.43, hook 1.19, body 1.25) |
| `glance` (F9) | a punch that counts is worth what where it met the man makes it: in full within 0.12 m short of its best distance (`lunge`'s) and 0.05 m past, falling to 0.55 at the far edge of where it counts (best + 0.10 m); a jab or a cross thrown too close to straighten falls to 0.6 at 0.7 m and closer (a hook and a body shot are at their best close in); 0.6 at most on a man more than 0.6 rad off the thrower's front. Under 0.7 it is a glancing blow: its daze and wind by that worth, the reaction 0.4 of a clean one's with no stagger, stumble or stop, the block's knock for a sound, no hit pause and no shake, `box_last` `jab:glancing` (on him `you-glanced`), counted in `box_landed` and in `box_glanced` (`core/src/boxing/contact.rs` `quality`; `boxing/tune.rs` `glance`) | every punch that counts is clean and in full |
| `neck` (AN18) | a fighter's head, turned by where he looks and a blow's snap together, goes no further off his chest than 75° (the chest's own turn from the blow counted against it; `render/people.rs` `pose_head`, `NECK_TURN`): a cross that lands turns his head with it, not round past his shoulder | the look and the snap summed, however far |
| `buffer` (F3) | a punch, a shove or a slip pressed while he cannot act on it (a punch on its way out or back, a slip, a stagger, a stumble, the moment after a miss) is kept 8 frames (`boxing/tune.rs`, `buffer`) and done on the first step he is free; a later press takes its place; a press made while the picture is held on a blow is kept through the hold (`core/src/boxing/buffer.rs`) | only a punch pressed after the last one's moment follows on, however long before the hand is back; a press in a slip, a stagger or a hold is lost |

## Snapshot fields

Fists (`Boxing::boxing_snapshot`, `core/src/fight.rs`): `fists` (no gun drawn), `box_lock` (squared up),
`box_stance box_stamina box_guard box_daze` (his, 0..1; at 1 of daze he goes down), `box_move` (the
punch he is throwing), `box_block`, `box_last` (what became of the last punch: `jab:clean`,
`cross:blocked`, `hook:slipped`, `body:counter`, `jab:glancing`, `you-hit`, `ko` ...), `box_foes` (men after him and
still in it), `box_turns` (of them, those whose turn it is), `box_foe box_foe_stamina box_foe_guard
box_foe_daze box_foe_dist box_foe_down` (the man he is squared up to: style and state), `box_kos
box_landed box_taken`, `box_wins box_losses` (fair fights), `box_street` (seconds of street fight),
`bout` (`gather round count won lost`, `""` for none), `bout_count`, `bout_result`, `onlookers`, `box_ring_jump` (cm: the most either man's place moved in one step of this bout's round or count beyond what his own step, or the other man's speed and knock, carried him; a set of his place shows here, a man on the floor is not counted; `boxing/ring.rs` `Jumps`).

Readability (`fight.rs`, `boxing.rs`): `box_foe_move` (the punch the man he is squared up to is
throwing) and `box_foe_wind` (how far into the wind-up of a heavy one he is, 0..1: the cross, hook
and body shot each show one for about 0.25 to 0.35 s before they land), `box_hitstop` (frames of
the hit-pause left: a clean jab holds the picture 2 frames, a heavy 3, a knockdown 4; `App::frame`
does not step the world while it lasts, so under `speed` it lasts as much longer),
`box_keys` (this fight shows the key strip: his first, or the first after twenty minutes of play
without one) and `box_keys_shown` (fights it has been shown in; the save keeps it, with the time
since his last fight), `box_story` (a story scene's fight: the page shows no map and only the
fight's bars) and `box_set` (its set piece: a scene's `backdrop`, the viaduct's lit town),
`box_glanced` (of `box_landed`, those that glanced: the rule `glance`).

## How a man takes a punch

`boxing.rs` (`Fighter::take`, `shuffle`, `pose`), `ragdoll/fall.rs`; scenario `hit-reactions`.
Every blow that reaches a man shows in his body on top of whatever he is doing, blended in over
50 ms and out over 250 to 450 ms, as hard as it was (the daze it added) and harder the more tired,
worn and rocked he is, the way it was going in his own frame: a jab snaps the head back; a cross
(from his left) turns head and shoulders to his right and flails the right arm; a hook (from his
right) the same to his left; a body shot folds him with his hands to the belly (and an `oof`); one
on the guard jolts the arms back into his face, the head left where it was. The knock the
simulation gives him (a third of it carried off as it dies away) is walked off on two steps, the
foot nearer where he goes first. A hook, a counter, or two clean ones within 0.55 s make a
stumble: three steps with arms out, 0.42 to 0.65 s in which he can do nothing (`free`), then
the guard back. The thrower's own fist stays on a man it landed on a moment, the shoulder rolling
through (the hit-pause holds it there), and is knocked back off a guard. Somebody who was never in
it covers up where he stands before he runs, or one in three runs with an arm over his head.
A knockdown by fists is a pose and not the ragdoll's physics (`Ragdoll::script`): back onto his
seat and his back off a straight punch, sideways to a knee and onto his hip off a hook, forward
onto his hands and knees off a body shot, carried at least 1.45 m off the man who hit him; the
ragdoll's points follow the pose, so the fight and the count see where he is drawn. In the last
1.2 s of his time down he gets onto a knee with a hand on it, and his `rise` (0.9 s) takes him
from there to his feet. A car or another blow hands him back to the physics.
