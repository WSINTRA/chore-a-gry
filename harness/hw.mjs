#!/usr/bin/env node
// Skelby play-test harness. See README.md in this folder.
//
//   node hw.mjs build [--no-test] [--iterate]
//                                          rebuild the WebAssembly (and run the core's tests);
//                                          --iterate (or CAG_ITERATE=1): the quicker `iterate` profile
//   node hw.mjs test                       the core's tests (both crates, their binaries at once)
//   node hw.mjs list                       list scenarios
//   node hw.mjs run <scenario...>          run scenario files from ./scenarios (or a path)
//   node hw.mjs do "<step>; <step>; ..."   run steps given on the command line
//   node hw.mjs serve [port]               serve the game for playing by hand
//
// Options for run/do: --size 1280x720  --name <out folder>  --headed  --browser firefox|webkit
// --film (a video of the run, on the wall clock: out/webgpu/<scenario>/run.mp4, made with ffmpeg)
// --query <params> (more of the page's address: `--query react=0` runs with a rule off; a
// scenario says its own with `#@ query`, and a run's is added to it)
// --device <Playwright device name> (a phone or tablet emulated: its screen, pixel ratio, touch and
// user agent; a scenario says it with `#@ device Pixel 7`; `size` steps still resize the window)
// (the game is the WebGPU client; runs write to out/webgpu/<scenario>/. `--client webgpu` is still
// taken, for old command lines; the WebGL client is retired)
// The server, the browser, the steps and the snapshot are lib/serve.mjs, browser.mjs, steps.mjs
// and snap.mjs, shared with the other runners.
import fs from 'node:fs'
import path from 'node:path'
import { spawn, spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { HARNESS, ROOT, WEB as PAGE, needBuild, serve } from './lib/serve.mjs'
import { launch, onErrors, openGame, screencast, waitReady } from './lib/browser.mjs'
import { compare, findScenario, inputStep, parseSteps } from './lib/steps.mjs'
import { game } from './lib/snap.mjs'
import { options } from './lib/args.mjs'

// HW_WEB serves another copy of the page and builds (for timing an old build against a new one)
const WEB = process.env.HW_WEB || PAGE
const OUT = path.join(HARNESS, 'out')

// ------------------------------------------------------------------ build
// iterate: the client in cargo profile `iterate` (webgpu/Cargo.toml): quicker to rebuild after a
// core change, for looking at a change; frame rates and the shipped build come from `release`
const errorLines = (text) => text.split('\n').filter((l) => /^error|^test .* FAILED|panicked|test result: FAILED/.test(l))
const run = (cmd, args, cwd) => {
  console.log(`$ ${cmd} ${args.join(' ')}`)
  const r = spawnSync(cmd, args, { cwd, encoding: 'utf8', maxBuffer: 1 << 28 })
  const text = (r.stdout || '') + (r.stderr || '')
  if (r.status !== 0) { console.log(text.split('\n').slice(-60).join('\n')); return false }
  const errors = errorLines(text)
  if (errors.length) console.log(errors.join('\n'))
  return true
}

// The core's tests: both crates (chore_map, chore_core) built by one cargo run, then their two
// test binaries run at the same time (`cargo test --workspace` runs them one after the other:
// 116 s against 74 s when the core was one crate).
async function coreTests() {
  console.log('$ cargo test --workspace --release (the two test binaries at once)')
  const b = spawnSync('cargo', ['test', '--workspace', '--release', '--no-run', '--message-format=json'], { cwd: ROOT, encoding: 'utf8', maxBuffer: 1 << 28 })
  if (b.status !== 0) { console.log(((b.stderr || '') + (b.stdout || '')).split('\n').slice(-60).join('\n')); return false }
  const bins = b.stdout.split('\n').filter((l) => l.startsWith('{')).map((l) => JSON.parse(l))
    .filter((m) => m.reason === 'compiler-artifact' && m.executable && m.profile.test)
  // (each in its crate's folder, as cargo runs it)
  const results = await Promise.all(bins.map(({ executable: bin, manifest_path: manifest }) => new Promise((resolve) => {
    const p = spawn(bin, [], { cwd: path.dirname(manifest) })
    let text = ''
    p.stdout.on('data', (d) => { text += d })
    p.stderr.on('data', (d) => { text += d })
    p.on('close', (code) => resolve({ bin, code, text }))
  })))
  let ok = true
  for (const r of results) {
    const summary = r.text.split('\n').filter((l) => l.startsWith('test result:'))
    console.log(`${path.basename(r.bin)}: ${summary.join(' ') || 'no result'}`)
    if (r.code !== 0) { ok = false; console.log(errorLines(r.text).join('\n') || r.text.split('\n').slice(-60).join('\n')) }
  }
  return ok
}

async function build(withTests, iterate) {
  if (withTests && !(await coreTests())) return false
  // the client is its own cargo workspace (see README.md)
  if (!run('wasm-pack', ['build', '--target', 'web', ...(iterate ? ['--profile', 'iterate'] : ['--release']), '--out-dir', path.join(WEB, 'pkg-webgpu')], path.join(ROOT, 'webgpu'))) return false
  stampVersion()
  return true
}

// The build's version, which the page shows (executor-wasm/beta.js): pkg-webgpu/version.json with
// the beta's number from executor-wasm/config.js and the commit and its date from git, or, where
// there is no git (the build machine's copy), from CAG_GIT ("<hash> <date> [dirty]", which
// harness/remote.sh passes). `dirty`: built with changes not yet committed.
function stampVersion() {
  const config = fs.readFileSync(path.join(PAGE, 'config.js'), 'utf8')
  const beta = Number((/export const BETA = (\d+)/.exec(config) || [])[1] || 0)
  // (the dev menu on for everyone: fine for a local build, never for one handed out)
  if (/export const DEV = true/.test(config)) console.log('WARNING: DEV is on in executor-wasm/config.js: every player of this build gets the dev menu. Do not hand it out.')
  const git = (...args) => { const r = spawnSync('git', args, { cwd: ROOT, encoding: 'utf8' }); return r.status === 0 ? r.stdout.trim() : null }
  let [hash, date, dirty] = ['unknown', '', false]
  const head = git('rev-parse', '--short', 'HEAD')
  if (head) [hash, date, dirty] = [head, git('log', '-1', '--format=%cs'), !!git('status', '--porcelain', '--untracked-files=no')]
  else if (process.env.CAG_GIT) { const [h, d, x] = process.env.CAG_GIT.split(' '); [hash, date, dirty] = [h || 'unknown', d || '', x === 'dirty'] }
  const v = { beta, hash, date, dirty, built: new Date().toISOString().slice(0, 16).replace('T', ' ') + ' UTC' }
  fs.writeFileSync(path.join(WEB, 'pkg-webgpu', 'version.json'), JSON.stringify(v) + '\n')
  console.log(`version: Beta ${beta} · ${hash}${dirty ? '+' : ''} · ${date}`)
}

// ------------------------------------------------------------------ runner
// `query`: more of the page's address (a scenario's `#@ query dev=1` line, or --query)
// `device`: a Playwright device to emulate (a scenario's `#@ device Pixel 7` line, or --device)
async function runScenario(browser, base, name, steps, size, query = '', device = '') {
  const rel = browserName === 'chromium' ? `webgpu/${name}` : `webgpu-${browserName}/${name}`
  const dir = path.join(OUT, rel)
  fs.rmSync(dir, { recursive: true, force: true })
  fs.mkdirSync(dir, { recursive: true })
  let context = null
  if (device) {
    const { devices } = await import('playwright')
    const d = devices[device]
    if (!d) throw new Error(`no Playwright device "${device}"`)
    const { defaultBrowserType, ...opts } = d
    context = await browser.newContext(opts)
  }
  const page = context ? await context.newPage() : await browser.newPage({ viewport: size })
  // --film: the voice takes the game plays, with the wall time, for run.mp4's sound track
  if (film) await page.addInitScript(() => {
    window.__voices = []
    let h
    Object.defineProperty(window, 'hw', { configurable: true, get() { return h }, set(v) {
      if (v && typeof v.voice === 'function') { const f = v.voice; v.voice = (t) => { window.__voices.push([Date.now(), String(t)]); return f(t) } }
      h = v
    } })
  })
  const report = { scenario: name, client: 'webgpu', browser: browserName, started: new Date().toISOString(), size: context ? page.viewportSize() : size, device: device || undefined, shots: [], states: [], checks: [], console: [], failed: false }
  onErrors(page, (t) => report.console.push(t.slice(0, 400)), (e) => report.console.push('PAGEERROR ' + e.slice(0, 600)))

  // `page stub telemetry [down]` anywhere in the run: the stand-in is there before the page opens
  const statsStub = steps.find((st) => st.op === 'page' && st.args[0] === 'stub' && st.args[1] === 'telemetry')
  if (statsStub) {
    report.telemetry = []
    const down = statsStub.args[2] === 'down'
    await page.route(/\/api\/beacon$/, (route) => {
      try { report.telemetry.push(JSON.parse(route.request().postData() || '')) } catch (e) { report.telemetry.push({ unreadable: true }) }
      return route.fulfill({ status: down ? 503 : 204, body: '' })
    })
  }
  report.loadSeconds = await openGame(page, base, { query: [quality ? 'quality=' + quality : '', query].filter(Boolean).join('&'), timeout: 120000 })

  const g = game(page)
  const { snap, call, wait } = g
  const commands = await g.commands()
  // a snapshot taken a moment after this call (the game sends one every frame under ?auto=test)
  const freshSnap = async () => { await wait(0.3); return snap() }
  await wait(0.6)
  // --film: every painted frame from here to the end, for run.mp4
  const reel = film ? await screencast(page, fs.mkdtempSync(path.join(dir, 'reel-')), size) : null
  if (reel) await reel.start()
  let n = 0
  const shot = async (label, clip) => {
    const file = `${String(++n).padStart(2, '0')}-${label}.png`
    await page.screenshot({ path: path.join(dir, file), clip })
    const s = await snap()
    report.shots.push({ file, label, state: s })
    console.log(`  shot ${file}  pos=(${s.x},${s.z}) heat=${s.heat} fps=${s.fps}`)
  }
  const check = (st, ok, s) => {
    const a = st.args
    report.checks.push({ check: st.raw, ok, actual: s && s[a[0]] })
    console.log(`  ${ok ? 'PASS' : 'FAIL'} ${st.raw}  (actual ${s && s[a[0]] === undefined ? 'missing: no such field in the snapshot' : JSON.stringify(s && s[a[0]])})`)
    if (!ok) report.failed = true
  }

  // (true once `page leave` has left the game's page)
  let left = false
  // `if <field> <op> <value>` ... [`else` ...] `end`: the steps between run only if the snapshot
  // says so then (each entry: this block skipped, and whether it is only because an outer one is)
  const blocks = []
  for (const st of steps) {
    const a = st.args
    const skipping = blocks.some((b) => b.skip)
    if (st.op === 'if') {
      if (skipping) { blocks.push({ skip: true, outer: true }); continue }
      const s = await freshSnap()
      const ok = compare(s[a[0]], a[1], a.slice(2).join(' '))
      console.log(`  if ${a.join(' ')}: ${ok ? 'yes' : 'no'}  (actual ${JSON.stringify(s[a[0]])})`)
      blocks.push({ skip: !ok, outer: false })
      continue
    }
    if (st.op === 'else' || st.op === 'end') {
      const b = blocks.pop()
      if (!b) { report.console.push(`STEP FAILED "${st.raw}": no if open`); report.failed = true; break }
      if (st.op === 'else') blocks.push({ skip: b.outer || !b.skip, outer: b.outer })
      continue
    }
    if (skipping) continue
    try {
      if (await inputStep(g, st)) continue
      switch (st.op) {
        case 'wheel': await call('wheel', Number(a[0] ?? 1)); break
        case 'reload': {
          // same browser context, so localStorage (saved progress) survives
          await page.reload()
          await waitReady(page, 120000)
          await wait(0.6)
          break
        }
        case 'cmd': await g.cmd(a.join(' ')); break
        // the page as a person uses it: a real key, a click on an element, the game up again
        // after the page reloaded itself (the dev menu: `page key F9`); text typed where the
        // focus is, and a stand-in for the feedback service (`page stub feedback`: its health
        // and its POST answer as tools/feedback does, the posts kept in the report)
        case 'page': {
          if (a[0] === 'key') { await page.keyboard.press(a[1]); await wait(0.15) }
          // (a click may reload the page: no game clock is asked for until `page ready`)
          else if (a[0] === 'click') { await page.click(st.raw.replace(/^page\s+click\s+/, ''), { timeout: 5000 }); await page.waitForTimeout(250) }
          else if (a[0] === 'ready') { await page.waitForLoadState('load'); await waitReady(page, 120000); await wait(0.6) }
          // (real time, not the game's: the game may be held, as it is while the feedback form is open)
          else if (a[0] === 'type') { await page.keyboard.type(st.raw.replace(/^page\s+type\s+/, ''), { delay: 15 }); await page.waitForTimeout(250) }
          // the anonymous stats: a stand-in for the site's /api/beacon (`page stub telemetry`: 204,
          // `down`: 503 every time), the bodies kept in the report; a batch now (`page stats
          // flush`, not waiting 30 s); the page left for a blank one, as a player closing the tab
          // (`page leave`: its last beacon goes; no step that asks the game can follow); the page
          // hidden and shown again, as a player switching tabs or apps (`page hide`, `page show`:
          // the document says hidden and its visibilitychange is fired; the browser keeps drawing)
          // (put in before the page was opened: its first beacons go while it loads)
          else if (a[0] === 'stub' && a[1] === 'telemetry') { /* done above */ }
          else if (a[0] === 'stats' && a[1] === 'flush') { await page.evaluate(() => window.__cagStats && window.__cagStats.flush()); await page.waitForTimeout(300) }
          else if (a[0] === 'hide' || a[0] === 'show') {
            await page.evaluate((hidden) => {
              if (hidden) { Object.defineProperty(document, 'visibilityState', { value: 'hidden', configurable: true }); Object.defineProperty(document, 'hidden', { value: true, configurable: true }) } else { delete document.visibilityState; delete document.hidden }
              document.dispatchEvent(new Event('visibilitychange', { bubbles: true }))
            }, a[0] === 'hide')
            await page.waitForTimeout(300)
          }
          else if (a[0] === 'leave') { report.left = await snap(); await page.goto('about:blank'); await page.waitForTimeout(1500); left = true }
          else if (a[0] === 'stub' && a[1] === 'feedback') {
            report.feedback = []
            await page.route(/\/api\/feedback(\/health)?$/, (route) => {
              const q = route.request()
              const json = (status, body) => route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) })
              if (/\/health$/.test(q.url())) return json(200, { ok: true })
              if (q.method() !== 'POST') return json(405, { ok: false, error: 'method not allowed' })
              let body = null
              try { body = JSON.parse(q.postData() || '') } catch (e) { return json(400, { ok: false, error: 'not JSON' }) }
              report.feedback.push(body)
              return json(201, { ok: true })
            })
          }
          else throw new Error(`page ${a[0]}: key <code>, click <selector>, ready, type <text>, stub feedback, stub telemetry [down], stats flush, hide, show or leave`)
          break
        }
        case 'radio': await call('radio', a[0], a[1]); await page.waitForTimeout(150); break
        case 'layout': await call('layout', a[0] ?? 'off'); await page.waitForTimeout(150); break
        case 'size': await page.setViewportSize({ width: Number(a[0]), height: Number(a[1]) }); await page.waitForTimeout(400); break
        case 'map': await call('map', a[0] ?? 'small'); await page.waitForTimeout(250); break
        case 'hud': await page.evaluate((on) => { for (const id of ['hud']) document.getElementById(id).style.visibility = on ? 'visible' : 'hidden' }, a[0] !== 'off'); break
        case 'shot': await shot(a[0] || 'shot', a.length >= 5 ? { x: +a[1], y: +a[2], width: +a[3], height: +a[4] } : undefined); break
        case 'burst': {
          const [label, count, gap] = [a[0] || 'burst', Number(a[1] ?? 6), Number(a[2] ?? 0.15)]
          const clip = a.length >= 7 ? { x: +a[3], y: +a[4], width: +a[5], height: +a[6] } : undefined
          for (let i = 0; i < count; i++) { await shot(`${label}${i + 1}`, clip); await wait(gap) }
          break
        }
        case 'state': { const s = await freshSnap(); report.states.push({ label: a.join(' ') || `state${report.states.length + 1}`, state: s }); console.log('  state', JSON.stringify(s)); break }
        case 'expect': { const s = await freshSnap(); check(st, compare(s[a[0]], a[1], a.slice(2).join(' ')), s); break }
        case 'until': {
          // the timeout is in seconds of the game clock (default 15)
          // (`... or <field> <op> <value>`: either ends the wait; only the first passes the check)
          const or = a[4] === 'or' ? a.slice(5, 8) : null
          const { ok, s } = await g.until((s) => compare(s[a[0]], a[1], a[2]) || (or && compare(s[or[0]], or[1], or[2])), Number(a[3] ?? 15))
          if (or && !compare(s[a[0]], a[1], a[2]) && compare(s[or[0]], or[1], or[2])) { console.log(`  ${st.raw}: ended by ${or.join(' ')}  (actual ${JSON.stringify(s[or[0]])})`); break }
          check(st, ok, s)
          break
        }
        default:
          if (commands.has(st.op)) await g.cmd(st.raw)
          else throw new Error(`unknown step "${st.op}"`)
      }
    } catch (e) {
      report.console.push(`STEP FAILED "${st.raw}": ${String(e).slice(0, 300)}`)
      report.failed = true
      break
    }
  }
  report.final = left ? report.left : await snap()
  if (report.console.length) report.failed = true

  // contact sheet: every shot on one page, so a reviewer can take in a run with a single image
  if (report.shots.length > 1) {
    const cols = report.shots.length <= 4 ? 2 : 3
    const w = Math.floor(1920 / cols)
    const cells = report.shots.map((s) => `<figure><img src="/__out/${rel}/${s.file}"><figcaption>${s.file}</figcaption></figure>`).join('')
    try {
      fs.writeFileSync(path.join(dir, 'contact.html'), `<!doctype html><style>body{margin:0;background:#111;display:grid;grid-template-columns:repeat(${cols},${w}px)}figure{margin:0;position:relative}img{width:${w}px;display:block}figcaption{position:absolute;left:6px;top:4px;font:bold 15px monospace;color:#fff;text-shadow:0 0 4px #000,0 0 4px #000}</style>${cells}`)
      const sheet = await browser.newPage({ viewport: { width: cols * w, height: 1080 } })
      await sheet.goto(`${base}/__out/${rel}/contact.html`, { waitUntil: 'load' })
      await sheet.screenshot({ path: path.join(dir, 'contact.png'), fullPage: true })
      await sheet.close()
    } catch (e) { report.console.push('contact sheet failed: ' + String(e).slice(0, 200)) }
    report.contact = 'contact.png'
  }
  // frame rate over the run
  const fps = report.shots.map((s) => s.state && s.state.fps).filter((f) => typeof f === 'number')
  if (fps.length) report.fps = { mean: Math.round(fps.reduce((a, b) => a + b, 0) / fps.length), min: Math.min(...fps) }
  if (reel) {
    await reel.stop()
    await reel.done()
    const voices = await page.evaluate(() => window.__voices || []).catch(() => [])
    try { report.film = filmOf(dir, reel.frames, voices) } catch (e) { report.console.push('film failed: ' + String(e).slice(0, 300)) }
  }
  fs.writeFileSync(path.join(dir, 'report.json'), JSON.stringify(report, null, 2))
  await page.close()
  if (context) await context.close()
  console.log(`${report.failed ? 'FAILED' : 'ok'}  ${name} [webgpu${browserName === 'chromium' ? '' : ' ' + browserName}${report.fps ? ` ${report.fps.mean} fps mean, ${report.fps.min} min` : ''}]: ${report.shots.length} shots, ${report.checks.filter((c) => c.ok).length}/${report.checks.length} checks, ${report.console.length} errors -> ${dir}`)
  for (const c of report.console) console.log('  ! ' + c)
  return report
}

