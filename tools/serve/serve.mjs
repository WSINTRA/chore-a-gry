#!/usr/bin/env node
// A static server for the game page (executor-wasm/) that sends brotli or gzip copies made ahead
// of time, so that a first load through Tailscale Funnel does not move 150 MB raw. See README.md.
//
//   node tools/serve/serve.mjs [--host 127.0.0.1] [--port 4173] [--root executor-wasm]
//                              [--cache <dir>] [--quiet] [--precompress] [--feedback <url>] [--beacon <url>]
//
// --precompress makes the compressed copies and exits; without it the server starts at once,
// sends files as they are until their copies are ready, and remakes a copy when its file changes.
// No dependencies: Node's own http, fs and zlib.
import http from 'node:http'
import fs from 'node:fs'
import fsp from 'node:fs/promises'
import path from 'node:path'
import os from 'node:os'
import zlib from 'node:zlib'
import crypto from 'node:crypto'
import { pipeline } from 'node:stream'
import { promisify } from 'node:util'
import { fileURLToPath } from 'node:url'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const argv = process.argv.slice(2)
const flag = (name, d) => { const i = argv.indexOf('--' + name); return i >= 0 && argv[i + 1] !== undefined ? argv[i + 1] : d }
const has = (name) => argv.includes('--' + name)
if (has('help') || has('h')) { console.log(fs.readFileSync(fileURLToPath(import.meta.url), 'utf8').split('\n').slice(1, 10).map((l) => l.replace(/^\/\/ ?/, '')).join('\n')); process.exit(0) }

const ROOT = path.resolve(flag('root', path.join(HERE, '..', '..', 'executor-wasm')))
const HOST = flag('host', '127.0.0.1')
const PORT = Number(flag('port', 4173))
const QUIET = has('quiet')
// --feedback http://127.0.0.1:8787: the feedback form's requests (/api/feedback and its health)
// go on to a feedback service running there (tools/feedback/README.md, "Trying it locally");
// without it they get a 404 and the form says feedback isn't available
const FEEDBACK = flag('feedback', '')
// --beacon http://127.0.0.1:9100/v1/telemetry/choreagry (dev only): the page's anonymous stats
// (/api/beacon, telemetry.js) go on to a sentinalysis daemon there, as the site's nginx location
// does (sentinalysis DEPLOY.md 7.4); without it they get a 404 (and telemetry.js stops after 3)
const BEACON = flag('beacon', '')
const CACHE = path.resolve(flag('cache', process.env.XDG_CACHE_HOME ? path.join(process.env.XDG_CACHE_HOME, 'chore-a-gry-serve') : path.join(os.homedir(), 'Library', 'Caches', 'chore-a-gry-serve')))

// What the page asks for, and nothing else: the page itself, the two builds, the models and
// textures, Fyrox's resource registry, the author's music, and the recorded takes the voice
// manifest lists (not the raw recordings, scripts or effect trials beside them in voice/).
const FILES = new Set(['/index.html', '/manifest.json', '/voice/manifest.json'])
const DIRS = ['/pkg/', '/pkg-webgpu/', '/assets/', '/assets-webgpu/', '/data/', '/music/', '/voice/takes/', '/title/', '/icons/']
// and the page's own scripts and style sheets beside index.html (main.js, beta.js, styles.css ...)
const PAGE_FILE = /^\/[a-z0-9-]+\.(js|css)$/
const allowed = (p) => FILES.has(p) || PAGE_FILE.test(p) || DIRS.some((d) => p.startsWith(d))

