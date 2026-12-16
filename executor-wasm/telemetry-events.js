// The anonymous stats' events, as pure functions (no DOM, no globals): telemetry.js gathers what
// they need from the page and sends what they build. The contract is sentinalysis's
// (version2/docs/telemetry-client.md: the envelope, the flattening rules, the limits); the plan is
// docs/TELEMETRY_PLAN.md. Tested with node: harness/telemetry/events.test.mjs.

export const SCHEMA = 1
// The page's own version of what its events mean (`start`'s `tel`), raised whenever a field is
// added, dropped or changes its meaning, so that an analysis can tell the visits apart: 1 had no
// `tel` (to 2026-12-15); 2 the failure funnel, the summary and the play fields (harness/docs/telemetry.md).
export const TEL = '2'
// a batch: at most this many events, and about this many bytes (the server refuses over 8 KB)
export const MAX_EVENTS = 30
export const MAX_BYTES = 4096
// the queue in memory: past this the oldest tick goes first, then the oldest other (never the funnel)
export const MAX_QUEUE = 100
// the funnel's events, never dropped from the queue
const FUNNEL = new Set(['start', 'gpu', 'load', 'play'])

// The snapshot fields (window.__hwSnap) these builders read. A test checks each is documented in
// harness/docs/ or harness/README.md, so a renamed field fails a test rather than emptying a panel.
export const READS = ['story_scene', 'story_done', 'clocks_found', 'eggs_picked', 'eggs_genie', 'eggs_yard_said', 'eggs_arcade', 'derby_played', 'in_car', 'on_trap', 'fps', 'record', 'district', 'heat', 'moto_on', 'scoot_on', 'story_stage_id']

// ---------------------------------------------------------------- whether to send at all
// The first reason it is off, or '' when it is on. `enabled`: config.js STATS; `url`: STATS_URL;
// `query`: the address's search string; `stored`: the menu switch's value in localStorage;
// `gpc`, `dnt`: navigator.globalPrivacyControl, navigator.doNotTrack. Under the harness
// (`?auto=test`) it is off unless the run asks for it with `?stats=1`, which then turns it on
// even before config.js does (so it can be tested before the author switches it on).
export function optOut({ enabled = false, url = '', query = '', stored = null, gpc = false, dnt = null } = {}) {
  const q = new URLSearchParams(query)
  const auto = q.get('auto')
  // (a `stats=0` anywhere in the address wins over a `stats=1`)
  const asks = q.getAll('stats')
  const ask = asks.includes('0') ? '0' : asks.includes('internal') ? 'internal' : asks.includes('1') ? '1' : null
  if (!url) return 'config'
  if (ask === '0') return 'query'
  if (stored === 'off') return 'switch'
  if (gpc === true) return 'gpc'
  if (dnt === '1' || dnt === 'yes') return 'dnt'
  // (the author's own devices, `?stats=internal`: sent, but marked so the counts leave them out)
  if (stored === 'internal' || ask === 'internal') return ''
  if (auto) return auto === 'test' && ask === '1' ? '' : 'harness'
  return enabled ? '' : 'config'
}

// ---------------------------------------------------------------- the visit
// The build as the server's `ver` (up to 40 characters): beta number and commit, `.dirty` when
// built with changes not committed; `dev` for a page served without a build stamp.
export function versionLabel(v = {}) {
  const hash = String(v.hash || 'dev').replace(/[^0-9A-Za-z]/g, '').slice(0, 16) || 'dev'
  return `beta${Number(v.beta) || 0}+${hash}${v.dirty ? '.dirty' : ''}`.slice(0, 40)
}

// The screen's long side (CSS px) as a size class, never the pixels
export function classifyScreen(w, h) {
  const l = Math.max(Number(w) || 0, Number(h) || 0)
  return l < 400 ? 'xs' : l < 768 ? 's' : l < 1280 ? 'm' : l < 1920 ? 'l' : 'xl'
}
// the device pixel ratio as 1, 1.5, 2 or 3
export function classifyDpr(d) {
  const x = Number(d) || 1
  return x < 1.25 ? 1 : x < 1.75 ? 1.5 : x < 2.5 ? 2 : 3
}

