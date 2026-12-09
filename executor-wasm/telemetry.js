// Anonymous stats (docs/TELEMETRY_PLAN.md; the server's contract: sentinalysis
// version2/docs/telemetry-client.md). Small events about the visit (the build, how it loaded, the
// browser's and graphics card's kind, the frame rate, errors, how far the player gets) go to the
// site's own /api/beacon, where the sentinalysis daemon drops the address before anything is
// kept. The events are built in telemetry-events.js; this file decides whether to send, keeps the
// queue in memory and sends it.
//
// - Off unless config.js STATS is on; off for `?stats=0`, the menu's "Share anonymous stats"
//   switch, Global Privacy Control or Do Not Track; off under the harness unless the run asks
//   with `?stats=1` (which then also turns it on before STATS is).
// - A session id made per page load and kept in memory only; nothing is stored but the switch.
// - Nothing per frame: the snapshot (window.__hwSnap) is looked at once a second; the JSON is made
//   only when a batch goes, every 30 s at most besides the funnel's (start, gpu, load, play).
// - It never throws and never logs (the harness fails a run on a console error), and after three
//   failed sends in a row it stops for the visit.
import { STATS, STATS_URL, STATS_PERF } from './config.js'
import * as beta from './beta.js'
import { quality } from './quality.js'
import { device } from './mobile.js'
import * as ev from './telemetry-events.js'

const params = new URLSearchParams(location.search)
const TEST = params.get('auto') === 'test'
const SWITCH_KEY = 'chore-a-gry-stats'
const FLUSH_MS = 30000
const TICK_S = 60

const stored = () => { try { return localStorage.getItem(SWITCH_KEY) } catch (e) { return null } }
let why = 'config'
try {
  why = ev.optOut({ enabled: STATS, url: STATS_URL, query: location.search, stored: stored(), gpc: navigator.globalPrivacyControl === true, dnt: navigator.doNotTrack || window.doNotTrack || null })
} catch (e) { why = 'error' }
let on = !why
// (perf-sampled: the ticks also carry the frame rate; every harness run that sends does, so that
// it is checked)
const perf = on && (TEST || Math.random() < STATS_PERF)

let sid = ''
try { if (on) sid = ev.sessionId(crypto.getRandomValues(new Uint8Array(16))) } catch (e) { on = false; why = 'error' }
const queue = []
// (inflight: fetches not answered yet; with the failures they never pass three, so a server that
// is down gets three tries at most)
let seq = 0, failures = 0, inflight = 0, pausedUntil = 0, sent = 0, batches = 0
const kinds = new Set()
const seen = new Set()
const errs = {}
const marks = {}
let loadSent = false, played = false, started = false, ended = false, firstFlush = null
let prevSnap = null, playS = 0, tickAct = 0, tickStart = 0, hist = ev.newHist(), menuUp = () => false

const now = () => Math.round(performance.now())
const live = () => on && failures < 3

function add(e, urgent = false) {
  if (!live()) return
  try {
    ev.enqueue(queue, e)
    if (urgent) flush()
  } catch (err) { /* never in the way */ }
}

// ---------------------------------------------------------------- sending
// The version the page shows (beta.js) is asked for once; the first batch waits for it (at most
// 3 s) so that every batch says which build it is.
let versionDone = false
const versionKnown = () => firstFlush || (firstFlush = Promise.race([beta.versionReady, new Promise((r) => setTimeout(r, 3000))]).catch(() => {}).then(() => { versionDone = true }))

function take() {
  const p = ev.pack(queue, { sid, seq, ver: ev.versionLabel(beta.version), t: now() })
  if (!p) return null
  const evs = queue.splice(0, p.n)
  seq++
  return { body: p.body, evs }
}

function counted(evs, ok) {
  if (ok) { failures = 0; sent += evs.length; batches++; for (const e of evs) kinds.add(e.k) } else failures++
  if (failures >= 3) queue.length = 0
}

