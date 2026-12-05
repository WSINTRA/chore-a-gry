#!/usr/bin/env node
// A first visit (harness/tasks/first-ten.md FT10): the page as a new player gets it, without
// ?auto, in a fresh browser: the title while it loads and when it is ready, the click (the
// pointer lock faked: headless Chromium will not give one), a minute with no input, Space (the
// cut skipped), W, the save, then a reload and what starts (CONTINUE and its line; the scene at
// the stage it was on). Real time throughout, as a player has it.
//
//   node firstvisit.mjs [--name firstvisit] [--size 1280x720] [--idle 60] [--root <page folder>] [--headed]
//
// Shots, log.txt and report.json go to out/firstvisit/<name>/. Fails on an uncaught page error,
// on no save after the click, or on a reload that does not offer CONTINUE.
import { chromium } from 'playwright'
import { spawn, spawnSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const ROOT = path.resolve(HERE, '..')
const argv = process.argv.slice(2)
const flag = (n, d) => { const i = argv.indexOf('--' + n); return i >= 0 ? argv[i + 1] : d }
const name = flag('name', 'firstvisit')
const [width, height] = flag('size', '1280x720').split('x').map(Number)
const IDLE = Number(flag('idle', '60'))
const OUT = path.join(HERE, 'out', 'firstvisit', name)
fs.rmSync(OUT, { recursive: true, force: true })
fs.mkdirSync(OUT, { recursive: true })

const SERVE = path.join(ROOT, 'tools', 'serve', 'serve.mjs')
const WEB = path.resolve(flag('root', path.join(ROOT, 'executor-wasm')))
const PORT = 4300 + Math.floor(Math.random() * 500)
spawnSync('node', [SERVE, '--root', WEB, '--precompress'], { stdio: 'inherit' })
const server = spawn('node', [SERVE, '--root', WEB, '--port', String(PORT), '--quiet'], { stdio: ['ignore', 'pipe', 'inherit'] })
await new Promise((resolve) => server.stdout.on('data', (d) => { if (/serving/.test(String(d))) resolve() }))
const base = `http://127.0.0.1:${PORT}/`

const T0 = Date.now()
const lines = []
const log = (s) => { const l = `${((Date.now() - T0) / 1000).toFixed(1).padStart(6)}s  ${s}`; lines.push(l); console.log(l) }
const report = { name, base, checks: [], errors: [], failed: false }
const check = (what, ok, detail = '') => { report.checks.push({ what, ok, detail }); if (!ok) report.failed = true; log(`${ok ? 'ok  ' : 'FAIL'} ${what}${detail ? ' (' + detail + ')' : ''}`) }

const browser = await chromium.launch({ headless: !argv.includes('--headed'), args: ['--use-angle=metal', '--enable-gpu', '--ignore-gpu-blocklist', '--enable-unsafe-webgpu', '--enable-features=WebGPU'] })
const ctx = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: 1 })
// the pointer lock, faked: the request is granted at once, as a desktop browser does after a click
await ctx.addInitScript(() => {
  let locked = null
  Object.defineProperty(Document.prototype, 'pointerLockElement', { get: () => locked, configurable: true })
  Element.prototype.requestPointerLock = function () { locked = this; setTimeout(() => document.dispatchEvent(new Event('pointerlockchange'))); return Promise.resolve() }
  Document.prototype.exitPointerLock = function () { locked = null; setTimeout(() => document.dispatchEvent(new Event('pointerlockchange'))) }
})
const page = await ctx.newPage()
page.on('pageerror', (e) => { report.errors.push(String(e)); log(`PAGE ERROR ${e}`) })
page.on('console', (m) => { if (m.type() === 'error') log(`console.error ${m.text().slice(0, 300)}`) })

