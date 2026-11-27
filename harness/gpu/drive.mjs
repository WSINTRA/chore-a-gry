#!/usr/bin/env node
// Hitches on a fast drive: every displayed frame of a fixed route driven at a set speed, its
// time, what the GPU was asked for in it (pipelines, buffers, uploads) and, with --profile, what
// the main thread did in the slow ones (harness/tasks/performance.md, "Stutter at speed").
//
//   node gpu/drive.mjs [--route garth|centre|south|west|moto[,..]] [--kmh 120] [--laps 1] [--secs 300]
//                      [--fixed] [--capped] [--profile] [--pkg <dir>] [--size 1280x720|window]
//                      [--quality low] [--query k=v&..] [--pre "gfx ..."] [--tag name]
//                      [--headed] [--channel chrome] [--dpr 2] [--base http://..] [--overlay] [--stacks]
//   node gpu/drive.mjs --air               the author's MacBook Air (below)
//   node gpu/drive.mjs --analyse <tag>     the slow frames of a saved run attributed again
//
// A route is driven "on rails": before each frame the player's car is put the next stretch of
// the way along it (`cartp lane`), so every run passes the same tiles at the same speed; `moto`
// instead rides the scrambler down Garth Road with the throttle held (the game's own physics),
// steered along the road from the page as a rider would. Several routes (`--route garth,centre`)
// are driven one after another, each in a page of its own.
// Out and back is one lap: the second lap shows what is left once every material has been seen.
// The game steps by the wall clock as in play (`step=real`); --fixed keeps the harness's 1/60 s
// a frame (no catch-up after a slow frame, and a snapshot built every frame).
// Writes out/gpu/drive/<tag>.json (every frame, the summary, the profile of the slow frames and,
// with --overlay, the frame-time overlay's hitches and their causes) and <tag>.svg (frame times
// along the drive). Run it on the build machine:
//   CAG_SLOT=perf harness/remote.sh sh 'cd harness && node gpu/drive.mjs --route garth --profile --pkg ../webgpu/target/prof-pkg'
//
// --air: on the author's MacBook Air, against the game it is already serving
// (`node tools/serve/serve.mjs`: http://127.0.0.1:4173, --base for another), in a window on its
// own screen (Google Chrome if it is installed, else Playwright's Chromium; the window's own size
// and pixel ratio, --size WxH for a set one), at the display's frame rate, on high, with the
// frame-time overlay up (`?perf=1`), Garth Road then the town centre at 120 km/h. The same as
// `--base http://127.0.0.1:4173 --headed --capped --channel chrome --size window --overlay
// --route garth,centre`, with tags ending `-air`. harness/README.md, "A drive on the Air".
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { HARNESS, ROOT, serve } from '../lib/serve.mjs'
import { launch, openGame } from '../lib/browser.mjs'
import { options } from '../lib/args.mjs'
import { analyseProfile, sampleTimes } from './profile.mjs'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const { flag, has } = options()
const AIR = has('air')
const ROUTE_LIST = flag('route', AIR ? 'garth,centre' : 'garth').split(',').filter(Boolean)
const KMH = Number(flag('kmh', '120'))
const LAPS = Number(flag('laps', '1'))
const SECS = Number(flag('secs', '300'))
const FIXED = has('fixed')
// `window`: no set viewport: the page is the window, at the screen's own pixel ratio
const SIZE = flag('size', AIR ? 'window' : '1280x720')
const WINDOW = SIZE === 'window'
const [W, H] = WINDOW ? [1470, 920] : SIZE.split('x').map(Number)
const QUALITY = flag('quality', '')
const QUERY = flag('query', '')
const PRE = flag('pre', '')
const PKG = flag('pkg', '')
// a server already serving the game (tools/serve/serve.mjs); else one is started here
const BASE = flag('base', AIR ? 'http://127.0.0.1:4173' : '')
const PROFILE = has('profile')
const CAPPED = has('capped') || AIR
const HEADED = has('headed') || AIR
const OVERLAY = has('overlay') || AIR
// Google Chrome where it is installed; without it, Playwright's Chromium
let CHANNEL = flag('channel', AIR ? 'chrome' : '')
const CHROME_APP = '/Applications/Google Chrome.app'
if (CHANNEL === 'chrome' && process.platform === 'darwin' && !fs.existsSync(CHROME_APP)) {
  console.log(`(no ${CHROME_APP}: driving in Playwright's Chromium instead)`)
  CHANNEL = ''
}
const DPR = Number(flag('dpr', '1'))
const TAG_FLAG = flag('tag', '')
const tagOf = (route) => (TAG_FLAG && ROUTE_LIST.length === 1 ? TAG_FLAG : `${TAG_FLAG ? TAG_FLAG + '-' : ''}${route}-${KMH}${FIXED ? '-fixed' : ''}${QUALITY ? '-' + QUALITY : ''}${AIR ? '-air' : ''}`)
const OUT = path.join(HARNESS, 'out/gpu/drive')