// The in-app browser, from the user agent (read here, never sent)
export function inAppBrowser(ua = '') {
  if (/Instagram/i.test(ua)) return 'instagram'
  if (/FBAN|FBAV|FB_IAB/.test(ua)) return 'facebook'
  if (/TikTok|musical_ly|BytedanceWebview/i.test(ua)) return 'tiktok'
  if (/LinkedInApp/.test(ua)) return 'linkedin'
  return null
}

// The short campaign form `?c=<prefix>-…` (no utm tags): the prefix names the source
export const SHORT_SOURCES = { ig: 'instagram', li: 'linkedin', fb: 'facebook', tt: 'tiktok' }
const cap = (s, n = 64) => (s == null || s === '' ? null : String(s).replace(/[\u0000-\u001f\u007f]/g, '').slice(0, n))
// The campaign from the address (`utm_*`, or the short `?c=ig-launch`, `?c=li-…`: SHORT_SOURCES) and the referrer's host
// only (never its path, and not this site's own). `ownHost`: location.hostname.
export function parseCampaign(query = '', referrer = '', ua = '', ownHost = '') {
  const q = new URLSearchParams(query)
  const src = { s: cap(q.get('utm_source')), m: cap(q.get('utm_medium')), c: cap(q.get('utm_campaign') || q.get('c')), ct: cap(q.get('utm_content')), ref: null, app: inAppBrowser(ua) }
  const short = /^([a-z]{2})(?:[-_]|$)/i.exec(q.get('c') || '')
  if (!src.s && !q.get('utm_campaign') && short && SHORT_SOURCES[short[1].toLowerCase()]) src.s = SHORT_SOURCES[short[1].toLowerCase()]
  try {
    const host = referrer ? new URL(referrer).hostname.toLowerCase() : ''
    if (host && host !== String(ownHost).toLowerCase()) src.ref = cap(host)
  } catch (e) { /* not a URL: no referrer */ }
  if (src.s) src.s = src.s.toLowerCase()
  return src
}

// The browser and system as short words (beta.js `browser()` says "an unknown browser"); Xbox by
// its own token in the user agent (the Xbox target). The browser's major version and the pixel
// ratio's class go as strings: they are categories to count by, not quantities (the hub takes
// percentiles of numbers).
export function deviceInfo({ kind = 'desktop', browser = {}, ua = '', screenW = 0, screenH = 0, dpr = 1, touch = false, lang = '' } = {}) {
  const os = /Xbox/.test(ua) ? 'Xbox' : /^an? /.test(browser.os || '') || !browser.os ? 'other' : browser.os
  const br = /^an? /.test(browser.name || '') || !browser.name ? 'other' : browser.name
  return { kind, os, br, brv: String(Math.floor(Number(browser.ver) || 0)), scr: classifyScreen(screenW, screenH), dpr: String(classifyDpr(dpr)), touch: !!touch, lang: String(lang || '').split('-')[0].toLowerCase().slice(0, 8) || null }
}

// How the page was reached (PerformanceNavigationTiming `type`): a reload after a failure is a retry
export const navType = (t) => (['navigate', 'reload', 'back_forward', 'prerender'].includes(t) ? t : null)
// The machine's size class, only in perf-sampled sessions: CPU threads to 2, 4, 8 or 16 (more);
// `deviceMemory` (Chromium: already coarse, at most 8 GB) as it is
export const coresClass = (n) => { const x = Number(n) || 0; return x <= 0 ? null : x <= 2 ? 2 : x <= 4 ? 4 : x <= 8 ? 8 : 16 }
export const memClass = (g) => { const x = Number(g); return Number.isFinite(x) && x > 0 ? Math.min(8, x) : null }

// `start`: what counts a visit. The build is the envelope's `ver`. `tel` the events' version
// (TEL), `perf` whether the session is perf-sampled, `nav` how the page was reached, `int` the
// author's own device (with `wd`, so the counts leave it out), `prev` the stage the last page in
// this tab reached when it went without saying so (a crash or a kill, telemetry.js `crumb`) and
// `prev_p` its download %, `hw` the machine's size class (perf-sampled sessions only). `wd`
// (navigator.webdriver) only when true.
export function startEvent({ t = 0, src = {}, dev = {}, quality = {}, ret = false, wd = false, perf = false, nav = null, internal = false, prev = null, hw = null } = {}) {
  const e = { k: 'start', t: Math.round(t), tel: TEL, src, dev, q: { level: quality.level || null, from: quality.from || null }, ret: !!ret, perf: !!perf }
  if (navType(nav)) e.nav = navType(nav)
  if (internal) e.int = true
  if (prev && prev.stage) { e.prev = cap(prev.stage, 16); if (typeof prev.p === 'number') e.prev_p = Math.round(prev.p) }
  if (hw && (hw.cores || hw.mem)) e.hw = { cores: hw.cores || null, mem: hw.mem || null }
  if (wd || internal) e.wd = true
  return e
}

