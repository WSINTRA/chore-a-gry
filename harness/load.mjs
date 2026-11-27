#!/usr/bin/env node
// Start-up cost of the client: what it downloads before the game can be played, and how long
// that takes on a local server with nothing cached.
//
//   node load.mjs [--runs 3] [--pkg <folder>]
//
// --pkg serves another build in place of executor-wasm/pkg-webgpu, to compare an old build with
// the present one. Prints, per run, seconds to ready and megabytes by kind of file, and any line
// the client logs about its own loading.
import path from 'node:path'
import { serve } from './lib/serve.mjs'
import { launch, openGame } from './lib/browser.mjs'
import { options } from './lib/args.mjs'

const { flag } = options()
const runs = Number(flag('runs', 3))
const pkg = flag('pkg', null)

let sent = {}
const kindOf = (file) => {
  const ext = path.extname(file)
  return ext === '.wasm' ? 'wasm' : ext === '.ktx2' ? 'ktx2' : ext === '.png' ? (/_[nr]\.png$/.test(file) ? 'maps' : 'colour') : ext === '.hwm' || ext === '.z' ? 'meshes' : 'page'
}
const { server, base } = await serve({ mounts: pkg ? { '/pkg-webgpu/': pkg } : {}, music: 'file', onSend: (file, data) => { const k = kindOf(file); sent[k] = (sent[k] || 0) + data.length } })
const browser = await launch()
const times = []
for (let i = 0; i < runs; i++) {
  sent = {}
  const page = await (await browser.newContext()).newPage()
  const notes = []
  page.on('console', (m) => { if (/loaded in/.test(m.text())) notes.push(m.text().replace(/%c|color:[^;]*;?|font-weight:[^;]*;?/g, '').replace(/\s+/g, ' ').trim()) })
  const s = await openGame(page, base)
  times.push(s)
  const mb = (k) => ((sent[k] || 0) / 1e6).toFixed(1)
  const total = Object.values(sent).reduce((a, b) => a + b, 0) / 1e6
  console.log(`${s.toFixed(2)} s   ${total.toFixed(1)} MB: wasm ${mb('wasm')}, colour ${mb('colour')}, maps ${mb('maps')}, ktx2 ${mb('ktx2')}, meshes ${mb('meshes')}, page ${mb('page')}`)
  for (const n of notes) console.log('   ' + n)
  await page.close()
}
times.sort((a, b) => a - b)
console.log(`median ${times[Math.floor(times.length / 2)].toFixed(2)} s over ${runs} runs (webgpu)`)
await browser.close()
server.close()
