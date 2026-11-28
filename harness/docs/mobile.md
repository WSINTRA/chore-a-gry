# Phones, tablets and full screen

`executor-wasm/mobile.js` (+ `mobile.css`), with small hooks in `main.js` (`hw.active`, the pause
on losing the pointer, PLAY on a phone, the snapshot), `quality.js` (a phone's preset),
`gamepad.js` (the menu's order, `gp.play`) and `beta.js` (the debug info).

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
the browser takes: the page then says to tap it or press Alt+Enter.

On a desktop with the pointer locked, going full screen or back by Alt+Enter keeps the game
running: if the browser drops the lock, it is asked for again (`mobile.keepPlaying`, before
main.js would bring up the pause menu), and only if that fails is it the pause menu. Leaving full
screen by the browser's own way (Esc, Back) frees the pointer on a desktop, which is the pause as
Esc always is; with the pad (no lock) it pauses nothing. iOS has no full screen for a page: the
button there says to use Share, Add to Home Screen (the page has the `apple-mobile-web-app-*`
meta), and is hidden when the game is opened from the home screen.

`node phones.mjs [--only pixel7,desktop]` shoots the title, play, the button awake, the layout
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
(shown), `fs_overlap` (the HUD boxes the in-play button sits on, or `none`); `pad_note` (the
no-controller note is shown); `render_auto` (the phone ratio, 0 if none), `render_cap` (the cap
in use), `real_dpr`, `canvas_w`, `canvas_h`, `css_w`, `css_h`, `render_scale` (canvas pixels to a
CSS pixel across). Scenario `mobile`.
