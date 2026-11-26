#!/usr/bin/env node
// Lip sync, measured (harness/tasks/mouth.md, harness/docs/story.md): plays story scenes with their
// recorded takes and logs, every frame, how far open the mouths are (snapshot `mouth`, Ladjo's
// jaw in degrees, and `mouth_other`, the widest of anybody else's), where the page told the game
// it was in the take (`hw.voicePos`, wrapped here) and where the take is (its `currentTime`); films
// the frames; then compares each line's mouth with the take's loudness and writes a report.
//
//   node mouth.mjs                         film the default scenes (01-out 02-the-green 04-the-old-man 05-crossing-over)
//   node mouth.mjs 01-out --cam game       only that scene, through the game's own cameras
//   node mouth.mjs --analyse               measure every filmed run, make clips and plots,
//                                          write out/mouth/metrics.json and summary.json
//   node mouth.mjs --report                out/mouth/report.html from metrics.json (with
//                                          out/mouth/findings.html put in, if there is one)
//
// Options: --client webgpu (webgpu), --cam close|game (close: an orbit camera 0.75 m in front
// of Ladjo's face for the whole run; game: the cut scene's and the conversation's own cameras).
// Output: out/mouth/<client>-<cam>/<scene>/log.json and frames/ (only round the lines), then
// clips/<take>.mp4 (30 fps, the take on the sound track), strip-<take>.jpg and report.html.
// On the build machine: CAG_SLOT=mouth harness/remote.sh sh 'cd harness && node mouth.mjs && node mouth.mjs --cam game && node mouth.mjs --analyse'
//
// It does not change the game: the scene's generated scenario (scenarios/story-<scene>.hw) is
// replayed through window.hwTest with the cut scenes played out from a moment before their first
// recorded line (not sought shot by shot or skipped), conversations left to run at their own pace
// (no `story next`), and the run stopped after the last stage that has lines worth measuring.
import http from 'node:http'
import fs from 'node:fs'
import path from 'node:path'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const ROOT = path.resolve(HERE, '..')
const WEB = path.join(ROOT, 'executor-wasm')
// --dir <name>: runs, metrics and report under out/mouth/<name>/ (to keep a before and an after)
const OUT = path.join(HERE, 'out', 'mouth', ...(() => { const i = process.argv.indexOf('--dir'); return i < 0 ? [] : [process.argv.splice(i, 2)[1]] })())
const W = 1280, H = 720, FPS = 30
// the jaw's turn at a full speech opening (face.rs: open * 0.24 rad)
const FULL = 0.24 * 180 / Math.PI

// the scenes and the last stage of each worth playing (later stages are jobs, fights, chases)
const SCENES = { '01-out': 6, '02-the-green': 3, '03-graft': 5, '04-the-old-man': 4, '05-crossing-over': 3, '06-market-day': 2 }
const DEFAULT = ['01-out', '02-the-green', '04-the-old-man', '05-crossing-over']

const argv = process.argv.slice(2)
const flag = (name, dflt) => { const i = argv.indexOf('--' + name); if (i < 0) return dflt; const v = argv[i + 1]; argv.splice(i, 2); return v }
const has = (name) => { const i = argv.indexOf('--' + name); if (i < 0) return false; argv.splice(i, 1); return true }
const client = flag('client', process.env.HW_CLIENT || 'webgpu')
const cam = flag('cam', 'close')
const analyseOnly = has('analyse')
const wanted = argv.filter((a) => !a.startsWith('--'))

// ------------------------------------------------------------------ the story's text
// every line: take id -> { scene, key, speaker, text }; every cut: id -> [[t, key]...]; stage -> cut
function readStory() {
  const lines = {}, cuts = {}, stageCut = {}, shots = {}
  for (const f of fs.readdirSync(path.join(ROOT, 'story', 'scenes'))) {
    const scene = f.replace(/\.txt$/, '')
    let cut = null
    for (const l of fs.readFileSync(path.join(ROOT, 'story', 'scenes', f), 'utf8').split('\n')) {
      let m
      if ((m = /^\s*say\s+(\S+)\s+(\S+)\s+"([^"]*)"/.exec(l))) lines[`${scene}.${m[1]}`] = { scene, key: m[1], speaker: m[2], text: m[3] }
      if ((m = /^stage\s+(\S+)\s+cut\s+(\S+)/.exec(l))) stageCut[`${scene}/${m[1]}`] = m[2]
      if ((m = /^cut\s+(\S+)/.exec(l))) { cut = `${scene}/${m[1]}`; cuts[cut] = []; shots[cut] = [] } else if (/^\S/.test(l)) cut = null
      if (cut && (m = /^\s+([\d.]+)\s+line\s+(\S+)/.exec(l))) cuts[cut].push([Number(m[1]), m[2]])
      if (cut && (m = /^\s+([\d.]+)\s+shot\s+[\d.]+\s+(\S+)\s+on\s+(\S+)(.*)$/.exec(l))) shots[cut].push({ t: Number(m[1]), framing: m[2], on: m[3], lens: Number((/lens\s+([\d.]+)/.exec(m[4]) || [])[1]) || null })
    }
  }
  return { lines, cuts, stageCut, shots }
}

function takeFile(take) {
  for (const ext of ['wav', 'ogg', 'opus', 'mp3', 'm4a', 'flac']) {
    const f = path.join(ROOT, 'voice', 'takes', `${take}.${ext}`)
    if (fs.existsSync(f)) return f
  }
  return null
}

// ------------------------------------------------------------------ the scenario, changed for measuring
function steps(scene, story) {
  const raw = fs.readFileSync(path.join(HERE, 'scenarios', `story-${scene}.hw`), 'utf8').split('\n').map((l) => l.trim()).filter(Boolean)
  const stop = SCENES[scene] ?? 99
  const out = []
  let cutLines = null, played = false
  for (let i = 0; i < raw.length; i++) {
    const l = raw[i]
    const st = /^# stage (\S+) \((\S+) (\d+)\)/.exec(l)
    if (st) {
      if (Number(st[3]) > stop) break
      const cut = story.stageCut[`${scene}/${st[1]}`]
      const ts = cut ? (story.cuts[`${scene}/${cut}`] || []).filter(([, k]) => takeFile(`${scene}.${k}`)) : []
      cutLines = ts.length ? ts : null
      played = false
      out.push({ op: 'mark', args: [st[1]], raw: l })
      continue
    }
    if (l.startsWith('#')) continue
    const [op, ...args] = l.split(/\s+/)
    if (['shot', 'burst', 'expect', 'state'].includes(op)) continue
    if (op === 'story' && args[0] === 'next') continue
    if (op === 'story' && args[0] === 'seek') {
      if (/^wait\b/.test(raw[i + 1] || '')) i++
      // a cut with recorded lines: played out from a moment before the first of them
      if (cutLines && !played) {
        played = true
        out.push({ op: 'cmd', args: [], raw: `story seek ${Math.max(0, cutLines[0][0] - 1.5).toFixed(2)}` }, { op: 'wait', args: ['0.3'] }, { op: 'cmd', args: [], raw: 'story play' })
      }
      continue
    }
    if (cutLines && ((op === 'story' && args[0] === 'play') || (op === 'tap' && args[0] === 'space'))) continue
    if (op === 'until') {
      const t = Number(args[3] ?? 15)
      out.push({ op, args: [args[0], args[1], args[2], String(cutLines && args[0] === 'story_mode' && args[1] === '!=' ? 180 : Math.max(30, t * 4))], raw: l })
      continue
    }
    if (op === 'tap' && /^[1-4]$/.test(args[0])) out.push({ op: 'wait', args: ['1.5'] })
    if ((op === 'story' && args[0] === 'goto') || (op === 'job' && args[0] === 'goto')) out.push({ op: 'quiet', args: [] })
    out.push(PASS.has(op) ? { op: 'cmd', args, raw: l } : { op, args, raw: l })
  }
  // the last line let finish
  out.push({ op: 'quiet', args: [] }, { op: 'wait', args: ['1.0'] })
  return out
}