// The roads, by their points in map/data/network.txt (x east, z south); a route is one or more
// of them end to end, then back.
const ROADS = {}
for (const line of fs.readFileSync(path.join(ROOT, 'map/data/network.txt'), 'utf8').replace(/\n[ \t]+/g, ' ').split('\n')) {
  const m = line.match(/^road \S+ "([^"]+)"[^:]*:(.*)$/)
  if (m) (ROADS[m[1]] ||= []).push(m[2].trim().split(/\s+/).map((p) => p.split(',').map(Number)))
}
const road = (name, k = 0) => ROADS[name][k]
const ROUTES = {
  // the estate road the author rides, north to south, to the bypass
  garth: { what: 'Garth Road, Whinney Lane end to the bypass, and back', pts: () => road('Garth Road') },
  // the town centre at speed: High Street and Staithe Bank, west to east
  centre: { what: 'High Street and Staithe Bank through the town centre, and back', pts: () => [...road('High Street'), ...road('Staithe Bank').slice(1)] },
  // out of town: down Garth Road, along the bypass and south on South Road into the country
  south: { what: 'Garth Road, the bypass and South Road out into the country, and back', pts: () => [...road('Garth Road'), ...road('Skelby Bypass', 1).slice(1), ...road('South Road').slice(1)] },
  // out of town the other way: High Street west onto Moor Road and the moor
  west: { what: 'High Street west onto Moor Road and over the moor, and back', pts: () => [...road('High Street').slice().reverse(), ...road('Moor Road', 1).slice().reverse().slice(1), ...road('Moor Road', 0).slice().reverse().slice(1)] },
  // the scrambler with the throttle open, the game's own physics (as `moto-ride`), steered
  // down Garth Road from the page
  moto: { what: 'The scrambler flat out down Garth Road, throttle held, steered along the road', free: true, pts: () => road('Garth Road') },
}

const r2 = (x) => Math.round(x * 100) / 100
const q = (a, p) => { if (!a.length) return 0; const s = [...a].sort((x, y) => x - y); return s[Math.min(s.length - 1, Math.floor(p * s.length))] }
const mean = (a) => (a.length ? a.reduce((x, y) => x + y, 0) / a.length : 0)

