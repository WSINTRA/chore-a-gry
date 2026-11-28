#!/usr/bin/env node
// What the running time of day costs: he stands in one place in free play with the clock
// running, and every presented frame is recorded with what was written to the GPU in it
// (harness/tasks/playthrough/popping.md, P82: the air's 16 MB table uploaded again every few
// seconds as the mist followed the hour). Nothing loads while he stands, so any large write is
// the clock's doing.
//
//   node gpu/clockcost.mjs [--hour 21] [--secs 180] [--speed 1] [--stopped] [--fixed]
//                          [--place "the green"] [--pre "gfx ..."] [--quality low] [--pkg <dir>]
//                          [--tag name] [--check] [--capped] [--headed]
//   node gpu/clockcost.mjs --day --check     the regression check: a whole day and night
//
// --speed: times as fast as play (`clock <speed>`; 1 is play's own hour every two minutes);
// --stopped: the clock held, for comparison. The game steps by the wall clock as in play
// (--fixed: the harness's 1/60 s a frame).
// --day: fixed step, sixty times as fast, from 03:00 round to 03:00 (48 s of game time): every
// hour's light, mist and lamps pass, so anything the hour makes the client upload shows.
// --check: exit 1 if anything was written to the GPU a megabyte or more at a time three times or
// more (once or twice is a mesh or a texture seen for the first time; again and again is the clock).
// (Frames over 50 ms are reported and not judged: the build machine's other work makes some.)
// Writes out/gpu/clock/<tag>.json (every frame, the large writes, the writes by label).
//   CAG_SLOT=<yours> harness/remote.sh sh 'cd harness && node gpu/clockcost.mjs --day --check'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { HARNESS, serve } from '../lib/serve.mjs'
import { launch, openGame } from '../lib/browser.mjs'
import { options } from '../lib/args.mjs'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const { flag, has } = options()
const OUT = path.join(HARNESS, 'out/gpu/clock')
const DAY = has('day')
const HOUR = Number(flag('hour', DAY ? '3' : '21'))
const SECS = Number(flag('secs', DAY ? '48' : '180'))
const SPEED = Number(flag('speed', DAY ? '60' : '1'))
const STOPPED = has('stopped')
const FIXED = has('fixed') || DAY
const PLACE = flag('place', 'the green')
const PRE = flag('pre', '')
const QUALITY = flag('quality', '')
const PKG = flag('pkg', '')
const CHECK = has('check')
const TAG = flag('tag', DAY ? 'day' : `h${HOUR}-${STOPPED ? 'stopped' : 'x' + SPEED}${FIXED ? '-fixed' : ''}${QUALITY ? '-' + QUALITY : ''}`)

const r2 = (x) => Math.round(x * 100) / 100
const mean = (a) => (a.length ? a.reduce((x, y) => x + y, 0) / a.length : 0)
const q = (a, p) => { if (!a.length) return 0; const s = [...a].sort((x, y) => x - y); return s[Math.min(s.length - 1, Math.floor(p * s.length))] }