const PASS = new Set(['tp', 'face', 'look', 'speed', 'orbit', 'photo', 'lineup', 'spawn', 'ped', 'heat', 'knock', 'hp', 'cash', 'weapon', 'job', 'rep', 'own', 'progress', 'cartp', 'carhp', 'mount', 'traffic', 'bolt', 'goto', 'course', 'watch', 'time', 'gfx', 'show', 'burn', 'aerial', 'place', 'story', 'street', 'placecam', 'act', 'rush', 'ignite', 'box', 'gang', 'prej', 'stealth', 'seed'])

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

// ------------------------------------------------------------------ static server (as hw.mjs serves the page)
const MIME = { '.html': 'text/html', '.js': 'text/javascript', '.mjs': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.png': 'image/png', '.json': 'application/json', '.registry': 'application/json', '.hwm': 'application/octet-stream', '.wav': 'audio/wav', '.ogg': 'audio/ogg', '.opus': 'audio/ogg', '.mp3': 'audio/mpeg', '.m4a': 'audio/mp4', '.flac': 'audio/flac' }
function serve() {
  const server = http.createServer((req, res) => {
    const p = decodeURIComponent(new URL(req.url, 'http://x').pathname)
    const file = path.join(WEB, p === '/' ? 'index.html' : p)
    if (!file.startsWith(WEB)) { res.writeHead(403); return res.end() }
    if (p === '/music/index.json') { res.writeHead(200, { 'content-type': 'application/json' }); return res.end('[]') }
    fs.readFile(file, (err, data) => {
      if (err) { res.writeHead(404); return res.end('not found') }
      const head = { 'content-type': MIME[path.extname(file)] || 'application/octet-stream', 'cache-control': 'no-store', 'accept-ranges': 'bytes' }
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

// ------------------------------------------------------------------ filming one scene
// (wraps window.Audio and hw.voicePos in the page: read only, for the log)
const SPY = () => {
  window.__mouth = { audio: [], ev: [], lvl: -2 }
  const A = window.Audio
  window.Audio = function (src) {
    const a = new A(src)
    const k = window.__mouth.audio.length
    window.__mouth.audio.push(a)
    const now = () => performance.timeOrigin + performance.now()
    window.__mouth.ev.push(['new', now(), k, String(src)])
    for (const e of ['playing', 'ended', 'pause']) a.addEventListener(e, () => window.__mouth.ev.push([e, now(), k, a.currentTime]))
    return a
  }
  const C = window.AudioContext
  window.AudioContext = function (...x) { const c = new C(...x); window.__mouth.ctx = c; return c }
}

async function film(browser, base, scene, story, dir) {
  const page = await browser.newPage({ viewport: { width: W, height: H } })
  const warnings = []
  page.on('console', (m) => { const t = m.text(); if ((m.type() === 'error' || /panicked|RuntimeError/.test(t)) && !/AudioContext|resources\.registry/.test(t)) warnings.push('console: ' + t.slice(0, 300)) })
  page.on('pageerror', (e) => warnings.push('page error: ' + String(e).slice(0, 300)))
  await page.addInitScript(SPY)
  await page.goto(`${base}/?auto=test&client=${client}`)
  await page.waitForFunction(() => window.__hwReady && window.__hwSnap, null, { timeout: 180000 })
  const snap = () => page.evaluate(() => window.hwTest.snapshot())
  const call = (fn, ...a) => page.evaluate(([fn, a]) => window.hwTest[fn](...a), [fn, a])
  const wait = async (secs) => { if (!(await call('after', secs, 60))) throw new Error(`the game clock stopped (waiting ${secs} s)`) }
  await wait(0.6)
  await page.evaluate(() => { document.getElementById('hud').style.visibility = 'hidden' })
  if (cam === 'close') await call('cmd', 'orbit 0 0.7 1.6 1.58')

  // every frame: wall time, game clock, the mouths, the story, the camera, the level the game was given, the take
  await page.evaluate(() => {
    const M = window.__mouth
    const lv = window.hw.voicePos
    window.hw.voicePos = (take) => { const v = lv(take); M.lvl = v; return v }
    M.log = []
    const f = () => {
      const s = window.__hwSnap || {}
      const k = M.audio.length - 1, a = M.audio[k]
      M.log.push([performance.timeOrigin + performance.now(), window.hwTest.clock(), s.mouth, s.mouth_other, s.story_mode || '', s.story_line || '', s.story_scene || '', Math.round(s.fps || 0),
        s.cam ? s.cam.map((v) => Math.round(v * 100) / 100) : null, [Math.round(s.x * 100) / 100, Math.round(s.y * 100) / 100, Math.round(s.z * 100) / 100], Math.round(M.lvl * 1000) / 1000,
        k, a ? Math.round(a.currentTime * 1000) / 1000 : -1, a ? (a.paused || a.ended ? 0 : 1) : 0, Math.round((s.story_mouth_px || 0) * 10) / 10, s.lips ?? null, s.lips_other ?? null])
      requestAnimationFrame(f)
    }
    requestAnimationFrame(f)
  })

  const fdir = path.join(dir, 'frames')
  fs.rmSync(fdir, { recursive: true, force: true })
  fs.mkdirSync(fdir, { recursive: true })
  const frames = [], writes = []
  const cdp = await page.context().newCDPSession(page)
  cdp.on('Page.screencastFrame', ({ data, metadata, sessionId }) => {
    cdp.send('Page.screencastFrameAck', { sessionId }).catch(() => {})
    const now = Date.now()
    const ts = metadata && metadata.timestamp && Math.abs(metadata.timestamp * 1000 - now) < 5000 ? metadata.timestamp * 1000 : now
    const file = `f${String(frames.length).padStart(6, '0')}.jpg`
    frames.push({ wall: ts, file })
    writes.push(fs.promises.writeFile(path.join(fdir, file), Buffer.from(data, 'base64')))
  })
  await cdp.send('Page.startScreencast', { format: 'jpeg', quality: 85, maxWidth: W, maxHeight: H, everyNthFrame: 1 })

  const t0 = Date.now()
  for (const st of steps(scene, story)) {
    if (Date.now() - t0 > 20 * 60 * 1000) { warnings.push('stopped: past 20 minutes of real time'); break }
    const a = st.args
    try {
      switch (st.op) {
        case 'mark': console.log(`   stage ${a[0]}`); break
        case 'cmd': await call('cmd', st.raw); await wait(0.08); break
        case 'wait': await wait(Number(a[0])); break
        case 'tap': await call('tap', a[0]); await wait(0.12); break
        case 'hold': { const keys = a[0].split('+'); for (const k of keys) await call('down', k); await wait(Number(a[1] ?? 1)); for (const k of keys) await call('up', k); break }
        case 'key': await call(a[1] === 'up' ? 'up' : 'down', a[0]); break
        case 'release': await call('releaseAll'); break
        case 'quiet': {
          const limit = (await call('clock')) + 60
          let calm = 0
          while ((await call('clock')) < limit) { const s = await snap(); calm = s.story_line ? 0 : calm + 1; if (calm >= 3) break; await wait(0.25) }
          break
        }
        case 'until': {
          const limit = (await call('clock')) + Number(a[3] ?? 15)
          let ok = false, s
          const n0 = (await snap()).story_n
          for (;;) {
            s = await snap(); ok = compare(s[a[0]], a[1], a[2])
            if (!ok && (a[0] === 'story_control' || a[0] === 'story_mode') && s.story_n > n0) ok = true
            if (ok || (await call('clock')) >= limit) break
            await wait(1 / 60)
          }
          if (!ok) warnings.push(`timed out: ${st.raw} (it was ${JSON.stringify(s && s[a[0]])})`)
          break
        }
        default: warnings.push(`step not understood: ${st.raw}`)
      }
    } catch (e) { warnings.push(`step failed "${st.raw}": ${String(e).slice(0, 200)}`); break }
  }
  await cdp.send('Page.stopScreencast').catch(() => {})
  const M = await page.evaluate(() => ({ log: window.__mouth.log, ev: window.__mouth.ev, latency: window.__mouth.ctx ? [window.__mouth.ctx.baseLatency || 0, window.__mouth.ctx.outputLatency || 0, window.__mouth.ctx.state, window.__mouth.ctx.sampleRate] : null }))
  await page.close()
  await Promise.all(writes)
  // keep the frames round the lines only
  const keep = windows(M.log)
  let kept = 0
  for (const f of frames) {
    if (keep.some(([a, b]) => f.wall >= a && f.wall <= b)) kept++
    else fs.rmSync(path.join(fdir, f.file), { force: true })
  }
  const framesKept = frames.filter((f) => keep.some(([a, b]) => f.wall >= a && f.wall <= b))
  fs.writeFileSync(path.join(dir, 'log.json'), JSON.stringify({ scene, client, cam, latency: M.latency, warnings, ev: M.ev, frames: framesKept, log: M.log }))
  console.log(`   ${M.log.length} frames logged, ${kept} pictures kept; ${warnings.length} warnings${warnings.length ? ': ' + warnings.slice(0, 3).join(' | ') : ''}`)
}

// each line shown, as wall-clock windows with a margin
function windows(log) {
  const w = []
  let cur = null
  for (const e of log) {
    const key = e[5]
    if (key && cur && cur.key === key) { cur.b = e[0]; continue }
    if (key) { cur = { key, a: e[0], b: e[0] }; w.push(cur) } else cur = null
  }
  return w.map((x) => [x.a - 700, x.b + 1500])
}

// ------------------------------------------------------------------ measuring
function decode(file) {
  const r = spawnSync('ffmpeg', ['-v', 'error', '-i', file, '-ac', '1', '-ar', '48000', '-f', 'f32le', '-'], { maxBuffer: 1 << 28 })
  const b = r.stdout
  return new Float32Array(b.buffer, b.byteOffset, Math.floor(b.length / 4))
}
const SR = 48000
const rmsDb = (pcm, end, n) => { let s = 0, c = 0; for (let i = Math.max(0, end - n); i < Math.min(pcm.length, end); i++) { s += pcm[i] * pcm[i]; c++ } return 20 * Math.log10(Math.sqrt(c ? s / c : 0) + 1e-6) }
// the take's loudness every 10 ms (RMS over 20 ms, dBFS)
function envelope(pcm) { const out = []; for (let t = 0; t * SR / 100 < pcm.length + SR / 50; t++) out.push(rmsDb(pcm, Math.round((t + 1) * SR / 100), SR / 50)); return out }
// the closures of the lips a line asks for: each run of m, b and p in a word ("jump", "climb" and
// "mm" are one), from the text as spoken
const closuresIn = (text) => (text.replace(/\{([^}|]*)(\|[^}]*)?\}/g, '$1').toLowerCase().match(/[mbp]+/g) || []).length
// Rhubarb's A shapes (lips together) for each take, from story/mouth/visemes.txt: [start, end] seconds
function visemeA() {
  const f = path.join(ROOT, 'story', 'mouth', 'visemes.txt'), out = {}
  if (!fs.existsSync(f)) return out
  for (const l of fs.readFileSync(f, 'utf8').split('\n')) {
    const [id, , t] = l.split(' ')
    if (!t || l.startsWith('#')) continue
    const pairs = [...t.matchAll(/(\d+)([A-HX])/g)].map((m) => [Number(m[1]) / 100, m[2]])
    out[id] = pairs.map((p, i) => [p[0], pairs[i + 1] ? pairs[i + 1][0] : p[0] + 0.1, p[1]]).filter((p) => p[2] === 'A').map((p) => [p[0], p[1]])
  }
  return out
}
const VA = visemeA()
// lips counted closed under this gap between their middles (mm), open again over OPEN
const SHUT = 0.25, OPEN = 1.0
const syllables = (text) => (text.replace(/[{}]/g, '').replace(/\|[^}]*/g, '').toLowerCase().match(/[aeiouy]+/g) || []).length

function measure(run, story) {
  const { log, ev } = run
  const lines = []
  // the lines as the game showed them
  let cur = null
  for (let i = 0; i < log.length; i++) {
    const e = log[i]
    if (e[5] && cur && cur.key === e[5]) { cur.i1 = i; continue }
    cur = e[5] ? { key: e[5], i0: i, i1: i } : null
    if (cur) lines.push(cur)
  }
  const res = []
  for (const L of lines) {
    const take = `${run.scene}.${L.key}`
    const info = story.lines[take]
    const file = takeFile(take)
    if (!info || !file || info.speaker === 'narrator') continue
    const mine = info.speaker === 'ladjo'
    const col = mine ? 2 : 3
    // the take that played: the Audio made last before the line's first frame + 0.5 s
    const lineWall = log[L.i0][0]
    const made = ev.filter((x) => x[0] === 'new' && x[3].includes(encodeURIComponent(take + '.')) || (x[0] === 'new' && x[3].includes(take + '.'))).filter((x) => x[1] >= lineWall - 500 && x[1] <= lineWall + 1500)
    const k = made.length ? made[made.length - 1][2] : -1
    const playing = ev.find((x) => x[0] === 'playing' && x[2] === k)
    const ended = ev.find((x) => x[0] === 'ended' && x[2] === k)
    const pcm = decode(file)
    const dur = pcm.length / SR
    const env = envelope(pcm)
    const peak = Math.max(...env)
    // frames from the line's start to 1.5 s after it ends
    const fr = []
    for (let i = L.i0; i < log.length && log[i][0] <= log[L.i1][0] + 1500; i++) fr.push(log[i])
    // where in the take each frame was: from its currentTime while it played (the most exact), else from the playing event
    const t0 = playing ? playing[1] - playing[3] * 1000 : null
    const pts = fr.map((e) => {
      const tl = (e[0] - lineWall) / 1000
      let a = null
      if (e[11] === k && e[13] === 1) a = e[12]
      else if (t0 != null) a = (e[0] - t0) / 1000
      const inTake = a != null && a >= 0 && a <= dur
      const db = inTake ? env[Math.min(env.length - 1, Math.max(0, Math.round(a * 100)))] : -100
      return { tl, wall: e[0], a, db, jaw: e[col] ?? 0, lips: e[mine ? 15 : 16] ?? null, lvl: e[10], g: e[1], fps: e[7], cam: e[8], pos: e[9], px: e[14] }
    })
    const speech = (p) => p.db > Math.max(-45, peak - 28)
    const sp = pts.filter((p) => p.a != null && p.a >= 0 && p.a <= dur && speech(p))
    const silentIn = pts.filter((p) => p.a != null && p.a >= 0 && p.a <= dur && !speech(p))
    // after the take, while the line is still up (the next line, maybe his again, is another's business)
    const held = (log[L.i1][0] - lineWall) / 1000
    const after = pts.filter((p) => p.a != null && p.a > dur + 0.05 && p.tl <= held + 0.02)
    const before = pts.filter((p) => p.a == null || p.a < 0)
    const lastMove = after.filter((p) => p.jaw > 2).map((p) => p.a - dur)
    // the lag: the shift of the loudness (linear 0..1 over the take's own range) that best matches the jaw
    const lin = (db) => Math.max(0, Math.min(1, (db - (peak - 30)) / 30))
    let best = { lag: 0, r: -2 }
    const inT = pts.filter((p) => p.a != null && p.a > -0.3 && p.a < dur + 0.3)
    for (let lag = -0.15; lag <= 0.4001; lag += 0.01) {
      const xs = [], ys = []
      for (const p of inT) { const a = p.a - lag; const d = a >= 0 && a <= dur ? env[Math.min(env.length - 1, Math.round(a * 100))] : -100; xs.push(lin(d)); ys.push(p.jaw) }
      const r = corr(xs, ys)
      if (r > best.r) best = { lag: Math.round(lag * 1000), r: Math.round(r * 100) / 100 }
    }
    // openings: rises of the jaw by 3 degrees or more from a low
    let opens = 0, lo = 99, up = false
    for (const p of pts.filter((q) => q.a != null && q.a >= -0.1 && q.a <= dur + 0.3)) { if (!up && p.jaw > lo + 3) { opens++; up = true; lo = p.jaw } else if (up && p.jaw < lo - 3) { up = false; lo = p.jaw } lo = up ? Math.max(lo, p.jaw) : Math.min(lo, p.jaw) }
    // the lips: closures (shut after being open) between the take's first and last speech, and
    // how many of Rhubarb's A shapes (m, b, p) they meet (shut within 60 ms of one)
    const voiced = pts.filter((p) => p.a != null && p.a >= 0 && p.a <= dur && speech(p))
    const s0 = voiced.length ? voiced[0].a : 0, s1 = voiced.length ? voiced[voiced.length - 1].a : -1
    const lp = pts.filter((p) => p.a != null && p.a >= s0 && p.a <= s1 && p.lips != null && p.lips >= 0)
    let closures = 0, opened = false
    for (const p of lp) { if (p.lips > OPEN) opened = true; else if (opened && p.lips <= SHUT) { closures++; opened = false } }
    const aSegs = (VA[take] || []).filter(([a, b]) => b >= s0 - 0.05 && a <= s1 + 0.05)
    const aHit = aSegs.filter(([a, b]) => lp.some((p) => p.a + 0.06 >= a && p.a - 0.06 <= b && p.lips <= SHUT)).length
    const fps = pts.map((p) => p.fps).filter(Boolean)
    // how big the mouth is on screen: the distance from the camera to his mouth, the frame's height there
    let screen = null
    // the game's own measure (snapshot `story_mouth_px`: the speaker's full opening through the
    // story's camera, any speaker), the median over the take
    const pxs = pts.filter((p) => p.a != null && p.a >= 0 && p.a <= dur && p.px > 0).map((p) => p.px).sort((a, b) => a - b)
    const gamePx = pxs.length ? pxs[Math.floor(pxs.length / 2)] : null
    if (run.cam === 'game' && gamePx != null) screen = { px: Math.round(gamePx), shot: 'story camera', dist: null, game: true }
    else if (mine && run.cam === 'game') {
      const mid = pts[Math.floor(pts.length / 3)]
      if (mid && mid.cam && mid.pos) {
        const d = Math.hypot(mid.cam[0] - mid.pos[0], mid.cam[1] - (mid.pos[1] + 1.56), mid.cam[2] - mid.pos[2])
        screen = { dist: Math.round(d * 100) / 100 }
      }
    }
    res.push({
      take, key: L.key, scene: run.scene, client: run.client, cam: run.cam, speaker: info.speaker, text: info.text, dur: Math.round(dur * 100) / 100,
      lineSecs: Math.round((log[L.i1][0] - lineWall) / 10) / 100,
      start: playing ? Math.round(playing[1] - playing[3] * 1000 - lineWall) : null,
      played: !!playing, ended: ended ? Math.round(ended[1] - lineWall) : null,
      lag: best.lag, r: best.r,
      speechFrames: sp.length,
      shutInSpeech: sp.length ? round2(sp.filter((p) => p.jaw < 2).length / sp.length) : null,
      wideInSpeech: sp.length ? round2(sp.filter((p) => p.jaw > 0.85 * FULL).length / sp.length) : null,
      openInPauses: silentIn.length ? round2(silentIn.filter((p) => p.jaw > 3).length / silentIn.length) : null,
      openBefore: round2(before.filter((p) => p.jaw > 3).length / Math.max(1, before.length)),
      movesAfterEnd: lastMove.length ? Math.round(Math.max(...lastMove) * 100) / 100 : 0,
      maxAfterEnd: after.length ? Math.round(Math.max(...after.map((p) => p.jaw)) * 10) / 10 : 0,
      opens, syllables: syllables(info.text), mbp: closuresIn(info.text), rhubarbA: aSegs.length, closures, aHit, lipsLogged: lp.length, maxJaw: Math.round(Math.max(...pts.map((p) => p.jaw)) * 10) / 10,
      fps: fps.length ? Math.round(fps.reduce((a, b) => a + b, 0) / fps.length) : null,
      screen,
      pts: pts.map((p) => [Math.round(p.tl * 1000) / 1000, p.a == null ? null : Math.round(p.a * 1000) / 1000, Math.round(p.db * 10) / 10, Math.round(p.jaw * 100) / 100, p.lvl, p.lips == null ? null : Math.round(p.lips * 100) / 100]),
      env: env.map((d) => Math.round(d * 10) / 10), t0, lineWall,
    })
  }
  return res
}
const round2 = (x) => Math.round(x * 100) / 100
function corr(x, y) {
  const n = x.length
  if (n < 3) return 0
  const mx = x.reduce((a, b) => a + b, 0) / n, my = y.reduce((a, b) => a + b, 0) / n
  let sxy = 0, sxx = 0, syy = 0
  for (let i = 0; i < n; i++) { sxy += (x[i] - mx) * (y[i] - my); sxx += (x[i] - mx) ** 2; syy += (y[i] - my) ** 2 }
  return sxx && syy ? sxy / Math.sqrt(sxx * syy) : 0
}

// ------------------------------------------------------------------ clips and strips
function clip(run, dir, m) {
  const frames = run.frames.filter((f) => fs.existsSync(path.join(dir, 'frames', f.file)))
  if (!frames.length) return null
  const a = m.lineWall - 500, b = m.lineWall + m.lineSecs * 1000 + 1200
  const sel = frames.filter((f) => f.wall >= a && f.wall <= b)
  if (sel.length < 5) return null
  const cdir = path.join(dir, 'clips')
  fs.mkdirSync(cdir, { recursive: true })
  const list = []
  let k = 0
  for (let n = 0; n < Math.round((b - a) / 1000 * FPS); n++) {
    const w = a + (n * 1000) / FPS
    while (k + 1 < sel.length && sel[k + 1].wall <= w) k++
    list.push(`file '${path.join(dir, 'frames', sel[k].file)}'`, `duration ${(1 / FPS).toFixed(5)}`)
  }
  list.push(`file '${path.join(dir, 'frames', sel[k].file)}'`)
  const lf = path.join(cdir, `${m.take}.txt`)
  fs.writeFileSync(lf, list.join('\n'))
  const out = path.join(cdir, `${m.take}.mp4`)
  const args = ['-y', '-v', 'error', '-f', 'concat', '-safe', '0', '-i', lf]
  const crop = run.cam === 'close' ? 'crop=560:315:360:290,' : ''
  if (m.t0 != null) {
    args.push('-i', takeFile(m.take), '-filter_complex', `[0:v]${crop}scale=640:-2,format=yuv420p[v];[1:a]adelay=${Math.max(0, Math.round(m.t0 - a))}:all=1,apad[a]`, '-map', '[v]', '-map', '[a]', '-shortest')
  } else args.push('-vf', `${crop}scale=640:-2,format=yuv420p`)
  args.push('-r', String(FPS), '-c:v', 'libx264', '-crf', '24', '-preset', 'veryfast', '-c:a', 'aac', '-b:a', '96k', out)
  const r = spawnSync('ffmpeg', args, { encoding: 'utf8' })
  if (r.status !== 0) { console.log('   clip failed', m.take, r.stderr.slice(0, 300)); return null }
  // a strip: 12 frames across the take, close on the mouth
  if (run.cam === 'close') {
    const span = [m.t0 ?? m.lineWall, (m.t0 ?? m.lineWall) + m.dur * 1000]
    const pick = []
    for (let i = 0; i < 12; i++) { const w = span[0] + ((span[1] - span[0]) * i) / 11; let f = sel[0]; for (const s of sel) if (Math.abs(s.wall - w) < Math.abs(f.wall - w)) f = s; pick.push(f) }
    const sl = path.join(cdir, `${m.take}-strip.txt`)
    fs.writeFileSync(sl, pick.map((f) => `file '${path.join(dir, 'frames', f.file)}'\nduration 1`).join('\n'))
    spawnSync('ffmpeg', ['-y', '-v', 'error', '-f', 'concat', '-safe', '0', '-i', sl, '-vf', 'crop=336:210:448:280,scale=240:-2,tile=12x1', '-frames:v', '1', '-q:v', '4', path.join(cdir, `${m.take}-strip.jpg`)])
  }
  return path.relative(OUT, out)
}

// ------------------------------------------------------------------ the report
// What a mouth driven from the take itself, worked out beforehand, would do (for comparison in
// the plots, not the game's): the take's loudness against its own range (open from 26 dB under
// its peak, wide at 4 under), read 50 ms ahead, opening in 30 ms and closing in 60 ms.
function proposal(m) {
  const peak = Math.max(...m.env)
  const ss = (x, a, b) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t) }
  let v = 0, last = null
  return m.pts.map(([tl, a]) => {
    const dt = last == null ? 1 / 60 : Math.max(0.001, tl - last)
    last = tl
    const at = a == null ? -1 : a + 0.05
    const db = at >= 0 && at <= m.dur ? m.env[Math.min(m.env.length - 1, Math.round(at * 100))] : -100
    const want = ss(db, peak - 26, peak - 4)
    v += (want - v) * Math.min(1, dt / (want > v ? 0.03 : 0.06))
    return v * FULL
  })
}
function opensOf(js, ts, dur) { let n = 0, lo = 99, up = false; js.forEach((j, i) => { if (ts[i] == null || ts[i] < -0.1 || ts[i] > dur + 0.3) return; if (!up && j > lo + 3) { n++; up = true; lo = j } else if (up && j < lo - 3) { up = false; lo = j } lo = up ? Math.max(lo, j) : Math.min(lo, j) }); return n }

const FRAMINGS = { xclose: 0.32, close: 0.62, mclose: 0.95, medium: 1.35, full: 2.4, wide: 7.0, xwide: 26.0 }
const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;')

// two panels on one time axis: the take's loudness (dBFS) over the jaw (degrees)
function plot(m, prop) {
  const Wp = 640, P = 34, h1 = 70, h2 = 90, gap = 14, Hh = h1 + h2 + gap + 34
  const t1 = Math.max(m.lineSecs + 1.2, m.dur + 0.5)
  const x = (t) => P + ((t + 0.2) / (t1 + 0.2)) * (Wp - P - 8)
  const yd = (d) => 6 + h1 - ((Math.max(-60, Math.min(0, d)) + 60) / 60) * h1
  const yj = (j) => 6 + h1 + gap + h2 - (Math.min(16, j) / 16) * h2
  const off = m.start == null ? 0 : m.start / 1000
  let env = `M${x(off)},${yd(-60)}`
  m.env.forEach((d, i) => { env += `L${x(off + i / 100).toFixed(1)},${yd(d).toFixed(1)}` })
  env += `L${x(off + m.env.length / 100)},${yd(-60)}Z`
  const jaw = m.pts.map((p, i) => `${i ? 'L' : 'M'}${x(p[0]).toFixed(1)},${yj(p[3]).toFixed(1)}`).join('')
  const pr = prop.map((j, i) => `${i ? 'L' : 'M'}${x(m.pts[i][0]).toFixed(1)},${yj(j).toFixed(1)}`).join('')
  const ticks = []
  for (let t = 0; t <= t1; t += 0.5) ticks.push(`<line x1="${x(t)}" x2="${x(t)}" y1="6" y2="${6 + h1 + gap + h2}" class="grid"/><text x="${x(t)}" y="${Hh - 14}" class="ax" text-anchor="middle">${t.toFixed(1)}</text>`)
  const mark = (t, label) => `<line x1="${x(t)}" x2="${x(t)}" y1="2" y2="${6 + h1 + gap + h2}" class="mk"/><text x="${x(t) + 3}" y="12" class="ax">${label}</text>`
  const data = esc(JSON.stringify(m.pts.map((p, i) => [p[0], p[2], p[3], Math.round(prop[i] * 10) / 10])))
  return `<svg class="plot" viewBox="0 0 ${Wp} ${Hh}" data-x0="${-0.2}" data-x1="${t1}" data-p="${P}" data-w="${Wp}" data-pts="${data}" role="img" aria-label="Loudness of the take and the jaw over time for ${esc(m.take)}">
${ticks.join('')}
<text x="4" y="${6 + h1 / 2}" class="ax">dB</text><text x="4" y="${6 + h1 + gap + h2 / 2}" class="ax">jaw°</text>
<line x1="${P}" x2="${Wp - 8}" y1="${yj(FULL)}" y2="${yj(FULL)}" class="full"/><text x="${Wp - 10}" y="${yj(FULL) - 3}" class="ax" text-anchor="end">full speech opening</text>
<path d="${env}" class="env"/>
<path d="${pr}" class="prop"/>
<path d="${jaw}" class="jaw"/>
${mark(0, 'line')}${m.start != null ? mark(off + m.dur, 'take ends') : ''}${mark(m.lineSecs, 'line ends')}
<line class="hair" x1="0" x2="0" y1="6" y2="${6 + h1 + gap + h2}" style="display:none"/>
<text x="${Wp / 2}" y="${Hh - 2}" class="ax" text-anchor="middle">seconds from the line's start</text>
</svg>`
}

function report() {
  const story = readStory()
  const order = (m) => (m.client === 'webgpu' ? 0 : 2) + (m.cam === 'close' ? 0 : 1)
  const all = JSON.parse(fs.readFileSync(path.join(OUT, 'metrics.json'), 'utf8')).map((m, i) => [m, i]).sort((a, b) => order(a[0]) - order(b[0]) || a[1] - b[1]).map((x) => x[0])
  const findings = fs.existsSync(path.join(OUT, 'findings.html')) ? fs.readFileSync(path.join(OUT, 'findings.html'), 'utf8') : ''
  const close = all.filter((m) => m.cam === 'close')
  const med = (xs) => { const s = xs.filter((v) => v != null).sort((a, b) => a - b); return s.length ? s[Math.floor(s.length / 2)] : null }
  const rows = [], cards = []
  for (const m of all) {
    const prop = proposal(m)
    m.propOpens = opensOf(prop, m.pts.map((p) => p[1]), m.dur)
    // how big his mouth's opening is on screen through the game's camera (a full speech opening is about 2.8 cm)
    if (m.cam === 'game' && m.speaker === 'ladjo' && m.screen && !m.screen.game) {
      const cut = Object.entries(story.cuts).find(([k, ls]) => k.startsWith(m.scene + '/') && ls.some(([, key]) => key === m.key))
      if (cut) {
        const t = cut[1].find(([, key]) => key === m.key)[0]
        const sh = story.shots[cut[0]].filter((s) => s.t <= t + 0.01).pop()
        const fh = sh ? FRAMINGS[sh.framing] : null
        m.screen.px = fh ? Math.round((0.028 / fh) * H) : null
        m.screen.shot = sh ? `${sh.framing} on ${sh.on}` : '?'
      } else {
        m.screen.px = Math.round((0.028 * H) / (2 * m.screen.dist * Math.tan((2 * Math.atan(12 / 40)) / 2)))
        m.screen.shot = 'conversation (40 mm)'
      }
    }
    rows.push(`<tr><td>${esc(m.take)}</td><td>${esc(m.client)} ${esc(m.cam)}</td><td>${esc(m.speaker)}</td><td class="n">${m.dur}</td><td class="n">${m.lineSecs}</td><td class="n">${m.lag}</td><td class="n">${m.r}</td><td class="n">${pct(m.wideInSpeech)}</td><td class="n">${pct(m.shutInSpeech)}</td><td class="n">${pct(m.openInPauses)}</td><td class="n">${m.movesAfterEnd}</td><td class="n">${m.maxAfterEnd}</td><td class="n">${m.opens} / ${m.syllables}</td><td class="n">${m.propOpens}</td><td>${m.screen && m.screen.px != null ? `${m.screen.px} px (${esc(m.screen.shot)}${m.screen.dist != null ? `, ${m.screen.dist} m` : ''})` : ''}</td></tr>`)
    if (m.cam === 'close' || (m.cam === 'game' && m.speaker === 'ladjo')) {
      cards.push(`<section class="card" id="${esc(m.client + '-' + m.cam + '-' + m.take)}"><h3>${esc(m.take)} <small>${esc(m.speaker)} · ${esc(m.client)}, ${esc(m.cam)} camera</small></h3><p class="line">“${esc(m.text)}”</p>
<p class="kv">take ${m.dur} s · line held ${m.lineSecs} s · lag ${m.lag} ms (r ${m.r}) · wide open ${pct(m.wideInSpeech)} of speech · open in the take's pauses ${pct(m.openInPauses)} · moving ${m.movesAfterEnd} s after the take (up to ${m.maxAfterEnd}°) · openings ${m.opens} for ${m.syllables} syllables (from the take worked out beforehand: ${m.propOpens})</p>
${plot(m, prop)}
${m.strip ? `<img class="strip" src="${esc(m.strip)}" alt="Twelve frames across the take, close on the mouth" loading="lazy">` : ''}
${m.clip ? `<video controls preload="none" src="${esc(m.clip)}" width="640"></video>` : ''}</section>`)
    }
  }
  const tile = (v, label) => `<div class="tile"><div class="big">${v}</div><div class="lab">${label}</div></div>`
  // the headline: Ladjo's lines with a take, close on WebGPU, where his face was animated (01-05: 06 was filmed for its passenger lines, M9)
  const lad = close.filter((m) => m.client === 'webgpu' && m.speaker === 'ladjo' && m.maxJaw > 1 && !m.scene.startsWith('06'))
  const html = `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Ladjo's Mouth</title>
<style>
:root{--bg:#fcfcfb;--fg:#0b0b0b;--fg2:#52514e;--grid:#e4e3df;--s1:#2a78d6;--s2:#eb6834;--env:#b9b8b2;--card:#f4f3f0}
@media (prefers-color-scheme: dark){:root:not([data-theme="light"]){--bg:#1a1a19;--fg:#f0efec;--fg2:#c3c2b7;--grid:#33322f;--s1:#3987e5;--s2:#d95926;--env:#5c5b56;--card:#232321}}
:root[data-theme="dark"]{--bg:#1a1a19;--fg:#f0efec;--fg2:#c3c2b7;--grid:#33322f;--s1:#3987e5;--s2:#d95926;--env:#5c5b56;--card:#232321}
body{background:var(--bg);color:var(--fg);font:15px/1.5 -apple-system,Helvetica,Arial,sans-serif;margin:0 auto;max-width:1100px;padding:16px}
h1{font-size:26px;margin:8px 0}h2{margin-top:32px;border-bottom:1px solid var(--grid)}h3 small{color:var(--fg2);font-weight:normal}
.tiles{display:flex;flex-wrap:wrap;gap:12px}.tile{background:var(--card);padding:10px 14px;border-radius:8px;min-width:150px}.big{font-size:28px;font-weight:600}.lab{color:var(--fg2);font-size:13px}
table{border-collapse:collapse;font-size:12.5px;display:block;overflow-x:auto}td,th{border-bottom:1px solid var(--grid);padding:3px 6px;text-align:left;vertical-align:top}.n{text-align:right;font-variant-numeric:tabular-nums}
.card{background:var(--card);border-radius:8px;padding:8px 14px;margin:14px 0}.line{font-style:italic}.kv{color:var(--fg2);font-size:13px}
.plot{width:100%;max-width:640px;display:block}.plot .grid{stroke:var(--grid);stroke-width:1}.plot .ax{fill:var(--fg2);font-size:10px}
.plot .env{fill:var(--env);stroke:none}.plot .jaw{fill:none;stroke:var(--s1);stroke-width:2}.plot .prop{fill:none;stroke:var(--s2);stroke-width:2;stroke-dasharray:4 3}
.plot .full{stroke:var(--fg2);stroke-dasharray:2 3}.plot .mk{stroke:var(--fg2);stroke-width:1}.plot .hair{stroke:var(--fg);stroke-width:1}
.legend span{display:inline-block;margin-right:16px}.sw{display:inline-block;width:18px;height:3px;vertical-align:middle;margin-right:5px}
.strip{width:100%;max-width:1060px;display:block;margin:6px 0}video{max-width:100%;display:block;margin:6px 0}
figure{margin:8px 0}figure img{max-width:100%}figcaption{color:var(--fg2);font-size:13px}
#tip{position:fixed;pointer-events:none;background:var(--card);border:1px solid var(--grid);padding:4px 8px;font-size:12px;border-radius:4px;display:none}
</style></head><body>
<h1>Ladjo's mouth when he speaks</h1>
<p>Measured with <code>harness/mouth.mjs</code> and <code>harness/scenarios/lips.hw</code> on the build machine, ${new Date().toISOString().slice(0, 10)}. ${all.length} line plays measured (${close.length} close on the face, ${all.length - close.length} through the game's own cameras).</p>
<div class="tiles">${tile(`${med(lad.map((m) => m.lag))} ms`, 'median lag of his jaw behind the take')}${tile(pct(med(lad.map((m) => m.wideInSpeech))), 'of speech frames with the jaw at 85 % or more of full speech opening (median)')}${tile(`${lad.reduce((a, m) => a + m.opens, 0)} / ${lad.reduce((a, m) => a + m.syllables, 0)}`, `jaw openings / syllables over Ladjo's ${lad.length} lines`)}${tile(`${Math.max(...lad.map((m) => m.movesAfterEnd))} s`, `longest his mouth goes on after the take ends (the others': ${Math.max(...close.filter((m) => m.speaker !== 'ladjo').map((m) => m.movesAfterEnd))} s)`)}</div>
${findings}
<h2>Every line measured</h2>
<p class="legend"><span><i class="sw" style="background:var(--env);height:10px"></i>the take's loudness (dBFS, 20 ms)</span><span><i class="sw" style="background:var(--s1)"></i>the jaw in the game (snapshot <code>mouth</code> / <code>mouth_other</code>, degrees)</span><span><i class="sw" style="background:var(--s2)"></i>a jaw worked out from the take beforehand (proposal, for comparison)</span></p>
<table><thead><tr><th>take</th><th>run</th><th>speaker</th><th>take s</th><th>line s</th><th>lag ms</th><th>r</th><th>wide in speech</th><th>shut in speech</th><th>open in pauses</th><th>moves after take s</th><th>max after°</th><th>opens / syll.</th><th>opens, proposal</th><th>on screen (full opening)</th></tr></thead><tbody>${rows.join('')}</tbody></table>
${cards.join('\n')}
<div id="tip"></div>
<script>
const tip=document.getElementById('tip')
document.querySelectorAll('.plot').forEach(s=>{const d=JSON.parse(s.dataset.pts),x0=+s.dataset.x0,x1=+s.dataset.x1,P=+s.dataset.p,Wd=+s.dataset.w,h=s.querySelector('.hair')
s.addEventListener('mousemove',e=>{const r=s.getBoundingClientRect(),vx=(e.clientX-r.left)/r.width*Wd,t=x0+(vx-P)/(Wd-P-8)*(x1-x0);let b=d[0];for(const p of d)if(Math.abs(p[0]-t)<Math.abs(b[0]-t))b=p;h.setAttribute('x1',vx);h.setAttribute('x2',vx);h.style.display='';tip.style.display='block';tip.style.left=(e.clientX+12)+'px';tip.style.top=(e.clientY+12)+'px';tip.textContent=b[0].toFixed(2)+' s · take '+b[1]+' dB · jaw '+b[2]+'° · proposal '+b[3]+'°'})
s.addEventListener('mouseleave',()=>{h.style.display='none';tip.style.display='none'})})
</script></body></html>`
  fs.writeFileSync(path.join(OUT, 'report.html'), html)
  console.log(`-> ${path.join(OUT, 'report.html')}`)
}
const pct = (v) => (v == null ? '' : `${Math.round(v * 100)} %`)

