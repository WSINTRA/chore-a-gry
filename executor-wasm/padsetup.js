// Chore-A-Gry - setting up a controller that does not report the standard layout. Some pads (an
// Xbox-style one over Bluetooth on macOS, a PlayStation or generic pad) report their buttons and
// sticks at raw indices that are not the W3C standard ones, so read as standard the wrong things
// happen (X rolls, the car drives itself, the camera leans, the d-pad is dead). Rather than guess
// each layout, the player teaches the game this pad once: this wizard asks for each control in
// turn, watches which raw button or axis answers, and keeps that map for the pad (localStorage,
// by its id). gamepad.js `normalize` reads the map through `getPadMap` and puts the pad back to
// standard. A pad with no map is passed through as it is (nothing guessed, so nothing phantom).
// Opened from "Set up controller" in the pad settings, or `hwTest.pad('setup')` under the harness.

const KEY = 'chore-a-gry-padmap-v1'
let maps = {}
try { maps = JSON.parse(localStorage.getItem(KEY) || '{}') } catch (e) { maps = {} }
const save = () => { try { localStorage.setItem(KEY, JSON.stringify(maps)) } catch (e) { /* private mode */ } }

export const getPadMap = (id) => (id && maps[id]) || null
export const clearPadMap = (id) => { if (id && maps[id]) { delete maps[id]; save() } }

// the controls asked for, in order; `dir` is the standard sign a stick push should produce
const STEPS = [
  { key: 'a', kind: 'button', label: 'Press A (the bottom face button)' },
  { key: 'b', kind: 'button', label: 'Press B (the right face button)' },
  { key: 'x', kind: 'button', label: 'Press X (the left face button)' },
  { key: 'y', kind: 'button', label: 'Press Y (the top face button)' },
  { key: 'lb', kind: 'button', label: 'Press LB (the left shoulder button)' },
  { key: 'rb', kind: 'button', label: 'Press RB (the right shoulder button)' },
  { key: 'lt', kind: 'trigger', label: 'Pull LT (the left trigger) all the way' },
  { key: 'rt', kind: 'trigger', label: 'Pull RT (the right trigger) all the way' },
  { key: 'view', kind: 'button', label: 'Press View / Select / Share' },
  { key: 'start', kind: 'button', label: 'Press Menu / Start / Options' },
  { key: 'l3', kind: 'button', label: 'Click the LEFT stick down (L3)' },
  { key: 'r3', kind: 'button', label: 'Click the RIGHT stick down (R3)' },
  { key: 'lx', kind: 'stick', dir: 1, label: 'Push the LEFT stick to the RIGHT and hold' },
  { key: 'ly', kind: 'stick', dir: -1, label: 'Push the LEFT stick UP and hold' },
  { key: 'rx', kind: 'stick', dir: 1, label: 'Push the RIGHT stick to the RIGHT and hold' },
  { key: 'ry', kind: 'stick', dir: -1, label: 'Push the RIGHT stick UP and hold' },
  { key: 'up', kind: 'dpad', label: 'Press the D-pad UP' },
  { key: 'down', kind: 'dpad', label: 'Press the D-pad DOWN' },
  { key: 'left', kind: 'dpad', label: 'Press the D-pad LEFT' },
  { key: 'right', kind: 'dpad', label: 'Press the D-pad RIGHT' },
]

const $ = (id) => document.getElementById(id)
const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]))
function rawPad() {
  const list = navigator.getGamepads ? navigator.getGamepads() : []
  return [...list].find((p) => p && p.connected) || null
}
const snap = (g) => (g ? { b: g.buttons.map((x) => x.value), a: g.axes.slice() } : { b: [], a: [] })

let open = false, idx = 0, phase = 'press', base = { b: [], a: [] }, cur = null, map = null
let dpadKind = null, full = 0, padId = '', raf = 0, el = null

export const isOpen = () => open
export function setupState() {
  return { pad_setup: open, pad_setup_step: open ? idx : -1, pad_setup_total: STEPS.length }
}

export function openSetup() {
  const g = rawPad()
  if (!g) { if (window.hw) window.hw.toast('CONNECT A CONTROLLER FIRST'); return }
  if (open) return
  padId = g.id
  map = { buttons: {}, triggers: {}, sticks: {}, dpad: null, hat: null }
  idx = 0; phase = 'settle'; dpadKind = null; cur = null; full = 0
  base = snap(g)
  build()
  open = true
  raf = requestAnimationFrame(tick)
}
function close() {
  open = false
  cancelAnimationFrame(raf)
  if (el) { el.remove(); el = null }
}
function finish() {
  maps[padId] = map
  save()
  close()
  if (window.hw) window.hw.toast('CONTROLLER SET UP')
}
function advance() {
  idx++; cur = null; phase = 'settle'
  if (idx >= STEPS.length) { finish(); return }
}
const skip = () => { if (open) advance() }
const back = () => { if (open && idx > 0) { idx--; cur = null; phase = 'settle' } }

