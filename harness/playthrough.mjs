#!/usr/bin/env node
// Playthrough evaluation: plays every story scene as a player would, at real speed, films it,
// logs the game every few frames, finds bugs in the log, and writes a report with the videos,
// the timelines and the findings. See harness/docs/playthrough.md.
//
//   node playthrough.mjs                              every scene, one fresh page each
//   node playthrough.mjs --scene 01,02,08             only these (prefixes of the scene ids)
//   node playthrough.mjs --continuous                 01 straight through into the next scenes
//   node playthrough.mjs --continuous --scene 05      ... from 05 on (--until 08 to stop after 08)
//   node playthrough.mjs --analyse <batch>            re-run the checks on a batch's logs, rebuild the report
//   node playthrough.mjs --report <batch>             rebuild report.html only (after editing visual.json)
//   node playthrough.mjs --sheets <batch>             redo the frames and contact sheets from the videos
//
// Options: --batch <name> (webgpu-<date>), --every N (log every N frames, 3), --max-minutes M
//          (wall-clock limit per scene, 45; continuous 300), --no-travel (jump with `story goto`
//          as the scenarios do, for comparison), --keep-frames (leave the captured frames),
//          --size 1280x720, --stop-on-fail (continuous: stop at a scene that did not finish
//          instead of carrying on into the next), --clock (the time of day runs as in play; it
//          starts stopped under the harness), --perf (the frame-time overlay counts, hidden, its
//          hitches logged as `hitch` events and its stats in meta.json)
// The days before the fair (between 04 and 05, 05 and 06) are played a block at a time with a
// goal each, tried again and diagnosed (the game's fault or the tool's) when it is not met, and
// given up with a fallback after three tries (`playDays` in playthrough/play.mjs).
// Output: out/playthrough/<batch>/<scene>/ video.mp4 (+ video-small.mp4), log.jsonl, meta.json,
//         findings.json, frames/ (one a second), ev/ (each line and cut), sheets/; and
//         out/playthrough/<batch>/report.html, findings.json, tasks-draft.md.
//         Findings from looking at the frames go in <batch>/visual.json (merged into the report).
//
// How it plays: the scene's generated scenario (scenarios/story-<scene>.hw) is the script, re-played
// here through window.hwTest the way hw.mjs does, with three changes: cut scenes and conversations
// play out (no seeking, skipping or clicking on), a choice stays on screen 3 s before it is taken,
// and every `story goto` / `job goto` (the scenarios' jump to where the stage wants him) becomes a
// journey: a route over the town's road network (the page's own map data) walked, driven or ridden
// with the keys and the mouse, in real time. A journey that cannot get there falls back to the
// jump and says so in the log. Box fights keep `box auto on`; a `story mount` is a walk to the
// scene's vehicle and F.
//
// It touches neither hw.mjs, the page nor the core: an init script wraps the page's `window.hw`
// bridge (clock, story panel, toasts, voice, music, console) and logs the snapshot every N frames.
// Filming is cutscenes.mjs's: the DevTools screencast, every picture placed on the game clock,
// so the video is real time whatever the frame rate. The sound track is rebuilt on the game clock
// from what the page was told to play: the voice takes and the score (not the synthesised effects).
//
// The parts, in playthrough/: script.mjs (what is played: the scenes, the days' blocks, the
// steps), play.mjs (playing it on a page), page.mjs (the logger and the driver in the page),
// route.mjs (routes over the road network), film.mjs (the video, frames and contact sheets),
// analyse.mjs (the checks on the log) and report.mjs (report.html, findings.json, tasks-draft.md).
import fs from 'node:fs'
import path from 'node:path'
import { spawnSync } from 'node:child_process'
import { HARNESS, needBuild, serve } from './lib/serve.mjs'
import { launch } from './lib/browser.mjs'
import { options } from './lib/args.mjs'
import { DAYS_PARTS, sceneIds, sceneInfo } from './playthrough/script.mjs'
import { play } from './playthrough/play.mjs'
import { encode, extractFrames, sheets } from './playthrough/film.mjs'
import { analyse } from './playthrough/analyse.mjs'
import { writeReport } from './playthrough/report.mjs'