// `gpu`: what the check found (beta.js `preflight()`): `no` is its answer (null: fine), `adapter`
// beta.gpu.adapter, `needs` beta.NEEDS. Vendor and architecture only (never the device string or
// description), and the names of the limits it falls short on, never their values. `why` is how
// it failed (`missing` no navigator.gpu, `null` requestAdapter gave none, `threw`, `timeout` no
// answer in 15 s, `short`, `sim` a pretend ?unsupported=), `ms` how long requestAdapter took,
// `webgl` (failures only) whether WebGL2 works instead: `hw`, `sw` (software only: hardware
// acceleration off or the driver refused) or `none`.
export const GPU_WHY = ['missing', 'null', 'threw', 'timeout', 'short', 'sim']
export function gpuEvent({ t = 0, no = null, adapter = null, needs = { limits: {} }, ms = null, webgl = null } = {}) {
  const ok = no ? (['nogpu', 'noadapter', 'short'].includes(no.why) ? no.why : 'noadapter') : 'ok'
  const short = []
  if (adapter && adapter.limits) for (const [k, v] of Object.entries(needs.limits || {})) if (!(adapter.limits[k] >= v)) short.push(k)
  const e = { k: 'gpu', t: Math.round(t), ok, vendor: cap(adapter && adapter.vendor, 32), arch: cap(adapter && adapter.architecture, 32), fallback: !!(adapter && adapter.fallback), short }
  if (no) e.why = GPU_WHY.includes(no.sub) ? no.sub : no.why === 'short' ? 'short' : no.why === 'nogpu' ? 'missing' : 'null'
  const took = no && typeof no.ms === 'number' ? no.ms : ms
  if (typeof took === 'number' && Number.isFinite(took)) e.ms = Math.round(took)
  if (no && ['hw', 'sw', 'none'].includes(webgl)) e.webgl = webgl
  return e
}

// The texture family the client downloads, chosen as webgpu/src/mats.rs `choose_family` does:
// `?tex=` if the GPU samples it, else BC, else ASTC, else the PNGs. `features`: the adapter's.
export function texFamily(features = [], query = '') {
  const f = new Set(features || [])
  const bc = f.has('texture-compression-bc'), astc = f.has('texture-compression-astc')
  const asked = new URLSearchParams(query).get('tex')
  if (asked === 'png') return 'png'
  if (asked === 'bc' && bc) return 'bc'
  if (asked === 'astc' && astc) return 'astc'
  return bc ? 'bc' : astc ? 'astc' : 'png'
}

// The download, from the page's resource entries (summed by telemetry.js as they come): `bytes`
// over the wire, `fetched` files that came over the network, `cached` files that came from the
// browser's cache (no bytes over the wire). `cache`: cold, warm or mixed (a tenth either way).
export function downloadSummary({ bytes = 0, fetched = 0, cached = 0 } = {}) {
  const n = fetched + cached
  if (!n) return null
  const cache = cached <= n * 0.1 ? 'cold' : fetched <= n * 0.1 ? 'warm' : 'mixed'
  return { kb: Math.round(bytes / 1024), cache }
}

const PHASES = ['pre', 'mod', 'wasm', 'assets']
const msOf = (marks = {}) => { const ms = {}; for (const k of PHASES) if (typeof marks[k] === 'number') ms[k] = Math.round(marks[k]); return ms }
// `load`: done (`marks`: page ms at each phase: pre, mod, wasm, assets) or failed (`why`). With
// the download (`dl`: downloadSummary: `kb`, `cache`), the texture family (`tex`) and the
// connection's class (`net`: navigator.connection.effectiveType, Chromium only).
export function loadEvent({ t = 0, ok = true, marks = {}, why = '', dl = null, tex = null, net = null } = {}) {
  const e = ok ? { k: 'load', t: Math.round(t), ok: true, ms: msOf(marks) } : { k: 'load', t: Math.round(t), ok: false, why: why || 'load' }
  if (dl) { e.kb = dl.kb; e.cache = dl.cache }
  if (['bc', 'astc', 'png'].includes(tex)) e.tex = tex
  if (['slow-2g', '2g', '3g', '4g'].includes(net)) e.net = net
  return e
}

