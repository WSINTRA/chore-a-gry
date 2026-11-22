#!/usr/bin/env node
// Start-up cost of a client: what it downloads before the game can be played, and how long
// that takes on a local server with nothing cached.
//
//   node load.mjs [--client webgpu|webgl] [--runs 3] [--pkg <folder>]
//
// --pkg serves another build in place of executor-wasm/pkg-webgpu (or pkg), to compare an old
// build with the present one. Prints, per run, seconds to ready and megabytes by kind of file,
// and any line the client logs about its own loading.
import http from 'node:http'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { chromium } from 'playwright'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const WEB = path.join(HERE, '..', 'executor-wasm')
const argv = process.argv.slice(2)
const opt = (name, d) => { const i = argv.indexOf('--' + name); return i >= 0 ? argv[i + 1] : d }
const client = opt('client', 'webgpu')
const runs = Number(opt('runs', 3))
const pkg = opt('pkg', null)
const pkgName = client === 'webgpu' ? '/pkg-webgpu/' : '/pkg/'
const MIME = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.png': 'image/png', '.json': 'application/json' }

let sent = {}
const server = http.createServer((req, res) => {
  const p = decodeURIComponent(new URL(req.url, 'http://x').pathname)
  const file = pkg && p.startsWith(pkgName) ? path.join(path.resolve(pkg), p.slice(pkgName.length)) : path.join(WEB, p === '/' ? 'index.html' : p)
  fs.readFile(file, (err, data) => {
    if (err) { res.writeHead(404); return res.end('not found') }
    const ext = path.extname(file)
    const kind = ext === '.wasm' ? 'wasm' : ext === '.png' ? (/_[nr]\.png$/.test(file) ? 'maps' : 'colour') : ext === '.hwm' || ext === '.z' ? 'meshes' : 'page'
    sent[kind] = (sent[kind] || 0) + data.length
    res.writeHead(200, { 'content-type': MIME[ext] || 'application/octet-stream', 'cache-control': 'no-store' })
    res.end(data)
  })
})
await new Promise((r) => server.listen(0, '127.0.0.1', r))
const browser = await chromium.launch({ args: ['--use-angle=metal', '--enable-gpu', '--ignore-gpu-blocklist', '--enable-unsafe-swiftshader', ...(client === 'webgpu' ? ['--enable-unsafe-webgpu', '--enable-features=WebGPU'] : [])] })
const times = []
for (let i = 0; i < runs; i++) {
  sent = {}
  const page = await (await browser.newContext()).newPage()
  const notes = []
  page.on('console', (m) => { if (/loaded in/.test(m.text())) notes.push(m.text().replace(/%c|color:[^;]*;?|font-weight:[^;]*;?/g, '').replace(/\s+/g, ' ').trim()) })
  const t0 = Date.now()
  await page.goto(`http://127.0.0.1:${server.address().port}/?auto=test&client=${client}`)
  await page.waitForFunction(() => window.__hwReady && window.__hwSnap, null, { timeout: 180000 })
  const s = (Date.now() - t0) / 1000
  times.push(s)
  const mb = (k) => ((sent[k] || 0) / 1e6).toFixed(1)
  const total = Object.values(sent).reduce((a, b) => a + b, 0) / 1e6
  console.log(`${s.toFixed(2)} s   ${total.toFixed(1)} MB: wasm ${mb('wasm')}, colour ${mb('colour')}, maps ${mb('maps')}, meshes ${mb('meshes')}, page ${mb('page')}`)
  for (const n of notes) console.log('   ' + n)
  await page.close()
}
times.sort((a, b) => a - b)
console.log(`median ${times[Math.floor(times.length / 2)].toFixed(2)} s over ${runs} runs (${client})`)
await browser.close()
server.close()