const MIME = {
  '.html': 'text/html; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.mjs': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8', '.json': 'application/json', '.registry': 'application/json', '.wasm': 'application/wasm',
  '.txt': 'text/plain; charset=utf-8', '.md': 'text/markdown; charset=utf-8', '.ts': 'text/plain; charset=utf-8', '.svg': 'image/svg+xml',
  '.png': 'image/png', '.jpg': 'image/jpeg', '.jpeg': 'image/jpeg', '.webp': 'image/webp', '.ktx2': 'image/ktx2',
  '.opus': 'audio/ogg', '.ogg': 'audio/ogg', '.mp3': 'audio/mpeg', '.m4a': 'audio/mp4', '.flac': 'audio/flac', '.wav': 'audio/wav',
  '.hwm': 'application/octet-stream', '.z': 'application/octet-stream',
}
// Worth compressing. Images, audio and the .hwm.z meshes are compressed already; the plain .hwm
// meshes in assets/ compress well but neither client downloads them (WebGL compiles them in,
// WebGPU fetches the .hwm.z), so they are not given copies.
const COMPRESS = new Set(['.html', '.js', '.mjs', '.css', '.json', '.registry', '.wasm', '.txt', '.svg'])
const MIN_SIZE = 1024 // smaller files are sent as they are
const GZIP_MAX = 64 << 20 // no gzip copy above this: the WebGL wasm's would be 78 MB, and every browser on https takes br
const BR_FULL_MAX = 48 << 20 // above this, quality 9: quality 11 takes 14 times as long on the WebGL wasm for 3% less
const AUDIO = /\.(opus|ogg|mp3|m4a|flac|wav)$/i

// ------------------------------------------------------------------ the cache of compressed copies
// One file per copy, named by a hash of its path, and index.json saying which size and mtime of
// the original each copy was made from. A copy whose original changed is not used, and is remade.
fs.mkdirSync(CACHE, { recursive: true })
const INDEX = path.join(CACHE, 'index.json')
let index = {}
try { index = JSON.parse(fs.readFileSync(INDEX, 'utf8')) } catch (e) { /* none yet */ }
const key = (rel) => crypto.createHash('sha1').update(rel).digest('hex').slice(0, 20)
const fresh = (rel, st) => { const e = index[rel]; return e && e.size === st.size && e.mtimeMs === st.mtimeMs ? e : null }
let saveTimer = null
const saveIndex = () => { clearTimeout(saveTimer); saveTimer = setTimeout(() => { fs.writeFileSync(INDEX + '.tmp', JSON.stringify(index, null, 1)); fs.renameSync(INDEX + '.tmp', INDEX) }, 200) }

const brotli = promisify(zlib.brotliCompress)
const gzip = promisify(zlib.gzip)
const queue = []
const queued = new Set()
let busy = 0
const WORKERS = 2
function enqueue(rel, file) {
  if (queued.has(rel)) return
  queued.add(rel); queue.push([rel, file]); pump()
}
let idle = () => {}
function pump() {
  while (busy < WORKERS && queue.length) {
    const [rel, file] = queue.shift()
    busy++
    compress(rel, file).catch((e) => console.error(`compress ${rel}: ${e.message}`)).finally(() => { busy--; queued.delete(rel); pump() })
  }
  if (!busy && !queue.length) idle()
}
async function compress(rel, file) {
  const st = await fsp.stat(file)
  if (fresh(rel, st)) return
  // a `--precompress` run beside this server may have made the copy already
  try { const disk = JSON.parse(await fsp.readFile(INDEX, 'utf8'))[rel]; if (disk && disk.size === st.size && disk.mtimeMs === st.mtimeMs) { index[rel] = disk; return } } catch (e) { /* no index yet */ }
  const t0 = Date.now()
  const data = await fsp.readFile(file)
  const q = data.length > BR_FULL_MAX ? 9 : 11
  const br = await brotli(data, { params: { [zlib.constants.BROTLI_PARAM_QUALITY]: q, [zlib.constants.BROTLI_PARAM_LGWIN]: 24, [zlib.constants.BROTLI_PARAM_SIZE_HINT]: data.length } })
  const gz = data.length <= GZIP_MAX ? await gzip(data, { level: 9 }) : null
  const after = await fsp.stat(file)
  if (after.size !== st.size || after.mtimeMs !== st.mtimeMs) { queued.delete(rel); return enqueue(rel, file) } // changed while compressing
  const k = key(rel)
  const entry = { size: st.size, mtimeMs: st.mtimeMs, br: null, gz: null }
  // a copy is kept only if it saves at least a twentieth
  for (const [enc, buf] of [['br', br], ['gz', gz]]) {
    const out = path.join(CACHE, `${k}.${enc}`)
    if (buf && buf.length <= data.length * 0.95) { await fsp.writeFile(out + '.tmp', buf); await fsp.rename(out + '.tmp', out); entry[enc] = buf.length }
    else await fsp.rm(out, { force: true })
  }
  index[rel] = entry
  saveIndex()
  const pct = (n) => (n ? (100 * n / data.length).toFixed(0) + '%' : '-')
  console.log(`compressed ${rel}: ${data.length} -> br ${entry.br ?? '-'} (${pct(entry.br)}, q${q}), gz ${entry.gz ?? '-'} (${pct(entry.gz)}) in ${((Date.now() - t0) / 1000).toFixed(1)} s`)
}

