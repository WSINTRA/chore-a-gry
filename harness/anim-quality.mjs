#!/usr/bin/env node
// The movement-quality harness: how the characters move, as numbers. See docs/animq.md.
//
//   node anim-quality.mjs [--batch locomotion,stance] [--only run,sprint] [--name main]
//                                          play the movement suite (animq/suite.mjs) on the built
//                                          game and measure it -> out/animq/<name>/results.json,
//                                          table.md, and the headline scores printed
//   node anim-quality.mjs --against animq/baselines/93a66e1.json
//                                          the same, with the "do no harm" checks against that
//                                          run and the comparison printed (the default is
//                                          animq/baselines/reference.json if it is there)
//   node anim-quality.mjs --save <file>    also keep the results at <file> (a baseline)
//   node anim-quality.mjs --compare <a.json> <b.json>
//                                          two runs side by side (no game needed)
//   node anim-quality.mjs --from out/animq/<name> [--name again]
//                                          measure again from the frames a run kept (--frames),
//                                          without the game: after a change to the measures
//   node anim-quality.mjs --feel <folder>  the feel tests' own record (`FEEL_OUT=<folder> cargo
//                                          test -p chore_core --release --lib feel_record --
//                                          --ignored`: fixed.csv, real.csv, slow.csv) by the same
//                                          measures: how far he is drawn from where he is and how
//                                          the camera frames him, in each of its three regimes
//   node anim-quality.mjs --list           the batches and their movements
//   node anim-quality.mjs --selftest       the unit tests of the measuring maths
//
// Options: --headed, --capped (the browser's 60 frames a second: by default it draws as fast as
// it can; the game steps 1/60 s a frame either way, so the measures are the same), --quality
// low|medium|high (low by default: the picture is not what is measured), --frames (keep every
// frame of every movement in out/animq/<name>/frames/, for looking into one), --query wind=0 (more
// for the page's address: a rule off, `harness/docs/blend.md`)
import fs from 'node:fs'
import path from 'node:path'
import { spawnSync } from 'node:child_process'
import { HARNESS, WEB, needBuild, serve } from './lib/serve.mjs'
import { launch, onErrors, openGame } from './lib/browser.mjs'
import { options } from './lib/args.mjs'
import { BATCHES, SETUP } from './animq/suite.mjs'
import { hold, install, record } from './animq/page.mjs'
import { analyse, headline } from './animq/analyse.mjs'
import { compareRuns, tableMd, printHeadline, strip } from './animq/report.mjs'
import { regimes } from './animq/feel.mjs'

const { argv, flag, has } = options()
// more for the page's address (--query wind=0)
const MORE = flag('query', null)
const OUT = path.join(HARNESS, 'out', 'animq')
const read = (f) => JSON.parse(fs.readFileSync(f, 'utf8'))

if (has('list')) {
  for (const [b, ms] of Object.entries(BATCHES)) { console.log(b); for (const m of ms) console.log(`  ${m.id.padEnd(14)} ${m.title}${m.needs ? '  (not in builds before it)' : ''}`) }
  process.exit(0)
}
if (has('selftest')) {
  const r = spawnSync(process.execPath, ['--test', path.join(HARNESS, 'animq')], { stdio: 'inherit' })
  process.exit(r.status ?? 1)
}
const feelDir = flag('feel', null)
if (feelDir) {
  const r = regimes(feelDir)
  console.log('The feel record by regime (harness/docs/blend.md): drawn against simulated, and the framing')
  for (const x of r) console.log(`  ${x.regime.padEnd(6)} frames ${String(x.frames).padStart(5)}  root lag ${x.root_lag_cm} cm (max ${x.root_lag_max_cm})  heading off max ${x.heading_off_max_deg} deg  off screen ${x.off_screen_pct}%  out of centre ${x.out_of_centre_pct}%  worst in ${x.worst_seg}`)
  fs.writeFileSync(path.join(feelDir, 'regimes.json'), JSON.stringify(r, null, 1))
  process.exit(0)
}
if (has('compare')) {
  const [a, b] = argv
  if (!a || !b) { console.error('--compare <a.json> <b.json>'); process.exit(2) }
  console.log(compareRuns(read(a), read(b)).text)
  process.exit(0)
}

const name = flag('name', 'run')
const batches = (flag('batch', '') || Object.keys(BATCHES).join(',')).split(',').filter(Boolean)
const only = (flag('only', '') || '').split(',').filter(Boolean)
const defaultRef = path.join(HARNESS, 'animq', 'baselines', 'reference.json')
const againstFile = flag('against', fs.existsSync(defaultRef) ? defaultRef : null)
const saveTo = flag('save', null)
// --build <hash>: what build this is, where the build's own stamp does not say (a copy of the
// tree with no history)
const buildName = flag('build', null)
const quality = flag('quality', 'low')
const keepFrames = has('frames')
const headed = has('headed'), capped = has('capped')
for (const b of batches) if (!BATCHES[b]) { console.error(`no batch "${b}" (${Object.keys(BATCHES).join(', ')})`); process.exit(2) }
const against = againstFile ? read(againstFile) : null

