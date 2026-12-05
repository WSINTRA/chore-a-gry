#!/usr/bin/env node
// The title screen (executor-wasm/index.html, #menu) as a first-time visitor sees it: the page
// served by tools/serve/serve.mjs (brotli and gzip copies, as play-testers get it), opened without
// ?auto, at each size: a shot while it loads, one when it is ready, one with the keyboard's focus
// on PLAY, and one with "More controls" open. Checks that the loading count moves and ends on
// CLICK TO PLAY, that nothing scrolls sideways, that the hook line is in the first screenful and
// the guns are not.
//
//   node title.mjs [--name title] [--sizes 1280x720,1920x1080,390x844] [--root <page folder>] [--headed]
//
// Shots and report.json go to out/title/<name>/.
import { chromium } from 'playwright'
import { spawn, spawnSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const ROOT = path.resolve(HERE, '..')
const argv = process.argv.slice(2)
const flag = (n, d) => { const i = argv.indexOf('--' + n); return i >= 0 ? argv[i + 1] : d }
const name = flag('name', 'title')
const sizes = flag('sizes', '1280x720,1920x1080,390x844').split(',').map((s) => { const [width, height] = s.split('x').map(Number); return { width, height } })
const OUT = path.join(HERE, 'out', 'title', name)
fs.rmSync(OUT, { recursive: true, force: true })
fs.mkdirSync(OUT, { recursive: true })

const SERVE = path.join(ROOT, 'tools', 'serve', 'serve.mjs')
const WEB = path.resolve(flag('root', path.join(ROOT, 'executor-wasm')))
const PORT = 4300 + Math.floor(Math.random() * 500)
// the compressed copies first, so that the first load is the compressed one
spawnSync('node', [SERVE, '--root', WEB, '--precompress'], { stdio: 'inherit' })
const server = spawn('node', [SERVE, '--root', WEB, '--port', String(PORT), '--quiet'], { stdio: ['ignore', 'pipe', 'inherit'] })
await new Promise((resolve) => server.stdout.on('data', (d) => { if (/serving/.test(String(d))) resolve() }))
const base = `http://127.0.0.1:${PORT}/`

const browser = await chromium.launch({ headless: !argv.includes('--headed'), args: ['--use-angle=metal', '--enable-gpu', '--ignore-gpu-blocklist', '--enable-unsafe-webgpu', '--enable-features=WebGPU'] })
const report = { name, base, sizes: [], failed: false }
const check = (r, what, ok, detail = '') => { r.checks.push({ what, ok, detail }); if (!ok) report.failed = true; console.log(`${ok ? 'ok  ' : 'FAIL'} ${r.size} ${what}${detail ? ' (' + detail + ')' : ''}`) }

for (const size of sizes) {
  const tag = `${size.width}x${size.height}`
  const r = { size: tag, checks: [], loading: [], encodings: {} }
  report.sizes.push(r)
  const ctx = await browser.newContext({ viewport: size, deviceScaleFactor: 1 })
  const page = await ctx.newPage()
  page.on('response', (res) => { const u = res.url(); if (/\.(wasm|js|css)$/.test(u)) r.encodings[u.replace(base, '')] = res.headers()['content-encoding'] || 'none' })
  await page.goto(base)
  // the loading count, as often as it can be read, until the game is ready
  const t0 = Date.now()
  let shotLoading = false, text = ''
  while (Date.now() - t0 < 180000) {
    text = await page.evaluate(() => document.getElementById('go').textContent)
    if (r.loading[r.loading.length - 1] !== text) r.loading.push(text)
    const pc = /(\d+)%/.exec(text)
    if (!shotLoading && pc && Number(pc[1]) >= 20) { shotLoading = true; await page.screenshot({ path: path.join(OUT, `${tag}-loading.png`) }) }
    if (/CLICK TO PLAY|FAILED|NO WEBGPU/.test(text)) break
    await page.waitForTimeout(100)
  }
  r.loadSeconds = (Date.now() - t0) / 1000
  check(r, 'ends on CLICK TO PLAY', /CLICK TO PLAY/.test(text), text)
  check(r, 'the loading count moves', r.loading.filter((t) => /\d+%/.test(t)).length >= 2, r.loading.slice(0, 6).join(' > '))
  await page.waitForTimeout(400)
  await page.screenshot({ path: path.join(OUT, `${tag}-ready.png`) })
  const m = await page.evaluate(() => {
    const H = innerHeight, W = innerWidth
    const seen = (e) => { if (!e || !e.checkVisibility({ opacityProperty: true, visibilityProperty: true })) return false; const b = e.getBoundingClientRect(); return b.width > 0 && b.bottom > 0 && b.top < H && b.right > 0 && b.left < W }
    const withText = (re) => [...document.querySelectorAll('#menu *')].filter((e) => e.children.length === 0 && re.test(e.textContent))
    const menu = document.getElementById('menu')
    return {
      sideways: Math.max(document.documentElement.scrollWidth, menu.scrollWidth) - W,
      hook: withText(/stealing a horse/i).some(seen),
      free: withText(/Free\. In your browser/i).some(seen),
      credits: withText(/credits/i).some(seen),
      guns: withText(/pistol|shotgun|launcher/i).some(seen),
    }
  })
  check(r, 'nothing scrolls sideways', m.sideways <= 0, `${m.sideways} px over`)
  check(r, 'the hook line is in the first screenful', m.hook)
  check(r, '"Free. In your browser." is in the first screenful', m.free)
  check(r, 'the credits line is on the page', m.credits)
  check(r, 'no guns in the first screenful', !m.guns)
  // the keyboard: PLAY has the focus once the game is ready (Enter plays), with a ring; Tab goes
  // on to "More controls" and Shift+Tab comes back
  const focused = () => page.evaluate(() => { const a = document.activeElement; return { id: (a && (a.id || a.tagName.toLowerCase())) || '', ring: a ? getComputedStyle(a).outlineStyle + ' ' + getComputedStyle(a).outlineWidth : '' } })
  let focus = await focused()
  check(r, 'PLAY has the focus when ready', focus.id === 'go', focus.id)
  await page.keyboard.press('Tab')
  const next = await focused()
  await page.keyboard.press('Shift+Tab')
  focus = await focused()
  check(r, 'Tab goes on to More controls and back, PLAY ringed', next.id === 'summary' && focus.id === 'go' && !/none|0px/.test(focus.ring), `${next.id}, then ${focus.id} ${focus.ring}`)
  await page.screenshot({ path: path.join(OUT, `${tag}-focus.png`) })
  // "More controls" open (clicking it must not start the game)
  await page.evaluate(() => { const d = document.querySelector('#more'); if (d) d.open = true })
  await page.click('#more summary').catch(() => {})
  await page.evaluate(() => { const d = document.querySelector('#more'); if (d) { d.open = true; d.scrollIntoView({ block: 'start' }) } })
  await page.waitForTimeout(200)
  const still = await page.evaluate(() => getComputedStyle(document.getElementById('menu')).display !== 'none')
  check(r, 'opening More controls does not start the game', still)
  await page.screenshot({ path: path.join(OUT, `${tag}-more.png`) })
  // no save yet: no line about one (first-ten.md FT4)
  check(r, 'a first visit has no line about a save', await page.evaluate(() => { const e = document.getElementById('saveline'); return !e || getComputedStyle(e).display === 'none' }))
  await ctx.close()
}

// A returning player (first-ten.md FT4): with a save in the browser the button ends on CONTINUE,
// and a line under it says what the save is beside "New game"; the first size only.
{
  const size = sizes[0], tag = `${size.width}x${size.height}`
  const r = { size: tag + ' saved', checks: [], loading: [] }
  report.sizes.push(r)
  const ctx = await browser.newContext({ viewport: size, deviceScaleFactor: 1 })
  const SAVE = 'v1;cash=40;rep=4;done=1;own=1;up=0;kit=0;disc=The Green;sd=;sf=cob.gone;sw=;ss=;si=;sc=01-out;sn=4,10.00,20.00,0.000;hr=8.500;sx=Out|Walk home to Whinney Garth'
  await ctx.addInitScript((s) => { try { localStorage.setItem('chore-a-gry-save-v1', s) } catch (e) { /* none */ } }, SAVE)
  const page = await ctx.newPage()
  await page.goto(base)
  const t0 = Date.now()
  let text = ''
  while (Date.now() - t0 < 180000) {
    text = await page.evaluate(() => document.getElementById('go').textContent)
    if (/CONTINUE|CLICK TO PLAY|FAILED|NO WEBGPU/.test(text)) break
    await page.waitForTimeout(100)
  }
  check(r, 'ends on CONTINUE', /CONTINUE/.test(text), text)
  const line = await page.evaluate(() => { const e = document.getElementById('saveline'); return e && getComputedStyle(e).display !== 'none' ? e.innerText.replace(/\s+/g, ' ').trim() : '' })
  check(r, 'the line says what the save is', /Continue: Out: Walk home to Whinney Garth/.test(line) && /£40, 1 jobs done/.test(line), line)
  check(r, '"New game" is beside it', /New game/.test(line))
  await page.waitForTimeout(400)
  await page.screenshot({ path: path.join(OUT, `${tag}-save.png`) })
  // "New game" asks first; turned down, nothing is wiped and the game does not start
  page.once('dialog', (d) => d.dismiss())
  await page.click('#newgame')
  await page.waitForTimeout(300)
  const after = await page.evaluate(() => ({ save: localStorage.getItem('chore-a-gry-save-v1') || '', menu: getComputedStyle(document.getElementById('menu')).display !== 'none' }))
  check(r, '"New game" turned down keeps the save and the title', after.save.length > 0 && after.menu)
  await ctx.close()
}
await browser.close()
server.kill()
fs.writeFileSync(path.join(OUT, 'report.json'), JSON.stringify(report, null, 2))
console.log(report.failed ? 'FAILED' : 'passed', OUT)
process.exit(report.failed ? 1 : 0)