const OUT = process.env.PLAYTHROUGH_OUT || path.join(HARNESS, 'out', 'playthrough')

// ------------------------------------------------------------------ options
const { flag, has } = options()
const [W, H] = flag('size', '1280x720').split('x').map(Number)
const continuous = has('continuous')
const sceneArg = flag('scene', '')
const untilArg = flag('until', '')
const EVERY = Number(flag('every', '3'))
const keepFrames = has('keep-frames')
const noTravel = has('no-travel')
const stopOnFail = has('stop-on-fail')
const clockRun = has('clock')
const perfOn = has('perf')
const analyseBatch = flag('analyse', null) || flag('analyze', null)
const reportBatch = flag('report', null)
const sheetsBatch = flag('sheets', null)
const MAX_MIN = Number(flag('max-minutes', continuous ? '300' : '45'))
const batch = flag('batch', `webgpu-${new Date().toISOString().slice(0, 10)}`)

// ------------------------------------------------------------------ main
// the page and the batch folder (contact sheets show the batch's frames)
const server = () => serve({ mounts: { '/__pt/': OUT } })
const browser = () => launch({ autoplay: true })

async function finish(browser, base, bdir, d, label, shot, extra) {
  const dir = path.join(bdir, d)
  const enc = encode(dir, shot, { width: W, height: H })
  const meta = { label, client: 'webgpu', size: `${W}x${H}`, made: new Date().toISOString(), seconds: Math.round(enc.total * 10) / 10, realSeconds: shot.realSeconds, loadSeconds: shot.loadSeconds, frames: enc.frames, audio: enc.audioNote, warnings: shot.warnings, chapters: shot.chapters, finished: shot.chapters.length > 0 && shot.chapters.every((c) => c.finished), travel: !noTravel, every: EVERY, toolFallbacks: shot.toolFallbacks, toolFallbackKinds: shot.toolFallbackKinds, daysRetries: shot.daysRetries, searchesStood: shot.searchesStood, clockRun, perf: shot.perf, ...extra }
  meta.mb = Math.round((fs.statSync(path.join(dir, 'video.mp4')).size / 1048576) * 10) / 10
  meta.mbSmall = fs.existsSync(path.join(dir, 'video-small.mp4')) ? Math.round((fs.statSync(path.join(dir, 'video-small.mp4')).size / 1048576) * 10) / 10 : 0
  fs.writeFileSync(path.join(dir, 'meta.json'), JSON.stringify(meta, null, 1))
  if (!keepFrames) fs.rmSync(path.join(dir, '.work'), { recursive: true, force: true })
  extractFrames(dir)
  await sheets(browser, base, dir, `${path.basename(bdir)}/${d}`)
  const f = analyse(dir, d)
  fs.writeFileSync(path.join(dir, 'findings.json'), JSON.stringify(f, null, 1))
  writeReport(bdir)
  console.log(`   ${d}: ${meta.seconds} s of video, ${meta.mb} MB (${meta.mbSmall} MB small), ${enc.frames} frames, ${enc.audioNote}; ${f.filter((x) => x.source !== 'tool').length} findings in the game (${f.filter((x) => x.source !== 'tool' && x.severity === 'high').length} high), ${f.filter((x) => x.source === 'tool').length} the tool's; ${meta.toolFallbacks ?? '?'} tool fallbacks; ${meta.realSeconds} s to film`)
}