// `play`: the first PLAY or CONTINUE. Continuing, `sv` is how far the save had got (beta.js
// `saveDepth`: story scenes done, jobs done, rep). `since` is whole months since this browser
// first played (sinceBucket), `since_pre` when that month is only when the stats first saw a save
// that was already there (so the player is older than it says).
export function playEvent({ t = 0, how = 'new', input = 'mouse', save = null, since = null, sincePre = false } = {}) {
  const e = { k: 'play', t: Math.round(t), how: how === 'continue' ? 'continue' : 'new', input: ['mouse', 'pad', 'touch'].includes(input) ? input : 'mouse' }
  if (e.how === 'continue' && save) e.sv = { scenes: Number(save.scenes) || 0, jobs: Number(save.jobs) || 0, rep: Number(save.rep) || 0 }
  if (since) { e.since = since; if (sincePre) e.since_pre = true }
  return e
}

// ---------------------------------------------------------------- the first-play month
// The month this browser first played, as kept (`YYYY-MM`, `~` after it when it was a save the
// stats found already there), and the whole months from it to `now` as a bucket: '0'..'11', '12+'.
export const monthOf = (d) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}`
export function sinceBucket(kept, now = new Date()) {
  const m = /^(\d{4})-(\d{2})(~?)$/.exec(String(kept || ''))
  if (!m) return null
  const months = (now.getFullYear() - Number(m[1])) * 12 + (now.getMonth() + 1 - Number(m[2]))
  if (months < 0) return null
  return { since: months >= 12 ? '12+' : String(months), pre: m[3] === '~' }
}

// ---------------------------------------------------------------- frame rate
// The snapshot's fps, one count a second, in a histogram of 0..120 (no allocation per sample)
export const newHist = () => new Uint16Array(121)
export function addFps(hist, fps) { const i = Math.max(0, Math.min(120, Math.round(Number(fps) || 0))); hist[i]++ }
// the value below which `p` (0..1) of the samples fall; null with none
export function percentile(hist, p) {
  let n = 0
  for (const c of hist) n += c
  if (!n) return null
  const want = Math.max(1, Math.ceil(p * n))
  let seen = 0
  for (let i = 0; i < hist.length; i++) { seen += hist[i]; if (seen >= want) return i }
  return hist.length - 1
}
export function fpsSummary(hist) {
  const p50 = percentile(hist, 0.5)
  if (p50 === null) return null
  let min = 0
  while (min < hist.length && !hist[min]) min++
  return { p50, p10: percentile(hist, 0.1), min }
}

// The frame times, in perf-sampled sessions: one count a frame in a histogram of whole ms
// (0..200, the last bin all longer), summed as the 95th and 99th percentiles and the frames over
// 50 and 100 ms
export const newFtHist = () => new Uint16Array(201)
export function addFt(hist, ms) { const i = Math.max(0, Math.min(200, Math.floor(Number(ms) || 0))); if (hist[i] < 65535) hist[i]++ }
export function ftSummary(hist) {
  const p95 = percentile(hist, 0.95)
  if (p95 === null) return null
  let o50 = 0, o100 = 0
  for (let i = 51; i < hist.length; i++) { o50 += hist[i]; if (i > 100) o100 += hist[i] }
  return { p95, p99: percentile(hist, 0.99), o50, o100 }
}

// What he is on, from the snapshot: a bike, a scooter, a horse and trap, a car (or van) or his feet
export function modeOf(s = {}) {
  return s.moto_on ? 'bike' : s.scoot_on ? 'scooter' : s.on_trap ? 'trap' : s.in_car ? 'car' : 'foot'
}

// The run record (the snapshot's `record`, `key:n` by commas: harness/docs/record.md) as counts:
// people hurt and killed (all weapons together), police among them, chases, arrests, wrecks,
// police cars wrecked, jobs, horse jobs, stop-and-searches. The story's own keys are left out.
export const REC = ['hurt', 'killed', 'pc', 'ch', 'ar', 'wr', 'cw', 'jb', 'hs', 'se']
export function recordCounts(record = '') {
  const c = {}
  for (const k of REC) c[k] = 0
  for (const kv of String(record || '').split(',')) {
    const [k, v] = kv.split(':')
    const n = Number(v) || 0
    if (/^h[0-3]$/.test(k)) c.hurt += n
    else if (/^k[0-3]$/.test(k)) c.killed += n
    else if (REC.includes(k)) c[k] += n
  }
  return c
}
// What went up between two records (only what did; null when nothing did)
export function recordRise(prev, next) {
  const a = recordCounts(prev), b = recordCounts(next), out = {}
  for (const k of REC) if (b[k] > a[k]) out[k] = b[k] - a[k]
  return Object.keys(out).length ? out : null
}

// `tick`: a minute's heartbeat (or what there was of one, at the end); `act` seconds of active
// play, `mode` what he was on (modeOf) and `district` where at its end, `rec` what the run record
// rose by in it; `fps`, `ft` (frame times) and `mem` (the game's memory, MB) only in perf-sampled
// sessions
export function tickEvent({ t = 0, act = 0, q = null, mode = 'foot', district = '', scene = '', rec = null, fps = null, ft = null, mem = null } = {}) {
  const e = { k: 'tick', t: Math.round(t), act: Math.round(act), q, mode: cap(mode, 12) || 'foot', district: cap(district, 40) || '', scene: cap(scene, 40) || '' }
  if (rec) e.rec = rec
  if (fps) e.fps = fps
  if (ft) e.ft = ft
  if (typeof mem === 'number' && mem > 0) e.mem = Math.round(mem)
  return e
}

// minutes of active play as a bucket
export function bucket(playS) {
  const m = (Number(playS) || 0) / 60
  return m <= 0 ? '0' : m < 1 ? '0-1' : m < 5 ? '1-5' : m < 15 ? '5-15' : m < 30 ? '15-30' : m < 60 ? '30-60' : '60+'
}

// How far the visit got, furthest first: the page ran, the check passed, the module came, the
// wasm started, everything downloaded, PLAY pressed
export const STAGES = ['page', 'gpu', 'mod', 'wasm', 'loaded', 'play']
export const furthest = (a, b) => (STAGES.indexOf(b) > STAGES.indexOf(a) ? b : a)
// How it stopped, if it did (beta.js's page)
export const STOPS = ['nogpu', 'noadapter', 'short', 'load', 'panic', 'lost']

// The visit so far, for `sum` (each time the page is hidden) and `end` (when it goes): `stage`
// (STAGES), `stop` (STOPS), `p` the download % at the last report, `ms` the load's phases reached,
// `title_s` seconds on the title screen before PLAY (or before leaving it), the play so far and,
// once played, what he was doing at the end: `mode`, `district`, `heat`, the story's
// `stage_id`, `input` (mouse, pad, touch) and `since_fail_s` (seconds since the run record last
// counted an arrest or a wreck). Errors: the counts of each fingerprint (8 at most).
export function visitSummary({ stage = 'page', stop = null, p = null, marks = {}, titleS = null, playS = 0, scenes = 0, eggs = [], errs = {}, last = null, q = null } = {}) {
  const e = { stage: STAGES.includes(stage) ? stage : 'page' }
  if (STOPS.includes(stop)) e.stop = stop
  if (typeof p === 'number') e.p = Math.round(Math.max(0, Math.min(1, p)) * 100)
  const ms = msOf(marks)
  if (Object.keys(ms).length) e.ms = ms
  if (typeof titleS === 'number') e.title_s = Math.round(titleS)
  e.play_s = Math.round(playS)
  e.bucket = bucket(playS)
  e.scenes = scenes
  e.eggs = [...eggs]
  const counts = {}
  for (const [fp, n] of Object.entries(errs).slice(0, 8)) counts[fp] = n
  e.errs = counts
  if (q) e.q = q
  if (last) {
    e.mode = cap(last.mode, 12) || 'foot'
    if (last.district) e.district = cap(last.district, 40)
    if (typeof last.heat === 'number') e.heat = last.heat
    if (last.stageId) e.stage_id = cap(last.stageId, 40)
    if (['mouse', 'pad', 'touch'].includes(last.input)) e.input = last.input
    if (typeof last.sinceFailS === 'number') e.since_fail_s = Math.round(last.sinceFailS)
  }
  return e
}
// `sum`: the visit so far, each time the page is hidden (a phone or an in-app browser may end it
// there without `pagehide`); an analysis keeps the last of a session
export const sumEvent = ({ t = 0, ...v } = {}) => ({ k: 'sum', t: Math.round(t), ...visitSummary(v) })
// `end`: the same, as the page goes (`why`: pagehide)
export const endEvent = ({ t = 0, why = 'pagehide', ...v } = {}) => ({ k: 'end', t: Math.round(t), why, ...visitSummary(v) })

// `ux`: a button on the "can't run it" page (beta.js `uxTaps`): copy (debug info), feedback, reload
export const UX = ['copy', 'feedback', 'reload']
export const uxEvent = ({ t = 0, what = '' } = {}) => ({ k: 'ux', t: Math.round(t), what: UX.includes(what) ? what : 'other' })

// `set`: a setting changed by the player: graphics (low medium high), hints (on off)
export const SETTINGS = ['graphics', 'hints']
export const setEvent = ({ t = 0, what = '', from = '', to = '' } = {}) => ({ k: 'set', t: Math.round(t), what: SETTINGS.includes(what) ? what : 'other', from: cap(String(from), 12), to: cap(String(to), 12) })

// ---------------------------------------------------------------- errors
// The message with what could be a player's own words or a machine's details taken out: quoted
// text, URLs, long hex runs; the first line only, at most 200 characters
export function scrubMessage(msg) {
  return String(msg == null ? '' : msg).split('\n')[0]
    .replace(/"[^"]*"|'[^']*'|`[^`]*`|“[^”]*”/g, '"…"')
    .replace(/\b[a-z][a-z0-9+.-]*:\/\/\S+/gi, '<url>')
    .replace(/\b(0x)?[0-9a-f]{8,}\b/gi, '<hex>')
    .slice(0, 200)
}
// For the fingerprint, also the numbers that change from one run to the next, keeping a
// file:line:col where the panic was
export function normalise(msg) {
  const keep = []
  // (each kept place stands in as \u0001 and a letter while the numbers go)
  const s = scrubMessage(msg).replace(/[\w./-]+\.\w+:\d+:\d+/g, (m) => { keep.push(m); return '\u0001' + String.fromCharCode(65 + keep.length - 1) })
  return s.replace(/\d+(\.\d+)?/g, 'N').replace(/\u0001([A-Z])/g, (_, c) => keep[c.charCodeAt(0) - 65])
}
// 32-bit FNV-1a in hex of the kind and the normalised message
export function fingerprint(kind, msg) {
  let h = 0x811c9dc5
  const s = `${kind}|${normalise(msg)}`
  for (let i = 0; i < s.length; i++) { h ^= s.charCodeAt(i); h = Math.imul(h, 0x01000193) >>> 0 }
  return h.toString(16).padStart(8, '0')
}
export function errEvent({ t = 0, kind = 'console', msg = '' } = {}) {
  return { k: 'err', t: Math.round(t), kind, fp: fingerprint(kind, msg), msg: scrubMessage(msg), n: 1 }
}