function summarise(frames) {
  const ms = frames.map((f) => f.next)
  const sorted = [...ms].sort((a, b) => b - a)
  const worst1 = sorted.slice(0, Math.max(1, Math.floor(ms.length / 100)))
  const total = ms.reduce((a, b) => a + b, 0)
  const over = (t) => ms.filter((m) => m > t).length
  return {
    frames: ms.length, secs: r2(total / 1000), fps: r2((1000 * ms.length) / total),
    ms: { mean: r2(mean(ms)), p50: r2(q(ms, 0.5)), p95: r2(q(ms, 0.95)), p99: r2(q(ms, 0.99)), max: r2(sorted[0] || 0) },
    lowFps1pc: r2(1000 / mean(worst1)),
    over: { '25ms': over(25), '33ms': over(33.3), '50ms': over(50), '100ms': over(100) },
    // the share of all the time spent in frames over 33 ms: what the player feels as stutter
    stutterPc: r2((100 * ms.filter((m) => m > 33.3).reduce((a, b) => a + b, 0)) / Math.max(1, total)),
    busyMs: { mean: r2(mean(frames.map((f) => f.busy))), max: r2(Math.max(0, ...frames.map((f) => f.busy))) },
    gpuWork: { pipes: frames.reduce((a, f) => a + f.pipes, 0), shaders: frames.reduce((a, f) => a + f.shaders, 0), bufs: frames.reduce((a, f) => a + f.bufs, 0), bufMB: r2(frames.reduce((a, f) => a + f.bufKB, 0) / 1024), uploadMB: r2(frames.reduce((a, f) => a + f.upKB + f.texKB, 0) / 1024) },
    // the churn (PF19): buffers made a second, and a frame's upload (KB) at the median and p90
    churn: { bufsPerSec: r2((1000 * frames.reduce((a, f) => a + f.bufs, 0)) / Math.max(1, total)), bufMBPerSec: r2((1000 * frames.reduce((a, f) => a + f.bufKB, 0)) / 1024 / Math.max(1, total)), upKBp50: r2(q(frames.map((f) => f.upKB + f.texKB), 0.5)), upKBp90: r2(q(frames.map((f) => f.upKB + f.texKB), 0.9)), upKBmean: r2(mean(frames.map((f) => f.upKB + f.texKB))) },
  }
}

// What the slow frames had that the others did not: of the frames over `t` ms, how many made a
// pipeline, made buffers, uploaded over 256 KB, or saw the loaded cells change (the snapshot's
// `cells`, 4 times a second: within the last 0.3 s)
function correlate(frames, t) {
  const slow = frames.filter((f) => f.next > t)
  let lastCellsAt = -1e9, lastCells = null
  const cellsNear = new Set()
  for (const f of frames) {
    if (f.cells !== lastCells) { lastCells = f.cells; lastCellsAt = f.t }
    if (f.t - lastCellsAt < 300) cellsNear.add(f)
  }
  const n = (p) => slow.filter(p).length
  const all = (p) => frames.filter(p).length
  return {
    threshold: t, slow: slow.length,
    withPipelines: n((f) => f.pipes > 0), framesWithPipelines: all((f) => f.pipes > 0),
    withNewBuffers: n((f) => f.bufs > 0), framesWithNewBuffers: all((f) => f.bufs > 0),
    withUpload256K: n((f) => f.upKB + f.texKB > 256), framesWithUpload256K: all((f) => f.upKB + f.texKB > 256),
    nearCellChange: n((f) => cellsNear.has(f)), framesNearCellChange: cellsNear.size,
    gapOutsideCallbacksMs: r2(mean(slow.map((f) => f.next - f.busy))),
  }
}

// frame times along the drive as a picture: a line of ms per frame, 16.7 and 33.3 ms marked,
// a tick under each frame that made a pipeline (red) or uploaded over 256 KB (blue)
function svg(frames, title) {
  const w = 1400, h = 360, top = 30, base = 300, maxMs = 120
  const t0 = frames.length ? frames[0].t : 0, t1 = frames.length ? frames[frames.length - 1].t : 1
  const X = (t) => 50 + ((t - t0) / Math.max(1, t1 - t0)) * (w - 70)
  const Y = (ms) => base - (Math.min(ms, maxMs) / maxMs) * (base - top)
  const line = frames.map((f, i) => `${i ? 'L' : 'M'}${X(f.t).toFixed(1)},${Y(f.next).toFixed(1)}`).join('')
  const ticks = frames.filter((f) => f.pipes > 0 || f.upKB + f.texKB > 256).map((f) => `<line x1="${X(f.t).toFixed(1)}" x2="${X(f.t).toFixed(1)}" y1="${f.pipes > 0 ? 306 : 318}" y2="${f.pipes > 0 ? 314 : 326}" stroke="${f.pipes > 0 ? '#c33' : '#36c'}"/>`).join('')
  const grid = [16.7, 33.3, 50, 100].map((ms) => `<line x1="50" x2="${w - 20}" y1="${Y(ms)}" y2="${Y(ms)}" stroke="#bbb" stroke-dasharray="3 3"/><text x="8" y="${Y(ms) + 4}" font-size="11">${ms} ms</text>`).join('')
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" font-family="sans-serif"><rect width="100%" height="100%" fill="#fff"/><text x="50" y="18" font-size="13">${title}</text>${grid}<path d="${line}" fill="none" stroke="#222" stroke-width="1"/>${ticks}<text x="50" y="345" font-size="11">${r2((t1 - t0) / 1000)} s; red: pipelines made; blue: over 256 KB uploaded</text></svg>`
}

