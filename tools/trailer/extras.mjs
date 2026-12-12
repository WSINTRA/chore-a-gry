#!/usr/bin/env node
// What the trailer needs besides the footage:
//   sounds: the game's own sound effects (the Sfx class of executor-wasm/main.js, run as it is in
//           an offline audio context, so nothing is recorded off the air) -> sfx/<name>.wav
//   cards:  the title cards and captions of edit.txt as pictures -> cards/<name>.png
// Output under harness/out/trailer/. Run it on the build machine: tools/trailer/make.sh extras
//
//   node tools/trailer/extras.mjs --set promo-scooter --size 1080x1920 [sounds|cards]
//          another film's cards (tools/trailer/<set>/edit.txt) at that size, drawn by the set's
//          own cards.mjs if it has one (`cardHtml(card, { W, H, band, font, esc })`)
//          -> harness/out/<set>/cards-<W>x<H>/; the sounds are shared (harness/out/trailer/sfx)
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const ROOT = path.resolve(HERE, '../..')
const OUT = path.join(ROOT, 'harness/out/trailer')
const { launch } = await import(path.join(ROOT, 'harness/lib/browser.mjs'))
const { readEdit } = await import(path.join(HERE, 'edit.mjs'))
const flag = (name) => { const i = process.argv.indexOf(name); return i > 0 ? process.argv[i + 1] : undefined }
const SET = flag('--set')
const [W, H] = (flag('--size') || '1280x720').split('x').map(Number)

// ------------------------------------------------------------------ the game's sounds
// Each is a few seconds of the Sfx class driven frame by frame (1/60 s) as the game drives it:
// `frame(t, s)` is called every frame with the time and the Sfx; `secs` its length.
const SOUNDS = {
  // a car pulling away hard through the gears, a little wheelspin at the start
  rev: { secs: 4.5, frame: (t, s) => s.frame(true, Math.min(44, t * 12), 0, 0, 0, t < 0.7 ? 0.8 : 0, 0) },
  // the police: the two-tone, then the yelp as it escalates
  siren: { secs: 7, frame: (t, s) => s.frame(false, 0, 1, 0, 0, 0, 3) },
  // the cob and trap: a trot, then a canter (iron tyres under the hooves)
  trot: { secs: 4, frame: (t, s) => s.hooves(4.2, 1) },
  canter: { secs: 4, frame: (t, s) => s.hooves(9.5, 1) },
  // one-shots
  boom: { secs: 3, at: { 0.02: (s) => s.play('boom', 1) } },
  crash: { secs: 1.2, at: { 0.02: (s) => s.play('crash', 1) } },
  punch: { secs: 0.6, at: { 0.02: (s) => s.play('punch', 1.2), 0.03: (s) => s.play('thud', 0.9) } },
  thud: { secs: 0.6, at: { 0.02: (s) => s.play('thud', 1.2) } },
  clop: { secs: 0.5, at: { 0.02: (s) => s.clop(1.2) } },
  door: { secs: 0.5, at: { 0.02: (s) => s.play('door', 1) } },
  heat: { secs: 1.6, at: { 0.02: (s) => s.play('heat', 1) } },
  fail: { secs: 1.4, at: { 0.02: (s) => s.play('fail', 1) } },
  // the Front: surf and a gull
  surf: { secs: 6, hush: 0, frame: (t, s) => { if (t < 0.02) s.gullT = 1.2; s.frame(false, 0, 0, 0, 1, 0, 0) } },
  // the town's hum, nothing else
  town: { secs: 8, hush: 0, frame: (t, s) => s.frame(false, 0, 0, 0, 0, 0, 0) },
  // the mobility scooter's motor (farmEngine 3): pulling away to flat out as the scooter does
  // (0 to 10 mph in 1.7 s, 18 in 4, 20 in 5), then held there; and flat out alone
  whine: { secs: 8, frame: (t, s) => s.farmEngine(3, Math.min(1, t < 1.7 ? t / 3.4 : 0.5 + 0.5 * Math.min(1, (t - 1.7) / 3.3)), 1) },
  whineflat: { secs: 8, frame: (t, s) => s.farmEngine(3, 1, 1) },
  // the Proficiency's: the whistle's beep, a cone, the clock's click, the card (Distinction)
  beep: { secs: 0.6, at: { 0.02: (s) => s.play('beep', 1.4) } },
  clank: { secs: 0.8, at: { 0.02: (s) => s.play('clank', 1) } },
  click: { secs: 0.3, at: { 0.02: (s) => s.play('click', 1) } },
  discover: { secs: 1, at: { 0.02: (s) => s.play('discover', 0.9) } },
  coin: { secs: 0.6, at: { 0.02: (s) => s.play('coin', 0.9) } },
}