// A run's frames as run.mp4: each frame held until the next was painted (the wall clock), then
// the frames are deleted.
function filmOf(dir, frames, voices = []) {
  if (frames.length < 2) throw new Error('no frames')
  const list = frames.map((f, i) => `file '${f.file}'\nduration ${(Math.max(1, (frames[i + 1] || f).wall - f.wall) / 1000).toFixed(4)}`)
  list.push(`file '${frames[frames.length - 1].file}'`)
  const txt = path.join(path.dirname(frames[0].file), 'list.txt')
  fs.writeFileSync(txt, list.join('\n'))
  const out = path.join(dir, 'run.mp4')
  // the takes the game played (voice/manifest.json names their files), each at its moment
  let man = {}
  try { man = JSON.parse(fs.readFileSync(path.join(ROOT, 'voice', 'manifest.json'), 'utf8')).takes || {} } catch (e) {}
  const takes = voices.map(([wall, t]) => ({ at: Math.max(0, wall - frames[0].wall), file: man[t] && path.join(ROOT, 'voice', 'takes', man[t]) })).filter((v) => v.file && fs.existsSync(v.file))
  const args = ['-y', '-loglevel', 'error', '-f', 'concat', '-safe', '0', '-i', txt]
  for (const v of takes) args.push('-i', v.file)
  args.push('-vf', 'fps=30,scale=trunc(iw/2)*2:trunc(ih/2)*2')
  if (takes.length) {
    const f = takes.map((v, i) => `[${i + 1}:a]adelay=${Math.round(v.at)}:all=1[a${i}]`).join(';') + ';' + takes.map((_, i) => `[a${i}]`).join('') + `amix=inputs=${takes.length}:normalize=0,apad[a]`
    args.push('-filter_complex', f, '-map', '0:v', '-map', '[a]', '-c:a', 'aac', '-b:a', '160k', '-shortest')
  }
  args.push('-c:v', 'libx264', '-crf', '22', '-pix_fmt', 'yuv420p', '-movflags', '+faststart', out)
  const r = spawnSync('ffmpeg', args, { encoding: 'utf8' })
  fs.rmSync(path.dirname(frames[0].file), { recursive: true, force: true })
  if (r.status !== 0) throw new Error((r.stderr || 'ffmpeg failed').slice(-300))
  return 'run.mp4'
}