// `leaving`: the page is going (or hidden): sendBeacon, which the browser finishes after the page
// is gone; else fetch with keepalive, whose answer drives the breaker
export function flush(leaving = false) {
  if (!live() || !queue.length || (!leaving && Date.now() < pausedUntil)) return
  if (!leaving && !versionDone) { versionKnown().then(() => flush()); return }
  try {
    if (leaving && navigator.sendBeacon) {
      // (several batches if the queue is long: each a beacon of its own)
      for (let i = 0; i < 4 && queue.length && live(); i++) {
        const b = take()
        if (!b) break
        let ok = false
        try { ok = navigator.sendBeacon(STATS_URL, new Blob([b.body], { type: 'text/plain' })) } catch (e) { ok = false }
        counted(b.evs, ok)
      }
      return
    }
    if (failures + inflight >= 3) return
    const b = take()
    if (!b) return
    inflight++
    fetch(STATS_URL, { method: 'POST', body: b.body, keepalive: true, credentials: 'omit', headers: { 'content-type': 'text/plain' } })
      .then((r) => {
        if (r.status === 429) { const s = Number(r.headers.get('retry-after')) || 60; pausedUntil = Date.now() + Math.min(600, s) * 1000 }
        inflight--; counted(b.evs, r.ok)
      }, () => { inflight--; counted(b.evs, false) })
      .catch(() => {})
  } catch (e) { failures++ }
}

// ---------------------------------------------------------------- the page's hooks (main.js)
// The visit: queued once the page has run its modules, sent when the page is idle (so a bounce
// during the download is counted, without getting in the download's way). `hasSave`: whether
// this browser has a saved game (not what is in it).
export function begin({ hasSave = () => false, menuOpen = () => false } = {}) {
  if (!live() || started) return
  started = true
  menuUp = menuOpen
  try {
    const b = beta.browser()
    const start = ev.startEvent({
      t: now(), version: beta.version,
      src: ev.parseCampaign(location.search, document.referrer, b.ua, location.hostname),
      dev: ev.deviceInfo({ kind: device.kind, browser: b, ua: b.ua, screenW: screen.width, screenH: screen.height, dpr: window.__cagRealDpr || devicePixelRatio, touch: navigator.maxTouchPoints > 0, lang: navigator.language }),
      quality: quality, ret: hasSave(), wd: navigator.webdriver === true,
    })
    add(start)
    // (the build is known by the time it goes: the first batch waits for it)
    versionKnown().then(() => { start.build = ev.startEvent({ version: beta.version }).build })
    const idle = window.requestIdleCallback || ((f) => setTimeout(f, 2000))
    idle(() => flush(), { timeout: 4000 })
  } catch (e) { /* never in the way */ }
}

// A phase of the load done: 'pre' (the check), 'mod' (the module), 'wasm' (init), 'assets'
// (everything downloaded: the load is done)
export function mark(phase) {
  if (!live()) return
  marks[phase] = performance.now()
  if (phase === 'assets' && !loadSent) { loadSent = true; add(ev.loadEvent({ t: now(), ok: true, marks }), true) }
}

// What the browser check said (beta.js `preflight()`: null when it can run the game)
export function gpuChecked(no) {
  if (!live()) return
  try { add(ev.gpuEvent({ t: now(), no, adapter: beta.gpu.adapter, needs: beta.NEEDS }), true) } catch (e) { /* never in the way */ }
}

// The load failed before play (`why`: load, panic)
export function loadFailed(why = 'load') {
  if (!live() || loadSent) return
  loadSent = true
  add(ev.loadEvent({ t: now(), ok: false, why }), true)
}

// The first PLAY or CONTINUE (`how`: new, continue; `input`: mouse, pad, touch)
export function play(how, input) {
  if (!live() || played) return
  played = true
  tickStart = now()
  add(ev.playEvent({ t: now(), how, input }), true)
}

// An error the page saw (beta.js `errorTaps`): the first of each kind of message goes as `err`,
// the rest are counted for `end`
function error(kind, text) {
  if (!live()) return
  try {
    if (kind === 'panic' && !loadSent) loadFailed('panic')
    const e = ev.errEvent({ t: now(), kind, msg: text })
    if (errs[e.fp]) { errs[e.fp]++; return }
    errs[e.fp] = 1
    if (Object.keys(errs).length <= 20) add(e)
  } catch (err) { /* never in the way */ }
}
if (on) beta.errorTaps.push(error)

