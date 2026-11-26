#!/usr/bin/env node
// Cut-scene videos for voice auditions: plays every story scene the way its scenario does
// (harness/scenarios/story-<scene>.hw), films it on the game's fixed-step clock, keeps the staged
// moments (cut scenes, conversations, narration) at real speed, fast-forwards the rest with a
// marker on screen, and writes a page that lists every line under its scene's video.
//
//   node cutscenes.mjs                       every scene that has a story scenario
//   node cutscenes.mjs 07-the-approach ...   only these scenes (the page still lists all of them)
//   node cutscenes.mjs --page                only rebuild the page from what is on disk (after a
//                                            new voice script, or with takes recorded: re-render
//                                            the scenes instead to put the takes on the sound track)
//
// Options: --client webgpu (webgpu), --size 1280x720, --hud (keep the game's HUD),
//          --keep-frames (leave the captured frames in out/cutscenes/.work/),
//          --setup "<steps>" (game commands, `;`-separated, run just before the scene starts: a
//          run record for 12-the-papers, `record demo peaceful`), --as <name> (write the video
//          as <scene>-<name>.* instead, so two runs of one scene sit side by side)
// Output: out/cutscenes/<scene>.mp4, <scene>.vtt, <scene>.json (timings) and index.html.
// Run it on the build machine after a build:
//   CAG_SLOT=cutscenes harness/remote.sh build --client webgpu --no-test
//   CAG_SLOT=cutscenes harness/remote.sh sh 'cd harness && node cutscenes.mjs'
//
// How it films: the page runs under ?auto=test, where every frame is 1/60 s of game time however
// long it really took. The DevTools screencast hands over every painted frame with its wall-clock
// time; the page logs (wall time, game clock, story fields) every frame; so each picture gets its
// game time, and the video is assembled on the game clock, which makes it real time whatever the
// frame rate was while filming. Subtitles are the page's own overlay, so they are burned in.
//
// It does not touch hw.mjs, the page or the core: the scenario steps are re-played here (the same
// steps as hw.mjs, through window.hwTest), changed so that cut scenes play out instead of being
// sought and skipped, and conversations run at their own pace instead of being clicked through.
import http from 'node:http'
import fs from 'node:fs'
import path from 'node:path'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const ROOT = path.resolve(HERE, '..')
const WEB = path.join(ROOT, 'executor-wasm')
const OUT = path.join(HERE, 'out', 'cutscenes')
const SCRIPTS = path.join(ROOT, 'voice', 'scripts')
const FPS = 30 // of the videos
const TITLE_SECS = 3 // the title card in front of each video
const MAX_MB = 58

// ------------------------------------------------------------------ options
const argv = process.argv.slice(2)
const flag = (name, dflt) => { const i = argv.indexOf('--' + name); if (i < 0) return dflt; const v = argv[i + 1]; argv.splice(i, 2); return v }
const has = (name) => { const i = argv.indexOf('--' + name); if (i < 0) return false; argv.splice(i, 1); return true }
const client = flag('client', process.env.HW_CLIENT || 'webgpu')
const [W, H] = flag('size', '1280x720').split('x').map(Number)
const pageOnly = has('page')
const keepHud = has('hud')
const keepFrames = has('keep-frames')
const setup = flag('setup', '')
const asName = flag('as', '')
const wanted = argv.filter((a) => !a.startsWith('--'))

// ------------------------------------------------------------------ the story's text files
function readCast() {
  const cast = {}
  for (const l of fs.readFileSync(path.join(ROOT, 'story', 'cast.txt'), 'utf8').split('\n')) {
    const m = /^(\S+)\s+"([^"]*)"\s+(\S+)\s+(\S+)\s+(#[0-9a-fA-F]{3,8})/.exec(l)
    if (m) cast[m[1]] = { id: m[1], name: m[2], voice: m[4], colour: m[5] }
  }
  return cast
}

// voice/scripts/<scene>.txt: a header, then blocks of `field   value` lines
function readScript(file) {
  const text = fs.readFileSync(file, 'utf8')
  const head = text.split('\n')[0]
  const hm = /^VOICE SCRIPT:\s+(\S+)\s+"([^"]*)"\s+\(act (\S+), beat (\S+)\)(.*)$/.exec(head) || []
  const takes = []
  for (const block of text.split(/\n\s*\n/)) {
    const t = { romanes: [] }
    for (const l of block.split('\n')) {
      const m = /^(\w+)\s+(.*)$/.exec(l)
      if (!m) continue
      if (m[1] === 'romanes') t.romanes.push(m[2])
      else t[m[1]] = m[2]
    }
    if (!t.take || !t.line) continue
    const sm = /^(.*) \(([^)]+)\)$/.exec(t.speaker || '')
    t.speakerName = sm ? sm[1] : t.speaker
    t.castId = sm ? sm[2] : ''
    t.key = t.take.slice(t.take.indexOf('.') + 1)
    t.recorded = !!t.file && !/not recorded/.test(t.file)
    takes.push(t)
  }
  return { id: hm[1] || path.basename(file, '.txt'), title: hm[2] || '', act: hm[3] || '', beat: hm[4] || '', draft: /DRAFT/.test(hm[5] || ''), takes }
}

function readScenes() {
  return fs.readdirSync(SCRIPTS).filter((f) => f.endsWith('.txt')).sort().map((f) => readScript(path.join(SCRIPTS, f)))
}