async function main() {
  fs.mkdirSync(OUT, { recursive: true })
  const { server, base } = await serve({ mounts: PKG ? { '/pkg-webgpu/': path.resolve(PKG) } : {}, music: 'none' })
  const browser = await launch({ headed: has('headed'), swiftshader: false, uncapped: !has('capped'), args: ['--enable-webgpu-developer-features'] })
  let failed = false
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 720 }, deviceScaleFactor: 1 })
    const errors = []
    page.on('console', (m) => { if (m.type() === 'error' || /panicked|RuntimeError|lost/i.test(m.text())) errors.push(m.text().slice(0, 300)) })
    page.on('pageerror', (e) => errors.push('PAGEERROR ' + String(e).slice(0, 300)))
    await page.addInitScript({ path: path.join(HERE, 'trace-page.js') })
    await openGame(page, base, { query: [FIXED ? '' : 'step=real', QUALITY ? 'quality=' + QUALITY : '', 'perf=1'].filter(Boolean).join('&') })
    const steps = async (text) => {
      for (const st of text.split(';').map((s) => s.trim()).filter(Boolean)) {
        if (!st.startsWith('wait ')) await page.evaluate((c) => window.hwTest.cmd(c), st)
        if (!(await page.evaluate((s) => window.hwTest.after(s, 60), st.startsWith('wait ') ? Number(st.slice(5)) : 0.08))) throw new Error(`the game stopped at "${st}"`)
      }
    }
    // in place, the hour set and everything round him loaded and seen before the count starts
    await steps(`${PRE ? PRE + ';' : ''} clock stop; time ${HOUR}; place ${PLACE}; wait 8; ${STOPPED ? 'clock stop' : 'clock ' + SPEED}; wait 2`)
    const hour0 = (await page.evaluate(() => window.hwTest.snapshot())).hour
    await page.evaluate(() => { window.hwTest.perf('reset'); window.__trace.start() })
    if (FIXED) { if (!(await page.evaluate((s) => window.hwTest.after(s, 20 * s + 60), SECS))) throw new Error('the game stopped') } else await page.waitForTimeout(SECS * 1000)
    const frames = await page.evaluate(() => { window.__trace.stop(); return window.__trace.take() })
    const big = await page.evaluate(() => window.__trace.big)
    const census = await page.evaluate(() => window.__trace.census(30))
    const overlay = await page.evaluate(() => window.hwTest.perfLog())
    const snap = await page.evaluate(() => window.hwTest.snapshot())
    await page.screenshot({ path: path.join(OUT, `${TAG}.png`) })

    const ms = frames.map((f) => f.next)
    const total = ms.reduce((a, b) => a + b, 0)
    const worst1 = [...ms].sort((a, b) => b - a).slice(0, Math.max(1, Math.floor(ms.length / 100)))
    const slow = frames.filter((f) => f.next > 50)
    const heavy = (f) => f.upKB + f.texKB >= 1024
    const byKey = {}
    for (const b of big) { const e = (byKey[b.k] ||= { n: 0, mb: 0, at: [] }); e.n++; e.mb += b.mb; e.at.push(b.t) }
    const gaps = (at) => at.slice(1).map((t, i) => (t - at[i]) / 1000)
    const summary = {
      tag: TAG, place: PLACE, fixed: FIXED, quality: QUALITY || 'high', clock: STOPPED ? 'stopped' : `x${SPEED}`, hours: [r2(hour0), r2(snap.hour)],
      frames: ms.length, secs: r2(total / 1000), ms: { p50: r2(q(ms, 0.5)), p99: r2(q(ms, 0.99)), max: r2(Math.max(0, ...ms)) }, lowFps1pc: r2(1000 / mean(worst1)),
      over50: slow.length, over50WithUpload: slow.filter(heavy).length, over100: frames.filter((f) => f.next > 100).length,
      uploadMB: r2(frames.reduce((a, f) => a + f.upKB + f.texKB, 0) / 1024), uploadKBp50: r2(q(frames.map((f) => f.upKB + f.texKB), 0.5)),
      bigWrites: big.length,
      bigByKey: Object.entries(byKey).map(([k, e]) => ({ k, n: e.n, mb: r2(e.mb), each: r2(e.mb / e.n), everySecs: r2(q(gaps(e.at), 0.5)) })),
    }
    fs.writeFileSync(path.join(OUT, `${TAG}.json`), JSON.stringify({ summary, when: new Date().toISOString(), errors, big, census, overlay, frames }))
    console.log(`${TAG}: ${PLACE}, clock ${summary.clock}, ${summary.hours[0]} h to ${summary.hours[1]} h; ${summary.frames} frames in ${summary.secs} s; ms p50 ${summary.ms.p50} p99 ${summary.ms.p99} max ${summary.ms.max}; 1% low ${summary.lowFps1pc} fps`)
    console.log(`  frames over 50 ms: ${summary.over50} (${summary.over50WithUpload} of them with a megabyte or more written in the frame), over 100 ms: ${summary.over100}`)
    console.log(`  written to the GPU: ${summary.uploadMB} MB in all, ${summary.uploadKBp50} KB a frame at the median; single writes of a megabyte or more: ${summary.bigWrites}`)
    for (const e of summary.bigByKey) console.log(`    ${e.n} x ${e.each} MB, one every ${e.everySecs} s: ${e.k}`)
    const by = {}
    for (const h of overlay) for (const w of h.why.split(' + ')) { const k = w.replace(/[\d.]+/g, '#'); by[k] = (by[k] || 0) + 1 }
    console.log(`  the overlay's causes of its ${overlay.length} frames over 50 ms: ${Object.entries(by).sort((a, b) => b[1] - a[1]).map(([k, n]) => `${n}x ${k}`).join('; ') || 'none'}`)
    console.log(`  writes by label (MB/s): ${census.writes.slice(0, 8).map((e) => `${r2(e.bytes / 1048576 / Math.max(1, summary.secs))} ${e.k}`).join('; ')}`)
    console.log(`-> ${path.join(OUT, TAG + '.json')} and .png (${errors.length} page errors${errors.length ? ': ' + errors.slice(0, 2).join(' | ') : ''})`)
    if (CHECK) {
      const again = summary.bigByKey.filter((e) => e.n >= 3)
      failed = again.length > 0 || errors.length > 0
      console.log(failed ? `FAILED: written again and again while he stood still with the clock running: ${again.map((e) => `${e.n} x ${e.each} MB ${e.k}`).join('; ') || 'nothing'}${errors.length ? `; ${errors.length} page errors` : ''}` : 'ok: nothing of a megabyte or more written to the GPU again and again with the clock running')
    }
  } finally {
    await browser.close()
    server.close()
  }
  if (failed) process.exit(1)
}
main().catch((e) => { console.error(e); process.exit(1) })
