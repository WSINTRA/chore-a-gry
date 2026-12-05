import { describe, expect, test } from 'bun:test'
import { app, hashIp } from '../src/app'
import { csvCell, full, line, toCsv } from '../src/cli'
import { list, open, prune } from '../src/db'
import { RateLimit } from '../src/limit'
import { check, LIMITS, tail } from '../src/validate'

const SALT = 'test-salt-0123456789abcdef'

// what executor-wasm/feedback.js sends (its `payload`)
const sample = () => ({
  text: 'The horse walked through the wall by the chip shop.',
  rating: 4,
  name: '',
  email: '',
  website: '',
  details: {
    build: 'Beta 1 · 1a2b3c4 · 2026-12-01',
    scene: '02-the-green',
    stage: 'hay',
    position: '12.3, 0.0, -45.6',
    district: 'Whinney Garth',
    street: 'Front Street',
    time: '14:05',
    day: 'Tuesday, three days till the fair',
    browser: 'Chrome 140 on macOS',
    ua: 'Mozilla/5.0',
    gpu: 'apple / metal-3',
    backend: 'Metal',
    quality: 'high',
    screen: '1280x720 @2',
  },
  log: '10:00:01 log ready\n10:00:02 warn something\n',
})

function setup(opts: { max?: number } = {}) {
  const db = open(':memory:')
  let ip = '203.0.113.7'
  const fetch = app({ db, salt: SALT, limit: new RateLimit(opts.max ?? 5, 600_000), ipOf: () => ip })
  const post = (body: unknown, headers: Record<string, string> = {}) =>
    fetch(new Request('http://x/api/feedback', { method: 'POST', headers: { 'content-type': 'application/json', ...headers }, body: typeof body === 'string' ? body : JSON.stringify(body) }))
  return { db, fetch, post, setIp: (v: string) => (ip = v) }
}

describe('the service', () => {
  test('health', async () => {
    const { fetch } = setup()
    const r = await fetch(new Request('http://x/api/feedback/health'))
    expect(r.status).toBe(200)
    expect(await r.json()).toEqual({ ok: true })
  })

  test('stores one entry, with the details and the log, and a hash in place of the address', async () => {
    const { db, post } = setup()
    const r = await post(sample())
    expect(r.status).toBe(201)
    const rows = list(db)
    expect(rows.length).toBe(1)
    const row = rows[0]
    expect(row.text).toBe(sample().text)
    expect(row.rating).toBe(4)
    expect(row.name).toBeNull()
    expect(row.email).toBeNull()
    expect(JSON.parse(row.details!).scene).toBe('02-the-green')
    expect(row.log).toContain('warn something')
    expect(row.ip_hash).toBe(hashIp(SALT, '203.0.113.7'))
    expect(row.ip_hash).not.toContain('203.0.113.7')
    expect(JSON.stringify(row)).not.toContain('203.0.113.7')
  })

  test('only the words are required', async () => {
    const { db, post } = setup()
    expect((await post({ text: 'just this' })).status).toBe(201)
    const row = list(db)[0]
    expect(row.rating).toBeNull()
    expect(row.details).toBeNull()
    expect(row.log).toBeNull()
  })

  test('refuses what is wrong', async () => {
    const { db, post } = setup({ max: 100 })
    const bad: [unknown, number][] = [
      [{ ...sample(), text: '' }, 400],
      [{ ...sample(), text: '   ' }, 400],
      [{ ...sample(), text: 'x'.repeat(LIMITS.text + 1) }, 400],
      [{ ...sample(), rating: 0 }, 400],
      [{ ...sample(), rating: 6 }, 400],
      [{ ...sample(), rating: 2.5 }, 400],
      [{ ...sample(), rating: 'lots' }, 400],
      [{ ...sample(), email: 'not an address' }, 400],
      [{ ...sample(), name: 'n'.repeat(LIMITS.name + 1) }, 400],
      [{ ...sample(), details: ['a'] }, 400],
      [{ ...sample(), log: 12 }, 400],
      [[1, 2], 400],
      ['{not json', 400],
    ]
    for (const [body, code] of bad) expect((await post(body)).status).toBe(code)
    expect(list(db).length).toBe(0)
  })

  test('the rating may come as text', async () => {
    const { db, post } = setup()
    expect((await post({ text: 'ok', rating: '5' })).status).toBe(201)
    expect(list(db)[0].rating).toBe(5)
  })

  test('the text is kept at exactly the limit', async () => {
    const { db, post } = setup()
    expect((await post({ text: 'y'.repeat(LIMITS.text) })).status).toBe(201)
    expect(list(db)[0].text.length).toBe(LIMITS.text)
  })

  test('only JSON, only POST, nothing to read', async () => {
    const { fetch, post } = setup()
    expect((await post('text=hi', { 'content-type': 'application/x-www-form-urlencoded' })).status).toBe(415)
    expect((await fetch(new Request('http://x/api/feedback'))).status).toBe(405)
    expect((await fetch(new Request('http://x/api/feedback/1'))).status).toBe(404)
    expect((await fetch(new Request('http://x/api/feedback/list'))).status).toBe(404)
    expect((await fetch(new Request('http://x/'))).status).toBe(404)
  })

  test('a body over the cap is refused', async () => {
    const { db, post } = setup()
    const big = JSON.stringify({ text: 'x', log: 'z'.repeat(LIMITS.body + 10) })
    expect((await post(big)).status).toBe(413)
    expect(list(db).length).toBe(0)
  })

  test('a long log is cut to its newest 64 KB', async () => {
    const { db, post } = setup()
    const lines = Array.from({ length: 2000 }, (_, i) => `line ${i} ${'.'.repeat(30)}`).join('\n')
    expect((await post({ text: 'log', log: lines })).status).toBe(201)
    const log = list(db)[0].log!
    expect(Buffer.byteLength(log)).toBeLessThanOrEqual(LIMITS.log)
    expect(log).toContain('line 1999')
    expect(log).not.toContain('line 0 ')
    expect(log.startsWith('line ')).toBe(true)
  })

  test('details: only the known ones, each capped', () => {
    const c = check({ text: 'x', details: { scene: 's'.repeat(1000), evil: 'no', position: 3, nested: { a: 1 } } })
    expect(c.ok && 'entry' in c).toBe(true)
    if (c.ok && 'entry' in c) {
      expect(Object.keys(c.entry.details!).sort()).toEqual(['position', 'scene'])
      expect(c.entry.details!.scene!.length).toBe(LIMITS.detail)
      expect(c.entry.details!.position).toBe('3')
    }
  })

  test('control characters are taken out', () => {
    const c = check({ text: 'a\u0000b\u0007c\r\nd' })
    expect(c.ok && 'entry' in c && c.entry.text).toBe('abc\nd')
  })

  test('the honeypot: a bot is thanked and nothing is kept', async () => {
    const { db, post } = setup()
    const r = await post({ ...sample(), website: 'http://spam.example' })
    expect(r.status).toBe(201)
    expect(list(db).length).toBe(0)
  })

  test('five an address in ten minutes, then 429; another address is not held up', async () => {
    const { db, post, setIp } = setup()
    for (let i = 0; i < 5; i++) expect((await post({ text: `n${i}` })).status).toBe(201)
    const r = await post({ text: 'one too many' })
    expect(r.status).toBe(429)
    expect(Number(r.headers.get('retry-after'))).toBeGreaterThan(0)
    setIp('198.51.100.2')
    expect((await post({ text: 'someone else' })).status).toBe(201)
    expect(list(db).length).toBe(6)
  })

  test('the limit lets go after the window, and sweeps what has gone quiet', () => {
    const l = new RateLimit(2, 1000)
    expect(l.take('a', 0).ok).toBe(true)
    expect(l.take('a', 10).ok).toBe(true)
    expect(l.take('a', 20).ok).toBe(false)
    expect(l.take('a', 1001).ok).toBe(true)
    l.sweep(5000)
    expect(l.size).toBe(0)
  })

  test('nothing of the message is logged', async () => {
    const { post } = setup()
    const seen: string[] = []
    const keep = { log: console.log, error: console.error, warn: console.warn, info: console.info }
    console.log = console.error = console.warn = console.info = (...a: unknown[]) => void seen.push(a.join(' '))
    try {
      await post(sample())
      await post({ ...sample(), rating: 9 })
    } finally {
      Object.assign(console, keep)
    }
    expect(seen.join('\n')).not.toContain('chip shop')
  })
})

