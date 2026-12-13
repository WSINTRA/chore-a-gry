#!/usr/bin/env node
// The animation audit: every animated action measured, compared with the recorded baseline. A
// periodic check, not a gate: never part of `cargo test`'s default run, a build or the deploy.
// See docs/anim.md.
//
//   node anim.mjs                       the pose layer (headless, the core's ignored test `animqa`),
//                                       compared with anim/baseline.txt -> out/anim/report.md
//   node anim.mjs --only 'moto.*,foot.run'   some checks (a trailing * matches the rest)
//   node anim.mjs --screen              and the screen layer (the real client in the browser: a
//                                       few actions; needs a build) with its contact sheets
//   node anim.mjs --bless               run everything twice, measure the run-to-run noise, and
//                                       write the baseline from the first (tolerances from the
//                                       noise); with --only, only those checks' lines are replaced
//   node anim.mjs --noise               run twice and report the noise, baseline untouched
//   node anim.mjs --from out/anim/pose.txt   compare a kept run again, without running
//   harness/remote.sh anim [args]       the same on the build machine (CAG_SLOT=animqa); out/anim
//                                       and the baseline come back
//
// The exit code says only whether it ran (0) or could not (1): worse numbers are the report's.
import fs from 'node:fs'
import path from 'node:path'
import { spawnSync } from 'node:child_process'
import { HARNESS, ROOT, WEB, needBuild, serve } from './lib/serve.mjs'
import { options } from './lib/args.mjs'

const { flag, has } = options()
const only = (flag('only', '') || '').split(',').map((s) => s.trim()).filter(Boolean)
const bless = has('bless'), noise = has('noise') || bless, screen = has('screen'), from = flag('from', null)
const OUT = path.join(HARNESS, 'out', 'anim')
const BASE = path.join(HARNESS, 'anim', 'baseline.txt')
fs.mkdirSync(OUT, { recursive: true })

const wanted = (name) => !only.length || only.some((o) => (o.endsWith('*') ? name.startsWith(o.slice(0, -1)) : name === o || name.startsWith(o + '.')))

// ---------------------------------------------------------------- the two layers
function poseLayer(file) {
  const t0 = Date.now()
  const env = { ...process.env, ANIMQA_OUT: file, ANIMQA_ONLY: only.join(',') }
  console.log(`$ cargo test -p chore_core --release --lib animqa -- --ignored${only.length ? `   (ANIMQA_ONLY=${only.join(',')})` : ''}`)
  const r = spawnSync('cargo', ['test', '-p', 'chore_core', '--release', '--lib', 'animqa', '--', '--ignored', '--nocapture', '--test-threads', '1'], { cwd: path.join(ROOT, 'core'), env, stdio: ['ignore', 'inherit', 'inherit'] })
  if (r.status !== 0) { console.error('the pose layer did not run'); process.exit(1) }
  console.log(`  (${Math.round((Date.now() - t0) / 1000)} s)`)
  return read(file)
}

async function screenLayer(file) {
  needBuild(WEB)
  const { launch, openGame } = await import('./lib/browser.mjs')
  const { screenLayer: run } = await import('./anim/screen.mjs')
  const { server, base } = await serve({ web: WEB, music: 'none' })
  const browser = await launch({})
  try {
    const lines = await run(browser, base, OUT, wanted, openGame)
    fs.writeFileSync(file, lines.map((l) => [l.check, l.name, l.value.toFixed(3), l.unit, l.better, l.at].join('\t')).join('\n') + '\n')
  } finally { await browser.close(); server.close() }
  return read(file)
}

// ---------------------------------------------------------------- reading and writing
// a run's lines: Map "check metric" -> { check, name, value, unit, better, at }
function read(file) {
  const m = new Map()
  for (const l of fs.readFileSync(file, 'utf8').split('\n')) {
    if (!l || l.startsWith('#')) continue
    const [check, name, value, unit, better, at = ''] = l.split('\t')
    m.set(`${check} ${name}`, { check, name, value: Number(value), unit, better, at })
  }
  return m
}

// the baseline: "check metric value unit better tolerance noise", a line a measure
function readBase() {
  const m = new Map()
  if (!fs.existsSync(BASE)) return m
  for (const l of fs.readFileSync(BASE, 'utf8').split('\n')) {
    if (!l.trim() || l.startsWith('#')) continue
    const [check, name, value, unit, better, tol, nz] = l.trim().split(/\s+/)
    m.set(`${check} ${name}`, { check, name, value: Number(value), unit: unit === '-' ? '' : unit, better, tol: Number(tol), noise: Number(nz) })
  }
  return m
}

