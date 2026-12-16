#!/usr/bin/env node
// The game in other browsers, and the public beta's page pieces (executor-wasm/beta.js;
// harness/tasks/beta.md).
//
//   node browsers.mjs probe [--browser chromium|firefox|webkit] [--headed] [--size 1280x720]
//       what this browser gives the game and what the game uses of it: the WebGPU adapter (its
//       info, features and limits), the device the game asked for, and the most it used of each
//       limit while it stood at a few places in the town (texture sizes, buffer and binding
//       sizes, bindings per stage, ...), with the snapshot's frame rate, a shot at each place, the
//       debug info and the page's errors -> out/browsers/<browser>/probe.json
//   node browsers.mjs pages [--browser chromium|firefox]
//       the beta's pieces, checked and shot: the title screen and the pause menu (version,
//       feedback (the form, with no service behind it here), debug info, credits), the page for a browser that cannot run the game (no
//       navigator.gpu, requestAdapter giving nothing or failing, a short adapter, a panic),
//       saves (an old one loads, a broken one starts fresh with a note, export, import of a good
//       and a bad file) -> out/browsers/pages-<browser>/ (report.json, *.png); exit 1 if one fails
import fs from 'node:fs'
import path from 'node:path'
import { HARNESS, needBuild, serve } from './lib/serve.mjs'
import { launch, onErrors, waitReady } from './lib/browser.mjs'
import { options } from './lib/args.mjs'

const { argv, flag, has } = options()
const browserName = flag('browser', process.env.HW_BROWSER || 'chromium')
const headed = has('headed')
const [w, h] = flag('size', '1280x720').split('x').map(Number)
const [command] = argv
const SAVE_KEY = 'chore-a-gry-save-v1'