// What the main thread did in the slow frames and in the plain ones, from a CPU profile taken
// over the drive (a frame's slowness is the work from its start to the next frame's start), and
// in each of the worst ten on its own.
function attribute(result, frames, profile) {
  const times = sampleTimes(profile)
  // the page's clock against the profile's: the first sample inside __cagMark
  const mark = new Set(profile.nodes.filter((n) => n.callFrame.functionName === '__cagMark').flatMap((n) => [n.id, ...(n.children || [])]))
  const first = profile.samples.findIndex((id) => mark.has(id))
  if (first < 0) return
  const offset = (result.profileOffsetMs = times[first] - result.markAt)
  const inFrames = (pick) => {
    const w = frames.filter(pick).map((f) => [f.t + offset, f.t + offset + f.next])
    // (the frames are in order and do not overlap: the last window starting at or before t)
    return (i, t) => { let lo = 0, hi = w.length - 1, k = -1; while (lo <= hi) { const m = (lo + hi) >> 1; if (w[m][0] <= t) { k = m; lo = m + 1 } else hi = m - 1 } return k >= 0 && t < w[k][1] }
  }
  const p50 = result.summary.ms.p50
  const isSlow = (f) => f.next > Math.max(33.3, 2 * p50)
  const isPlain = (f) => f.next <= 1.25 * p50
  const per = (a, n) => ({ frames: n, ...a, perFrame: Object.fromEntries(a.stages.map(([st, ms]) => [st, r2(ms / Math.max(1, n))])) })
  result.profileSlow = per(analyseProfile(profile, inFrames(isSlow)), frames.filter(isSlow).length)
  result.profilePlain = per(analyseProfile(profile, inFrames(isPlain)), frames.filter(isPlain).length)
  result.worst = [...frames].sort((a, b) => b.next - a.next).slice(0, 10).map((f) => {
    const a = analyseProfile(profile, inFrames((g) => g === f))
    return { s: f.s, x: f.x, z: f.z, next: f.next, busy: f.busy, pipes: f.pipes, bufKB: f.bufKB, upKB: f.upKB, stages: a.stages.filter(([, ms]) => ms > 0), game: a.gameInclusive.slice(0, 8) }
  })
}

function report(result) {
  const s = result.summary
  console.log(`${result.tag}: ${s.frames} frames in ${s.secs} s, ${s.fps} fps; ms p50 ${s.ms.p50} p95 ${s.ms.p95} p99 ${s.ms.p99} max ${s.ms.max}; 1% low ${s.lowFps1pc} fps; over 33 ms ${s.over['33ms']}, 50 ms ${s.over['50ms']}, 100 ms ${s.over['100ms']}; stutter ${s.stutterPc}% of the time`)
  console.log(`  churn: ${JSON.stringify(s.churn)}`)
  if (result.census) {
    const secs = Math.max(1, s.secs)
    const rows = (g) => g.slice(0, 15).map((e) => `    ${String(Math.round(e.n / secs)).padStart(6)}/s ${String(r2(e.bytes / 1048576 / secs)).padStart(8)} MB/s  ${e.k}`).join('\n')
    console.log(`  buffers made, by label|size|usage (top 15 by bytes; destroyed ${result.census.destroyed}, ${r2((result.census.destroyedBytes || 0) / 1048576 / secs)} MB/s):\n${rows(result.census.made)}`)
    console.log(`  writes, by the buffer's label|size|usage:\n${rows(result.census.writes)}`)
  }
  console.log(`  gpu work: ${JSON.stringify(s.gpuWork)}; laps ${JSON.stringify((result.laps || []).map((l) => [l.ms.p50, l.ms.p99, l.ms.max, l.over['50ms'], l.gpuWork.pipes]))}`)
  for (const c of result.correlate) console.log(`  over ${c.threshold} ms: ${JSON.stringify(c)}`)
  if (result.profileSlow) {
    const show = (p) => p.stages.filter(([, ms]) => ms).map(([n, ms]) => `${n.trim()} ${r2(ms / Math.max(1, p.frames))}`).join(', ')
    console.log(`  slow frames (${result.profileSlow.frames}), ms per frame: ${show(result.profileSlow)}`)
    console.log(`  plain frames (${result.profilePlain.frames}), ms per frame: ${show(result.profilePlain)}`)
    console.log(`  slow frames' game functions (ms total): ${result.profileSlow.gameInclusive.slice(0, 15).map(([f, ms]) => `${f.slice(0, 80)} ${ms}`).join('; ')}`)
  } else if (result.markAt !== undefined) console.log('  (profile: no __cagMark sample found, frames not attributed)')
  for (const w of result.worst || []) console.log(`  worst ${w.next} ms at ${w.s} m (${w.x}, ${w.z}), busy ${w.busy}, pipes ${w.pipes}, new buffers ${w.bufKB} KB, upload ${w.upKB} KB: ${w.stages.map(([n, ms]) => `${n.trim()} ${ms}`).join(', ')} | ${w.game.slice(0, 5).map(([f, ms]) => `${f.slice(0, 70)} ${ms}`).join('; ')}`)
}