// ---------------------------------------------------------------- milestones from the snapshot
// The `ms` events between two snapshots (`prev` null: the first), each id once a session
// (`seen`: a Set kept by the caller). Scenes by `story_scene`; eggs by their fields; firsts by
// `in_car` (a motor) and `on_trap` (the trap).
export function diffSnapshot(prev, next, seen, t = 0) {
  const out = []
  if (!next || typeof next !== 'object') return out
  const p = prev || {}
  const once = (m, id) => { const key = m + ':' + id; if (seen.has(key)) return; seen.add(key); out.push({ k: 'ms', t: Math.round(t), m, id: cap(id, 40) }) }
  const rose = (f) => !!next[f] && !p[f]
  const grew = (f) => (Number(next[f]) || 0) > (Number(p[f]) || 0)
  if (next.story_scene && next.story_scene !== p.story_scene) once('scene', String(next.story_scene))
  if (prev) {
    if (rose('clocks_found')) once('egg', 'clocks')
    if (grew('eggs_picked')) once('egg', 'mushroom')
    if (rose('eggs_genie')) once('egg', 'genie')
    if (grew('eggs_yard_said')) once('egg', 'yardman')
    if (next.eggs_arcade && next.eggs_arcade !== 'idle' && (p.eggs_arcade === 'idle' || !p.eggs_arcade)) once('egg', 'arcade')
    if (grew('derby_played')) once('egg', 'derby')
    if (rose('in_car')) once('first', 'car')
    if (rose('on_trap')) once('first', 'trap')
  }
  return out
}
// the eggs and scenes found so far (for `end`)
export const eggsSeen = (seen) => [...seen].filter((k) => k.startsWith('egg:')).map((k) => k.slice(4))
export const scenesSeen = (seen) => [...seen].filter((k) => k.startsWith('scene:')).length