// ------------------------------------------------------------------ what the game uses of WebGPU
// Wraps the WebGPU calls that make things with limits on them and keeps the largest of each.
// Bindings per stage are summed over a pipeline layout's bind group layouts, as the limits count them.
const RECORDER = () => {
  const use = (window.__gpuUse = { requested: null, deviceLimits: null, max: {}, formats: {}, storageFormats: {}, errors: [] })
  if (!navigator.gpu || !window.GPUAdapter) return
  const up = (k, v) => { if (v > (use.max[k] || 0)) use.max[k] = v }
  const lim = (l) => { const o = {}; for (const k in l) if (typeof l[k] === 'number') o[k] = l[k]; return o }
  const rd = GPUAdapter.prototype.requestDevice
  GPUAdapter.prototype.requestDevice = async function (desc) {
    use.requested = { features: [...((desc && desc.requiredFeatures) || [])], limits: { ...((desc && desc.requiredLimits) || {}) } }
    const d = await rd.call(this, desc)
    use.deviceLimits = lim(d.limits)
    use.deviceFeatures = [...d.features]
    d.addEventListener('uncapturederror', (e) => { if (use.errors.length < 20) use.errors.push(String(e.error && e.error.message).slice(0, 300)) })
    return d
  }
  const D = GPUDevice.prototype
  const wrap = (name, f) => { const o = D[name]; D[name] = function (desc) { try { f(desc) } catch (e) { /* recording only */ } return o.apply(this, arguments) } }
  wrap('createTexture', (t) => {
    const s = Array.isArray(t.size) ? { width: t.size[0], height: t.size[1] || 1, depthOrArrayLayers: t.size[2] || 1 } : t.size
    const dim = t.dimension || '2d'
    if (dim === '3d') up('maxTextureDimension3D', Math.max(s.width, s.height || 1, s.depthOrArrayLayers || 1))
    else { up('maxTextureDimension2D', Math.max(s.width, s.height || 1)); up('maxTextureArrayLayers', s.depthOrArrayLayers || 1) }
    use.formats[t.format] = (use.formats[t.format] || 0) + 1
    if (t.usage & 0x08) use.storageFormats[t.format] = 1 // STORAGE_BINDING
  })
  wrap('createBuffer', (b) => up('maxBufferSize', b.size))
  const bgl = new WeakMap()
  wrap('createBindGroupLayout', (d) => {
    const per = { 1: {}, 2: {}, 4: {} }
    for (const e of d.entries || []) for (const st of [1, 2, 4]) if (e.visibility & st) {
      const k = e.buffer ? (e.buffer.type === 'storage' || e.buffer.type === 'read-only-storage' ? 'maxStorageBuffersPerShaderStage' : 'maxUniformBuffersPerShaderStage') : e.sampler ? 'maxSamplersPerShaderStage' : e.texture ? 'maxSampledTexturesPerShaderStage' : e.storageTexture ? 'maxStorageTexturesPerShaderStage' : e.externalTexture ? 'externalTextures' : 'other'
      per[st][k] = (per[st][k] || 0) + 1
    }
    up('maxBindingsPerBindGroup', Math.max(0, ...(d.entries || []).map((e) => e.binding + 1)))
    d.__per = per
  })
  const ol = D.createBindGroupLayout
  D.createBindGroupLayout = function (d) { const r = ol.apply(this, arguments); if (d && d.__per) bgl.set(r, d.__per); return r }
  wrap('createPipelineLayout', (d) => {
    up('maxBindGroups', (d.bindGroupLayouts || []).length)
    const sum = {}
    for (const l of d.bindGroupLayouts || []) { const per = l && bgl.get(l); if (!per) continue; for (const st of [1, 2, 4]) for (const [k, n] of Object.entries(per[st])) sum[st + k] = (sum[st + k] || 0) + n }
    for (const [k, n] of Object.entries(sum)) up(k.slice(1), n)
  })
  wrap('createBindGroup', (d) => {
    for (const e of d.entries || []) {
      const r = e.resource
      if (r && r.buffer) up('bufferBindingSize', r.size !== undefined ? r.size : r.buffer.size - (r.offset || 0))
    }
  })
  wrap('createRenderPipeline', (d) => {
    const bufs = (d.vertex && d.vertex.buffers) || []
    up('maxVertexBuffers', bufs.length)
    up('maxVertexAttributes', bufs.reduce((a, b) => a + ((b && b.attributes) || []).length, 0))
    up('maxVertexBufferArrayStride', Math.max(0, ...bufs.map((b) => (b && b.arrayStride) || 0)))
    up('maxColorAttachments', ((d.fragment && d.fragment.targets) || []).length)
  })
}

const OUT = path.join(HARNESS, 'out', 'browsers')
needBuild()
const { server, base } = await serve({ music: 'none' })
const browser = await launch({ headed, browser: browserName })
let failed = false

