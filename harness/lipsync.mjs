#!/usr/bin/env node
// Viseme tracks from the recorded takes with Rhubarb Lip Sync (harness/tasks/mouth.md M3).
// Run it through `harness/remote.sh lipsync [--take <id>] [--check]`, which fetches and checks
// Rhubarb on the build machine and passes its path here; not by hand.
//
//   node harness/lipsync.mjs --rhubarb <path> [--take <id>]... [--all] [--jobs 8]
//       for every take in voice/manifest.json whose track is missing or was made from another
//       recording (or every one with --all; only those named with --take): decode it to WAV
//       with ffmpeg, write its line (from the voice scripts, Romanes words by their respelling)
//       to a dialogue file, run `rhubarb -q -f tsv --extendedShapes GHX -d <txt> <wav>`, and
//       write story/mouth/visemes.txt
//   node harness/lipsync.mjs --check
//       every take in the manifest has a track made from the recording as it is now (exit 1 if not)
//
// story/mouth/visemes.txt, one line a take: `<take> <hash> <time><shape>...`, the hash the first
// 8 hex digits of the take file's SHA-1 and each pair a time in hundredths of a second and a
// Rhubarb shape letter (A-H, X) from then on: `01-out.l1 3fa2c1d0 0X14B19C31A...`. Compiled
// into the game by core/src/story/mouth.rs.
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import crypto from 'node:crypto'
import { spawn, spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const OUTF = path.join(ROOT, 'story', 'mouth', 'visemes.txt')
const HEAD = '# Viseme tracks (core/src/story/mouth.rs), made by harness/remote.sh lipsync (Rhubarb Lip Sync 1.13.0) from voice/takes: do not edit.\n# <take> <first 8 hex of the take file\'s sha1> <time in 1/100 s><Rhubarb shape A-H or X>...\n'

const argv = process.argv.slice(2)
const opt = (n) => { const i = argv.indexOf('--' + n); return i < 0 ? null : argv[i + 1] }
const takesWanted = argv.flatMap((a, i) => (argv[i - 1] === '--take' ? [a] : []))
const check = argv.includes('--check'), all = argv.includes('--all')
const jobs = Number(opt('jobs') || 8)
const rhubarb = opt('rhubarb')

const manifest = JSON.parse(fs.readFileSync(path.join(ROOT, 'voice', 'manifest.json'), 'utf8')).takes
const hashOf = (f) => crypto.createHash('sha1').update(fs.readFileSync(path.join(ROOT, 'voice', 'takes', f))).digest('hex').slice(0, 8)

function readTracks() {
  const m = new Map()
  if (!fs.existsSync(OUTF)) return m
  for (const l of fs.readFileSync(OUTF, 'utf8').split('\n')) {
    if (!l.trim() || l.startsWith('#')) continue
    const [id, h, t] = l.split(' ')
    m.set(id, { h, t: t || '' })
  }
  return m
}

// every take's line as spoken, from the voice scripts: Romanes words given by their respelling
// (a dictionary of English sounds is all Rhubarb has), and from the scene files for any other
function lineTexts() {
  const out = {}
  const dir = path.join(ROOT, 'voice', 'scripts')
  for (const f of fs.readdirSync(dir).filter((f) => f.endsWith('.txt'))) {
    let cur = null
    for (const l of fs.readFileSync(path.join(dir, f), 'utf8').split('\n')) {
      const m = /^(\w+)\s+(.*)$/.exec(l)
      if (!m) continue
      if (m[1] === 'take') { cur = { id: m[2].trim(), line: '', say: [] }; out[cur.id] = cur }
      else if (cur && m[1] === 'line') cur.line = m[2].trim()
      else if (cur && m[1] === 'romanes') {
        const r = /^(.+?)\s+=\s+([^,(]+)/.exec(m[2])
        if (r) cur.say.push([r[1].trim(), r[2].trim().toLowerCase().replace(/-/g, '')])
      }
    }
  }
  const text = {}
  for (const [id, c] of Object.entries(out)) {
    let s = c.line
    for (const [w, r] of c.say.sort((a, b) => b[0].length - a[0].length)) s = s.replace(new RegExp(`(?<![\\p{L}])${w.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}(?![\\p{L}])`, 'giu'), r)
    text[id] = s.replace(/[{}]/g, '').replace(/\|[^\s]*/g, '')
  }
  // scene files: `say <key> <who> "<text>"`
  const sdir = path.join(ROOT, 'story', 'scenes')
  for (const f of fs.readdirSync(sdir).filter((f) => f.endsWith('.txt'))) {
    const scene = f.replace(/\.txt$/, '')
    for (const l of fs.readFileSync(path.join(sdir, f), 'utf8').split('\n')) {
      const m = /^\s*say\s+(\S+)\s+\S+\s+"([^"]*)"/.exec(l)
      if (m && !text[`${scene}.${m[1]}`]) text[`${scene}.${m[1]}`] = m[2].replace(/\{([^}|]*)(\|[^}]*)?\}/g, '$1')
    }
  }
  return text
}

