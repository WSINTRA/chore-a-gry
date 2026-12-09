// Chore-A-Gry - the controller: an Xbox-style pad through the browser's Gamepad API ("standard"
// mapping), read every frame and handed to the game through the same window.hw calls as the
// keyboard and mouse (main.js adds what `gp` gives to the keys, the pressed keys, the mouse and
// the wheel), plus the two analogue axes the keys have no part in (`hw.axis`, core/src/js.rs: on
// foot the left stick; in a vehicle the triggers and the steering). Also here: which device was
// used last (`body.pad`: the prompts show the pad's buttons, styles.css "the controller's
// glyphs"), the title screen, the pause menu, a work board's list and a conversation's choices
// with the d-pad and A / B, the settings (look speed, invert, rumble) and rumble. The layout is
// written down in harness/docs/pad.md; the harness drives a stand-in pad (`hwTest.pad`, the
// scenario step `pad`).

import * as quality from './quality.js'
import { getPadMap, isOpen as padSetupOpen, openSetup, setupState, clearPadMap } from './padsetup.js'

// the standard mapping's buttons
const BTN = { a: 0, b: 1, x: 2, y: 3, lb: 4, rb: 5, lt: 6, rt: 7, view: 8, start: 9, l3: 10, r3: 11, up: 12, down: 13, left: 14, right: 15 }
const NAMES = Object.keys(BTN)

// dead zones and response curves
const TUNE = {
  // the sticks: a round dead zone, and how far over counts as all the way
  dead: 0.16, outer: 0.95,
  // steering: across only, a smaller dead zone and a curve that is gentle about the middle
  steerDead: 0.1, steerCurve: 1.6,
  // the triggers: a little slack at the top; as buttons (fire, aim) on past half, off below a third
  trigDead: 0.06, trigOn: 0.5, trigOff: 0.33,
  // looking round: mouse pixels a second all the way over (the game turns 0.0024 rad a pixel
  // across, 0.002 up and down: about 3.1 and 1.5 rad/s), squared so small moves are fine
  lookX: 1300, lookY: 760, lookCurve: 2,
  // a held d-pad or stick in a menu: the first repeat, then every
  repeat: [0.4, 0.13],
}

const SETTINGS_KEY = 'chore-a-gry-pad-v1'
const settings = { look: 1, invert: false, rumble: true }
try { Object.assign(settings, JSON.parse(localStorage.getItem(SETTINGS_KEY) || '{}')) } catch (e) { /* none saved */ }
if (new URLSearchParams(location.search).get('rumble') === '0') settings.rumble = false
const saveSettings = () => { try { localStorage.setItem(SETTINGS_KEY, JSON.stringify(settings)) } catch (e) { /* private mode */ } }

const params = new URLSearchParams(location.search)

// ------------------------------------------------------------------ a pad that is not standard
// Some pads report their buttons and sticks at raw indices that are not the standard ones (an
// Xbox-style pad over Bluetooth on macOS, a PlayStation or generic pad). The player teaches the
// game such a pad once in "Set up controller" (padsetup.js); the learned map is kept by the pad's
// id. normalize puts a mapped pad back to standard; a pad with no map is passed through as it is,
// so nothing is guessed and nothing drives itself. ?padraw=1 shows the raw indices a pad reports.
function applyMap(g, m) {
  const ob = g.buttons, oa = g.axes
  const cap = (p, v) => ({ pressed: p, touched: p, value: v })
  const rb = (i) => (i === undefined || i === null ? cap(false, 0) : (ob[i] || cap(false, 0)))
  const trig = (t) => {
    if (!t) return cap(false, 0)
    if (t.button !== undefined) { const b = rb(t.button); return cap(b.value > 0.1, b.value) }
    const v = oa[t.axis] ?? t.rest
    const k = Math.max(0, Math.min(1, (v - t.rest) / ((t.full - t.rest) || 1)))
    return cap(k > 0.1, k)
  }
  const axis = (s) => (s && oa[s.axis] !== undefined ? oa[s.axis] * s.sign : 0)
  const dp = { up: false, down: false, left: false, right: false }
  if (m.hat) {
    const v = oa[m.hat.axis]
    const near = (t) => t !== undefined && Math.abs(v - t) < 0.12
    dp.up = near(m.hat.up); dp.down = near(m.hat.down); dp.left = near(m.hat.left); dp.right = near(m.hat.right)
  } else if (m.dpad) {
    dp.up = rb(m.dpad.up).pressed; dp.down = rb(m.dpad.down).pressed; dp.left = rb(m.dpad.left).pressed; dp.right = rb(m.dpad.right).pressed
  }
  const on = (x) => cap(x, x ? 1 : 0)
  return {
    id: g.id, index: g.index, connected: g.connected, timestamp: g.timestamp, mapping: 'standard',
    vibrationActuator: g.vibrationActuator, hapticActuators: g.hapticActuators,
    buttons: [
      rb(m.buttons.a), rb(m.buttons.b), rb(m.buttons.x), rb(m.buttons.y),
      rb(m.buttons.lb), rb(m.buttons.rb), trig(m.triggers.lt), trig(m.triggers.rt),
      rb(m.buttons.view), rb(m.buttons.start), rb(m.buttons.l3), rb(m.buttons.r3),
      on(dp.up), on(dp.down), on(dp.left), on(dp.right), cap(false, 0),
    ],
    axes: [axis(m.sticks.lx), axis(m.sticks.ly), axis(m.sticks.rx), axis(m.sticks.ry)],
  }
}
function normalize(g) {
  if (!g) return g
  const m = getPadMap(g.id)
  return m ? applyMap(g, m) : g
}
// ?padraw=1: a live readout of the raw indices, to see a layout that is not set up
let rawEl = null
function padRaw() {
  if (params.get('padraw') !== '1') return
  if (!rawEl) { rawEl = document.createElement('div'); rawEl.id = 'padraw'; document.body.append(rawEl) }
  const g = current()
  if (!g) { rawEl.textContent = 'no pad'; return }
  const btns = g.buttons.map((b, i) => (b.pressed ? i : -1)).filter((i) => i >= 0)
  const axes = g.axes.map((v, i) => (Math.abs(v) > 0.05 ? i + ':' + v.toFixed(2) : '')).filter(Boolean)
  rawEl.textContent = g.id + '\nmapping ' + (g.mapping || '(none)') + ' · set up ' + (getPadMap(g.id) ? 'yes' : 'no') + '\nbuttons [' + btns.join(' ') + ']  axes [' + axes.join(' ') + ']'
}