// Against the author's decisions (performance.md: a steady frame rate on the Air, no hitch over
// 50 ms): a line for the eye, and a row for the tables in performance.md
function verdict(result) {
  const s = result.summary
  const ok = s.over['50ms'] === 0
  console.log(`  target, no frame over 50 ms: ${ok ? 'met' : `MISSED: ${s.over['50ms']} frames over 50 ms (${s.over['100ms']} over 100), the worst ${s.ms.max} ms`}; steady: p50 ${s.ms.p50} ms, p99 ${s.ms.p99} ms, 1% low ${s.lowFps1pc} fps, ${s.stutterPc}% of the time in frames over 33 ms`)
  if (result.moto) console.log(`  the ride: ${result.moto.rode} m of ${result.moto.of} m down the road, thrown off ${result.moto.thrown} times, ${result.moto.kmh} km/h at the end`)
  if (result.overlay) {
    const by = {}
    for (const h of result.overlay) for (const w of h.why.split(' + ')) { const k = w.replace(/[\d.]+/g, '#'); by[k] = (by[k] || 0) + 1 }
    console.log(`  the overlay's causes of the ${result.overlay.length} frames over 50 ms: ${Object.entries(by).sort((a, b) => b[1] - a[1]).map(([k, n]) => `${n}x ${k}`).join('; ') || 'none'}`)
  }
  console.log(`  row: | ${result.route}${result.machine ? `, ${result.machine.short}` : ''} | ${result.view ? `${result.view.w}x${result.view.h} @${result.view.dpr}` : ''} | ${s.frames} | ${s.ms.p50} | ${s.ms.p99} | ${s.ms.max} | ${s.lowFps1pc} | ${s.over['50ms']} | ${s.over['100ms']} | ${s.stutterPc}% |`)
}

// the game, served here or already served at `BASE`
async function server() {
  if (!BASE) return serve({ mounts: PKG ? { '/pkg-webgpu/': path.resolve(PKG) } : {}, music: 'none' })
  try {
    const r = await fetch(`${BASE}/index.html`)
    if (!r.ok) throw new Error(`HTTP ${r.status}`)
  } catch (e) {
    console.error(`nothing serving the game at ${BASE} (${e.message || e}): start it first, from the repository: node tools/serve/serve.mjs`)
    process.exit(2)
  }
  return { server: null, base: BASE }
}