// ------------------------------------------------------------------ CLI
const { argv, flag, has } = options()
// --film: a video of each run (run.mp4 beside its shots)
const film = has('film')
// --quality low|high: the WebGPU client's quality setting (the page's ?quality=)
const quality = flag('quality', process.env.HW_QUALITY || '')
// --uncapped: let the browser draw as fast as it can, to measure what a frame costs
const uncapped = has('uncapped')
// --browser chromium|firefox|webkit (or HW_BROWSER): which browser runs it; not Chromium's runs
// write to out/webgpu-<browser>/
const browserName = flag('browser', process.env.HW_BROWSER || 'chromium')
// (read before the rest of the words are taken as scenarios)
const headed = has('headed')
const [w, h] = flag('size', '1280x720').split('x').map(Number)
const outName = flag('name', null)
// --device <Playwright device name>: a phone or tablet emulated (else a scenario's `#@ device`)
const device = flag('device', '')
// --query <params>: more of the page's address (added to a scenario's own `#@ query`)
const query = flag('query', '')
const [command, ...rest] = argv
// HW_BEACON (a URL): the page's /api/beacon passed on there, as nginx does on the site (the
// sentinalysis daemon: harness/integration/telemetry.sh); HW_HOST (localhost) and HW_PORT: where
// the page is opened, for a daemon that checks its origin; HW_HUMAN=1: the browser does not say it
// is automated (navigator.webdriver false, a desktop Chrome user agent), so that the daemon's
// bot filter takes its stats for a person's. All three for that test only.
const human = process.env.HW_HUMAN === '1'
const server = (port) => serve({ port: port ?? Number(process.env.HW_PORT || 0), web: WEB, mounts: { '/__out/': OUT }, beacon: process.env.HW_BEACON || '', host: process.env.HW_HOST || '127.0.0.1' })
// a desktop Chrome's user agent (headless Chromium says "HeadlessChrome"), given to the whole
// browser: a page's own override is not on the beacon the browser sends after the page has gone
const HUMAN_UA = 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36'

