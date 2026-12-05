# The controller

`executor-wasm/gamepad.js` reads a pad through the browser's Gamepad API every frame (an Xbox-style
pad in the "standard" mapping: Chrome gives an Xbox One or Series pad that mapping over USB or
Bluetooth) and hands it to the game through the same `window.hw` calls as the keyboard and mouse:
key bits held and pressed, mouse pixels for the right stick, wheel steps for the bumpers. The game
does not know where its input came from. What the keys cannot give goes through one more call,
`hw.axis(i)` (`core/src/js.rs`, `AXIS_FWD` and `AXIS_STRAFE`), added by `App::frame` to the keys'
-1/0/1 and clamped, so that the keyboard plays exactly as before.

Chrome only lists a pad once one of its buttons has been pressed with the page open.

## A pad that is not standard: setting it up

Some pads report their buttons and sticks at raw indices that are not the W3C standard ones — an
Xbox-style pad over Bluetooth on macOS is the common case, but PlayStation and generic pads do it
too. Read as standard, the wrong things happen: X comes out as Y (a roll), the car drives itself
(a stick axis read as a trigger), the camera leans (a trigger axis read as the right stick), the
d-pad and the stick clicks are dead. The game does not guess these layouts. Instead the player
teaches it the pad once, in **Set up controller** (`executor-wasm/padsetup.js`):

- The button is in the pad settings on the title screen and the pause menu (shown whenever a pad is
  connected), and in the pad's menu order. When a pad connects whose mapping is not "standard" and
  which has no saved setup, a toast says so.
- The wizard asks for each control in turn — the face and shoulder buttons, the triggers, View /
  Menu, the stick clicks, each stick pushed right and up, and the d-pad's four directions. For each
  it watches which raw button or axis answers, and waits for it to be let go. Skip / Back / Cancel
  are there too (Esc cancels); it can be driven by mouse or keyboard as well as the pad.
- The answers are kept as a map by the pad's id in localStorage (`chore-a-gry-padmap-v1`). A
  trigger records its rest and full travel, a stick its axis and sign, the d-pad either four buttons
  or a hat switch's axis and direction values. `normalize` (gamepad.js) reads the map through
  `getPadMap` and puts the pad back to standard. A pad with no map is passed through as it is, so
  nothing is guessed and nothing drives itself. Set it up again any time to overwrite.

`?padraw=1` shows a live readout of the raw indices a pad reports (top left), to see a layout; the
id, the mapping and whether a setup is saved are also in Copy debug info. The stand-in pad can
present a scrambled raw layout (`pad connect bt`); scenario `gamepad-calibrate` opens the wizard
(`pad setup`), answers every prompt, and proves that after: nothing drives itself at rest, X gets in
and out, RT drives, the d-pad goes up and down a board, L3 runs. `pad resetmap` forgets the setup.

## Layout

On foot:

| Pad | Does | Key |
| --- | --- | --- |
| Left stick | walk, analogue: part way over walks him slower (`Steer::push`, `sim/moves.rs`) | W A S D |
| Left stick, clicked (L3) | run; it stays on until the stick comes back to the middle, or L3 again | Shift |
| Right stick | look round (sensitivity and invert on the title screen and the pause menu) | the mouse |
| A | jump; a guard while his hands are up; skips a cut scene | Space |
| B | crouch (and stand); slip while his hands are up | C |
| X | use: in or out of a vehicle, up on the trap, a ring, a shop, the warehouse's doors | F |
| Y | roll the way the stick points; a shove while his hands are up | Z / V |
| RT | fire; the lead hand with the fists | left button |
| LT | aim; the rear hand with the fists | right button |
| LB, RB | the gun before, the gun after; while his hands are up RB is the hook and body-shot modifier | wheel / Shift |
| R3 | square up, stand down | Q |
| D-pad up | the map of Skelby, on and off | M |
| D-pad down | jack the job in (twice) | X |
| D-pad left | put the gun away | G |
| D-pad right | throw a bolt where the camera looks | T |
| View | the map | M |
| Menu | pause | Esc |