async function drive(browser, base, name) {
  const route = ROUTES[name]
  const tag = tagOf(name)
  const page = await browser.newPage(WINDOW ? { viewport: null } : { viewport: { width: W, height: H }, deviceScaleFactor: DPR })
  const errors = []
  page.on('console', (m) => { if (m.type() === 'error' || /panicked|RuntimeError|lost/i.test(m.text())) errors.push(`[${m.type()}] ${m.text().slice(0, 300)}`) })
  page.on('pageerror', (e) => errors.push('PAGEERROR ' + String(e).slice(0, 300)))
  await page.addInitScript({ path: path.join(HERE, 'trace-page.js') })
  console.log(`${tag}: loading ${base} ...`)
  const loadSecs = await openGame(page, base, { query: [FIXED ? '' : 'step=real', QUALITY ? 'quality=' + QUALITY : '', OVERLAY ? 'perf=1' : '', QUERY].filter(Boolean).join('&') })
  await page.evaluate(() => document.getElementById('hud') && (document.getElementById('hud').style.visibility = 'hidden'))
  const steps = async (text) => {
    for (const st of text.split(';').map((s) => s.trim()).filter(Boolean)) {
      const key = st.match(/^key (\S+) (down|up)$/)
      if (key) await page.evaluate(([k, d]) => window.hwTest[d](k), [key[1], key[2]])
      else if (!st.startsWith('wait ')) await page.evaluate((c) => window.hwTest.cmd(c), st)
      if (!(await page.evaluate((s) => window.hwTest.after(s, 30), st.startsWith('wait ') ? Number(st.slice(5)) : 0.08))) throw new Error(`the game stopped at "${st}"`)
    }
  }
  const pts = route.pts()
  // there and back, `--laps` times (the bike: there, once)
  const lap = route.free ? null : [...pts, ...pts.slice().reverse().slice(1)]
  const all = lap ? Array.from({ length: LAPS }, (_, i) => (i ? lap.slice(1) : lap)).flat() : pts
  const [a, b] = all
  const heading = Math.atan2(b[0] - a[0], b[1] - a[1]).toFixed(3)
  if (PRE) await steps(PRE)
  if (route.free) await steps(`time 12; tp ${a[0]} ${a[1]} ${heading}; wait 2; moto ride 0; wait 0.5; cartp lane ${a[0]} ${a[1]} ${heading}; wait 3`)
  else await steps(`time 12; tp ${a[0]} ${a[1]} 0; wait 2; spawn sports; wait 0.5; mount; wait 1.5; cartp lane ${a[0]} ${a[1]} ${heading}; wait 3`)
  const cdp = PROFILE ? await page.context().newCDPSession(page) : null
  if (cdp) { await cdp.send('Profiler.enable'); await cdp.send('Profiler.setSamplingInterval', { interval: 1000 }); await cdp.send('Profiler.start') }
  const markAt = cdp ? await page.evaluate(() => window.__trace.mark()) : 0
  // --stacks: the call stacks of each kind of buffer made (a symbols build names them)
  if (has('stacks')) await page.evaluate(() => { window.__trace.stacks = true })
  const thrown0 = route.free ? (await page.evaluate(() => window.hwTest.snapshot())).moto_thrown || 0 : 0
  if (OVERLAY) await page.evaluate(() => window.hwTest.perf('reset'))
  if (route.free) await page.evaluate((p) => { window.__trace.setSteer(p); window.__trace.start(); window.hwTest.down('w') }, pts)
  else await page.evaluate(([p, mps]) => { window.__trace.setRoute(p, mps); window.__trace.start() }, [all, KMH / 3.6])
  const t0 = Date.now()
  while (Date.now() - t0 < SECS * 1000) {
    await page.waitForTimeout(500)
    if (await page.evaluate(() => window.__trace.done)) break
    // (the bike: stop at a fall)
    if (route.free && !(await page.evaluate(() => (window.hwTest.snapshot() || {}).moto_on))) break
  }
  // (the overlay as the drive ends: <tag>-overlay.png)
  if (OVERLAY) await page.screenshot({ path: path.join(OUT, `${tag}-overlay.png`) })
  const frames = await page.evaluate(() => { window.__trace.stop(); return window.__trace.take() })
  const census = await page.evaluate(() => window.__trace.census && window.__trace.census(60))
  const end = await page.evaluate(() => window.hwTest.snapshot())
  const steered = route.free ? await page.evaluate(() => window.__trace.steer.s) : 0
  const overlay = OVERLAY ? await page.evaluate(() => window.hwTest.perfLog()) : null
  await page.evaluate(() => window.hwTest.releaseAll())
  const view = await page.evaluate(() => ({ w: innerWidth, h: innerHeight, dpr: devicePixelRatio }))
  const cpu = os.cpus()[0]?.model || os.arch()
  const machine = { cpu, memGB: Math.round(os.totalmem() / 2 ** 30), os: `${os.type()} ${os.release()}`, browser: `${CHANNEL || 'chromium'} ${browser.version()}`, short: `${cpu.replace(/^Apple /, '')} ${Math.round(os.totalmem() / 2 ** 30)} GB` }
  const result = { tag, route: name, what: route.what, kmh: route.free ? null : KMH, laps: LAPS, fixed: FIXED, quality: QUALITY || 'high', size: { w: W, h: H }, view, machine, headed: HEADED, capped: CAPPED, loadSecs, when: new Date().toISOString(), errors }
  if (route.free) {
    const len = pts.reduce((s, p, i) => (i ? s + Math.hypot(p[0] - pts[i - 1][0], p[1] - pts[i - 1][1]) : 0), 0)
    result.moto = { rode: Math.round(steered), of: Math.round(len), thrown: (end.moto_thrown || 0) - thrown0, on: end.moto_on, kmh: end.moto_kmh, x: end.x, z: end.z }
  }
  if (overlay) result.overlay = overlay
  if (census) result.census = census
  // each lap on its own (the frames' distance along the route says which lap they are in)
  const lapLen = lap ? lap.reduce((s, p, i) => (i ? s + Math.hypot(p[0] - lap[i - 1][0], p[1] - lap[i - 1][1]) : 0), 0) : 0
  result.summary = summarise(frames)
  result.laps = lap ? Array.from({ length: LAPS }, (_, i) => summarise(frames.filter((f) => f.s !== null && Math.floor(f.s / lapLen) === i))) : null
  result.correlate = [33.3, 50].map((t) => correlate(frames, t))
  if (cdp) {
    const { profile } = await cdp.send('Profiler.stop')
    fs.writeFileSync(path.join(OUT, `${tag}.cpuprofile`), JSON.stringify(profile))
    result.markAt = markAt
    attribute(result, frames, profile)
  }
  result.frames = frames
  fs.writeFileSync(path.join(OUT, `${tag}.json`), JSON.stringify(result))
  fs.writeFileSync(path.join(OUT, `${tag}.svg`), svg(frames, `${route.what}${route.free ? '' : `, ${KMH} km/h`}${FIXED ? ', fixed step' : ''}${result.machine ? `; ${result.machine.short}, ${view.w}x${view.h} @${view.dpr}` : ''}: ms per frame`))
  report(result)
  verdict(result)
  console.log(`-> ${path.join(OUT, tag + '.json')} and .svg (${errors.length} page errors${errors.length ? ': ' + errors.slice(0, 2).join(' | ') : ''})`)
  await page.close()
}

