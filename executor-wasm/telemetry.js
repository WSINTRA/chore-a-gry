// Anonymous stats (docs/TELEMETRY_PLAN.md; the server's contract: sentinalysis
// version2/docs/telemetry-client.md). Small events about the visit (the build, how it loaded, the
// browser's and graphics card's kind, the frame rate, errors, how far the player gets) go to the
// site's own /api/beacon, where the sentinalysis daemon drops the address before anything is
// kept. The events are built in telemetry-events.js; this file decides whether to send, keeps the
// queue in memory and sends it.
//
// - Off unless config.js STATS is on; off for `?stats=0`, the menu's "Share anonymous stats"
//   switch, Global Privacy Control or Do Not Track; off under the harness unless the run asks
//   with `?stats=1` (which then also turns it on before STATS is). `?stats=internal` (kept, as
//   the switch's value) marks the author's own devices: sent, and filed with the bots.
// - A session id made per page load and kept in memory only. Kept in the browser: the switch;
//   while the stats are on, the month this browser first played (`chore-a-gry-since`, sent only as
//   months since) and, for this tab only (sessionStorage), how far this page has got, so that the
//   next page in the tab can say the last one went without a word (a crash: `start`'s `prev`).
// - Nothing per frame but one histogram count in perf-sampled sessions; the snapshot
//   (window.__hwSnap) is looked at once a second; the JSON is made only when a batch goes, every
//   30 s at most besides the funnel's (start, gpu, load, play).
// - It never throws and never logs (the harness fails a run on a console error), and after three
//   failed sends in a row it stops for the visit.
import { STATS, STATS_URL, STATS_PERF } from './config.js'
import * as beta from './beta.js'
import { quality, changes as qualityChanges } from './quality.js'
import { device } from './mobile.js'
import * as ev from './telemetry-events.js'

const params = new URLSearchParams(location.search)
const TEST = params.get('auto') === 'test'
const SWITCH_KEY = 'chore-a-gry-stats'
const SINCE_KEY = 'chore-a-gry-since'
const CRUMB_KEY = 'chore-a-gry-crumb'
const FLUSH_MS = 30000
const TICK_S = 60
const SUM_GAP_MS = 60000
const SUM_MAX = 30

const stored = () => { try { return localStorage.getItem(SWITCH_KEY) } catch (e) { return null } }
// `?stats=internal` is kept, as the switch's value, so the author's device stays marked
try { if (params.getAll('stats').includes('internal') && !params.getAll('stats').includes('0') && stored() !== 'off') localStorage.setItem(SWITCH_KEY, 'internal') } catch (e) { /* private mode: this visit */ }
let why = 'config'
try {
  why = ev.optOut({ enabled: STATS, url: STATS_URL, query: location.search, stored: stored(), gpc: navigator.globalPrivacyControl === true, dnt: navigator.doNotTrack || window.doNotTrack || null })
} catch (e) { why = 'error' }
let on = !why
const internal = on && (stored() === 'internal' || params.getAll('stats').includes('internal'))
const bot = internal || navigator.webdriver === true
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
let prevSnap = null, playS = 0, tickAct = 0, tickStart = 0, hist = ev.newHist(), menuUp = () => false, inputNow = () => 'mouse'
// how far the visit has got, how it stopped, the download's last %, when the title came up
let stage = 'page', stop = null, progressP = null, titleAt = null, titleS = null
// the summaries sent when hidden: how many, when the last went, what it said
let sums = 0, sumAt = -Infinity, sumWas = ''
// the run record at the last tick and a second ago, when it last counted an arrest or a wreck;
// the game's memory
let recWas = null, recSec = null, failAt = null, wasmMem = null
// the frame times (perf-sampled, while played and in view)
let ftHist = ev.newFtHist(), ftLast = 0

const now = () => Math.round(performance.now())
const live = () => on && failures < 3

function add(e, urgent = false) {
  if (!live()) return
  try {
    ev.enqueue(queue, e)
    if (urgent) flush()
  } catch (err) { /* never in the way */ }
}

// ---------------------------------------------------------------- this tab's crumb
// How far this page has got, kept for this tab only, and 'end' once it goes as pages do: a page
// that finds a crumb short of 'end' follows one that went without a word (the tab crashed or was
// killed, as iOS does to a page that runs out of memory, and reloaded)
const crumbRead = () => { try { const c = JSON.parse(sessionStorage.getItem(CRUMB_KEY) || 'null'); return c && c.stage && c.stage !== 'end' ? c : null } catch (e) { return null } }
const crumb = (s) => { if (!on) return; try { sessionStorage.setItem(CRUMB_KEY, JSON.stringify(s === 'end' ? { stage: 'end' } : { stage: s, p: progressP === null ? null : Math.round(progressP * 100) })) } catch (e) { /* private mode */ } }
const prevCrumb = on ? crumbRead() : null
function reach(s) {
  const was = stage
  stage = ev.furthest(stage, s)
  if (stage !== was) crumb(stage)
}