In a motor, on the scrambler or the horse and trap:

| Pad | Does | Key |
| --- | --- | --- |
| RT | throttle, analogue (the car's pull and the bike's are in proportion; the trap walks on and trots) | W |
| LT | brake, then reverse, analogue (the trap pulls up and backs) | S |
| Left stick across | steer, analogue (a smaller dead zone and a gentler curve about the middle) | A D |
| A | handbrake; the bike's back-brake slide; the trap held to a walk | Space |
| RB | the bike's wheelie (with RT all the way); the trap's canter | Shift |
| LB | fire | left button |
| X | get out | F |
| D-pad left, right | the radio off and on, the next track | R, N |
| D-pad up, down | the map; jack the job in (twice) | M, X |

Lists: at a work board, the wagon's yard, or a conversation's choices, the d-pad goes up and down
the rows (the focused one is ringed and shows A in place of its number) and A takes it, as its
number key would; on the yard's page B goes back to the work. While a list is up A and B and the
d-pad do nothing else. The title screen and the pause menu: the d-pad (or the stick) goes up and
down PLAY / RESUME, the look speed (left and right change it), invert, rumble, More controls,
the beta's Copy debug info, Credits and Export save, and last the full-screen button in the
corner (`executor-wasm/beta.js`, `mobile.js`: A on it is refused by the browser, which takes only
a tap, a click or a key, and the page says so; not
Feedback, a form to type in (while it is open the pad does nothing but B, which closes it), nor Import save and the reset, which ask by `confirm()`, which a pad
cannot answer); A chooses, B shuts More controls (or the credits, or the debug info's box: up
and down scroll them) or resumes, Menu resumes. The controls listed, the keyboard's and the pad's,
come from one table, `executor-wasm/controls.js` (a row's `pad` field). A pad's button does not count as a click
to the browser, so a game started or resumed from the pad runs without the pointer locked (`hw.active`
asks `gp.playing()`), and if the browser keeps the sound off until a click the page says CLICK ONCE
FOR SOUND. A pad that disconnects in play pauses the game.

Dead zones and curves (`TUNE` in gamepad.js): the sticks have a round dead zone of 0.16 and count
0.95 as all the way; walking is linear past it; steering is across only, a dead zone of 0.1 and a
curve of 1.6; the triggers have 0.06 of slack and are a button past 0.5 (off below 0.33); looking
is squared (fine near the middle) at up to 1300 mouse pixels a second across and 760 up and down
(about 3.1 and 1.5 rad/s), times the look speed (0.3 to 2.5). A stick resting near half way across
does not make a double-tap roll: the game holds a side from past 0.5 and lets go below 0.3
(`Sim::foot_keys`).

## Prompts

While the pad is the device last used (any button, a stick or a trigger moved), `body.pad` is set
and the page shows the pad's buttons: a key cap with a `data-pad` draws that button in its place
(styles.css: A B X Y as letters in coloured circles, the shoulders, triggers, sticks, View and
Menu as grey pills, the d-pad as an arrow in a square); `.k-only` text is the keyboard's and
`.p-only` the pad's (the board's hint, the fight's key strip, the title screen's controls). The
game's own words that name a key (SPACE SKIPS, PRESS X AGAIN, W TROTS) are marked by `gp.words`.
A key pressed or the mouse moved (by a person, not a key the page sends itself) gives the prompts
back to the keyboard.

## Rumble

`vibrationActuator.playEffect('dual-rumble')`, short pulses scaled by the sound's loudness: a
pistol, SMG, shotgun or launcher fired, a blast, a crash, a punch landing or blocked, and being hurt.
Only while the pad is in use, and only if Rumble is on (the title screen and the pause menu; `?rumble=0`
turns it off). The look speed, invert and rumble are kept in the browser (`chore-a-gry-pad-v1`).

## Checking it on a real pad

On a MacBook in Chrome with an Xbox One S pad:

