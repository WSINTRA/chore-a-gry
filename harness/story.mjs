#!/usr/bin/env node
// The story pipeline in one command (docs/STORY_PIPELINE.md). Run from the repository root:
//
//   node harness/story.mjs [all|<scene>...] [--no-build] [--no-run] [--local]
//       (a) check every story file, (b) build the game with the story compiled in, (c) write the
//       voice scripts, (d) write a harness scenario per scene, (e) run the scenes' scenarios and
//       gather their contact sheets, (f) write the status table harness/out/story/status.md.
//       (a), (c) and (d) are one step (`remote.sh story`); it stops the pipeline on any error.
//   node harness/story.mjs status             only (f), from what is on disk
//   node harness/story.mjs looked <scene...>  record that you have looked at a scene's contact sheet
//
// Everything heavy runs on the build machine through harness/remote.sh with the slot in CAG_SLOT
// (default "story"); --local runs it on this machine instead (cargo and the harness here).
import fs from 'node:fs'
import path from 'node:path'
import crypto from 'node:crypto'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const ROOT = path.resolve(HERE, '..')
const OUT = path.join(HERE, 'out', 'story')
const argv = process.argv.slice(2)
const flag = (name, dflt) => { const i = argv.indexOf('--' + name); if (i < 0) return dflt; const v = argv[i + 1]; argv.splice(i, 2); return v }
const has = (name) => { const i = argv.indexOf('--' + name); if (i < 0) return false; argv.splice(i, 1); return true }
// `--client webgpu` is still taken, and ignored, so that old command lines work (as in hw.mjs)
const oldClient = flag('client', 'webgpu')
if (oldClient !== 'webgpu') { console.error(`--client ${oldClient}: the WebGL (Fyrox) client is retired; the game is the WebGPU client`); process.exit(2) }
const local = has('local'), noBuild = has('no-build'), noRun = has('no-run')
const env = { ...process.env, CAG_SLOT: process.env.CAG_SLOT || 'story' }

function sh(cmd, args, opts = {}) {
  console.log(`$ ${cmd} ${args.join(' ')}`)
  const r = spawnSync(cmd, args, { cwd: ROOT, env, stdio: 'inherit', ...opts })
  return r.status === 0
}

// The story files, as one hash: a build made from other files is not "compiled".
function storyHash() {
  const files = ['story/cast.txt', 'story/words.txt', 'story/rules.txt', 'story/music.txt', 'story/mouth/tracks.txt', 'story/mouth/visemes.txt', ...fs.readdirSync(path.join(ROOT, 'story/scenes')).filter((f) => f.endsWith('.txt')).sort().map((f) => 'story/scenes/' + f)]
  const h = crypto.createHash('sha1')
  for (const f of files) { h.update(f); h.update(fs.readFileSync(path.join(ROOT, f))) }
  return h.digest('hex').slice(0, 12)
}
const fileHash = (p) => fs.existsSync(p) ? crypto.createHash('sha1').update(fs.readFileSync(p)).digest('hex').slice(0, 12) : ''
const readJson = (p) => { try { return JSON.parse(fs.readFileSync(p, 'utf8')) } catch (e) { return null } }
const scenarioDir = (c, id) => path.join(HERE, 'out', c === 'webgpu' ? 'webgpu' : '', 'story-' + id)

function scenes() {
  const tsv = path.join(OUT, 'scenes.tsv')
  if (!fs.existsSync(tsv)) return []
  return fs.readFileSync(tsv, 'utf8').trim().split('\n').filter(Boolean).map((l) => { const [id, title, errors, warnings, takes, recorded, shots] = l.split('\t'); return { id, title, errors: +errors, warnings: +warnings, takes: +takes, recorded: +recorded, shots: +shots } })
}

function looked() {
  const p = path.join(ROOT, 'story', 'looked.txt')
  const m = {}
  if (fs.existsSync(p)) for (const l of fs.readFileSync(p, 'utf8').split('\n')) { const q = l.trim().split(/\s+/); if (q.length >= 3 && !l.startsWith('#')) m[q[0] + ' ' + q[1]] = q[2] }
  return m
}