let shotN = 0
const shot = async (what) => { const f = `${String(++shotN).padStart(2, '0')}-${what}.png`; await page.screenshot({ path: path.join(OUT, f) }); log(`shot ${f}`) }
const snap = () => page.evaluate(() => window.__hwSnap || null)
const goText = () => page.evaluate(() => document.getElementById('go').textContent)
const save = () => page.evaluate(() => { try { return localStorage.getItem('chore-a-gry-save-v1') || '' } catch (e) { return '' } })
const where = async () => { const s = await snap(); return s ? `${s.story_scene || '-'} ${s.story_stage_id || '-'} ${s.story_mode || '-'} "${s.story_text || ''}" at ${Math.round(s.x)},${Math.round(s.z)}` : 'no snapshot' }
// waits for the title's button to end loading; what it says
async function title(tag) {
  const t = Date.now()
  let shotLoading = false, text = ''
  while (Date.now() - t < 180000) {
    text = await goText()
    const pc = /(\d+)%/.exec(text)
    if (!shotLoading && pc && Number(pc[1]) >= 20) { shotLoading = true; await shot(`${tag}-loading`) }
    if (/CONTINUE|CLICK TO PLAY|FAILED|NO WEBGPU/.test(text)) break
    await page.waitForTimeout(100)
  }
  log(`${tag}: "${text}" after ${((Date.now() - t) / 1000).toFixed(1)} s`)
  await page.waitForTimeout(400)
  await shot(`${tag}-ready`)
  return text
}

await page.goto(base)
const first = await title('title')
check('a first visit ends on CLICK TO PLAY', /CLICK TO PLAY/.test(first), first)
await page.mouse.click(width / 2, height / 2)
log('clicked')
await page.waitForTimeout(3000)
check('the menu is gone and the game has the pointer', await page.evaluate(() => getComputedStyle(document.getElementById('menu')).display === 'none'))
await shot('click')
// a minute with no input, a shot and where it stands every 15 s
for (let s = 15; s <= IDLE; s += 15) {
  await page.waitForTimeout(15000)
  log(`idle ${s} s: ${await where()}`)
  await shot(`idle-${s}`)
}
const saved = await save()
check('a save is written after the click', saved.length > 0, saved.slice(0, 120))
// Space: the cut skipped, if one is on
await page.keyboard.press('Space')
await page.waitForTimeout(3000)
log(`after Space: ${await where()}`)
await shot('space')
// W for ten seconds
await page.keyboard.down('KeyW')
await page.waitForTimeout(10000)
await page.keyboard.up('KeyW')
log(`after W: ${await where()}`)
await shot('walk')
await page.waitForTimeout(2000)
const before = await snap()
const saved2 = await save()
log(`the save: ${saved2}`)
// a reload: the title knows the save; a click carries on where it was
await page.reload()
const again = await title('reload')
check('a reload offers CONTINUE', /CONTINUE/.test(again), again)
const line = await page.evaluate(() => { const e = document.getElementById('saveline'); return e ? e.innerText.replace(/\s+/g, ' ').trim() : '' })
check('the title says what the save is', /Continue/.test(line), line)
// Export and Import (the menu's buttons): the save goes out to a file, is wiped, comes back in
// from the file the same, and the title still offers CONTINUE
{
  const kept = await save()
  const [dl] = await Promise.all([page.waitForEvent('download'), page.click('#bexport')])
  const file = path.join(OUT, 'exported-save.txt')
  await dl.saveAs(file)
  check('Export writes the save to a file', fs.readFileSync(file, 'utf8').includes(kept), path.basename(file))
  await page.evaluate(() => localStorage.removeItem('chore-a-gry-save-v1'))
  page.once('dialog', (d) => d.accept())
  const [chooser] = await Promise.all([page.waitForEvent('filechooser'), page.click('#bimport')])
  await Promise.all([page.waitForEvent('load'), chooser.setFiles(file)])
  const back = await title('imported')
  check('Import brings the same save back', (await save()) === kept, (await save()).slice(0, 80))
  check('after Import the title offers CONTINUE', /CONTINUE/.test(back), back)
}
await page.mouse.click(width / 2, height / 2)
await page.waitForTimeout(5000)
const after = await snap()
log(`after the reload: ${await where()}`)
await shot('resumed')
check('the reload carries on in the same scene', !!after && !!before && after.story_scene === before.story_scene, `${before && before.story_stage_id} -> ${after && after.story_stage_id}`)
check('no uncaught page error', report.errors.length === 0, report.errors.join(' | '))

fs.writeFileSync(path.join(OUT, 'log.txt'), lines.join('\n') + '\n')
fs.writeFileSync(path.join(OUT, 'report.json'), JSON.stringify(report, null, 2))
await browser.close()
server.kill()
console.log(report.failed ? `FAILED: see ${OUT}` : `ok: ${OUT}`)
process.exit(report.failed ? 1 : 0)