const $ = (id) => document.getElementById(id)
const shown = (e) => !!e && e.checkVisibility() && e.getBoundingClientRect().width > 1

// a stick's two axes through the round dead zone: [x, y, how far over 0..1]
function radial(x, y, curve = 1) {
  const m = Math.hypot(x, y)
  if (m < TUNE.dead) return [0, 0, 0]
  const k = Math.pow(Math.min(1, (m - TUNE.dead) / (TUNE.outer - TUNE.dead)), curve)
  return [(x / m) * k, (y / m) * k, k]
}
const axial = (v, dead, curve) => { const a = Math.abs(v); return a < dead ? 0 : Math.sign(v) * Math.pow(Math.min(1, (a - dead) / (TUNE.outer - dead)), curve) }
const trigger = (v) => (v < TUNE.trigDead ? 0 : Math.min(1, (v - TUNE.trigDead) / (0.98 - TUNE.trigDead)))

const pad = {
  index: -1, id: '', mapping: '', connected: false,
  // the device used last: 'keys' (the keyboard or the mouse) or 'pad'
  last: 'keys',
  // what was held at the last look, by button name
  held: new Set(),
  // what goes to the game: key bits held, pressed since the game last asked, wheel steps, axes
  keys: 0, pressed: 0, wheel: 0, fwd: 0, strafe: 0, rx: 0, ry: 0,
  // the left stick clicked to run, until it comes back to the middle
  sprint: false, rtOn: false, ltOn: false,
  // started or resumed from the pad (no pointer lock): the game runs while the menu is down
  playing: false,
  // the list being chosen from ('work', 'choices', 'menu' or '') and the focused row or item
  list: '', focus: 0, listKey: '', menuFocus: 0,
  // a held direction in a menu, for repeats
  rep: { dir: 0, t: 0 },
  lookT: 0, rumbles: 0,
}
let ctx = { BITS: {}, TEST: false, fixed: () => false, started: () => false, sfxInit: () => {}, audio: () => null }

function setLast(d) {
  if (pad.last === d) return
  pad.last = d
  document.body.classList.toggle('pad', d === 'pad')
  labelGo()
}

// ------------------------------------------------------------------ reading the pad
// (Chrome lists a pad only once one of its buttons has been pressed on the page)
function current() {
  const list = navigator.getGamepads ? navigator.getGamepads() : []
  let g = pad.index >= 0 ? list[pad.index] : null
  if (!g || !g.connected) g = [...list].find((p) => p && p.connected) || null
  if (g) { pad.index = g.index; pad.id = g.id; pad.mapping = g.mapping; pad.connected = true }
  return g
}

function zero() {
  pad.keys = 0; pad.fwd = 0; pad.strafe = 0; pad.rx = 0; pad.ry = 0; pad.sprint = false
}