// ------------------------------------------------------------------ before and after (visemes)
// `--compare <before> <after>`: two `--dir` runs, analysed, line by line: the lips' closures
// against the m, b and p of the words and Rhubarb's A shapes, the lag, the movement after the
// take; a plot (the take's loudness, the jaw and the lips' gap before and after, the visemes
// under them) and both strips per line. Writes out/mouth/visemes.html.
function compareRuns(bName, aName) {
  const BASE = path.join(HERE, 'out', 'mouth')
  const load = (n) => JSON.parse(fs.readFileSync(path.join(BASE, n, 'metrics.json'), 'utf8')).filter((m) => m.cam === 'close')
  const B = load(bName), A = load(aName)
  const shapes = {}
  const vf = path.join(ROOT, 'story', 'mouth', 'visemes.txt')
  for (const l of fs.readFileSync(vf, 'utf8').split('\n')) { const [id, , t] = l.split(' '); if (t && !l.startsWith('#')) shapes[id] = [...t.matchAll(/(\d+)([A-HX])/g)].map((m) => [Number(m[1]) / 100, m[2]]) }
  const pairs = A.map((a) => [B.find((b) => b.take === a.take && b.client === a.client), a]).filter(([b]) => b)
  const sum = (xs, f) => xs.reduce((s, x) => s + (f(x) || 0), 0)
  const med = (xs) => { const s = xs.filter((v) => v != null).sort((p, q) => p - q); return s.length ? s[Math.floor(s.length / 2)] : null }
  // when the lips come together against the start of each of Rhubarb's A shapes they meet (ms)
  const closeTimes = (m) => (VA[m.take] || []).flatMap(([a0, a1]) => { const p = m.pts.find((q) => q[1] != null && q[1] >= a0 - 0.1 && q[1] <= a1 + 0.06 && q[5] != null && q[5] >= 0 && q[5] <= SHUT); return p ? [Math.round((p[1] - a0) * 1000)] : [] })
  const group = (who) => {
    const ps = pairs.filter(([, a]) => (who === 'ladjo') === (a.speaker === 'ladjo') && a.lipsLogged > 0)
    const side = (k) => { const ms = ps.map((p) => p[k]); const tm = ms.flatMap(closeTimes); return { lines: ms.length, lipOpens: sum(ms, (m) => opensOf(m.pts.map((p) => p[5] ?? 0), m.pts.map((p) => p[1]), m.dur)), closeAt: med(tm), closeLate: tm.length ? Math.max(...tm) : null, mbp: sum(ms, (m) => m.mbp), rA: sum(ms, (m) => m.rhubarbA), closures: sum(ms, (m) => m.closures), aHit: sum(ms, (m) => m.aHit), lag: med(ms.map((m) => m.lag)), lagMax: Math.max(...ms.map((m) => Math.abs(m.lag))), after: Math.max(...ms.map((m) => m.movesAfterEnd)), opens: sum(ms, (m) => m.opens), syl: sum(ms, (m) => m.syllables), jaw: med(ms.map((m) => m.maxJaw)) } }
    return { b: side(0), a: side(1) }
  }
  const G = { ladjo: group('ladjo'), others: group('others') }
  const W = 680, P = 36, h1 = 46, h2 = 80, h3 = 60, h4 = 18
  const plot = (b, a) => {
    const t1 = Math.max(a.dur, b.dur) + 0.4
    const x = (t) => P + ((t + 0.2) / (t1 + 0.2)) * (W - P - 8)
    const y0 = 6, y1 = y0 + h1 + 10, y2 = y1 + h2 + 10, y3 = y2 + h3 + 6, H = y3 + h4 + 26
    const env = a.env.map((d, i) => `${i ? 'L' : 'M'}${x(i / 100).toFixed(1)},${(y0 + h1 - ((Math.max(-60, Math.min(0, d)) + 60) / 60) * h1).toFixed(1)}`).join('')
    const line = (m, col, ymax, y, hh) => m.pts.filter((p) => p[1] != null && p[1] > -0.2 && p[1] < t1 && p[col] != null && p[col] >= 0).map((p, i) => `${i ? 'L' : 'M'}${x(p[1]).toFixed(1)},${(y + hh - (Math.min(ymax, p[col]) / ymax) * hh).toFixed(1)}`).join('')
    const sh = shapes[a.take] || []
    const band = sh.map(([t, c], i) => { const e = sh[i + 1] ? sh[i + 1][0] : t + 0.1; return `<rect x="${x(t).toFixed(1)}" y="${y3}" width="${Math.max(0.5, x(e) - x(t)).toFixed(1)}" height="${h4}" class="${c === 'A' ? 'va' : c === 'X' ? 'vx' : 'vo'}"/>${x(e) - x(t) > 9 ? `<text x="${((x(t) + x(e)) / 2).toFixed(1)}" y="${y3 + 13}" class="vl" text-anchor="middle">${c}</text>` : ''}` }).join('')
    const aBands = sh.map(([t, c], i) => c === 'A' ? `<rect x="${x(t).toFixed(1)}" y="${y1}" width="${(x(sh[i + 1] ? sh[i + 1][0] : t + 0.1) - x(t)).toFixed(1)}" height="${h2 + 10 + h3}" class="aband"/>` : '').join('')
    const ticks = []
    for (let t = 0; t <= t1; t += 0.5) ticks.push(`<line x1="${x(t)}" x2="${x(t)}" y1="${y0}" y2="${y3 + h4}" class="grid"/><text x="${x(t)}" y="${H - 12}" class="ax" text-anchor="middle">${t.toFixed(1)}</text>`)
    return `<svg class="plot" viewBox="0 0 ${W} ${H}" role="img" aria-label="${esc(a.take)}: loudness, jaw and lips before and after, with the visemes">
${aBands}${ticks.join('')}
<text x="2" y="${y0 + h1 / 2}" class="ax">dB</text><text x="2" y="${y1 + h2 / 2}" class="ax">jaw°</text><text x="2" y="${y2 + h3 / 2}" class="ax">lips mm</text><text x="2" y="${y3 + 13}" class="ax">shape</text>
<path d="${env}" class="env"/>
<path d="${line(b, 3, 16, y1, h2)}" class="bef"/><path d="${line(a, 3, 16, y1, h2)}" class="aft"/>
<path d="${line(b, 5, 16, y2, h3)}" class="bef"/><path d="${line(a, 5, 16, y2, h3)}" class="aft"/>
${band}
<text x="${W / 2}" y="${H - 1}" class="ax" text-anchor="middle">seconds into the take</text></svg>`
  }
  const row = (k, b, a) => `<tr><td>${k}</td><td class="n">${b}</td><td class="n">${a}</td></tr>`
  const table = (g, label) => `<h3>${label} (${g.a.lines} lines)</h3><table><thead><tr><th></th><th>before</th><th>after</th></tr></thead><tbody>
${row('m, b, p in the words (runs)', g.b.mbp, g.a.mbp)}${row("Rhubarb's A shapes (lips together)", g.b.rA, g.a.rA)}${row('closures of the lips in speech', g.b.closures, g.a.closures)}${row('A shapes the lips met (within 60 ms)', `${g.b.aHit} of ${g.b.rA}`, `${g.a.aHit} of ${g.a.rA}`)}${row('when the lips meet against the start of an A (median; latest) ms', g.b.closeAt == null ? '-' : `${g.b.closeAt}; ${g.b.closeLate}`, `${g.a.closeAt}; ${g.a.closeLate}`)}${row('lag of the jaw behind the loudness (median; worst line) ms', `${g.b.lag}; ${g.b.lagMax}`, `${g.a.lag}; ${g.a.lagMax}`)}${row('moving after the take ends (longest) s', g.b.after, g.a.after)}${row('jaw openings (3° or more) / syllables', `${g.b.opens} / ${g.b.syl}`, `${g.a.opens} / ${g.a.syl}`)}${row('lip openings (3 mm or more) / syllables', `${g.b.lipOpens} / ${g.b.syl}`, `${g.a.lipOpens} / ${g.a.syl}`)}${row('widest jaw (median of lines) °', g.b.jaw, g.a.jaw)}</tbody></table>`
  const cards = pairs.map(([b, a]) => `<section class="card"><h3>${esc(a.take)} <small>${esc(a.speaker)}</small></h3><p class="line">“${esc(a.text)}”</p>
<p class="kv">m/b/p ${a.mbp} · A shapes ${a.rhubarbA} · closures ${b.closures} → ${a.closures} · A met ${b.aHit} → ${a.aHit} · lag ${b.lag} → ${a.lag} ms · after the take ${b.movesAfterEnd} → ${a.movesAfterEnd} s · widest ${b.maxJaw}° → ${a.maxJaw}°</p>
${plot(b, a)}
${b.strip ? `<figure><img class="strip" src="${esc(bName + '/' + b.strip)}" alt="Before: twelve frames across the take" loading="lazy"><figcaption>before (loudness only)</figcaption></figure>` : ''}
${a.strip ? `<figure><img class="strip" src="${esc(aName + '/' + a.strip)}" alt="After: twelve frames across the take" loading="lazy"><figcaption>after (visemes)</figcaption></figure>` : ''}</section>`)
  const html = `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Visemes Before After</title>
<style>
:root{--bg:#fcfcfb;--fg:#0b0b0b;--fg2:#52514e;--grid:#e4e3df;--s1:#2a78d6;--s0:#9a9992;--env:#d4d3cd;--card:#f4f3f0;--va:#eb6834;--vo:#c9c8c1;--vx:#ecebe6;--ab:rgba(235,104,52,.12)}
@media (prefers-color-scheme: dark){:root:not([data-theme="light"]){--bg:#1a1a19;--fg:#f0efec;--fg2:#c3c2b7;--grid:#33322f;--s1:#3987e5;--s0:#7d7c76;--env:#45443f;--card:#232321;--va:#d95926;--vo:#55544f;--vx:#2c2c2a;--ab:rgba(217,89,38,.16)}}
:root[data-theme="dark"]{--bg:#1a1a19;--fg:#f0efec;--fg2:#c3c2b7;--grid:#33322f;--s1:#3987e5;--s0:#7d7c76;--env:#45443f;--card:#232321;--va:#d95926;--vo:#55544f;--vx:#2c2c2a;--ab:rgba(217,89,38,.16)}
body{background:var(--bg);color:var(--fg);font:15px/1.5 -apple-system,Helvetica,Arial,sans-serif;margin:0 auto;max-width:1100px;padding:16px}
h1{font-size:26px;margin:8px 0}h2{margin-top:32px;border-bottom:1px solid var(--grid)}h3 small{color:var(--fg2);font-weight:normal}
table{border-collapse:collapse;font-size:13px;margin:6px 0 16px}td,th{border-bottom:1px solid var(--grid);padding:3px 8px;text-align:left}.n{text-align:right;font-variant-numeric:tabular-nums}
.card{background:var(--card);border-radius:8px;padding:8px 14px;margin:14px 0}.line{font-style:italic}.kv{color:var(--fg2);font-size:13px}
.plot{width:100%;max-width:680px;display:block}.grid{stroke:var(--grid)}.ax{fill:var(--fg2);font-size:10px}.env{fill:none;stroke:var(--env);stroke-width:1.5}
.bef{fill:none;stroke:var(--s0);stroke-width:1.5;stroke-dasharray:3 2}.aft{fill:none;stroke:var(--s1);stroke-width:2}
.va{fill:var(--va)}.vo{fill:var(--vo)}.vx{fill:var(--vx)}.vl{fill:var(--fg);font-size:9px}.aband{fill:var(--ab)}
.legend span{display:inline-block;margin-right:16px;font-size:13px}.sw{display:inline-block;width:18px;height:3px;vertical-align:middle;margin-right:5px}
.strip{width:100%;max-width:1060px;display:block}figure{margin:6px 0}figcaption{color:var(--fg2);font-size:12px}
</style></head><body>
<h1>Visemes: the lips before and after</h1>
<p>harness/tasks/mouth.md M3 and M8. Both runs: <code>node harness/mouth.mjs --cam close</code> on WebGPU over 01-out, 02-the-green, 04-the-old-man and 06-market-day, ${new Date().toISOString().slice(0, 10)}. <b>Before</b>: the jaw from each take's loudness track only (M2, M7). <b>After</b>: the mouth shapes Rhubarb Lip Sync heard in the take (<code>story/mouth/visemes.txt</code>), blended over 70 ms and read at the take's clock 50 ms ahead, the loudness scaling the jaw. The lips' gap is the rig's own (snapshot <code>lips</code>, <code>lips_other</code>): a closure is the gap under ${SHUT} mm after being over ${OPEN} mm, within the take's speech.</p>
${table(G.ladjo, 'Ladjo')}${table(G.others, 'The others')}
${fs.existsSync(path.join(BASE, 'visemes-findings.html')) ? fs.readFileSync(path.join(BASE, 'visemes-findings.html'), 'utf8') : ''}
<h2>Line by line</h2>
<p class="legend"><span><i class="sw" style="background:var(--env)"></i>the take's loudness</span><span><i class="sw" style="background:var(--s0)"></i>before</span><span><i class="sw" style="background:var(--s1)"></i>after</span><span><i class="sw" style="background:var(--va);height:10px"></i>Rhubarb A (m, b, p), shaded across the plots</span></p>
${cards.join('\n')}
</body></html>`
  fs.writeFileSync(path.join(BASE, 'visemes.html'), html)
  fs.writeFileSync(path.join(BASE, 'visemes.json'), JSON.stringify(G, null, 1))
  console.log(JSON.stringify(G, null, 1))
  console.log(`-> ${path.join(BASE, 'visemes.html')}`)
}

