#!/usr/bin/env node
// Films the trailer's shots (tools/trailer/shots.txt) from the running game, one fresh page a
// shot, on the game clock (as harness/cutscenes.mjs does): every painted frame from the DevTools
// screencast, timed by the game clock, so a shot is real speed (or the slow motion `speed` asks
// for) whatever the frame rate was while filming.
//
//   node tools/trailer/capture.mjs                 every shot
//   node tools/trailer/capture.mjs hook-gallop ... only these
//   node tools/trailer/capture.mjs --set promo-scooter --size 1080x1920 [shot ...]
//                                                  another film's shots (tools/trailer/<set>/shots.txt),
//                                                  filmed at that size (default 1280x720)
//
// Output (harness/out/trailer/clips/; a set's in harness/out/<set>/clips-<W>x<H>/): <id>.mp4 (30
// fps, near-lossless, no sound), <id>.jpg (a frame every half second, to pick in and out points
// by) and <id>.json (with the clip times of the shot's `mark`s).
// Run it on the build machine after a build: tools/trailer/make.sh capture
import fs from 'node:fs'
import path from 'node:path'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const ROOT = path.resolve(HERE, '../..')
const lib = (f) => import(path.join(ROOT, 'harness/lib', f))
const { serve, needBuild } = await lib('serve.mjs')
const { launch, openGame, screencast, onErrors } = await lib('browser.mjs')
const { inputStep, stepLines, compare } = await lib('steps.mjs')
const { game } = await lib('snap.mjs')

const flag = (name) => { const i = process.argv.indexOf(name); return i > 0 ? process.argv[i + 1] : undefined }
const SET = flag('--set')
const [W, H] = (flag('--size') || '1280x720').split('x').map(Number)
const OUT = SET ? path.join(ROOT, 'harness/out', SET, `clips-${W}x${H}`) : path.join(ROOT, 'harness/out/trailer/clips')
const FPS = 30

