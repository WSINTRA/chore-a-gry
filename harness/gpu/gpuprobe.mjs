#!/usr/bin/env node
// What a frame of the WebGPU client costs, spot by spot: frame time with nothing measured, then the
// wasm side of the frame, draws, triangles and passes, uploads, GPU memory and GPU time per pass
// (probe-page.js, injected before the game loads; the game is not changed), and the same again
// with one renderer feature turned off at a time (`gfx <name> <value>`) to cost each.
//
//   node gpu/gpuprobe.mjs [--spots a,b] [--toggles] [--secs 4] [--size 1280x720] [--quality low]
//                         [--out out/gpu/data] [--tag name] [--no-shots]
//                         [--dpr 2] [--url http://127.0.0.1:4173] [--channel chrome] [--query k=v&..]
//                         [--pre "gfx dpr 2; ..."] [--toggle-list a,b]
//
// --dpr: the window's device pixel ratio (Playwright's deviceScaleFactor: a Retina window is
// --size in CSS pixels, drawn at --dpr times that by default). --url: measure the page another
// server serves (tools/serve/serve.mjs) instead of this file's own. --channel chrome: the
// installed Chrome rather than Playwright's Chromium. --query: more of the page's address
// (`tex=png`, `dpr=1`). --pre: game commands run once before the first spot.
//
// Run it on the build machine after a WebGPU build:
//   CAG_SLOT=gpuperf harness/remote.sh sh 'cd harness && node gpu/gpuprobe.mjs --toggles'
// The browser is Playwright's Chromium, headless, frame rate uncapped (as hw.mjs --uncapped).
import { chromium } from 'playwright'
import http from 'node:http'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const HARNESS = path.resolve(HERE, '..')
const WEB = path.resolve(HARNESS, '..', 'executor-wasm')
const argv = process.argv.slice(2)
const flag = (n, d) => { const i = argv.indexOf('--' + n); if (i < 0) return d; const v = argv[i + 1]; argv.splice(i, 2); return v }
const has = (n) => { const i = argv.indexOf('--' + n); if (i < 0) return false; argv.splice(i, 1); return true }
const SECS = Number(flag('secs', '4'))
const [W, H] = flag('size', '1280x720').split('x').map(Number)
const QUALITY = flag('quality', '')
const OUT = path.resolve(HARNESS, flag('out', 'out/gpu/data'))
const TAG = flag('tag', `${W}x${H}${QUALITY ? '-' + QUALITY : ''}${argv.includes('--dpr') ? '@' + argv[argv.indexOf('--dpr') + 1] + 'x' : ''}`)
const TOGGLES = has('toggles')
const SHOTS = !has('no-shots')
const CAPPED = has('capped')
// --pkg <dir>: serve this build in place of executor-wasm/pkg-webgpu (one with symbols, to profile)
const PKG = flag('pkg', '')
// --profile: sample the main thread (Chrome's profiler) at each spot and say where the wasm frame goes
const PROFILE = has('profile')
const REPEAT = Number(flag('repeat', '1'))
const DPR = Number(flag('dpr', '1'))
const URL_BASE = flag('url', '')
const CHANNEL = flag('channel', '')
const QUERY = flag('query', '')
const PRE = flag('pre', '')
const HEADED = has('headed')

