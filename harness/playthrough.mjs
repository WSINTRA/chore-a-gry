#!/usr/bin/env node
// Playthrough evaluation: plays every story scene as a player would, at real speed, films it,
// logs the game every few frames, finds bugs in the log, and writes a report with the videos,
// the timelines and the findings. See harness/docs/playthrough.md.
//
//   node playthrough.mjs                              every scene, one fresh page each
//   node playthrough.mjs --scene 01,02,08             only these (prefixes of the scene ids)
//   node playthrough.mjs --continuous                 01 straight through into the next scenes
//   node playthrough.mjs --continuous --scene 05      ... from 05 on (--until 08 to stop after 08)
//   node playthrough.mjs --analyse <batch>            re-run the checks on a batch's logs, rebuild the report
//   node playthrough.mjs --report <batch>             rebuild report.html only (after editing visual.json)
//   node playthrough.mjs --sheets <batch>             redo the frames and contact sheets from the videos
//
// Options: --client webgpu (webgpu), --batch <name> (<client>-<date>), --every N (log every
//          N frames, 3), --max-minutes M (wall-clock limit per scene, 45; continuous 300),
//          --no-travel (jump with `story goto` as the scenarios do, for comparison),
//          --keep-frames (leave the captured frames), --size 1280x720, --stop-on-fail (continuous:
//          stop at a scene that did not finish instead of carrying on into the next)
// The days before the fair (between 04 and 05, 05 and 06) are played a block at a time with a
// goal each, tried again and diagnosed (the game's fault or the tool's) when it is not met, and
// given up with a fallback after three tries (`playDays`).
// Output: out/playthrough/<batch>/<scene>/ video.mp4 (+ video-small.mp4), log.jsonl, meta.json,
//         findings.json, frames/ (one a second), ev/ (each line and cut), sheets/; and
//         out/playthrough/<batch>/report.html, findings.json, tasks-draft.md.
//         Findings from looking at the frames go in <batch>/visual.json (merged into the report).
//
// How it plays: the scene's generated scenario (scenarios/story-<scene>.hw) is the script, re-played
// here through window.hwTest the way hw.mjs does, with three changes: cut scenes and conversations
// play out (no seeking, skipping or clicking on), a choice stays on screen 3 s before it is taken,
// and every `story goto` / `job goto` (the scenarios' jump to where the stage wants him) becomes a
// journey: a route over the town's road network (the page's own map data) walked, driven or ridden
// with the keys and the mouse, in real time. A journey that cannot get there falls back to the
// jump and says so in the log. Box fights keep `box auto on`; a `story mount` is a walk to the
// scene's vehicle and F.
//
// It touches neither hw.mjs, the page nor the core: an init script wraps the page's `window.hw`
// bridge (clock, story panel, toasts, voice, music, console) and logs the snapshot every N frames.
// Filming is cutscenes.mjs's: the DevTools screencast, every picture placed on the game clock,
// so the video is real time whatever the frame rate. The sound track is rebuilt on the game clock
// from what the page was told to play: the voice takes and the score (not the synthesised effects).
import http from 'node:http'
import fs from 'node:fs'
import path from 'node:path'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const ROOT = path.resolve(HERE, '..')
const WEB = path.join(ROOT, 'executor-wasm')
const OUT = process.env.PLAYTHROUGH_OUT || path.join(HERE, 'out', 'playthrough')
const FPS = 30

// ------------------------------------------------------------------ options
const argv = process.argv.slice(2)
const flag = (name, dflt) => { const i = argv.indexOf('--' + name); if (i < 0) return dflt; const v = argv[i + 1]; argv.splice(i, 2); return v }
const has = (name) => { const i = argv.indexOf('--' + name); if (i < 0) return false; argv.splice(i, 1); return true }
const client = flag('client', process.env.HW_CLIENT || 'webgpu')
const [W, H] = flag('size', '1280x720').split('x').map(Number)
const continuous = has('continuous')
const sceneArg = flag('scene', '')
const untilArg = flag('until', '')
const EVERY = Number(flag('every', '3'))
const keepFrames = has('keep-frames')
const noTravel = has('no-travel')
const stopOnFail = has('stop-on-fail')
const analyseBatch = flag('analyse', null) || flag('analyze', null)
const reportBatch = flag('report', null)
const sheetsBatch = flag('sheets', null)
const MAX_MIN = Number(flag('max-minutes', continuous ? '300' : '45'))
const batch = flag('batch', `${client}-${new Date().toISOString().slice(0, 10)}`)

// ------------------------------------------------------------------ story files
function sceneIds() {
  return fs.readdirSync(path.join(HERE, 'scenarios')).filter((f) => /^story-.*\.hw$/.test(f)).map((f) => f.slice(6, -3)).sort()
}
function sceneInfo(id) {
  const f = path.join(ROOT, 'story', 'scenes', `${id}.txt`)
  const info = { id, title: id, stages: [] }
  if (!fs.existsSync(f)) return info
  for (const l of fs.readFileSync(f, 'utf8').split('\n')) {
    let m
    if ((m = /^title\s+"([^"]*)"/.exec(l))) info.title = m[1]
    if ((m = /^stage\s+(\S+)\s+(\S+)\s*(.*)$/.exec(l))) info.stages.push({ id: m[1], verb: m[2], args: m[3] })
    if ((m = /^time\s+(\S+)/.exec(l))) info.hour = Number(m[1])
    if ((m = /^start\s+(\S+)(\s+teleport)?/.exec(l))) info.teleport = !!m[2]
  }
  return info
}
// The week before the fair (core/src/story/director/days.rs) is lived between 04 and 05, and
// between 05 and 06, with no scene playing: a continuous run plays it as chapters of their own,
// the parts of scenarios/days.hw marked `#@ part <n>` (its `#@ standalone` lines, its own setting
// up and short cuts, are left out). Each part ends where the scene after it begins by itself.
const DAYS_PARTS = [
  { id: 'days-1', after: '04-the-old-man', until: '05-crossing-over', title: 'The week before the fair: Monday evening to Wednesday' },
  { id: 'days-2', after: '05-crossing-over', until: '06-market-day', title: 'The week before the fair: Wednesday night to Thursday' },
]
function daysPart(n) {
  const out = []
  let on = false
  for (const l of fs.readFileSync(path.join(HERE, 'scenarios', 'days.hw'), 'utf8').split('\n')) {
    const m = /^#@\s*(part\s+(\d+)|standalone)/.exec(l.trim())
    if (m) { on = m[2] === String(n); continue }
    if (on) out.push(l)
  }
  return out.join('\n')
}
// A part of the days cut into its blocks (`# --- <what>` lines: a night's sleep, the chores, a
// day's graft, an evening), each with its goal: the condition of its last `until` (the day after,
// the errand done, the job paid, the next scene begun). The playthrough plays a block, checks
// its goal, and tries it again, or falls back, when it is not met.
function daysBlocks(n) {
  const blocks = []
  let cur = null
  for (const l of daysPart(n).split('\n')) {
    const m = /^#\s*---\s*(.*)$/.exec(l.trim())
    if (m) { cur = { name: m[1].replace(/[:,].*$/, '').trim() || `block ${blocks.length + 1}`, title: m[1].trim(), text: [] }; blocks.push(cur); continue }
    if (!cur) { cur = { name: 'start', title: 'start', text: [] }; blocks.push(cur) }
    cur.text.push(l)
  }
  for (const b of blocks) {
    b.text = b.text.join('\n')
    const untils = [...b.text.matchAll(/^\s*until\s+(\S+)\s+(\S+)\s+(\S+)/gm)]
    const last = untils[untils.length - 1]
    b.goal = last ? [last[1], last[2], last[3]] : null
    // what kind of block: a night (the day after, or the next scene, after F at the bed), the
    // board's job, an errand
    b.kind = /story want bed/.test(b.text) ? 'bed' : /story want board/.test(b.text) ? 'job' : 'errand'
    const w = /story want (\S+)/.exec(b.text)
    b.want = w ? w[1] : ''
  }
  return blocks.filter((b) => b.text.trim())
}
function manifest() { try { return JSON.parse(fs.readFileSync(path.join(ROOT, 'voice', 'manifest.json'), 'utf8')) } catch (e) { return { takes: {}, music: [] } } }