if (command === 'build') {
  process.exit((await build(!has('no-test'), has('iterate') || process.env.CAG_ITERATE === '1')) ? 0 : 1)
} else if (command === 'test') {
  process.exit((await coreTests()) ? 0 : 1)
} else if (command === 'list') {
  for (const f of fs.readdirSync(path.join(HARNESS, 'scenarios')).filter((f) => f.endsWith('.hw'))) {
    const first = fs.readFileSync(path.join(HARNESS, 'scenarios', f), 'utf8').split('\n')[0].replace(/^#\s*/, '')
    console.log(f.replace(/\.hw$/, '').padEnd(14) + first)
  }
} else if (command === 'serve') {
  const { port } = await server(Number(rest[0] || 4173))
  console.log(`http://127.0.0.1:${port}  (ctrl-c to stop)`)
} else if (command === 'run' || command === 'do') {
  // (a scenario's `#@ query <params>` line opens the page with them)
  const queryOf = (text) => text.split('\n').map((l) => /^#@ query (.+)$/.exec(l.trim())).filter(Boolean).map((m) => m[1].trim()).join('&')
  // (and its `#@ device <name>` line, a phone or tablet to emulate)
  const deviceOf = (text) => ((/^#@ device (.+)$/m.exec(text) || [])[1] || '').trim()
  const jobs = command === 'do' ? [{ name: outName || 'adhoc', steps: parseSteps(rest.join(' ')), query, device }] : rest.map((s) => { const text = fs.readFileSync(findScenario(s), 'utf8'); return { name: path.basename(s).replace(/\.hw$/, ''), steps: parseSteps(text), query: [queryOf(text), query].filter(Boolean).join('&'), device: device || deviceOf(text) } })
  if (!jobs.length) { console.error('nothing to run'); process.exit(2) }
  needBuild(WEB)
  const { server: srv, base } = await server()
  const browser = await launch({ headed, uncapped, browser: browserName, ...(human ? { args: ['--disable-blink-features=AutomationControlled', `--user-agent=${HUMAN_UA}`] } : {}) })
  let failed = false
  for (const j of jobs) {
    console.log(`== ${j.name}`)
    const r = await runScenario(browser, base, j.name, j.steps, { width: w, height: h }, j.query, j.device)
    failed ||= r.failed
  }
  await browser.close()
  srv.close()
  process.exit(failed ? 1 : 0)
} else {
  console.log(fs.readFileSync(fileURLToPath(import.meta.url), 'utf8').split('\n').slice(1, 11).map((l) => l.replace(/^\/\/ ?/, '')).join('\n'))
  process.exit(command ? 2 : 0)
}
