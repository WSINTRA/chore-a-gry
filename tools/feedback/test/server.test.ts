// The service as it runs (src/server.ts in a process of its own, on a free port, a file database)
// and the CLI read over the same file.
import { afterAll, beforeAll, expect, test } from 'bun:test'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'

const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'feedback-'))
const db = path.join(dir, 'feedback.sqlite')
const port = 20000 + Math.floor(Math.random() * 20000)
const root = path.join(import.meta.dir, '..')
const env = { ...process.env, FEEDBACK_DB: db, FEEDBACK_PORT: String(port), FEEDBACK_HOST: '127.0.0.1', FEEDBACK_SALT: 'a-test-salt-of-some-length' }
let proc: ReturnType<typeof Bun.spawn>
let out = ''
const base = `http://127.0.0.1:${port}`

beforeAll(async () => {
  proc = Bun.spawn(['bun', 'src/server.ts'], { cwd: root, env, stdout: 'pipe', stderr: 'pipe' })
  for (let i = 0; i < 100; i++) {
    try {
      if ((await fetch(base + '/api/feedback/health')).ok) return
    } catch {}
    await Bun.sleep(50)
  }
  throw new Error('the service did not start')
})
afterAll(async () => {
  proc.kill()
  fs.rmSync(dir, { recursive: true, force: true })
})

test('refuses to start without a salt', () => {
  const r = Bun.spawnSync(['bun', 'src/server.ts'], { cwd: root, env: { ...env, FEEDBACK_SALT: '', FEEDBACK_PORT: String(port + 1) } })
  expect(r.exitCode).toBe(1)
  expect(r.stderr.toString()).toContain('FEEDBACK_SALT')
})

test('a post through the running service, then list and export read it', async () => {
  const r = await fetch(base + '/api/feedback', {
    method: 'POST',
    headers: { 'content-type': 'application/json', 'x-real-ip': '192.0.2.44' },
    body: JSON.stringify({ text: 'Secret words about the sheep', rating: 3, details: { build: 'Beta 1 · abcdef1 · 2026-12-01', scene: '05-crossing-over' } }),
  })
  expect(r.status).toBe(201)
  // a body over the server's cap
  const big = await fetch(base + '/api/feedback', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ text: 'x', log: 'y'.repeat(200_000) }) }).catch(() => null)
  expect(big === null || big.status === 413).toBe(true)

  const list = Bun.spawnSync(['bun', 'src/cli.ts', 'list'], { cwd: root, env })
  expect(list.exitCode).toBe(0)
  expect(list.stdout.toString()).toContain('Secret words about the sheep')
  expect(list.stdout.toString()).toContain('3/5')
  const csv = Bun.spawnSync(['bun', 'src/cli.ts', 'export'], { cwd: root, env })
  expect(csv.stdout.toString()).toContain('05-crossing-over')
  expect(csv.stdout.toString()).not.toContain('192.0.2.44')
  const show = Bun.spawnSync(['bun', 'src/cli.ts', 'show', '1'], { cwd: root, env })
  expect(show.stdout.toString()).toContain('scene: 05-crossing-over')
})

test('the service logs neither the message nor the address', async () => {
  proc.kill()
  await proc.exited
  out = (await new Response(proc.stdout as ReadableStream).text()) + (await new Response(proc.stderr as ReadableStream).text())
  expect(out).toContain('listening')
  expect(out).not.toContain('sheep')
  expect(out).not.toContain('192.0.2.44')
})