// Where a sampled stack's time goes. Self time by the crate of the innermost function; inclusive
// time by stage, for a stack with any frame matching the pattern (first match of each stage).
const STAGES = [
  // (methods are named `<crate::Type>::method`)
  ['core App::frame (sim + posing)', /chore_core::app::App>?::frame/],
  ['  core sim', /chore_core::sim::Sim>?::(update|step)$/],
  ['  core render posing', /chore_core::render::Render>?::/],
  ['client Mirror::apply', /chore_client::mirror::Mirror>?::apply/],
  ['client frame system (all)', /chore_client::frame/],
  ['client lights/grass/fire/etc', /chore_client::(lights|grass|fire|rain|stars|surfaces|character)::/],
  ['bevy extract (to render world)', /extract/i],
  ['bevy visibility / culling', /check_visibility|calculate_bounds|visibility_range|update_frusta|check_dir_light_mesh_visibility|check_point_light_mesh_visibility/],
  ['bevy transform propagation', /propagate|transform_system|sync_simple_transforms/],
  ['bevy queue / specialize', /queue_material|specialize|queue_shadows|queue_prepass/i],
  ['bevy prepare / batch', /batch_and_prepare|prepare_|write_batched_instance|collect_meshes|MeshInputUniform/i],
  ['bevy render graph run (encode)', /RenderGraphRunner|render_system|ViewNode|::run::/],
  ['wgpu (all)', /^wgpu|<wgpu/],
  ['JS glue (__wbg)', /^__wbg|__wbindgen/],
  ['native WebGPU calls', /^(draw|drawIndexed|setBindGroup|setPipeline|setVertexBuffer|setIndexBuffer|beginRenderPass|end|writeBuffer|submit|createBindGroup|finish|createCommandEncoder|beginComputePass|dispatchWorkgroups|setViewport|setScissorRect|createBuffer|createTexture|getCurrentTexture|copyBufferToBuffer|writeTexture|createView)$/],
  ['garbage collector', /^\(garbage collector\)$/],
  ['idle / program', /^\((idle|program)\)$/],
]
function analyseProfile(p) {
  // (wasm function names carry the crate's hash: bevy_ecs[0123456789abcdef]::...)
  for (const n of p.nodes) n.callFrame.functionName = (n.callFrame.functionName || '').replace(/\[[0-9a-f]{16}\]/g, '')
  const byId = new Map(p.nodes.map((n) => [n.id, n]))
  const parent = new Map()
  for (const n of p.nodes) for (const c of n.children || []) parent.set(c, n.id)
  const crate = (n) => {
    const f = n.callFrame.functionName || '(anon)'
    const url = n.callFrame.url || ''
    if (/^\(/.test(f)) return f
    if (url.endsWith('.wasm') || url.startsWith('wasm://')) {
      const m = f.replace(/^<+/, '').match(/^([a-zA-Z_][a-zA-Z0-9_]*)::/)
      return 'wasm ' + (m ? m[1] : f.startsWith('__wbg') ? 'wbg' : f.slice(0, 40))
    }
    if (url.includes('chore_client') || url.includes('pkg-webgpu')) return 'JS glue'
    if (url.includes('probe-page') || url.startsWith('__playwright') || url === '') return url === '' ? 'native: ' + f : 'probe'
    return 'JS page'
  }
  const self = {}, stage = {}, fns = {}, gameIncl = {}
  let total = 0
  for (let i = 0; i < p.samples.length; i++) {
    const dt = (p.timeDeltas[i + 1] ?? 0) / 1000
    const leaf = byId.get(p.samples[i])
    if (!leaf) continue
    total += dt
    const c = crate(leaf)
    self[c] = (self[c] || 0) + dt
    const fname = leaf.callFrame.functionName
    fns[fname] = (fns[fname] || 0) + dt
    const hit = new Set()
    for (let id = leaf.id; id !== undefined; id = parent.get(id)) {
      const f = byId.get(id).callFrame.functionName
      for (const [name, re] of STAGES) if (!hit.has(name) && re.test(f)) hit.add(name)
    }
    for (const h of hit) stage[h] = (stage[h] || 0) + dt
    // inclusive time of the game's own functions (each counted once per sample)
    const own = new Set()
    for (let id = leaf.id; id !== undefined; id = parent.get(id)) {
      const f = byId.get(id).callFrame.functionName
      if (/chore_(client|core)/.test(f)) own.add(f.slice(0, 120))
    }
    for (const f of own) gameIncl[f] = (gameIncl[f] || 0) + dt
  }
  const sorted = (o, k = 30) => Object.entries(o).sort((a, b) => b[1] - a[1]).slice(0, k).map(([n, ms]) => [n, Math.round(ms)])
  return { totalMs: Math.round(total), self: sorted(self, 25), stages: STAGES.map(([n]) => [n, Math.round(stage[n] || 0)]), topFunctions: sorted(fns, 40), gameInclusive: sorted(gameIncl, 30) }
}

// Where to stand. Each is steps for the game (`;`-separated commands, `wait <s>` of game time).
const SPOTS = {
  'centre-street': { what: 'Market Place and High Street, street level, noon', steps: 'time 12; place market; wait 4; orbit 160 14 3 1.6; wait 2' },
  'centre-aerial': { what: 'The town centre from 250 m, noon', steps: 'time 12; tp -560 -600 0; wait 4; aerial 250 280 0; wait 3' },
  'wide-aerial': { what: 'Home estate looking north-west over the whole town, 230 m up, 13:00', steps: 'time 13; tp -40 -40 0; wait 4; aerial 230 280 315; wait 3' },
  'estate-night': { what: 'Keld Road estate at 22:00 in a car with headlamps, a police car beside', steps: 'time 22; street keld road; wait 4; spawn police; wait 0.3; spawn hatch; wait 0.5; mount; wait 1.5; orbit 180 9 2.4 1.2; wait 2' },
  'high-street-night': { what: 'High Street shop fronts at 22:00, wet after rain, raining', steps: 'time 22; gfx wet 1; gfx rain 1; tp -720 -560 1.571; wait 4; orbit 180 8 2.6 1.6; wait 2' },
  'fair-crowd': { what: 'The Fair Field at 12:00 with the dealers and 40 more people, 3 traps', steps: 'time 12; place fair field; wait 4; lineup; ' + Array.from({ length: 40 }, (_, i) => `ped ${i * 7}`).join('; ') + '; traffic trap 3; wait 1; orbit 160 16 5 1.5; wait 2' },
  'harbour-dusk': { what: 'The harbour and the docks at golden hour (19:30): water, reflections, cranes', steps: 'time 19.5; tp 120 -880 3.14; wait 5; photo 100 4 -895 180 0 -945; wait 2' },
  'sea-front-fret': { what: 'The Front and the pier, 6:30, thick sea fret', steps: 'time 6.5; gfx fog 4; tp 176 -440 3.142; wait 4; orbit 180 9 2.6 1.8; wait 2' },
  // the farmland, for the field hedges (core/src/town/hedge.rs): along them close to, and over them
  'farm-hedges': { what: 'Cob Close\'s hedge from Garth Road, and the fields of Whinney Ings behind, 6:30', steps: 'time 6.5; tp -176 452 1.571; wait 4; orbit 200 9 1.7 1.2; wait 2' },
  'farm-lane': { what: 'A hedgerow lane under Hagg Wood at 15:30, looking along the hedges', steps: 'time 15.5; tp -1782 -760 3.14; wait 4; orbit 180 8 1.8 1.3; wait 2' },
  'farm-aerial': { what: 'The fields west of the bypass from 120 m, 13:00', steps: 'time 13; tp -900 600 0; wait 4; aerial 120 90 315; wait 3' },
}

// One at a time, measured against the spot as it stands. [label, commands to turn it off, to restore]
const TOGGLE_LIST = [
  ['ssao', 'gfx ssao 0', 'gfx ssao 1'],
  ['taa', 'gfx taa 0', 'gfx taa 1'],
  ['bloom', 'gfx bloom 0', 'gfx bloom 0.16'],
  ['ssr', 'gfx ssr 0', 'gfx ssr 1'],
  ['contact', 'gfx contact 0', 'gfx contact 1'],
  ['sun shadows to 40 m', 'gfx shadow_far 40', 'gfx shadow_far 240'],
  ['sun shadows to 600 m', 'gfx shadow_far 600', 'gfx shadow_far 240'],
  ['lights', 'gfx lights 0', 'gfx lights 1'],
  ['lights x2', 'gfx light_n 2', 'gfx light_n 1'],
  ['head shadows', 'gfx head_shadow 0', 'gfx head_shadow 1'],
  ['grass', 'gfx grass 0', 'gfx grass 1'],
  ['wind', 'gfx wind 0', 'gfx wind 1'],
  ['maps', 'gfx maps 0', 'gfx maps 1'],
  ['char', 'gfx char 0', 'gfx char 1'],
  ['wet+puddles', 'gfx wet 0; gfx puddles 0', 'gfx wet 0.3; gfx puddles 1'],
  ['stars', 'gfx stars 0', 'gfx stars 1'],
  // the quick wins of harness/tasks/gpu.md, each put back as it was before (so the change
  // measured is the cost of not having it): GP2 the render resolution uncapped (with --dpr 2),
  // GP3 every sun-shadow caster the core asks for, GP18 contact shadows from every lamp within
  // 40 m and the old lamp reach, GP4 the sky probe filtered every frame, GP6 no sharpening, no grade
  ['dpr uncapped', 'gfx dpr 4; gfx mpix 99', 'gfx dpr 0; gfx mpix 0'],
  ['all casters', 'gfx shadow_cull 0; gfx shadow_small 0', 'gfx shadow_cull 1; gfx shadow_small 60'],
  ['contact all', 'gfx contact_n 99', 'gfx contact_n 2'],
  ['lamp reach 30', 'gfx lamp_range 30; gfx spill_range 8', 'gfx lamp_range 40; gfx spill_range 11'],
  ['probe every frame', 'gfx probe_gate 0', 'gfx probe_gate 1'],
  ['no cas', 'gfx cas 0', 'gfx cas 0.5'],
  ['no grade', 'gfx grade 0', 'gfx grade 2'],
]
// which toggles mean anything where (night-only things only at night, and so on)
const TOGGLES_AT = {
  'centre-street': ['ssao', 'taa', 'bloom', 'ssr', 'contact', 'sun shadows to 40 m', 'sun shadows to 600 m', 'grass', 'wind', 'maps', 'char', 'wet+puddles'],
  'wide-aerial': ['ssao', 'taa', 'bloom', 'ssr', 'sun shadows to 40 m', 'sun shadows to 600 m', 'wind', 'wet+puddles'],
  'estate-night': ['ssao', 'taa', 'bloom', 'ssr', 'contact', 'lights', 'lights x2', 'head shadows', 'grass', 'wind', 'stars', 'wet+puddles'],
  'high-street-night': ['ssao', 'taa', 'ssr', 'lights', 'lights x2', 'wet+puddles'],
  'fair-crowd': ['ssao', 'taa', 'sun shadows to 40 m', 'char', 'maps', 'grass'],
  'harbour-dusk': ['ssao', 'ssr', 'bloom', 'taa', 'sun shadows to 40 m', 'wet+puddles'],
}
// --toggle-spots a,b: only toggle at these spots (the rest are measured as they stand)
const TOGGLE_SPOTS = flag('toggle-spots', '')
// --toggle-list a,b: only these toggles (at every spot toggled), in place of TOGGLES_AT
const TOGGLE_ONLY = flag('toggle-list', '')

const MIME = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.png': 'image/png', '.json': 'application/json', '.ktx2': 'image/ktx2' }
function serve() {
  const server = http.createServer((req, res) => {
    const p = decodeURIComponent(new URL(req.url, 'http://x').pathname)
    const file = PKG && p.startsWith('/pkg-webgpu/') ? path.join(path.resolve(PKG), p.slice(12)) : path.join(WEB, p === '/' ? 'index.html' : p)
    if (!file.startsWith(WEB) && !(PKG && file.startsWith(path.resolve(PKG)))) { res.writeHead(403); return res.end() }
    if (p === '/music/index.json') { res.writeHead(200, { 'content-type': 'application/json' }); return res.end('[]') }
    fs.readFile(file, (err, data) => {
      if (err) { res.writeHead(404); return res.end() }
      res.writeHead(200, { 'content-type': MIME[path.extname(file)] || 'application/octet-stream', 'cache-control': 'no-store' })
      res.end(data)
    })
  })
  return new Promise((r) => server.listen(0, '127.0.0.1', () => r({ server, port: server.address().port })))
}

const q = (a, p) => { if (!a.length) return 0; const s = [...a].sort((x, y) => x - y); return s[Math.min(s.length - 1, Math.floor(p * s.length))] }
const mean = (a) => (a.length ? a.reduce((x, y) => x + y, 0) / a.length : 0)
const r2 = (x) => Math.round(x * 100) / 100

// a window's totals, per frame
function summarise(raw) {
  const f = Math.max(1, raw.frames)
  const passes = Object.entries(raw.passes).map(([label, p]) => ({ label, perFrame: r2(p.n / f), draws: r2(p.draws / f), tris: Math.round(p.tris / f), indirect: r2(p.indirect / f), pipes: r2(p.pipes / f), binds: r2(p.binds / f) }))
  // GPU time per frame of a pass: the mean of the instances that were timed (not every one is: a
  // query set is only reused once read back) times how many of that pass a frame has
  const gpu = Object.entries(raw.gpu).map(([label, g]) => {
    const per = raw.passes[label] ? raw.passes[label].n / f : g.n / f
    return { label, ms: Math.round((g.ms / g.n) * per * 1000) / 1000, each: Math.round((g.ms / g.n) * 1000) / 1000, n: g.n }
  }).sort((a, b) => b.ms - a.ms)
  return {
    secs: r2(raw.secs),
    frames: raw.frames,
    fps: r2(raw.frames / raw.secs),
    frameMs: { mean: r2(mean(raw.gaps)), p50: r2(q(raw.gaps, 0.5)), p95: r2(q(raw.gaps, 0.95)), max: r2(Math.max(0, ...raw.gaps)) },
    wasmMs: raw.rafN ? { mean: r2(mean(raw.rafMs)), p95: r2(q(raw.rafMs, 0.95)), n: raw.rafN } : null,
    draws: r2(passes.reduce((s, p) => s + p.draws, 0)),
    tris: passes.reduce((s, p) => s + p.tris, 0),
    passesPerFrame: r2(passes.reduce((s, p) => s + p.perFrame, 0)),
    submitsPerFrame: r2(raw.submits / f),
    uploadKBPerFrame: { buf: r2(raw.upBuf / f / 1024), tex: r2(raw.upTex / f / 1024) },
    gpuMs: gpu.length ? r2(gpu.reduce((s, g) => s + g.ms, 0)) : null,
    gpuSpanMs: raw.gpuSpan && raw.gpuSpan.length ? { mean: r2(mean(raw.gpuSpan)), p50: r2(q(raw.gpuSpan, 0.5)), p95: r2(q(raw.gpuSpan, 0.95)), n: raw.gpuSpan.length } : null,
    gpuBusyMs: raw.gpuBusy && raw.gpuBusy.length ? { mean: r2(mean(raw.gpuBusy)), p50: r2(q(raw.gpuBusy, 0.5)), p95: r2(q(raw.gpuBusy, 0.95)), n: raw.gpuBusy.length } : null,
    gpuMissed: raw.gpuMissed,
    gpu,
    passes: passes.sort((a, b) => b.draws - a.draws),
    mem: { texMB: r2(raw.mem.tex / 2 ** 20), bufMB: r2(raw.mem.buf / 2 ** 20), textures: raw.mem.texN, buffers: raw.mem.bufN, buffersMade: raw.mem.bufMade, texMBByFormat: Object.fromEntries(Object.entries(raw.mem.texByFormat).filter(([, b]) => b > 0).map(([k, b]) => [k, r2(b / 2 ** 20)]).sort((a, b) => b[1] - a[1])) },
  }
}

async function main() {
  const only = flag('spots', '')
  const spots = Object.entries(SPOTS).filter(([k]) => !only || only.split(',').includes(k))
  fs.mkdirSync(OUT, { recursive: true })
  const shotDir = path.join(OUT, '..', 'shots')
  if (SHOTS) fs.mkdirSync(shotDir, { recursive: true })
  const { server, port } = URL_BASE ? { server: { close() {} }, port: 0 } : await serve()
  const browser = await chromium.launch({
    headless: !HEADED,
    ...(CHANNEL ? { channel: CHANNEL } : {}),
    args: ['--use-angle=metal', '--enable-gpu', '--ignore-gpu-blocklist', '--enable-unsafe-webgpu', '--enable-features=WebGPU', '--enable-webgpu-developer-features', ...(CAPPED ? [] : ['--disable-frame-rate-limit', '--disable-gpu-vsync'])],
  })
  const page = await browser.newPage({ viewport: { width: W, height: H }, deviceScaleFactor: DPR })
  const errors = []
  page.on('console', (m) => { if (m.type() === 'error' || m.type() === 'warning' || /panicked|RuntimeError|lost/i.test(m.text())) errors.push(`[${m.type()}] ${m.text().slice(0, 400)}`) })
  page.on('pageerror', (e) => errors.push('PAGEERROR ' + String(e).slice(0, 300)))
  await page.addInitScript({ path: path.join(HERE, 'probe-page.js') })
  // start-up: what the page downloads, and how long it takes to be ready
  const dl = {}
  page.on('response', async (r) => {
    try {
      const u = new URL(r.url()); const ext = path.extname(u.pathname) || '(none)'
      const b = (await r.body()).length
      const k = u.pathname.includes('assets-webgpu') ? 'assets-webgpu' + ext : ext
      dl[k] = (dl[k] || 0) + b
    } catch (e) { /* redirects, aborted */ }
  })
  const t0 = Date.now()
  await page.goto(`${URL_BASE || 'http://127.0.0.1:' + port}/?auto=test&client=webgpu${QUALITY ? '&quality=' + QUALITY : ''}${QUERY ? '&' + QUERY : ''}`)
  await page.waitForFunction(() => window.__hwReady && window.__hwSnap, null, { timeout: 180000 })
  const loadSecs = (Date.now() - t0) / 1000
  await page.evaluate(() => document.getElementById('hud') && (document.getElementById('hud').style.visibility = 'hidden'))
  // a game whose clock has stopped (a panic, a lost device) fails the step after 20 s of real time
  const after = (s) => page.evaluate((s) => window.hwTest.after(s, 20), s)
  const steps = async (text) => {
    for (const st of text.split(';').map((s) => s.trim()).filter(Boolean)) {
      if (!st.startsWith('wait ')) await page.evaluate((c) => window.hwTest.cmd(c), st)
      if (!(await after(st.startsWith('wait ') ? Number(st.slice(5)) : 0.08))) throw new Error(`the game stopped at "${st}"`)
    }
  }
  const save = () => fs.writeFileSync(path.join(OUT, `${TAG}.json`), JSON.stringify({ ...result, errors }, null, 1))
  // The frame rate is taken in a window with counting on and timestamps off (the counters are a
  // few property increments per draw); GPU time in a second window with timestamps on, whose own
  // frame rate is not used (resolving and reading queries back costs a little).
  const plainWindow = async () => {
    await page.waitForTimeout(400)
    await page.evaluate(() => window.__gp.on(true, false))
    await page.waitForTimeout(SECS * 1000)
    return summarise(await page.evaluate(() => window.__gp.take()))
  }
  const timedWindow = async () => {
    await page.evaluate(() => window.__gp.on(true, true))
    await page.waitForTimeout(SECS * 1000)
    await page.evaluate(() => { window.__gp.time = false })
    await page.waitForTimeout(300)
    const t = summarise(await page.evaluate(() => window.__gp.take()))
    await page.evaluate(() => window.__gp.on(false, false))
    return t
  }
  const measure = async () => { const counted = await plainWindow(); const timed = await timedWindow(); return { plain: counted, counted, timed } }
  const result = { tag: TAG, size: { w: W, h: H }, dpr: DPR, query: QUERY, pre: PRE, quality: QUALITY || 'high', loadSecs, when: new Date().toISOString(), adapter: null, spots: {} }
  result.adapter = await page.evaluate(() => ({ ...window.__gp.adapter, deviceFeatures: window.__gp.deviceFeatures, hasTimestamps: window.__gp.hasTimestamps, requested: window.__gp.requested, ua: navigator.userAgent, dpr: devicePixelRatio, realDpr: window.__cagRealDpr ?? devicePixelRatio, cores: navigator.hardwareConcurrency, crossOriginIsolated: self.crossOriginIsolated, sab: typeof SharedArrayBuffer !== 'undefined' }))
  result.download = Object.fromEntries(Object.entries(dl).map(([k, b]) => [k, r2(b / 2 ** 20)]))
  console.log(`ready in ${loadSecs}s; adapter ${JSON.stringify(result.adapter.info)}; timestamps ${result.adapter.hasTimestamps}`)
  if (PRE) await steps(PRE + '; wait 1')
  for (const [name, spot] of spots) {
    console.log(`== ${name}: ${spot.what}`)
    try { await runSpot(name, spot) } catch (e) {
      console.log(`  FAILED: ${String(e).slice(0, 300)}; last errors: ${errors.slice(-3).join(' | ')}`)
      result.spots[name] = { what: spot.what, failed: String(e).slice(0, 300), errors: errors.slice(-6) }
      save()
      await page.reload()
      await page.waitForFunction(() => window.__hwReady && window.__hwSnap, null, { timeout: 180000 })
    }
  }
  async function runSpot(name, spot) {
    await steps(spot.steps)
    const snap = await page.evaluate(() => window.hwTest.snapshot())
    // the size the game draws at (the canvas's own pixels) and the size it is shown at
    const canvas = await page.evaluate(() => { const c = [...document.querySelectorAll('canvas')].sort((a, b) => b.width * b.height - a.width * a.height)[0]; return c ? { w: c.width, h: c.height, cssW: c.clientWidth, cssH: c.clientHeight } : null })
    if (SHOTS) await page.screenshot({ path: path.join(shotDir, `${name}${QUALITY ? '-' + QUALITY : ''}.png`) })
    // other work on the build machine slows some windows: keep the fastest of `--repeat` windows
    let base = await measure()
    const repeats = [base.plain.frameMs.mean]
    for (let i = 1; i < REPEAT; i++) {
      const b = await measure()
      repeats.push(b.plain.frameMs.mean)
      if (b.plain.frameMs.mean < base.plain.frameMs.mean) base = b
    }
    base.repeats = repeats
    const rec = { what: spot.what, steps: spot.steps, canvas, snap: { nodes: snap.nodes, cells: snap.cells, humans: snap.humans, cars: snap.cars, props: snap.props, hour: snap.hour, x: snap.x, z: snap.z }, ...base, toggles: {} }
    if (PROFILE) {
      const cdp = await page.context().newCDPSession(page)
      await cdp.send('Profiler.enable')
      await cdp.send('Profiler.setSamplingInterval', { interval: 200 })
      await page.evaluate(() => window.__gp.on(true, false))
      await cdp.send('Profiler.start')
      await page.waitForTimeout(SECS * 1000)
      const { profile } = await cdp.send('Profiler.stop')
      const w = await page.evaluate(() => window.__gp.take())
      rec.profile = { frames: w.frames, ...analyseProfile(profile) }
      rec.profile.perFrame = Object.fromEntries(rec.profile.stages.map(([n, ms]) => [n, r2(ms / Math.max(1, w.frames))]))
      console.log('  top: ' + rec.profile.topFunctions.slice(0, 12).map(([f, ms]) => `${f.slice(0, 70)} ${ms}`).join('; '))
      console.log(`  profile over ${w.frames} frames: ` + rec.profile.stages.filter(([, ms]) => ms).map(([n, ms]) => `${n.trim()} ${r2(ms / Math.max(1, w.frames))}`).join(', '))
      await cdp.detach()
    }
    console.log(`  canvas ${canvas && canvas.w}x${canvas && canvas.h}; plain ${base.plain.fps} fps (${base.plain.frameMs.mean} ms, p95 ${base.plain.frameMs.p95}); wasm ${base.counted.wasmMs && base.counted.wasmMs.mean} ms; gpu ${base.timed.gpuMs} ms; draws ${base.counted.draws}; tris ${base.counted.tris}; passes ${base.counted.passesPerFrame}; tex ${base.counted.mem.texMB} MB`)
    if (TOGGLES && (!TOGGLE_SPOTS || TOGGLE_SPOTS.split(',').includes(name))) {
      // A/B/A: the spot as it stands just before and just after each change, so that the load
      // other work puts on the machine drifts out of the difference
      const best = async () => { let p = await plainWindow(); for (let i = 1; i < REPEAT; i++) { const x = await plainWindow(); if (x.frameMs.mean < p.frameMs.mean) p = x } return p }
      for (const [label, off, on] of TOGGLE_LIST.filter(([l]) => (TOGGLE_ONLY ? TOGGLE_ONLY.split(',') : TOGGLES_AT[name] || []).includes(l))) {
        const pre = await best()
        await steps(off + '; wait 1.5')
        const plain = await best()
        const timed = await timedWindow()
        await steps(on + '; wait 1.5')
        const post = await best()
        const ref = { frame: (pre.frameMs.mean + post.frameMs.mean) / 2, wasm: ((pre.wasmMs?.mean ?? 0) + (post.wasmMs?.mean ?? 0)) / 2, draws: (pre.draws + post.draws) / 2 }
        rec.toggles[label] = { plain, timed, ref, pre: pre.frameMs.mean, post: post.frameMs.mean }
        console.log(`  - ${label}: ${r2(plain.frameMs.mean - ref.frame)} ms frame (base ${r2(pre.frameMs.mean)}/${r2(post.frameMs.mean)}), ${r2((plain.wasmMs?.mean ?? 0) - ref.wasm)} ms wasm, gpu busy ${timed.gpuBusyMs && timed.gpuBusyMs.mean}, draws ${r2(plain.draws - ref.draws)}`)
      }
    }
    // put the spot's own settings back (the wet street, the fret)
    await steps('gfx wet 0.3; gfx rain 0; gfx fog 1.3; photo off; aerial off; orbit off')
    result.spots[name] = rec
    save()
  }
  save()
  console.log(`-> ${path.join(OUT, TAG + '.json')} (${errors.length} page errors)`)
  await browser.close()
  server.close()
}
main().catch((e) => { console.error(e); process.exit(1) })