// ------------------------------------------------------------------ the scenario, changed for playing through
// Returns steps; `# stage <id> (<verb> <n>)` comments become `stage` markers so that a journey knows
// what kind of stage it is in.
function playSteps(text, scene, opts) {
  const steps = []
  let verb = '', afterSeek = false, dropTapF = false
  const lines = text.split('\n')
  for (let i = 0; i < lines.length; i++) {
    const full = lines[i]
    const sm = /^#\s*stage\s+(\S+)\s+\((\S+)\s+(\d+)\)/.exec(full.trim())
    if (sm) { verb = sm[2]; steps.push({ op: 'stage', args: [sm[1], sm[2], sm[3]], raw: full.trim() }); continue }
    for (const part of full.replace(/#.*/, '').split(';')) {
      const l = part.trim()
      if (!l) continue
      const [op, ...args] = l.split(/\s+/)
      // the days: the scenario's `tp` beside the job's vehicle and `tap f` are a walk to it and F
      // (`mountwalk`, which presses F itself), with `job goto` (beside it) if that fails
      if (opts.days && !noTravel && op === 'tp') { steps.push({ op: 'walkf', args, raw: l }); dropTapF = true; continue }
      if (dropTapF && op === 'tap' && args[0] === 'f') { dropTapF = false; continue }
      // (the days: `tap f` to get in again, after the bales, is a walk back to where he left his
      // motor and F; the scenario's `job goto` had put him beside it)
      if (opts.days && !noTravel && op === 'tap' && args[0] === 'f' && /^\s*until\s+in_car\s+==\s+true/.test(lines[i + 1] || '')) { steps.push({ op: 'boardcar', args: [], raw: l }); continue }
      // (the generator writes `story seek X; wait 0.3; story seek X; wait 0.9` for each held shot)
      if (op === 'story' && args[0] === 'seek') { afterSeek = true; continue }
      if (op === 'wait' && afterSeek) { afterSeek = false; continue }
      afterSeek = false
      if (op === 'story' && (args[0] === 'play' || args[0] === 'next')) continue
      if (op === 'tap' && args[0] === 'space') continue
      // (the scenario's made-up record is not the player's: not played, logged as `step_skipped`)
      if (op === 'record' && args[0] === 'demo') { steps.push({ op: 'unplayed', args, raw: l }); continue }
      if (op === 'shot' || op === 'burst') { steps.push({ op: 'note', args: [args[0] || 'shot'], raw: l }); continue }
      if (op === 'expect' || op === 'state') { steps.push({ op: 'check', args, raw: l, kind: op }); continue }
      if (opts.followOn && op === 'story' && args[0] === 'reset') continue
      if (opts.followOn && op === 'story' && args[0] === 'start') { steps.push({ op: 'await-scene', args: [args[1]], raw: l }); continue }
      if (op === 'until') {
        const t = Number(args[3] ?? 15)
        const long = args[0] === 'story_mode' && args[1] === '!=' && args[2] === 'cut'
        steps.push({ op, args: [args[0], args[1], args[2], String(long ? 900 : Math.max(30, t * 4))], raw: l })
        if (args[0] === 'story_done') steps.push({ op: 'wait', args: ['2.0'], raw: 'wait 2.0' })
        continue
      }
      if (op === 'tap' && /^[1-4]$/.test(args[0])) steps.push({ op: 'wait', args: ['3.0'], raw: 'wait 3.0 (the choice on screen)' })
      if (!noTravel && op === 'story' && args[0] === 'goto') { steps.push({ op: verb === 'passenger' ? 'ridealong' : 'travel', args: ['story', verb], raw: l }); continue }
      // getting on the scene's vehicle: walk to it and get up, as a player would (the scenario sits him on it wherever he is)
      if (!noTravel && op === 'story' && args[0] === 'mount') { steps.push({ op: 'mountwalk', args: [args[1]], raw: l }); continue }
      if (!noTravel && op === 'job' && args[0] === 'goto') { steps.push({ op: 'travel', args: ['job', verb], raw: l }); continue }
      steps.push({ op, args, raw: l })
    }
  }
  return steps
}

function compare(actual, op, wanted) {
  if (actual === undefined) return false
  const w = wanted === 'true' ? true : wanted === 'false' ? false : isNaN(Number(wanted)) ? wanted : Number(wanted)
  switch (op) {
    case '==': case '=': return actual === w
    case '!=': return actual !== w
    case '>': return actual > w
    case '<': return actual < w
    case '>=': return actual >= w
    case '<=': return actual <= w
    case '~': return String(actual).toLowerCase().includes(String(w).toLowerCase())
  }
  return false
}

// ------------------------------------------------------------------ static server (as hw.mjs serves the page) + the batch folder
const MIME = { '.html': 'text/html', '.js': 'text/javascript', '.mjs': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.png': 'image/png', '.jpg': 'image/jpeg', '.json': 'application/json', '.registry': 'application/json', '.hwm': 'application/octet-stream', '.wav': 'audio/wav', '.ogg': 'audio/ogg', '.opus': 'audio/ogg', '.mp3': 'audio/mpeg', '.m4a': 'audio/mp4', '.flac': 'audio/flac' }
function serve() {
  const server = http.createServer((req, res) => {
    const p = decodeURIComponent(new URL(req.url, 'http://x').pathname)
    let file
    if (p.startsWith('/__pt/')) file = path.join(OUT, p.slice(6))
    else file = path.join(WEB, p === '/' ? 'index.html' : p)
    if (!file.startsWith(WEB) && !file.startsWith(OUT)) { res.writeHead(403); return res.end() }
    if (p === '/music/index.json' && !fs.existsSync(file)) {
      const list = []
      const walk = (dir, rel) => { for (const f of fs.readdirSync(dir, { withFileTypes: true })) { if (f.isDirectory()) walk(path.join(dir, f.name), rel + f.name + '/'); else if (/\.(opus|ogg|mp3|m4a|flac|wav)$/i.test(f.name)) list.push(rel + f.name) } }
      try { walk(path.join(WEB, 'music'), '') } catch (e) { /* no music on this machine */ }
      res.writeHead(200, { 'content-type': 'application/json', 'cache-control': 'no-store' })
      return res.end(JSON.stringify(list))
    }
    fs.readFile(file, (err, data) => {
      if (err) { res.writeHead(404); return res.end('not found') }
      const head = { 'content-type': MIME[path.extname(file).toLowerCase()] || 'application/octet-stream', 'cache-control': 'no-store', 'accept-ranges': 'bytes' }
      const m = /^bytes=(\d*)-(\d*)$/.exec(req.headers.range || '')
      if (m && (m[1] || m[2]) && data.length) {
        const a = m[1] ? Number(m[1]) : Math.max(0, data.length - Number(m[2]))
        const b = m[1] && m[2] ? Math.min(Number(m[2]), data.length - 1) : data.length - 1
        if (a > b) { res.writeHead(416, { 'content-range': `bytes */${data.length}` }); return res.end() }
        res.writeHead(206, { ...head, 'content-range': `bytes ${a}-${b}/${data.length}` })
        return res.end(data.subarray(a, b + 1))
      }
      res.writeHead(200, head)
      res.end(data)
    })
  })
  return new Promise((resolve) => server.listen(0, '127.0.0.1', () => resolve({ server, port: server.address().port })))
}

// ------------------------------------------------------------------ in the page: the logger and the driver
// (an init script: it runs before main.js, wraps window.hw when main.js sets it, and steers the
// player when a journey is under way)
const LOG_KEYS = ['t', 'fps', 'x', 'y', 'z', 'heading', 'speed', 'hp', 'dead', 'ragdoll', 'in_car', 'car_kmh', 'car_hp', 'car_tilt', 'car_wet', 'car_upper', 'boarding', 'heat', 'cops', 'cars', 'humans', 'humans_in_walls', 'in_wall', 'props', 'cells', 'nodes', 'district', 'place', 'street', 'cam', 'cam_yaw', 'hour', 'move', 'on', 'air_h', 'ahead', 'stamina', 'prompt', 'time_scale',
  'job', 'job_stage', 'job_stages', 'job_text', 'job_tx', 'job_tz', 'job_dist', 'job_last', 'job_in_car', 'job_timer', 'box_lock', 'box_foes', 'box_kos', 'box_landed', 'box_taken', 'bout', 'bout_result', 'gang_cars', 'gang_threat', 'gang_lads', 'search', 'searches', 'traps', 'horses', 'trap_dist', 'horse_dist', 'horses_near', 'trap_pops', 'pops', 'pop_last', 'people_pops', 'on_trap', 'gait', 'swim', 'stealth', 'alarm', 'caught', 'indoor', 'room', 'fov',
  'story_scene', 'story_stage', 'story_stage_id', 'story_n', 'story_mode', 'story_cut', 'story_shot', 'story_line', 'story_control', 'story_errors']
const LONG_KEYS = ['story_flags', 'story_known', 'story_words', 'story_done', 'story_text']
const HUD_IDS = ['map', 'job', 'prompt', 'toast', 'big', 'sobj', 'choices', 'fight', 'search', 'banner', 'heat', 'cash', 'weapon', 'rep', 'gang', 'radio', 'work', 'hp', 'ar', 'st', 'spd', 'carhp', 'district', 'street', 'stitle', 'spaper']

function initScript(every) {
  return `(() => {
  const P = window.__pt = { ev: [], log: [], clk: [], clock: 0, places: null, ap: null, st: {}, every: ${every}, n: 0, sfx: {}, long: {} }
  const ev = (type, data) => P.ev.push([P.clock, type, data])
  P.evf = ev
  const LOG_KEYS = ${JSON.stringify(LOG_KEYS)}, LONG_KEYS = ${JSON.stringify(LONG_KEYS)}, HUD_IDS = ${JSON.stringify(HUD_IDS)}
  for (const k of ['error', 'warn']) { const o = console[k].bind(console); console[k] = (...a) => { try { ev('console.' + k, a.map((x) => (x && x.stack) ? String(x.stack).slice(0, 400) : String(x)).join(' ').slice(0, 600)) } catch (e) {} return o(...a) } }
  addEventListener('error', (e) => ev('pageerror', String(e.message || e).slice(0, 600)))
  addEventListener('unhandledrejection', (e) => ev('pageerror', 'unhandled rejection: ' + String(e.reason).slice(0, 500)))
  const story = (s) => {
    let j; try { j = JSON.parse(s) } catch (e) { return }
    const sub = j.sub ? (j.sub.who || '') + '|' + j.sub.text : ''
    if (sub !== P.st.sub) { P.st.sub = sub; ev('sub', j.sub ? { who: j.sub.who || '', text: String(j.sub.text).slice(0, 300), narr: !!j.sub.narr } : null) }
    P.st.subOn = !!j.sub
    const obj = j.obj || ''; if (obj !== P.st.obj) { P.st.obj = obj; ev('obj', obj) }
    const ch = j.ch ? j.ch.join(' | ') : ''; if (ch !== P.st.ch) { P.st.ch = ch; ev('choices', ch) }
    const ti = j.title ? j.title.join(' / ') : ''; if (ti !== P.st.ti) { P.st.ti = ti; if (ti) ev('title', ti) }
    const lb = !!j.lb; if (lb !== P.st.lb) { P.st.lb = lb; ev('letterbox', lb) }
    P.st.fadeV = j.fade || 0
    const fd = (j.fade || 0) > 0.5; if (fd !== P.st.fd) { P.st.fd = fd; ev('fade', fd) }
    const hint = j.hint || ''; if (hint !== P.st.hint) { P.st.hint = hint; if (hint) ev('hint', hint) }
  }
  const wrap = (h) => {
    const w = (k, f) => { if (typeof h[k] === 'function') h[k] = f(h[k]) }
    w('clock', (f) => (t) => { P.clock = t; return f(t) })
    w('places', (f) => (s) => { P.places = s; return f(s) })
    w('toast', (f) => (s) => { ev('toast', String(s)); return f(s) })
    w('big', (f) => (a, b) => { const k = (a || '') + '|' + (b || ''); if (k !== P.st.big) { P.st.big = k; if (a) ev('big', [String(a), String(b || '')]) } return f(a, b) })
    w('voice', (f) => (t) => { ev('voice', String(t)); if (/^days-neighbours\./.test(String(t))) P.barkAt = P.clock; return f(t) })
    w('music', (f) => (s) => { ev('music', s ? String(s) : ''); return f(s) })
    w('sfx', (f) => (n, v) => { const now = P.clock; if (!(P.sfx[n] > now - 1)) { P.sfx[n] = now; ev('sfx', String(n)) } return f(n, v) })
    w('panel', (f) => (name, s) => { if (name === 'story') story(s); return f(name, s) })
    return h
  }
  let hwObj
  Object.defineProperty(window, 'hw', { configurable: true, get() { return hwObj }, set(v) { hwObj = wrap(v) } })

  const overlap = () => {
    const sub = document.getElementById('sub')
    if (!sub || !sub.checkVisibility({ opacityProperty: true, visibilityProperty: true })) { if (P.st.ov) { P.st.ov = ''; ev('overlap', null) } return }
    const a = sub.lastElementChild ? sub.getBoundingClientRect() : null
    if (!a || a.width < 2) return
    const hits = []
    for (const id of HUD_IDS) {
      const e = document.getElementById(id)
      if (!e || !e.checkVisibility({ opacityProperty: true, visibilityProperty: true })) continue
      // (the WASTED / BUSTED message is a screen-wide tint: what is in the way is its words)
      const b = id === 'big' && e.firstElementChild ? [...e.children].map((c) => c.getBoundingClientRect()).filter((r) => r.width > 1).reduce((u, r) => ({ left: Math.min(u.left, r.left), top: Math.min(u.top, r.top), right: Math.max(u.right, r.right), bottom: Math.max(u.bottom, r.bottom), width: 9, height: 9 }), { left: 1e9, top: 1e9, right: -1e9, bottom: -1e9, width: 0, height: 0 }) : e.getBoundingClientRect()
      if (b.width < 2 || b.height < 2) continue
      const ix = Math.min(a.right, b.right) - Math.max(a.left, b.left), iy = Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top)
      if (ix > 4 && iy > 4) hits.push(id)
    }
    const k = hits.join(',')
    if (k !== (P.st.ov || '')) { P.st.ov = k; ev('overlap', hits.length ? { ids: hits, sub: [a.left, a.top, a.width, a.height].map(Math.round) } : null) }
  }

  // ---------------------------------------------------------------- the driver
  const wrapA = (a) => { while (a > Math.PI) a -= 2 * Math.PI; while (a < -Math.PI) a += 2 * Math.PI; return a }
  const KEYS = ['w', 'a', 's', 'd', 'shift']
  P.keys = {}
  const setKeys = (want) => { const T = window.hwTest; for (const k of KEYS) { const on = want.has(k); if (on !== !!P.keys[k]) { P.keys[k] = on; on ? T.down(k) : T.up(k) } } }
  P.stopDriving = () => { setKeys(new Set()); P.ap = null; P.wayQ = null }
  // the game's way round what is solid (\`way\`, core/src/sim/way.rs): asked, and answered in a
  // later snapshot's \`way\` (points \`x,z;x,z\`, or \`none\`)
  const parseWay = (w) => !w || w === 'none' ? null : w.split(';').map((q) => q.split(',').map(Number))
  const askWay = (s, a, b, r, cb) => {
    if (P.wayQ) return false
    P.wayQ = { prev: s.way, t: P.clock, cb }
    window.hwTest.cmd(\`way \${a[0].toFixed(1)} \${a[1].toFixed(1)} \${b[0].toFixed(1)} \${b[1].toFixed(1)} \${r}\`)
    return true
  }
  const wayAnswer = (s) => {
    const q = P.wayQ
    if (!q || (s.way === q.prev && P.clock - q.t < 0.6)) return
    P.wayQ = null
    try { q.cb(parseWay(s.way)) } catch (e) { ev('ap_error', String(e).slice(0, 200)) }
  }
  // a stretch of the route from point \`i\` to point \`j\` replaced by a way round (the vehicle
  // or the walker is \`r\` wide)
  const reroute = (ap, x, z, j, why) => {
    const s = window.__hwSnap, r = ap.mode === 'foot' ? 0.45 : ap.vehicle === 'horse' ? 1.0 : 1.2
    const to = ap.pts[j]
    return askWay(s, [x, z], to, r, (w) => {
      if (P.ap !== ap) return
      if (!w || w.length < 2) { P.wayNone = (P.wayNone || 0) + 1; ev('ap_way', { why, found: false, at: [Math.round(x), Math.round(z)], to: to.map(Math.round) }); return }
      ap.pts = [...w, ...ap.pts.slice(j + 1)]
      ap.slow = w.length
      ap.i = 0
      ap.trail = []
      // (the way round is better than a guess at a side; and following it is progress)
      ap.dodge = null
      ap.prog = P.clock
      ap.bestLeft = undefined
      ev('ap_way', { why, found: true, pts: w.length, to: to.map(Math.round) })
    })
  }
  const drive = (s) => {
    const ap = P.ap, T = window.hwTest
    if (!s || !T || ap.status !== 'go') return
    // down (knocked down, the car burnt out) or behind a fade (going down, a stage set up
    // again, a teleport): hands off; the journey is planned again from where he comes to
    if (s.dead || (P.st.fadeV || 0) > 0.3) { setKeys(new Set()); ap.rec = null; ap.trail = []; ap.held = P.clock; return }
    if (ap.held) { if (P.clock - ap.held < 0.6) return; ap.held = 0; ap.prog = P.clock }
    wayAnswer(s)
    const now = P.clock, x = s.x, z = s.z
    // a stop and search (core/src/prejudice.rs): he stands for it, as a sensible player does
    // (walking on 14 m is "failing to stop": heat, the police after him, nicked or flogged)
    if (!s.in_car && (s.search === 'approach' || s.search === 'search')) {
      setKeys(new Set()); ap.rec = null; ap.trail = []; ap.dodge = null; ap.prog = now; ap.crawl = 0
      if (!P.searchStood) { P.searchStood = true; P.searchesStood = (P.searchesStood || 0) + 1; ev('search_stood', { at: [Math.round(x), Math.round(z)] }) }
      return
    }
    P.searchStood = false
    // the car on fire (its health gone: it goes up 3 s later): out of it at once
    if (s.in_car && ap.vehicle === 'car' && (s.car_hp ?? 100) <= 2) { setKeys(new Set()); ap.status = 'bail'; ev('ap_bail', { at: [Math.round(x), Math.round(z)], hp: s.car_hp }); return }
    // the last stretch, off the road (a mark behind racking, a door): the way round, once the
    // ground there is built
    { const e = ap.pts[ap.pts.length - 1], n = ap.pts.length
      if (!ap.tailWay && n >= 2 && Math.hypot(e[0] - x, e[1] - z) < 70) { const k = Math.max(0, n - 2), from = k === 0 ? [x, z] : ap.pts[k]; ap.tailWay = true; if (k > 0) askWay(s, from, e, ap.mode === 'foot' ? 0.45 : ap.vehicle === 'horse' ? 1.0 : 1.2, (w) => { if (P.ap === ap && w && w.length > 2) { ap.pts = [...ap.pts.slice(0, k), ...w]; ev('ap_way', { why: 'last stretch', found: true, pts: w.length }) } }) } }
    const pts = ap.pts
    const want = new Set()
    const v = s.in_car ? (s.car_kmh || 0) / 3.6 : (s.speed || 0)
    // where along the route he is (the nearest segment a little way back or ahead)
    let best = 1e9, bi = ap.i, bt = 0
    for (let i = Math.max(0, ap.i - 1); i < Math.min(pts.length - 1, ap.i + 14); i++) {
      const [ax, az] = pts[i], [bx, bz] = pts[i + 1], dx = bx - ax, dz = bz - az, L2 = dx * dx + dz * dz || 1e-6
      let t = ((x - ax) * dx + (z - az) * dz) / L2; t = Math.max(0, Math.min(1, t))
      const d = Math.hypot(x - (ax + dx * t), z - (az + dz * t))
      if (d < best) { best = d; bi = i; bt = t }
    }
    if (bi > ap.i) ap.prog = now
    ap.i = bi
    const end = pts[pts.length - 1], left = Math.hypot(end[0] - x, end[1] - z)
    if (left < (ap.bestLeft ?? 1e9) - 3) { ap.bestLeft = left; ap.prog = now }
    // arrived: stop (a vehicle brakes to a stand)
    if (left < ap.r || ap.stopping) {
      ap.stopping = true
      if (s.in_car && v > 0.8) { want.add('s'); setKeys(want); return }
      setKeys(want); ap.status = 'arrived'; return
    }
    // the point to head for: a little way along the route
    const look = ap.mode === 'foot' ? 3.2 : Math.max(7, v * 1.1)
    let i = bi, rem = look, px = pts[bi][0] + (pts[bi + 1][0] - pts[bi][0]) * bt, pz = pts[bi][1] + (pts[bi + 1][1] - pts[bi][1]) * bt
    let lx = px, lz = pz
    while (true) {
      const nx = pts[i + 1][0], nz = pts[i + 1][1], d = Math.hypot(nx - lx, nz - lz)
      if (d >= rem) { lx += (nx - lx) * rem / d; lz += (nz - lz) * rem / d; break }
      rem -= d; lx = nx; lz = nz; i++
      if (i >= pts.length - 1) break
    }
    // off the route by a lot (knocked aside, a wrong turn): head back to it first
    if (best > 14) { lx = px; lz = pz }
    // steering round what stopped it (a stopped car, a post): the point to head for moved to one
    // side of the route for a few seconds (right first, the overtaking side, then left)
    if (ap.dodge && now < ap.dodge.until) {
      const fx = pts[bi + 1][0] - pts[bi][0], fz = pts[bi + 1][1] - pts[bi][1], L = Math.hypot(fx, fz) || 1
      // (left of the way along the route is (fz, -fx), as the lanes are offset)
      lx += (fz / L) * ap.dodge.side * 3.0; lz += (-fx / L) * ap.dodge.side * 3.0
    } else ap.dodge = null
    const bear = Math.atan2(lx - x, lz - z)
    // unstuck manoeuvres
    if (ap.rec && now < ap.rec.until) {
      const ks = ap.rec.then && now > ap.rec.switchAt ? ap.rec.then : ap.rec.keys
      // (backing up: at a crawl, a few metres, not back down the road)
      for (const k of ks) if (!(ap.rec.crawl && k === 's' && (s.car_kmh || 0) > 9)) want.add(k)
      if (ap.rec.jump && !ap.rec.jumped) { ap.rec.jumped = true; T.tap('space') }
      setKeys(want); return
    }
    ap.rec = null
    // stuck: keys on and going nowhere for a while; at the wheel a knock (the speed gone at
    // once, or the car hurt) counts at once, and so does a crawl against something for 1.5 s
    ap.trail = ap.trail || []
    if (!ap.trail.length || now - ap.trail[ap.trail.length - 1][0] >= 0.5) { ap.trail.push([now, x, z]); if (ap.trail.length > 8) ap.trail.shift() }
    const old = ap.trail[0]
    const moved = old ? Math.hypot(x - old[1], z - old[2]) : 99
    let why = null
    if (s.in_car) {
      const hp = s.car_hp ?? 100
      // (the speed and health of the last second: a knock spreads over a few snapshots)
      ap.vh = (ap.vh || []).filter((q) => now - q[0] < 1.0); ap.vh.push([now, v, hp])
      if (v < 1.6 && ap.vh.some((q) => q[1] > 5)) why = 'hit'
      if (v < 3 && ap.vh.some((q) => q[2] > hp + 4)) why = 'hit'
      if (P.keys.w && v < 1.0) { ap.crawl = ap.crawl || now; if (now - ap.crawl > 1.5) why = why || 'crawl' } else ap.crawl = 0
    }
    if (!why && old && now - old[0] >= 3 && moved < (s.in_car ? 1.5 : 0.9)) why = 'still'
    if (why && now - (ap.started || 0) > 3) {
      ap.tries = (ap.tries || 0) + 1
      ap.trail = []; ap.crawl = 0; ap.vh = []
      if (why === 'hit') P.hits = (P.hits || 0) + 1
      P.evf(why === 'hit' ? 'ap_hit' : 'ap_stuck', { x: Math.round(x), z: Math.round(z), tries: ap.tries, mode: ap.mode, why, hp: s.car_hp })
      if (ap.tries > (s.in_car ? 9 : 8)) { setKeys(new Set()); ap.status = 'stuck'; return }
      // a way round what is in the way, to a point of the route 25 m or more on (further each try)
      { let j = bi + 1, d = 0; const far = 25 + 10 * (ap.tries - 1)
        while (j < pts.length - 1 && d < far) { d += Math.hypot(pts[j + 1][0] - pts[j][0], pts[j + 1][1] - pts[j][1]); j++ }
        reroute(ap, x, z, Math.min(j, pts.length - 1), why) }
      if (s.in_car) {
        // back up straight (longer each try), then steer past on one side (right, the
        // overtaking side, then left, ...) at a crawl
        const side = (ap.tries % 2) ? -1 : 1, back = Math.min(2.6, 1.2 + 0.3 * ap.tries)
        ap.rec = { until: now + back, keys: ['s'], crawl: true }
        ap.dodge = { side, until: now + back + 4.5 }
      } else {
        const seq = [{ keys: ['w'], jump: true, t: 0.8 }, { keys: ['a', 'w'], t: 1.0 }, { keys: ['d', 'w'], t: 1.4 }, { keys: ['s', 'a'], t: 1.0 }, { keys: ['d'], t: 1.6 }, { keys: ['w'], jump: true, t: 0.8 }, { keys: ['a'], t: 2.0 }, { keys: ['s', 'd'], t: 1.2 }]
        const r = seq[(ap.tries - 1) % seq.length]
        ap.rec = { until: now + r.t, keys: r.keys, jump: r.jump }
      }
      setKeys(want); return
    }
    if (now - (ap.prog || now) > 40) { setKeys(new Set()); ap.status = 'stuck'; return }
    if (ap.mode === 'foot') {
      // the follow camera looks at him from behind: W walks the way it looks; the mouse turns it
      const cb = typeof s.cam_yaw === 'number' ? s.cam_yaw : Math.atan2(x - s.cam[0], z - s.cam[2])
      const err = wrapA(bear - cb)
      const k = P.radPerPx || 0.003
      const mdx = Math.max(-45, Math.min(45, err / k * 0.18))
      if (Math.abs(mdx) > 0.3) T.mouse(mdx, 0)
      if (Math.abs(err) < 1.1) want.add('w')
      if (left > 25 && Math.abs(err) < 0.35 && (s.stamina ?? 1) > 0.4 && !s.blown) want.add('shift')
    } else {
      // at the wheel (or the reins): steer for the point, keep to a speed the road ahead allows
      const err = wrapA(bear - s.heading)
      if (ap.sign === undefined) {
        // which of A and D turns this one which way: try D for a moment once it is rolling
        if (!ap.cal && v > 2.5) ap.cal = { t: now, h: s.heading }
        if (ap.cal && now - ap.cal.t < 0.45) { want.add('w'); want.add('d') }
        else if (ap.cal) { const dh = wrapA(s.heading - ap.cal.h); if (Math.abs(dh) > 0.02) { ap.sign = dh > 0 ? 1 : -1; P.evf('ap_cal', { sign: ap.sign, dh: Math.round(dh * 1000) / 1000 }) } else ap.cal = null; want.add('w') }
        else want.add('w')
        setKeys(want); return
      }
      // the sharpest turn in the stretch it could still brake for
      let turn = 0, d0 = 0, a0 = null, turnAt = 0
      const span = Math.max(25, v * 3.5)
      for (let j = bi; j < pts.length - 1 && d0 < span; j++) {
        const a = Math.atan2(pts[j + 1][0] - pts[j][0], pts[j + 1][1] - pts[j][1])
        if (a0 !== null) { const t = Math.abs(wrapA(a - a0)); if (t > turn) { turn = t; turnAt = d0 } }
        a0 = a; d0 += Math.hypot(pts[j + 1][0] - pts[j][0], pts[j + 1][1] - pts[j][1])
      }
      const horse = ap.vehicle === 'horse'
      // (careful: the days before the fair, errands about the estate with people on the
      // pavements, where a knock calls the police)
      const top = horse ? 9 : ap.fast ? 16 : ap.careful ? 10 : 12.5
      let vt = top
      if (turn > 1.0) vt = horse ? 4 : 5.5; else if (turn > 0.6) vt = horse ? 5.5 : 7.5; else if (turn > 0.3) vt = horse ? 7 : 10
      // (a bend further off allows a little more now: there is room to brake for it)
      if (turn > 0.3 && turnAt > 12) vt = Math.min(top, vt + (turnAt - 12) * 0.25)
      // slow for a junction ahead (traffic crossing, a car turning out)
      for (const jn of ap.junc || []) {
        const dx = jn[0] - x, dz = jn[1] - z, d = Math.hypot(dx, dz)
        if (d < 30 && (dx * Math.sin(s.heading) + dz * Math.cos(s.heading)) > -2) vt = Math.min(vt, horse ? 6 : (d < 12 ? 7 : 8.5))
      }
      if (Math.abs(err) > 1.2) vt = 4
      if (left < 30) vt = Math.min(vt, Math.max(3, left * 0.35))
      if (ap.dodge) vt = Math.min(vt, 4.5)
      // a way round off the road (out of a field's gate, over the pavement): at a walk
      if (bi < (ap.slow || 0) - 1) vt = Math.min(vt, horse ? 2.2 : 3)
      const steer = err * ap.sign
      if (Math.abs(steer) > 0.05) { if (Math.abs(steer) > 0.2 || (P.n % 2)) want.add(steer > 0 ? 'd' : 'a') }
      if (v < vt) want.add('w')
      else if (v > vt + 1.5) want.add('s')
    }
    setKeys(want)
  }

  const tick = () => {
    const now = performance.timeOrigin + performance.now()
    P.clk.push([now, P.clock])
    const s = window.__hwSnap
    if (s && !s.error) {
      if (P.n % P.every === 0) {
        const r = { w: Math.round(now), c: P.clock }
        for (const k of LOG_KEYS) if (k in s) r[k] = s[k]
        for (const k in s) if (/^park/.test(k)) r[k] = s[k]
        try { const rs = window.hwTest && window.hwTest.snapshot(); if (rs) { r.radio_on = rs.radio_on; r.radio_heard = rs.radio_heard; r.radio_playing = rs.radio_playing } } catch (e) {}
        r.sub = P.st.subOn ? 1 : 0
        r.ap = P.ap ? P.ap.status : ''
        r.keys = KEYS.filter((k) => P.keys[k]).join('')
        P.log.push(r)
        for (const k of LONG_KEYS) if (k in s && s[k] !== P.long[k]) { P.long[k] = s[k]; ev('field', [k, String(s[k]).slice(0, 2000)]) }
      }
      if (P.n % 15 === 0) overlap()
      if (P.ap) { try { drive(s) } catch (e) { ev('ap_error', String(e && e.stack || e).slice(0, 300)); P.stopDriving() } }
    }
    P.n++
    requestAnimationFrame(tick)
  }
  requestAnimationFrame(tick)
})()`
}

// ------------------------------------------------------------------ routes over the road network
// The page's map data (`town/graph.rs::map_json`): every edge of the road graph as a polyline with
// its class (0 dual .. 9 footpath). Edges meet at their end points.
const ROAD_W = [18, 10, 13, 12, 9, 7.2, 3.4, 5.6, 3.4, 2]
function buildGraph(places) {
  const net = places.net || []
  const nodes = [], grid = new Map()
  const nodeAt = (x, z) => {
    const gx = Math.round(x / 4), gz = Math.round(z / 4)
    for (let dx = -1; dx <= 1; dx++) for (let dz = -1; dz <= 1; dz++) for (const id of grid.get(`${gx + dx},${gz + dz}`) || []) if (Math.hypot(nodes[id].x - x, nodes[id].z - z) < 3) return id
    const id = nodes.length
    nodes.push({ x, z, adj: [] })
    const k = `${gx},${gz}`; (grid.get(k) || grid.set(k, []).get(k)).push(id)
    return id
  }
  const edges = []
  const segs = new Map()
  for (const r of net) {
    const p = r[2], pts = []
    for (let i = 0; i + 1 < p.length; i += 2) pts.push([p[i], p[i + 1]])
    if (pts.length < 2) continue
    const cum = [0]
    for (let i = 1; i < pts.length; i++) cum.push(cum[i - 1] + Math.hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1]))
    const e = { cls: r[0], pts, cum, len: cum[cum.length - 1], a: nodeAt(...pts[0]), b: nodeAt(...pts[pts.length - 1]) }
    const ei = edges.length
    edges.push(e)
    nodes[e.a].adj.push(ei); nodes[e.b].adj.push(ei)
    for (let i = 0; i + 1 < pts.length; i++) {
      const cx = Math.floor((pts[i][0] + pts[i + 1][0]) / 100), cz = Math.floor((pts[i][1] + pts[i + 1][1]) / 100)
      const k = `${cx},${cz}`; (segs.get(k) || segs.set(k, []).get(k)).push([ei, i])
    }
  }
  return { nodes, edges, segs }
}

function classCost(cls, mode) {
  if (mode === 'foot') return [6, 2, 1, 1, 1, 1, 1, 1, 1, 0.9][cls] ?? 1
  if (mode === 'horse') return [Infinity, 1.6, 1.1, 1, 1, 1, 1.2, 1, 1.1, Infinity][cls] ?? 1
  return [0.8, 0.85, 0.95, 1, 1, 1.1, 1.4, 1.05, 1.6, Infinity][cls] ?? 1
}
function sideOffset(cls, mode) {
  const w = ROAD_W[cls] ?? 6
  if (mode === 'foot') return cls <= 5 ? w / 2 + 1.3 : cls === 7 ? w / 2 + 0.3 : 0
  return cls <= 5 ? w / 4 + (cls === 0 ? 1.5 : 0) : cls === 7 ? 1.0 : 0
}

function nearestOnNet(g, x, z, mode) {
  let best = null
  for (let r = 0; r <= 6 && !best; r++) {
    const cx = Math.floor(x / 50), cz = Math.floor(z / 50)
    for (let dx = -r - 1; dx <= r + 1; dx++) for (let dz = -r - 1; dz <= r + 1; dz++) {
      for (const [ei, i] of g.segs.get(`${cx + dx},${cz + dz}`) || []) {
        const e = g.edges[ei]
        if (!isFinite(classCost(e.cls, mode))) continue
        const [ax, az] = e.pts[i], [bx, bz] = e.pts[i + 1], ddx = bx - ax, ddz = bz - az, L2 = ddx * ddx + ddz * ddz || 1e-6
        let t = ((x - ax) * ddx + (z - az) * ddz) / L2; t = Math.max(0, Math.min(1, t))
        const qx = ax + ddx * t, qz = az + ddz * t, d = Math.hypot(x - qx, z - qz)
        if (!best || d < best.d) best = { ei, i, t, q: [qx, qz], d, s: e.cum[i] + Math.hypot(qx - ax, qz - az) }
      }
    }
  }
  return best
}

// the part of an edge between distance s0 and s1 along it (either way), as points
function edgePart(e, s0, s1) {
  const at = (s) => { let i = 0; while (i < e.cum.length - 2 && e.cum[i + 1] < s) i++; const L = e.cum[i + 1] - e.cum[i] || 1e-6, t = Math.max(0, Math.min(1, (s - e.cum[i]) / L)); return [e.pts[i][0] + (e.pts[i + 1][0] - e.pts[i][0]) * t, e.pts[i][1] + (e.pts[i + 1][1] - e.pts[i][1]) * t] }
  const out = [at(s0)]
  if (s1 >= s0) { for (let i = 0; i < e.cum.length; i++) if (e.cum[i] > s0 && e.cum[i] < s1) out.push(e.pts[i]) }
  else { for (let i = e.cum.length - 1; i >= 0; i--) if (e.cum[i] < s0 && e.cum[i] > s1) out.push(e.pts[i]) }
  out.push(at(s1))
  return out
}

function offsetPolyline(pts, off) {
  if (!off) return pts
  return pts.map((p, i) => {
    const a = pts[Math.max(0, i - 1)], b = pts[Math.min(pts.length - 1, i + 1)]
    const dx = b[0] - a[0], dz = b[1] - a[1], L = Math.hypot(dx, dz) || 1
    return [p[0] + (dz / L) * off, p[1] - (dx / L) * off]
  })
}