// shots.txt: `shot <id>` starts a shot; its steps follow (harness steps and game commands, as in
// a scenario), `roll` starts the camera, the shot ends with its last step. `ui hud` keeps the
// game's HUD in the picture (otherwise the HUD and the story's subtitles, titles and letterbox
// are hidden); `ui css <rules>` adds style rules to the page for the shot (to keep only part of
// the HUD: `ui hud` and `ui css #bl, #radio { visibility: hidden !important }`). `mark <name>`
// notes the clip time it is reached at (in the shot's .json), to pick in points by. Comments with #.
export function readShots(file = path.join(HERE, 'shots.txt')) {
  const shots = []
  let cur = null
  for (const line of fs.readFileSync(file, 'utf8').split('\n')) {
    // (a `ui css` line is CSS to the end: its #s are ids, not a comment)
    const l = /^\s*ui css /.test(line) ? line.trim() : line.replace(/#.*/, '').trim()
    if (!l) continue
    const m = /^shot\s+(\S+)/.exec(l)
    if (m) { shots.push((cur = { id: m[1], steps: [], hud: false, css: '' })); continue }
    if (!cur) continue
    if (l === 'ui hud') { cur.hud = true; continue }
    if (l.startsWith('ui css ')) { cur.css += ' ' + l.slice(7); continue }
    for (const s of stepLines(l)) { const [op, ...args] = s.split(/\s+/); cur.steps.push({ op, args, raw: s }) }
  }
  return shots
}

async function film(browser, base, shot) {
  const work = path.join(OUT, '.work', shot.id)
  fs.rmSync(work, { recursive: true, force: true })
  fs.mkdirSync(work, { recursive: true })
  const notes = []
  const page = await browser.newPage({ viewport: { width: W, height: H } })
  onErrors(page, (t) => notes.push('console: ' + t.slice(0, 200)), (e) => notes.push('page error: ' + e.slice(0, 200)))
  await openGame(page, base)
  const g = game(page, { stall: 90 })
  const commands = await g.commands()
  await g.wait(0.5)
  // nothing of the page over the picture but what the shot asks for
  await page.addStyleTag({ content: `#story > :not(#sfade), #menu, #dev, #perf, #shint { visibility: hidden !important }${shot.hud ? '' : ' #hud { visibility: hidden !important }'}${shot.css}` })
  await page.evaluate(() => {
    window.__tr = []
    const f = () => { window.__tr.push([performance.timeOrigin + performance.now(), window.hwTest.clock()]); requestAnimationFrame(f) }
    requestAnimationFrame(f)
  })
  const cast = await screencast(page, work, { width: W, height: H, quality: 95 })
  let rolling = false, roll0 = null
  const marks = {}
  for (const st of shot.steps) {
    try {
      if (st.op === 'roll') { await cast.start(); rolling = true; roll0 = await g.clock(); continue }
      if (st.op === 'mark') { marks[st.args[0]] = rolling ? Math.round((await g.clock() - roll0) * 100) / 100 : 0; continue }
      if (st.op === 'until') {
        const [field, op, want, secs] = st.args
        const { ok, s } = await g.until((s) => compare(s[field], op, want), Number(secs ?? 15))
        if (!ok) notes.push(`timed out: ${st.raw} (it was ${JSON.stringify(s && s[field])})`)
        continue
      }
      if (await inputStep(g, st)) continue
      if (commands.has(st.op)) await g.cmd(st.raw)
      else notes.push('not understood: ' + st.raw)
    } catch (e) { notes.push(`failed: ${st.raw}: ${String(e).slice(0, 200)}`); break }
  }
  const end = await g.clock()
  await cast.stop()
  const log = await page.evaluate(() => window.__tr)
  await page.close()
  await cast.done()
  if (!rolling) notes.push('no roll: nothing filmed')
  return { work, frames: cast.frames, log, roll0: roll0 ?? end, end, notes, marks }
}

function encode(shot, f) {
  // each picture's game time, from its wall time and the page's frame log
  let j = 0
  for (const fr of f.frames) {
    while (j + 1 < f.log.length && f.log[j + 1][0] <= fr.wall) j++
    const [w0, g0] = f.log[j] || [0, 0], [w1, g1] = f.log[Math.min(j + 1, f.log.length - 1)] || [0, 0]
    fr.g = w1 > w0 && fr.wall > w0 ? g0 + ((Math.min(fr.wall, w1) - w0) / (w1 - w0)) * (g1 - g0) : g0
  }
  const usable = f.frames.filter((x) => fs.existsSync(x.file) && x.g >= f.roll0 - 0.02)
  const total = f.end - f.roll0
  const list = []
  let k = 0, prev = null, run = 0, distinct = 0
  const flush = () => { if (prev) list.push(`file '${prev.file}'`, `duration ${(run / FPS).toFixed(5)}`) }
  for (let n = 0; n < Math.round(total * FPS); n++) {
    const gt = f.roll0 + n / FPS
    while (k + 1 < usable.length && usable[k + 1].g <= gt) k++
    const fr = usable[k]
    if (!fr) continue
    if (fr === prev) run++
    else { flush(); prev = fr; run = 1; distinct++ }
  }
  flush()
  if (prev) list.push(`file '${prev.file}'`)
  if (!prev) return { seconds: 0, distinct: 0 }
  const listFile = path.join(f.work, 'list.txt')
  fs.writeFileSync(listFile, list.join('\n') + '\n')
  const mp4 = path.join(OUT, `${shot.id}.mp4`)
  const r = spawnSync('ffmpeg', ['-y', '-v', 'error', '-f', 'concat', '-safe', '0', '-i', listFile, '-vf', `scale=${W}:${H}:flags=lanczos:out_range=tv,setsar=1,fps=${FPS},format=yuv420p`, '-t', total.toFixed(3), '-c:v', 'libx264', '-preset', 'slow', '-crf', '10', '-movflags', '+faststart', mp4], { encoding: 'utf8' })
  if (r.status !== 0) throw new Error('ffmpeg: ' + r.stderr.slice(-400))
  // a sheet of frames, two a second, each stamped with its time in the clip
  spawnSync('ffmpeg', ['-y', '-v', 'error', '-i', mp4, '-vf', `fps=2,scale=320:-2,drawbox=x=0:y=0:w=60:h=18:color=black@0.6:t=fill,tile=8x${Math.max(1, Math.ceil(total * 2 / 8))}`, '-frames:v', '1', '-q:v', '4', path.join(OUT, `${shot.id}.jpg`)])
  return { seconds: total, distinct }
}

const wanted = process.argv.slice(2).filter((a, i, all) => !a.startsWith('--') && !['--set', '--size'].includes(all[i - 1]))
const shots = readShots(SET ? path.join(HERE, SET, 'shots.txt') : undefined).filter((s) => !wanted.length || wanted.includes(s.id))
if (!shots.length) { console.error('no such shot: ' + wanted.join(' ')); process.exit(2) }
needBuild()
fs.mkdirSync(OUT, { recursive: true })
const { server, base } = await serve({ music: 'none' })
const browser = await launch()
let failed = 0
for (const shot of shots) {
  const t0 = Date.now()
  try {
    const f = await film(browser, base, shot)
    const r = encode(shot, f)
    const info = { id: shot.id, seconds: Math.round(r.seconds * 100) / 100, fps: Math.round((r.distinct / Math.max(0.01, r.seconds)) * 10) / 10, marks: f.marks, notes: f.notes, realSeconds: Math.round((Date.now() - t0) / 1000) }
    fs.writeFileSync(path.join(OUT, `${shot.id}.json`), JSON.stringify(info, null, 1))
    console.log(`${shot.id}: ${info.seconds} s, ${info.fps} distinct frames a second, ${info.realSeconds} s to film${Object.keys(f.marks).length ? ', marks ' + JSON.stringify(f.marks) : ''}${f.notes.length ? '\n  ! ' + f.notes.join('\n  ! ') : ''}`)
    fs.rmSync(f.work, { recursive: true, force: true })
  } catch (e) { failed++; console.log(`${shot.id}: FAILED ${String(e.stack || e).slice(0, 600)}`) }
}
await browser.close()
server.close()
process.exit(failed ? 1 : 0)
