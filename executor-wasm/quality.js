// The graphics preset, for weaker machines (harness/tasks/performance/, PF11): low, medium or
// high. What each one changes is the client's (webgpu/src/quality.rs). The game starts on `high`
// (on `low` on a phone: mobile.js, the one exception) unless the player has chosen otherwise
// before (kept in the browser) or the page's address says `?quality=low|medium|high` (for that
// visit only: not kept). Chosen on the title screen and the
// pause menu with the "Graphics" button: a click, Enter or Space steps it down (high, medium,
// low, high again), and left and right on the keyboard or the pad lower and raise it
// (gamepad.js). A change applies at once, but for the wet roads and the open water, which follow
// the preset the page started on until it is reloaded: the menu says so.

import { phone } from './mobile.js'

export const LEVELS = ['low', 'medium', 'high']
const KEY = 'chore-a-gry-quality'
const WHAT = {
  high: 'the full look',
  medium: 'no ambient occlusion, nearer shadows and horizon, fewer lamps lit',
  low: 'fewer pixels, short shadows, nearer horizon, plain water',
}
// what is made once at start-up differs between low and the others (surfaces.rs)
const plainWater = (l) => l === 'low'

const url = new URLSearchParams(location.search).get('quality')
let saved = null
try { saved = localStorage.getItem(KEY) } catch (e) { /* private mode: high */ }
export const quality = {
  level: LEVELS.includes(url) ? url : LEVELS.includes(saved) ? saved : phone ? 'low' : 'high',
  // where the level came from: 'address', 'saved', 'default', 'phone' (a phone's default) or 'menu'
  from: LEVELS.includes(url) ? 'address' : LEVELS.includes(saved) ? 'saved' : phone ? 'phone' : 'default',
  boot: '',
}
quality.boot = quality.level

// the client's `set_quality`, once the game's module is in (main.js)
let toGame = null
export function attach(setQuality) {
  toGame = setQuality
  toGame(quality.level)
}

// listeners for a change of preset by the player (telemetry.js), each called with (from, to)
export const changes = []
export function setLevel(l) {
  if (!LEVELS.includes(l) || l === quality.level) return
  const was = quality.level
  quality.level = l
  for (const f of changes) { try { f(was, l) } catch (e) { /* never in the way */ } }
  quality.from = 'menu'
  try { localStorage.setItem(KEY, l) } catch (e) { /* private mode: for this visit only */ }
  if (toGame) toGame(l)
  draw()
}
// one step up (+1) or down (-1), stopping at the ends; 0: down, round from low to high
export function step(d) {
  const i = LEVELS.indexOf(quality.level)
  setLevel(LEVELS[d ? Math.max(0, Math.min(2, i + d)) : (i + 2) % 3])
}

export const reloadNeeded = () => plainWater(quality.level) !== plainWater(quality.boot)

function draw() {
  const b = document.getElementById('quality')
  if (!b) return
  b.textContent = 'Graphics: ' + quality.level
  const n = document.getElementById('qualitynote')
  if (n) n.textContent = WHAT[quality.level] + (reloadNeeded() ? ` (the water and wet roads stay as ${quality.boot} until you reload the page)` : '')
}

// the snapshot's fields (harness/docs: `quality`, `quality_boot`, `quality_reload`)
export function state() { return { quality: quality.level, quality_boot: quality.boot, quality_reload: reloadNeeded() } }

function ui() {
  const b = document.getElementById('quality')
  if (!b) return
  // (a click on it is not a click to play: main.js plays on any click on the menu)
  b.addEventListener('click', (e) => { e.stopPropagation(); step(0) })
  b.addEventListener('keydown', (e) => {
    const d = e.code === 'ArrowLeft' ? -1 : e.code === 'ArrowRight' ? 1 : 0
    if (d) { e.preventDefault(); e.stopPropagation(); step(d) }
  })
  const row = document.getElementById('gfxset')
  if (row) row.addEventListener('click', (e) => e.stopPropagation())
  draw()
}
if (document.readyState === 'loading') addEventListener('DOMContentLoaded', ui)
else ui()