function planRoute(g, from, to, mode) {
  const straight = Math.hypot(to[0] - from[0], to[1] - from[1])
  if (straight < 40 || !g) return { pts: [from, to], len: straight, how: 'straight' }
  const S = nearestOnNet(g, from[0], from[1], mode), T = nearestOnNet(g, to[0], to[1], mode)
  if (!S || !T) return { pts: [from, to], len: straight, how: 'straight (no road near)' }
  const es = g.edges[S.ei], et = g.edges[T.ei]
  // Dijkstra/A* from the two ends of the start edge to the two ends of the target edge
  const N = g.nodes.length, dist = new Float64Array(N).fill(Infinity), prev = new Int32Array(N).fill(-1), via = new Int32Array(N).fill(-1)
  const heap = []
  const push = (n, f) => { heap.push([f, n]); let i = heap.length - 1; while (i > 0) { const p = (i - 1) >> 1; if (heap[p][0] <= heap[i][0]) break; [heap[p], heap[i]] = [heap[i], heap[p]]; i = p } }
  const pop = () => { const top = heap[0], last = heap.pop(); if (heap.length) { heap[0] = last; let i = 0; for (;;) { const l = 2 * i + 1, r = l + 1; let m = i; if (l < heap.length && heap[l][0] < heap[m][0]) m = l; if (r < heap.length && heap[r][0] < heap[m][0]) m = r; if (m === i) break; [heap[m], heap[i]] = [heap[i], heap[m]]; i = m } } return top }
  const hz = (n) => Math.hypot(g.nodes[n].x - to[0], g.nodes[n].z - to[1]) * 0.8
  const cs = classCost(es.cls, mode)
  const startA = S.s * cs, startB = (es.len - S.s) * cs
  if (startA < dist[es.a]) { dist[es.a] = startA; prev[es.a] = -2; push(es.a, startA + hz(es.a)) }
  if (startB < dist[es.b]) { dist[es.b] = startB; prev[es.b] = -3; push(es.b, startB + hz(es.b)) }
  const done = new Uint8Array(N)
  while (heap.length) {
    const [, n] = pop()
    if (done[n]) continue
    done[n] = 1
    if (n === et.a && n === et.b) break
    for (const ei of g.nodes[n].adj) {
      const e = g.edges[ei], c = classCost(e.cls, mode)
      if (!isFinite(c)) continue
      const m = e.a === n ? e.b : e.a
      const nd = dist[n] + e.len * c
      if (nd < dist[m]) { dist[m] = nd; prev[m] = n; via[m] = ei; push(m, nd + hz(m)) }
    }
  }
  const ct = classCost(et.cls, mode)
  const endA = dist[et.a] + T.s * ct, endB = dist[et.b] + (et.len - T.s) * ct
  // the same edge: straight along it may be best
  let direct = Infinity
  if (S.ei === T.ei) direct = Math.abs(S.s - T.s) * cs
  if (!isFinite(Math.min(endA, endB, direct))) return { pts: [from, to], len: straight, how: 'straight (no route)' }
  const parts = [] // [points, cls]
  // the junctions passed (three or more roads it may use meet), to slow for
  const junc = []
  const isJunc = (n) => g.nodes[n].adj.filter((ei) => isFinite(classCost(g.edges[ei].cls, mode)) && g.edges[ei].cls !== 9).length >= 3
  if (direct <= Math.min(endA, endB)) parts.push([edgePart(es, S.s, T.s), es.cls])
  else {
    const endNode = endA <= endB ? et.a : et.b
    const chain = []
    let n = endNode
    while (prev[n] >= 0) { chain.push([via[n], prev[n], n]); n = prev[n] }
    chain.reverse()
    for (const m of [n, ...chain.map((c) => c[2])]) if (isJunc(m)) junc.push([g.nodes[m].x, g.nodes[m].z])
    parts.push([prev[n] === -2 ? edgePart(es, S.s, 0) : edgePart(es, S.s, es.len), es.cls])
    for (const [ei, a] of chain) { const e = g.edges[ei]; parts.push([e.a === a ? e.pts : [...e.pts].reverse(), e.cls]) }
    parts.push([endNode === et.a ? edgePart(et, 0, T.s) : edgePart(et, et.len, T.s), et.cls])
  }
  const pts = [from]
  for (const [p, cls] of parts) for (const q of offsetPolyline(p, sideOffset(cls, mode))) {
    const last = pts[pts.length - 1]
    if (Math.hypot(q[0] - last[0], q[1] - last[1]) > 0.5) pts.push(q)
  }
  pts.push(to)
  let len = 0
  for (let i = 1; i < pts.length; i++) len += Math.hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1])
  return { pts, len, how: `road (${parts.length} edges)`, junc }
}

