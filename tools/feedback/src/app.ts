// The feedback service's requests: POST /api/feedback keeps one entry, GET /api/feedback/health
// says it is up. Nothing else, and no way to read the entries over the web (`bun run list` on the
// server does that). Message bodies are never logged.
import type { Database } from 'bun:sqlite'
import { insert } from './db'
import { RateLimit } from './limit'
import { check, LIMITS } from './validate'

export interface Options {
  db: Database
  // the secret the addresses are hashed with (FEEDBACK_SALT)
  salt: string
  limit?: RateLimit
  // the player's address: nginx's X-Real-IP (the service listens on 127.0.0.1 only, behind it)
  ipOf?: (req: Request) => string
}

const JSON_HEAD = { 'content-type': 'application/json; charset=utf-8', 'cache-control': 'no-store' }
const reply = (status: number, body: object, headers: Record<string, string> = {}) =>
  new Response(JSON.stringify(body), { status, headers: { ...JSON_HEAD, ...headers } })

export function hashIp(salt: string, ip: string): string {
  return new Bun.CryptoHasher('sha256').update(salt).update('\0').update(ip).digest('hex')
}

export const fromHeader = (req: Request) => (req.headers.get('x-real-ip') || '').trim() || 'unknown'

export function app({ db, salt, limit = new RateLimit(), ipOf = fromHeader }: Options) {
  return async function fetch(req: Request): Promise<Response> {
    const path = new URL(req.url).pathname.replace(/\/+$/, '')
    if (path === '/api/feedback/health') {
      if (req.method !== 'GET' && req.method !== 'HEAD') return reply(405, { ok: false, error: 'method not allowed' }, { allow: 'GET, HEAD' })
      return reply(200, { ok: true })
    }
    if (path !== '/api/feedback') return reply(404, { ok: false, error: 'not found' })
    if (req.method !== 'POST') return reply(405, { ok: false, error: 'method not allowed' }, { allow: 'POST' })
    if (!/^application\/json\b/i.test(req.headers.get('content-type') || '')) return reply(415, { ok: false, error: 'send JSON' })
    const len = Number(req.headers.get('content-length') || 0)
    if (len > LIMITS.body) return reply(413, { ok: false, error: 'too large' })

    const ipHash = hashIp(salt, ipOf(req))
    const allowed = limit.take(ipHash)
    if (!allowed.ok) return reply(429, { ok: false, error: 'too many, try again later' }, { 'retry-after': String(allowed.retryAfter) })

    let raw: string
    try {
      raw = await req.text()
    } catch {
      return reply(400, { ok: false, error: 'could not read the request' })
    }
    if (Buffer.byteLength(raw, 'utf8') > LIMITS.body) return reply(413, { ok: false, error: 'too large' })
    let body: unknown
    try {
      body = JSON.parse(raw)
    } catch {
      return reply(400, { ok: false, error: 'not JSON' })
    }
    const c = check(body)
    if (!c.ok) return reply(400, { ok: false, error: c.error })
    // a bot that filled the hidden field is told all is well, and nothing is kept
    if ('bot' in c) return reply(201, { ok: true })
    try {
      insert(db, c.entry, ipHash)
    } catch (e) {
      console.error('feedback: could not store an entry:', (e as Error).message)
      return reply(500, { ok: false, error: 'could not store it' })
    }
    return reply(201, { ok: true })
  }
}
