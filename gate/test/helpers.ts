import { mkdtempSync, writeFileSync, mkdirSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { createApp } from '../src/app'
import { openDb } from '../src/db/client'
import type { Mailer, UnlockMail } from '../src/mail'
import { FakeProvider } from '../src/payments/fake'
import type { PaymentProvider } from '../src/payments/provider'

export const PUBLIC = 'http://gate.test'

export function gameDir(): string {
  const d = mkdtempSync(join(tmpdir(), 'cag-game-'))
  writeFileSync(join(d, 'index.html'), '<!DOCTYPE html><html><head><title>Chore-A-Gry</title></head><body>game</body></html>')
  writeFileSync(join(d, 'main.js'), 'console.log("hi")')
  mkdirSync(join(d, 'music'))
  writeFileSync(join(d, 'music', 'track.mp3'), Buffer.from('0123456789'))
  writeFileSync(join(tmpdir(), 'cag-secret.txt'), 'outside')
  return d
}

export async function harness(opts: { provider?: PaymentProvider } = {}) {
  // starts at real time: pass cookies are JWTs whose expiry is checked against the real clock
  const start = new Date(Math.floor(Date.now() / 1000) * 1000)
  let clock = start
  const mail: UnlockMail[] = []
  const mailer: Mailer = { sendUnlock: async (m) => void mail.push(m) }
  const provider = opts.provider ?? new FakeProvider(PUBLIC)
  const web = mkdtempSync(join(tmpdir(), 'cag-web-'))
  writeFileSync(join(web, 'index.html'), '<!doctype html><title>gate</title>')
  const app = createApp({
    config: { GATE_SECRET: 'x'.repeat(40), PUBLIC_URL: PUBLIC, REPO_URL: 'https://github.com/WSINTRA/chore-a-gry', GAME_DIR: gameDir(), WEB_DIR: web, TRUST_PROXY: false, NODE_ENV: 'test' },
    db: await openDb(':memory:'),
    provider,
    mailer,
    now: () => clock,
  })
  return {
    app,
    provider,
    mail,
    start,
    advance(minutes: number) {
      clock = new Date(clock.getTime() + minutes * 60_000)
    },
    browser: () => new Browser(app),
  }
}

/** One browser: keeps its cookies between requests. */
/** A JSON body, loosely typed for assertions. */
// eslint-disable-next-line @typescript-eslint/no-explicit-any
export type J = any

export class Browser {
  jar = new Map<string, string>()
  constructor(private app: { request: (p: string, i?: RequestInit) => Response | Promise<Response> }) {}

  async req(path: string, init: RequestInit & { json?: unknown } = {}) {
    const headers = new Headers(init.headers)
    if (this.jar.size) headers.set('cookie', [...this.jar].map(([k, v]) => `${k}=${v}`).join('; '))
    if (init.json !== undefined) {
      headers.set('content-type', 'application/json')
      init.body = JSON.stringify(init.json)
    }
    headers.set('origin', PUBLIC)
    const res = await this.app.request(PUBLIC + path, { ...init, headers, redirect: 'manual' })
    for (const c of res.headers.getSetCookie()) {
      const [pair] = c.split(';')
      const i = pair!.indexOf('=')
      const k = pair!.slice(0, i)
      const v = pair!.slice(i + 1)
      if (!v || /max-age=0/i.test(c)) this.jar.delete(k)
      else this.jar.set(k, v)
    }
    return res
  }
  post = (path: string, json: unknown = {}, headers: Record<string, string> = {}) => this.req(path, { method: 'POST', json, headers })
}