// ------------------------------------------------------------------ playing one scene (or a run of them) on a page
async function play(browser, base, todo, dir, label) {
  fs.rmSync(dir, { recursive: true, force: true })
  const work = path.join(dir, '.work')
  fs.mkdirSync(work, { recursive: true })
  const logFile = fs.openSync(path.join(dir, 'log.jsonl'), 'w')
  const page = await browser.newPage({ viewport: { width: W, height: H } })
  await page.addInitScript(initScript(EVERY))
  const nodeEv = [] // events seen on this side before the clock is known
  page.on('pageerror', (e) => nodeEv.push(['pageerror', String(e).slice(0, 600)]))
  page.on('response', (r) => { if (r.status() >= 400) nodeEv.push(['http', `${r.status()} ${r.url().replace(base, '')}`]) })
  page.on('requestfailed', (r) => nodeEv.push(['http', `failed ${r.url().replace(base, '')} ${r.failure() && r.failure().errorText}`]))
  const t0 = Date.now()
  await page.goto(`${base}/?auto=test&client=${client}`)
  await page.waitForFunction(() => window.__hwReady && window.__hwSnap, null, { timeout: 180000 })
  const loadSeconds = (Date.now() - t0) / 1000

  // the snapshot, with `_fade` (how black the story panel has the screen: going down, a stage
  // set up again, a cut's fade)
  const snap = () => page.evaluate(() => { const s = window.hwTest.snapshot(); if (s && typeof s === 'object') s._fade = (window.__pt && window.__pt.st.fadeV) || 0; return s })
  const call = (fn, ...a) => page.evaluate(([fn, a]) => window.hwTest[fn](...a), [fn, a])
  // every command the game knows (`App::commands`): a step named by one goes to the game
  const commands = new Set(await call('commands'))
  const wait = async (secs) => { if (!(await call('after', secs, 90))) throw new Error(`the game clock stopped (waiting ${secs} s)`) }
  const ev = (type, data) => page.evaluate(([t, d]) => window.__pt.evf(t, d), [type, data])
  await wait(0.6)

  // the road graph, from the page's map data
  let graph = null
  try { const pj = await page.evaluate(() => window.__pt.places); if (pj) graph = buildGraph(JSON.parse(pj)) } catch (e) { console.log('   ! no road graph: ' + e) }

  // drain the page's logs to disk every so often
  let clock0 = null, lastClock = 0
  const clk = []
  const drain = async () => {
    const d = await page.evaluate(() => { const P = window.__pt; const o = { log: P.log, ev: P.ev, clk: P.clk, clock: P.clock }; P.log = []; P.ev = []; P.clk = []; return o })
    lastClock = d.clock
    for (const e of nodeEv.splice(0)) d.ev.push([lastClock, e[0], e[1]])
    const lines = []
    for (const r of d.log) { if (clock0 !== null && r.c >= clock0) lines.push(JSON.stringify({ k: 's', vt: +(r.c - clock0).toFixed(3), ...r })) }
    for (const e of d.ev) { if (clock0 !== null && e[0] >= clock0 - 0.5) lines.push(JSON.stringify({ k: 'e', vt: +(Math.max(0, e[0] - clock0)).toFixed(3), c: e[0], type: e[1], data: e[2] })) }
    if (lines.length) fs.writeSync(logFile, lines.join('\n') + '\n')
    for (const c of d.clk) clk.push(c)
  }

  // every painted frame, with the wall time it was painted at
  const frames = [], writes = []
  const cdp = await page.context().newCDPSession(page)
  cdp.on('Page.screencastFrame', ({ data, metadata, sessionId }) => {
    cdp.send('Page.screencastFrameAck', { sessionId }).catch(() => {})
    const now = Date.now()
    const ts = metadata && metadata.timestamp && Math.abs(metadata.timestamp * 1000 - now) < 5000 ? metadata.timestamp * 1000 : now
    const file = path.join(work, `f${String(frames.length).padStart(7, '0')}.jpg`)
    frames.push({ wall: ts, file })
    writes.push(fs.promises.writeFile(file, Buffer.from(data, 'base64')))
  })

  let radPerPx = null
  let curScene = null
  const camBearing = (s) => typeof s.cam_yaw === 'number' ? s.cam_yaw : Math.atan2(s.x - s.cam[0], s.z - s.cam[2])
  const wrapA = (a) => { while (a > Math.PI) a -= 2 * Math.PI; while (a < -Math.PI) a += 2 * Math.PI; return a }
  const calibrate = async () => {
    const a = await snap()
    await call('mouse', 120, 0); await wait(0.4)
    const b = await snap()
    const d = wrapA(camBearing(b) - camBearing(a))
    radPerPx = Math.abs(d) > 0.02 ? d / 120 : 0.003
    await page.evaluate((k) => { window.__pt.radPerPx = k }, radPerPx)
    await ev('ap_cal', { radPerPx })
  }

  // ---- the game's way round what is solid (`way`, core/src/sim/way.rs) for the first stretch of
  // a route, off the road graph (out of a field by its gate, round a bench, out of a doorway)
  const askWay = async (a, b, r) => {
    const prev = (await snap()).way
    await call('cmd', `way ${a[0].toFixed(1)} ${a[1].toFixed(1)} ${b[0].toFixed(1)} ${b[1].toFixed(1)} ${r}`)
    let s
    for (let k = 0; k < 12; k++) { await wait(0.05); s = await snap(); if (s.way !== prev) break }
    return !s.way || s.way === 'none' ? null : s.way.split(';').map((q) => q.split(',').map(Number))
  }
  const plan = async (from, to, m) => {
    const route = planRoute(graph, from, to, m)
    const pts = route.pts
    if (pts.length < 2 || Math.hypot(pts[1][0] - pts[0][0], pts[1][1] - pts[0][1]) < 1.5) return route
    const w = await askWay(pts[0], pts[1], m === 'foot' ? 0.45 : m === 'horse' ? 1.0 : 1.2)
    if (!w || w.length <= 2) return route
    const out = [...w, ...pts.slice(2)]
    let len = 0
    for (let i = 1; i < out.length; i++) len += Math.hypot(out[i][0] - out[i - 1][0], out[i][1] - out[i - 1][1])
    // (off the road, over the verge and the pavement: at a walk, as a player would)
    return { ...route, pts: out, len, how: route.how + ' + a way round', slow: w.length }
  }

  // ---- going down: he is knocked down, or the car burns out under him, the screen fades and he
  // wakes where the stage began (its retry point). Hands off while he is down: no keys, no
  // commands; then the journey is planned again from where he wakes.
  const isDown = (s) => !!s && (s.dead || (s._fade || 0) > 0.3)
  // (what happened, for the days' diagnosis of a block that did not reach its goal)
  const downs = [], travelLog = []
  const awaitUp = async (why) => {
    let s = await snap()
    if (!isDown(s)) return s
    await page.evaluate(() => window.__pt.stopDriving())
    await call('releaseAll')
    const from = [Math.round(s.x), Math.round(s.z)], t0 = await call('clock')
    downs.push({ dead: !!s.dead, heat: s.heat || 0, in_car: !!s.in_car, at: from, scene: s.story_scene || '' })
    await ev('down', { why, dead: !!s.dead, fade: +(s._fade || 0).toFixed(2), at: from, stage: s.story_stage_id, heat: s.heat || 0 })
    console.log(`     down (${why}${s.dead ? ', dead' : ', faded'}) at ${from}: waiting for him to come to`)
    while (isDown(s) && (await call('clock')) - t0 < 30) { await wait(0.25); s = await snap() }
    await wait(0.3); s = await snap()
    const at = [Math.round(s.x), Math.round(s.z)]
    await ev('woke', { why, secs: Math.round((await call('clock')) - t0), at, moved: Math.round(Math.hypot(at[0] - from[0], at[1] - from[1])), down: isDown(s), stage: s.story_stage_id, in_car: !!s.in_car })
    console.log(`     came to at ${at} (${Math.round(Math.hypot(at[0] - from[0], at[1] - from[1]))} m from where he went down)`)
    return s
  }
  // ---- what the tool does that a player could not (a jump, a mount, a spawned car, a scene
  // started): logged as `tool_fallback`, so that the checks can tell the tool's findings from the
  // game's; never sent while he is down
  let toolFallbacks = 0
  const toolFallbackKinds = {}
  const toolFallback = async (what, why, cmds, extra = {}) => {
    const s = await awaitUp('before a fallback')
    toolFallbacks++
    toolFallbackKinds[what] = (toolFallbackKinds[what] || 0) + 1
    await ev('tool_fallback', { what, why, cmd: cmds || '', stage: s.story_stage_id, n: s.story_n, at: [Math.round(s.x), Math.round(s.z)], ...extra })
    console.log(`     tool fallback (${what}): ${why}${cmds ? ' -> ' + cmds : ''}`)
    for (const c of (cmds || '').split(';').map((x) => x.trim()).filter(Boolean)) { await call('cmd', c); await wait(0.3) }
  }

  // ---- where a car stops for a target off the road: the kerb of the nearest road it may drive
  // on, on the target's side (`off`: the target is not on that road's carriageway)
  const kerbFor = (tgt) => {
    if (!graph) return null
    const T = nearestOnNet(graph, tgt[0], tgt[1], 'car')
    if (!T) return null
    const half = (ROAD_W[graph.edges[T.ei].cls] ?? 6) / 2
    const dx = tgt[0] - T.q[0], dz = tgt[1] - T.q[1], L = Math.hypot(dx, dz) || 1, k = Math.max(0, Math.min(T.d, half - 1.4))
    return { off: T.d > half + 0.6, d: T.d, kerb: [T.q[0] + dx / L * k, T.q[1] + dz / L * k] }
  }
  // brake to a stand and get out (F), as a player parks
  const getOut = async (why) => {
    let s = await snap()
    if (!s.in_car) return s
    await page.evaluate(() => window.__pt.stopDriving())
    await call('releaseAll')
    let lim = (await call('clock')) + 5
    if ((s.car_kmh || 0) > 2) { await call('down', 's'); while ((s.car_kmh || 0) > 2 && (await call('clock')) < lim) { await wait(0.1); s = await snap() } await call('up', 's') }
    await ev('park_walk', { why, at: [Math.round(s.x), Math.round(s.z)], stage: s.story_stage_id })
    console.log(`     parked (${why}): getting out to walk`)
    for (let k = 0; k < 2 && s.in_car; k++) {
      await call('tap', 'f')
      lim = (await call('clock')) + 4
      do { await wait(0.25); s = await snap() } while (s.in_car && (await call('clock')) < lim)
    }
    await wait(0.6)
    return snap()
  }
  const nextStage = (id) => { const st = curScene ? curScene.stages : []; const i = st.findIndex((x) => x.id === id); return i >= 0 ? st[i + 1] : null }
  const FOOT_VERBS = new Set(['go', 'fetch', 'deliver', 'talk'])

  // ---- a journey to where the stage wants him (what `story goto` / `job goto` would jump to)
  let outOfSeat = 0, drainedAt = 0
  // (a `point` journey: to a place the script names, his own motor by the estate)
  let pointGoal = null, lastCar = null
  const travel = async (kind, verb, raw, again = false, depth = 0) => {
    let s = await awaitUp('before a journey')
    // no scene on, in the week before the fair: where `story want` points (an errand's start,
    // the bed, the board), walked to as a player would; F there is the scenario's next step
    if (kind === 'story' && s.story_mode === 'none' && s.story_want) kind = 'want'
    const n0 = s.story_n, st0 = s.job_stage, jl0 = s.job_last, job0 = s.job, sc0 = s.story_scene, mode0 = s.story_mode
    if (depth > 12) { await toolFallback('jump', 'the journey was planned again 12 times', raw); return }
    const careful0 = !!(curScene && curScene.days)
    // (a stage failed and is being set up again: its target comes back after a moment)
    if ((s.job_tx === undefined || !s.job) && kind === 'story' && ['job', 'approach', 'play'].includes(s.story_mode)) {
      const lim = (await call('clock')) + 6
      while ((s.job_tx === undefined || !s.job) && s.story_n === n0 && (await call('clock')) < lim) { await wait(0.5); s = await snap() }
      if (s.story_n !== n0) return
    }
    if (kind !== 'want' && kind !== 'point' && (s.job_tx === undefined || !s.job)) {
      // a talk that began at once (he was close enough), a cut, a line: nothing to go to
      if (kind === 'story' && !['job', 'approach', 'play'].includes(s.story_mode)) { await ev('travel_skip', { kind, verb, why: `no target: the stage is under way (${s.story_mode})` }); return }
      // (the scenarios send a `job goto` for each stage a job might have: once it is done there
      // is none, and the jump would do nothing)
      if (kind === 'job' && !s.job) { await ev('travel_skip', { kind, verb, why: `no job under way (last ${s.job_last || 'none'})` }); return }
      await ev('travel_skip', { kind, verb, why: 'no target in the snapshot' })
      await toolFallback('jump', 'no target in the snapshot', raw)
      return
    }
    // a ride stage on the scene's vehicle with him not on it (the scenario's `story mount` did not
    // take, or a follow-on left him elsewhere): mount it again, as the scenario does
    const stg = curScene && curScene.stages.find((x) => x.id === s.story_stage_id)
    if (kind !== 'mount' && stg && stg.verb === 'ride' && !s.in_car) {
      const veh = stg.args.split(/\s+/)[0]
      await ev('remount', { vehicle: veh, stage: stg.id })
      await toolFallback('mount', `not on the ${veh} for a ride stage`, `story mount ${veh}`)
      const lim = (await call('clock')) + 8
      do { await wait(0.25); s = await snap() } while (!s.in_car && (await call('clock')) < lim)
    }
    // a chase or drive stage with no motor (it was wrecked, or he was pulled out, or he woke on
    // foot): another one, as the scenario gets its first
    if (kind !== 'mount' && stg && (stg.verb === 'chase' || stg.verb === 'drive') && !s.in_car) {
      await ev('remount', { vehicle: 'hatch (spawned)', stage: stg.id })
      await toolFallback('spawn', `no motor for a ${stg.verb} stage`, 'spawn hatch; mount')
      const lim = (await call('clock')) + 8
      do { await wait(0.25); s = await snap() } while (!s.in_car && (await call('clock')) < lim)
    }
    // (the days: a job's target far off with him on foot is a stage to drive: the scenario's next
    // step gets him in his motor first; a player would not walk it)
    if (kind === 'job' && careful0 && !s.in_car && s.job_tx !== undefined && Math.hypot(s.job_tx - s.x, s.job_tz - s.z) > 150) { await ev('travel_skip', { kind, verb, why: `on foot, ${Math.round(Math.hypot(s.job_tx - s.x, s.job_tz - s.z))} m from a target to drive to` }); return }
    let goal = kind === 'want' ? [s.story_want_x, s.story_want_z] : kind === 'point' ? pointGoal : [s.job_tx, s.job_tz]
    let mode = s.in_car ? 'drive' : 'foot'
    let vehicle = s.in_car ? ((s.gait ?? -1) >= 0 || s.on_trap ? 'horse' : 'car') : ''
    // a stage he finishes on foot (a door, a talk, a fetch) with the target off the road, or a
    // talk next: as a player would, park at the kerb nearest it (or here, when it is close),
    // get out and walk the rest (talks are never through a windscreen)
    let leg = 'goal', aim = goal
    const sv = stg ? stg.verb : verb
    // (the days: an errand's start, the bed, the board are all on foot, in the camp or at a
    // gate: never driven up to)
    if (((kind === 'story' && FOOT_VERBS.has(sv)) || kind === 'want') && mode === 'drive' && vehicle === 'car') {
      const k = kerbFor(goal), nx = kind === 'want' ? null : nextStage(s.story_stage_id)
      if (kind === 'want' || sv === 'talk' || (nx && nx.verb === 'talk') || !k || k.off) {
        if (!k || Math.hypot(goal[0] - s.x, goal[1] - s.z) < 70 || Math.hypot(k.kerb[0] - s.x, k.kerb[1] - s.z) < 25) {
          s = await getOut(kind === 'want' ? 'on foot from here' : sv === 'talk' ? 'a talk' : nx && nx.verb === 'talk' ? 'a talk next' : 'the target is off the road')
          if (!s.in_car) { mode = 'foot'; vehicle = '' }
        } else { leg = 'kerb'; aim = k.kerb }
      }
    }
    if (mode === 'foot' && radPerPx === null) await calibrate()
    s = await snap()
    const rFor = () => leg === 'kerb' ? 3.5 : (kind === 'mount' || kind === 'point') ? 2.6 : kind === 'job' ? (mode === 'foot' ? 1.3 : 6) : (mode === 'foot' ? 1.5 : 5)
    let r = rFor()
    let route = await plan([s.x, s.z], aim, mode === 'foot' ? 'foot' : vehicle)
    const careful = !!(curScene && curScene.days)
    const setAp = (rt) => page.evaluate(([pts, mode, vehicle, r, slow, junc, careful]) => { window.__pt.ap = { pts, mode, vehicle, r, slow, junc, careful, i: 0, status: 'go', started: window.__pt.clock, prog: window.__pt.clock } }, [rt.pts, mode === 'foot' ? 'foot' : 'drive', vehicle, r, rt.slow || 0, rt.junc || [], careful])
    const wayNone0 = await page.evaluate(() => window.__pt.wayNone || 0)
    await setAp(route)
    const start = await call('clock')
    const legBudget = (len) => 45 + len / (mode === 'foot' ? 3.2 : vehicle === 'horse' ? 4 : 6) * 2.2
    let budget = start + legBudget(route.len)
    await ev('travel_start', { kind, verb, mode, vehicle, from: [Math.round(s.x), Math.round(s.z)], to: goal.map(Math.round), leg, aim: aim.map(Math.round), len: Math.round(route.len), how: route.how, stage: s.story_stage_id, budget: Math.round(budget - start), depth })
    console.log(`   travel ${kind}/${verb} ${mode}${vehicle ? ' ' + vehicle : ''} ${Math.round(route.len)} m (${route.how})${leg === 'kerb' ? ' to the kerb' : ''} stage ${s.story_stage_id}${depth ? ' (again ' + depth + ')' : ''}`)
    let outcome = null, arrivedAt = null, replans = 0, outAt = null, replanWhy = null
    let last = [s.x, s.z, s.in_car]
    try {
      for (;;) {
        await wait(0.25)
        // (the log on disk kept up to date on a long journey)
        if (Date.now() - drainedAt > 3000) { drainedAt = Date.now(); await drain() }
        s = await snap()
        if (Date.now() - wallStart > MAX_MIN * 60000) { outcome = 'wall-clock limit'; break }
        if (s.story_n !== n0 || s.story_scene !== sc0) { outcome = 'done'; break }
        if (kind === 'story' && ['cut', 'talk', 'choose'].includes(s.story_mode) && s.story_mode !== mode0) { outcome = 'done'; break }
        // down, or a fade (going down, the stage set up again): wait, then plan again from where he is
        if (isDown(s)) {
          s = await awaitUp('on the way')
          if (s.story_n !== n0 || s.story_scene !== sc0) { outcome = 'done'; break }
          outcome = 'replan'; replanWhy = 'went down or faded'; break
        }
        // a jump in position (a story teleport, a stage put him somewhere): plan again from there
        if (Math.hypot(s.x - last[0], s.z - last[1]) > 25 && s.in_car === last[2]) { outcome = 'replan'; replanWhy = `moved ${Math.round(Math.hypot(s.x - last[0], s.z - last[1]))} m at once`; break }
        last = [s.x, s.z, s.in_car]
        // a job's stage moving on is done; a story stage is done only when the story moves on:
        // its job failing (wrecked, flogged, nicked) and being set up again is not that: go
        // after the new target once there is one
        if (kind === 'job' && (s.job_stage !== st0 || s.job_last !== jl0 || s.job !== job0)) { outcome = 'done'; break }
        if (kind === 'story' && (s.job_last !== jl0 || !s.job)) {
          await page.evaluate(() => window.__pt.stopDriving())
          await call('releaseAll')
          s = await awaitUp('the stage failed')
          await ev('stage_retry', { stage: s.story_stage_id, job_last: s.job_last })
          const lim = (await call('clock')) + 20
          while ((!s.job || s.job_tx === undefined) && s.story_n === n0 && (await call('clock')) < lim) { await wait(0.5); s = await snap() }
          if (s.story_n !== n0) { outcome = 'done'; break }
          if (!s.job || s.job_tx === undefined) { outcome = 'the stage was not set up again'; break }
          outcome = 'replan'; replanWhy = 'the stage was set up again'; break
        }
        if (kind !== 'want' && kind !== 'point' && s.job_tx !== undefined && Math.hypot(s.job_tx - goal[0], s.job_tz - goal[1]) > 6) {
          // the target moved: someone walking (a talk stage) or the next one of a job
          if (kind === 'job' && Math.hypot(s.job_tx - goal[0], s.job_tz - goal[1]) > 25) { outcome = 'done'; break }
          goal = [s.job_tx, s.job_tz]
          if (++replans > 40) { outcome = 'target kept moving'; break }
          if (leg === 'kerb') { const k = kerbFor(goal); if (k) aim = k.kerb } else aim = goal
          route = await plan([s.x, s.z], aim, mode === 'foot' ? 'foot' : vehicle)
          await setAp(route)
          arrivedAt = null
        }
        const st = await page.evaluate(() => window.__pt.ap ? window.__pt.ap.status : 'none')
        if ((kind === 'mount' || kind === 'point') && (s.in_car || st === 'arrived' || Math.hypot(goal[0] - s.x, goal[1] - s.z) < 3.2)) { outcome = 'arrived'; break }
        if (kind === 'want' && leg === 'goal' && (st === 'arrived' || Math.hypot(goal[0] - s.x, goal[1] - s.z) < 1.6)) { outcome = 'arrived'; break }
        // standing for a stop and search: the time it takes is not the journey's
        if (s.search === 'approach' || s.search === 'search') budget += 0.3
        // the car on fire: out, and on from there on foot
        if (st === 'bail') {
          await call('releaseAll')
          for (let k = 0; k < 3 && s.in_car; k++) { await call('tap', 'f'); await wait(0.4); s = await snap() }
          // (a few steps clear of it before it goes up)
          await call('down', 'w'); await call('down', 'shift'); await wait(2.5); await call('up', 'w'); await call('up', 'shift')
          s = await snap()
          await ev('bail', { at: [Math.round(s.x), Math.round(s.z)], out: !s.in_car })
          outcome = 'replan'; replanWhy = 'the car caught fire: got out'; break
        }
        if (st === 'arrived' && leg === 'kerb') {
          // at the kerb: out, and walk the rest
          s = await getOut('at the kerb')
          if (!s.in_car) { mode = 'foot'; vehicle = '' }
          leg = 'goal'; aim = goal; r = rFor()
          if (mode === 'foot' && radPerPx === null) await calibrate()
          s = await snap()
          route = await plan([s.x, s.z], aim, mode === 'foot' ? 'foot' : vehicle)
          await setAp(route)
          budget = (await call('clock')) + legBudget(route.len)
          await ev('travel_start', { kind, verb, mode, vehicle, from: [Math.round(s.x), Math.round(s.z)], to: goal.map(Math.round), leg, aim: aim.map(Math.round), len: Math.round(route.len), how: route.how, stage: s.story_stage_id, budget: Math.round(budget - (await call('clock'))), depth, walk: true })
          last = [s.x, s.z, s.in_car]
          continue
        }
        if (st === 'arrived') {
          // a job's target may be a horse or a trap that has moved on: arrived only within reach of it
          const near = s.job_tx === undefined || Math.hypot(s.job_tx - s.x, s.job_tz - s.z) <= r + 1.0
          if (kind === 'job' && !near && ++replans <= 40) {
            await wait(0.3); s = await snap()
            goal = aim = [s.job_tx, s.job_tz]
            route = await plan([s.x, s.z], aim, mode === 'foot' ? 'foot' : vehicle)
            await setAp(route)
            continue
          }
          if (kind === 'job') { outcome = 'arrived'; break }
          arrivedAt ??= s.clock
          if (s.clock - arrivedAt > 5) { outcome = 'arrived, the stage did not complete'; break }
        }
        if (st === 'stuck') { outcome = 'stuck'; break }
        if (s.clock > budget) { outcome = 'took too long'; break }
        // driving and out of the seat (pulled out by Mallone's lads, thrown off): on his feet
        // again, start over, which gets him back in a vehicle as a player would
        if (mode === 'drive' && !s.in_car && !s.boarding && !s.ragdoll) {
          outAt ??= s.clock
          if (s.clock - outAt > 2.5 && outOfSeat < 3) { outcome = 'out of the seat'; break }
        } else outAt = null
      }
    } finally {
      await page.evaluate(() => window.__pt.stopDriving())
      await call('releaseAll')
    }
    s = await snap()
    const left = s.job_tx !== undefined ? Math.round(Math.hypot(s.job_tx - s.x, s.job_tz - s.z)) : null
    const wayNone = (await page.evaluate(() => window.__pt.wayNone || 0)) - wayNone0
    travelLog.push({ kind, outcome, wayNone, at: [Math.round(s.x), Math.round(s.z)], to: goal.map(Math.round), left: left ?? Math.round(Math.hypot(goal[0] - s.x, goal[1] - s.z)), mode })
    await ev('travel_end', { kind, verb, outcome, why: replanWhy || undefined, secs: Math.round(s.clock - start), at: [Math.round(s.x), Math.round(s.z)], left, leg, wayNone: wayNone || undefined })
    console.log(`     -> ${outcome}${replanWhy ? ' (' + replanWhy + ')' : ''} after ${Math.round(s.clock - start)} s${left !== null ? `, ${left} m left` : ''}`)
    if (outcome === 'replan') {
      await ev('travel_replan', { why: replanWhy, stage: s.story_stage_id, at: [Math.round(s.x), Math.round(s.z)], depth: depth + 1 })
      return travel(kind, verb, raw, again, depth + 1)
    }
    // there in a vehicle and the stage wants him on foot (a talk, a fetch): get down and walk it, as a player would
    if (outcome === 'arrived, the stage did not complete' && s.in_car && !again) {
      await ev('dismount', { stage: s.story_stage_id, verb, at: [Math.round(s.x), Math.round(s.z)] })
      console.log('     dismounting to finish the stage on foot')
      await call('tap', 'f'); await wait(2.5)
      return travel(kind, verb, raw, true, depth + 1)
    }
    if (outcome === 'out of the seat') {
      outOfSeat++
      await ev('remount', { stage: s.story_stage_id, why: 'out of the seat' })
      return travel(kind, verb, raw, again, depth + 1)
    }
    if (!['done', 'arrived'].includes(outcome)) {
      await ev('travel_fallback', { kind, verb, why: outcome, at: [Math.round(s.x), Math.round(s.z)], left, cmd: raw })
      await toolFallback('jump', `journey ${outcome}`, raw, { left })
    }
  }

  // ---- the steps of each scene in turn
  const warnings = []
  const chapters = []
  let wallStart = Date.now()
  await cdp.send('Page.startScreencast', { format: 'jpeg', quality: 82, maxWidth: W, maxHeight: H, everyNthFrame: 1 })
  clock0 = await call('clock')
  await ev('start', { label, client, scenes: todo.map((t) => t.id) })
  // ---- one step of a scene's script: 'ok', 'timeout' (an `until` ran out) or 'stop'
  let pollAt = 0
  const runStep = async (st, sc, chapter, opts = {}) => {
    if (Date.now() - wallStart > MAX_MIN * 60000) { chapter.warnings.push(`stopped: past ${MAX_MIN} minutes of real time`); return 'stop' }
    if (Date.now() - pollAt > 1500) { pollAt = Date.now(); await drain() }
    const a = st.args
    let res = 'ok'
    try {
      switch (st.op) {
        case 'stage': await ev('stage_step', { id: a[0], verb: a[1], n: Number(a[2]) }); break
        case 'note': await ev('note', a[0]); break
        case 'wait': await wait(Number(a[0])); break
        case 'key': await call(a[1] === 'up' ? 'up' : 'down', a[0]); break
        case 'hold': { const keys = a[0].split('+'); for (const k of keys) await call('down', k); await wait(Number(a[1] ?? 1)); for (const k of keys) await call('up', k); break }
        case 'tap': {
          // (the days: where he leaves his motor, to walk back to it)
          if (opts.days && a[0] === 'f') { const s = await snap(); if (s.in_car) lastCar = [s.x, s.z] }
          await call('tap', a[0]); await wait(0.12); break
        }
        case 'fire': await call('down', 'fire'); await wait(Number(a[0] ?? 0.15)); await call('up', 'fire'); break
        case 'click': await call('down', 'fire'); await wait(0.12); await call('up', 'fire'); break
        case 'mouse': { const [dx, dy, secs] = [Number(a[0]), Number(a[1] ?? 0), Number(a[2] ?? 0.4)]; const k = Math.max(1, Math.round(secs * 30)); for (let i = 0; i < k; i++) { await call('mouse', dx / k, dy / k); await wait(1 / 30) } break }
        case 'release': await call('releaseAll'); break
        case 'travel': await travel(a[0], a[1], st.raw); break
        case 'boardcar': {
          let s = await snap()
          if (s.in_car) break
          if (lastCar && Math.hypot(lastCar[0] - s.x, lastCar[1] - s.z) > 3.2) { pointGoal = lastCar; await travel('point', 'go', 'tap f') }
          await call('tap', 'f')
          const lim = (await call('clock')) + 5
          do { await wait(0.25); s = await snap() } while (!s.in_car && (await call('clock')) < lim)
          if (!s.in_car) { await toolFallback('spawn', `no motor where he left it${lastCar ? ' (' + lastCar.map(Math.round) + ')' : ''}`, 'spawn hatch; mount'); await wait(1.0) }
          break
        }
        case 'walkf': {
          // the days: the scenario's `tp` to his own motor by the estate (and its `tap f`): a walk
          // there and F, as a player would; the `tp` and F if that does not get him in
          let s = await snap()
          pointGoal = [Number(a[0]), Number(a[1])]
          if (!s.in_car && Math.hypot(pointGoal[0] - s.x, pointGoal[1] - s.z) > 3.2) await travel('point', 'go', st.raw)
          s = await snap()
          if (!s.in_car) {
            await call('tap', 'f')
            const lim = (await call('clock')) + 5
            do { await wait(0.25); s = await snap() } while (!s.in_car && (await call('clock')) < lim)
          }
          if (!s.in_car) { await toolFallback('mount', 'walking to his motor and F did not get him in', st.raw); await wait(0.4); await call('tap', 'f'); await wait(1.5); s = await snap() }
          // (his motor is not there: left at a farm gate on a try before)
          if (!s.in_car) { await toolFallback('spawn', 'no motor where his motor is kept', 'spawn hatch; mount'); await wait(1.0) }
          break
        }
        case 'mountwalk': {
          // the stage's job asks him to get up on its vehicle (its target is the vehicle): walk there, F to get up
          let s = await snap()
          const lim0 = (await call('clock')) + 4
          while (!s.in_car && (!s.job || s.job_tx === undefined) && (await call('clock')) < lim0) { await wait(0.25); s = await snap() }
          if (!s.in_car && s.job && s.job_tx !== undefined && Math.hypot(s.job_tx - s.x, s.job_tz - s.z) > 3.2) await travel('mount', 'mount', st.raw)
          s = await snap()
          if (!s.in_car && s.job_tx !== undefined && Math.hypot(s.job_tx - s.x, s.job_tz - s.z) < 5) {
            await call('tap', 'f')
            const lim = (await call('clock')) + 5
            do { await wait(0.25); s = await snap() } while (!s.in_car && (await call('clock')) < lim)
          }
          if (!s.in_car) {
            await toolFallback('mount', 'walking to the vehicle and F did not get him up', st.raw)
            // (the days: `job goto` stands him beside it; F gets in)
            if (st.raw === 'job goto') { await wait(0.4); await call('tap', 'f'); await wait(1.5) }
          }
          break
        }
        case 'ridealong': {
          // somebody else drives: let them, at real speed (the scenario jumps to the end of the ride)
          const start = await call('clock')
          let s = await snap(), still = 0
          await ev('ride_start', { at: [Math.round(s.x), Math.round(s.z)] })
          while (s.in_car && (await call('clock')) - start < 600) {
            await wait(0.5); s = await snap()
            still = (s.car_kmh || 0) < 1 ? still + 0.5 : 0
            if (still > 40) { await ev('travel_fallback', { kind: 'passenger', why: 'the ride stood still for 40 s', at: [Math.round(s.x), Math.round(s.z)], cmd: st.raw }); await toolFallback('jump', 'the ride stood still for 40 s', st.raw); break }
          }
          await ev('ride_end', { secs: Math.round((await call('clock')) - start), in_car: s.in_car })
          break
        }
        case 'await-scene': {
          // continuous: the scene should begin by itself once the last one is done
          const limit = (await call('clock')) + 30
          let s = await snap()
          while (s.story_scene !== a[0] && (await call('clock')) < limit) { await wait(0.25); s = await snap() }
          if (s.story_scene !== a[0]) {
            await ev('continuity_jump', { want: a[0], was: s.story_scene, done: s.story_done })
            chapter.warnings.push(`${a[0]} did not follow on by itself (story_scene "${s.story_scene}"): jumped with story start`)
            await toolFallback('start', `${a[0]} did not follow on by itself`, `story start ${a[0]}`)
          } else await ev('followed_on', { scene: a[0], at: [Math.round(s.x), Math.round(s.z)] })
          break
        }
        case 'check': {
          await wait(0.3)
          const s = await snap()
          if (st.kind === 'state') break
          const ok = compare(s[a[0]], a[1], a.slice(2).join(' '))
          await ev('check', { check: st.raw, ok, actual: s[a[0]] === undefined ? null : String(s[a[0]]).slice(0, 200) })
          if (!ok) { chapter.warnings.push(`check failed: ${st.raw} (actual ${JSON.stringify(s[a[0]])})`); console.log(`   ! FAIL ${st.raw} (actual ${JSON.stringify(s[a[0]])})`) }
          break
        }
        case 'until': {
          const limit = (await call('clock')) + Number(a[3] ?? 15)
          let ok = false, s
          const s0 = await snap(), n0 = s0.story_n, jl0 = s0.job_last
          // (the days: a count the scenario waits for one at a time, `job_items == 1`, may be
          // past it already: each walk to a bale picks one up)
          const op = opts.days && a[1] === '==' && /^job_(items|stage)$/.test(a[0]) ? '>=' : a[1]
          for (;;) {
            s = await snap(); ok = compare(s[a[0]], op, a[2])
            // (the days: the job failed under it, nothing more to wait for)
            if (!ok && opts.days && a[0].startsWith('job') && !s.job && s.job_last !== jl0 && /^(failed|cancelled)/.test(s.job_last || '')) break
            const over = String(s.story_done || '').split(',').includes(sc.id)
            if (!ok && a[0].startsWith('story_') && a[0] !== 'story_done' && (over || ((a[0] === 'story_control' || a[0] === 'story_mode') && s.story_n > n0))) ok = true
            if (ok || (await call('clock')) >= limit) break
            // waiting for a job to be done with it still on and its next target away from him (a
            // scenario writes as many `job goto` as its seed needed; a stall's sales are three
            // to five): go on with it, as a player would
            if (!noTravel && a[0] === 'job_last' && s.job && s.job !== 'story' && (s.job_dist ?? 0) > 3 && !(opts.days && !s.in_car && s.job_dist > 150)) {
              await travel('job', 'job', 'job goto')
              continue
            }
            if (Date.now() - wallStart > MAX_MIN * 60000) break
            if (Date.now() - pollAt > 1500) { pollAt = Date.now(); await drain() }
            await wait(1 / 15)
          }
          if (!ok && opts.days) {
            res = 'timeout'
            const pick = (s) => s && { x: Math.round(s.x), z: Math.round(s.z), in_car: !!s.in_car, job: s.job || '', job_last: s.job_last || '', job_stage: s.job_stage, job_items: s.job_items, job_dist: s.job_dist, at_board: s.at_board, offers: s.offers, story_scene: s.story_scene || '', story_offer: s.story_offer || '', story_offers: s.story_offers || '', story_day: s.story_day, hour: s.hour, search: s.search || '', heat: s.heat || 0, want: s.story_want || '', want_d: s.story_want_x !== undefined && s.story_want ? Math.round(Math.hypot(s.story_want_x - s.x, s.story_want_z - s.z) * 10) / 10 : null }
            const note = { step: st.raw, actual: s && s[a[0]] !== undefined ? String(s[a[0]]).slice(0, 200) : null, s: pick(s) }
            opts.notes && opts.notes.push(note)
            await ev('days_wait', note)
            console.log(`   . waited in vain: ${st.raw} (it was ${JSON.stringify(s && s[a[0]])})`)
          } else if (!ok) {
            res = 'timeout'
            await ev('timeout', { step: st.raw, actual: s && s[a[0]] !== undefined ? String(s[a[0]]).slice(0, 200) : null, stage: s && s.story_stage_id, mode: s && s.story_mode })
            chapter.warnings.push(`timed out: ${st.raw} (it was ${JSON.stringify(s && s[a[0]])}; stage ${s && s.story_stage_id}, mode ${s && s.story_mode})`)
            console.log(`   ! timed out: ${st.raw} (it was ${JSON.stringify(s && s[a[0]])}; stage ${s && s.story_stage_id}, mode ${s && s.story_mode})`)
          }
          break
        }
        default:
          if (commands.has(st.op)) {
            // (never while he is down: a `spawn` or a `mount` then lands at the wreck, and he
            // wakes somewhere else)
            if ((await snap()).dead) await awaitUp(`before "${st.raw}"`)
            await ev('cmd', st.raw); await call('cmd', st.raw); await wait(0.08)
          }
          else { chapter.warnings.push(`step not understood: ${st.raw}`); await ev('step_skipped', { step: st.raw, scene: sc.id }) }
      }
    } catch (e) {
      chapter.warnings.push(`step failed "${st.raw}": ${String(e).slice(0, 200)}`)
      return 'stop'
    }
    return res
  }

  // ---- the week before the fair, a block at a time (`daysBlocks`): each block played, its goal
  // checked, and when it is not met, why (`diagnose`: the game's fault or the tool's), and tried
  // again from where he is, after getting back on his feet, out of a car, and home to the varder
  // when he woke far from it; after DAYS_TRIES the block is given up: a night is slept where he
  // stands (`story sleep`, the day skipped), an errand is left (`story stop` if it is still on).
  // Each of these is a `tool_fallback`; why the block failed is a `days_finding`, the game's or
  // the tool's.
  const DAYS_TRIES = 3
  let daysRetries = 0
  const partOver = (s, sc) => s.story_scene === sc.until || String(s.story_done || '').split(',').includes(sc.until)
  const goalMet = (g, s, sc) => !g || partOver(s, sc) || compare(s[g[0]], g[1], g[2])
  const counters = async () => ({ downs: downs.length, travels: travelLog.length, hits: await page.evaluate(() => window.__pt.hits || 0), clock: await call('clock') })
  // Why a block did not reach its goal: the game's (a path the game's own way cannot find, the
  // F prompt never shown where he stands, an errand not offered when its day says it is, a bale
  // he stands on that is never picked up) or the tool's (it went down on the way, its journey
  // failed, its driver kept hitting things).
  const diagnose = async (b, s, c0, notes) => {
    const dn = downs.slice(c0.downs), tr = travelLog.slice(c0.travels), hits = (await page.evaluate(() => window.__pt.hits || 0)) - c0.hits
    const goal = b.goal ? b.goal.join(' ') : ''
    const where = `(${Math.round(s.x)}, ${Math.round(s.z)}) ${s.place || s.street || ''}`.trim()
    const base = { block: b.title, goal, day: s.story_day, hour: s.hour, at: [Math.round(s.x), Math.round(s.z)] }
    if (dn.length) {
      const what = dn.map((d) => `${d.dead ? 'flogged' : 'nicked or faded'} at (${d.at})${d.in_car ? ' at the wheel' : ' on foot'}${d.heat ? ', heat ' + d.heat : ''}`).join('; ')
      return { ...base, source: 'tool', title: `${b.title}: he went down on the way (${dn.length})`, detail: `${what}; the driver ${hits} knocks. A sensible player stays out of trouble: the tool's driving or walking, unless the frames show the game at fault` }
    }
    const failed = tr.find((t) => !['done', 'arrived', 'replan'].includes(t.outcome))
    if (failed) {
      if (failed.wayNone) return { ...base, source: 'game', title: `path blocked: the game's way finds no way to (${failed.to}) from (${failed.at})`, detail: `${b.title}: the ${failed.kind} journey ${failed.outcome}, ${failed.left} m short, and the game's own \`way\` round what is solid found none (${failed.wayNone} times). Look at the frames there` }
      return { ...base, source: 'tool', title: `${b.title}: its journey ${failed.outcome}`, detail: `at (${failed.at}), ${failed.left} m from (${failed.to}); the game's way found one each time: the driver` }
    }
    if (hits >= 3) return { ...base, source: 'tool', title: `${b.title}: the driver hit things ${hits} times`, detail: `goal ${goal} not met at ${where}` }
    const last = notes[notes.length - 1]
    // the bed or an errand: he stands on its mark, on foot, nothing on, and F is not offered
    if (b.kind !== 'job' && b.want && b.want !== 'board') {
      const d = s.story_want === b.want ? Math.hypot(s.story_want_x - s.x, s.story_want_z - s.z) : null
      const offers = String(s.story_offers || '').split(',').filter(Boolean)
      if (d !== null && d <= 2.4 && !s.in_car && !s.job && !s.story_scene && s.story_offer !== b.want) {
        if (b.want !== 'bed' && !offers.includes(b.want)) return { ...base, source: 'game', title: `errand ${b.want} is not offered on ${s.story_day} at ${Number(s.hour).toFixed(1)} h`, detail: `he stood ${d.toFixed(1)} m from its start on foot with nothing on; offered: ${offers.join(', ') || 'nothing'}` }
        return { ...base, source: 'game', title: `the F prompt for ${b.want} never showed on its mark`, detail: `he stood ${d.toFixed(1)} m from it (reach 2.4 m) on foot, no job, no scene; story_offer "${s.story_offer}", offered: ${offers.join(', ') || 'nothing'}; ${s.story_day}, ${Number(s.hour).toFixed(1)} h` }
      }
      if (s.story_scene === b.want) return { ...base, source: 'game', title: `errand ${b.want} began and did not finish`, detail: `stage ${s.story_stage_id} (${s.story_mode}), ${s.job_dist ?? '?'} m to its target at ${where}; last wait: ${last ? last.step : 'none'}` }
      if (d !== null && d > 2.4) return { ...base, source: 'tool', title: `${b.title}: did not reach ${b.want}`, detail: `${d.toFixed(1)} m from it at ${where}${s.in_car ? ', in a vehicle' : ''}` }
      if (s.in_car || s.job) return { ...base, source: 'tool', title: `${b.title}: ${s.in_car ? 'still in a vehicle' : 'a ' + s.job + ' job still on'} at ${b.want}`, detail: `F is not offered from a vehicle or with a job on (director/days.rs)` }
    }
    if (b.kind === 'job') {
      const n = notes.find((x) => /job_items/.test(x.step) && x.s && x.s.job && (x.s.job_dist ?? 99) <= 2.5)
      if (n) return { ...base, source: 'game', title: `${n.s.job} job: he stands on the item and it is not picked up`, detail: `${n.s.job_dist} m from the target, job_items ${n.s.job_items}, stage ${n.s.job_stage}, at (${n.s.x}, ${n.s.z})` }
      const nb = notes.find((x) => /at_board|job ==/.test(x.step))
      if (nb && nb.s && nb.s.at_board && !/hay/.test(nb.s.offers || '')) return { ...base, source: 'game', title: 'the hay job is not on the wagon\'s board', detail: `offers "${nb.s.offers}"` }
      if (nb && nb.s && !nb.s.at_board && nb.s.want_d !== null && nb.s.want_d <= 2) return { ...base, source: 'game', title: 'at the board and `at_board` is false', detail: `${nb.s.want_d} m from the nearest board` }
      if (/^failed/.test(s.job_last || '')) return { ...base, source: 'tool', title: `${b.title}: the job failed (${s.job_last})`, detail: `nothing the game did wrong was seen; ${hits} knocks; last wait: ${last ? last.step : 'none'}` }
    }
    return { ...base, source: 'tool', title: `${b.title}: its goal (${goal}) was not met`, detail: `at ${where}; last wait: ${last ? `${last.step} (it was ${last.actual})` : 'none'}` }
  }
  // before another try: on his feet, the search stood for, out of any vehicle, no job in the
  // way of the bed, and home to the varder when he is far from it and the block is there
  const daysRecover = async (b, attempt, diag) => {
    daysRetries++
    await ev('days_retry', { block: b.title, attempt: attempt + 1, why: diag && diag.title, source: diag && diag.source })
    console.log(`   days: ${b.title} again (${diag ? diag.source + ': ' + diag.title : ''})`)
    let s = await awaitUp('before trying again')
    for (let k = 0; k < 120 && (s.search === 'approach' || s.search === 'search'); k++) { await wait(0.25); s = await snap() }
    if (s.in_car) s = await getOut('the days are on foot')
    // (a job still on: in the way of the bed and the errands; and the job's block starts again
    // from the board)
    if (s.job && s.job !== 'story') { await toolFallback('cancel-job', b.kind === 'job' ? `the ${s.job} job is taken again from the board` : `a ${s.job} job still on keeps the bed and the errands from being offered`, 'job cancel'); s = await snap() }
    // the varder: where the bed is
    await call('cmd', 'story want bed'); await wait(0.3); s = await snap()
    const home = [s.story_want_x, s.story_want_z], far = Math.hypot(home[0] - s.x, home[1] - s.z)
    // (`story want board` is the board nearest him: from the General, a town board, so the
    // wagon's job is always tried again from home)
    const near = async (w) => { if (w === 'bed' || w === 'board') return true; await call('cmd', `story want ${w}`); await wait(0.3); const q = await snap(); return q.story_want === w && Math.hypot(q.story_want_x - home[0], q.story_want_z - home[1]) < 200 }
    if (far > 150 && (await near(b.want || 'bed'))) {
      await call('cmd', 'story want bed'); await wait(0.3)
      await toolFallback('home', `${b.title} did not reach its goal and he is ${Math.round(far)} m from the varder (${s.place || s.street || ''}): back there first`, '')
      await travel('story', 'go', 'story goto')
    }
    return 'ok'
  }
  // a block given up: a night slept where he stands, an errand left
  const daysGiveUp = async (b, diag, sc, chapter) => {
    await ev('days_finding', diag)
    chapter.warnings.push(`${b.title}: gave up after ${DAYS_TRIES} tries (${diag.source}: ${diag.title})`)
    let s = await awaitUp('before giving up a block')
    if (b.kind === 'bed') {
      const cmds = (s.story_scene ? 'story stop; ' : '') + (s.job && s.job !== 'story' ? 'job cancel; ' : '') + 'story sleep'
      await toolFallback('skip-day', diag.title, cmds)
      const lim = (await call('clock')) + 40
      while (!goalMet(b.goal, s, sc) && (await call('clock')) < lim) { await wait(0.5); s = await snap() }
      if (!goalMet(b.goal, s, sc)) chapter.warnings.push(`${b.title}: still not met after story sleep`)
    } else {
      const cmds = [s.story_scene && s.story_scene === b.want ? 'story stop' : '', s.job && s.job !== 'story' ? 'job cancel' : ''].filter(Boolean).join('; ')
      await toolFallback('skip-errand', diag.title, cmds)
    }
  }
  const runBlock = async (b, sc, chapter, followOn) => {
    const steps = playSteps(b.text, sc, { followOn, days: true })
    let s = await snap()
    if (goalMet(b.goal, s, sc)) { await ev('days_block', { block: b.title, skip: 'its goal holds already' }); return 'ok' }
    let diag = null
    for (let attempt = 0; attempt < DAYS_TRIES; attempt++) {
      if (attempt > 0) await daysRecover(b, attempt, diag)
      const c0 = await counters(), notes = []
      await ev('days_block', { block: b.title, attempt: attempt + 1, goal: b.goal ? b.goal.join(' ') : '' })
      console.log(`   days: ${b.title}${attempt ? ` (try ${attempt + 1})` : ''}`)
      for (const st of steps) {
        // (a regular greets him once a day: not looked for again)
        const bark = st.op === 'until' && st.args[0] === 'story_bark'
        if (attempt > 0 && bark) continue
        const r = await runStep(st, sc, chapter, { days: true, notes })
        if (r === 'stop') return 'stop'
        if (r === 'timeout' && bark) {
          const n = notes[notes.length - 1]
          // (the greeting may have been said already, as he passed the board: its take was heard)
          const heard = await page.evaluate(() => window.__pt.barkAt ?? -1e9)
          if (n && n.s && n.s.at_board && !n.s.search && (await call('clock')) - heard > 300) await ev('days_finding', { block: b.title, source: 'game', severity: 'low', title: 'the board\'s regular does not greet him', detail: `at the board (offers "${n.s.offers}") on ${n.s.story_day}, no stop and search on: story_bark stayed "${n.actual}" (director/days.rs bark_tick)` })
          continue
        }
        if (r === 'timeout') break
      }
      s = await snap()
      if (goalMet(b.goal, s, sc)) { await ev('days_done', { block: b.title, attempt: attempt + 1 }); return 'ok' }
      diag = await diagnose(b, s, c0, notes)
      await ev('days_diag', diag)
    }
    await daysGiveUp(b, diag, sc, chapter)
    return 'ok'
  }
  const playDays = async (sc, chapter, followOn) => {
    for (const b of daysBlocks(sc.days)) if ((await runBlock(b, sc, chapter, followOn)) === 'stop') return 'stop'
    // the part ends when the scene after it begins, which it does once he sleeps (Wednesday's
    // night brings 05, the last night 06): if it has not, to bed
    const s = await snap()
    if (!partOver(s, sc)) {
      const b = { title: `to bed (${sc.until} had not begun)`, name: 'bed', kind: 'bed', want: 'bed', goal: ['story_scene', '==', sc.until], text: `story want bed\nstory goto\nuntil story_offer == bed 20\ntap f\nuntil story_scene == ${sc.until} 20` }
      if ((await runBlock(b, sc, chapter, followOn)) === 'stop') return 'stop'
    }
    return 'ok'
  }

  for (let si = 0; si < todo.length; si++) {
    const sc = todo[si]
    const followOn = continuous && si > 0
    curScene = sc
    const chapter = { scene: sc.id, title: sc.title, start: (await call('clock')) - clock0, warnings: [] }
    chapters.push(chapter)
    await ev('scene', { id: sc.id, title: sc.title, followOn })
    console.log(`== ${sc.id} "${sc.title}"${followOn ? ' (follows on)' : ''}`)
    let stopped = false
    if (sc.days) stopped = (await playDays(sc, chapter, followOn)) === 'stop'
    else {
      const steps = playSteps(fs.readFileSync(path.join(HERE, 'scenarios', `story-${sc.id}.hw`), 'utf8'), sc, { followOn })
      for (const st of steps) if ((await runStep(st, sc, chapter)) === 'stop') { stopped = true; break }
    }
    const fin = await snap().catch(() => null)
    chapter.end = (fin ? fin.clock : lastClock) - clock0
    // (a part of the days is done once the scene after it has begun)
    chapter.finished = !!fin && (sc.days ? fin.story_scene === sc.until || String(fin.story_done || '').split(',').includes(sc.until) : String(fin.story_done || '').split(',').includes(sc.id))
    if (!chapter.finished) chapter.warnings.push(`the scene did not finish (story_done "${fin && fin.story_done}", stage "${fin && fin.story_stage_id}")`)
    for (const w of chapter.warnings) warnings.push(`${sc.id}: ${w}`)
    console.log(`   ${chapter.finished ? 'finished' : 'NOT finished'} in ${Math.round(chapter.end - chapter.start)} s of game time`)
    // (continuous: a scene that did not finish is the game's finding; the run carries on, the
    // next scene started by `story start` if it does not follow on, a tool fallback; `--stop-on-fail`
    // stops there instead)
    if (stopped || (continuous && !chapter.finished && stopOnFail)) break
  }
  const searchesStood = await page.evaluate(() => window.__pt.searchesStood || 0).catch(() => 0)
  await wait(1.0).catch(() => {})
  const endClock = await call('clock').catch(() => lastClock)
  await cdp.send('Page.stopScreencast').catch(() => {})
  await drain().catch(() => {})
  await page.close()
  await Promise.all(writes)
  fs.closeSync(logFile)
  return { frames, clk, clock0, endClock, warnings, chapters, loadSeconds, realSeconds: Math.round((Date.now() - t0) / 1000), toolFallbacks, toolFallbackKinds, daysRetries, searchesStood }
}

