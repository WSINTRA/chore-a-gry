// Serves files from a folder: the built gate page and the game. Follows the game's asset links,
// answers Range requests (the car radio reads the tail of each track) and never leaves the folder.
import { stat, readFile } from 'node:fs/promises'
import { createReadStream } from 'node:fs'
import { Readable } from 'node:stream'
import { extname, join, normalize, resolve, sep } from 'node:path'

const TYPES: Record<string, string> = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json',
  '.wasm': 'application/wasm',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.webp': 'image/webp',
  '.svg': 'image/svg+xml',
  '.ico': 'image/x-icon',
  '.ktx2': 'image/ktx2',
  '.glb': 'model/gltf-binary',
  '.gltf': 'model/gltf+json',
  '.mp3': 'audio/mpeg',
  '.ogg': 'audio/ogg',
  '.opus': 'audio/ogg',
  '.wav': 'audio/wav',
  '.m4a': 'audio/mp4',
  '.txt': 'text/plain; charset=utf-8',
  '.woff2': 'font/woff2',
}

export const contentType = (path: string) => TYPES[extname(path).toLowerCase()] ?? 'application/octet-stream'

/** The file under root that a URL path names, or null if it would climb out. */
export function resolveUnder(root: string, urlPath: string): string | null {
  let rel: string
  try {
    rel = decodeURIComponent(urlPath)
  } catch {
    return null
  }
  if (rel.includes('\0')) return null
  const base = resolve(root)
  const full = resolve(base, '.' + normalize('/' + rel))
  return full === base || full.startsWith(base + sep) ? full : null
}

type Served = { path: string; size: number }

export async function findFile(root: string, urlPath: string): Promise<Served | null> {
  let p = resolveUnder(root, urlPath)
  if (!p) return null
  try {
    let s = await stat(p)
    if (s.isDirectory()) {
      p = join(p, 'index.html')
      s = await stat(p)
    }
    return s.isFile() ? { path: p, size: s.size } : null
  } catch {
    return null
  }
}

export const readText = (f: Served) => readFile(f.path, 'utf8')

/** A response for the file, honouring a single-range Range header. */
export function fileResponse(f: Served, req: Request, headers: Record<string, string> = {}): Response {
  const h = new Headers({ 'Content-Type': contentType(f.path), 'Accept-Ranges': 'bytes', ...headers })
  let start = 0
  let end = f.size - 1
  let status = 200
  const range = req.headers.get('range')
  if (range && f.size > 0) {
    const m = /^bytes=(\d*)-(\d*)$/.exec(range.trim())
    if (m && (m[1] || m[2])) {
      if (m[1]) {
        start = Number(m[1])
        if (m[2]) end = Math.min(Number(m[2]), f.size - 1)
      } else {
        start = Math.max(0, f.size - Number(m[2]))
      }
      if (start > end || start >= f.size) {
        h.set('Content-Range', `bytes */${f.size}`)
        return new Response(null, { status: 416, headers: h })
      }
      status = 206
      h.set('Content-Range', `bytes ${start}-${end}/${f.size}`)
    }
  }
  h.set('Content-Length', String(end - start + 1))
  if (req.method === 'HEAD' || f.size === 0) return new Response(null, { status, headers: h })
  const Bun = (globalThis as { Bun?: { file(p: string): Blob } }).Bun
  const body = Bun
    ? Bun.file(f.path).slice(start, end + 1).stream()
    : (Readable.toWeb(createReadStream(f.path, { start, end })) as unknown as ReadableStream)
  return new Response(body, { status, headers: h })
}