// One look at the pad: called every animation frame and again as the game reads its keys, so a
// press is never missed and the game sees the pad as it is that frame
function poll() {
  const raw = current()
  stub.afterRead()
  if (!raw) { zero(); pad.held = new Set(); return }
  const g = normalize(raw)
  const b = (i) => g.buttons[i] || { pressed: false, value: 0 }
  const lt = trigger(b(BTN.lt).value), rt = trigger(b(BTN.rt).value)
  pad.ltOn = lt > (pad.ltOn ? TUNE.trigOff : TUNE.trigOn)
  pad.rtOn = rt > (pad.rtOn ? TUNE.trigOff : TUNE.trigOn)
  const now = new Set(NAMES.filter((n) => n !== 'lt' && n !== 'rt' && b(BTN[n]).pressed))
  if (pad.ltOn) now.add('lt')
  if (pad.rtOn) now.add('rt')
  const ls = radial(g.axes[0] || 0, g.axes[1] || 0)
  const rs = radial(g.axes[2] || 0, g.axes[3] || 0, TUNE.lookCurve)
  if (now.size || ls[2] > 0 || rs[2] > 0 || lt > 0.05 || rt > 0.05) setLast('pad')
  const hit = (n) => now.has(n) && !pad.held.has(n)
  const down = (n) => now.has(n)
  // the dev menu (dev.js, only with ?dev=1): both sticks clicked together open and close it;
  // while it is up the d-pad or the stick, A and B are its, as they are the pause menu's
  const dev = window.__devMenu
  if (dev && down('l3') && down('r3') && (hit('l3') || hit('r3'))) { dev.toggle('pad'); zero(); pad.sprint = false; pad.held = now; return }
  if (dev && dev.isOpen()) { zero(); devMenu(dev, hit, down, ls) }
  else if (padSetupOpen()) { zero() }
  // the feedback form (feedback.js): written on a keyboard; the pad does nothing there but B, which closes it
  else if (window.__feedback && window.__feedback.isOpen()) { zero(); if (hit('b')) window.__feedback.close() }
  else if (menuOpen()) { zero(); menu(hit, down, ls) }
  else if (ctx.started()) game(hit, down, ls, rs, lt, rt, g)
  else zero()
  pad.held = now
}

// ------------------------------------------------------------------ in play
// A synthetic key for what the page itself does with a key (M the map, R and N the radio)
const key = (code) => dispatchEvent(new KeyboardEvent('keydown', { code }))

function game(hit, down, ls, rs, lt, rt, g) {
  const bit = (n) => ctx.BITS[n] || 0
  const hud = window.__hwState || {}
  const inCar = !!hud.in_car
  // his hands are up (squared up, a punch just thrown, somebody coming for him): the fight's buttons
  const up = !!(window.__hwFight && window.__hwFight.on)
  const list = openList()
  let k = 0
  if (list) listInput(list, hit)
  else pad.list = ''
  if (inCar) {
    // a motor, the bike or the trap: the triggers are the pedals, the stick steers
    if (down('a') && !list) k |= bit('space') // handbrake; the bike's back-brake slide; the trap pulled to a walk
    if (down('rb')) k |= bit('shift') // the bike's wheelie (with RT all the way); the trap's canter
    if (down('lb')) k |= bit('fire')
    if (down('x')) k |= bit('f')
    if (hit('left')) key('KeyR')
    if (hit('right')) key('KeyN')
    if (hit('up') && !list) key('KeyM')
    if (down('down') && !list) k |= bit('x')
    pad.fwd = rt - lt
    pad.strafe = axial(g.axes[0] || 0, TUNE.steerDead, TUNE.steerCurve)
    pad.sprint = false
  } else {
    if (!list) {
      if (down('a')) k |= bit('space')
      if (down('b')) k |= bit('c')
      if (hit('up')) key('KeyM')
      if (down('down')) k |= bit('x')
    }
    if (down('x')) k |= bit('f')
    if (down('y')) k |= up ? bit('v') : bit('z')
    if (down('rt')) k |= bit('fire')
    if (down('lt')) k |= bit('alt')
    if (hit('lb')) pad.wheel -= 1
    if (up) { if (down('rb')) k |= bit('shift') } else if (hit('rb')) pad.wheel += 1
    if (hit('l3')) pad.sprint = !pad.sprint
    if (ls[2] < 0.2) pad.sprint = false
    if (pad.sprint) k |= bit('shift')
    if (down('r3')) k |= bit('q')
    if (down('left')) k |= bit('g')
    if (down('right')) k |= bit('t')
    pad.fwd = -ls[1]
    pad.strafe = ls[0]
  }
  pad.rx = rs[0]; pad.ry = rs[1] * (settings.invert ? -1 : 1)
  if (hit('view')) key('KeyM')
  pad.pressed |= k & ~pad.keys
  pad.keys = k
  if (hit('start')) pause()
}