// ---------------------------------------------------------------- sending
// The version the page shows (beta.js) is asked for once; the first batch waits for it (at most
// 3 s) so that every batch says which build it is.
let versionDone = false
const versionKnown = () => firstFlush || (firstFlush = Promise.race([beta.versionReady, new Promise((r) => setTimeout(r, 3000))]).catch(() => {}).then(() => { versionDone = true }))

function take() {
  const p = ev.pack(queue, { sid, seq, ver: ev.versionLabel(beta.version), t: now(), wd: bot })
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

// ---------------------------------------------------------------- the download
// The game's files as they come (resource entries from this site: the bytes over the wire, and
// how many came over the network or from the cache), until the load is done. An observer, so the
// browser's 250-entry resource buffer does not cap it.
const dl = { bytes: 0, fetched: 0, cached: 0 }
let dlObs = null
function watchDownload() {
  try {
    if (!window.PerformanceObserver) return
    dlObs = new PerformanceObserver((list) => {
      for (const r of list.getEntries()) {
        if (!r.name.startsWith(location.origin) || r.name.includes('/api/')) continue
        if (r.transferSize > 0) { dl.fetched++; dl.bytes += r.transferSize } else if (r.decodedBodySize > 0) dl.cached++
      }
    })
    dlObs.observe({ type: 'resource', buffered: true })
  } catch (e) { dlObs = null }
}
const netClass = () => { try { return navigator.connection && navigator.connection.effectiveType || null } catch (e) { return null } }
const texNow = () => { try { const a = beta.gpu.game || beta.gpu.adapter; return a ? ev.texFamily(a.features, location.search) : null } catch (e) { return null } }

// Whether WebGL2 works where WebGPU did not: `hw`, `sw` (only with a major performance caveat:
// software drawing) or `none`. Asked only on a failure; nothing of the renderer is read.
function webglClass() {
  try {
    const c = document.createElement('canvas')
    const real = c.getContext('webgl2', { failIfMajorPerformanceCaveat: true })
    if (real) { real.getExtension('WEBGL_lose_context')?.loseContext(); return 'hw' }
    const any = document.createElement('canvas').getContext('webgl2')
    if (any) { any.getExtension('WEBGL_lose_context')?.loseContext(); return 'sw' }
    return 'none'
  } catch (e) { return 'none' }
}

// ---------------------------------------------------------------- the page's hooks (main.js)
// The visit: queued once the page has run its modules, sent when the page is idle (so a bounce
// during the download is counted, without getting in the download's way). `hasSave`: whether
// this browser has a saved game (not what is in it); `input`: what he would play with now.
export function begin({ hasSave = () => false, menuOpen = () => false, input = () => 'mouse' } = {}) {
  if (!live() || started) return
  started = true
  menuUp = menuOpen
  inputNow = input
  try {
    crumb('page')
    watchDownload()
    const b = beta.browser()
    let nav = null
    try { nav = performance.getEntriesByType('navigation')[0]?.type || null } catch (e) { /* old browser */ }
    const hw = perf ? { cores: ev.coresClass(navigator.hardwareConcurrency), mem: ev.memClass(navigator.deviceMemory) } : null
    const start = ev.startEvent({
      t: now(),
      src: ev.parseCampaign(location.search, document.referrer, b.ua, location.hostname),
      dev: ev.deviceInfo({ kind: device.kind, browser: b, ua: b.ua, screenW: screen.width, screenH: screen.height, dpr: window.__cagRealDpr || devicePixelRatio, touch: navigator.maxTouchPoints > 0, lang: navigator.language }),
      quality: quality, ret: hasSave(), wd: navigator.webdriver === true, perf, nav, internal, prev: prevCrumb, hw,
    })
    add(start)
    const idle = window.requestIdleCallback || ((f) => setTimeout(f, 2000))
    idle(() => flush(), { timeout: 4000 })
  } catch (e) { /* never in the way */ }
}

// A phase of the load done: 'pre' (the check), 'mod' (the module), 'wasm' (init; `wasm` its
// exports, for the game's memory), 'assets' (everything downloaded: the load is done)
export function mark(phase, wasm = null) {
  if (!live()) return
  marks[phase] = performance.now()
  if (wasm && wasm.memory) wasmMem = wasm.memory
  if (phase === 'mod' || phase === 'wasm') reach(phase)
  if (phase === 'assets' && !loadSent) {
    loadSent = true
    reach('loaded')
    titleAt = now()
    try { if (dlObs) dlObs.disconnect() } catch (e) { /* gone */ }
    add(ev.loadEvent({ t: now(), ok: true, marks, dl: ev.downloadSummary(dl), tex: texNow(), net: netClass() }), true)
  }
}

// How far the download has got (main.js's hw.loading: 0..1, below 0 failed)
export function progress(p) {
  if (!live() || typeof p !== 'number' || p < 0) return
  const was = progressP === null ? -1 : Math.floor(progressP * 10)
  progressP = Math.min(1, p)
  // (the tab's crumb follows it in tenths: what a crash leaves for the next page to say)
  if (Math.floor(progressP * 10) !== was) crumb(stage)
}

// What the browser check said (beta.js `preflight()`: null when it can run the game)
export function gpuChecked(no) {
  if (!live()) return
  try {
    if (no) stop = no.why
    else reach('gpu')
    add(ev.gpuEvent({ t: now(), no, adapter: beta.gpu.adapter, needs: beta.NEEDS, ms: beta.gpu.checkMs, webgl: no ? webglClass() : null }), true)
  } catch (e) { /* never in the way */ }
}

// The load failed before play (`why`: load, panic)
export function loadFailed(why = 'load') {
  if (!live() || loadSent) return
  loadSent = true
  stop = why
  add(ev.loadEvent({ t: now(), ok: false, why, dl: ev.downloadSummary(dl), tex: texNow(), net: netClass() }), true)
}

// The first PLAY or CONTINUE (`how`: new, continue; `input`: mouse, pad, touch)
export function play(how, input) {
  if (!live() || played) return
  played = true
  reach('play')
  if (titleAt !== null) titleS = (now() - titleAt) / 1000
  tickStart = now()
  try {
    const since = firstPlayed(how === 'continue')
    add(ev.playEvent({ t: now(), how, input, save: how === 'continue' ? beta.saveDepth() : null, since: since && since.since, sincePre: since && since.pre }), true)
  } catch (e) { /* never in the way */ }
}
// The month this browser first played, kept while the stats are on (written at the first PLAY:
// with a save already there, that month marked `~`, as the stats did not see the first)
function firstPlayed(hadSave) {
  try {
    let kept = localStorage.getItem(SINCE_KEY)
    if (!ev.sinceBucket(kept)) { kept = ev.monthOf(new Date()) + (hadSave ? '~' : ''); localStorage.setItem(SINCE_KEY, kept) }
    return ev.sinceBucket(kept)
  } catch (e) { return null }
}

// A setting the player changed (`what`: graphics, hints)
export function setting(what, from, to) {
  if (!live() || from === to) return
  add(ev.setEvent({ t: now(), what, from, to }))
}
if (on) qualityChanges.push((from, to) => setting('graphics', from, to))

// An error the page saw (beta.js `errorTaps`): the first of each kind of message goes as `err`,
// the rest are counted for `end`. A panic or a lost device is how the visit stopped.
function error(kind, text) {
  if (!live()) return
  try {
    if (kind === 'panic' && !loadSent) loadFailed('panic')
    if ((kind === 'panic' || kind === 'lost') && !stop) stop = kind
    const e = ev.errEvent({ t: now(), kind, msg: text })
    if (errs[e.fp]) { errs[e.fp]++; return }
    errs[e.fp] = 1
    if (Object.keys(errs).length <= 20) add(e)
  } catch (err) { /* never in the way */ }
}
if (on) beta.errorTaps.push(error)
// The "can't run it" page's buttons
if (on) beta.uxTaps.push((what) => { add(ev.uxEvent({ t: now(), what })); flush() })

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
      if (typeof s.record === 'string') {
        // (the first record seen in play is where the ticks count from)
        if (recWas === null) recWas = s.record
        const rise = recSec === null ? null : ev.recordRise(recSec, s.record)
        if (rise && (rise.ar || rise.wr)) failAt = now()
        recSec = s.record
      }
    }
    if (document.visibilityState === 'visible' && !menuUp()) {
      playS++; tickAct++
      if (perf && s && typeof s.fps === 'number') ev.addFps(hist, s.fps)
    }
    if (now() - tickStart >= TICK_S * 1000) tick()
  } catch (e) { /* never in the way */ }
}
const memMb = () => { try { return wasmMem ? wasmMem.buffer.byteLength / 1048576 : null } catch (e) { return null } }
function tick() {
  const s = window.__hwSnap || {}
  tickStart = now()
  if (tickAct > 0) {
    const rec = recWas === null ? null : ev.recordRise(recWas, s.record)
    add(ev.tickEvent({ t: now(), act: tickAct, q: quality.level, mode: ev.modeOf(s), district: s.district, scene: s.story_scene, rec, fps: perf ? ev.fpsSummary(hist) : null, ft: perf ? ev.ftSummary(ftHist) : null, mem: perf ? memMb() : null }))
  }
  if (typeof s.record === 'string') recWas = s.record
  tickAct = 0
  hist = ev.newHist()
  ftHist = ev.newFtHist()
}

