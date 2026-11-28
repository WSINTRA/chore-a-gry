# Phones, tablets and full screen

`executor-wasm/mobile.js` (+ `mobile.css`, `manifest.json`, `icons/`), with small hooks in
`main.js` (`hw.active`, the pause on losing the pointer, PLAY on a phone and its tap
(`mobile.playTap`), the HUD keeping clear of the prompt, the snapshot), `quality.js` (a phone's
preset), `gamepad.js` (the menu's order, `gp.play`) and `beta.js` (the debug info).

## What counts as a phone

A coarse pointer with touch (`(pointer: coarse)`, `maxTouchPoints`) on a small screen: a phone up
to 520 CSS px across the screen's short side, a tablet up to 1100; else a desktop, whatever the
user agent says (it only tells iOS apart). `?mobile=phone|tablet|desktop` says so for a visit.
`body.handheld` (and `body.phone`) mark them for the styles.

- **Render scale.** A handheld screen whose own pixel ratio is over 1.3 is drawn at 1.3 device
  pixels to a CSS pixel (`window.__cagAutoRatio`, read by `webgpu/src/screen.rs` before the
  engine starts): on a Pixel 7 (2.625) about half its native resolution each way, a quarter of
  the pixels. The low preset draws at 0.75 of that (0.98: one device pixel to a CSS pixel,
  915x412 drawn as 892x402). `?dpr=` overrides it; the debug info says what is in use and what
  the canvas really has. Desktops keep the old cap (1, `RATIO`).
- **Preset.** A phone starts on `low` (the one exception to "the game starts on high"); a tablet
  on `high`. The menu's Graphics button and `?quality=` work as everywhere, and a choice is kept.
- **Landscape only.** In play (the menu down), a handheld held upright gets the "Turn your phone
  sideways" screen over everything, and the game is held (`hw.active` is false: the game's clock
  stops, under the harness too) until it is turned. The title screen, the menus and the credits
  may be read upright. In full screen on Android the screen is also locked to landscape
  (`screen.orientation.lock`); where that is refused (most other browsers) the screen above is
  the fallback.
- **No touch controls yet.** A handheld with no controller shows "Connect a controller to play
  (touch controls aren't ready yet)" under PLAY, a note, not a block; it goes once a pad is seen
  (Chrome sees a pad only after one of its buttons is pressed). PLAY tapped on a handheld plays as
  from the pad (`gp.play`: no pointer lock is asked for; Menu pauses).
- **Safe areas.** `viewport-fit=cover` with the HUD's corner blocks, the job panel, the board,
  the fight's bars, the wordbook and the menu kept `env(safe-area-inset-*)` clear of the notch and
  the rounded corners. On a short landscape screen (up to 560 CSS px high) the work board's list
  goes to the top left, down to the map block at most, and scrolls; the frame-time overlay goes
  to the top middle.

## Full screen

On every platform: a video player's button (four corners out; turned in while full screen),
in the top-right corner of the title screen and the pause menu (`#fsmenu`, last in the pad's
order there: up from PLAY), and in play small to the left of the wanted level (`#fsplay`), faded
out 3 s after a touch or a click and back on the next (a key or a pad's button brings it back
only after 3 s with no input, so that it does not stay up through play). Alt+Enter toggles it
anywhere (F11 is the browser's own; the § overlay and F9's dev menu are untouched). It puts the
root element full screen, so the HTML HUD stays. A pad's A on the menu's button is not a gesture
the browser takes: the page then says to tap it or press Alt+Enter (on a phone or tablet it is
not asked at all: the prompt below).

### On a phone or tablet held with a controller

A browser goes full screen, and locks the orientation, only from a real touch, click or key
(a "user activation"); a controller's button is not one, and a click the page sends itself for
the pad's A is not one either. A player who only ever touches the pad therefore never gets full
screen unless the page arranges for one touch to carry it. So, on a phone or tablet whose
browser has the Fullscreen API and which was not opened from the home screen:

- **A tap on PLAY or RESUME** (any tap on the menu that plays) goes full screen and locks
  landscape by that same tap (`mobile.playTap`, called first in main.js's click handler, before
  anything is awaited), unless the player has turned full screen down (left it by the button,
  or dismissed the prompt).
- **"Tap for full screen"** (`#fsask`): a large prompt (about 260x60 CSS px, with a "not now"
  ×) that does not fade. On the title screen and the pause menu it is by the corner button (at
  the bottom on a narrow screen) whenever the page is not full screen; in play it is in the
  middle of the screen, above the crosshair (in a letterboxed cut scene at the very top, in the
  bar), and comes up when the pad's A started the game
  (nothing is asked of the browser then: `fs_requests` stays 0), when full screen was left by
  the browser's own way (Back, a notification: once, until tapped or dismissed), and when the
  browser refused. The HUD's panels keep clear of it (`layoutHud`: toasts and the banner go
  below it, the job panel and the objective give way while it is up). Dismissed, it stays down
  in play; the pause menu offers it again.