// The least change that counts, by unit: a frame's worth for a time, half a centimetre, a
// degree... (chosen: under these a change is not one anybody would see), and never under 5% of
// the value nor 3 times the run-to-run noise.
const FLOOR = { cm: 0.5, deg: 1, 'm/s3': 1, 'm/s2': 0.2, 'cm/s': 1, '%': 1, s: 0.034, px: 0.5, x: 0.05, grey: 0.2, '': 0.5 }
const tolerance = (unit, value, nz) => Math.max(FLOOR[unit] ?? 0.5, 0.05 * Math.abs(value), 3 * nz)

function writeBase(runs, noiseOf) {
  const old = readBase()
  // (with --only, the other checks' lines are kept as they were)
  const keep = [...old.values()].filter((b) => !wanted(b.check))
  const fresh = [...runs[0].values()].map((x) => ({ ...x, noise: noiseOf.get(`${x.check} ${x.name}`) ?? 0 }))
  const all = [...keep, ...fresh.map((x) => ({ ...x, tol: tolerance(x.unit, x.value, x.noise) }))]
  all.sort((a, b) => (a.check === b.check ? 0 : a.check < b.check ? -1 : 1))
  const w = (s, n) => String(s).padEnd(n)
  const text = [
    '# The animation audit\'s baseline (harness/docs/anim.md): today\'s animation, warts and all.',
    '# check  measure  value  unit  better  tolerance  noise (run to run). Re-bless: node harness/anim.mjs --bless',
    '# (say in the commit message which checks moved and why, as for the told goldens)',
    ...all.map((b) => `${w(b.check, 34)} ${w(b.name, 28)} ${w(b.value.toFixed(3), 10)} ${w(b.unit || '-', 5)} ${w(b.better, 6)} ${w(b.tol.toFixed(3), 8)} ${b.noise.toFixed(3)}`),
  ].join('\n') + '\n'
  fs.writeFileSync(BASE, text)
  console.log(`wrote ${path.relative(process.cwd(), BASE)} (${all.length} lines)`)
}

// ---------------------------------------------------------------- comparing
function compare(run, base) {
  const rows = []
  for (const [k, x] of run) {
    const b = base.get(k)
    if (!b) { rows.push({ ...x, kind: 'new' }); continue }
    const d = x.value - b.value, tol = b.tol || tolerance(x.unit, b.value, 0)
    let kind = 'same'
    if (Math.abs(d) > tol) kind = b.better === 'lower' ? (d > 0 ? 'worse' : 'better') : b.better === 'higher' ? (d < 0 ? 'worse' : 'better') : 'changed'
    rows.push({ ...x, base: b.value, d, tol, kind, sev: Math.abs(d) / tol })
  }
  for (const [k, b] of base) if (!run.has(k) && wanted(b.check)) rows.push({ ...b, kind: 'missing' })
  return rows
}

// How bad a measure is today, for the findings (chosen, harness/docs/anim.md "Findings"): the
// value at which each starts to show, so that value / that ranks unlike measures together.
const BAD = {
  pose_pop_cm: 4, root_pop_cm: 4, rot_pop_deg: 12, parts_pop_cm: 4, body_pop_cm: 4, jerk_peak: 3000,
  foot_slide_cm_s: 8, foot_slide_peak_cm_s: 60, hoof_slide_cm_s: 8, sink_cm: 2, float_cm: 4,
  knee_backward_deg: 5, bone_stretch_pct: 3, wrist_in_trunk_cm: 2, shins_cross_cm: 2,
  hand_goal_max_cm: 4, grip_l_max_cm: 4, grip_r_max_cm: 4, seat_max_cm: 8, peg_l_max_cm: 8, peg_r_max_cm: 8,
  wheel_sink_cm: 2, wheel_float_cm: 3, hoof_wheel_sink_cm: 3, feet_sink_cm: 3, feet_float_cm: 5,
  drawn_off_max_cm: 25, facing_lag_max_deg: 40, screen_off_pct: 5,
  fig_pop_ratio: 4, frame_pop_ratio: 4, timeouts: 0.5, frames_off_step: 0.5,
}
const badOf = (x) => BAD[x.name] ?? (/\.(pose|root)_pop_cm$/.test(x.name) ? 4 : /\.rot_pop_deg$/.test(x.name) ? 12 : null)

