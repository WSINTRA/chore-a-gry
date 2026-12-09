// The static server every runner serves the game from: the page (executor-wasm/) at /, other
// folders under a prefix of their own (`mounts`), audio by byte ranges, and the car radio's
// list of the author's tracks.
import http from 'node:http'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

export const HARNESS = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
export const ROOT = path.resolve(HARNESS, '..')
export const WEB = path.join(ROOT, 'executor-wasm')

export const MIME = { '.html': 'text/html', '.js': 'text/javascript', '.mjs': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.png': 'image/png', '.jpg': 'image/jpeg', '.json': 'application/json', '.webmanifest': 'application/manifest+json', '.registry': 'application/json', '.hwm': 'application/octet-stream', '.ktx2': 'image/ktx2', '.wav': 'audio/wav', '.ogg': 'audio/ogg', '.opus': 'audio/ogg', '.mp3': 'audio/mpeg', '.m4a': 'audio/mp4', '.flac': 'audio/flac' }

// the tracks under <web>/music (assets/music is not in the repository), as the radio asks for them
function musicList(web) {
  const list = []
  const walk = (dir, rel) => { for (const f of fs.readdirSync(dir, { withFileTypes: true })) { if (f.isDirectory()) walk(path.join(dir, f.name), rel + f.name + '/'); else if (/\.(opus|ogg|mp3|m4a|flac|wav)$/i.test(f.name)) list.push(rel + f.name) } }
  try { walk(path.join(web, 'music'), '') } catch (e) { /* no music on this machine */ }
  return list
}

// Serves `web` at / and each `mounts` folder at its prefix ({ '/__out/': dir }; a mount wins over
// the page, so `{ '/pkg-webgpu/': other }` serves another build). `music`: 'scan' lists the tracks
// on this machine for the radio, 'none' tells it there are none (a run that wants no music),
// 'file' serves only what is on disk (load.mjs: the page's start-up as a plain server sees it).
// `onSend(file, data)` sees every file sent. `beacon`: a URL the page's anonymous stats
// (/api/beacon) are passed on to as nginx does on the site (the address in X-Real-IP, the Origin
// and User-Agent as they came, the body capped at 8 KB): the sentinalysis daemon's
// `http://127.0.0.1:9100/v1/telemetry/choreagry` (harness/integration/telemetry.sh); without it
// the page's beacons get a 404. `host`: the name in `base` (`localhost` for a daemon that allows
// only http://localhost origins). Resolves { server, port, base }.
export function serve({ port = 0, web = WEB, mounts = {}, music = 'scan', onSend, beacon = '', host = '127.0.0.1' } = {}) {
  const pageRoot = path.resolve(web)
  const roots = Object.entries(mounts).map(([prefix, dir]) => [prefix, path.resolve(dir)])
  const server = http.createServer((req, res) => {
    const p = decodeURIComponent(new URL(req.url, 'http://x').pathname)
    if (beacon && p === '/api/beacon') return toBeacon(beacon, req, res)
    const mount = roots.find(([prefix]) => p.startsWith(prefix))
    const root = mount ? mount[1] : pageRoot
    const file = mount ? path.join(root, p.slice(mount[0].length)) : path.join(root, p === '/' ? 'index.html' : p)
    if (!file.startsWith(root)) { res.writeHead(403); return res.end() }
    if (p === '/music/index.json' && music !== 'file' && (music === 'none' || !fs.existsSync(file))) {
      res.writeHead(200, { 'content-type': 'application/json', 'cache-control': 'no-store' })
      return res.end(JSON.stringify(music === 'none' ? [] : musicList(pageRoot)))
    }
    fs.readFile(file, (err, data) => {
      if (err) { res.writeHead(404); return res.end('not found') }
      if (onSend) onSend(file, data)
      const head = { 'content-type': MIME[path.extname(file).toLowerCase()] || 'application/octet-stream', 'cache-control': 'no-store', 'accept-ranges': 'bytes' }
      // parts of a file, so that audio can be joined part-way through
      const m = /^bytes=(\d*)-(\d*)$/.exec(req.headers.range || '')
      if (m && (m[1] || m[2]) && data.length) {
        const a = m[1] ? Number(m[1]) : Math.max(0, data.length - Number(m[2]))
        const b = m[1] && m[2] ? Math.min(Number(m[2]), data.length - 1) : data.length - 1
        if (a > b) { res.writeHead(416, { 'content-range': `bytes */${data.length}` }); return res.end() }
        res.writeHead(206, { ...head, 'content-range': `bytes ${a}-${b}/${data.length}` })
        return res.end(data.subarray(a, b + 1))
      }
      res.writeHead(200, head)
      res.end(data)
    })
  })
  return new Promise((resolve) => server.listen(port, '127.0.0.1', () => {
    const p = server.address().port
    resolve({ server, port: p, base: `http://${host}:${p}` })
  }))
}

// /api/beacon on to the daemon, as tools/deploy's nginx location does
function toBeacon(target, req, res) {
  if (req.method !== 'POST') { res.writeHead(405); return res.end() }
  if (Number(req.headers['content-length'] || 0) > 8192) { res.writeHead(413); return res.end() }
  const headers = { 'content-type': req.headers['content-type'] || 'text/plain', 'x-real-ip': String(req.socket.remoteAddress || '').replace(/^::ffff:/, '') }
  for (const h of ['origin', 'user-agent', 'content-length']) if (req.headers[h]) headers[h] = req.headers[h]
  const up = http.request(target, { method: 'POST', headers }, (r) => { res.writeHead(r.statusCode, { 'cache-control': 'no-store' }); r.pipe(res) })
  up.on('error', () => { if (!res.headersSent) { res.writeHead(502); res.end() } })
  req.pipe(up)
}

// exits with a message when there is no client build to serve
export function needBuild(web = WEB) {
  if (!fs.existsSync(path.join(web, 'pkg-webgpu', 'chore_client_bg.wasm'))) { console.error('no build found: run `node hw.mjs build` first'); process.exit(2) }
}
