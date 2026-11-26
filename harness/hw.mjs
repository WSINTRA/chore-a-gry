#!/usr/bin/env node
// Skelby play-test harness. See README.md in this folder.
//
//   node hw.mjs build [--no-test] [--iterate]
//                                          rebuild the WebAssembly (and run the core's tests);
//                                          --iterate (or CAG_ITERATE=1): the quicker `iterate` profile
//   node hw.mjs list                       list scenarios
//   node hw.mjs run <scenario...>          run scenario files from ./scenarios (or a path)
//   node hw.mjs do "<step>; <step>; ..."   run steps given on the command line
//   node hw.mjs serve [port]               serve the game for playing by hand
//
// Options for run/do: --size 1280x720  --name <out folder>  --headed
// (the game is the WebGPU client; runs write to out/webgpu/<scenario>/. `--client webgpu` is still
// taken, for old command lines; the WebGL client is retired)
import { chromium } from 'playwright'
import http from 'node:http'
import fs from 'node:fs'
import path from 'node:path'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const ROOT = path.resolve(HERE, '..')
// HW_WEB serves another copy of the page and builds (for timing an old build against a new one)
const WEB = process.env.HW_WEB || path.join(ROOT, 'executor-wasm')
const OUT = path.join(HERE, 'out')
const MIME = { '.html': 'text/html', '.js': 'text/javascript', '.mjs': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.png': 'image/png', '.json': 'application/json', '.registry': 'application/json', '.hwm': 'application/octet-stream', '.wav': 'audio/wav', '.ogg': 'audio/ogg', '.opus': 'audio/ogg', '.mp3': 'audio/mpeg', '.m4a': 'audio/mp4', '.flac': 'audio/flac' }

// ------------------------------------------------------------------ static server
function serve(port = 0) {
  const server = http.createServer((req, res) => {
    let p = decodeURIComponent(new URL(req.url, 'http://x').pathname)
    let file
    if (p.startsWith('/__out/')) file = path.join(OUT, p.slice(7))
    else file = path.join(WEB, p === '/' ? 'index.html' : p)
    if (!file.startsWith(OUT) && !file.startsWith(WEB)) { res.writeHead(403); return res.end() }
    // the car radio asks which of the author's tracks are here (assets/music is not in the repository)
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
      // parts of a file, so that audio can be joined part-way through
      const m = /^bytes=(\d*)-(\d*)$/.exec(req.headers.range || '')
      if (m && (m[1] || m[2]) && data.length) {
        let a = m[1] ? Number(m[1]) : Math.max(0, data.length - Number(m[2]))
        let b = m[1] && m[2] ? Math.min(Number(m[2]), data.length - 1) : data.length - 1
        if (a > b) { res.writeHead(416, { 'content-range': `bytes */${data.length}` }); return res.end() }
        res.writeHead(206, { ...head, 'content-range': `bytes ${a}-${b}/${data.length}` })
        return res.end(data.subarray(a, b + 1))
      }
      res.writeHead(200, head)
      res.end(data)
    })
  })
  return new Promise((resolve) => server.listen(port, '127.0.0.1', () => resolve({ server, port: server.address().port })))
}

// ------------------------------------------------------------------ build
// iterate: the client in cargo profile `iterate` (webgpu/Cargo.toml): quicker to rebuild after a
// core change, for looking at a change; frame rates and the shipped build come from `release`
function build(withTests, iterate) {
  const run = (cmd, args, cwd) => {
    console.log(`$ ${cmd} ${args.join(' ')}`)
    const r = spawnSync(cmd, args, { cwd, encoding: 'utf8' })
    const text = (r.stdout || '') + (r.stderr || '')
    const errors = text.split('\n').filter((l) => /^error|^test .* FAILED|panicked|test result: FAILED/.test(l))
    if (r.status !== 0) { console.log(text.split('\n').slice(-60).join('\n')); return false }
    if (errors.length) console.log(errors.join('\n'))
    return true
  }
  if (withTests && !run('cargo', ['test', '-p', 'chore_core', '--release'], ROOT)) return false
  // the client is its own cargo workspace (see README.md)
  if (!run('wasm-pack', ['build', '--target', 'web', ...(iterate ? ['--profile', 'iterate'] : ['--release']), '--out-dir', path.join(WEB, 'pkg-webgpu')], path.join(ROOT, 'webgpu'))) return false
  return true
}