// ---------------------------------------------------------------- once a second
// The snapshot's changes (scenes, eggs, firsts), the active seconds, the frame rate's histogram;
// a tick every minute of play
function second() {
  if (!live() || !played) return
  try {
    const s = window.__hwSnap
    if (s && !s.error) {
      for (const m of ev.diffSnapshot(prevSnap, s, seen, now())) add(m)
      prevSnap = s
    }
    if (document.visibilityState === 'visible' && !menuUp()) {
      playS++; tickAct++
      if (perf && s && typeof s.fps === 'number') ev.addFps(hist, s.fps)
    }
    if (now() - tickStart >= TICK_S * 1000) tick()
  } catch (e) { /* never in the way */ }
}
function tick() {
  const s = window.__hwSnap || {}
  tickStart = now()
  if (tickAct > 0) add(ev.tickEvent({ t: now(), act: tickAct, q: quality.level, inCar: s.in_car, scene: s.story_scene, fps: perf ? ev.fpsSummary(hist) : null }))
  tickAct = 0
  hist = ev.newHist()
}

// the page going: what is left of the minute, the visit's end, all of it by sendBeacon
function leave(reason) {
  if (!live() || ended) return
  if (reason === 'pagehide') ended = true
  try {
    if (played) second()
    if (played && tickAct > 0) tick()
    if (ended) add(ev.endEvent({ t: now(), why: reason, playS, scenes: ev.scenesSeen(seen), eggs: ev.eggsSeen(seen), errs }))
    flush(true)
  } catch (e) { /* never in the way */ }
}

if (on) {
  setInterval(second, 1000)
  setInterval(() => flush(), FLUSH_MS)
  addEventListener('visibilitychange', () => { if (document.visibilityState === 'hidden') leave('hidden') })
  addEventListener('pagehide', () => leave('pagehide'))
}

// ---------------------------------------------------------------- the menu's switch
// "Share anonymous stats: on/off" (index.html #stats), kept in this browser. Off drops what is
// queued and sends nothing more; on takes effect from the next visit. Hidden while STATS is off
// (outside a harness run that asks for it).
function drawSwitch() {
  const shown = STATS || (TEST && params.get('stats') === '1')
  // the title screen's privacy line says what is sent only while it can be (index.html)
  const quiet = document.getElementById('privacy-nostats')
  const told = document.getElementById('privacy-stats')
  if (quiet && told) { quiet.style.display = shown ? 'none' : ''; told.style.display = shown ? '' : 'none' }
  const b = document.getElementById('stats')
  if (!b) return
  b.style.display = shown && STATS_URL ? '' : 'none'
  const draw = () => { b.textContent = 'Share anonymous stats: ' + (stored() === 'off' ? 'off' : why === 'gpc' || why === 'dnt' ? 'off (your browser asks)' : 'on') }
  draw()
  b.addEventListener('click', (e) => {
    e.stopPropagation()
    const off = stored() !== 'off'
    try { if (off) localStorage.setItem(SWITCH_KEY, 'off'); else localStorage.removeItem(SWITCH_KEY) } catch (err) { /* private mode */ }
    if (off) { on = false; why = 'switch'; queue.length = 0 }
    draw()
  })
}
if (document.readyState === 'loading') addEventListener('DOMContentLoaded', drawSwitch)
else drawSwitch()

// ---------------------------------------------------------------- the harness
// For the snapshot (hwTest.snapshot), and `flush` for a run that does not want to wait 30 s
export function state() {
  return { telemetry_on: live(), telemetry_off: why, telemetry_sent: sent, telemetry_batches: batches, telemetry_failed: failures, telemetry_queued: queue.length, telemetry_kinds: [...kinds].join(','), telemetry_open: on && failures >= 3, telemetry_privacy: document.getElementById('privacy-stats')?.style.display === '' ? 'stats' : 'none' }
}
window.__cagStats = { flush: () => flush(), state }