const from = flag('from', null)
const dir = path.join(OUT, name)
const results = []
const t0 = Date.now()
// one movement's record to its result
const measure = (m, b, rec, errors) => {
  const ref = against?.movements?.find((x) => x.id === m.id) ?? null
  let r
  try { r = analyse({ ...m, batch: b }, rec, ref) } catch (e) { r = { id: m.id, title: m.title, batch: b, missing: `analysis failed: ${String(e.stack || e).slice(0, 400)}`, checks: [], measures: {} } }
  r.errors = errors
  // a movement the build does not have (a command or a field it lacks): reported, not scored
  if ((errors.length || rec.timeouts.length) && m.needs) { r.missing = `not in this build (${[...errors, ...rec.timeouts.map((t) => 'never: ' + t)][0]})`; r.checks = []; r.score = {} }
  // (or an action it does not know: nothing of him moved)
  const moved = Object.values(r.measures?.transitions ?? {}).some((t) => t.curve && t.curve !== 'none' && (t.size_deg ?? 99) > 5)
  if (m.needs && !r.missing && (m.transitions ?? []).length && !moved) { r.missing = 'not in this build (nothing moved)'; r.checks = []; r.score = {} }
  r.strip = strip(rec)
  results.push(r)
  const sc = r.score ?? {}
  console.log(`  ${m.id.padEnd(14)} ${r.missing ? r.missing : `overall ${String(sc.overall).padStart(3)}  ` + Object.entries(sc).filter(([k]) => k !== 'overall').map(([k, v]) => `${k} ${v}`).join('  ')}${rec.timeouts.length && !r.missing ? '  TIMEOUT ' + rec.timeouts.join('; ') : ''}${errors.length && !r.missing ? '  ! ' + errors[0] : ''}`)
}
let version
if (from) {
  // the frames a run kept, measured again
  const old = read(path.join(from, 'results.json'))
  version = old.build
  for (const b of batches) for (const m of BATCHES[b].filter((m) => !only.length || only.includes(m.id))) {
    const f = path.join(from, 'frames', `${m.id}.json`)
    if (!fs.existsSync(f)) continue
    measure(m, b, read(f), old.movements.find((x) => x.id === m.id)?.errors ?? [])
  }
  if (path.resolve(from) !== path.resolve(dir)) { fs.rmSync(dir, { recursive: true, force: true }); fs.mkdirSync(dir, { recursive: true }) }
} else {
needBuild(WEB)
fs.rmSync(dir, { recursive: true, force: true })
fs.mkdirSync(dir, { recursive: true })
const { server, base } = await serve({ web: WEB, music: 'none' })
const browser = await launch({ headed, uncapped: !capped })
version = (() => { try { return read(path.join(WEB, 'pkg-webgpu', 'version.json')) } catch (e) { return {} } })()

for (const b of batches) {
  const list = BATCHES[b].filter((m) => !only.length || only.includes(m.id))
  if (!list.length) continue
  console.log(`== ${b}`)
  const page = await browser.newPage({ viewport: { width: 1280, height: 720 } })
  let errors = []
  onErrors(page, (t) => errors.push(t.slice(0, 300)), (e) => errors.push('PAGEERROR ' + e.slice(0, 300)))
  await hold(page)
  await openGame(page, base, { query: `quality=${quality}${MORE ? '&' + MORE : ''}`, timeout: 240000, polling: 50 })
  await install(page)
  await record(page, [...SETUP.map((c) => ['cmd', c]), ['wait', 0.8]])
  for (const m of list) {
    errors = []
    const rec = await record(page, m.steps)
    if (keepFrames) { fs.mkdirSync(path.join(dir, 'frames'), { recursive: true }); fs.writeFileSync(path.join(dir, 'frames', `${m.id}.json`), JSON.stringify(rec)) }
    measure(m, b, rec, errors)
  }
  await page.close()
}
await browser.close()
server.close()
}

if (buildName) version = { ...version, hash: buildName, dirty: false }
const run = { name, build: version, taken: new Date().toISOString(), seconds: Math.round((Date.now() - t0) / 1000), against: against ? { name: against.name, build: against.build } : null, headline: headline(results.filter((r) => !r.missing)), movements: results }
fs.writeFileSync(path.join(dir, 'results.json'), JSON.stringify(run, null, 1))
fs.writeFileSync(path.join(dir, 'table.md'), tableMd(run))
// (a kept baseline: a movement a line, so that two of them can be told apart line by line)
if (saveTo) {
  fs.mkdirSync(path.dirname(path.resolve(saveTo)), { recursive: true })
  const { movements, ...head } = run
  fs.writeFileSync(saveTo, `${JSON.stringify(head).slice(0, -1)},"movements":[\n${movements.map((m) => JSON.stringify(m)).join(',\n')}\n]}\n`)
}
console.log('')
console.log(printHeadline(run))
if (against) { const c = compareRuns(against, run); fs.writeFileSync(path.join(dir, 'compare.md'), c.text); console.log(c.text) }
console.log(`\n${path.relative(process.cwd(), path.join(dir, 'results.json'))}, table.md${against ? ', compare.md' : ''} (${run.seconds} s)`)
// a report, not a gate: the exit code says only whether the suite ran
const broken = results.filter((r) => r.missing && !/not in this build/.test(r.missing))
if (broken.length) { console.log(`\nnot measured: ${broken.map((r) => `${r.id} (${r.missing})`).join('; ')}`); process.exit(1) }