// Rhubarb's TSV ("0.00\tX" a line) as the compact pairs
function compact(tsv) {
  let s = '', last = ''
  for (const l of tsv.split('\n')) {
    const [t, c] = l.trim().split('\t')
    if (!c || !/^[A-HX]$/.test(c) || c === last) continue
    s += `${Math.round(Number(t) * 100)}${c}`
    last = c
  }
  return s
}

function run(cmd, args) {
  return new Promise((resolve) => {
    const p = spawn(cmd, args, { stdio: ['ignore', 'pipe', 'pipe'] })
    let out = '', err = ''
    p.stdout.on('data', (d) => (out += d))
    p.stderr.on('data', (d) => (err += d))
    p.on('close', (code) => resolve({ code, out, err }))
  })
}

const tracks = readTracks()
const ids = Object.keys(manifest).sort()

if (check) {
  const bad = []
  for (const id of ids) {
    const t = tracks.get(id)
    if (!t || !t.t) bad.push(`${id}: no track`)
    else if (t.h !== hashOf(manifest[id])) bad.push(`${id}: made from another recording`)
  }
  for (const b of bad) console.log(b)
  console.log(`${ids.length - bad.length} of ${ids.length} takes have a viseme track made from their recording`)
  process.exit(bad.length ? 1 : 0)
}

if (!rhubarb || !fs.existsSync(rhubarb)) { console.error('no Rhubarb given: run this through harness/remote.sh lipsync'); process.exit(2) }
for (const t of takesWanted) if (!manifest[t]) { console.error(`${t} is not in voice/manifest.json`); process.exit(2) }
const texts = lineTexts()
const todo = (takesWanted.length ? takesWanted : ids).filter((id) => all || takesWanted.length || !tracks.get(id) || tracks.get(id).h !== hashOf(manifest[id]))
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'cag-lipsync-'))
console.log(`${todo.length} of ${ids.length} takes to do (${jobs} at a time)`)
const t0 = Date.now()
let failed = 0, done = 0
async function one(id) {
  const f = manifest[id]
  const wav = path.join(tmp, id + '.wav'), txt = path.join(tmp, id + '.txt')
  const d = spawnSync('ffmpeg', ['-v', 'error', '-y', '-i', path.join(ROOT, 'voice', 'takes', f), '-ac', '1', '-ar', '16000', '-c:a', 'pcm_s16le', wav], { encoding: 'utf8' })
  if (d.status !== 0) { console.log(`${id}: ffmpeg failed: ${d.stderr.slice(0, 200)}`); failed++; return }
  const text = texts[id]
  const args = ['-q', '-f', 'tsv', '--extendedShapes', 'GHX', '--threads', '2']
  if (text) { fs.writeFileSync(txt, text + '\n'); args.push('-d', txt) } else console.log(`${id}: no line text found; recognised without it`)
  args.push(wav)
  const r = await run(rhubarb, args)
  const pairs = r.code === 0 ? compact(r.out) : ''
  if (!pairs) { console.log(`${id}: rhubarb failed (${r.code}): ${r.err.slice(0, 300)}`); failed++; return }
  tracks.set(id, { h: hashOf(f), t: pairs })
  done++
  if (takesWanted.length || done % 20 === 0) console.log(`${done}/${todo.length} ${id}: ${pairs.slice(0, 80)}${pairs.length > 80 ? '...' : ''}`)
}
const queue = [...todo]
await Promise.all(Array.from({ length: Math.min(jobs, queue.length) }, async () => { while (queue.length) await one(queue.shift()) }))
fs.rmSync(tmp, { recursive: true, force: true })
// the takes the manifest lists, in order (a take no longer listed is dropped)
const lines = ids.filter((id) => tracks.get(id)).map((id) => `${id} ${tracks.get(id).h} ${tracks.get(id).t}`)
fs.mkdirSync(path.dirname(OUTF), { recursive: true })
fs.writeFileSync(OUTF, HEAD + lines.join('\n') + '\n')
console.log(`${done} made, ${failed} failed in ${Math.round((Date.now() - t0) / 1000)} s; ${lines.length} of ${ids.length} takes have a track -> story/mouth/visemes.txt (${fs.statSync(OUTF).size} bytes)`)
process.exit(failed ? 1 : 0)