// A work board's list or a conversation's choices on the screen: { kind, items, el }
function openList() {
  const ch = $('choices')
  if (shown(ch) && ch.children.length) return { kind: 'choices', el: ch, items: [...ch.children] }
  const w = $('work')
  if (shown(w)) { const ol = w.querySelector('ol'); if (ol && ol.children.length) return { kind: 'work', el: w, items: [...ol.children] } }
  return null
}
const choosable = (li) => !li.classList.contains('gap')

// up and down the list on the d-pad, A takes the focused row (as its number key would), B on the
// yard's page goes back to the work
function listInput(list, hit) {
  const key = list.kind + ':' + list.items.map((li) => li.textContent).join('|')
  if (pad.listKey !== key || pad.list !== list.kind) {
    pad.listKey = key; pad.list = list.kind
    pad.focus = Math.max(0, list.items.findIndex(choosable))
  }
  const step = (d) => {
    for (let i = pad.focus + d; i >= 0 && i < list.items.length; i += d) if (choosable(list.items[i])) { pad.focus = i; return }
  }
  if (hit('up')) step(-1)
  if (hit('down')) step(1)
  const pick = (i) => { const b = ctx.BITS[String(i + 1)]; if (b) pad.pressed |= b }
  if (hit('a')) pick(pad.focus)
  if (hit('b') && list.kind === 'work' && list.el.classList.contains('yard')) {
    const back = list.items.findIndex((li) => /back/i.test(li.textContent))
    if (back >= 0) pick(back)
  }
}

// the focused row shows the A button in place of its number (only while the pad is in use)
function decorate() {
  const list = openList()
  for (const id of ['choices', 'work']) {
    const ol = id === 'work' ? $('work').querySelector('ol') : $('choices')
    if (!ol) continue
    ;[...ol.children].forEach((li, i) => {
      const on = !!list && list.el.contains(li) && pad.list === list.kind && i === pad.focus
      if (li.classList.contains('pfocus') !== on) li.classList.toggle('pfocus', on)
      const k = li.querySelector('kbd')
      if (k && k.dataset.pad !== (on ? 'A' : '')) k.dataset.pad = on ? 'A' : ''
    })
  }
}

// ------------------------------------------------------------------ the title screen and the pause menu
const menuOpen = () => { const m = $('menu'); return !!m && m.style.display !== 'none' && getComputedStyle(m).display !== 'none' }
// (in the order they are on the page, so that down goes down)
// (with the graphics preset, quality.js, and the beta's row, beta.js: the credits, debug info and
// Export save. Not Feedback, a form to type in,
// nor Import save and the reset, which ask by confirm())
// (and last, the full-screen button in the corner, mobile.js: up from PLAY)
const menuItems = () => ['go', 'newgame', 'moresum', 'padlook', 'padinvert', 'padrumble', 'padsetupbtn', 'quality', 'hints', 'stats', 'bcopy', 'bcredits', 'bexport', 'fsmenu'].map((id) => (id === 'moresum' ? $('more') && $('more').querySelector('summary') : $(id))).filter(shown)
  .sort((a, b) => (a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING ? -1 : 1))

function menu(hit, down, ls) {
  pad.list = 'menu'
  // a panel over the menu (beta.js: the credits, debug info to copy): up and down scroll it, A or
  // B closes it
  const bp = $('bpanel')
  if (bp) {
    const d = down('up') || ls[1] < -0.6 ? -1 : down('down') || ls[1] > 0.6 ? 1 : 0
    const box = bp.querySelector('.bbox')
    if (d && box) box.scrollTop += d * 14
    if (hit('a') || hit('b')) bp.remove()
    return
  }
  const items = menuItems()
  if (!items.length) return
  pad.menuFocus = Math.min(pad.menuFocus, items.length - 1)
  // the d-pad or the stick, up and down (held: repeats), left and right on the look speed
  const dir = down('up') || ls[1] < -0.6 ? -1 : down('down') || ls[1] > 0.6 ? 1 : 0
  const side = hit('left') ? -1 : hit('right') ? 1 : 0
  const t = performance.now() / 1000
  if (dir !== pad.rep.dir) { pad.rep = { dir, t: t + TUNE.repeat[0] }; if (dir) pad.menuFocus = (pad.menuFocus + dir + items.length) % items.length }
  else if (dir && t >= pad.rep.t) { pad.rep.t = t + TUNE.repeat[1]; pad.menuFocus = (pad.menuFocus + dir + items.length) % items.length }
  const el = items[pad.menuFocus]
  for (const e of items) e.classList.toggle('pfocus', e === el)
  if (side && el.id === 'padlook') { el.value = String(Math.round((Number(el.value) + side * 0.1) * 10) / 10); el.dispatchEvent(new Event('input')) }
  // the graphics preset (quality.js): left lowers it, right raises it, A steps it down
  if (side && el.id === 'quality') quality.step(side)
  if (hit('a')) {
    if (el.id === 'go') resume()
    else if (el.tagName === 'SUMMARY') { const d = el.parentElement; d.open = !d.open }
    else if (el.id !== 'padlook') el.click()
  }
  if (hit('b')) {
    const more = $('more')
    if (more && more.open) more.open = false
    else if (ctx.started()) resume()
  }
  if (hit('start') && ctx.started()) resume()
}