// The frame times, one count a frame, in perf-sampled sessions while played and in view
function frame(t) {
  if (!live()) return
  if (played && document.visibilityState === 'visible' && !menuUp()) {
    if (ftLast) ev.addFt(ftHist, t - ftLast)
    ftLast = t
  } else ftLast = 0
  requestAnimationFrame(frame)
}

// ---------------------------------------------------------------- the visit so far
function summary() {
  const s = window.__hwSnap || {}
  const last = played ? { mode: ev.modeOf(s), district: s.district, heat: typeof s.heat === 'number' ? s.heat : null, stageId: s.story_stage_id, input: inputNow(), sinceFailS: failAt === null ? null : (now() - failAt) / 1000 } : null
  const title = titleS !== null ? titleS : titleAt !== null ? (now() - titleAt) / 1000 : null
  return { stage, stop, p: progressP, marks, titleS: title, playS, scenes: ev.scenesSeen(seen), eggs: ev.eggsSeen(seen), errs, last, q: quality.level }
}

// the page hidden: what is left of the minute and the visit so far (`sum`: the first time, then
// at most once a minute and only if it says something new); left: the visit's end. All of it by
// sendBeacon.
function leave(reason) {
  if (!live() || ended) return
  if (reason === 'pagehide') ended = true
  try {
    if (played) second()
    if (played && tickAct > 0) tick()
    const v = summary()
    if (ended) {
      add(ev.endEvent({ t: now(), why: reason, ...v }))
      crumb('end')
    } else if (sums < SUM_MAX) {
      const said = JSON.stringify({ ...v, titleS: null, last: v.last && { ...v.last, sinceFailS: null } })
      if (!sums || (now() - sumAt >= SUM_GAP_MS && said !== sumWas)) { add(ev.sumEvent({ t: now(), ...v })); sums++; sumAt = now(); sumWas = said }
    }
    flush(true)
  } catch (e) { /* never in the way */ }
}