// ------------------------------------------------------------------ scenario parsing
const PASS_THROUGH = new Set(['tp', 'face', 'look', 'speed', 'orbit', 'photo', 'lineup', 'cobs', 'spawn', 'ped', 'heat', 'knock', 'hp', 'cash', 'weapon', 'job', 'rep', 'own', 'progress', 'cartp', 'carhp', 'mount', 'traffic', 'bolt', 'goto', 'course', 'sheep', 'watch', 'time', 'cap', 'gfx', 'show', 'burn', 'aerial', 'place', 'story', 'street', 'placecam', 'act', 'rush', 'way', 'ignite', 'box', 'gang', 'prej', 'record', 'stealth', 'seed', 'busker', 'garden', 'strays', 'folkwalk', 'clocks', 'crossing'])

function parseSteps(text) {
  return text
    .split('\n')
    .flatMap((l) => l.replace(/#.*/, '').split(';'))
    .map((l) => l.trim())
    .filter(Boolean)
    .map((l) => { const [op, ...args] = l.split(/\s+/); return { op, args, raw: l } })
}

function findScenario(name) {
  for (const c of [name, path.join(HERE, 'scenarios', name), path.join(HERE, 'scenarios', name + '.hw')]) if (fs.existsSync(c) && fs.statSync(c).isFile()) return c
  throw new Error(`no scenario "${name}" (looked in ${path.join(HERE, 'scenarios')})`)
}

// a field the snapshot does not carry (a misspelt or renamed one, or one only there at times)
// never passes, whatever the operator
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
  throw new Error(`bad operator ${op}`)
}

// ------------------------------------------------------------------ runner
async function runScenario(browser, base, name, steps, size, client) {
  const rel = client === 'webgpu' ? `webgpu/${name}` : name
  const dir = path.join(OUT, rel)
  fs.rmSync(dir, { recursive: true, force: true })
  fs.mkdirSync(dir, { recursive: true })
  const page = await browser.newPage({ viewport: size })
  const report = { scenario: name, client, started: new Date().toISOString(), size, shots: [], states: [], checks: [], console: [], failed: false }
  page.on('console', (m) => { const t = m.text(); if (m.type() === 'error' || /panicked|RuntimeError/.test(t)) if (!/AudioContext|resources\.registry/.test(t)) report.console.push(t.slice(0, 400)) })
  page.on('pageerror', (e) => report.console.push('PAGEERROR ' + String(e).slice(0, 600)))

  const t0 = Date.now()
  await page.goto(`${base}/?auto=test&client=${client}${quality ? '&quality=' + quality : ''}`)
  await page.waitForFunction(() => window.__hwReady && window.__hwSnap, null, { timeout: 120000 })
  report.loadSeconds = (Date.now() - t0) / 1000

  const snap = () => page.evaluate(() => window.hwTest.snapshot())
  const call = (fn, ...a) => page.evaluate(([fn, a]) => window.hwTest[fn](...a), [fn, a])
  // timed steps count the game's clock (`App::clock`: 1/60 s a frame under ?auto=test, not
  // slowed by `speed`), so that a run does not depend on the frame rate; a game that has
  // stopped running fails the step after a while of real time
  const wait = async (secs) => { if (!(await call('after', secs))) throw new Error(`the game clock stopped (waiting ${secs} s)`) }
  // a snapshot taken a moment after this call (the game sends one every frame under ?auto=test)
  const freshSnap = async () => { await wait(0.3); return snap() }
  await wait(0.6)
  let n = 0
  const shot = async (label, clip) => {
    const file = `${String(++n).padStart(2, '0')}-${label}.png`
    await page.screenshot({ path: path.join(dir, file), clip })
    const s = await snap()
    report.shots.push({ file, label, state: s })
    console.log(`  shot ${file}  pos=(${s.x},${s.z}) heat=${s.heat} fps=${s.fps}`)
  }

  for (const st of steps) {
    const a = st.args
    try {
      switch (st.op) {
        case 'wait': await wait(Number(a[0])); break
        case 'key': await call(a[1] === 'up' ? 'up' : 'down', a[0]); break
        case 'hold': {
          const keys = a[0].split('+')
          for (const k of keys) await call('down', k)
          await wait(Number(a[1] ?? 1))
          for (const k of keys) await call('up', k)
          break
        }
        case 'tap': await call('tap', a[0]); await wait(0.12); break
        case 'fire': await call('down', 'fire'); await wait(Number(a[0] ?? 0.15)); await call('up', 'fire'); break
        case 'click': await call('down', 'fire'); await wait(0.12); await call('up', 'fire'); break
        case 'mouse': {
          // spread the movement over time like a hand would
          const [dx, dy, secs] = [Number(a[0]), Number(a[1] ?? 0), Number(a[2] ?? 0.4)]
          const k = Math.max(1, Math.round(secs * 30))
          for (let i = 0; i < k; i++) { await call('mouse', dx / k, dy / k); await wait(1 / 30) }
          break
        }
        case 'wheel': await call('wheel', Number(a[0] ?? 1)); break
        case 'release': await call('releaseAll'); break
        case 'reload': {
          // same browser context, so localStorage (saved progress) survives
          await page.reload()
          await page.waitForFunction(() => window.__hwReady && window.__hwSnap, null, { timeout: 120000 })
          await wait(0.6)
          break
        }
        case 'cmd': await call('cmd', a.join(' ')); await wait(0.08); break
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
        case 'expect': {
          const s = await freshSnap()
          const ok = compare(s[a[0]], a[1], a.slice(2).join(' '))
          report.checks.push({ check: st.raw, ok, actual: s[a[0]] })
          console.log(`  ${ok ? 'PASS' : 'FAIL'} ${st.raw}  (actual ${s[a[0]] === undefined ? 'missing: no such field in the snapshot' : JSON.stringify(s[a[0]])})`)
          if (!ok) report.failed = true
          break
        }
        case 'until': {
          // the timeout is in seconds of the game clock (default 15)
          const limit = (await call('clock')) + Number(a[3] ?? 15)
          let ok = false, s
          for (;;) {
            s = await snap(); ok = compare(s[a[0]], a[1], a[2])
            if (ok || (await call('clock')) >= limit) break
            // (the game sends a snapshot every frame under ?auto=test: look again next frame)
            await wait(1 / 60)
          }
          report.checks.push({ check: st.raw, ok, actual: s && s[a[0]] })
          console.log(`  ${ok ? 'PASS' : 'FAIL'} ${st.raw}  (actual ${s && s[a[0]] === undefined ? 'missing: no such field in the snapshot' : JSON.stringify(s && s[a[0]])})`)
          if (!ok) report.failed = true
          break
        }
        default:
          if (PASS_THROUGH.has(st.op)) { await call('cmd', st.raw); await wait(0.08) }
          else throw new Error(`unknown step "${st.op}"`)
      }
    } catch (e) {
      report.console.push(`STEP FAILED "${st.raw}": ${String(e).slice(0, 300)}`)
      report.failed = true
      break
    }
  }
  report.final = await snap()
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
  // frame rate over the run, for comparing the clients
  const fps = report.shots.map((s) => s.state && s.state.fps).filter((f) => typeof f === 'number')
  if (fps.length) report.fps = { mean: Math.round(fps.reduce((a, b) => a + b, 0) / fps.length), min: Math.min(...fps) }
  fs.writeFileSync(path.join(dir, 'report.json'), JSON.stringify(report, null, 2))
  await page.close()
  console.log(`${report.failed ? 'FAILED' : 'ok'}  ${name} [${client}${report.fps ? ` ${report.fps.mean} fps mean, ${report.fps.min} min` : ''}]: ${report.shots.length} shots, ${report.checks.filter((c) => c.ok).length}/${report.checks.length} checks, ${report.console.length} errors -> ${dir}`)
  for (const c of report.console) console.log('  ! ' + c)
  return report
}

// ------------------------------------------------------------------ CLI
const argv = process.argv.slice(2)
const flag = (name, dflt) => { const i = argv.indexOf('--' + name); if (i < 0) return dflt; const v = argv[i + 1]; argv.splice(i, 2); return v }
const has = (name) => { const i = argv.indexOf('--' + name); if (i < 0) return false; argv.splice(i, 1); return true }
const client = flag('client', process.env.HW_CLIENT || 'webgpu')
if (client !== 'webgpu') { console.error(`--client ${client}: the WebGL (Fyrox) client is retired; the game is the WebGPU client`); process.exit(2) }
// --quality low|high: the WebGPU client's quality setting (the page's ?quality=)
const quality = flag('quality', process.env.HW_QUALITY || '')
// --uncapped: let the browser draw as fast as it can, to measure what a frame costs
const uncapped = has('uncapped')
const [command, ...rest] = argv

if (command === 'build') {
  process.exit(build(!has('no-test'), has('iterate') || process.env.CAG_ITERATE === '1') ? 0 : 1)
} else if (command === 'list') {
  for (const f of fs.readdirSync(path.join(HERE, 'scenarios')).filter((f) => f.endsWith('.hw'))) {
    const first = fs.readFileSync(path.join(HERE, 'scenarios', f), 'utf8').split('\n')[0].replace(/^#\s*/, '')
    console.log(f.replace(/\.hw$/, '').padEnd(14) + first)
  }
} else if (command === 'serve') {
  const { port } = await serve(Number(rest[0] || 4173))
  console.log(`http://127.0.0.1:${port}  (ctrl-c to stop)`)
} else if (command === 'run' || command === 'do') {
  const headed = has('headed')
  const [w, h] = flag('size', '1280x720').split('x').map(Number)
  const outName = flag('name', null)
  const jobs = command === 'do' ? [{ name: outName || 'adhoc', steps: parseSteps(rest.join(' ')) }] : rest.map((s) => ({ name: path.basename(s).replace(/\.hw$/, ''), steps: parseSteps(fs.readFileSync(findScenario(s), 'utf8')) }))
  if (!jobs.length) { console.error('nothing to run'); process.exit(2) }
  const wasm = path.join('pkg-webgpu', 'chore_client_bg.wasm')
  if (!fs.existsSync(path.join(WEB, wasm))) { console.error(`no build found: run \`node hw.mjs build\` first`); process.exit(2) }
  const { server, port } = await serve()
  const browser = await chromium.launch({ headless: !headed, args: ['--use-angle=metal', '--enable-gpu', '--ignore-gpu-blocklist', '--enable-unsafe-swiftshader', '--enable-unsafe-webgpu', '--enable-features=WebGPU', ...(uncapped ? ['--disable-frame-rate-limit', '--disable-gpu-vsync'] : [])] })
  let failed = false
  for (const j of jobs) {
    console.log(`== ${j.name}`)
    const r = await runScenario(browser, `http://127.0.0.1:${port}`, j.name, j.steps, { width: w, height: h }, client)
    failed ||= r.failed
  }
  await browser.close()
  server.close()
  process.exit(failed ? 1 : 0)
} else {
  console.log(fs.readFileSync(fileURLToPath(import.meta.url), 'utf8').split('\n').slice(1, 11).map((l) => l.replace(/^\/\/ ?/, '')).join('\n'))
  process.exit(command ? 2 : 0)
}
