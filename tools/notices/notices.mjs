#!/usr/bin/env node
// The notices of the open-source Rust libraries compiled into the game (the WebGPU client's
// wasm), which their licences (MIT, Apache-2.0, BSD, Zlib ...) ask to go with every copy:
// game/assets/THIRD-PARTY.txt, served beside the game as assets/THIRD-PARTY.txt and named by the
// credits (game/assets/CREDITS.txt). Every library the client links for wasm32 (normal
// dependencies only: not build scripts, proc macros or tests, which do not ship), with its
// version, licence and authors, then each licence text found in its crate once, with the
// libraries that carry it. Needs cargo and the crates downloaded (run it where the client builds:
// `CAG_SLOT=<slot> harness/remote.sh sh 'node tools/notices/notices.mjs'`, then fetch the file).
// Re-run it after the client's dependencies change (webgpu/Cargo.lock).
//
//   node tools/notices/notices.mjs [--out game/assets/THIRD-PARTY.txt]
import { spawnSync } from 'node:child_process'
import crypto from 'node:crypto'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..')
const i = process.argv.indexOf('--out')
const OUT = path.resolve(ROOT, i > 0 ? process.argv[i + 1] : 'game/assets/THIRD-PARTY.txt')

const r = spawnSync('cargo', ['metadata', '--format-version', '1', '--manifest-path', path.join(ROOT, 'webgpu', 'Cargo.toml'), '--filter-platform', 'wasm32-unknown-unknown', '--locked'], { encoding: 'utf8', maxBuffer: 1 << 28 })
if (r.status !== 0) { console.error(r.stderr); process.exit(1) }
const meta = JSON.parse(r.stdout)
const pkgs = new Map(meta.packages.map((p) => [p.id, p]))
const nodes = new Map(meta.resolve.nodes.map((n) => [n.id, n]))
const isMacro = (p) => p.targets.every((t) => t.kind.includes('proc-macro'))

// what the client links: normal dependencies from the root, not through a proc macro
const seen = new Set()
const walk = (id) => {
  if (seen.has(id)) return
  seen.add(id)
  for (const d of nodes.get(id).deps) if (d.dep_kinds.some((k) => k.kind === null) && !isMacro(pkgs.get(d.pkg))) walk(d.pkg)
}
walk(meta.resolve.root)
const shipped = [...seen].map((id) => pkgs.get(id)).filter((p) => p.source).sort((a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version))

const texts = new Map() // hash -> { text, users: [] }
const rows = []
for (const p of shipped) {
  const dir = path.dirname(p.manifest_path)
  const files = fs.readdirSync(dir).filter((f) => /^(LICEN[CS]E|COPYING|NOTICE|UNLICENSE)/i.test(f)).sort()
  if (p.license_file && !files.includes(p.license_file)) files.push(p.license_file)
  const found = []
  for (const f of files) {
    let text
    try { text = fs.readFileSync(path.join(dir, f), 'utf8').replace(/\r\n/g, '\n').trim() } catch (e) { continue }
    const h = crypto.createHash('sha1').update(text).digest('hex').slice(0, 10)
    if (!texts.has(h)) texts.set(h, { text, users: [], file: f })
    texts.get(h).users.push(`${p.name} ${p.version}`)
    found.push(h)
  }
  rows.push(`${p.name} ${p.version}: ${p.license || '(see its licence file)'}${p.authors.length ? `; ${p.authors.map((a) => a.replace(/\s*<[^>]*>/, '')).join(', ')}` : ''}${found.length ? `; text${found.length > 1 ? 's' : ''} ${found.map((h) => '[' + h + ']').join(' ')}` : '; no licence file in its crate: the standard text of its licence applies'}`)
}

const out = [
  'Chore-A-Gry: third-party software',
  '',
  `The game is drawn with these ${shipped.length} open-source Rust libraries (the web client's dependencies,`,
  'compiled into chore_client_bg.wasm; the compiler may leave a few out). Each is under its own licence, as stated by its authors; where a library',
  'offers a choice of licences ("MIT OR Apache-2.0"), it is used under any one of them. Their',
  'licence texts follow the list, each once, marked [id], with the libraries that carry it.',
  'Made by tools/notices/notices.mjs from webgpu/Cargo.lock.',
  '',
  ...rows,
  '',
  ...[...texts.entries()].flatMap(([h, t]) => ['', '='.repeat(78), `[${h}] ${t.file}, carried by: ${t.users.join(', ')}`, '='.repeat(78), '', t.text]),
  '',
].join('\n')
fs.writeFileSync(OUT, out)
console.log(`${shipped.length} libraries, ${texts.size} distinct licence texts, ${(out.length / 1024).toFixed(0)} KB -> ${path.relative(ROOT, OUT)}`)