if (on) {
  setInterval(second, 1000)
  setInterval(() => flush(), FLUSH_MS)
  addEventListener('visibilitychange', () => { if (document.visibilityState === 'hidden') leave('hidden') })
  addEventListener('pagehide', () => leave('pagehide'))
  // (a page put in the back/forward cache and shown again: it goes on as the same visit)
  addEventListener('pageshow', (e) => { if (e.persisted && ended) { ended = false; crumb(stage) } })
  if (perf) requestAnimationFrame(frame)
}

// ---------------------------------------------------------------- the menu's switch
// "Share anonymous stats: on/off" (index.html #stats), kept in this browser. Off drops what is
// queued, sends nothing more and forgets the first-play month; on takes effect from the next
// visit. `internal` (the author's devices) shows as such, and a press makes it plain on. Hidden
// while STATS is off (outside a harness run that asks for it).
function drawSwitch() {
  const shown = STATS || (TEST && params.get('stats') === '1')
  // the title screen's privacy line says what is sent only while it can be (index.html)
  const quiet = document.getElementById('privacy-nostats')
  const told = document.getElementById('privacy-stats')
  if (quiet && told) { quiet.style.display = shown ? 'none' : ''; told.style.display = shown ? '' : 'none' }
  const b = document.getElementById('stats')
  if (!b) return
  b.style.display = shown && STATS_URL ? '' : 'none'
  const draw = () => { const v = stored(); b.textContent = 'Share anonymous stats: ' + (v === 'off' ? 'off' : why === 'gpc' || why === 'dnt' ? 'off (your browser asks)' : v === 'internal' ? 'on (internal)' : 'on') }
  draw()
  b.addEventListener('click', (e) => {
    e.stopPropagation()
    const v = stored()
    const off = v !== 'off' && v !== 'internal'
    try {
      if (off) { localStorage.setItem(SWITCH_KEY, 'off'); localStorage.removeItem(SINCE_KEY) } else localStorage.removeItem(SWITCH_KEY)
      if (off) sessionStorage.removeItem(CRUMB_KEY)
    } catch (err) { /* private mode */ }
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