// The dev menu (dev.js): up and down (held: repeats) and left and right go through its buttons
// in order, A presses the one focused, B or Menu closes it
function devMenu(dev, hit, down, ls) {
  pad.list = 'dev'
  const items = dev.items()
  if (!items.length) return
  let i = items.findIndex((e) => e.classList.contains('pfocus'))
  const dir = down('up') || ls[1] < -0.6 ? -1 : down('down') || ls[1] > 0.6 ? 1 : 0
  const side = hit('left') ? -1 : hit('right') ? 1 : 0
  const t = performance.now() / 1000
  let step = side
  if (dir !== pad.rep.dir) { pad.rep = { dir, t: t + TUNE.repeat[0] }; step = step || dir }
  else if (dir && t >= pad.rep.t) { pad.rep.t = t + TUNE.repeat[1]; step = dir }
  if (i < 0) i = Math.max(0, items.indexOf(document.activeElement))
  else if (step) i = (i + step + items.length) % items.length
  const el = items[i]
  for (const e of items) if (e !== el && e.classList.contains('pfocus')) e.classList.remove('pfocus')
  if (!el.classList.contains('pfocus')) { el.classList.add('pfocus'); el.scrollIntoView({ block: 'nearest' }); dev.focused(el) }
  if (hit('a')) { if (el.tagName === 'INPUT') el.focus(); else el.click() }
  if (hit('b') || hit('start')) dev.close()
}

// PLAY or RESUME from the pad: no pointer lock (a pad's button does not count as a click to the
// browser), the game runs while the menu is down (`playing`)
function resume() {
  const go = $('go')
  if (!go || /LOADING|FAILED|WEBGPU/.test(go.textContent)) return
  pad.playing = true
  pad.menuFocus = 0
  ctx.sfxInit()
  if (!ctx.started()) go.click() // main.js start(): the menu goes once the game is up
  else { $('menu').style.display = 'none'; $('menu').classList.remove('pause') }
  // (the browser may not let sound start from a pad's button: say so)
  if (!ctx.TEST) setTimeout(() => { const a = ctx.audio(); if (a && a.state === 'suspended' && window.hw) window.hw.toast('CLICK ONCE FOR SOUND') }, 600)
}

// Menu (Start): pause. With the pointer locked (started by a click) letting it go brings the
// menu up (main.js); otherwise it is brought up here as main.js would
function pause() {
  pad.playing = false
  zero(); pad.pressed = 0
  if (document.pointerLockElement) { document.exitPointerLock(); return }
  const m = $('menu')
  m.classList.add('pause'); m.style.display = 'flex'
  $('go').textContent = 'CLICK TO RESUME'
  labelGo()
}

// the menu's button says PRESS A ... while the pad is in use, CLICK TO ... otherwise
function labelGo() {
  const go = $('go')
  if (!go) return
  const t = go.textContent
  if (pad.last === 'pad' && /^CLICK TO (PLAY|RESUME)$/.test(t)) go.textContent = t.slice(9)
  else if (pad.last !== 'pad' && /^(PLAY|RESUME)$/.test(t)) go.textContent = 'CLICK TO ' + t
}

// ------------------------------------------------------------------ rumble
// Short pulses for gunfire, crashes, blasts, punches and being hurt, while the pad is in use and
// rumble is on (the title screen's setting; `?rumble=0`). A pad that cannot rumble is left alone.
const RUMBLE = { pistol: [0.3, 0.5, 70], smg: [0.18, 0.4, 45], shotgun: [0.75, 0.8, 140], launcher: [0.8, 0.5, 220], boom: [1, 0.7, 450], crash: [0.8, 0.6, 260], punch: [0.35, 0.55, 90], block: [0.15, 0.3, 60] }
function rumble(strong, weak, ms) {
  if (!settings.rumble || pad.last !== 'pad') return
  const g = current(), act = g && g.vibrationActuator
  if (!act || !act.playEffect) return
  try { const p = act.playEffect('dual-rumble', { startDelay: 0, duration: ms, strongMagnitude: Math.min(1, strong), weakMagnitude: Math.min(1, weak) }); if (p && p.catch) p.catch(() => {}) } catch (e) { return }
  pad.rumbles++
}