async function sounds(browser) {
  const src = fs.readFileSync(path.join(ROOT, 'executor-wasm/main.js'), 'utf8')
  const a = src.indexOf('class Sfx {'), b = src.indexOf('\nconst sfx = new Sfx()')
  if (a < 0 || b < 0) throw new Error('the Sfx class is not where it was in executor-wasm/main.js')
  const cls = src.slice(a, b)
  const dir = path.join(OUT, 'sfx')
  fs.mkdirSync(dir, { recursive: true })
  const page = await browser.newPage()
  await page.setContent('<!doctype html><title>sfx</title>')
  for (const [name, def] of Object.entries(SOUNDS)) {
    const b64 = await page.evaluate(async ([cls, def, frameSrc, atSrc]) => {
      const RATE = 48000
      const ctx = new OfflineAudioContext(2, Math.ceil(def.secs * RATE), RATE)
      window.AudioContext = function () { return ctx }
      // eslint-disable-next-line no-new-func
      const Sfx = new Function(cls + '\nreturn Sfx')()
      const s = new Sfx()
      s.init()
      s.hush = def.hush ?? 1 // the town's hum held down: the sound alone
      const frame = frameSrc ? eval('(' + frameSrc + ')') : null
      const at = Object.fromEntries(Object.entries(atSrc).map(([k, v]) => [k, eval('(' + v + ')')]))
      const N = Math.floor(def.secs * 60)
      for (let i = 1; i < N; i++) {
        const t = i / 60
        ctx.suspend(t).then(() => {
          if (frame) frame(t, s)
          for (const [k, fn] of Object.entries(at)) if (Number(k) <= t && Number(k) > t - 1 / 60) fn(s)
          ctx.resume()
        })
      }
      const buf = await ctx.startRendering()
      // 16-bit stereo WAV
      const n = buf.length, out = new DataView(new ArrayBuffer(44 + n * 4))
      const w = (o, str) => { for (let i = 0; i < str.length; i++) out.setUint8(o + i, str.charCodeAt(i)) }
      w(0, 'RIFF'); out.setUint32(4, 36 + n * 4, true); w(8, 'WAVE'); w(12, 'fmt '); out.setUint32(16, 16, true); out.setUint16(20, 1, true); out.setUint16(22, 2, true)
      out.setUint32(24, RATE, true); out.setUint32(28, RATE * 4, true); out.setUint16(32, 4, true); out.setUint16(34, 16, true); w(36, 'data'); out.setUint32(40, n * 4, true)
      const L = buf.getChannelData(0), R = buf.getChannelData(1)
      for (let i = 0; i < n; i++) { out.setInt16(44 + i * 4, Math.max(-1, Math.min(1, L[i])) * 32767, true); out.setInt16(46 + i * 4, Math.max(-1, Math.min(1, R[i])) * 32767, true) }
      let s2 = ''; const u8 = new Uint8Array(out.buffer)
      for (let i = 0; i < u8.length; i += 0x8000) s2 += String.fromCharCode.apply(null, u8.subarray(i, i + 0x8000))
      return btoa(s2)
    }, [cls, { secs: def.secs, hush: def.hush }, def.frame ? def.frame.toString() : null, Object.fromEntries(Object.entries(def.at || {}).map(([k, v]) => [k, v.toString()]))])
    fs.writeFileSync(path.join(dir, `${name}.wav`), Buffer.from(b64, 'base64'))
    console.log(`sfx/${name}.wav`)
  }
  await page.close()
}

// ------------------------------------------------------------------ the cards
// Open Sans (the build machine's /Library/Fonts), white on black with a red bar for the
// diklo, everything inside the title-safe area (a tenth in from every edge).
const FONT_DIR = '/Library/Fonts'
const font = (f) => `data:font/ttf;base64,${fs.readFileSync(path.join(FONT_DIR, f)).toString('base64')}`
const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c])