// Every file the page can be sent, as [url path, file on disk], following links.
function walkAllowed() {
  const out = []
  const walk = (dir, rel) => {
    let list
    try { list = fs.readdirSync(dir, { withFileTypes: true }) } catch (e) { return }
    for (const d of list) {
      if (d.name.startsWith('.')) continue
      const f = path.join(dir, d.name)
      let st
      try { st = fs.statSync(f) } catch (e) { continue }
      if (st.isDirectory()) walk(f, rel + d.name + '/')
      else if (st.isFile()) out.push([rel + d.name, f])
    }
  }
  for (const p of FILES) out.push([p, path.join(ROOT, p)])
  for (const f of fs.readdirSync(ROOT)) if (PAGE_FILE.test('/' + f)) out.push(['/' + f, path.join(ROOT, f)])
  for (const d of DIRS) walk(path.join(ROOT, d), d)
  return out.filter(([, f]) => fs.existsSync(f))
}

function precompressAll() {
  const all = walkAllowed()
  const want = new Map()
  for (const [rel, file] of all) {
    if (COMPRESS.has(path.extname(rel)) && fs.statSync(file).size >= MIN_SIZE) want.set(rel, file)
  }
  // forget copies of files that are gone, and stray files in the cache (before any are being made)
  for (const rel of Object.keys(index)) if (!want.has(rel)) delete index[rel]
  const keep = new Set(Object.keys(index).flatMap((rel) => [`${key(rel)}.br`, `${key(rel)}.gz`]).concat(['index.json']))
  for (const f of fs.readdirSync(CACHE)) if (!keep.has(f)) fs.rmSync(path.join(CACHE, f), { force: true })
  saveIndex()
  for (const [rel, file] of want) if (!fresh(rel, fs.statSync(file))) enqueue(rel, file)
  return queue.length + busy
}

if (has('precompress')) {
  const n = precompressAll()
  console.log(`${n} file(s) to compress into ${CACHE}`)
  await new Promise((r) => { idle = r; pump() })
  clearTimeout(saveTimer); fs.writeFileSync(INDEX, JSON.stringify(index, null, 1))
  process.exit(0)
}

// ------------------------------------------------------------------ the server
// Which encoding to send: br, then gzip, then the file as it is (q=0 refuses one).
function pickEncoding(header, entry) {
  if (!entry || !header) return null
  const ok = {}
  for (const part of header.toLowerCase().split(',')) {
    const [name, ...params] = part.trim().split(';')
    const q = params.map((s) => s.trim()).find((s) => s.startsWith('q='))
    ok[name.trim()] = q ? Number(q.slice(2)) : 1
  }
  const accepts = (n) => (ok[n] ?? ok['*'] ?? 0) > 0
  if (entry.br && accepts('br')) return 'br'
  if (entry.gz && (accepts('gzip') || accepts('x-gzip'))) return 'gz'
  return null
}

// The page, its script and the builds must always match each other after a rebuild: the browser
// keeps them but asks each time whether they changed (a 304 when not). Models, textures, music
// and takes may be kept five minutes without asking, which spares a reload hundreds of round trips.
function cacheControl(p) {
  if (p.startsWith('/assets/') || p.startsWith('/assets-webgpu/') || p.startsWith('/voice/takes/') || (p.startsWith('/music/') && p !== '/music/index.json')) return 'public, max-age=300'
  return 'no-cache'
}