// ------------------------------------------------------------------ the log
function readLog(dir) {
  const f = path.join(dir, 'log.jsonl')
  if (!fs.existsSync(f)) return { snaps: [], events: [] }
  const snaps = [], events = []
  for (const l of fs.readFileSync(f, 'utf8').split('\n')) {
    if (!l) continue
    let r; try { r = JSON.parse(l) } catch (e) { continue }
    if (r.k === 's') snaps.push(r); else events.push(r)
  }
  snaps.sort((a, b) => a.c - b.c)
  events.sort((a, b) => a.c - b.c)
  return { snaps, events }
}

// ------------------------------------------------------------------ the video, on the game clock, with the voices and the score
function probeSecs(f) {
  const r = spawnSync('ffprobe', ['-v', 'error', '-show_entries', 'format=duration', '-of', 'csv=p=0', f], { encoding: 'utf8' })
  return Number((r.stdout || '').trim()) || 0
}

function soundEvents(events, clock0, total) {
  const man = manifest()
  const voices = [], music = []
  for (const e of events) {
    if (e.type === 'voice') {
      const f = man.takes && man.takes[e.data]
      const file = f && path.join(ROOT, 'voice', 'takes', f)
      if (voices.length && voices[voices.length - 1].end == null) voices[voices.length - 1].end = e.vt
      if (file && fs.existsSync(file)) voices.push({ take: e.data, file, at: e.vt, end: null })
    }
    if (e.type === 'music') {
      if (music.length && music[music.length - 1].end == null) music[music.length - 1].end = e.vt
      if (e.data && (man.music || []).includes(e.data)) {
        const file = path.join(WEB, 'music', e.data)
        if (fs.existsSync(file)) music.push({ file, at: e.vt, end: null, name: e.data })
      }
    }
  }
  for (const v of voices) { const d = probeSecs(v.file); v.dur = d; v.end = Math.min(v.end ?? total, v.at + d, total) }
  for (const m of music) m.end = Math.min(m.end ?? total, total)
  return { voices: voices.filter((v) => v.end > v.at + 0.05), music: music.filter((m) => m.end > m.at + 0.2) }
}

function encode(dir, shot) {
  const { frames, clk, clock0, endClock } = shot
  // the game clock of each picture, from its wall time and the page's frame log
  let j = 0
  for (const f of frames) {
    while (j + 1 < clk.length && clk[j + 1][0] <= f.wall) j++
    if (!clk.length) { f.g = 0; continue }
    const [w0, g0] = clk[j], [w1, g1] = clk[Math.min(j + 1, clk.length - 1)]
    f.g = w1 > w0 && f.wall > w0 ? g0 + ((Math.min(f.wall, w1) - w0) / (w1 - w0)) * (g1 - g0) : g0
  }
  const usable = frames.filter((f) => fs.existsSync(f.file) && f.g >= clock0 - 0.5)
  const total = Math.max(1, endClock - clock0)
  const work = path.join(dir, '.work')
  const list = []
  let k = 0, prev = null, run = 0
  const flush = () => { if (prev) list.push(`file '${prev.file}'`, `duration ${(run / FPS).toFixed(5)}`) }
  for (let n = 0; n < Math.round(total * FPS); n++) {
    const g = clock0 + n / FPS
    while (k + 1 < usable.length && usable[k + 1].g <= g) k++
    const f = usable[k]
    if (!f) continue
    if (f === prev) run++
    else { flush(); prev = f; run = 1 }
  }
  flush()
  if (prev) list.push(`file '${prev.file}'`)
  const listFile = path.join(work, 'list.txt')
  fs.writeFileSync(listFile, list.join('\n') + '\n')

  const { events } = readLog(dir)
  const snd = soundEvents(events, clock0, total)
  // the sound track, mixed here (an ffmpeg graph of dozens of delayed inputs crawls on a long run):
  // each take and cue decoded once to mono PCM and added in at its time; the score ducks under a
  // voice (0.5 -> 0.18) and fades out over 0.8 s when it stops, as the page does
  let wav = null
  const inputs = [...snd.voices.map((v) => ({ ...v, gain: 1.0 })), ...snd.music.map((m) => ({ ...m, music: true }))]
  if (inputs.length) {
    const RATE = total > 3600 ? 16000 : 24000
    const N = Math.ceil(total * RATE)
    const mix = new Float32Array(N)
    const voiced = new Uint8Array(Math.ceil(total * 10) + 1)
    for (const v of snd.voices) for (let i = Math.floor(v.at * 10); i <= Math.ceil(v.end * 10) && i < voiced.length; i++) voiced[i] = 1
    for (const a of inputs) {
      const dur = Math.max(0.1, a.end - a.at)
      const r = spawnSync('ffmpeg', ['-v', 'error', '-i', a.file, '-t', dur.toFixed(3), '-ac', '1', '-ar', String(RATE), '-f', 's16le', '-'], { maxBuffer: 1 << 30 })
      if (r.status !== 0 || !r.stdout) continue
      const pcm = new Int16Array(r.stdout.buffer, r.stdout.byteOffset, r.stdout.length >> 1)
      const o = Math.round(a.at * RATE), fadeN = Math.round(0.8 * RATE)
      for (let i = 0; i < pcm.length && o + i < N; i++) {
        let g = a.gain ?? 1
        if (a.music) { g = voiced[Math.floor((o + i) / RATE * 10)] ? 0.18 : 0.5; const left = pcm.length - i; if (left < fadeN) g *= left / fadeN }
        mix[o + i] += (pcm[i] / 32768) * g
      }
    }
    const out = Buffer.alloc(44 + N * 2)
    out.write('RIFF', 0); out.writeUInt32LE(36 + N * 2, 4); out.write('WAVE', 8); out.write('fmt ', 12); out.writeUInt32LE(16, 16); out.writeUInt16LE(1, 20); out.writeUInt16LE(1, 22)
    out.writeUInt32LE(RATE, 24); out.writeUInt32LE(RATE * 2, 28); out.writeUInt16LE(2, 32); out.writeUInt16LE(16, 34); out.write('data', 36); out.writeUInt32LE(N * 2, 40)
    for (let i = 0; i < N; i++) out.writeInt16LE(Math.max(-32768, Math.min(32767, Math.round(mix[i] * 32767))), 44 + i * 2)
    wav = path.join(work, 'sound.wav')
    fs.writeFileSync(wav, out)
  }
  const args = ['-y', '-hide_banner', '-loglevel', 'error', '-f', 'concat', '-safe', '0', '-i', listFile]
  if (wav) args.push('-i', wav)
  const mp4 = path.join(dir, 'video.mp4')
  args.push('-vf', `scale=${W}:${H}:flags=bicubic,setsar=1,fps=${FPS},format=yuv420p`, '-map', '0:v')
  if (wav) args.push('-map', '1:a', '-c:a', 'aac', '-b:a', '96k')
  args.push('-t', total.toFixed(3), '-c:v', 'libx264', '-preset', 'veryfast', '-crf', '23', '-pix_fmt', 'yuv420p', '-movflags', '+faststart', mp4)
  let r = spawnSync('ffmpeg', args, { encoding: 'utf8', maxBuffer: 1 << 26 })
  let audioNote = inputs.length ? `${snd.voices.length} voice takes, ${snd.music.length} music cues` : 'no sound (nothing recorded played)'
  if (r.status !== 0 && inputs.length) {
    // the sound track failed: the picture alone, so that the run is not lost
    audioNote = 'sound track failed: ' + (r.stderr || '').slice(-300)
    const a2 = ['-y', '-hide_banner', '-loglevel', 'error', '-f', 'concat', '-safe', '0', '-i', listFile, '-vf', `scale=${W}:${H}:flags=bicubic,setsar=1,fps=${FPS},format=yuv420p`, '-t', total.toFixed(3), '-c:v', 'libx264', '-preset', 'veryfast', '-crf', '23', '-movflags', '+faststart', mp4]
    r = spawnSync('ffmpeg', a2, { encoding: 'utf8', maxBuffer: 1 << 26 })
  }
  if (r.status !== 0) throw new Error('ffmpeg failed: ' + (r.stderr || '').slice(-800))
  // a small copy to keep (and to fetch back from the build machine)
  const small = path.join(dir, 'video-small.mp4')
  spawnSync('ffmpeg', ['-y', '-hide_banner', '-loglevel', 'error', '-i', mp4, '-vf', 'scale=854:480', '-c:v', 'libx264', '-preset', 'veryfast', '-crf', '31', '-c:a', 'aac', '-b:a', '64k', '-movflags', '+faststart', small])
  return { total, frames: usable.length, audioNote, voices: snd.voices.length, music: snd.music.length }
}

// ------------------------------------------------------------------ frames and contact sheets
const mmss = (s) => s == null ? '' : `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`
const frameAt = (sec) => `frames/t${String(Math.max(0, Math.floor(sec))).padStart(5, '0')}.jpg`

function extractFrames(dir) {
  const mp4 = path.join(dir, 'video.mp4')
  const src = fs.existsSync(mp4) ? mp4 : path.join(dir, 'video-small.mp4')
  if (!fs.existsSync(src)) return
  for (const d of ['frames', 'ev']) { fs.rmSync(path.join(dir, d), { recursive: true, force: true }); fs.mkdirSync(path.join(dir, d), { recursive: true }) }
  // one a second (t00000 = the first second)
  spawnSync('ffmpeg', ['-hide_banner', '-loglevel', 'error', '-i', src, '-vf', 'fps=1,scale=640:-2', '-q:v', '5', '-start_number', '0', path.join(dir, 'frames', 't%05d.jpg')])
  // a full-size frame a moment into every line and every cut-scene shot
  const { snaps, events } = readLog(dir)
  const at = new Set()
  for (const e of events) if (e.type === 'sub' && e.data) at.add(+(e.vt + 0.6).toFixed(1))
  let shot = null
  for (const s of snaps) { const k = `${s.story_cut}|${s.story_shot}`; if (s.story_cut && k !== shot) at.add(+(s.vt + 0.5).toFixed(1)); shot = s.story_cut ? k : null }
  for (const t of [...at].sort((a, b) => a - b)) {
    spawnSync('ffmpeg', ['-hide_banner', '-loglevel', 'error', '-ss', t.toFixed(2), '-i', src, '-frames:v', '1', '-q:v', '4', path.join(dir, 'ev', `e${String(Math.round(t * 10)).padStart(6, '0')}.jpg`)])
  }
}