- **A refusal is said**, not swallowed: the prompt turns red and reads "The browser refused:
  <the browser's own words>. Tap again", and the debug info keeps it (below).
- **No Fullscreen API on Android** (`document.fullscreenEnabled` false: a browser setting, or
  the page inside a frame without `allow="fullscreen"`): the prompt on the menus reads "No full
  screen here" and a tap says to use the browser's "Add to Home screen" / "Install app".
- **From the home screen**: `manifest.json` (`display: fullscreen`, `orientation: landscape`,
  two icons cut from the title picture) makes "Install app" / "Add to Home screen" on Android
  open the game on the whole screen, in landscape, with no tap at all; the page then shows no
  prompt (`display-mode: fullscreen`). It is a plain static file (a `.json`, so that Nginx's
  stock types serve it) and changes nothing for a desktop tab or the harness.

The debug info's two lines, for a report from a phone:

    Full screen: off, orientation lock refused (NotSupportedError: ...), last refused: TypeError: ...
    Full screen asked: 1 time, last by prompt: refused; fullscreenEnabled true; display-mode browser; top frame; prompt up (refused), raised 1, tapped 1; started from the pad (activation none)

`asked` counts calls of `requestFullscreen`; `last by` is `play` (the tap on PLAY), `prompt`,
`button`, `key` or `pad`, and `ok`, `refused` or `left`; `activation` is what the browser's
`navigator.userActivation` said as the pad's A started the game (`none` or `spent`: the pad
does not count; `active`: it was touched just before).

On a desktop with the pointer locked, going full screen or back by Alt+Enter keeps the game
running: if the browser drops the lock, it is asked for again (`mobile.keepPlaying`, before
main.js would bring up the pause menu), and only if that fails is it the pause menu. Leaving full
screen by the browser's own way (Esc, Back) frees the pointer on a desktop, which is the pause as
Esc always is; with the pad (no lock) it pauses nothing. iOS has no full screen for a page: the
button there says to use Share, Add to Home Screen (the page has the `apple-mobile-web-app-*`
meta), and is hidden when the game is opened from the home screen.

`node phones.mjs [--only pixel7,desktop]` checks, on the page as a player opens it with
`requestFullscreen` spied on: the prompt on the title; a tap on PLAY asks once, on the root
element, and is full screen; the pad's A starts the game and asks nothing, and the prompt is up
in play, large, on no HUD box, and still there 4 s later; a refusal is on the prompt and in the
debug info; a tap on the prompt asks on the root element and is full screen; left by the
browser, the prompt is back; dismissed, it goes; the pause menu offers it again. It also
shoots the title, play, the button awake, the layout
demos (play, talk, cut), a work board, the frame-time overlay, the pause menu and the
turn-sideways screen on an emulated Pixel 7 (full screen 915x412, with the browser's bars
863x360, upright), an iPhone 15 in Safari (no Fullscreen API), a 21:9 phone (960x411), an iPad
Mini and a 1280x720 desktop, with checks -> `out/phones/<device>/`, `out/phones/contact.png`.

## Commands

none: the page's, not the game's. The runners' `#@ device <Playwright device>` line (or
`--device`) emulates a phone or tablet for a scenario; `page key Alt+Enter` toggles full screen.

## Snapshot fields

The page adds these (`mobile.state()`): `mobile_kind` (`phone`, `tablet`, `desktop`),
`mobile_portrait`; `rotate_up` (the turn-sideways screen is up), `rotate_seen` (times it came up),
`rotate_gain` (the most the game clock ran while it was up: 0 when held); `fs_mode` (`api`, `ios`
or `none`), `fs_on`, `fs_awake` (the in-play button shown), `fs_toggles`, `fs_failed` (the last
refusal), `fs_orient` (`locked`, `refused`, `none` or empty), `fs_menu_btn`, `fs_play_btn`
(shown), `fs_overlap` (the HUD boxes the in-play button sits on, or `none`), `fs_ask` (the "Tap
for full screen" prompt is up), `fs_ask_why` (`pad`, `left`, `refused` or empty), `fs_ask_overlap`
(the HUD boxes it sits on, or `none`), `fs_requests` (calls of `requestFullscreen`), `fs_last`
(the last asker and outcome, `play:ok`, `prompt:refused` ...); `pad_note` (the
no-controller note is shown); `render_auto` (the phone ratio, 0 if none), `render_cap` (the cap
in use), `real_dpr`, `canvas_w`, `canvas_h`, `css_w`, `css_h`, `render_scale` (canvas pixels to a
CSS pixel across). Scenario `mobile`.