function status() {
  const list = scenes()
  const build = readJson(path.join(OUT, 'build.json')) || {}
  const hash = storyHash()
  const seen = looked()
  const rows = []
  for (const s of list) {
    const runs = []
    const lookedAt = []
    for (const c of ['webgpu']) {
      const r = readJson(path.join(scenarioDir(c, s.id), 'report.json'))
      if (!r) continue
      const ok = r.failed ? 'FAILED' : 'pass'
      runs.push(`${c} ${ok} (${r.checks.filter((k) => k.ok).length}/${r.checks.length})`)
      const sheet = fileHash(path.join(scenarioDir(c, s.id), 'contact.png'))
      const mark = seen[s.id + ' ' + c]
      lookedAt.push(`${c} ${mark === sheet ? r.shots.length + '/' + r.shots.length : mark ? 'stale' : '0/' + r.shots.length}`)
    }
    const compiled = Object.entries(build).filter(([, v]) => v === hash).map(([c]) => c)
    rows.push(`| ${s.id} | ${s.title} | ${s.errors ? `**${s.errors} errors**` : 'yes'}${s.warnings ? `, ${s.warnings} warnings` : ''} | ${compiled.length ? compiled.join(', ') : 'no'} | ${runs.join('; ') || 'not run'} | ${s.recorded}/${s.takes} | ${lookedAt.join('; ') || '-'} | harness/out/story/${s.id}.png |`)
  }
  const needed = fs.existsSync(path.join(OUT, 'needed-places.txt')) ? fs.readFileSync(path.join(OUT, 'needed-places.txt'), 'utf8').trim().split('\n').filter(Boolean).map((l) => l.split('\t')) : []
  const issues = fs.existsSync(path.join(OUT, 'check.txt')) ? fs.readFileSync(path.join(OUT, 'check.txt'), 'utf8').trim() : ''
  const md = [
    '# Story status',
    '',
    `Made by \`node harness/story.mjs\` (docs/STORY_PIPELINE.md). Story files ${hash}.`,
    '',
    '| Scene | Title | Validated | Compiled into | Scenario | Lines recorded | Shots looked at | Contact sheet |',
    '| --- | --- | --- | --- | --- | --- | --- | --- |',
    ...rows,
    '',
    '## Places the story needs that the map does not have yet',
    '',
    ...(needed.length ? ['| Scene | Place | Stands in for it | Missing in |', '| --- | --- | --- | --- |', ...needed.map((n) => `| ${n[0]} | ${n[1]} | ${n[2]} | ${n[3]} town |`)] : ['None.']),
    '',
    '## Checker output',
    '',
    issues ? '```\n' + issues + '\n```' : 'Clean.',
    '',
  ].join('\n')
  fs.mkdirSync(OUT, { recursive: true })
  fs.writeFileSync(path.join(OUT, 'status.md'), md)
  console.log(md)
}

const [cmd, ...rest] = argv
if (cmd === 'status') {
  status()
} else if (cmd === 'looked') {
  const p = path.join(ROOT, 'story', 'looked.txt')
  let lines = fs.existsSync(p) ? fs.readFileSync(p, 'utf8').split('\n').filter((l) => l.trim()) : ['# scene client contact-sheet-hash: someone looked at this contact sheet (node harness/story.mjs looked <scene>)']
  for (const id of rest) {
    for (const c of ['webgpu']) {
      const h = fileHash(path.join(scenarioDir(c, id), 'contact.png'))
      if (!h) continue
      lines = lines.filter((l) => !l.startsWith(`${id} ${c} `))
      lines.push(`${id} ${c} ${h}`)
      console.log(`looked: ${id} on ${c} (${h})`)
    }
  }
  const head = lines.filter((l) => l.startsWith('#'))
  fs.writeFileSync(p, [...head, ...lines.filter((l) => !l.startsWith('#')).sort()].join('\n') + '\n')
  status()
} else {
  // (a) check, (c) voice scripts, (d) scenarios
  const gen = local
    ? sh('cargo', ['test', '-p', 'chore_core', '--release', '--lib', 'story_pipeline', '--', '--ignored', '--nocapture'])
    : sh('harness/remote.sh', ['story'])
  if (!gen) { console.error('the story files have errors (above, and in harness/out/story/check.txt): fix them and run again'); status(); process.exit(1) }
  // (a scene of barks, days-neighbours, is never played as a scene: it has no scenario)
  const all = scenes().map((s) => s.id).filter((id) => fs.existsSync(path.join(HERE, 'scenarios', `story-${id}.hw`)))
  // (the scenes asked for are every word that is not a command: `story.mjs 02-the-green`)
  const asked = cmd === undefined ? [] : argv
  const want = !asked.length || asked.includes('all') ? all : all.filter((id) => asked.some((r) => id === r || id.startsWith(r)))
  if (asked.length && !asked.includes('all') && !want.length) { console.error(`no scene ${asked.join(' ')} (scenes: ${all.join(' ')})`); process.exit(1) }
  // (b) compile the story into the game
  if (!noBuild) {
    const ok = local ? sh('node', ['hw.mjs', 'build', '--no-test'], { cwd: HERE }) : sh('harness/remote.sh', ['build', '--no-test'])
    if (!ok) { console.error('the build failed'); process.exit(1) }
    const b = readJson(path.join(OUT, 'build.json')) || {}
    b.webgpu = storyHash()
    fs.writeFileSync(path.join(OUT, 'build.json'), JSON.stringify(b, null, 1) + '\n')
  }
  // (e) play every scene, and its contact sheet
  let failed = false
  if (!noRun && want.length) {
    const names = want.map((id) => 'story-' + id)
    const ok = local ? sh('node', ['hw.mjs', 'run', ...names], { cwd: HERE }) : sh('harness/remote.sh', ['run', ...names])
    failed = !ok
    for (const id of want) {
      const sheet = path.join(scenarioDir('webgpu', id), 'contact.png')
      if (fs.existsSync(sheet)) fs.copyFileSync(sheet, path.join(OUT, `${id}.png`))
    }
  }
  // (f)
  status()
  process.exit(failed ? 1 : 0)
}