describe('the database', () => {
  test('prune keeps the recent ones; 0 days keeps all', async () => {
    const { db, post } = setup()
    await post({ text: 'a' })
    db.query("UPDATE feedback SET created_at = '2020-01-01T00:00:00.000Z'").run()
    await post({ text: 'b' })
    expect(prune(db, 0)).toBe(0)
    expect(prune(db, 30)).toBe(1)
    expect(list(db).map((r) => r.text)).toEqual(['b'])
  })

  test('a file on disk, opened again read-only', async () => {
    const path = `${require('os').tmpdir()}/feedback-test-${process.pid}-${Date.now()}.sqlite`
    const db = open(path)
    const fetch = app({ db, salt: SALT, ipOf: () => '1.2.3.4' })
    await fetch(new Request('http://x/api/feedback', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(sample()) }))
    db.close()
    const ro = open(path, { readonly: true })
    expect(list(ro).length).toBe(1)
    expect(() => ro.query("INSERT INTO feedback (created_at, text, ip_hash) VALUES ('x', 'y', 'z')").run()).toThrow()
    ro.close()
    for (const f of [path, path + '-wal', path + '-shm']) require('fs').rmSync(f, { force: true })
  })
})

describe('the list and the export', () => {
  test('CSV: quoted where it must be, formulas defused, details in columns', async () => {
    const { db, post } = setup()
    await post({ ...sample(), text: 'said "hi",\nthen left', name: '=cmd()' })
    const csv = toCsv(list(db))
    const [head] = csv.split('\r\n')
    expect(head.startsWith('id,created_at,rating,text,name,email,build,scene,stage')).toBe(true)
    expect(head.endsWith(',log')).toBe(true)
    expect(csv).toContain('"said ""hi"",\nthen left"')
    expect(csv).toContain("'=cmd()")
    expect(csv).toContain('02-the-green')
    expect(toCsv(list(db), { withLog: false })).not.toContain('warn something')
    expect(csvCell(null)).toBe('')
    expect(csvCell(3)).toBe('3')
  })

  test('a line each, and one in full', async () => {
    const { db, post } = setup()
    await post({ ...sample(), email: 'p@example.com' })
    const r = list(db)[0]
    expect(line(r)).toContain('4/5')
    expect(line(r)).toContain('1a2b3c4')
    expect(line(r)).toContain('p@example.com')
    expect(full(r)).toContain('scene: 02-the-green')
    expect(full(r)).toContain('--- log ---')
  })

  test('tail cuts from a line start', () => {
    expect(tail('abc', 10)).toBe('abc')
    const t = tail('one\ntwo\nthree\nfour', 12)
    expect(t).toBe('three\nfour')
  })
})