if (command === 'probe') {
  const dir = path.join(OUT, browserName)
  fs.rmSync(dir, { recursive: true, force: true }); fs.mkdirSync(dir, { recursive: true })
  const ctx = await browser.newContext({ viewport: { width: w, height: h } })
  await ctx.addInitScript(RECORDER)
  const page = await ctx.newPage()
  const console_ = []
  onErrors(page, (t) => console_.push(t.slice(0, 400)), (e) => console_.push('PAGEERROR ' + e.slice(0, 400)))
  const r = { browser: browserName, version: browser.version(), started: new Date().toISOString(), console: console_ }
  const t0 = Date.now()
  await page.goto(`${base}/?auto=test`)
  const ready = await Promise.race([waitReady(page, 240000).then(() => 'ready'), page.waitForFunction(() => window.__hwUnsupported, null, { timeout: 240000 }).then(() => 'unsupported')]).catch((e) => 'timeout: ' + String(e).slice(0, 200))
  r.ready = ready
  r.loadSeconds = (Date.now() - t0) / 1000
  r.navigator = await page.evaluate(async () => {
    const o = { gpu: 'gpu' in navigator && !!navigator.gpu, ua: navigator.userAgent, unsupported: window.__hwUnsupported || null }
    if (o.gpu) {
      const a = await navigator.gpu.requestAdapter({ powerPreference: 'high-performance' })
      if (a) {
        const lim = {}; for (const k in a.limits) if (typeof a.limits[k] === 'number') lim[k] = a.limits[k]
        o.adapter = { info: a.info ? { vendor: a.info.vendor, architecture: a.info.architecture, device: a.info.device, description: a.info.description } : null, features: [...a.features].sort(), limits: lim }
      }
      o.preferredFormat = navigator.gpu.getPreferredCanvasFormat()
    }
    return o
  })
  console.log(`${browserName} ${r.version}: ${ready} in ${r.loadSeconds.toFixed(1)} s; navigator.gpu ${r.navigator.gpu}${r.navigator.adapter ? `, adapter ${JSON.stringify(r.navigator.adapter.info)}` : ''}`)
  if (ready === 'ready') {
    const cmd = (s) => page.evaluate((c) => window.hwTest.cmd(c), s)
    const snap = () => page.evaluate(() => window.hwTest.snapshot())
    r.spots = []
    for (const [label, steps] of [['start', ''], ['market-place', 'tp -595 -590 0'], ['docks', 'tp 190 -990 0'], ['estate', 'tp -763 -1250 0'], ['night', 'time 22']]) {
      if (steps) await cmd(steps)
      await page.waitForTimeout(6000)
      await page.screenshot({ path: path.join(dir, `${label}.png`) })
      const s = await snap()
      r.spots.push({ label, fps: s && s.fps, district: s && s.district })
      console.log(`  ${label}: fps ${s && s.fps}`)
    }
  } else await page.screenshot({ path: path.join(dir, 'failed.png') })
  r.use = await page.evaluate(() => window.__gpuUse || null)
  r.debug = await page.evaluate(() => window.__beta && window.__beta.debugText())
  fs.writeFileSync(path.join(dir, 'probe.json'), JSON.stringify(r, null, 2))
  fs.writeFileSync(path.join(dir, 'debug.txt'), r.debug || '')
  if (r.use) console.log('  most used:', JSON.stringify(r.use.max))
  if (r.use && r.use.errors.length) console.log('  WebGPU errors:', r.use.errors.length, r.use.errors[0])
  for (const c of console_) console.log('  ! ' + c)
  console.log(`-> ${dir}`)
} else if (command === 'pages') {
  const dir = path.join(OUT, `pages-${browserName}`)
  fs.rmSync(dir, { recursive: true, force: true }); fs.mkdirSync(dir, { recursive: true })
  const report = { browser: browserName, checks: [] }
  const check = (what, ok, detail = '') => { report.checks.push({ what, ok, detail }); if (!ok) failed = true; console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}${detail ? ' (' + String(detail).slice(0, 200) + ')' : ''}`) }
  // a new context each time (its own localStorage), with an optional script run before the page's
  // `beacons`: an array the page's anonymous stats are kept in (a stand-in for /api/beacon, 204)
  const open = async (query = '', { init, save, size = { width: w, height: h }, beacons } = {}) => {
    const ctx = await browser.newContext({ viewport: size, acceptDownloads: true })
    if (beacons) await ctx.route('**/api/beacon', (route) => { try { beacons.push(JSON.parse(route.request().postData() || '')) } catch (e) { beacons.push({ unreadable: true }) } return route.fulfill({ status: 204 }) })
    if (save !== undefined) await ctx.addInitScript(([k, v]) => { if (!sessionStorage.getItem('__seeded')) { sessionStorage.setItem('__seeded', '1'); localStorage.setItem(k, v) } }, [SAVE_KEY, save])
    if (init) await ctx.addInitScript(init)
    const page = await ctx.newPage()
    const errs = [], wasm = []
    page.on('pageerror', (e) => errs.push(String(e)))
    page.on('request', (q) => { if (/\.wasm$/.test(q.url())) wasm.push(q.url()) })
    await page.goto(`${base}/${query}`)
    return { ctx, page, errs, wasm }
  }
  const title = (page) => page.waitForFunction(() => /CLICK TO PLAY|CONTINUE|FAILED|NO WEBGPU/.test(document.getElementById('go').textContent), null, { timeout: 240000 })
  const shot = (page, name) => page.screenshot({ path: path.join(dir, name + '.png') })
  const text = (page, sel) => page.evaluate((s) => { const e = document.querySelector(s); return e ? e.innerText : null }, sel)

  // the title screen: version, the row, the controls from controls.js
  {
    const { ctx, page } = await open('')
    await title(page)
    await page.waitForTimeout(500)
    await shot(page, 'title')
    const ver = await text(page, '#beta .bver')
    check('the title shows the version, stamped by the build', /^Beta \d+ · [0-9a-f]{7,}\+? · \d{4}-\d\d-\d\d$/.test(ver || ''), ver)
    check('the title has Feedback, Copy debug info, Credits, Export and Import', /Feedback.*Copy debug info.*Credits.*Export save.*Import save/s.test(await text(page, '#beta .brow') || ''))
    // the feedback form (feedback.js): this server has no service behind /api/feedback, so it
    // says so and nothing else; Esc shuts it, and the click did not start the game
    await page.click('#bfeedback')
    await page.waitForFunction(() => /available/.test((document.querySelector('#fbpanel .fbbody') || {}).textContent || ''), null, { timeout: 10000 }).catch(() => {})
    const fb = (await text(page, '#fbpanel .fbbody')) || ''
    check('Feedback with no service says only that it isn\'t available', /^Feedback isn.t available right now\.\s*Close$/.test(fb.trim()) && !(await page.$('#fbform')), fb)
    await shot(page, 'feedback-unavailable')
    await page.keyboard.press('Escape')
    check('Esc shuts the feedback panel, the title still up', !(await page.$('#fbpanel')) && await page.evaluate(() => document.getElementById('menu').style.display !== 'none'))
    const src = (await text(page, '#menu .source')) || ''
    check('the title says open source, pull requests welcome on GitHub', /Open source/.test(src) && /pull requests welcome/.test(src) && await page.evaluate(() => document.querySelector('#menu .source a').href === 'https://github.com/WSINTRA/chore-a-gry'), src)
    check('the controls are drawn (W A S D first, Esc in the first five)', /W A S D[\s\S]*Esc/.test(await text(page, '#keys') || ''))
    await page.evaluate(() => { document.getElementById('more').open = true })
    await shot(page, 'title-more')
    await page.evaluate(() => { document.getElementById('more').open = false })
    // the credits screen, from the title's row
    await page.click('#beta [data-do=credits]')
    await page.waitForFunction(() => /Bus Shelter/.test((document.querySelector('#bpanel pre') || {}).textContent || ''), null, { timeout: 10000 }).catch(() => {})
    const cred = await text(page, '#bpanel pre')
    check('the credits screen shows CREDITS.txt', /Bus Shelter/.test(cred || '') && /Poly Haven/.test(cred || ''), (cred || '').slice(0, 60))
    await shot(page, 'credits')
    await page.keyboard.press('Escape')
    check('Esc closes the credits', !(await page.$('#bpanel')))
    // the GitHub link: a new tab, not the game (a click anywhere else on the title plays)
    const [gh] = await Promise.all([ctx.waitForEvent('page'), page.click('#menu .source a')])
    await gh.close()
    check('the GitHub link opens a new tab, not the game', await page.evaluate(() => document.getElementById('menu').style.display !== 'none'))
    check('the game did not start from a click in the row', await page.evaluate(() => document.getElementById('menu').style.display !== 'none'))
    // debug info (the clipboard is the browser's: the text is read from the page)
    const dbg = await page.evaluate(() => window.__beta.debugText())
    fs.writeFileSync(path.join(dir, 'debug-title.txt'), dbg)
    check('debug info has the version, browser, adapter, screen', /Version: Beta/.test(dbg) && /Browser: /.test(dbg) && /GPU adapter: /.test(dbg) && /Screen: window/.test(dbg), dbg.split('\n').slice(1, 5).join(' / '))
    await ctx.close()
  }
  // the pause menu, over the game
  {
    const { ctx, page } = await open('?auto=test&perf=1')
    await waitReady(page, 240000)
    await page.waitForTimeout(3000)
    await page.evaluate(() => { const m = document.getElementById('menu'); m.classList.add('pause'); m.style.display = 'flex'; document.getElementById('go').textContent = 'CLICK TO RESUME' })
    await page.waitForTimeout(300)
    await shot(page, 'pause')
    const dbg = await page.evaluate(() => window.__beta.debugText())
    fs.writeFileSync(path.join(dir, 'debug-playing.txt'), dbg)
    check('debug info while playing has the place and the frame counts', /Where: .*\(-?\d+, -?\d+\)/.test(dbg) && /Frames \(the overlay/.test(dbg), (dbg.match(/Where: .*/) || [''])[0])
    // the developer's menu (executor-wasm/dev.js) is not a player's: no key, no badge, nothing
    // in the snapshot, and the debug info says only that it is off
    await page.keyboard.press('F9')
    await page.waitForTimeout(400)
    const devSeen = await page.evaluate(() => [!!document.getElementById('devmenu'), !!document.getElementById('devbadge'), !!window.__devMenu, window.hwTest.snapshot().dev_on])
    check('no dev menu for a player: F9 does nothing, no badge', devSeen.every((v) => !v) && /\nDev: off\n/.test(dbg), JSON.stringify(devSeen))
    // the graphics preset (quality.js): high to start with; two clicks step it to low, at once,
    // without starting play, with the note that the water waits for a reload; kept for the next visit
    const q = () => page.evaluate(() => window.hwTest.snapshot())
    check('the game starts on high', (await q()).quality === 'high' && /Quality: high \(the default\)/.test(dbg), (dbg.match(/Quality: .*/) || [''])[0])
    await page.click('#quality')
    await page.click('#quality')
    await page.waitForTimeout(1500)
    const s = await q()
    check('two clicks on Graphics: low, live, the menu still up', s.quality === 'low' && s.quality_boot === 'high' && s.quality_reload && await page.evaluate(() => document.getElementById('menu').style.display !== 'none'), JSON.stringify({ q: s.quality, boot: s.quality_boot }))
    check('the menu says the water waits for a reload', /Graphics: low/.test(await text(page, '#gfxset') || '') && /reload/.test(await text(page, '#qualitynote') || ''), await text(page, '#gfxset'))
    await shot(page, 'pause-quality-low')
    check('debug info has the preset', /Quality: low \(chosen in the menu; the page started on high/.test(await page.evaluate(() => window.__beta.debugText())))
    await page.reload()
    await page.waitForFunction(() => window.__beta, null, { timeout: 60000 })
    check('the choice is kept: the next visit starts on low', /Quality: low \(chosen before\)/.test(await page.evaluate(() => window.__beta.debugText())))
    await ctx.close()
  }
  // a browser that cannot run it: no navigator.gpu, no adapter, an adapter that fails, a short one;
  // and what its stats say (the gpu event's outcome and how; the copy button as `ux`; the visit so
  // far, sent as the page is hidden, stopped at the check: what a page left goes as `end`, but a
  // beacon sent as a page goes is out of Playwright's reach in Chromium). The stats are on here as on the site
  // (`?stats=internal`: the address has no ?auto, so it is not a harness run).
  const cannot = [
    ['nogpu', '?stats=internal', () => { Object.defineProperty(Navigator.prototype, 'gpu', { get: () => undefined, configurable: true }) }, /can.t run Chore-A-Gry/, ['nogpu', 'missing']],
    ['noadapter', '?stats=internal', () => { if (window.GPU) GPU.prototype.requestAdapter = async () => null }, /No graphics card/, ['noadapter', 'null']],
    ['adapter-fails', '?stats=internal', () => { if (window.GPU) GPU.prototype.requestAdapter = () => Promise.reject(new Error('pretend failure')) }, /No graphics card/, ['noadapter', 'threw']],
    ['short', '?unsupported=short&stats=internal', null, /a little short/, ['short', 'sim']],
  ]
  for (const [name, query, init, want, [outcome, how]] of cannot) {
    const beacons = []
    const { ctx, page, errs, wasm } = await open(query, { init, beacons })
    const ok = await page.waitForSelector('#unsup', { timeout: 30000 }).then(() => true, () => false)
    await page.waitForTimeout(400)
    await shot(page, 'unsupported-' + name)
    const t = (await text(page, '#unsup')) || ''
    check(`${name}: the page says so`, ok && want.test(t), t.split('\n').slice(0, 3).join(' / '))
    check(`${name}: no stack trace, no uncaught error`, !/\bat .*\.js|panicked|Error:/.test(t) && !errs.length, errs.join(' | '))
    check(`${name}: the game was not downloaded`, !wasm.length, wasm.join(' '))
    if (name === 'nogpu') {
      const dbg = await page.evaluate(() => window.__beta.debugText())
      check('nogpu: debug info says WebGPU no', /WebGPU: no/.test(dbg))
      await page.setViewportSize({ width: 390, height: 844 })
      await page.waitForTimeout(300)
      await shot(page, 'unsupported-nogpu-phone')
    }
    await page.click('#unsup [data-do=copy]').catch(() => {})
    await page.waitForTimeout(300)
    await page.evaluate(() => { Object.defineProperty(document, 'visibilityState', { value: 'hidden', configurable: true }); document.dispatchEvent(new Event('visibilitychange', { bubbles: true })) })
    await page.waitForTimeout(500)
    const evs = beacons.flatMap((b) => b.evs || [])
    const gpu = evs.find((e) => e.k === 'gpu') || {}
    const sum = evs.find((e) => e.k === 'sum') || {}
    check(`${name}: the stats say ${outcome} (${how}), with WebGL's class and how long the check took`, gpu.ok === outcome && gpu.why === how && ['hw', 'sw', 'none'].includes(gpu.webgl) && (outcome === 'nogpu' || typeof gpu.ms === 'number'), JSON.stringify(gpu))
    check(`${name}: the copy button counted, and the visit so far says it stopped at the check`, evs.some((e) => e.k === 'ux' && e.what === 'copy') && sum.stage === 'page' && sum.stop === outcome, JSON.stringify(sum))
    check(`${name}: every batch filed as the author's own (wd), the visit marked internal`, beacons.length > 0 && beacons.every((b) => b.evs && b.evs[0].wd === true) && evs.some((e) => e.k === 'start' && e.int === true), `${beacons.length} batches`)
    await ctx.close()
  }
  // the game stopping while it runs (a pretend panic)
  {
    const { ctx, page } = await open('?auto=test&unsupported=panic')
    const ok = await page.waitForSelector('#unsup', { timeout: 240000 }).then(() => true, () => false)
    await page.waitForTimeout(300)
    await shot(page, 'stopped-panic')
    const t = (await text(page, '#unsup')) || ''
    check('a panic brings up "The game has stopped", without the stack', ok && /The game has stopped/.test(t) && !/panicked|lib\.rs/.test(t), t.split('\n')[1])
    await ctx.close()
  }
  // saves: an old one (from before the story) loads; a broken one starts fresh with a note
  {
    const old = 'v1;cash=1234;rep=40;done=3;own=1;up=0;disc=church'
    const { ctx, page } = await open('?auto=test', { save: old })
    await waitReady(page, 240000)
    await page.waitForTimeout(1500)
    const s = await page.evaluate(() => window.hwTest.snapshot())
    check('an old save (v1, no story) loads: the money is there', s && s.cash === 1234, s && s.cash)
    await ctx.close()
  }
  for (const [name, bad] of [['garbage', '{"not":"a save"}'], ['bad-number', 'v1;cash=lots;rep=1'], ['binary', 'v1;cash=5;\u0001\u0002']]) {
    const { ctx, page, errs } = await open('', { save: bad })
    await title(page)
    await page.waitForTimeout(500)
    const note = await text(page, '#beta .bnote')
    const kept = await page.evaluate((k) => [localStorage.getItem(k), localStorage.getItem(k + '-unreadable')], SAVE_KEY)
    check(`a broken save (${name}) starts fresh, with a note, and is kept aside`, /could not be read/.test(note || '') && kept[0] === null && kept[1] === bad && /CLICK TO PLAY/.test(await text(page, '#go')), note)
    check(`a broken save (${name}): no error`, !errs.length, errs.join(' | '))
    if (name === 'garbage') await shot(page, 'save-broken-note')
    await ctx.close()
  }
  // export and import
  {
    const good = 'v1;cash=777;rep=12;done=2;own=1;up=0;kit=0;disc=;sd=01-out;sf=;sw=;ss=;si=;sc=;gk=0;bw=0;bl=0;pm=0;bk=0;bg=0;rr='
    const { ctx, page } = await open('', { save: good })
    await title(page)
    const [dl] = await Promise.all([page.waitForEvent('download', { timeout: 10000 }), page.click('#beta [data-do=export]')])
    const file = path.join(dir, dl.suggestedFilename())
    await dl.saveAs(file)
    const body = fs.readFileSync(file, 'utf8')
    check('Export save downloads a small text file with the save in it', /^chore-a-gry-save-\d{4}-\d\d-\d\d\.txt$/.test(dl.suggestedFilename()) && body.startsWith('Chore-A-Gry save\n') && body.includes(good), `${dl.suggestedFilename()} ${body.length} bytes`)
    // a bad file: refused, nothing changed
    const badFile = path.join(dir, 'not-a-save.txt')
    fs.writeFileSync(badFile, 'hello, this is a shopping list\n')
    const chooser1 = page.waitForEvent('filechooser')
    await page.click('#beta [data-do=import]')
    await (await chooser1).setFiles(badFile)
    await page.waitForSelector('#bpanel', { timeout: 5000 }).catch(() => {})
    const msg = await text(page, '#bpanel')
    await shot(page, 'import-refused')
    check('Import of a file that is not a save is refused and changes nothing', /isn.t a Chore-A-Gry save/.test(msg || '') && (await page.evaluate((k) => localStorage.getItem(k), SAVE_KEY)) === good, (msg || '').split('\n')[1])
    await page.keyboard.press('Escape')
    // a good file (another save): confirmed, then the page reloads on it
    const other = body.replace(good, good.replace('cash=777', 'cash=4242'))
    const goodFile = path.join(dir, 'other-save.txt')
    fs.writeFileSync(goodFile, other)
    let asked = ''
    page.once('dialog', (d) => { asked = d.message(); d.accept() })
    const chooser2 = page.waitForEvent('filechooser')
    await page.click('#beta [data-do=import]')
    await Promise.all([page.waitForEvent('load', { timeout: 30000 }), (await chooser2).setFiles(goodFile)])
    const after = await page.evaluate((k) => [localStorage.getItem(k), localStorage.getItem(k + '-before-import')], SAVE_KEY)
    check('Import of a good file asks first, saying what is replaced, then loads it', /Replace your saved game \(£777/.test(asked) && /£4,242/.test(asked) && after[0].includes('cash=4242') && after[1] === good, asked)
    await ctx.close()
  }
  fs.writeFileSync(path.join(dir, 'report.json'), JSON.stringify(report, null, 2))
  console.log(`${failed ? 'FAILED' : 'ok'}: ${report.checks.filter((c) => c.ok).length}/${report.checks.length} -> ${dir}`)
} else {
  console.log(fs.readFileSync(new URL(import.meta.url), 'utf8').split('\n').slice(1, 19).map((l) => l.replace(/^\/\/ ?/, '')).join('\n'))
}
await browser.close()
server.close()
process.exit(failed ? 1 : 0)
