#!/usr/bin/env node
// How light the picture is through dusk and dawn: from a fixed camera, a shot every quarter of
// an hour from 19:00 to 24:00 and from 03:00 to 07:00, and the mean brightness of each
// (harness/tasks/playthrough/light.md, P74: dusk was darker than the night after it).
//
//   node gpu/daylight.mjs [--check] [--tag name] [--view p74|green|lane[,..]] [--step 0.25]
//                         [--span evening|morning] [--pre "gfx ..."] [--pkg <dir>]
//
// Brightness is the mean of the shot's pixels as the screen shows them (0 black to 255 white,
// Rec. 709 weights): of the whole picture, of its top third (the sky) and of its lower half (the
// ground). Prints a table for each view and writes out/gpu/daylight/<tag>/: the shots
// (<view>-HHMM.jpg), `light.json` and `sheet.html` (the shots side by side under their numbers).
// --check: exit 1 unless, in every view, the picture never gets lighter as the evening goes on
// and never darker as the morning comes (no dip and rise: more than `TOL` above the darkest
// shot before it), and 21:00 is still lighter than the night (dusk light: `DUSK` times 23:30).
//   CAG_SLOT=<yours> harness/remote.sh sh 'cd harness && node gpu/daylight.mjs --check'
import fs from 'node:fs'
import path from 'node:path'
import { HARNESS, serve } from '../lib/serve.mjs'
import { launch, openGame } from '../lib/browser.mjs'
import { options } from '../lib/args.mjs'

const { flag, has } = options()
const CHECK = has('check')
const TAG = flag('tag', 'now')
const STEP = Number(flag('step', '0.25'))
const PRE = flag('pre', '')
const PKG = flag('pkg', '')
const OUT = path.join(HARNESS, 'out/gpu/daylight', TAG)
/// a rise of this much over the darkest shot so far is a dip and rise (of 255, or this share)
const TOL = [1.0, 0.04]
/// 21:00 against 23:30
const DUSK = 1.2

// Fixed cameras, away from street lamps' pools (a lamp coming on is light of its own).
const VIEWS = {
  // P74's own: the new-build estate's edge, looking over open ground
  p74: 'tp -115 340; photo -115 1.7 340 -60 3 260',
  // the Green: grass, the wagons, the houses round it
  green: 'place the green; orbit 160 14 3 1.6',
  // a country lane on the moor side: no lamps at all
  lane: 'tp -1782 -760 3.14; photo -1782 2.2 -760 -1782 1.5 -820',
}
const WANT = flag('view', 'p74,green,lane').split(',').filter(Boolean)
const hours = (a, b) => { const o = []; for (let h = a; h <= b + 1e-6; h += STEP) o.push(Math.round(h * 100) / 100); return o }
const SPANS = { evening: hours(19, 24).map((h) => (h >= 24 ? 23.99 : h)), morning: hours(3, 7) }
const ONLY = flag('span', '')
if (ONLY) for (const k of Object.keys(SPANS)) if (k !== ONLY) delete SPANS[k]
const hhmm = (h) => { const m = Math.round(h * 60); return `${String(Math.floor(m / 60)).padStart(2, '0')}${String(m % 60).padStart(2, '0')}` }
const r1 = (x) => Math.round(x * 10) / 10

// the mean brightness of a jpeg, worked out in the page: [whole, sky, ground]
const luma = (page, b64) => page.evaluate(async (src) => {
  const img = new Image()
  img.src = 'data:image/jpeg;base64,' + src
  await img.decode()
  const c = document.createElement('canvas')
  c.width = img.width; c.height = img.height
  const g = c.getContext('2d', { willReadFrequently: true })
  g.drawImage(img, 0, 0)
  const mean = (y0, y1) => {
    const d = g.getImageData(0, Math.floor(y0 * c.height), c.width, Math.max(1, Math.floor((y1 - y0) * c.height))).data
    let s = 0
    for (let i = 0; i < d.length; i += 4) s += 0.2126 * d[i] + 0.7152 * d[i + 1] + 0.0722 * d[i + 2]
    return s / (d.length / 4)
  }
  return [mean(0, 1), mean(0, 1 / 3), mean(0.5, 1)]
}, b64)

// the shots that are lighter than the darkest before them by more than the tolerance, going
// towards the night (`dark`: the series in the order it should darken)
function rises(dark) {
  const bad = []
  let low = Infinity
  for (const s of dark) {
    if (s.all > low + Math.max(TOL[0], TOL[1] * low)) bad.push(`${hhmm(s.hour)} is ${r1(s.all)}, lighter than ${r1(low)} nearer the day`)
    low = Math.min(low, s.all)
  }
  return bad
}