// ---------------------------------------------------------------- the queue and the envelope
// Adds `ev` to `queue` (in place), dropping the oldest tick (else the oldest non-funnel event)
// past MAX_QUEUE. Returns the queue.
export function enqueue(queue, ev, max = MAX_QUEUE) {
  queue.push(ev)
  while (queue.length > max) {
    let i = queue.findIndex((e) => e.k === 'tick')
    if (i < 0) i = queue.findIndex((e) => !FUNNEL.has(e.k))
    if (i < 0) i = 0
    queue.splice(i, 1)
  }
  return queue
}

// The next batch's body from the front of `queue`: at most MAX_EVENTS, and fewer if the body
// would pass MAX_BYTES (one event always goes). Returns { body, n } (n events taken; the caller
// removes them), or null with nothing queued. `wd`: the daemon sets a batch aside as a bot's when
// any of its events says `wd: true`, batch by batch, so a webdriver's (or the author's own,
// `?stats=internal`) says so in every batch, on its first event.
export function pack(queue, { sid, seq, ver, t, wd = false }, maxEvents = MAX_EVENTS, maxBytes = MAX_BYTES) {
  let n = Math.min(queue.length, maxEvents)
  if (!n) return null
  for (;;) {
    const evs = queue.slice(0, n)
    if (wd && !evs[0].wd) evs[0] = { ...evs[0], wd: true }
    const body = JSON.stringify({ v: SCHEMA, sid, seq, ver, t: Math.round(t), evs })
    if (body.length <= maxBytes || n === 1) return { body, n }
    n = Math.max(1, Math.floor(n / 2))
  }
}