async function main() {
  // --analyse <tag>: attribute a run's frames again from its saved profile (after a change to profile.mjs)
  const again = flag('analyse', '')
  if (again) {
    const result = JSON.parse(fs.readFileSync(path.join(OUT, `${again}.json`), 'utf8'))
    attribute(result, result.frames, JSON.parse(fs.readFileSync(path.join(OUT, `${again}.cpuprofile`), 'utf8')))
    fs.writeFileSync(path.join(OUT, `${again}.json`), JSON.stringify(result))
    report(result)
    return
  }
  for (const name of ROUTE_LIST) if (!ROUTES[name]) throw new Error(`no route ${name}: ${Object.keys(ROUTES).join(', ')}`)
  fs.mkdirSync(OUT, { recursive: true })
  const { server: srv, base } = await server()
  const browser = await launch({ headed: HEADED, channel: CHANNEL || undefined, swiftshader: false, uncapped: !CAPPED, args: ['--enable-webgpu-developer-features', ...(WINDOW ? [`--window-size=${W},${H}`, '--window-position=0,0'] : [])] })
  try {
    for (const name of ROUTE_LIST) await drive(browser, base, name)
  } finally {
    await browser.close()
    if (srv) srv.close()
  }
}
main().catch((e) => { console.error(e); process.exit(1) })