function build() {
  el = document.createElement('div')
  el.id = 'padsetup'
  el.innerHTML = `<div class="psbox" role="dialog" aria-label="Set up controller">
    <h2>Set up controller</h2>
    <p class="psid">${esc(padId)}</p>
    <p class="pscount"><span id="ps-step"></span></p>
    <p class="psprompt" id="ps-prompt"></p>
    <p class="pshint">Press the control shown on your controller, then let it go. Skip any you do not have. It is saved for this controller.</p>
    <p class="psbtns"><button id="ps-back" type="button">Back</button> <button id="ps-skip" type="button">Skip</button> <button id="ps-cancel" type="button">Cancel</button></p>
  </div>`
  document.body.append(el)
  $('ps-back').addEventListener('click', (e) => { e.stopPropagation(); back() })
  $('ps-skip').addEventListener('click', (e) => { e.stopPropagation(); skip() })
  $('ps-cancel').addEventListener('click', (e) => { e.stopPropagation(); close() })
}
function draw() {
  if (!el) return
  const s = STEPS[Math.min(idx, STEPS.length - 1)]
  $('ps-step').textContent = (Math.min(idx + 1, STEPS.length)) + ' / ' + STEPS.length
  $('ps-prompt').textContent = phase === 'settle' ? 'Let go of all the buttons…' : s.label
}

function tick() {
  if (!open) return
  const g = rawPad()
  if (g) {
    if (phase === 'settle') {
      // a button held when the wizard opened (or from the last step) must not count as this
      // step's press: wait for every button to be let go, then take a clean baseline
      if (g.buttons.every((b) => b.value < 0.3)) { base = snap(g); phase = 'press' }
    } else if (phase === 'press') detectPress(g)
    else detectRelease(g)
  }
  draw()
  raf = requestAnimationFrame(tick)
}

function detectPress(g) {
  const s = STEPS[idx]
  if (s.kind === 'button') {
    for (let i = 0; i < g.buttons.length; i++) if (g.buttons[i].value > 0.5 && (base.b[i] || 0) < 0.5) { cur = { button: i }; phase = 'release'; return }
  } else if (s.kind === 'trigger') {
    let best = null
    for (let i = 0; i < g.axes.length; i++) { const d = g.axes[i] - (base.a[i] || 0); if (d > 0.3 && (!best || d > best.d)) best = { axis: i, d, rest: base.a[i] || 0 } }
    if (best) { cur = { axis: best.axis, rest: best.rest }; full = g.axes[best.axis]; phase = 'release'; return }
    for (let i = 0; i < g.buttons.length; i++) if (g.buttons[i].value > 0.5 && (base.b[i] || 0) < 0.5) { cur = { button: i }; phase = 'release'; return }
  } else if (s.kind === 'stick') {
    let best = null
    for (let i = 0; i < g.axes.length; i++) { const d = g.axes[i] - (base.a[i] || 0); if (Math.abs(d) > 0.5 && (!best || Math.abs(d) > Math.abs(best.d))) best = { axis: i, d } }
    if (best) { cur = { axis: best.axis, sign: s.dir * Math.sign(best.d) }; phase = 'release'; return }
  } else if (s.kind === 'dpad') {
    if (dpadKind === null) {
      for (let i = 0; i < g.buttons.length; i++) if (g.buttons[i].value > 0.5 && (base.b[i] || 0) < 0.5) { dpadKind = 'buttons'; break }
      if (dpadKind === null) for (let i = 0; i < g.axes.length; i++) if (Math.abs(g.axes[i] - (base.a[i] || 0)) > 0.1) { dpadKind = 'hat'; break }
    }
    if (dpadKind === 'buttons') {
      for (let i = 0; i < g.buttons.length; i++) if (g.buttons[i].value > 0.5 && (base.b[i] || 0) < 0.5) { cur = { button: i }; phase = 'release'; return }
    } else if (dpadKind === 'hat') {
      const ax = map.hat ? map.hat.axis : null
      if (ax !== null) { const v = g.axes[ax]; if (Math.abs(v - (base.a[ax] || 0)) > 0.1) { cur = { axis: ax, value: v }; phase = 'release'; return } }
      else for (let i = 0; i < g.axes.length; i++) if (Math.abs(g.axes[i] - (base.a[i] || 0)) > 0.1) { cur = { axis: i, value: g.axes[i], idle: base.a[i] || 0 }; phase = 'release'; return }
    }
  }
}

function detectRelease(g) {
  const s = STEPS[idx]
  if (!cur) { phase = 'press'; return }
  if (cur.button !== undefined) {
    if ((g.buttons[cur.button] ? g.buttons[cur.button].value : 0) < 0.3) commit()
    return
  }
  const v = g.axes[cur.axis]
  if (s.kind === 'trigger') {
    full = Math.max(full, v)
    if (Math.abs(v - cur.rest) < 0.15) commit()
  } else if (s.kind === 'stick') {
    if (Math.abs(v - (base.a[cur.axis] || 0)) < 0.2) commit()
  } else if (s.kind === 'dpad' && dpadKind === 'hat') {
    const idle = cur.idle !== undefined ? cur.idle : (base.a[cur.axis] || 0)
    if (Math.abs(v - idle) < 0.15) commit()
  }
}

function commit() {
  const s = STEPS[idx]
  if (s.kind === 'button') map.buttons[s.key] = cur.button
  else if (s.kind === 'trigger') map.triggers[s.key] = cur.button !== undefined ? { button: cur.button } : { axis: cur.axis, rest: cur.rest, full: Math.max(full, cur.rest + 0.1) }
  else if (s.kind === 'stick') map.sticks[s.key] = { axis: cur.axis, sign: cur.sign }
  else if (s.kind === 'dpad') {
    if (dpadKind === 'buttons') { if (!map.dpad) map.dpad = {}; map.dpad[s.key] = cur.button }
    else { if (!map.hat) map.hat = { axis: cur.axis, idle: cur.idle }; map.hat[s.key] = cur.value }
  }
  advance()
}

// Esc cancels the wizard (a click on its buttons is not a click to play)
addEventListener('keydown', (e) => { if (open && e.key === 'Escape') { e.stopPropagation(); close() } }, true)