// A session id: 16 base62 characters from `bytes` (16 random bytes: crypto.getRandomValues)
const B62 = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789'
export const sessionId = (bytes) => Array.from(bytes, (b) => B62[b % 62]).join('')

// ---------------------------------------------------------------- the contract, checked here too
// Whether an event keeps to the client doc's flattening rules (what the daemon would keep): ''
// when it does, else why not. The tests run every builder's output through it.
const FIELD = /^[a-z][a-z0-9_]*$/, CHILD = /^[a-z0-9_]+$/
export function contractProblem(ev) {
  if (!ev || typeof ev !== 'object' || Array.isArray(ev)) return 'not an object'
  if (typeof ev.k !== 'string' || !/^[a-z][a-z0-9_.:-]{0,31}$/.test(ev.k)) return 'bad k'
  if (ev.t !== undefined && typeof ev.t !== 'number') return 'bad t'
  let labels = 0, measures = 0
  const scalar = (key, v) => {
    if (key.length > 48) return `key ${key} too long`
    if (v === null) return ''
    if (typeof v === 'number') { if (!Number.isFinite(v)) return `${key} not finite`; measures++; return '' }
    if (typeof v === 'string' || typeof v === 'boolean') { labels++; return '' }
    if (Array.isArray(v)) { if (v.some((x) => x !== null && typeof x === 'object')) return `${key}: an array of objects`; labels++; return '' }
    return `${key}: too deep`
  }
  for (const [key, v] of Object.entries(ev)) {
    if (key === 'k' || key === 't') continue
    if (!FIELD.test(key)) return `bad field name ${key}`
    if (v && typeof v === 'object' && !Array.isArray(v)) {
      for (const [c, cv] of Object.entries(v)) {
        if (!CHILD.test(c)) return `bad child name ${key}.${c}`
        if (cv && typeof cv === 'object' && !Array.isArray(cv)) return `${key}.${c}: too deep`
        const why = scalar(`${key}.${c}`, cv)
        if (why) return why
      }
    } else { const why = scalar(key, v); if (why) return why }
  }
  if (labels > 24) return `${labels} labels (24 at most)`
  if (measures > 24) return `${measures} measures (24 at most)`
  return ''
}