function cardHtml(c) {
  const css = `@font-face{font-family:X;font-weight:800;src:url(${font('OpenSans-ExtraBold.ttf')})}
@font-face{font-family:X;font-weight:600;src:url(${font('OpenSans-Semibold.ttf')})}
@font-face{font-family:X;font-weight:400;font-style:italic;src:url(${font('OpenSans-Italic.ttf')})}
*{margin:0;box-sizing:border-box}
html,body{width:1280px;height:720px;background:${c.kind === 'caption' ? 'transparent' : '#000'};overflow:hidden}
body{font-family:X;color:#f4efe6;display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center;padding:72px 128px}
.big{white-space:nowrap;font-weight:800;font-size:${c.size || 112}px;letter-spacing:.07em;line-height:1.05;text-transform:uppercase}
.bar{width:${c.kind === 'title' ? 360 : 150}px;height:${c.kind === 'title' ? 12 : 9}px;background:#c4161c;margin:${c.kind === 'title' ? 30 : 26}px auto 0}
.title{font-weight:800;font-size:136px;letter-spacing:.04em;line-height:1;white-space:nowrap}
.title b{color:#c4161c;font-weight:800}
.sub{font-weight:600;font-size:52px;letter-spacing:.03em;margin-top:34px}
.url{font-weight:800;font-size:72px;letter-spacing:.02em;margin-top:18px;color:#fff}
.cap{position:absolute;left:128px;right:128px;bottom:58px;text-align:center}
.cap span{display:inline;font-weight:600;font-size:40px;line-height:1.45;color:#fff;background:rgba(0,0,0,.62);padding:4px 14px;box-decoration-break:clone;-webkit-box-decoration-break:clone}
.cap i{font-style:italic;font-weight:400;color:#ffd9a0}`
  let body = ''
  if (c.kind === 'card') body = `<div class="big">${esc(c.text).replace(/\|/g, '<br>')}</div><div class="bar"></div>`
  if (c.kind === 'title') body = `<div class="title">${esc(c.text).replace(/-/g, '<b>-</b>')}</div><div class="bar"></div>`
  if (c.kind === 'end') body = `<div class="title" style="font-size:120px">${esc(c.text).replace(/-/g, '<b>-</b>')}</div><div class="sub">${esc(c.sub)}</div><div class="url">${esc(c.url)}</div>`
  // a caption: the line, with any Romanes word marked _so_ in italics
  if (c.kind === 'caption') body = `<div class="cap"><span>${esc(c.text).replace(/_([^_]+)_/g, '<i>$1</i>')}</span></div>`
  return `<!doctype html><html><head><meta charset="utf-8"><style>${css}</style></head><body>${body}</body></html>`
}

async function cards(browser) {
  const dir = SET ? path.join(ROOT, 'harness/out', SET, `cards-${W}x${H}`) : path.join(OUT, 'cards')
  fs.mkdirSync(dir, { recursive: true })
  const own = SET && fs.existsSync(path.join(HERE, SET, 'cards.mjs')) ? (await import(path.join(HERE, SET, 'cards.mjs'))).cardHtml : null
  const page = await browser.newPage({ viewport: { width: W, height: H } })
  const e = readEdit(SET ? path.join(HERE, SET, 'edit.txt') : undefined)
  const band = (H > W ? e.vband : e.band) || [W, H]
  for (const c of e.cards) {
    await page.setContent(own ? own(c, { W, H, band, font, esc }) : cardHtml(c), { waitUntil: 'load' })
    await page.evaluate(() => document.fonts.ready)
    await page.screenshot({ path: path.join(dir, `${c.name}.png`), omitBackground: c.kind === 'caption' })
    console.log(`cards/${c.name}.png`)
  }
  await page.close()
}

const what = process.argv.slice(2).filter((a) => ['sounds', 'cards'].includes(a))
const browser = await launch({ autoplay: true })
if (!what.length || what.includes('sounds')) await sounds(browser)
if (!what.length || what.includes('cards')) await cards(browser)
await browser.close()