// The car radio asks which of the author's tracks are here (the harness's server does the same).
function musicIndex() {
  const list = []
  const walk = (dir, rel) => { let l; try { l = fs.readdirSync(dir, { withFileTypes: true }) } catch (e) { return } for (const f of l) { if (f.name.startsWith('.')) continue; const full = path.join(dir, f.name); let st; try { st = fs.statSync(full) } catch (e) { continue } if (st.isDirectory()) walk(full, rel + f.name + '/'); else if (AUDIO.test(f.name)) list.push(rel + f.name) } }
  walk(path.join(ROOT, 'music'), '')
  return Buffer.from(JSON.stringify(list))
}

function urlPath(raw) {
  let p
  try { p = decodeURIComponent(new URL(raw, 'http://x').pathname) } catch (e) { return null }
  if (p.includes('\0') || p.includes('\\')) return null
  const parts = p.split('/')
  if (parts.some((s) => s === '..' || s === '.' || s.startsWith('.') && s.length > 0)) return null // no traversal, no dotfiles
  if (p === '/') p = '/index.html'
  return p
}

const etagOf = (st) => `"${st.size.toString(16)}-${Math.floor(st.mtimeMs).toString(16)}`
function notModified(req, base, st) {
  const inm = req.headers['if-none-match']
  if (inm) return inm.split(',').some((t) => { t = t.trim().replace(/^W\//, ''); return t === '*' || t.replace(/-(br|gz)"$/, '"') === base + '"' })
  const ims = Date.parse(req.headers['if-modified-since'] || '')
  return !Number.isNaN(ims) && Math.floor(st.mtimeMs / 1000) <= Math.floor(ims / 1000)
}

function log(req, res, t0, enc, bytes) {
  if (QUIET) return
  const who = req.headers['x-forwarded-for'] || req.socket.remoteAddress
  const t = new Date().toISOString().slice(11, 19)
  console.log(`${t} ${who} ${req.method} ${req.url} ${res.statusCode} ${enc || '-'} ${bytes} ${Date.now() - t0}ms`)
}

// as the site's /api/beacon location does: POST only, 8 KB, the address in X-Real-IP, the Origin
// and User-Agent as they came
function toBeacon(req, res, end) {
  if (req.method !== 'POST') return end(405, 'method not allowed\n', { allow: 'POST' })
  if (Number(req.headers['content-length'] || 0) > 8192) return end(413, 'too large\n')
  const headers = { 'content-type': req.headers['content-type'] || 'text/plain', 'x-real-ip': String(req.socket.remoteAddress || '').replace(/^::ffff:/, '') }
  for (const h of ['origin', 'user-agent', 'content-length']) if (req.headers[h]) headers[h] = req.headers[h]
  const up = http.request(BEACON, { method: 'POST', headers }, (r) => { res.writeHead(r.statusCode, { 'cache-control': 'no-store' }); r.pipe(res) })
  up.on('error', () => { if (!res.headersSent) end(502, 'no daemon at ' + BEACON + '\n') })
  req.pipe(up)
}

// as nginx-feedback.conf does on the site: the body capped, the player's address in X-Real-IP
function toFeedback(req, res, end) {
  if (Number(req.headers['content-length'] || 0) > 100 * 1024) return end(413, 'too large\n')
  const up = http.request(new URL(req.url, FEEDBACK), { method: req.method, headers: { 'content-type': req.headers['content-type'] || '', 'x-real-ip': req.socket.remoteAddress || '' } }, (r) => {
    res.writeHead(r.statusCode, { 'content-type': r.headers['content-type'] || 'application/json', 'cache-control': 'no-store' })
    r.pipe(res)
  })
  up.on('error', () => { if (!res.headersSent) end(502, 'no feedback service at ' + FEEDBACK + '\n') })
  req.pipe(up)
}

const server = http.createServer(async (req, res) => {
  const t0 = Date.now()
  let enc = null
  let bytes = 0
  res.on('finish', () => log(req, res, t0, enc, bytes))
  const end = (code, text, headers = {}) => { res.writeHead(code, { 'content-type': 'text/plain; charset=utf-8', ...headers }); bytes = text ? Buffer.byteLength(text) : 0; res.end(req.method === 'HEAD' ? undefined : text) }
  if (FEEDBACK && /^\/api\/feedback(\/health)?$/.test(urlPath(req.url) || '')) return toFeedback(req, res, end)
  if (BEACON && urlPath(req.url) === '/api/beacon') return toBeacon(req, res, end)
  if (req.method !== 'GET' && req.method !== 'HEAD') return end(405, 'method not allowed\n', { allow: 'GET, HEAD' })
  const p = urlPath(req.url)
  if (!p) return end(400, 'bad path\n')
  if (p === '/music/index.json' && !fs.existsSync(path.join(ROOT, p))) {
    const body = musicIndex()
    res.writeHead(200, { 'content-type': 'application/json', 'cache-control': 'no-cache', 'content-length': body.length })
    bytes = body.length
    return res.end(req.method === 'HEAD' ? undefined : body)
  }
  if (!allowed(p)) return end(404, 'not found\n')
  const file = path.join(ROOT, p)
  let st
  try { st = await fsp.stat(file) } catch (e) { return end(404, 'not found\n') }
  if (!st.isFile()) return end(404, 'not found\n')

  const ext = path.extname(p)
  const compressible = COMPRESS.has(ext) && st.size >= MIN_SIZE
  let entry = null
  if (compressible) { entry = fresh(p, st); if (!entry) enqueue(p, file) }
  const base = etagOf(st)
  const headers = {
    'content-type': MIME[ext] || 'application/octet-stream',
    'cache-control': cacheControl(p),
    'last-modified': new Date(st.mtimeMs).toUTCString(),
    'accept-ranges': 'bytes',
  }
  if (compressible) headers.vary = 'Accept-Encoding'

  // parts of a file (audio joined part-way through, the radio reading a track's length from its
  // tail) are cut from the file as it is, never from a compressed copy
  let range = null
  const m = /^bytes=(\d*)-(\d*)$/.exec(req.headers.range || '')
  const ifRange = req.headers['if-range']
  if (m && (m[1] || m[2]) && (!ifRange || ifRange.replace(/^W\//, '') === base + '"' || ifRange === headers['last-modified'])) {
    let a = m[1] ? Number(m[1]) : Math.max(0, st.size - Number(m[2]))
    const b = m[1] && m[2] ? Math.min(Number(m[2]), st.size - 1) : st.size - 1
    if (a > b || a >= st.size) return end(416, '', { 'content-range': `bytes */${st.size}` })
    range = [a, b]
  }
  if (!range) enc = pickEncoding(req.headers['accept-encoding'], entry)
  headers.etag = base + (enc ? '-' + enc : '') + '"'

  if (!range && notModified(req, base, st)) { res.writeHead(304, { etag: headers.etag, 'cache-control': headers['cache-control'], 'last-modified': headers['last-modified'], ...(compressible ? { vary: 'Accept-Encoding' } : {}) }); return res.end() }

  let src = file
  let size = st.size
  if (enc) {
    src = path.join(CACHE, `${key(p)}.${enc}`)
    size = entry[enc]
    headers['content-encoding'] = enc === 'gz' ? 'gzip' : 'br'
  }
  const opts = {}
  if (range) {
    opts.start = range[0]; opts.end = range[1]
    size = range[1] - range[0] + 1
    headers['content-range'] = `bytes ${range[0]}-${range[1]}/${st.size}`
  }
  headers['content-length'] = size
  res.writeHead(range ? 206 : 200, headers)
  if (req.method === 'HEAD') return res.end()
  bytes = size
  pipeline(fs.createReadStream(src, opts), res, (err) => { if (err && !res.writableEnded) res.destroy() })
})

server.on('error', (e) => { console.error(e.message); process.exit(1) })
server.listen(PORT, HOST, () => {
  const n = precompressAll()
  console.log(`serving ${ROOT} at http://${HOST}:${PORT}  (compressed copies in ${CACHE}; ${n} to make)`)
})
for (const sig of ['SIGINT', 'SIGTERM']) process.on(sig, () => { server.close(); process.exit(0) })