// the state at a video time (the last snapshot before it)
function stateAt(snaps, vt) {
  let lo = 0, hi = snaps.length - 1, best = snaps[0]
  while (lo <= hi) { const m = (lo + hi) >> 1; if (snaps[m].vt <= vt) { best = snaps[m]; lo = m + 1 } else hi = m - 1 }
  return best || {}
}

async function sheets(browser, base, dir, rel) {
  const sd = path.join(dir, 'sheets')
  fs.rmSync(sd, { recursive: true, force: true }); fs.mkdirSync(sd, { recursive: true })
  const { snaps, events } = readLog(dir)
  const frames = fs.existsSync(path.join(dir, 'frames')) ? fs.readdirSync(path.join(dir, 'frames')).filter((f) => f.endsWith('.jpg')).sort() : []
  const subs = events.filter((e) => e.type === 'sub')
  const subAt = (vt) => { let s = null; for (const e of subs) { if (e.vt > vt) break; s = e } return s && s.data ? s.data : null }
  const esc = (s) => String(s ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c])
  const page = await browser.newPage({ viewport: { width: 1920, height: 1000 } })
  const shoot = async (cells, cols, file, cw) => {
    const html = `<!doctype html><style>body{margin:0;background:#111;display:grid;grid-template-columns:repeat(${cols},${cw}px);font:12px/1.25 Menlo,monospace;color:#eee}figure{margin:0;position:relative;border:1px solid #000}img{width:${cw}px;display:block}figcaption{position:absolute;left:0;right:0;top:0;padding:2px 4px;background:rgba(0,0,0,.55)}figcaption b{color:#ffd23f}.s{position:absolute;left:0;right:0;bottom:0;padding:2px 4px;background:rgba(0,0,0,.6);color:#bfe}</style>${cells.join('')}`
    await page.setContent(html, { waitUntil: 'load' })
    await page.screenshot({ path: file, fullPage: true, type: 'jpeg', quality: 80 })
  }
  // every 2 s of play, 60 s to a sheet
  const per = 30
  const picks = frames.filter((f, i) => i % 2 === 0)
  for (let p = 0; p * per < picks.length; p++) {
    const cells = picks.slice(p * per, (p + 1) * per).map((f) => {
      const t = Number(f.slice(1, 6)), s = stateAt(snaps, t), sub = subAt(t)
      return `<figure><img src="${base}/__pt/${rel}/frames/${f}"><figcaption><b>${mmss(t)}</b> ${esc(s.story_stage_id || '')} ${esc(s.story_mode || '')}${s.story_cut ? ' cut ' + esc(s.story_cut) + '#' + esc(s.story_shot) : ''} ${s.in_car ? Math.round(s.car_kmh || 0) + 'km/h' : ''} ${esc(s.place || s.street || '')}</figcaption>${sub ? `<div class="s">${esc(sub.who)}: ${esc(String(sub.text).slice(0, 60))}</div>` : ''}</figure>`
    })
    await shoot(cells, 6, path.join(sd, `play-${String(p + 1).padStart(3, '0')}.jpg`), 320)
  }
  // every line and cut-scene shot, larger
  const evf = fs.existsSync(path.join(dir, 'ev')) ? fs.readdirSync(path.join(dir, 'ev')).filter((f) => f.endsWith('.jpg')).sort() : []
  for (let p = 0; p * 12 < evf.length; p++) {
    const cells = evf.slice(p * 12, (p + 1) * 12).map((f) => {
      const t = Number(f.slice(1, 7)) / 10, s = stateAt(snaps, t), sub = subAt(t)
      return `<figure><img src="${base}/__pt/${rel}/ev/${f}"><figcaption><b>${mmss(t)}</b> ${esc(s.story_stage_id || '')} ${esc(s.story_mode || '')}${s.story_cut ? ' cut ' + esc(s.story_cut) + '#' + esc(s.story_shot) : ''}</figcaption>${sub ? `<div class="s">${esc(sub.who)}: ${esc(String(sub.text).slice(0, 110))}</div>` : ''}</figure>`
    })
    await shoot(cells, 4, path.join(sd, `lines-${String(p + 1).padStart(3, '0')}.jpg`), 480)
  }
  await page.close()
}

// ------------------------------------------------------------------ the checks
const CODE = {
  stuck: 'core/src/story/director.rs (the stage), core/src/sim/moves.rs + world::collide_circle_at (what blocked him)',
  travel: 'core/src/world.rs collision, core/src/town/graph.rs (what stands on the route); or harness/playthrough.mjs (the driver)',
  timeout: 'core/src/story/director.rs, story/scenes/<scene>.txt',
  check: 'story/scenes/<scene>.txt, core/src/story/director.rs',
  story_errors: 'core/src/story/director.rs',
  console: 'see the message; executor-wasm/main.js, core/src/js.rs',
  http: 'executor-wasm/ (a file the page asks for), game/assets/, voice/manifest.json',
  fps: 'webgpu/src/ (the frame), core/src/town/dress.rs (LOD), core/src/crowd.rs (people)',
  teleport: 'core/src/story/director.rs (put/teleport), core/src/sim.rs, core/src/driven.rs',
  camera: 'core/src/sim/camera.rs, core/src/story/director.rs (the cut-scene camera)',
  popin: 'core/src/story/director/sight.rs, core/src/crowd.rs, core/src/animals.rs',
  walls: 'core/src/crowd.rs place_spots, world::inside_solid',
  geometry: 'core/src/sim/moves.rs footing, world::top_under',
  car: 'core/src/sim/cars.rs, world::road_normal',
  joblost: 'core/src/jobs.rs (fail and retry), core/src/story/director.rs',
  objective: 'core/src/story/director.rs (the stage target), core/src/jobs.rs Sim::job_story',
  overlap: 'executor-wasm/styles.css (#sub against the HUD), executor-wasm/main.js drawStory',
  music: 'core/src/story/director.rs (music cues and stop), story/scenes/<scene>.txt',
  voice: 'core/src/story/director.rs (line timing), voice/takes',
  police: 'core/src/sim/police.rs, core/src/prejudice.rs',
  death: 'core/src/fight.rs, core/src/sim.rs',
  hud: 'core/src/app.rs (toasts, place and district names), core/src/jobs.rs (patches)',
}

// Which findings are the tool's and which the game's (`source`, with `sourceWhy`): the tool's own
// journeys that failed or were blocked, its fallbacks, what a fallback jump left behind (a jump,
// a camera cut, things popping) and what follows in a stage it jumped (a timeout, a failed
// check, a long stage); a crash, a burnt-out car or going down after the driver hit things
// again and again. The rest is the game's. A journey that arrived and the stage did not finish,
// or a scene vehicle not there for a ride stage, stays the game's. (Logs from before the tool
// logged `tool_fallback` are read from `travel_fallback`.)
function tagSources(F, events, snaps) {
  const tools = events.filter((e) => e.type === 'tool_fallback')
  if (!tools.length) for (const e of events) if (e.type === 'travel_fallback') tools.push({ vt: e.vt, data: { what: 'jump', why: 'journey ' + e.data.why, n: stateAt(snaps, e.vt).story_n ?? null } })
  // (walking home is no jump; nor is an errand left with no command)
  const moved = (e) => e.data.what !== 'spawn' && e.data.what !== 'home' && !(e.data.what === 'skip-errand' && !e.data.cmd)
  const jumpSpans = tools.filter(moved).map((e) => [e.vt - 1, e.vt + 5, e.data.why])
  const notGame = (why) => !/did not complete/.test(why || '')
  // the stages (by story_n) that had a tool jump, and the time of the first in each
  const jumpedStage = new Map()
  for (const e of tools) if (moved(e) && notGame(e.data.why) && e.data.n !== null && !jumpedStage.has(e.data.n)) jumpedStage.set(e.data.n, [e.vt, e.data.why])
  const knocks = events.filter((e) => (e.type === 'ap_hit' || e.type === 'ap_stuck') && e.data.mode === 'drive').map((e) => e.vt)
  // a scenario step the tool does not play (`record demo`: the scenario's own made-up record):
  // what the scenario waits for after it, until the next scene, may hang on it
  const scenes = events.filter((e) => e.type === 'scene').map((e) => e.vt)
  // the stages in which the tool stood idle for 20 s with a job on and its target away from him
  // (before it learned to go on with a job while its end was waited for): what failed there is
  // the tool's
  const idle = new Map()
  { let a = null; for (const s of snaps) { const on = s.job && s.job !== '' && (s.job_dist ?? 0) > 3 && !s.ap && (s.speed || 0) < 0.3 && !(s.car_kmh > 1) && !['cut', 'talk', 'choose'].includes(s.story_mode); if (on) { a ??= s; if (s.vt - a.vt > 20 && !idle.has(a.story_n)) idle.set(a.story_n, a.vt) } else a = null } }
  const skipped = events.filter((e) => e.type === 'step_skipped').map((e) => [e.vt, scenes.find((t) => t > e.vt) ?? Infinity, e.data.step])
  for (const f of F) {
    let why = null
    if (f.presetSource) { f.source = f.presetSource; if (f.presetWhy) f.sourceWhy = f.presetWhy; delete f.presetSource; delete f.presetWhy; continue }
    if (f.category === 'tool') why = 'a tool fallback'
    else if (f.category === 'travel' && !/did not complete|when ride stage/.test(f.title)) why = /^blocked/.test(f.title) ? 'the driver was blocked (look at the frames for a game obstacle)' : 'a journey of the tool failed'
    else if (['teleport', 'camera', 'popin'].includes(f.category)) { const j = jumpSpans.find(([a, b]) => f.vt >= a && f.vt <= b); if (j) why = `the tool's jump (${j[2]})` }
    else if (['timeout', 'check', 'stuck', 'objective'].includes(f.category)) {
      const j = jumpedStage.get(f.n), sk = skipped.find(([a, b]) => f.vt >= a && f.vt <= b + 2)
      if (j) why = `the tool jumped in this stage (${j[1]})`
      else if (sk && f.category !== 'stuck') why = `the tool did not play the scenario's \`${sk[2]}\` before it`
      else if (f.category === 'objective' && /did not go down/.test(f.title) && knocks.some((t) => t >= f.vt - 5 && t <= f.vt + 65)) why = 'the driver was blocked'
    }
    if (!why && ['timeout', 'check', 'stuck', 'objective', 'joblost'].includes(f.category) && idle.has(f.n) && (f.category === 'stuck' || f.vt >= idle.get(f.n) - 25)) why = 'the tool stood idle with a job on and its target away from him'
    if (why) { f.source = 'tool'; f.sourceWhy = why; continue }
    if (['death', 'joblost', 'car', 'geometry'].includes(f.category)) {
      if (knocks.filter((t) => t <= f.vt + 1 && t >= f.vt - 45).length >= 2) why = 'the driver hit things again and again just before'
    }
    f.source = why ? 'tool' : 'game'
    if (why) f.sourceWhy = why
  }
}