function readActors() {
  const dir = path.join(SCRIPTS, '_by_actor')
  if (!fs.existsSync(dir)) return []
  return fs.readdirSync(dir).filter((f) => f.endsWith('.txt')).sort().map((f) => {
    const text = fs.readFileSync(path.join(dir, f), 'utf8')
    const hm = /^VOICE:\s+(\S+)\s+\(parts:\s*(.*)\)/.exec(text.split('\n')[0]) || []
    const takes = []
    for (const block of text.split(/\n\s*\n/)) {
      const t = {}
      for (const l of block.split('\n')) { const m = /^(\w+)\s+(.*)$/.exec(l); if (m) t[m[1]] = m[2] }
      if (t.take) takes.push(t)
    }
    return { voice: hm[1] || path.basename(f, '.txt'), parts: hm[2] || '', takes }
  })
}

// a recorded take on disk (voice/takes/<take>.<ext>), for the sound track
function takeFile(take) {
  for (const ext of ['wav', 'ogg', 'opus', 'mp3', 'm4a', 'flac']) {
    const f = path.join(ROOT, 'voice', 'takes', `${take}.${ext}`)
    if (fs.existsSync(f)) return f
  }
  return null
}

// ------------------------------------------------------------------ the scenario, changed for filming
// The generated scenario seeks each cut scene to a few held moments for shots, skips it with
// Space, and clicks a conversation on every 0.7 s. For filming: no seeking, no skipping, no
// clicking (lines move on by themselves after their time, or their take's), a choice is left on
// screen for a moment before the first option is taken, and before the scenario jumps the player
// on (`story goto`, `job goto`) any line still showing is let finish.
function filmSteps(text) {
  const raw = text.split('\n').flatMap((l) => l.replace(/#.*/, '').split(';')).map((l) => l.trim()).filter(Boolean)
  const steps = []
  for (let i = 0; i < raw.length; i++) {
    const l = raw[i]
    const [op, ...args] = l.split(/\s+/)
    if (op === 'story' && args[0] === 'seek') { if (/^wait\b/.test(raw[i + 1] || '')) i++; continue }
    if (op === 'story' && (args[0] === 'play' || args[0] === 'next')) continue
    if (op === 'tap' && args[0] === 'space') continue
    if (['shot', 'burst', 'expect', 'state'].includes(op)) continue
    if (op === 'until') {
      const t = Number(args[3] ?? 15)
      const long = args[0] === 'story_mode' && args[1] === '!=' && args[2] === 'cut'
      steps.push({ op, args: [args[0], args[1], args[2], String(long ? 900 : Math.max(30, t * 4))], raw: l })
      // the end of the scene: a moment on it, then stop
      if (args[0] === 'story_done') { steps.push({ op: 'wait', args: ['2.0'], raw: 'wait 2.0' }); break }
      continue
    }
    if (op === 'tap' && /^[1-4]$/.test(args[0])) steps.push({ op: 'wait', args: ['3.0'], raw: 'wait 3.0 (the choice on screen)' })
    if ((op === 'story' && args[0] === 'goto') || (op === 'job' && args[0] === 'goto')) steps.push({ op: 'quiet', args: [], raw: 'quiet' })
    // --setup: its commands just before the scene starts (after the scenario's own)
    if (op === 'story' && args[0] === 'start' && setup) {
      for (const s of setup.split(';').map((x) => x.trim()).filter(Boolean)) { const [o, ...a] = s.split(/\s+/); steps.push({ op: o, args: a, raw: s }) }
    }
    steps.push({ op, args, raw: l })
  }
  return steps
}

const PASS_THROUGH = new Set(['tp', 'face', 'look', 'speed', 'orbit', 'photo', 'lineup', 'spawn', 'ped', 'heat', 'knock', 'hp', 'cash', 'weapon', 'job', 'rep', 'own', 'progress', 'cartp', 'carhp', 'mount', 'traffic', 'bolt', 'goto', 'course', 'watch', 'time', 'gfx', 'show', 'burn', 'aerial', 'place', 'story', 'street', 'placecam', 'act', 'rush', 'ignite', 'box', 'gang', 'prej', 'record', 'stealth', 'seed'])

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
    if (p === '/music/index.json' && !fs.existsSync(file)) {
      const list = []
      const walk = (dir, rel) => { for (const f of fs.readdirSync(dir, { withFileTypes: true })) { if (f.isDirectory()) walk(path.join(dir, f.name), rel + f.name + '/'); else if (/\.(opus|ogg|mp3|m4a|flac|wav)$/i.test(f.name)) list.push(rel + f.name) } }
      try { walk(path.join(WEB, 'music'), '') } catch (e) { /* no music on this machine */ }
      res.writeHead(200, { 'content-type': 'application/json', 'cache-control': 'no-store' })
      return res.end(JSON.stringify(list))
    }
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
async function film(browser, base, scene, work) {
  const steps = filmSteps(fs.readFileSync(path.join(HERE, 'scenarios', `story-${scene.id}.hw`), 'utf8'))
  const warnings = []
  const page = await browser.newPage({ viewport: { width: W, height: H } })
  page.on('console', (m) => { const t = m.text(); if ((m.type() === 'error' || /panicked|RuntimeError/.test(t)) && !/AudioContext|resources\.registry/.test(t)) warnings.push('console: ' + t.slice(0, 300)) })
  page.on('pageerror', (e) => warnings.push('page error: ' + String(e).slice(0, 300)))
  await page.goto(`${base}/?auto=test&client=${client}`)
  await page.waitForFunction(() => window.__hwReady && window.__hwSnap, null, { timeout: 180000 })

  const snap = () => page.evaluate(() => window.hwTest.snapshot())
  const call = (fn, ...a) => page.evaluate(([fn, a]) => window.hwTest[fn](...a), [fn, a])
  const wait = async (secs) => { if (!(await call('after', secs, 60))) throw new Error(`the game clock stopped (waiting ${secs} s)`) }
  await wait(0.6)
  if (!keepHud) await page.evaluate(() => { document.getElementById('hud').style.visibility = 'hidden' })

  // every frame: wall time, game clock and the story's state
  await page.evaluate(() => {
    window.__cs = []
    const f = () => {
      const s = window.__hwSnap || {}
      window.__cs.push([performance.timeOrigin + performance.now(), window.hwTest.clock(), s.story_mode || '', s.story_line || '', s.story_stage_id || '', s.story_scene || ''])
      requestAnimationFrame(f)
    }
    requestAnimationFrame(f)
  })

  // every painted frame, with the wall time it was painted at
  fs.mkdirSync(work, { recursive: true })
  const frames = []
  const writes = []
  const cdp = await page.context().newCDPSession(page)
  cdp.on('Page.screencastFrame', ({ data, metadata, sessionId }) => {
    cdp.send('Page.screencastFrameAck', { sessionId }).catch(() => {})
    const now = Date.now()
    const ts = metadata && metadata.timestamp && Math.abs(metadata.timestamp * 1000 - now) < 5000 ? metadata.timestamp * 1000 : now
    const file = path.join(work, `f${String(frames.length).padStart(6, '0')}.jpg`)
    frames.push({ wall: ts, file })
    writes.push(fs.promises.writeFile(file, Buffer.from(data, 'base64')))
  })
  await cdp.send('Page.startScreencast', { format: 'jpeg', quality: 88, maxWidth: W, maxHeight: H, everyNthFrame: 1 })

  let startClock = null
  const t0 = Date.now()
  const WALL_LIMIT = 40 * 60 * 1000 // a scene that has not finished in 40 minutes is cut short
  for (const st of steps) {
    if (Date.now() - t0 > WALL_LIMIT) { warnings.push('stopped: the scene ran past 40 minutes of real time'); break }
    const a = st.args
    try {
      switch (st.op) {
        case 'wait': await wait(Number(a[0])); break
        case 'key': await call(a[1] === 'up' ? 'up' : 'down', a[0]); break
        case 'hold': { const keys = a[0].split('+'); for (const k of keys) await call('down', k); await wait(Number(a[1] ?? 1)); for (const k of keys) await call('up', k); break }
        case 'tap': await call('tap', a[0]); await wait(0.12); break
        case 'fire': await call('down', 'fire'); await wait(Number(a[0] ?? 0.15)); await call('up', 'fire'); break
        case 'click': await call('down', 'fire'); await wait(0.12); await call('up', 'fire'); break
        case 'mouse': { const [dx, dy, secs] = [Number(a[0]), Number(a[1] ?? 0), Number(a[2] ?? 0.4)]; const k = Math.max(1, Math.round(secs * 30)); for (let i = 0; i < k; i++) { await call('mouse', dx / k, dy / k); await wait(1 / 30) } break }
        case 'release': await call('releaseAll'); break
        case 'quiet': {
          // let a line that is showing finish (bounded), so that a jump does not cut it off
          const limit = (await call('clock')) + 90
          let calm = 0
          while ((await call('clock')) < limit) {
            const s = await snap()
            calm = s.story_line ? 0 : calm + 1
            if (calm >= 3) break
            await wait(0.25)
          }
          break
        }
        case 'until': {
          const limit = (await call('clock')) + Number(a[3] ?? 15)
          let ok = false, s
          const n0 = (await snap()).story_n
          for (;;) {
            s = await snap(); ok = compare(s[a[0]], a[1], a[2])
            // the scene may run ahead of the scenario now that nothing is skipped: waiting for a
            // stage to begin is over once it has been and gone, and every wait once the scene is done
            const over = String(s.story_done || '').split(',').includes(scene.id)
            if (!ok && a[0].startsWith('story_') && a[0] !== 'story_done' && (over || ((a[0] === 'story_control' || a[0] === 'story_mode' || a[0] === 'story_cut') && s.story_n > n0))) ok = true
            if (ok || (await call('clock')) >= limit) break
            await wait(1 / 60)
          }
          if (!ok) { warnings.push(`timed out: ${st.raw} (it was ${JSON.stringify(s && s[a[0]])})`); console.log(`   ! timed out: ${st.raw} (it was ${JSON.stringify(s && s[a[0]])}; stage ${s && s.story_stage_id}, mode ${s && s.story_mode})`) }
          break
        }
        default:
          if (PASS_THROUGH.has(st.op)) {
            if (st.op === 'story' && a[0] === 'start') startClock = await call('clock')
            await call('cmd', st.raw); await wait(0.08)
          } else warnings.push(`step not understood: ${st.raw}`)
      }
    } catch (e) {
      warnings.push(`step failed "${st.raw}": ${String(e).slice(0, 200)}`)
      break
    }
  }
  const endClock = await call('clock')
  await cdp.send('Page.stopScreencast').catch(() => {})
  const log = await page.evaluate(() => window.__cs)
  const final = await snap()
  await page.close()
  await Promise.all(writes)
  if (!final || !String(final.story_done || '').includes(scene.id)) warnings.push(`the scene did not finish (story_done "${final && final.story_done}", stage "${final && final.story_stage_id}")`)
  return { log, frames, startClock: startClock ?? (log[0] ? log[0][1] : 0), endClock, warnings }
}

// ------------------------------------------------------------------ cutting
// staged = a cut scene, a conversation, a choice, or any line showing (narration, a ride)
function plan(log, startClock, endClock) {
  const staged = (e) => ['cut', 'talk', 'choose'].includes(e[2]) || !!e[3]
  const runs = []
  let cur = null
  for (const e of log) {
    if (e[1] < startClock) continue
    if (staged(e)) { if (cur && e[1] - cur[1] < 0.3) cur[1] = e[1]; else runs.push((cur = [e[1], e[1]])) }
  }
  const begin = startClock, end = endClock
  // a moment before and after each, gaps under a few seconds kept as they are
  const pad = runs.map(([a, b]) => [Math.max(begin, a - 1.0), Math.min(end, b + 1.5)])
  const keep = []
  for (const r of pad) { const last = keep[keep.length - 1]; if (last && r[0] - last[1] < 3) last[1] = Math.max(last[1], r[1]); else keep.push([...r]) }
  // the timeline: real speed for what is kept, fast for the gaps (at least 4x, and no gap longer than 6 s on screen)
  const segs = []
  let g = begin, u = TITLE_SECS
  const fast = (g1) => {
    const len = g1 - g
    if (len <= 0.05) return
    const speed = len < 2 ? 1 : Math.max(4, len / 6)
    segs.push({ g0: g, g1, u0: u, u1: u + len / speed, speed: Math.round(speed * 10) / 10 })
    u += len / speed; g = g1
  }
  for (const [a, b] of keep) {
    fast(a)
    segs.push({ g0: a, g1: b, u0: u, u1: u + (b - a), speed: 1 })
    u += b - a; g = b
  }
  fast(end)
  return segs
}

const outTime = (segs, g) => { for (const s of segs) if (g >= s.g0 && g <= s.g1) return s.u0 + (g - s.g0) / s.speed; return null }

// the lines as they were shown: [key, game start, game end]
function linesShown(log, startClock) {
  const out = []
  let cur = null
  for (const e of log) {
    if (e[1] < startClock) continue
    if (cur && cur.key === e[3]) { cur.g1 = e[1]; continue }
    if (cur) cur.g1 = e[1]
    cur = e[3] ? { key: e[3], g0: e[1], g1: e[1] } : null
    if (cur) out.push(cur)
  }
  return out
}

const vttTime = (s) => { const ms = Math.round(s * 1000); const h = Math.floor(ms / 3600000), m = Math.floor(ms / 60000) % 60, sec = Math.floor(ms / 1000) % 60; return `${String(h).padStart(2, '0')}:${String(m).padStart(2, '0')}:${String(sec).padStart(2, '0')}.${String(ms % 1000).padStart(3, '0')}` }

// ------------------------------------------------------------------ pictures: the title card and the fast-forward badge
async function cards(browser, scene, dir) {
  const page = await browser.newPage({ viewport: { width: W, height: H } })
  const s = H / 720
  await page.setContent(`<!doctype html><style>body{margin:0;width:${W}px;height:${H}px;background:#14161a;color:#eee;font-family:Georgia,'Times New Roman',serif;display:flex;flex-direction:column;justify-content:center;align-items:center;text-align:center}
    h1{font-size:${64 * s}px;font-weight:normal;margin:0 0 ${18 * s}px}p{font:${22 * s}px/1.5 -apple-system,Helvetica,Arial,sans-serif;color:#aab;margin:${4 * s}px}.d{color:#e8b86b}</style>
    <p>${esc(scene.id)}</p><h1>${esc(scene.title)}</h1><p>Act ${esc(scene.act)}, beat ${esc(scene.beat)}</p><p class="d">${scene.draft ? 'Draft scene. ' : ''}${scene.takes.some((t) => takeFile(t.take)) ? 'Recorded takes where there are any; subtitles for the rest.' : 'Lines not recorded yet: subtitles only, no sound.'}</p>`)
  await page.screenshot({ path: path.join(dir, 'title.jpg'), type: 'jpeg', quality: 92 })
  await page.setContent(`<!doctype html><style>body{margin:0;background:transparent}div{display:inline-block;font:bold ${22 * s}px -apple-system,Helvetica,Arial,sans-serif;color:#fff;background:rgba(200,40,40,.85);padding:${6 * s}px ${14 * s}px;border-radius:${6 * s}px;letter-spacing:.04em}</style><div id="b">&#9654;&#9654; FAST-FORWARD</div>`)
  await page.locator('#b').screenshot({ path: path.join(dir, 'ff.png'), omitBackground: true })
  await page.close()
}

// ------------------------------------------------------------------ encoding
function encode(scene, shot, segs, lines, work) {
  const { frames, log } = shot
  // the game clock of each frame, from its wall time and the page's log (both on this machine's clock)
  const L = log.map((e) => [e[0], e[1]])
  let j = 0
  for (const f of frames) {
    while (j + 1 < L.length && L[j + 1][0] <= f.wall) j++
    if (!L.length) { f.g = 0; continue }
    const [w0, g0] = L[j], [w1, g1] = L[Math.min(j + 1, L.length - 1)]
    f.g = w1 > w0 && f.wall > w0 ? g0 + ((Math.min(f.wall, w1) - w0) / (w1 - w0)) * (g1 - g0) : g0
  }
  const usable = frames.filter((f) => fs.existsSync(f.file))
  // the output, a frame at a time: the last picture painted at or before that moment of game time
  const total = segs.length ? segs[segs.length - 1].u1 : TITLE_SECS
  const list = [`file '${path.join(work, 'title.jpg')}'`, `duration ${TITLE_SECS}`]
  let k = 0, prev = null, run = 0
  const flush = () => { if (prev) list.push(`file '${prev.file}'`, `duration ${(run / FPS).toFixed(5)}`) }
  for (let n = Math.round(TITLE_SECS * FPS); n < Math.round(total * FPS); n++) {
    const u = n / FPS
    const s = segs.find((x) => u >= x.u0 && u < x.u1) || segs[segs.length - 1]
    const g = s.g0 + (u - s.u0) * s.speed
    while (k + 1 < usable.length && usable[k + 1].g <= g) k++
    const f = usable[k]
    if (f === prev) run++
    else { flush(); prev = f; run = 1 }
  }
  flush()
  if (prev) list.push(`file '${prev.file}'`)
  const listFile = path.join(work, 'list.txt')
  fs.writeFileSync(listFile, list.join('\n') + '\n')

  // the badge over the fast parts
  const fastAt = segs.filter((s) => s.speed > 1).map((s) => `between(t,${s.u0.toFixed(3)},${s.u1.toFixed(3)})`)
  const args = ['-y', '-hide_banner', '-loglevel', 'error', '-f', 'concat', '-safe', '0', '-i', listFile, '-loop', '1', '-i', path.join(work, 'ff.png')]
  let filter = `[0:v]scale=${W}:${H}:flags=bicubic,setsar=1,fps=${FPS}[v0];[1:v]format=rgba[b];[v0][b]overlay=x=W-w-${Math.round(24 * H / 720)}:y=${Math.round(24 * H / 720)}:shortest=1:enable='${fastAt.length ? fastAt.join('+') : '0'}',format=yuv420p[v]`
  // the recorded takes, where their lines start (none until the author records them)
  const audio = []
  for (const l of lines) { const f = takeFile(`${scene.id}.${l.key}`); if (f && l.start != null) audio.push({ f, at: l.start }) }
  audio.forEach((a) => args.push('-i', a.f))
  if (audio.length) {
    filter += ';' + audio.map((a, i) => `[${i + 2}:a]adelay=${Math.round(a.at * 1000)}:all=1[a${i}]`).join(';') + ';' + audio.map((a, i) => `[a${i}]`).join('') + `amix=inputs=${audio.length}:normalize=0[a]`
  }
  // a bit rate that keeps the file under MAX_MB
  const kbps = Math.max(600, Math.min(5000, Math.floor((MAX_MB * 8192) / total) - (audio.length ? 128 : 0)))
  const mp4 = path.join(OUT, `${scene.id}.mp4`)
  args.push('-filter_complex', filter, '-map', '[v]')
  if (audio.length) args.push('-map', '[a]', '-c:a', 'aac', '-b:a', '128k')
  args.push('-t', total.toFixed(3), '-c:v', 'libx264', '-preset', 'medium', '-crf', '22', '-maxrate', `${kbps}k`, '-bufsize', `${kbps * 2}k`, '-pix_fmt', 'yuv420p', '-movflags', '+faststart', mp4)
  const r = spawnSync('ffmpeg', args, { encoding: 'utf8', maxBuffer: 1 << 26 })
  if (r.status !== 0) throw new Error('ffmpeg failed: ' + (r.stderr || '').slice(-800))
  return { mp4, total, audio: audio.length, frames: usable.length }
}

// ------------------------------------------------------------------ one scene, start to finish
async function render(browser, base, scene) {
  const work = path.join(OUT, '.work', scene.id)
  fs.rmSync(work, { recursive: true, force: true })
  fs.mkdirSync(work, { recursive: true })
  const t0 = Date.now()
  await cards(browser, scene, work)
  const shot = await film(browser, base, scene, work)
  // the scene is over when the director moves on (the next scene may start on its own): stop
  // a moment after that, and count only what this scene showed
  const after = shot.log.find((e) => e[1] > shot.startClock + 2 && e[5] !== scene.id)
  const endClock = after ? Math.min(shot.endClock, after[1] + 1.5) : shot.endClock
  const ours = shot.log.filter((e) => e[5] === scene.id && e[1] <= endClock)
  const segs = plan(ours, shot.startClock, endClock)
  const shown = linesShown(ours, shot.startClock)
  const byKey = Object.fromEntries(scene.takes.map((t) => [t.key, t]))
  const lines = shown.map((l) => ({ key: l.key, take: `${scene.id}.${l.key}`, start: outTime(segs, l.g0), end: outTime(segs, l.g1) }))
  const enc = encode(scene, shot, segs, lines, work)
  // the subtitles as a track too
  const vtt = ['WEBVTT', '']
  for (const l of lines) {
    if (l.start == null) continue
    const t = byKey[l.key]
    vtt.push(l.take, `${vttTime(l.start)} --> ${vttTime(Math.max(l.end ?? l.start + 2, l.start + 0.5))}`, `<v ${(t ? t.speakerName : '?').replace(/[<>]/g, '')}>${(t ? t.line : l.key).replace(/[<>&]/g, (c) => ({ '<': '&lt;', '>': '&gt;', '&': '&amp;' })[c])}`, '')
  }
  fs.writeFileSync(path.join(OUT, `${scene.id}.vtt`), vtt.join('\n'))
  const info = {
    scene: scene.id, title: scene.title, rendered: new Date().toISOString(), client, size: `${W}x${H}`,
    seconds: Math.round(enc.total * 10) / 10, gameSeconds: Math.round((endClock - shot.startClock) * 10) / 10,
    mb: Math.round((fs.statSync(enc.mp4).size / 1048576) * 10) / 10, frames: enc.frames, takesOnSoundtrack: enc.audio,
    realSeconds: Math.round((Date.now() - t0) / 1000), segments: segs, lines, warnings: shot.warnings,
  }
  fs.writeFileSync(path.join(OUT, `${scene.id}.json`), JSON.stringify(info, null, 1))
  if (!keepFrames) fs.rmSync(work, { recursive: true, force: true })
  return info
}

// ------------------------------------------------------------------ the page
function esc(s) { return String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]) }
const mmss = (s) => s == null ? '' : `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`