if (analyseBatch || reportBatch || sheetsBatch) {
  const bdir = path.join(OUT, analyseBatch || reportBatch || sheetsBatch)
  if (!fs.existsSync(bdir)) { console.error('no batch ' + bdir); process.exit(2) }
  const dirs = fs.readdirSync(bdir, { withFileTypes: true }).filter((d) => d.isDirectory() && fs.existsSync(path.join(bdir, d.name, 'meta.json'))).map((d) => d.name)
  if (sheetsBatch) {
    const { server: srv, base } = await server()
    const b = await browser()
    for (const d of dirs) { extractFrames(path.join(bdir, d)); await sheets(b, base, path.join(bdir, d), `${path.basename(bdir)}/${d}`) }
    await b.close(); srv.close()
  }
  if (analyseBatch) for (const d of dirs) { const f = analyse(path.join(bdir, d), d); fs.writeFileSync(path.join(bdir, d, 'findings.json'), JSON.stringify(f, null, 1)); console.log(`${d}: ${f.filter((x) => x.source !== 'tool').length} findings in the game, ${f.filter((x) => x.source === 'tool').length} the tool's`) }
  const r = writeReport(bdir)
  console.log(`report: ${path.join(bdir, 'report.html')} (${r.n} findings in the game: ${r.counts.high} high, ${r.counts.med} med, ${r.counts.low} low; ${r.tool} the tool's)`)
} else {
  const ids = sceneIds()
  const wantList = sceneArg ? sceneArg.split(',').map((s) => s.trim()).filter(Boolean) : []
  let todo
  if (continuous) {
    const from = wantList.length ? ids.findIndex((id) => id.startsWith(wantList[0])) : 0
    const to = untilArg ? ids.findIndex((id) => id.startsWith(untilArg)) : ids.length - 1
    if (from < 0 || to < 0) { console.error('no such scene'); process.exit(2) }
    // (the days' errands, `days-*`, are played inside the days parts, not as scenes of their own)
    todo = ids.slice(from, to + 1).filter((id) => !id.startsWith('days-')).map(sceneInfo)
    // the days before the fair, between the scenes they come between
    for (const p of DAYS_PARTS) {
      const i = todo.findIndex((s) => s.id === p.after)
      if (i >= 0 && todo.some((s) => s.id === p.until)) todo.splice(i + 1, 0, { id: p.id, title: p.title, stages: [], days: Number(p.id.slice(-1)), until: p.until })
    }
  } else todo = (wantList.length ? ids.filter((id) => wantList.some((w) => id.startsWith(w))) : ids).map(sceneInfo)
  if (!todo.length) { console.error('no such scene: ' + sceneArg); process.exit(2) }
  needBuild()
  if (spawnSync('ffmpeg', ['-version']).status !== 0) { console.error('ffmpeg is needed'); process.exit(2) }
  const bdir = path.join(OUT, batch)
  fs.mkdirSync(bdir, { recursive: true })
  const { server: srv, base } = await server()
  const b = await browser()
  const T0 = Date.now()
  let failed = 0
  const jobs = continuous ? [{ d: 'continuous', scenes: todo }] : todo.map((s) => ({ d: s.id, scenes: [s] }))
  for (const j of jobs) {
    try {
      const shot = await play(b, base, j.scenes, path.join(bdir, j.d), j.d, { width: W, height: H, every: EVERY, maxMin: MAX_MIN, noTravel, continuous, stopOnFail, clockRun, perfOn })
      await finish(b, base, bdir, j.d, j.d, shot, { continuous, scenes: j.scenes.map((s) => s.id), title: j.scenes.length === 1 ? j.scenes[0].title : `${j.scenes[0].id} onwards` })
    } catch (e) {
      failed++
      console.log(`   FAILED ${j.d}: ${String(e.stack || e).slice(0, 900)}`)
    }
  }
  await b.close()
  srv.close()
  const r = writeReport(bdir)
  console.log(`batch ${batch}: ${jobs.length} runs in ${Math.round((Date.now() - T0) / 60000)} min; ${r.n} findings in the game (${r.counts.high} high, ${r.counts.med} med, ${r.counts.low} low); ${r.tool} the tool's`)
  console.log(`report: ${path.join(bdir, 'report.html')}`)
  process.exit(failed ? 1 : 0)
}