// ------------------------------------------------------------------ prompts
// The game's own words that name a key, with that key marked so that the pad's button shows in
// its place (styles.css: a `kbd.kw` reads as the plain word on the keyboard)
const WORDS = [
  [/\bPRESS X AGAIN\b/g, 'PRESS <kbd class="kw" data-pad="↓">X</kbd> AGAIN'],
  [/\bW TROTS\b/g, '<kbd class="kw" data-pad="RT">W</kbd> TROTS'],
  [/\bSPACE\b/g, '<kbd class="kw" data-pad="A">SPACE</kbd>'],
  // a conversation's next line (story/director.rs `ui`'s hint)
  [/\bF: NEXT\b/g, '<kbd class="kw" data-pad="X">F</kbd>: NEXT'],
  // a control told the first time it is needed (core/src/firsts.rs)
  [/\bM SHOWS\b/g, '<kbd class="kw" data-pad="↑">M</kbd> SHOWS'],
  [/\bSHIFT RUNS\b/g, '<kbd class="kw" data-pad="L3">SHIFT</kbd> RUNS'],
  [/\bTHE MOUSE LOOKS\b/g, 'THE <kbd class="kw" data-pad="RS">MOUSE</kbd> LOOKS'],
]
const esc = (s) => String(s).replace(/[&<>]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' }[c]))

// ------------------------------------------------------------------ the harness's stand-in pad
// `hwTest.pad(op, ...)`: navigator.getGamepads gives a pad whose buttons and sticks the scenario
// sets (`pad` steps, harness/lib/steps.mjs). A tap holds a button for three looks. `connect bt`
// gives the pad the raw GIP Bluetooth layout (normalize must put it back to standard); the steps
// still name the standard buttons, and the stub writes them at the raw indices.
const BT_BTN = { a: 0, b: 1, x: 3, y: 4, lb: 6, rb: 7, view: 10, start: 11, l3: 13, r3: 14 }
const BT_HAT = { up: -1, down: 0.143, left: 0.714, right: -0.429 }
const stub = {
  pad: null, taps: new Map(), layout: 'standard',
  make() {
    const rumble = { type: 'dual-rumble', playEffect: () => Promise.resolve('complete'), reset: () => Promise.resolve('complete') }
    if (this.layout === 'bt') {
      return {
        id: 'Xbox Wireless Controller (Vendor: 045e Product: 02fd)', index: 0, connected: true, mapping: '', timestamp: 0,
        axes: [0, 0, 0, -1, -1, 0, 0, 0, 0, 1], buttons: Array.from({ length: 16 }, () => ({ pressed: false, touched: false, value: 0 })),
        vibrationActuator: rumble,
      }
    }
    return {
      id: 'Harness pad (STANDARD GAMEPAD)', index: 0, connected: true, mapping: 'standard', timestamp: 0,
      axes: [0, 0, 0, 0], buttons: NAMES.map(() => ({ pressed: false, touched: false, value: 0 })),
      vibrationActuator: rumble,
    }
  },
  install() {
    Object.defineProperty(navigator, 'getGamepads', { configurable: true, value: () => [this.pad && this.pad.connected ? this.pad : null, null, null, null] })
  },
  set(name, v) {
    if (!this.pad) throw new Error('no pad button ' + name)
    if (this.layout === 'bt') {
      if (name === 'lt' || name === 'rt') { this.pad.axes[name === 'lt' ? 4 : 3] = v * 2 - 1; return }
      if (name in BT_HAT) { this.pad.axes[9] = v > 0.5 ? BT_HAT[name] : 1; return }
      const i = BT_BTN[name]; if (i === undefined) throw new Error('no pad button ' + name)
      const b = this.pad.buttons[i]; b.value = v; b.pressed = v > 0.5; b.touched = v > 0; return
    }
    const i = BTN[name]; if (i === undefined) throw new Error('no pad button ' + name)
    const b = this.pad.buttons[i]; b.value = v; b.pressed = v > 0.5; b.touched = v > 0
  },
  afterRead() {
    for (const [n, left] of this.taps) { if (left <= 1) { this.taps.delete(n); this.set(n, 0) } else this.taps.set(n, left - 1) }
  },
  op(op, a, b, c) {
    if (op === 'connect') {
      this.layout = a === 'bt' ? 'bt' : 'standard'
      this.pad = this.make(); this.install()
      dispatchEvent(Object.assign(new Event('gamepadconnected'), { gamepad: this.pad }))
    } else if (op === 'disconnect') {
      if (this.pad) { this.pad.connected = false; dispatchEvent(Object.assign(new Event('gamepaddisconnected'), { gamepad: this.pad })) }
    } else if (op === 'setup') { openSetup()
    } else if (op === 'resetmap') { clearPadMap(this.pad && this.pad.id)
    } else if (!this.pad) throw new Error('pad: connect it first')
    else if (op === 'down' || op === 'up') this.set(a, op === 'down' ? 1 : 0)
    else if (op === 'tap') { this.set(a, 1); this.taps.set(a, 3) }
    else if (op === 'stick') {
      const x = Number(b) || 0, y = Number(c) || 0
      if (this.layout === 'bt') { if (a === 'right') { this.pad.axes[2] = x; this.pad.axes[5] = y } else { this.pad.axes[0] = x; this.pad.axes[1] = y } }
      else { const k = a === 'right' ? 2 : 0; this.pad.axes[k] = x; this.pad.axes[k + 1] = y }
    }
    else if (op === 'trigger') this.set(a, Math.max(0, Math.min(1, Number(b) || 0)))
    else if (op === 'release') {
      for (const n of NAMES) this.set(n, 0)
      if (this.layout === 'bt') { this.pad.axes[0] = 0; this.pad.axes[1] = 0; this.pad.axes[2] = 0; this.pad.axes[5] = 0; this.pad.axes[3] = -1; this.pad.axes[4] = -1; this.pad.axes[9] = 1 }
      else this.pad.axes.fill(0)
      this.taps.clear()
    }
    else throw new Error('pad: no op ' + op)
    if (this.pad) this.pad.timestamp = performance.now()
  },
}

// ------------------------------------------------------------------ what main.js calls
export const gp = {
  // main.js hands over what is its: the key table, the harness flag, the game's state
  attach(c) {
    ctx = { ...ctx, ...c }
    const t = c.hwTest
    if (t) {
      // the harness's keyboard and mouse count as the keyboard being used
      for (const f of ['down', 'tap', 'mouse']) { const o = t[f]; t[f] = function (...a) { setLast('keys'); return o.apply(this, a) } }
      t.pad = (op, a, b, cc) => { stub.op(op, a, b, cc); poll() }
    }
    const go = $('go')
    if (go) go.dataset.pad = 'A'
    settingsUi()
    window.__padDebug = () => { const g = current(); return g ? { id: g.id, mapping: g.mapping, remap: !!getPadMap(g.id) } : null }
    ;(function frame() { try { poll(); decorate(); labelGo(); padRaw() } catch (e) { console.error('pad', e) } requestAnimationFrame(frame) })()
  },
  // the game's frame asks for its keys first: look at the pad then
  keys() { poll(); return pad.keys },
  pressed() { const p = pad.pressed; pad.pressed = 0; return p },
  wheel() { const w = pad.wheel; pad.wheel = 0; return w },
  axis(i) { return i === 0 ? pad.fwd : i === 1 ? pad.strafe : 0 },
  // the right stick as mouse pixels for this frame (1/60 s a frame under the harness)
  mdx() {
    const t = performance.now() / 1000
    const dt = ctx.fixed() ? 1 / 60 : Math.min(0.1, Math.max(0, t - (pad.lookT || t)))
    pad.lookT = t
    pad.lookDy = pad.ry * TUNE.lookY * settings.look * dt
    return pad.rx * TUNE.lookX * settings.look * dt
  },
  mdy() { const v = pad.lookDy || 0; pad.lookDy = 0; return v },
  // started or resumed from the pad, and the menu is down
  playing() { return pad.playing && !menuOpen() && !(window.__devMenu && window.__devMenu.isOpen()) },
  // main.js start(): the pad started it, so no pointer lock is asked for
  byPad() { return pad.playing },
  // a phone or tablet (mobile.js): PLAY or RESUME tapped plays as from the pad (no pointer to lock)
  play() { pad.playing = true; pad.menuFocus = 0; if (ctx.started()) { $('menu').style.display = 'none'; $('menu').classList.remove('pause') } },
  // a game sound or a hurt: rumble for the ones that should
  // (`hold`: the picture held on a blow, `vol` its frames over ten, the rule `weight` of
  // core/src/boxing/weight.rs: the pulse as long as the hold, harder the longer)
  sound(name, vol) { if (name === 'hold') { const f = Math.round((Number(vol) || 0) * 10); if (f > 0) rumble(Math.min(1, 0.2 + 0.07 * f), Math.min(1, 0.3 + 0.05 * f), Math.round(f * 1000 / 60)); return } const r = RUMBLE[name]; const v = Math.min(1, Number(vol) || 0); if (r && v >= 0.15) rumble(r[0] * v, r[1] * v, r[2]) },
  hurt() { rumble(0.6, 0.4, 160) },
  // text from the game with any key in it marked for the pad's glyph (HTML)
  words(s) { let h = esc(s || ''); for (const [re, to] of WORDS) h = h.replace(re, to); return h },
  // for the harness's snapshot
  state() {
    const pk = shown($('prompt')) ? $('prompt').querySelector('kbd') : null
    const hint = $('workhint')
    return {
      pad_connected: pad.connected, pad_id: pad.id, pad_mapping: pad.mapping, pad_remap: !!getPadMap(pad.id), pad_last: pad.last, pad_playing: pad.playing,
      ...setupState(),
      pad_fwd: +pad.fwd.toFixed(2), pad_strafe: +pad.strafe.toFixed(2), pad_list: pad.list, pad_focus: pad.list === 'menu' ? (menuItems()[pad.menuFocus] || {}).id || 'more' : pad.focus,
      pad_prompt: pk ? (pad.last === 'pad' && pk.dataset.pad ? pk.dataset.pad : pk.textContent) : '',
      pad_hint: shown(hint) ? hint.innerText.replace(/\s+/g, ' ').trim() : '',
      pad_rumble: settings.rumble, pad_rumbles: pad.rumbles, pad_look: settings.look,
      menu_open: menuOpen(), more_open: !!$('more') && $('more').open,
    }
  },
}

// the settings on the title screen and the pause menu: look speed, invert, rumble
function settingsUi() {
  const look = $('padlook'), inv = $('padinvert'), rum = $('padrumble')
  const show = () => {
    if (look) { look.value = String(settings.look); const o = $('padlookv'); if (o) o.textContent = settings.look.toFixed(1) + '×' }
    if (inv) inv.textContent = 'Invert look: ' + (settings.invert ? 'on' : 'off')
    if (rum) rum.textContent = 'Rumble: ' + (settings.rumble ? 'on' : 'off')
  }
  if (look) look.addEventListener('input', () => { settings.look = Math.max(0.3, Math.min(2.5, Number(look.value) || 1)); saveSettings(); show() })
  if (inv) inv.addEventListener('click', (e) => { e.stopPropagation(); settings.invert = !settings.invert; saveSettings(); show() })
  if (rum) rum.addEventListener('click', (e) => { e.stopPropagation(); settings.rumble = !settings.rumble; saveSettings(); show(); if (settings.rumble) rumble(0.5, 0.5, 150) })
  const cal = $('padsetupbtn')
  if (cal) cal.addEventListener('click', (e) => { e.stopPropagation(); openSetup() })
  // (a click on the settings is not a click to play: main.js plays on any click on the menu)
  const set = $('padset')
  if (set) set.addEventListener('click', (ev) => ev.stopPropagation())
  show()
}

// connecting and disconnecting; a pad lost in play pauses the game
addEventListener('gamepadconnected', (e) => {
  const g = e.gamepad
  pad.connected = true; pad.index = g.index; pad.id = g.id; pad.mapping = g.mapping
  document.body.classList.add('padon')
  if (g.mapping !== 'standard' && !getPadMap(g.id) && window.hw) window.hw.toast('CONTROLLER NOT RECOGNIZED — SET IT UP IN THE MENU')
})
addEventListener('gamepaddisconnected', (e) => {
  if (e.gamepad && e.gamepad.index !== pad.index) return
  const was = pad.playing && !menuOpen()
  pad.connected = false; pad.index = -1; pad.held = new Set(); zero()
  document.body.classList.remove('padon')
  setLast('keys')
  if (was && ctx.started()) pause()
})
// the keyboard and the mouse (only what a person did, not a key the page sends itself)
addEventListener('keydown', (e) => { if (e.isTrusted) setLast('keys') }, true)
addEventListener('mousedown', (e) => { if (e.isTrusted) setLast('keys') }, true)
addEventListener('mousemove', (e) => { if (e.isTrusted && document.pointerLockElement && Math.abs(e.movementX) + Math.abs(e.movementY) > 3) setLast('keys') }, true)
// the pointer let go (Esc): the pad is no longer what runs the game
document.addEventListener('pointerlockchange', () => { if (!document.pointerLockElement) pad.playing = false })
// a click anywhere wakes the sound if the pad started the game without it
addEventListener('pointerdown', () => { const a = ctx.audio(); if (a && a.state === 'suspended') ctx.sfxInit() }, true)