function writePage() {
  const scenes = readScenes()
  const cast = readCast()
  const actors = readActors()
  const sceneById = Object.fromEntries(scenes.map((s) => [s.id, s]))
  let totalLines = 0, videos = 0, anyAudio = false
  const colourOf = (t) => (cast[t.castId] && cast[t.castId].colour) || '#888'
  const sections = scenes.map((sc) => {
    const infoFile = path.join(OUT, `${sc.id}.json`)
    const info = fs.existsSync(infoFile) ? JSON.parse(fs.readFileSync(infoFile, 'utf8')) : null
    const hasVideo = fs.existsSync(path.join(OUT, `${sc.id}.mp4`))
    if (hasVideo) videos++
    if (hasVideo && info && info.takesOnSoundtrack) anyAudio = true
    const hasVtt = fs.existsSync(path.join(OUT, `${sc.id}.vtt`))
    const firstAt = {}
    for (const l of (info && info.lines) || []) if (l.start != null && !(l.key in firstAt)) firstAt[l.key] = l.start
    // a still for the player before it plays: a moment into the first line
    const mp4 = path.join(OUT, `${sc.id}.mp4`), poster = path.join(OUT, `${sc.id}.jpg`)
    if (hasVideo && (!fs.existsSync(poster) || fs.statSync(poster).mtimeMs < fs.statSync(mp4).mtimeMs)) {
      const at = Object.values(firstAt).length ? Math.min(...Object.values(firstAt)) + 1.2 : TITLE_SECS + 1
      spawnSync('ffmpeg', ['-y', '-v', 'error', '-ss', at.toFixed(2), '-i', mp4, '-frames:v', '1', '-q:v', '4', poster])
    }
    const hasPoster = hasVideo && fs.existsSync(poster)
    totalLines += sc.takes.length
    const rows = sc.takes.map((t, i) => {
      const at = firstAt[t.key]
      const when = at != null ? `<a class="seek" href="#${esc(sc.id)}" data-v="v-${esc(sc.id)}" data-t="${(Math.max(0, at - 0.3)).toFixed(2)}">${mmss(at)}</a>` : `<span class="muted" title="${t.only ? 'on a branch of a choice the video does not take' : 'not seen in this video'}">${t.only ? 'branch' : '–'}</span>`
      return `<tr id="take-${esc(t.take)}"><td class="n">${i + 1}</td><td class="when">${when}</td><td class="take"><code>${esc(t.take)}</code>${t.recorded ? ' <span class="rec">recorded</span>' : ''}</td>
        <td class="who"><span class="dot" style="background:${esc(colourOf(t))}"></span>${esc(t.speakerName)}</td>
        <td class="line">${esc(t.line)}${t.only ? `<div class="only">${esc(t.only)}</div>` : ''}</td>
        <td class="rom">${t.romanes.map((r) => `<div>${esc(r)}</div>`).join('')}</td><td class="note">${esc(t.note || '')}</td></tr>`
    }).join('\n')
    const meta = info ? `${mmss(info.seconds)} of video${info.takesOnSoundtrack ? `, ${info.takesOnSoundtrack} recorded takes on the sound track` : ', no sound'} · rendered ${esc(info.rendered.slice(0, 16).replace('T', ' '))} UTC` : 'not rendered yet'
    const warn = info && info.warnings && info.warnings.length ? `<details class="warn"><summary>${info.warnings.length} note${info.warnings.length > 1 ? 's' : ''} from filming</summary><ul>${info.warnings.map((w) => `<li>${esc(w)}</li>`).join('')}</ul></details>` : ''
    return `<section id="${esc(sc.id)}">
  <h2><span class="sid">${esc(sc.id)}</span> ${esc(sc.title)}</h2>
  <p class="meta">Act ${esc(sc.act)}, beat ${esc(sc.beat)}${sc.draft ? ' · <span class="draft">draft</span>' : ''} · ${sc.takes.length} lines · ${meta}</p>
  ${hasVideo ? `<video id="v-${esc(sc.id)}" controls preload="metadata"${hasPoster ? ` poster="${esc(sc.id)}.jpg"` : ''} src="${esc(sc.id)}.mp4">${hasVtt ? `<track kind="captions" src="${esc(sc.id)}.vtt" srclang="en" label="Lines">` : ''}</video>` : '<p class="missing">No video for this scene yet.</p>'}
  ${warn}
  <div class="tablewrap"><table><thead><tr><th>#</th><th>At</th><th>Take</th><th>Speaker</th><th>Line</th><th>Romanes</th><th>Delivery</th></tr></thead><tbody>
${rows}
  </tbody></table></div>
</section>`
  })
  const toc = scenes.map((sc) => `<li><a href="#${esc(sc.id)}"><span class="sid">${esc(sc.id)}</span> ${esc(sc.title)}</a> <span class="muted">act ${esc(sc.act)}, beat ${esc(sc.beat)} · ${sc.takes.length} lines</span></li>`).join('\n')
  const actorList = actors.map((a) => {
    const by = {}
    for (const t of a.takes) { const sid = t.take.slice(0, t.take.indexOf('.')); (by[sid] ||= []).push(t.take) }
    const colour = (Object.values(cast).find((c) => c.voice === a.voice) || {}).colour || '#888'
    const rows = Object.entries(by).map(([sid, ts]) => `<li><a href="#${esc(sid)}">${esc(sid)}${sceneById[sid] ? ' ' + esc(sceneById[sid].title) : ''}</a>: ${ts.map((t) => `<a href="#take-${esc(t)}"><code>${esc(t.slice(t.indexOf('.') + 1))}</code></a>`).join(' ')}</li>`).join('')
    return `<details class="actor"><summary><span class="dot" style="background:${esc(colour)}"></span><b>${esc(a.voice)}</b> <span class="muted">${esc(a.parts)} · ${a.takes.length} takes in ${Object.keys(by).length} scenes</span></summary><ul>${rows}</ul></details>`
  }).join('\n')

  const html = `<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Chore-A-Gry auditions</title>
<style>
:root{--bg:#fbfaf7;--fg:#1d1d1f;--muted:#6b6b70;--line:#e3e0d8;--card:#fff;--accent:#9a5b13;--warnbg:#fff4df;--warnfg:#6d4a00;--code:#f1eee6}
@media (prefers-color-scheme: dark){:root{--bg:#15161a;--fg:#e9e7e2;--muted:#9a9aa2;--line:#2d2f36;--card:#1c1e23;--accent:#e8b86b;--warnbg:#2e2614;--warnfg:#f0d595;--code:#262830}}
*{box-sizing:border-box}
body{margin:0;background:var(--bg);color:var(--fg);font:16px/1.55 -apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,Helvetica,Arial,sans-serif}
main{max-width:1240px;margin:0 auto;padding:24px 20px 80px}
h1{font:600 2.1rem/1.2 Georgia,"Times New Roman",serif;margin:.4em 0 .2em}
h2{font:600 1.5rem/1.25 Georgia,"Times New Roman",serif;margin:0 0 .2em}
h3{margin:1.6em 0 .5em;font-size:1.1rem}
a{color:var(--accent)}
.muted{color:var(--muted)}
.notice{background:var(--warnbg);color:var(--warnfg);border-radius:8px;padding:12px 16px;margin:16px 0}
.sid{font:500 .8em ui-monospace,SFMono-Regular,Menlo,monospace;color:var(--muted)}
.toc{columns:2 420px;padding-left:1.2em}
.toc li{break-inside:avoid;margin:.15em 0}
section{border-top:1px solid var(--line);padding-top:28px;margin-top:36px}
.meta{color:var(--muted);margin:0 0 12px}
.draft{color:var(--accent);font-weight:600}
video{width:100%;max-width:1280px;max-height:74vh;aspect-ratio:16/9;background:#000;border-radius:6px;display:block}
.tablewrap{overflow-x:auto;margin-top:14px}
table{border-collapse:collapse;width:100%;font-size:.92rem;background:var(--card)}
th,td{border-bottom:1px solid var(--line);padding:7px 8px;vertical-align:top;text-align:left}
th{font-size:.75rem;text-transform:uppercase;letter-spacing:.05em;color:var(--muted);position:sticky;top:0;background:var(--card)}
td.n{color:var(--muted);width:2em}
td.when{white-space:nowrap;font-variant-numeric:tabular-nums}
td.take code{background:var(--code);padding:1px 5px;border-radius:4px;font-size:.85em;white-space:nowrap}
td.who{white-space:nowrap}
td.line{min-width:18em;font-size:1rem}
td.rom{font-size:.85rem;min-width:11em}
td.note{color:var(--muted);font-style:italic;min-width:10em}
.only{font-size:.78rem;color:var(--muted);font-style:italic}
.rec{font-size:.7rem;background:#2f7d4a;color:#fff;border-radius:3px;padding:0 4px}
.dot{display:inline-block;width:.7em;height:.7em;border-radius:50%;margin-right:.4em;vertical-align:baseline;border:1px solid rgba(0,0,0,.25)}
tr:target{background:var(--warnbg)}
.actor{margin:.3em 0;padding:6px 10px;background:var(--card);border:1px solid var(--line);border-radius:6px}
.actor summary{cursor:pointer}
.actor ul{margin:.4em 0 .2em;padding-left:1.3em}
.actor code{font-size:.82em}
.warn{font-size:.85rem;color:var(--muted);margin-top:8px}
.missing{padding:30px;text-align:center;border:1px dashed var(--line);border-radius:6px;color:var(--muted)}
@media (max-width:700px){main{padding:16px}td.rom,td.note{min-width:8em}}
</style></head><body><main>
<h1>Chore-A-Gry: cut scenes for voice auditions</h1>
<div class="notice"><b>These scenes are drafts.</b> ${anyAudio ? 'Only the recorded takes are heard (the game\'s own sound and music are not captured);' : 'No voices are recorded yet, and the videos have no sound:'} the lines are the game's subtitles, burned into the picture in each speaker's colour. Lines, camera and timing will change.</div>
<p>Each scene below is played in the game itself and filmed in real time. Cut scenes and conversations run at the speed the game plays them, so the time a subtitle stays up is the time the line has now (a recorded take sets its own length later). Walking, driving, jobs and fights in between are sped up and marked <b>&#9654;&#9654; FAST-FORWARD</b> in the corner.</p>
<p><b>To audition:</b> pick a voice under <a href="#actors">Parts</a>, open its scenes, play the video and read the lines over it; the table under each video lists every line in order with its take id (name the recorded file after it, e.g. <code>01-out.l1.wav</code>), the Romanes words with how to say them, and the delivery note. Click a time in the <i>At</i> column to jump the video to that line. Lines marked <i>branch</i> belong to a choice the video does not take.</p>
<h3>Scenes</h3>
<ol class="toc">
${toc}
</ol>
<h3 id="actors">Parts</h3>
${actorList}
${sections.join('\n')}
<p class="muted" style="margin-top:40px">Made by <code>harness/cutscenes.mjs</code> from <code>voice/scripts/</code> (${scenes.length} scenes, ${totalLines} lines, ${videos} videos), ${esc(new Date().toISOString().slice(0, 16).replace('T', ' '))} UTC.</p>
</main>
<script>
document.addEventListener('click', (e) => {
  const a = e.target.closest('a.seek'); if (!a) return
  const v = document.getElementById(a.dataset.v); if (!v) return
  e.preventDefault(); v.scrollIntoView({ behavior: 'smooth', block: 'center' }); v.currentTime = Number(a.dataset.t); v.play().catch(() => {})
})
</script>
</body></html>
`
  fs.mkdirSync(OUT, { recursive: true })
  fs.writeFileSync(path.join(OUT, 'index.html'), html)
  return { scenes: scenes.length, videos, lines: totalLines }
}