function analyse(dir, sceneLabel) {
  const meta = fs.existsSync(path.join(dir, 'meta.json')) ? JSON.parse(fs.readFileSync(path.join(dir, 'meta.json'), 'utf8')) : {}
  const { snaps, events } = readLog(dir)
  const F = []
  const add = (f) => {
    const s = stateAt(snaps, f.t)
    F.push({ scene: sceneLabel, severity: 'low', ...f, vt: +f.t.toFixed(1), at: mmss(f.t), frame: frameAt(f.t), stage: f.stage ?? s.story_stage_id ?? '', storyScene: s.story_scene || '', n: s.story_n ?? 0, mode: s.story_mode || '', pos: s.x !== undefined ? [Math.round(s.x), Math.round(s.z)] : null, place: s.place || s.street || s.district || '', code: f.code || CODE[f.category] || '' })
  }
  if (!snaps.length) { return [] }
  const end = snaps[snaps.length - 1].vt

  // spans of things that explain a jump: commands, fallbacks, scene starts, cuts, stage changes
  const explained = []
  for (const e of events) {
    if (['cmd', 'travel_fallback', 'tool_fallback', 'scene', 'continuity_jump', 'start'].includes(e.type)) explained.push([e.vt - 0.4, e.vt + 2.0])
    if (e.type === 'letterbox' || e.type === 'fade') explained.push([e.vt - 0.6, e.vt + 0.8])
  }
  let prev = null
  for (const s of snaps) {
    if (prev && (s.story_stage_id !== prev.story_stage_id || s.story_n !== prev.story_n || s.story_scene !== prev.story_scene || s.story_mode !== prev.story_mode)) explained.push([s.vt - 0.6, s.vt + 1.2])
    if (prev && (s.story_cut !== prev.story_cut || s.story_shot !== prev.story_shot)) explained.push([s.vt - 0.3, s.vt + 0.5])
    if (prev && s.in_car !== prev.in_car) explained.push([s.vt - 1.0, s.vt + 1.0])
    prev = s
  }
  const bins = new Uint8Array(Math.ceil(end * 10) + 40)
  for (const [a, b] of explained) for (let i = Math.max(0, Math.floor(a * 10)); i <= Math.min(bins.length - 1, Math.ceil(b * 10)); i++) bins[i] = 1
  const isExplained = (t) => !!bins[Math.max(0, Math.min(bins.length - 1, Math.round(t * 10)))]
  const travels = []
  { let cur = null; for (const e of events) { if (e.type === 'travel_start') cur = { a: e.vt, data: e.data }; if (e.type === 'travel_end' && cur) { cur.b = e.vt; cur.end = e.data; travels.push(cur); cur = null } } }
  const inTravel = (t) => travels.some((x) => t >= x.a && t <= x.b)
  const staged = (s) => ['cut', 'talk', 'choose'].includes(s.story_mode) || s.sub

  // -- story_errors
  { let last = 0; for (const s of snaps) if ((s.story_errors || 0) > last) { add({ t: s.vt, severity: 'high', category: 'story_errors', title: `story_errors rose to ${s.story_errors}`, detail: 'the director met an error (see the console events around this time)' }); last = s.story_errors } }
  // -- timeouts and failed checks
  for (const e of events) {
    if (e.type === 'timeout') add({ t: e.vt, severity: /story_done|story_n/.test(e.data.step) ? 'high' : 'med', category: 'timeout', title: `timed out: ${e.data.step}`, detail: `it was ${e.data.actual}; stage ${e.data.stage}, mode ${e.data.mode}`, key: e.data.step })
    if (e.type === 'check' && !e.data.ok) add({ t: e.vt, severity: 'high', category: 'check', title: `check failed: ${e.data.check}`, detail: `actual ${e.data.actual}`, key: e.data.check })
    if (e.type === 'continuity_jump') add({ t: e.vt, severity: 'high', category: 'stuck', title: `${e.data.want} did not follow on from ${e.data.was}`, detail: `story_done "${e.data.done}"; the run jumped with story start`, key: 'followon ' + e.data.want })
  }
  // -- console errors and warnings, failed requests
  const seen = {}
  for (const e of events) {
    if (!['console.error', 'console.warn', 'pageerror', 'http'].includes(e.type)) continue
    const msg = typeof e.data === 'string' ? e.data : JSON.stringify(e.data)
    if (/AudioContext|resources\.registry|autoplay|play\(\) request was interrupted|favicon/i.test(msg)) continue
    // a media element aborts its first request and asks again by ranges: not a failure
    if (e.type === 'http' && /ERR_ABORTED/.test(msg) && /\.(opus|ogg|mp3|m4a|wav|flac)\b/i.test(msg)) continue
    const key = e.type + ' ' + msg.replace(/\d+(\.\d+)?/g, '#').slice(0, 120)
    if (seen[key]) { seen[key].count++; continue }
    const sev = e.type === 'pageerror' || /panicked|RuntimeError/.test(msg) ? 'high' : e.type === 'console.warn' ? 'low' : 'med'
    seen[key] = { count: 1 }
    add({ t: e.vt, severity: sev, category: e.type === 'http' ? 'http' : 'console', title: `${e.type}: ${msg.slice(0, 140)}`, detail: msg.slice(0, 600), key, counter: seen[key] })
  }
  for (const e of events) if (e.type === 'dismount') add({ t: e.vt, severity: 'low', category: 'objective', title: `stage ${e.data.stage} (${e.data.verb}) did not finish with him there in a vehicle`, detail: `at (${e.data.at}); the run got down and walked it. If it needs him on foot, the objective should say so`, key: `dismount ${e.data.stage}` })
  for (const e of events) if (e.type === 'remount' && e.data.vehicle && !/spawned/.test(e.data.vehicle)) add({ t: e.vt, severity: 'med', category: 'travel', title: `not on the ${e.data.vehicle} when ride stage ${e.data.stage} began`, detail: '`story mount` did not take (or he had got down): the run mounted again. Check the frames: is the vehicle where the stage expects it?', key: `remount ${e.data.stage}` })
  // -- travel that had to jump
  for (const x of travels) if (x.end && !['done', 'arrived'].includes(x.end.outcome)) add({ t: x.b, severity: x.end.outcome === 'arrived, the stage did not complete' ? 'med' : 'low', category: 'travel', title: `${x.data.kind} journey ${x.end.outcome} (stage ${x.data.stage}, ${x.data.mode}${x.data.vehicle ? ' ' + x.data.vehicle : ''})`, detail: `from ${x.data.from} to ${x.data.to}, route ${x.data.len} m (${x.data.how}); after ${x.end.secs} s at ${x.end.at}, ${x.end.left} m left; fell back to the jump. ${x.end.outcome === 'arrived, the stage did not complete' ? 'He stood on the target and the stage did not finish.' : 'Look at the frames: a wall, a fence, a parked car, or the driver.'}`, key: `travel ${x.data.stage}` })
  // -- blocked on the way (the driver jumping, sidestepping or reversing at one spot), even when it got there in the end
  {
    const st = events.filter((e) => e.type === 'ap_stuck')
    for (let i = 0; i < st.length;) {
      let j = i
      while (j + 1 < st.length && st[j + 1].vt - st[j].vt < 12 && Math.hypot(st[j + 1].data.x - st[i].data.x, st[j + 1].data.z - st[i].data.z) < 15) j++
      if (j > i) {
        const s = stateAt(snaps, st[i].vt)
        add({ t: Math.max(0, st[i].vt - 3), severity: 'low', category: 'travel', title: `blocked on the way for ${Math.round(st[j].vt - st[i].vt + 3)} s at (${st[i].data.x}, ${st[i].data.z}) ${s.street || s.place || ''} (${st[i].data.mode})`, detail: `${j - i + 1} tries to get round; look at the frames: something on the pavement or the road (a wall, a building on the pavement, a parked car, a bollard), or the driver's route`, key: `blocked ${Math.round(st[i].data.x / 20)},${Math.round(st[i].data.z / 20)}` })
      }
      i = j + 1
    }
  }
  // -- fps dips (relative to the run's own median, since filming costs frames)
  {
    const fs_ = snaps.map((s) => s.fps).filter((f) => f > 0).sort((a, b) => a - b)
    const med = fs_.length ? fs_[fs_.length >> 1] : 60
    const lim = Math.min(med * 0.6, 40)
    let a = null, low = 99
    for (const s of snaps) {
      if (s.fps > 0 && s.fps < lim) { if (a === null) { a = s; low = 99 } low = Math.min(low, s.fps) }
      else if (a !== null) {
        if (s.vt - a.vt >= 2) add({ t: a.vt + 0.5, severity: low < 15 ? 'med' : 'low', category: 'fps', title: `frame rate down to ${low} fps for ${Math.round(s.vt - a.vt)} s (median ${med}) at ${a.place || a.street || a.district}`, detail: `mode ${a.story_mode}${a.story_cut ? ', cut ' + a.story_cut + ' shot ' + a.story_shot : ''}; nodes ${a.nodes}, cars ${a.cars}, people ${a.humans}, props ${a.props}, cells ${a.cells}, cops ${a.cops}${a.in_car ? ', driving ' + Math.round(a.car_kmh) + ' km/h' : ''}`, key: `fps ${a.place || a.street || a.district}` })
        a = null
      }
    }
  }
  // -- jumps in position and camera
  prev = null
  for (const s of snaps) {
    if (prev && s.c - prev.c < 0.4 && s.c > prev.c) {
      const d = Math.hypot(s.x - prev.x, s.z - prev.z), dt = s.c - prev.c
      const vmax = (prev.in_car || s.in_car) ? 70 : 25
      if (d > Math.max(6, vmax * dt * 2) && !isExplained(s.vt)) add({ t: s.vt, severity: 'high', category: 'teleport', title: `the player jumped ${Math.round(d)} m in ${dt.toFixed(2)} s with nothing to explain it`, detail: `(${Math.round(prev.x)},${Math.round(prev.z)}) -> (${Math.round(s.x)},${Math.round(s.z)}); mode ${prev.story_mode} -> ${s.story_mode}, in_car ${prev.in_car} -> ${s.in_car}${s.ragdoll ? ', ragdoll' : ''}`, key: `jump ${s.story_stage_id}` })
      if (s.cam && prev.cam && !s.story_cut && !prev.story_cut && !staged(s) && !staged(prev)) {
        const dc = Math.hypot(s.cam[0] - prev.cam[0], s.cam[2] - prev.cam[2])
        if (dc > Math.max(12, d * 3 + 8) && !isExplained(s.vt)) add({ t: s.vt, severity: 'med', category: 'camera', title: `the camera jumped ${Math.round(dc)} m in play`, detail: `player moved ${d.toFixed(1)} m; mode ${s.story_mode}`, key: `camjump ${s.story_stage_id}` })
      }
    }
    prev = s
  }
  // -- things popping in or out: the scene's horses and traps near him at once; crowds of people or cars at once
  prev = null
  for (let si = 0; si < snaps.length; si++) {
    const s = snaps[si]
    if (prev && s.c - prev.c < 0.4 && !isExplained(s.vt)) {
      // (traps: the game counts those that come or go in sight, `trap_pops`; the count of traps
      // about changes with one far off and out of sight as often as not)
      if (s.trap_pops !== undefined && prev.trap_pops !== undefined && s.trap_pops > prev.trap_pops) add({ t: s.vt, severity: 'med', category: 'popin', title: `a horse and trap came or went in sight (trap_pops ${prev.trap_pops} -> ${s.trap_pops})`, detail: `traps ${prev.traps} -> ${s.traps}, nearest ${s.trap_dist} m; check the frame`, key: `trappop ${s.story_stage_id}` })
      // (anything within 80 m of the camera, in sight, coming, going or jumping in a step: the
      // game watches for it itself, `pops` (core/src/sim/pops.rs). The counts of the whole
      // loaded town change whenever a tile 240 to 480 m off is made or dropped, which is what
      // the older checks below took for pops (intD: "horses 10 -> 2" was the Cob Close and Fair
      // Field tile dropped 440 m behind him): they are only for logs from before the field.)
      if (s.pops !== undefined && prev.pops !== undefined) {
        if (s.pops > prev.pops) add({ t: s.vt, severity: 'med', category: 'popin', title: `${s.pop_last} in one frame, in sight of the camera (pops ${prev.pops} -> ${s.pops})`, detail: `${s.place || s.street || ''}; check the frame`, key: `pops ${(s.pop_last || '').split(' ').slice(0, 2).join(' ')} ${s.story_stage_id}` })
        if (s.people_pops > prev.people_pops) add({ t: s.vt, severity: 'low', category: 'popin', title: `somebody came, went or jumped in one frame within 80 m in sight (people_pops ${prev.people_pops} -> ${s.people_pops})`, detail: `last: ${s.pop_last}; ${s.place || s.street || ''}`, key: `peoplepops ${s.story_stage_id}` })
        prev = s
        continue
      }
      for (const [k, dk, near] of [['horses', 'horse_dist', 60], ['traps', 'trap_dist', 60]]) {
        if (k === 'traps' && s.trap_pops !== undefined) continue
        if (s[k] !== undefined && prev[k] !== undefined && s[k] !== prev[k]) {
          const dn = Math.min(prev[dk] ?? 999, s[dk] ?? 999)
          if (dn >= 0 && dn < near) add({ t: s.vt, severity: 'med', category: 'popin', title: `${k} ${prev[k]} -> ${s[k]} at once with one ${Math.round(dn)} m away`, detail: `${dk} ${prev[dk]} -> ${s[dk]}; check the frame: did it vanish or appear in view?`, key: `${k} ${s.story_stage_id}` })
        }
      }
      // (crossing into another district streams its people, parked cars and props: not counted)
      let border = null
      const atBorder = () => { if (border === null) { border = false; for (let q = Math.max(0, si - 120); q < Math.min(snaps.length, si + 120); q++) { const o = snaps[q]; if (Math.abs(o.vt - s.vt) < 3 && (o.district !== s.district || o.cells !== s.cells)) { border = true; break } } } return border }
      for (const [k, lim] of [['humans', 4], ['cars', 8], ['props', 10]]) {
        const d = (s[k] ?? 0) - (prev[k] ?? 0)
        if (Math.abs(d) >= lim && !atBorder()) add({ t: s.vt, severity: 'low', category: 'popin', title: `${k} ${d > 0 ? '+' : ''}${d} in one frame with no cells loading`, detail: `${prev[k]} -> ${s[k]}; ${s.place || s.street || ''}. Look at the frame for something that popped.`, key: `${k}pop ${s.story_stage_id}` })
      }
    }
    prev = s
  }
  // -- runs of a condition: people in walls, falling, ragdoll, cars on their side, wet
  const runs = (pred, minSecs, mk) => {
    let a = null, worst = null
    for (const s of snaps) {
      if (pred(s)) { if (!a) { a = s; worst = s } else if (mk.worse && mk.worse(s, worst)) worst = s }
      else if (a) { if (s.vt - a.vt >= minSecs) mk.add(a, s, worst); a = null }
    }
    if (a && end - a.vt >= minSecs) mk.add(a, snaps[snaps.length - 1], worst)
  }
  runs((s) => (s.humans_in_walls || 0) > 0, 0.5, { worse: (s, w) => s.humans_in_walls > w.humans_in_walls, add: (a, b, w) => add({ t: a.vt, severity: 'med', category: 'walls', title: `${w.humans_in_walls} people inside walls for ${Math.round(b.vt - a.vt)} s near ${a.place || a.street || a.district}`, detail: `humans_in_walls > 0 from ${mmss(a.vt)} to ${mmss(b.vt)} at (${Math.round(a.x)},${Math.round(a.z)})${w.in_wall ? `: ${w.in_wall}` : ''}`, key: `walls ${a.place || a.street || a.district}` }) })
  runs((s) => s.move === 'air' && !s.in_car, 2.5, { add: (a, b) => add({ t: a.vt, severity: 'high', category: 'geometry', title: `in the air for ${(b.vt - a.vt).toFixed(1)} s (falling?)`, detail: `y ${a.y} -> ${b.y}, air_h ${a.air_h}`, key: `air ${a.story_stage_id}` }) })
  runs((s) => s.ragdoll && !s.box_lock && !(s.box_foes > 0), 6, { add: (a, b) => add({ t: a.vt, severity: 'med', category: 'geometry', title: `on the floor (ragdoll) for ${Math.round(b.vt - a.vt)} s outside a fight`, detail: `at (${Math.round(a.x)},${Math.round(a.z)}), mode ${a.story_mode}`, key: `ragdoll ${a.story_stage_id}` }) })
  runs((s) => s.in_car && (s.car_tilt || 0) > 55, 0.4, { add: (a, b) => add({ t: a.vt, severity: 'high', category: 'car', title: `vehicle on its side or roof (tilt ${Math.round(a.car_tilt)} deg)`, detail: `for ${(b.vt - a.vt).toFixed(1)} s at (${Math.round(a.x)},${Math.round(a.z)})`, key: `tilt ${a.story_stage_id}` }) })
  runs((s) => s.in_car && (s.car_wet || 0) > 1, 0.5, { add: (a, b) => add({ t: a.vt, severity: 'high', category: 'car', title: 'vehicle in the water', detail: `car_wet ${a.car_wet} at (${Math.round(a.x)},${Math.round(a.z)})`, key: `wet ${a.story_stage_id}` }) })
  runs((s) => !s.in_car && s.swim, 1, { add: (a, b) => add({ t: a.vt, severity: 'med', category: 'geometry', title: `in the water for ${Math.round(b.vt - a.vt)} s`, detail: `at (${Math.round(a.x)},${Math.round(a.z)})`, key: `swim ${a.story_stage_id}` }) })
  runs((s) => s.in_car && /w/.test(s.keys || '') && (s.car_kmh || 0) < 2 && s.ap === 'go', 8, { add: (a, b) => add({ t: a.vt, severity: 'low', category: 'car', title: `vehicle not moving with the throttle on for ${Math.round(b.vt - a.vt)} s`, detail: `at (${Math.round(a.x)},${Math.round(a.z)}) ${a.street || ''}`, key: `carstuck ${a.story_stage_id}` }) })
  // -- standing still while the stage waits (not in a cut, a conversation or a line)
  runs((s) => !staged(s) && ['job', 'approach', 'play'].includes(s.story_mode) && (s.speed || 0) < 0.3 && !(s.car_kmh > 1), 45, { add: (a, b) => add({ t: a.vt, severity: 'med', category: 'stuck', title: `not moving for ${Math.round(b.vt - a.vt)} s while stage ${a.story_stage_id} waits`, detail: `objective "${a.job_text || ''}", ${a.job_dist ?? '?'} m to go`, key: `still ${a.story_stage_id}` }) })
  // -- the stage making no progress
  { let a = snaps[0]; for (const s of snaps) { if (s.story_n !== a.story_n || s.story_scene !== a.story_scene) { if (s.vt - a.vt > 300 && !['cut'].includes(a.story_mode)) add({ t: a.vt, severity: 'med', category: 'stuck', title: `stage ${a.story_stage_id} took ${Math.round(s.vt - a.vt)} s`, detail: 'long for a stage: see the timeline', key: `long ${a.story_stage_id}` }); a = s } } }
  // -- the distance to the objective not going down while travelling
  for (const x of travels) {
    const ss = snaps.filter((s) => s.vt >= x.a && s.vt <= x.b && s.job_dist !== undefined)
    let a = ss[0]
    for (const s of ss) {
      if (s.job_dist < (a.job_dist ?? 0) - 5 || s.job_tx !== a.job_tx) a = s
      else if (s.vt - a.vt > 60) { add({ t: a.vt, severity: 'low', category: 'objective', title: `the distance to "${a.job_text || a.story_stage_id}" did not go down for 60 s`, detail: `${a.job_dist} m at ${mmss(a.vt)}, ${s.job_dist} m at ${mmss(s.vt)}`, key: `dist ${a.story_stage_id}` }); break }
    }
  }
  // -- the objective text flickering
  { const objs = events.filter((e) => e.type === 'obj'); for (let i = 0; i + 5 < objs.length; i++) if (objs[i + 5].vt - objs[i].vt < 10) { add({ t: objs[i].vt, severity: 'low', category: 'objective', title: 'the objective text changed 6 times in 10 s', detail: objs.slice(i, i + 6).map((e) => JSON.stringify(e.data)).join(' / ').slice(0, 400), key: `objflick ${objs[i].vt}` }); i += 5 } }
  // -- jobs failing again and again (the old JOB LOST loop)
  {
    const fails = []
    prev = null
    for (const s of snaps) { if (prev && s.job_last !== prev.job_last && /^failed/.test(s.job_last || '')) fails.push(s); prev = s }
    const bigs = events.filter((e) => (e.type === 'big' && /LOST|FAIL|WASTED|BUSTED|NICKED|FLOGGED/i.test(e.data.join(' '))) || (e.type === 'toast' && /job.*lost|lost.*job|failed/i.test(e.data) && !/muskra|police/i.test(e.data)))
    if (fails.length >= 2 || bigs.length >= 2) add({ t: (fails[0] || bigs[0]).vt, severity: 'high', category: 'joblost', title: `a job failed ${Math.max(fails.length, bigs.length)} times`, detail: [...fails.map((s) => `${mmss(s.vt)} ${s.job_last}`), ...bigs.map((e) => `${mmss(e.vt)} ${JSON.stringify(e.data)}`)].join('; ').slice(0, 600), key: 'joblost' })
    else if (fails.length === 1) add({ t: fails[0].vt, severity: 'med', category: 'joblost', title: `job failed: ${fails[0].job_last}`, detail: `stage ${fails[0].story_stage_id}`, key: 'jobfail' })
    for (const e of events) if (e.type === 'big' && /WASTED|BUSTED|NICKED|DEAD|FLOGGED/i.test(e.data.join(' '))) add({ t: e.vt, severity: 'high', category: 'death', title: `big message: ${e.data.join(' / ')}`, detail: '', key: 'big ' + e.data[0] })
  }
  // -- the same toast again and again (a place name flickering at a boundary)
  {
    const ts = events.filter((e) => e.type === 'toast'), done = new Set()
    for (let i = 0; i < ts.length; i++) {
      if (done.has(ts[i].data)) continue
      const same = ts.filter((e) => e.data === ts[i].data && e.vt >= ts[i].vt && e.vt - ts[i].vt < 30)
      if (same.length >= 3) { done.add(ts[i].data); add({ t: ts[i].vt, severity: 'low', category: 'hud', title: `toast "${ts[i].data}" shown ${same.length} times in 30 s`, detail: 'a place or district name toggling at a boundary, or a message repeated: ' + same.map((e) => mmss(e.vt)).join(', '), key: 'toast ' + ts[i].data }) }
    }
  }
  // -- police about in a story scene
  runs((s) => (s.heat || 0) >= 2, 3, { add: (a, b) => add({ t: a.vt, severity: 'low', category: 'police', title: `police heat ${a.heat} for ${Math.round(b.vt - a.vt)} s`, detail: `${a.cops} cops; stage ${a.story_stage_id}`, key: `heat ${a.story_stage_id}` }) })
  // -- subtitles over the HUD
  { const ov = {}; for (const e of events) if (e.type === 'overlap' && e.data) { const k = e.data.ids.join(','); if (!ov[k]) { ov[k] = 1; add({ t: e.vt, severity: 'med', category: 'overlap', title: `the subtitle overlaps the HUD: ${k}`, detail: `subtitle box ${e.data.sub}`, key: `overlap ${k}` }) } } }
  // -- the score playing on into play (the author's rule: music only over staged moments)
  {
    let cue = null, from = null
    const man = manifest()
    const musicEv = events.filter((e) => e.type === 'music')
    let mi = 0, reported = new Set()
    let freeSince = null
    for (const s of snaps) {
      while (mi < musicEv.length && musicEv[mi].vt <= s.vt) { cue = musicEv[mi].data && (man.music || []).includes(musicEv[mi].data) ? musicEv[mi].data : (musicEv[mi].data ? musicEv[mi].data + ' (not on this machine)' : null); from = musicEv[mi].vt; mi++; freeSince = null }
      const free = !staged(s) && s.story_mode !== 'narrate' && !s.sub
      if (cue && free) { freeSince ??= s.vt; if (s.vt - freeSince > 15 && !reported.has(from)) { reported.add(from); add({ t: freeSince, severity: 'med', category: 'music', title: `music "${cue}" plays on into play`, detail: `started at ${mmss(from)}; still playing ${Math.round(s.vt - freeSince)} s after control came back (stage ${s.story_stage_id}, mode ${s.story_mode})`, key: `music ${cue}` }) } }
      else freeSince = null
    }
  }
  // -- voice lines: cut off, and long gaps inside a conversation or cut
  {
    const subs = events.filter((e) => e.type === 'sub')
    const voices = events.filter((e) => e.type === 'voice')
    const man = manifest()
    for (let i = 0; i + 1 < voices.length; i++) {
      const f = man.takes && man.takes[voices[i].data]
      const file = f && path.join(ROOT, 'voice', 'takes', f)
      if (!file || !fs.existsSync(file)) continue
      const d = probeSecs(file), gap = voices[i + 1].vt - voices[i].vt
      if (d > 0 && gap < d - 0.35) add({ t: voices[i + 1].vt, severity: 'med', category: 'voice', title: `take ${voices[i].data} cut off by ${voices[i + 1].data}`, detail: `the take lasts ${d.toFixed(1)} s; the next began ${gap.toFixed(1)} s after it`, key: `cut ${voices[i].data}` })
    }
    let lastEnd = null
    for (const e of subs) {
      const s = stateAt(snaps, e.vt)
      if (!e.data) { lastEnd = { vt: e.vt, mode: s.story_mode, cut: s.story_cut, n: s.story_n }; continue }
      if (lastEnd && (['talk', 'cut', 'choose'].includes(s.story_mode)) && s.story_n === lastEnd.n && s.story_mode === lastEnd.mode) {
        const gap = e.vt - lastEnd.vt
        if (gap > 3) add({ t: lastEnd.vt, severity: 'low', category: 'voice', title: `${gap.toFixed(1)} s of silence between lines (${s.story_mode}${s.story_cut ? ' ' + s.story_cut : ''})`, detail: `before "${e.data.who}: ${String(e.data.text).slice(0, 80)}"`, key: `gap ${e.vt}` })
      }
      lastEnd = null
    }
  }
  // -- what the tool did that a player could not (a jump, a mount, a spawned car, a scene
  // started): each is a finding of its own, and marks what followed from it as the tool's
  // -- the days before the fair: a block (a night, the chores, the board's job, an evening) that
  // did not reach its goal after its tries, and why: the game's (a path its own way cannot find,
  // a prompt never shown, an item never picked up) or the tool's (it went down, its journey
  // failed); the source is the diagnosis's, not guessed again here
  for (const e of events) if (e.type === 'days_finding') {
    const d = e.data || {}
    // (a regular's greeting heard in the 5 minutes before: said as he passed the board)
    if (/does not greet/.test(d.title || '') && events.some((v) => v.type === 'voice' && /^days-neighbours\./.test(v.data) && v.vt <= e.vt && v.vt > e.vt - 300)) continue
    add({ t: e.vt, severity: d.severity || (d.source === 'game' ? 'high' : 'med'), category: 'days', title: d.title, detail: `${d.block ? d.block + '. ' : ''}${d.detail || ''}${d.goal ? ` (goal: ${d.goal})` : ''}`, key: `days ${d.title}`, presetSource: d.source === 'game' ? 'game' : 'tool', presetWhy: d.source === 'game' ? null : `the days: ${d.title}`, code: d.source === 'game' ? 'core/src/story/director/days.rs, story/scenes/days-*.txt, core/src/jobs.rs (see the detail)' : 'harness/playthrough.mjs (the days)' })
  }
  const tools = events.filter((e) => e.type === 'tool_fallback')
  for (const e of tools) {
    if (e.data.what === 'jump' && /^journey /.test(e.data.why)) continue // (the travel finding says it)
    add({ t: e.vt, severity: e.data.what === 'spawn' ? 'low' : 'med', category: 'tool', title: `tool fallback (${e.data.what}): ${e.data.why}`, detail: `${e.data.cmd ? 'sent `' + e.data.cmd + '`' : ''} at (${e.data.at}), stage ${e.data.stage}`, key: `tool ${e.data.what} ${e.data.stage}`, code: 'harness/playthrough.mjs' })
  }
  tagSources(F, events, snaps)
  // group repeats of the same thing
  const out = []
  const byKey = {}
  for (const f of F) {
    const k = f.category + '|' + (f.key || f.title)
    if (byKey[k]) { byKey[k].repeats.push({ t: f.vt, at: f.at, frame: f.frame }); continue }
    f.repeats = []
    byKey[k] = f
    out.push(f)
  }
  for (const f of out) { if (f.counter) { f.count = f.counter.count; delete f.counter } delete f.key; f.count = (f.count || 1) + f.repeats.length }
  return out
}

// ------------------------------------------------------------------ the report
const SEV = { high: 3, med: 2, low: 1 }
function esc(s) { return String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]) }

function timeline(dir) {
  const { snaps, events } = readLog(dir)
  const T = []
  let prev = null
  for (const s of snaps) {
    if (!prev || s.story_scene !== prev.story_scene) T.push([s.vt, 'scene', s.story_scene])
    if (!prev || s.story_stage_id !== prev.story_stage_id || s.story_n !== prev.story_n) T.push([s.vt, 'stage', `${s.story_stage_id} (${s.story_n} done) ${s.story_mode}`])
    else if (s.story_mode !== prev.story_mode) T.push([s.vt, 'mode', s.story_mode])
    if (s.story_cut && (!prev || s.story_shot !== prev.story_shot || s.story_cut !== prev.story_cut)) T.push([s.vt, 'shot', `${s.story_cut} #${s.story_shot}`])
    if (prev && s.in_car !== prev.in_car) T.push([s.vt, 'car', s.in_car ? 'in a vehicle' : 'on foot'])
    prev = s
  }
  for (const e of events) {
    const d = e.data
    switch (e.type) {
      case 'sub': if (d) T.push([e.vt, 'line', `${d.who ? d.who + ': ' : ''}${d.text}`]); break
      case 'obj': if (d) T.push([e.vt, 'objective', d]); break
      case 'choices': if (d) T.push([e.vt, 'choice', d]); break
      case 'title': T.push([e.vt, 'title', d]); break
      case 'toast': T.push([e.vt, 'toast', d]); break
      case 'big': T.push([e.vt, 'big', d.join(' / ')]); break
      case 'voice': T.push([e.vt, 'voice', d]); break
      case 'music': T.push([e.vt, 'music', d || '(stop)']); break
      case 'travel_start': T.push([e.vt, 'travel', `${d.kind} ${d.mode}${d.vehicle ? ' ' + d.vehicle : ''} ${d.len} m to ${d.to} (${d.how})`]); break
      case 'travel_end': T.push([e.vt, 'travel', `${d.outcome} after ${d.secs} s${d.left != null ? ', ' + d.left + ' m left' : ''}`]); break
      case 'travel_fallback': T.push([e.vt, 'fallback', `${d.why}: ${d.cmd}`]); break
      case 'tool_fallback': T.push([e.vt, 'tool', `${d.what}: ${d.why}${d.cmd ? ' (' + d.cmd + ')' : ''}`]); break
      case 'travel_replan': T.push([e.vt, 'travel', `planned again: ${d.why}`]); break
      case 'park_walk': T.push([e.vt, 'travel', `parked to walk (${d.why})`]); break
      case 'down': T.push([e.vt, 'down', `down (${d.why}) at ${d.at}`]); break
      case 'woke': T.push([e.vt, 'down', `came to at ${d.at}, ${d.moved} m away, after ${d.secs} s`]); break
      case 'ap_hit': T.push([e.vt, 'travel', `hit something at (${d.x}, ${d.z}), try ${d.tries}`]); break
      case 'ride_start': case 'ride_end': T.push([e.vt, 'ride', e.type === 'ride_start' ? 'driven' : `out after ${d.secs} s`]); break
      case 'timeout': T.push([e.vt, 'timeout', d.step]); break
      case 'check': T.push([e.vt, d.ok ? 'check' : 'FAILED', d.check]); break
      case 'console.error': case 'pageerror': case 'http': T.push([e.vt, 'error', typeof d === 'string' ? d.slice(0, 200) : JSON.stringify(d)]); break
      case 'cmd': T.push([e.vt, 'cmd', d]); break
      case 'remount': T.push([e.vt, 'travel', `story mount ${d.vehicle} again for ${d.stage}`]); break
      case 'dismount': T.push([e.vt, 'travel', `got down from the vehicle to finish ${d.stage}`]); break
      case 'continuity_jump': T.push([e.vt, 'jump', `${d.want} did not follow on`]); break
      case 'followed_on': T.push([e.vt, 'follow-on', d.scene]); break
      case 'days_block': T.push([e.vt, 'days', d.skip ? `${d.block}: skipped, ${d.skip}` : `${d.block}${d.attempt > 1 ? ' (try ' + d.attempt + ')' : ''}: until ${d.goal}`]); break
      case 'days_done': T.push([e.vt, 'days', `${d.block}: done`]); break
      case 'days_wait': T.push([e.vt, 'days', `waited in vain: ${d.step} (it was ${d.actual})`]); break
      case 'days_diag': T.push([e.vt, 'days', `not done (${d.source}): ${d.title}`]); break
      case 'days_retry': T.push([e.vt, 'days', `again, try ${d.attempt}`]); break
      case 'days_finding': T.push([e.vt, 'FAILED', `${d.source}: ${d.title}`]); break
      case 'search_stood': T.push([e.vt, 'travel', `stood for a stop and search at ${d.at}`]); break
      case 'bail': T.push([e.vt, 'travel', `out of the burning car at ${d.at}`]); break
    }
  }
  return T.sort((a, b) => a[0] - b[0])
}