// ------------------------------------------------------------------ main
const cmpAt = argv.indexOf('--compare')
if (cmpAt >= 0) compareRuns(argv[cmpAt + 1], argv[cmpAt + 2])
else if (has('report')) report()
else if (analyseOnly) {
  const story = readStory()
  const all = []
  for (const run of fs.readdirSync(OUT, { withFileTypes: true }).filter((d) => d.isDirectory() && /^(webgpu|webgl)-(close|game)$/.test(d.name))) {
    for (const sc of fs.readdirSync(path.join(OUT, run.name))) {
      const dir = path.join(OUT, run.name, sc)
      const lf = path.join(dir, 'log.json')
      if (!fs.existsSync(lf)) continue
      const r = JSON.parse(fs.readFileSync(lf, 'utf8'))
      for (const m of measure(r, story)) { m.clip = clip(r, dir, m); m.strip = fs.existsSync(path.join(dir, 'clips', `${m.take}-strip.jpg`)) ? path.relative(OUT, path.join(dir, 'clips', `${m.take}-strip.jpg`)) : null; m.latency = r.latency; all.push(m) }
      console.log(`${run.name}/${sc}: ${r.log.length} frames, ${r.warnings.length} warnings`)
    }
  }
  fs.writeFileSync(path.join(OUT, 'metrics.json'), JSON.stringify(all))
  const short = all.map(({ pts, env, ...m }) => m)
  fs.writeFileSync(path.join(OUT, 'summary.json'), JSON.stringify(short, null, 1))
  console.log(`${all.length} lines measured -> out/mouth/metrics.json, summary.json`)
} else {
  const { chromium } = await import('playwright')
  const story = readStory()
  const scenes = wanted.length ? wanted : DEFAULT
  const wasm = path.join('pkg-webgpu', 'chore_client_bg.wasm')
  if (!fs.existsSync(path.join(WEB, wasm))) { console.error(`no build found: run \`node hw.mjs build\` first`); process.exit(2) }
  const { server, port } = await serve()
  const browser = await chromium.launch({ headless: true, args: ['--use-angle=metal', '--enable-gpu', '--ignore-gpu-blocklist', '--enable-unsafe-swiftshader', '--autoplay-policy=no-user-gesture-required', '--enable-unsafe-webgpu', '--enable-features=WebGPU'] })
  for (const sc of scenes) {
    console.log(`== ${sc} (${client}, ${cam} camera)`)
    const dir = path.join(OUT, `${client}-${cam}`, sc)
    fs.mkdirSync(dir, { recursive: true })
    await film(browser, `http://127.0.0.1:${port}`, sc, story, dir)
  }
  await browser.close()
  server.close()
}