// ------------------------------------------------------------------ main
fs.mkdirSync(OUT, { recursive: true })
if (!pageOnly) {
  const all = readScenes().filter((s) => fs.existsSync(path.join(HERE, 'scenarios', `story-${s.id}.hw`)))
  const todo = wanted.length ? all.filter((s) => wanted.some((w) => s.id === w || s.id.startsWith(w))) : all
  if (!todo.length) { console.error('no such scene: ' + wanted.join(' ')); process.exit(2) }
  const wasm = path.join('pkg-webgpu', 'chore_client_bg.wasm')
  if (!fs.existsSync(path.join(WEB, wasm))) { console.error(`no build found: run \`node hw.mjs build\` first`); process.exit(2) }
  if (spawnSync('ffmpeg', ['-version']).status !== 0) { console.error('ffmpeg is needed'); process.exit(2) }
  const { server, port } = await serve()
  const { chromium } = await import('playwright')
  const browser = await chromium.launch({ headless: true, args: ['--use-angle=metal', '--enable-gpu', '--ignore-gpu-blocklist', '--enable-unsafe-swiftshader', '--enable-unsafe-webgpu', '--enable-features=WebGPU'] })
  let failed = 0
  for (const sc of todo) {
    console.log(`== ${sc.id} "${sc.title}"${asName ? ` as ${sc.id}-${asName}` : ''}`)
    // --as: the scene's own video is kept as it was, this one written beside it
    const outs = ['mp4', 'vtt', 'json'].map((x) => [path.join(OUT, `${sc.id}.${x}`), path.join(OUT, `${sc.id}-${asName}.${x}`)])
    if (asName) for (const [f] of outs) if (fs.existsSync(f)) fs.renameSync(f, f + '.keep')
    try {
      const r = await render(browser, `http://127.0.0.1:${port}`, sc)
      console.log(`   ${r.seconds} s of video (${r.gameSeconds} s played), ${r.mb} MB, ${r.lines.length} lines shown, ${r.frames} frames, ${r.realSeconds} s to make`)
      for (const w of r.warnings) console.log('   ! ' + w)
    } catch (e) {
      failed++
      console.log(`   FAILED: ${String(e.stack || e).slice(0, 800)}`)
    }
    if (asName) {
      for (const [f, to] of outs) {
        if (fs.existsSync(f)) fs.renameSync(f, to)
        if (fs.existsSync(f + '.keep')) fs.renameSync(f + '.keep', f)
      }
      console.log(`   written as ${path.join(OUT, `${sc.id}-${asName}.mp4`)}`)
    }
    writePage()
  }
  await browser.close()
  server.close()
  const p = writePage()
  console.log(`page: ${path.join(OUT, 'index.html')} (${p.scenes} scenes, ${p.videos} videos, ${p.lines} lines)`)
  process.exit(failed ? 1 : 0)
} else {
  const p = writePage()
  console.log(`page: ${path.join(OUT, 'index.html')} (${p.scenes} scenes, ${p.videos} videos, ${p.lines} lines)`)
}