function writeReport(bdir) {
  const name = path.basename(bdir)
  const dirs = fs.readdirSync(bdir, { withFileTypes: true }).filter((d) => d.isDirectory() && fs.existsSync(path.join(bdir, d.name, 'meta.json'))).map((d) => d.name).sort((a, b) => (a === 'continuous') - (b === 'continuous') || a.localeCompare(b))
  const visual = fs.existsSync(path.join(bdir, 'visual.json')) ? JSON.parse(fs.readFileSync(path.join(bdir, 'visual.json'), 'utf8')).findings || [] : []
  const all = []
  const sections = []
  for (const d of dirs) {
    const meta = JSON.parse(fs.readFileSync(path.join(bdir, d, 'meta.json'), 'utf8'))
    const auto = fs.existsSync(path.join(bdir, d, 'findings.json')) ? JSON.parse(fs.readFileSync(path.join(bdir, d, 'findings.json'), 'utf8')) : []
    const vis = visual.filter((v) => v.dir === d).map((v) => ({ ...v, visual: true, at: v.at || mmss(v.vt), frame: v.frame || frameAt(v.vt) }))
    const fs_ = [...auto, ...vis].sort((a, b) => SEV[b.severity] - SEV[a.severity] || a.vt - b.vt)
    fs_.forEach((f, i) => { f.dir = d; f.id = f.id || `${d.slice(0, 2)}-${f.visual ? 'V' : 'A'}${i + 1}` })
    all.push(...fs_)
    const T = timeline(path.join(bdir, d))
    const vid = `v-${d}`
    const seek = (t, text) => `<a class="seek" href="#${esc(d)}" data-v="${vid}" data-t="${Math.max(0, t - 1).toFixed(1)}">${text ?? mmss(t)}</a>`
    const isTool = (f) => f.source === 'tool'
    const row = (f) => `<tr class="sev-${f.severity}"><td><span class="sev ${f.severity}">${f.severity}</span></td><td>${seek(f.vt)}${f.repeats && f.repeats.length ? `<div class="muted">+${f.repeats.length}: ${f.repeats.slice(0, 6).map((r) => seek(r.t, r.at)).join(' ')}</div>` : ''}</td>
      <td><a href="${esc(d)}/${esc(f.frame)}" target="_blank"><img loading="lazy" src="${esc(d)}/${esc(f.frame)}"></a></td>
      <td><b>${esc(f.title)}</b>${f.visual ? ' <span class="tag">seen</span>' : ''}<div>${esc(f.detail || '')}</div><div class="muted">${esc(f.category)} · ${esc(f.storyScene || '')} stage <code>${esc(f.stage)}</code> ${f.pos ? '· (' + f.pos.join(', ') + ')' : ''} ${esc(f.place || '')}</div><div class="muted">code: ${esc(f.code || '')}</div>${f.task ? `<div class="muted">task: ${esc(f.task)}</div>` : ''}${f.sourceWhy ? `<div class="muted">tool: ${esc(f.sourceWhy)}</div>` : ''}<details><summary>repro</summary><pre>${esc(repro(f, meta))}</pre></details></td></tr>`
    const gameF = fs_.filter((f) => !isTool(f)), toolF = fs_.filter(isTool)
    const rows = gameF.map(row).join('\n'), toolRows = toolF.map(row).join('\n')
    const tl = T.map(([t, k, v]) => `<tr class="k-${esc(k)}"><td>${seek(t)}</td><td>${esc(k)}</td><td>${esc(String(v).slice(0, 220))}</td></tr>`).join('\n')
    const counts = { high: 0, med: 0, low: 0 }
    for (const f of gameF) counts[f.severity]++
    const sheetsList = fs.existsSync(path.join(bdir, d, 'sheets')) ? fs.readdirSync(path.join(bdir, d, 'sheets')).filter((f) => f.endsWith('.jpg')).sort() : []
    sections.push(`<section id="${esc(d)}"><h2>${esc(d)} <span class="muted">${esc(meta.title || '')}</span></h2>
<p class="meta">${meta.continuous ? 'continuous: ' + esc((meta.chapters || []).map((c) => c.scene + (c.finished ? '' : ' (not finished)')).join(' → ')) + ' · ' : ''}${mmss(meta.seconds)} played · ${meta.realSeconds} s to film · ${meta.client} · ${esc(meta.audio || '')} · ${meta.finished ? 'finished' : '<b>not finished</b>'} · <span class="sev high">${counts.high}</span> <span class="sev med">${counts.med}</span> <span class="sev low">${counts.low}</span> game · ${toolF.length} the tool's${meta.toolFallbacks ? ` · ${meta.toolFallbacks} tool fallbacks${meta.toolFallbackKinds ? ' (' + Object.entries(meta.toolFallbackKinds).map(([k, v]) => `${esc(k)} ${v}`).join(', ') + ')' : ''}` : ''}${meta.daysRetries ? ` · ${meta.daysRetries} days blocks tried again` : ''}${meta.searchesStood ? ` · stood for ${meta.searchesStood} stop and searches` : ''}</p>
<video id="${vid}" controls preload="metadata"><source src="${esc(d)}/video.mp4" type="video/mp4"><source src="${esc(d)}/video-small.mp4" type="video/mp4"></video>
${(meta.chapters || []).length > 1 ? `<p>Chapters: ${meta.chapters.map((c) => seek(c.start, esc(c.scene))).join(' · ')}</p>` : ''}
${meta.warnings && meta.warnings.length ? `<details class="warn" open><summary>${meta.warnings.length} notes from the run</summary><ul>${meta.warnings.map((w) => `<li>${esc(w)}</li>`).join('')}</ul></details>` : ''}
<h3>Findings in the game (${gameF.length})</h3>${gameF.length ? `<table class="find"><thead><tr><th>sev</th><th>at</th><th>frame</th><th>what</th></tr></thead><tbody>${rows}</tbody></table>` : '<p class="muted">none</p>'}
<details class="toolf"${toolF.length ? '' : ' hidden'}><summary>Caused by the tool (${toolF.length}): its fallbacks and failed journeys, and what followed from them</summary><table class="find"><tbody>${toolRows}</tbody></table></details>
<details><summary>Timeline (${T.length} events)</summary><div class="tl"><table><tbody>${tl}</tbody></table></div></details>
<details><summary>Contact sheets (${sheetsList.length})</summary>${sheetsList.map((f) => `<a href="${esc(d)}/sheets/${esc(f)}" target="_blank">${esc(f)}</a>`).join(' · ')}</details>
<p class="muted">Files: <a href="${esc(d)}/log.jsonl">log.jsonl</a> · <a href="${esc(d)}/findings.json">findings.json</a> · <a href="${esc(d)}/meta.json">meta.json</a></p></section>`)
  }
  const counts = { high: 0, med: 0, low: 0 }
  const byCat = {}
  const toolAll = all.filter((f) => f.source === 'tool'), gameAll = all.filter((f) => f.source !== 'tool')
  for (const f of gameAll) { counts[f.severity]++; byCat[f.category] = (byCat[f.category] || 0) + 1 }
  const toolCounts = { high: 0, med: 0, low: 0 }, toolCat = {}
  for (const f of toolAll) { toolCounts[f.severity]++; toolCat[f.category] = (toolCat[f.category] || 0) + 1 }
  // the worst five: by severity, then what breaks play first, at most one from a run (a failed
  // run of the tool itself, `-try`, is left out)
  const W = { gameplay: 9, death: 8, check: 7, teleport: 7, popin: 6, joblost: 6, staging: 5, camera: 4, story: 4, continuity: 4, timeout: 3 }
  const worst = []
  for (const f of gameAll.filter((f) => !/-try\d/.test(f.dir)).sort((a, b) => SEV[b.severity] - SEV[a.severity] || (W[b.category] || 1) - (W[a.category] || 1) || (b.visual ? 1 : 0) - (a.visual ? 1 : 0) || (b.count || 1) - (a.count || 1))) {
    if (worst.length < 5 && !worst.some((w) => w.dir === f.dir)) worst.push(f)
  }
  const worstHtml = worst.map((f) => `<li><span class="sev ${f.severity}">${f.severity}</span> <a href="#${esc(f.dir)}">${esc(f.dir)}</a> ${`<a class="seek" href="#${esc(f.dir)}" data-v="v-${esc(f.dir)}" data-t="${Math.max(0, f.vt - 1).toFixed(1)}">${f.at}</a>`} <b>${esc(f.title)}</b> <span class="muted">${esc(f.category)}</span></li>`).join('')
  fs.writeFileSync(path.join(bdir, 'findings.json'), JSON.stringify({ batch: name, made: new Date().toISOString(), counts, byCategory: byCat, tool: { counts: toolCounts, byCategory: toolCat }, findings: all }, null, 1))
  const html = `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Playthrough ${esc(name)}</title>
<style>
:root{--bg:#fbfaf7;--fg:#1d1d1f;--muted:#6b6b70;--line:#e3e0d8;--card:#fff;--accent:#9a5b13;--hi:#c0392b;--med:#d98b10;--lo:#6c7a89}
@media (prefers-color-scheme: dark){:root{--bg:#15161a;--fg:#e9e7e2;--muted:#9a9aa2;--line:#2d2f36;--card:#1c1e23;--accent:#e8b86b}}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--fg);font:15px/1.5 -apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,Helvetica,Arial,sans-serif}
main{max-width:1280px;margin:0 auto;padding:20px 16px 80px}a{color:var(--accent)}.muted{color:var(--muted);font-size:.88em}
h1{font:600 1.8rem Georgia,serif;margin:.3em 0}h2{font:600 1.35rem Georgia,serif;margin:0}section{border-top:1px solid var(--line);margin-top:32px;padding-top:22px}
video{width:100%;max-height:72vh;aspect-ratio:16/9;background:#000;border-radius:6px}
.sev{display:inline-block;min-width:3.2em;text-align:center;border-radius:4px;color:#fff;font-size:.75em;font-weight:700;padding:0 5px;text-transform:uppercase}.sev.high{background:var(--hi)}.sev.med{background:var(--med)}.sev.low{background:var(--lo)}
table{border-collapse:collapse;width:100%;background:var(--card)}td,th{border-bottom:1px solid var(--line);padding:6px 8px;vertical-align:top;text-align:left}
.find img{width:220px;border-radius:4px;display:block}.find td:nth-child(2){white-space:nowrap}
.tl{max-height:420px;overflow:auto;font-size:.85em}.tl td:first-child{white-space:nowrap}.tl tr.k-line td:last-child{color:var(--accent)}.tl tr.k-FAILED,.tl tr.k-error,.tl tr.k-timeout,.tl tr.k-fallback,.tl tr.k-jump{background:rgba(192,57,43,.12)}
.tag{background:#2f7d4a;color:#fff;border-radius:3px;padding:0 4px;font-size:.72em}.summary{display:flex;gap:24px;flex-wrap:wrap}.summary>div{background:var(--card);border:1px solid var(--line);border-radius:8px;padding:10px 14px}
pre{white-space:pre-wrap;font-size:.8em;background:rgba(127,127,127,.12);padding:6px;border-radius:4px}code{font-size:.85em}
.warn{font-size:.88em;color:var(--muted)}
@media (max-width:700px){.find img{width:120px}}
</style></head><body><main>
<h1>Playthrough: ${esc(name)}</h1>
<p class="muted">Every story scene played through in the game at real speed by <code>harness/playthrough.mjs</code>: walked, driven and ridden over the road network, fights, choices and cut scenes as they play. Automatic findings come from the log; those the tool caused (its fallback jumps, its failed journeys and what followed from them) are counted apart and listed under each run's findings in the game; findings marked <span class="tag">seen</span> come from looking at the frames (<code>visual.json</code>). Click a time to jump the video there.</p>
<div class="summary"><div><b>${gameAll.length}</b> findings in the game<br><span class="sev high">${counts.high} high</span> <span class="sev med">${counts.med} med</span> <span class="sev low">${counts.low} low</span></div>
<div>By category: ${Object.entries(byCat).sort((a, b) => b[1] - a[1]).map(([k, v]) => `${esc(k)} ${v}`).join(' · ')}</div>
<div><b>${toolAll.length}</b> caused by the tool<br><span class="muted">${Object.entries(toolCat).sort((a, b) => b[1] - a[1]).map(([k, v]) => `${esc(k)} ${v}`).join(' · ') || 'none'}</span></div>
<div>Runs: ${dirs.map((d) => `<a href="#${esc(d)}">${esc(d)}</a>`).join(' · ')}</div></div>
<h3>The worst five</h3><ol>${worstHtml}</ol>
${sections.join('\n')}
<p class="muted">Made ${esc(new Date().toISOString().slice(0, 16).replace('T', ' '))} UTC.</p>
</main><script>
document.addEventListener('click', (e) => { const a = e.target.closest('a.seek'); if (!a) return; const v = document.getElementById(a.dataset.v); if (!v) return; e.preventDefault(); v.scrollIntoView({ behavior: 'smooth', block: 'center' }); v.currentTime = Number(a.dataset.t); v.play().catch(() => {}) })
</script></body></html>`
  fs.writeFileSync(path.join(bdir, 'report.html'), html)
  writeTasksDraft(bdir, gameAll)
  return { counts, byCat, n: gameAll.length, tool: toolAll.length, dirs }
}

function repro(f, meta) {
  const sc = f.storyScene || (meta.scenes && meta.scenes[0]) || ''
  const lines = [`# ${f.title}`, `# ${f.dir} at ${f.at} (video), stage ${f.stage}, ${f.n} stages done`, `node playthrough.mjs --scene ${sc} --client ${meta.client || 'webgpu'} --batch repro`, '# or as a scenario (jumps through the stages before it):', 'story reset', `story start ${sc}`, `until story_scene == ${sc} 10`]
  for (let i = 0; i < (f.n || 0); i++) lines.push('story skip', 'wait 1.0')
  if (f.pos) lines.push(`# he was at ${f.pos.join(' ')}`)
  lines.push('wait 2', 'shot repro')
  return lines.join('\n')
}

function writeTasksDraft(bdir, all) {
  const out = [`# Draft tasks from playthrough batch ${path.basename(bdir)} (high and med; edit before copying to its section in harness/tasks/playthrough/)`, '']
  for (const f of all.filter((f) => f.severity !== 'low')) {
    out.push(`- [ ] **${f.title}** (${f.severity}, ${f.category}). ${f.dir} at ${f.at}${f.repeats && f.repeats.length ? ` (+${f.repeats.length} more: ${f.repeats.slice(0, 5).map((r) => r.at).join(', ')})` : ''}, stage \`${f.stage}\`${f.place ? ', ' + f.place : ''}. Frame \`${f.dir}/${f.frame}\`. ${f.detail || ''} Code: ${f.code}. Fixed when: a re-run of \`node playthrough.mjs --scene ${f.storyScene || f.dir}\` shows no such finding.`)
  }
  fs.writeFileSync(path.join(bdir, 'tasks-draft.md'), out.join('\n') + '\n')
}

// ------------------------------------------------------------------ main
async function launch() {
  const { chromium } = await import('playwright')
  return chromium.launch({ headless: true, args: ['--use-angle=metal', '--enable-gpu', '--ignore-gpu-blocklist', '--enable-unsafe-swiftshader', '--autoplay-policy=no-user-gesture-required', '--enable-unsafe-webgpu', '--enable-features=WebGPU'] })
}

async function finish(browser, base, bdir, d, label, shot, extra) {
  const dir = path.join(bdir, d)
  const enc = encode(dir, shot)
  const meta = { label, client, size: `${W}x${H}`, made: new Date().toISOString(), seconds: Math.round(enc.total * 10) / 10, realSeconds: shot.realSeconds, loadSeconds: shot.loadSeconds, frames: enc.frames, audio: enc.audioNote, warnings: shot.warnings, chapters: shot.chapters, finished: shot.chapters.length > 0 && shot.chapters.every((c) => c.finished), travel: !noTravel, every: EVERY, toolFallbacks: shot.toolFallbacks, toolFallbackKinds: shot.toolFallbackKinds, daysRetries: shot.daysRetries, searchesStood: shot.searchesStood, ...extra }
  meta.mb = Math.round((fs.statSync(path.join(dir, 'video.mp4')).size / 1048576) * 10) / 10
  meta.mbSmall = fs.existsSync(path.join(dir, 'video-small.mp4')) ? Math.round((fs.statSync(path.join(dir, 'video-small.mp4')).size / 1048576) * 10) / 10 : 0
  fs.writeFileSync(path.join(dir, 'meta.json'), JSON.stringify(meta, null, 1))
  if (!keepFrames) fs.rmSync(path.join(dir, '.work'), { recursive: true, force: true })
  extractFrames(dir)
  await sheets(browser, base, dir, `${path.basename(bdir)}/${d}`)
  const f = analyse(dir, d)
  fs.writeFileSync(path.join(dir, 'findings.json'), JSON.stringify(f, null, 1))
  writeReport(bdir)
  console.log(`   ${d}: ${meta.seconds} s of video, ${meta.mb} MB (${meta.mbSmall} MB small), ${enc.frames} frames, ${enc.audioNote}; ${f.filter((x) => x.source !== 'tool').length} findings in the game (${f.filter((x) => x.source !== 'tool' && x.severity === 'high').length} high), ${f.filter((x) => x.source === 'tool').length} the tool's; ${meta.toolFallbacks ?? '?'} tool fallbacks; ${meta.realSeconds} s to film`)
}

if (analyseBatch || reportBatch || sheetsBatch) {
  const bdir = path.join(OUT, analyseBatch || reportBatch || sheetsBatch)
  if (!fs.existsSync(bdir)) { console.error('no batch ' + bdir); process.exit(2) }
  const dirs = fs.readdirSync(bdir, { withFileTypes: true }).filter((d) => d.isDirectory() && fs.existsSync(path.join(bdir, d.name, 'meta.json'))).map((d) => d.name)
  if (sheetsBatch) {
    const { server, port } = await serve()
    const browser = await launch()
    for (const d of dirs) { extractFrames(path.join(bdir, d)); await sheets(browser, `http://127.0.0.1:${port}`, path.join(bdir, d), `${path.basename(bdir)}/${d}`) }
    await browser.close(); server.close()
  }
  if (analyseBatch) for (const d of dirs) { const f = analyse(path.join(bdir, d), d); fs.writeFileSync(path.join(bdir, d, 'findings.json'), JSON.stringify(f, null, 1)); console.log(`${d}: ${f.filter((x) => x.source !== 'tool').length} findings in the game, ${f.filter((x) => x.source === 'tool').length} the tool's`) }
  const r = writeReport(bdir)
  console.log(`report: ${path.join(bdir, 'report.html')} (${r.n} findings in the game: ${r.counts.high} high, ${r.counts.med} med, ${r.counts.low} low; ${r.tool} the tool's)`)
} else {
  const ids = sceneIds()
  const wantList = sceneArg ? sceneArg.split(',').map((s) => s.trim()).filter(Boolean) : []
  let todo
  if (continuous) {
    const from = wantList.length ? ids.findIndex((id) => id.startsWith(wantList[0])) : 0
    const to = untilArg ? ids.findIndex((id) => id.startsWith(untilArg)) : ids.length - 1
    if (from < 0 || to < 0) { console.error('no such scene'); process.exit(2) }
    // (the days' errands, `days-*`, are played inside the days parts, not as scenes of their own)
    todo = ids.slice(from, to + 1).filter((id) => !id.startsWith('days-')).map(sceneInfo)
    // the days before the fair, between the scenes they come between
    for (const p of DAYS_PARTS) {
      const i = todo.findIndex((s) => s.id === p.after)
      if (i >= 0 && todo.some((s) => s.id === p.until)) todo.splice(i + 1, 0, { id: p.id, title: p.title, stages: [], days: Number(p.id.slice(-1)), until: p.until })
    }
  } else todo = (wantList.length ? ids.filter((id) => wantList.some((w) => id.startsWith(w))) : ids).map(sceneInfo)
  if (!todo.length) { console.error('no such scene: ' + sceneArg); process.exit(2) }
  const wasm = path.join('pkg-webgpu', 'chore_client_bg.wasm')
  if (!fs.existsSync(path.join(WEB, wasm))) { console.error(`no build found: run \`node hw.mjs build\` first`); process.exit(2) }
  if (spawnSync('ffmpeg', ['-version']).status !== 0) { console.error('ffmpeg is needed'); process.exit(2) }
  const bdir = path.join(OUT, batch)
  fs.mkdirSync(bdir, { recursive: true })
  const { server, port } = await serve()
  const base = `http://127.0.0.1:${port}`
  const browser = await launch()
  const T0 = Date.now()
  let failed = 0
  const jobs = continuous ? [{ d: 'continuous', scenes: todo }] : todo.map((s) => ({ d: s.id, scenes: [s] }))
  for (const j of jobs) {
    try {
      const shot = await play(browser, base, j.scenes, path.join(bdir, j.d), j.d)
      await finish(browser, base, bdir, j.d, j.d, shot, { continuous, scenes: j.scenes.map((s) => s.id), title: j.scenes.length === 1 ? j.scenes[0].title : `${j.scenes[0].id} onwards` })
    } catch (e) {
      failed++
      console.log(`   FAILED ${j.d}: ${String(e.stack || e).slice(0, 900)}`)
    }
  }
  await browser.close()
  server.close()
  const r = writeReport(bdir)
  console.log(`batch ${batch}: ${jobs.length} runs in ${Math.round((Date.now() - T0) / 60000)} min; ${r.n} findings in the game (${r.counts.high} high, ${r.counts.med} med, ${r.counts.low} low); ${r.tool} the tool's`)
  console.log(`report: ${path.join(bdir, 'report.html')}`)
  process.exit(failed ? 1 : 0)
}