1. Pair it: hold the pad's pairing button (on its top edge, beside the charging port) until the
   logo flashes fast; on the Mac, System Settings, Bluetooth, choose it. Or plug it in by USB.
2. Open the game in Chrome (`node hw.mjs serve 4173`, http://127.0.0.1:4173), wait for CLICK TO
   PLAY, then press A once: the title screen's controls turn into the pad's and PLAY shows A.
   Move the d-pad: the yellow ring goes down to More controls, the look speed, invert and rumble.
   Press A on PLAY.
3. If there is no sound, click once anywhere.
4. Walk with the left stick a little and all the way (slower, then a walk); click it to run;
   look round with the right stick (try the look speed in the pause menu); A jumps, B crouches, Y rolls.
5. At the hatch on Garth Road the prompt shows a blue X: press X. RT gently and all the way, LT
   to brake and reverse, the stick to steer, A for the handbrake, d-pad left and right for the
   radio, X to get out.
6. At the wagon's board (gold on the map; View or d-pad up opens it), the d-pad and A choose
   work; on the yard's page B goes back.
7. Menu pauses: RESUME with A. Touch a key: the prompts go back to F and the number keys.
8. Fire a gun (RT) or crash a car: the pad should rumble (Chrome on a Mac may not rumble a
   Bluetooth pad; over USB it should). Rumble: off in the menu stops it.

## Commands

none: the stand-in pad is the runner's step `pad` (below), not a game command.

## Steps

| Step | Meaning |
| --- | --- |
| `pad connect [bt]\|disconnect` | the stand-in pad (`hwTest.pad`: `navigator.getGamepads` gives it) comes or goes, with its event; `bt` gives it a scrambled raw layout (not the standard one) |
| `pad setup` | opens the Set up controller wizard (`padsetup.js`) for the connected pad |
| `pad resetmap` | forgets the saved setup for the connected pad |
| `pad <button> down\|up` | hold or let go a button: `a b x y lb rb lt rt view start l3 r3 up down left right` |
| `pad tap <button>` | a press (held for three looks at the pad) |
| `pad hold <b+b> <s>` | hold buttons for a time |
| `pad stick left\|right <x> <y> [s]` | a stick, -1..1 (y down is +); with `s`, back to the middle after that long |
| `pad trigger lt\|rt <0..1> [s]` | a trigger, analogue |
| `pad release` | everything let go |

Scenario `gamepad`: walking part way and all the way, looking round, the prompt's X, into a car,
driven on the right trigger and the stick, braked on the left, out, the keyboard taking the prompt
back, a board's list on the d-pad and A, the pause menu, rumble from a shot. Under the harness the
game's clock runs on while the pause menu is up (as it does for the keyboard's), so the steps can wait.
Scenario `gamepad-calibrate`: a scrambled raw pad, the Set up controller wizard answered control by
control, then no phantom throttle, X in and out, RT drives, the d-pad on a board, L3 runs.

## Snapshot fields

The page adds these (`gp.state()`), not the game: `pad_connected`, `pad_id`, `pad_mapping`,
`pad_remap` (a saved controller setup is being applied), `pad_setup` (the wizard is open),
`pad_setup_step` / `pad_setup_total` (the wizard's progress), `pad_last` (`pad` or `keys`: which the prompts are for), `pad_playing` (started from the pad),
`pad_fwd` and `pad_strafe` (the axes handed to the game), `pad_list` (`work`, `choices`, `menu` or
none) and `pad_focus` (the row, or the menu item's id: `go`, `more`, `padlook` ...), `pad_prompt`
(the button or key the use prompt shows), `pad_hint` (the board's hint as shown), `pad_rumble`
(the setting), `pad_rumbles` (pulses played), `pad_look` (the look speed), `menu_open`, `more_open`;
and from `quality.js` the graphics preset: `quality` (`low`, `medium`, `high`), `quality_boot` (the
one the page started on) and `quality_reload` (the water and wet roads wait for a reload). On the
menu's Graphics button (`quality`) left lowers the preset, right raises it and A steps it down.