async function main() {
  for (const v of WANT) if (!VIEWS[v]) throw new Error(`no view ${v}: ${Object.keys(VIEWS).join(', ')}`)
  fs.mkdirSync(OUT, { recursive: true })
  const { server, base } = await serve({ mounts: PKG ? { '/pkg-webgpu/': path.resolve(PKG) } : {}, music: 'none' })
  const browser = await launch({ swiftshader: false })
  const result = { tag: TAG, when: new Date().toISOString(), views: {} }
  const faults = []
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 720 }, deviceScaleFactor: 1 })
    const errors = []
    page.on('pageerror', (e) => errors.push(String(e).slice(0, 300)))
    await openGame(page, base)
    await page.evaluate(() => { document.getElementById('hud').style.visibility = 'hidden' })
    const steps = async (text) => {
      for (const st of text.split(';').map((s) => s.trim()).filter(Boolean)) {
        if (!st.startsWith('wait ')) await page.evaluate((c) => window.hwTest.cmd(c), st)
        if (!(await page.evaluate((s) => window.hwTest.after(s, 60), st.startsWith('wait ') ? Number(st.slice(5)) : 0.08))) throw new Error(`the game stopped at "${st}"`)
      }
    }
    await steps(`clock stop; ${PRE}`)
    for (const view of WANT) {
      // (then everything stands still: only the light changes from shot to shot)
      await steps(`speed 1; time 19; ${VIEWS[view]}; wait 5; speed 0`)
      const got = (result.views[view] = {})
      for (const [span, hs] of Object.entries(SPANS)) {
        got[span] = []
        for (const hour of hs) {
          await steps(`time ${hour}; wait 1.5`)
          const jpg = await page.screenshot({ type: 'jpeg', quality: 92 })
          const file = `${view}-${hhmm(hour)}.jpg`
          fs.writeFileSync(path.join(OUT, file), jpg)
          const [all, sky, ground] = await luma(page, jpg.toString('base64'))
          got[span].push({ hour, file, all: r1(all), sky: r1(sky), ground: r1(ground) })
        }
      }
      console.log(`${view} (${VIEWS[view]})`)
      for (const [span, list] of Object.entries(got)) {
        console.log(`  ${span}: hour, whole / sky / ground`)
        console.log(list.map((s) => `    ${hhmm(s.hour)}  ${String(s.all).padStart(6)} ${String(s.sky).padStart(6)} ${String(s.ground).padStart(6)}  ${'#'.repeat(Math.round(s.all / 4))}`).join('\n'))
      }
      const at = (h) => (got.evening || []).find((s) => Math.abs(s.hour - h) < 0.01)
      for (const f of rises(got.evening || [])) faults.push(`${view}, evening: ${f}`)
      for (const f of rises([...(got.morning || [])].reverse())) faults.push(`${view}, morning: ${f}`)
      if (at(21) && at(23.5) && at(21).all < DUSK * at(23.5).all) faults.push(`${view}: no dusk light at 21:00 (${at(21).all}, the night at 23:30 is ${at(23.5).all})`)
    }
    if (errors.length) faults.push(`${errors.length} page errors: ${errors[0]}`)
    result.faults = faults
    fs.writeFileSync(path.join(OUT, 'light.json'), JSON.stringify(result, null, 1))
    const cell = (s) => `<figure><img src="${s.file}" width="320"><figcaption>${hhmm(s.hour)}: ${s.all} (sky ${s.sky}, ground ${s.ground})</figcaption></figure>`
    fs.writeFileSync(path.join(OUT, 'sheet.html'), `<!doctype html><meta charset="utf-8"><title>Daylight ${TAG}</title><style>body{background:#222;color:#ddd;font:13px sans-serif}div{display:flex;flex-wrap:wrap;gap:6px}figure{margin:0}</style>` +
      Object.entries(result.views).map(([v, g]) => Object.entries(g).map(([span, list]) => `<h3>${v}, ${span}</h3><div>${list.map(cell).join('')}</div>`).join('')).join(''))
  } finally {
    await browser.close()
    server.close()
  }
  console.log(`-> ${OUT}/sheet.html`)
  if (faults.length) console.log(`${CHECK ? 'FAILED' : 'faults'}:\n  ${faults.join('\n  ')}`)
  else console.log('ok: the light falls through dusk and rises through dawn with no dip, and 21:00 has dusk light')
  if (CHECK && faults.length) process.exit(1)
}
main().catch((e) => { console.error(e); process.exit(1) })