function report(run, rows, nz) {
  const by = (k) => rows.filter((r) => r.kind === k).sort((a, b) => (b.sev ?? 0) - (a.sev ?? 0))
  const worse = by('worse'), better = by('better'), changed = by('changed'), missing = by('missing'), added = by('new')
  const checks = [...new Set([...run.values()].map((x) => x.check))]
  const undriven = [...run.values()].filter((x) => x.name === 'driven' && x.value < 1)
  const f = (v) => (Math.abs(v) >= 100 ? v.toFixed(0) : Math.abs(v) >= 10 ? v.toFixed(1) : v.toFixed(2))
  const line = (r) => `| ${r.check} | ${r.name} | ${f(r.base)} | ${f(r.value)} ${r.unit} | ${r.d > 0 ? '+' : ''}${f(r.d)} | ${f(r.tol)} | ${r.at || ''} |`
  const head = '| check | measure | baseline | now | change | tolerance | where |\n|---|---|---|---|---|---|---|'
  const findings = [...run.values()].filter((x) => x.better === 'lower' && badOf(x)).map((x) => ({ ...x, ratio: x.value / badOf(x) })).sort((a, b) => b.ratio - a.ratio)
  const md = [
    '# Animation audit',
    '',
    `${new Date().toISOString()}: ${checks.length} checks, ${run.size} measures; against \`harness/anim/baseline.txt\`: **${worse.length} worse**, ${better.length} better, ${changed.length} changed (no better way), ${missing.length} missing, ${added.length} new.`,
    undriven.length ? `\nNot driven this run (the script did not reach its marks): ${undriven.map((x) => `${x.check} (${x.at})`).join('; ')}` : '',
    '',
    '## Worse (worst first)', '', worse.length ? head + '\n' + worse.map(line).join('\n') : 'Nothing.',
    '', '## Better', '', better.length ? head + '\n' + better.map(line).join('\n') : 'Nothing.',
    '', '## Changed (measures with no better way: timings, liveliness, lean ratio)', '', changed.length ? head + '\n' + changed.map(line).join('\n') : 'Nothing.',
    missing.length ? `\n## Missing\n\n${missing.map((r) => `- ${r.check} ${r.name}`).join('\n')}` : '',
    added.length ? `\n## New (not in the baseline)\n\n${added.length} measures, e.g. ${added.slice(0, 8).map((r) => `${r.check} ${r.name}`).join(', ')}` : '',
    '', '## Worst today (value over where it starts to show: `BAD` in anim.mjs)', '',
    '| # | check | measure | value | starts to show | where |\n|---|---|---|---|---|---|',
    ...findings.slice(0, 40).map((x, i) => `| ${i + 1} | ${x.check} | ${x.name} | ${f(x.value)} ${x.unit} | ${badOf(x)} | ${x.at} |`),
    nz ? `\n## Run-to-run noise\n\n${nz}` : '',
    fs.readdirSync(OUT).some((n) => n.startsWith('screen.') && n.endsWith('.png')) ? `\n## Contact sheets (screen layer)\n\n${fs.readdirSync(OUT).filter((n) => n.startsWith('screen.') && n.endsWith('.png')).map((n) => `![${n}](${n})`).join('\n')}` : '',
  ].join('\n')
  fs.writeFileSync(path.join(OUT, 'report.md'), md + '\n')
  console.log(`\n${checks.length} checks, ${run.size} measures: ${worse.length} worse, ${better.length} better, ${changed.length} changed, ${missing.length} missing, ${added.length} new`)
  for (const r of worse.slice(0, 15)) console.log(`  WORSE  ${r.check} ${r.name}: ${f(r.base)} -> ${f(r.value)} ${r.unit} (tolerance ${f(r.tol)}) ${r.at || ''}`)
  if (undriven.length) console.log(`  not driven: ${undriven.map((x) => x.check).join(', ')}`)
  console.log(`  ${path.relative(process.cwd(), path.join(OUT, 'report.md'))}`)
}

// ---------------------------------------------------------------- the run
async function once(tag) {
  const run = from ? read(from) : poseLayer(path.join(OUT, `pose${tag}.txt`))
  if (screen && !from) for (const [k, v] of await screenLayer(path.join(OUT, `screen${tag}.txt`))) run.set(k, v)
  return run
}

const runs = [await once('')]
let nzText = '', nzOf = new Map()
if (noise && !from) {
  runs.push(await once('-2'))
  const rows = []
  for (const [k, a] of runs[0]) {
    const b = runs[1].get(k)
    const d = b ? Math.abs(a.value - b.value) : NaN
    nzOf.set(k, Number.isFinite(d) ? d : 0)
    rows.push({ ...a, d })
  }
  const moved = rows.filter((r) => !(r.d === 0))
  const byName = new Map()
  for (const r of rows) { const n = r.check.startsWith('screen.') ? `screen ${r.name}` : r.name; const e = byName.get(n) || { n: 0, moved: 0, most: 0 }; e.n++; if (r.d > 0 || Number.isNaN(r.d)) e.moved++; e.most = Math.max(e.most, Number.isFinite(r.d) ? r.d : Infinity); byName.set(n, e) }
  nzText = `Two runs, ${rows.length} measures: ${moved.length} differ.\n\n| measure | lines | lines that differ | most |\n|---|---|---|---|\n` + [...byName].map(([n, e]) => `| ${n} | ${e.n} | ${e.moved} | ${e.most.toFixed(3)} |`).join('\n')
  fs.writeFileSync(path.join(OUT, 'noise.md'), nzText + '\n')
  console.log(`\nrun-to-run: ${moved.length} of ${rows.length} measures differ (out/anim/noise.md)`)
}
if (bless) writeBase(runs, nzOf)
report(runs[0], compare(runs[0], readBase()), nzText)
