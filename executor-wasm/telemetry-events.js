// The anonymous stats' events, as pure functions (no DOM, no globals): telemetry.js gathers what
// they need from the page and sends what they build. The contract is sentinalysis's
// (version2/docs/telemetry-client.md: the envelope, the flattening rules, the limits); the plan is
// docs/TELEMETRY_PLAN.md. Tested with node: harness/telemetry/events.test.mjs.

export const SCHEMA = 1
// a batch: at most this many events, and about this many bytes (the server refuses over 8 KB)
export const MAX_EVENTS = 30
export const MAX_BYTES = 4096
// the queue in memory: past this the oldest tick goes first, then the oldest other (never the funnel)
export const MAX_QUEUE = 100
// the funnel's events, never dropped from the queue
const FUNNEL = new Set(['start', 'gpu', 'load', 'play'])

// The snapshot fields (window.__hwSnap) these builders read. A test checks each is documented in
// harness/docs/ or harness/README.md, so a renamed field fails a test rather than emptying a panel.
export const READS = ['story_scene', 'story_done', 'clocks_found', 'eggs_picked', 'eggs_genie', 'eggs_yard_said', 'eggs_arcade', 'derby_played', 'in_car', 'on_trap', 'fps']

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
  const ask = asks.includes('0') ? '0' : asks.includes('1') ? '1' : null
  if (!url) return 'config'
  if (ask === '0') return 'query'
  if (stored === 'off') return 'switch'
  if (gpc === true) return 'gpc'
  if (dnt === '1' || dnt === 'yes') return 'dnt'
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
  return null
}

const cap = (s, n = 64) => (s == null || s === '' ? null : String(s).replace(/[\u0000-\u001f\u007f]/g, '').slice(0, n))
// The campaign from the address (`utm_*`, or the short `?c=ig-launch`) and the referrer's host
// only (never its path, and not this site's own). `ownHost`: location.hostname.
export function parseCampaign(query = '', referrer = '', ua = '', ownHost = '') {
  const q = new URLSearchParams(query)
  const src = { s: cap(q.get('utm_source')), m: cap(q.get('utm_medium')), c: cap(q.get('utm_campaign') || q.get('c')), ct: cap(q.get('utm_content')), ref: null, app: inAppBrowser(ua) }
  if (!src.s && !q.get('utm_campaign') && /^ig/i.test(q.get('c') || '')) src.s = 'instagram'
  try {
    const host = referrer ? new URL(referrer).hostname.toLowerCase() : ''
    if (host && host !== String(ownHost).toLowerCase()) src.ref = cap(host)
  } catch (e) { /* not a URL: no referrer */ }
  if (src.s) src.s = src.s.toLowerCase()
  return src
}

// The browser and system as short words (beta.js `browser()` says "an unknown browser"); Xbox by
// its own token in the user agent (the Xbox target)
export function deviceInfo({ kind = 'desktop', browser = {}, ua = '', screenW = 0, screenH = 0, dpr = 1, touch = false, lang = '' } = {}) {
  const os = /Xbox/.test(ua) ? 'Xbox' : /^an? /.test(browser.os || '') || !browser.os ? 'other' : browser.os
  const br = /^an? /.test(browser.name || '') || !browser.name ? 'other' : browser.name
  return { kind, os, br, brv: Number(browser.ver) || 0, scr: classifyScreen(screenW, screenH), dpr: classifyDpr(dpr), touch: !!touch, lang: String(lang || '').split('-')[0].toLowerCase().slice(0, 8) || null }
}

// `start`: what counts a visit
export function startEvent({ t = 0, version = {}, src = {}, dev = {}, quality = {}, ret = false, wd = false } = {}) {
  return { k: 'start', t: Math.round(t), build: { beta: Number(version.beta) || 0, hash: cap(version.hash, 16) || 'dev', dirty: !!version.dirty }, src, dev, q: { level: quality.level || null, from: quality.from || null }, ret: !!ret, wd: !!wd }
}

// `gpu`: what the check found (beta.js `preflight()`): `no` is its answer (null: fine), `adapter`
// beta.gpu.adapter, `needs` beta.NEEDS. Vendor and architecture only (never the device string or
// description), and the names of the limits it falls short on, never their values.
export function gpuEvent({ t = 0, no = null, adapter = null, needs = { limits: {} } } = {}) {
  const ok = no ? (['nogpu', 'noadapter', 'short'].includes(no.why) ? no.why : 'noadapter') : 'ok'
  const short = []
  if (adapter && adapter.limits) for (const [k, v] of Object.entries(needs.limits || {})) if (!(adapter.limits[k] >= v)) short.push(k)
  return { k: 'gpu', t: Math.round(t), ok, vendor: cap(adapter && adapter.vendor, 32), arch: cap(adapter && adapter.architecture, 32), fallback: !!(adapter && adapter.fallback), short }
}

// `load`: done (`marks`: page ms at each phase: pre, mod, wasm, assets) or failed (`why`)
export function loadEvent({ t = 0, ok = true, marks = {}, why = '' } = {}) {
  if (!ok) return { k: 'load', t: Math.round(t), ok: false, why: why || 'load' }
  const ms = {}
  for (const k of ['pre', 'mod', 'wasm', 'assets']) if (typeof marks[k] === 'number') ms[k] = Math.round(marks[k])
  return { k: 'load', t: Math.round(t), ok: true, ms }
}

export function playEvent({ t = 0, how = 'new', input = 'mouse' } = {}) {
  return { k: 'play', t: Math.round(t), how: how === 'continue' ? 'continue' : 'new', input: ['mouse', 'pad', 'touch'].includes(input) ? input : 'mouse' }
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

// `tick`: a minute's heartbeat (or what there was of one, at the end); `act` seconds of active
// play; `fps` only in perf-sampled sessions
export function tickEvent({ t = 0, act = 0, q = null, inCar = false, scene = '', fps = null } = {}) {
  const e = { k: 'tick', t: Math.round(t), act: Math.round(act), q, in_car: !!inCar, scene: cap(scene, 40) || '' }
  if (fps) e.fps = fps
  return e
}

// minutes of active play as a bucket
export function bucket(playS) {
  const m = (Number(playS) || 0) / 60
  return m <= 0 ? '0' : m < 1 ? '0-1' : m < 5 ? '1-5' : m < 15 ? '5-15' : m < 30 ? '15-30' : m < 60 ? '30-60' : '60+'
}

export function endEvent({ t = 0, why = 'pagehide', playS = 0, scenes = 0, eggs = [], errs = {} } = {}) {
  const counts = {}
  for (const [fp, n] of Object.entries(errs).slice(0, 10)) counts[fp] = n
  return { k: 'end', t: Math.round(t), why, play_s: Math.round(playS), bucket: bucket(playS), scenes, eggs: [...eggs], errs: counts }
}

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
// removes them), or null with nothing queued.
export function pack(queue, { sid, seq, ver, t }, maxEvents = MAX_EVENTS, maxBytes = MAX_BYTES) {
  let n = Math.min(queue.length, maxEvents)
  if (!n) return null
  for (;;) {
    const body = JSON.stringify({ v: SCHEMA, sid, seq, ver, t: Math.round(t), evs: queue.slice(0, n) })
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
