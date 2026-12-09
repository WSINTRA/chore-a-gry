// The anonymous stats' event builders (executor-wasm/telemetry-events.js), against the server's
// contract (sentinalysis version2/docs/telemetry-client.md) as kept in fixtures/v1/: each valid
// fixture is what a builder makes from scripted inputs (t, sid and the error fingerprint masked),
// every builder's output keeps to the flattening rules, and the invalid fixtures break them.
//   node --test harness/telemetry/
import { test } from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import * as ev from '../../executor-wasm/telemetry-events.js'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const FIX = path.join(HERE, 'fixtures', 'v1')
const fixture = (name) => JSON.parse(fs.readFileSync(path.join(FIX, name + '.json'), 'utf8'))
const envOf = (e) => JSON.parse(ev.pack([e], { sid: 'q7Z2mX0bYk4uTn1a', seq: 0, ver: 'beta1+a1b2c3d', t: 0 }).body)
const mask = (env) => { const c = structuredClone(env); for (const e of c.evs) { e.t = 0; if (e.k === 'err') e.fp = 'FP' } return c }
const same = (name, e) => {
  assert.equal(ev.contractProblem(e), '', `${name}: ${ev.contractProblem(e)}`)
  assert.deepEqual(mask(envOf(e)), fixture(name))
}

const SAFARI_IOS = 'Mozilla/5.0 (iPhone; CPU iPhone OS 26_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148 Instagram 400.0.0'
const NEEDS = { limits: { maxStorageTexturesPerShaderStage: 6, maxBindGroups: 4 } }

test('the builders make the contract fixtures', () => {
  const src = ev.parseCampaign('?utm_source=Instagram&utm_medium=social&utm_campaign=launch-dec&utm_content=story1', 'https://l.instagram.com/?u=https%3A%2F%2Fchoreagry.com', SAFARI_IOS, 'choreagry.com')
  const dev = ev.deviceInfo({ kind: 'phone', browser: { name: 'Safari', ver: 26, os: 'iOS' }, ua: SAFARI_IOS, screenW: 393, screenH: 852, dpr: 3, touch: true, lang: 'en-GB' })
  same('start', ev.startEvent({ t: 412, version: { beta: 1, hash: 'a1b2c3d', dirty: false }, src, dev, quality: { level: 'low', from: 'phone' }, ret: false, wd: false }))
  same('gpu', ev.gpuEvent({ t: 1830, no: null, adapter: { vendor: 'apple', architecture: 'metal-3', device: 'secret', description: 'Apple M2 Max', fallback: false, limits: { maxStorageTexturesPerShaderStage: 8, maxBindGroups: 4 } }, needs: NEEDS }))
  same('gpu-short', ev.gpuEvent({ t: 1830, no: { why: 'short', detail: 'maxStorageTexturesPerShaderStage 4 (needs 6)' }, adapter: { vendor: 'intel', architecture: 'gen-9', fallback: false, limits: { maxStorageTexturesPerShaderStage: 4, maxBindGroups: 4 } }, needs: NEEDS }))
  same('load', ev.loadEvent({ t: 14210, ok: true, marks: { pre: 1830.2, mod: 2900, wasm: 4019.6, assets: 14100 } }))
  same('load-failed', ev.loadEvent({ t: 9120, ok: false, why: 'load' }))
  same('play', ev.playEvent({ t: 20500, how: 'continue', input: 'mouse' }))
  const h = ev.newHist()
  for (const [fps, n] of [[31, 1], [45, 4], [48, 2], [59, 30], [60, 23]]) for (let i = 0; i < n; i++) ev.addFps(h, fps)
  same('tick', ev.tickEvent({ t: 80500, act: 58, q: 'high', inCar: true, scene: '02-a', fps: ev.fpsSummary(h) }))
  same('err', ev.errEvent({ t: 95321, kind: 'panic', msg: 'panicked at core/src/sim/graph.rs:412:9: index out of bounds: the len is 3 but the index is 7\nstack backtrace' }))
  const seen = new Set()
  same('ms-scene', ev.diffSnapshot({ story_scene: '' }, { story_scene: '02-the-green' }, seen)[0])
  same('ms-egg', ev.diffSnapshot({ derby_played: 0 }, { derby_played: 1 }, seen)[0])
  same('ms-first', ev.diffSnapshot({ in_car: false }, { in_car: true }, seen)[0])
  same('end', ev.endEvent({ t: 1800000, why: 'pagehide', playS: 1650, scenes: 3, eggs: ['clocks', 'derby'], errs: { '9f3c21aa': 3 } }))
})

test('every valid fixture keeps to the contract, and every invalid one breaks it', () => {
  for (const f of fs.readdirSync(FIX).filter((f) => f.endsWith('.json'))) {
    const env = JSON.parse(fs.readFileSync(path.join(FIX, f), 'utf8'))
    assert.equal(env.v, 1)
    assert.match(env.sid, /^[A-Za-z0-9_-]{8,64}$/)
    for (const e of env.evs) assert.equal(ev.contractProblem(e), '', `${f}: ${ev.contractProblem(e)}`)
  }
  for (const f of fs.readdirSync(path.join(FIX, 'invalid'))) {
    const env = JSON.parse(fs.readFileSync(path.join(FIX, 'invalid', f), 'utf8'))
    assert.notEqual(ev.contractProblem(env.evs[0]), '', `invalid/${f} passed`)
  }
})

test('campaigns: utm tags, the short ?c=ig form, the referrer host only, in-app browsers', () => {
  const a = ev.parseCampaign('?c=ig-launch', '', '', 'choreagry.com')
  assert.deepEqual([a.s, a.c, a.ref, a.app], ['instagram', 'ig-launch', null, null])
  assert.equal(ev.parseCampaign('?c=poster', '', '', 'x').s, null)
  const b = ev.parseCampaign('', 'https://www.google.com/search?q=chore+a+gry', '', 'choreagry.com')
  assert.equal(b.ref, 'www.google.com')
  assert.equal(ev.parseCampaign('', 'https://choreagry.com/?x=1', '', 'choreagry.com').ref, null)
  assert.equal(ev.parseCampaign('', 'not a url', '', 'x').ref, null)
  assert.equal(ev.inAppBrowser('Mozilla/5.0 (iPhone) [FBAN/FBIOS;FBAV/450.0]'), 'facebook')
  assert.equal(ev.inAppBrowser('Mozilla/5.0 (Linux; Android 14) musical_ly_2023 TikTok'), 'tiktok')
  assert.equal(ev.inAppBrowser('Mozilla/5.0 (Windows NT 10.0) Chrome/140'), null)
  const xbox = ev.deviceInfo({ browser: { name: 'Edge', ver: 140, os: 'Windows' }, ua: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64; Xbox; Xbox Series X) Edg/140' })
  assert.equal(xbox.os, 'Xbox')
  const unknown = ev.deviceInfo({ browser: { name: 'an unknown browser', ver: 0, os: 'an unknown system' } })
  assert.deepEqual([unknown.br, unknown.os], ['other', 'other'])
})

test('screen and pixel-ratio classes, playtime buckets, percentiles', () => {
  assert.deepEqual([[390, 844], [1280, 720], [1920, 1080], [300, 200], [700, 500]].map(([w, h]) => ev.classifyScreen(w, h)), ['m', 'l', 'xl', 'xs', 's'])
  assert.deepEqual([1, 1.25, 1.5, 2, 2.625, 3.5].map(ev.classifyDpr), [1, 1.5, 1.5, 2, 3, 3])
  assert.deepEqual([0, 30, 60, 299, 300, 1650, 3599, 3600].map(ev.bucket), ['0', '0-1', '1-5', '1-5', '5-15', '15-30', '30-60', '60+'])
  const h = ev.newHist()
  for (let i = 1; i <= 100; i++) ev.addFps(h, i)
  assert.equal(ev.percentile(h, 0.5), 50)
  assert.equal(ev.percentile(h, 0.1), 10)
  assert.deepEqual(ev.fpsSummary(h), { p50: 50, p10: 10, min: 1 })
  assert.equal(ev.fpsSummary(ev.newHist()), null)
  ev.addFps(h, 500); ev.addFps(h, -3)
  assert.equal(h[120], 1); assert.equal(h[0], 1)
})

test('errors: the same panic at another address has the same fingerprint; quoted text is scrubbed', () => {
  const a = 'panicked at core/src/sim/graph.rs:412:9: index out of bounds: the len is 3 but the index is 7'
  const b = 'panicked at core/src/sim/graph.rs:412:9: index out of bounds: the len is 12 but the index is 40'
  assert.equal(ev.fingerprint('panic', a), ev.fingerprint('panic', b))
  assert.notEqual(ev.fingerprint('panic', a), ev.fingerprint('panic', a.replace('412:9', '413:9')))
  assert.notEqual(ev.fingerprint('panic', a), ev.fingerprint('console', a))
  assert.match(ev.fingerprint('panic', a), /^[0-9a-f]{8}$/)
  const m = ev.scrubMessage('name "Jimmy Smith" not found at https://choreagry.com/x?y=1 ptr 0xdeadbeef00\nsecond line')
  assert.ok(!/Jimmy|choreagry|deadbeef|second/.test(m), m)
  assert.ok(ev.scrubMessage('x'.repeat(500)).length <= 200)
})

test('milestones: a scene once, the derby 0 to 1 once, a repeat nothing, the arcade leaving idle', () => {
  const seen = new Set()
  assert.deepEqual(ev.diffSnapshot(null, { story_scene: '', derby_played: 0, eggs_arcade: 'idle' }, seen), [])
  const step = (p, n) => ev.diffSnapshot(p, n, seen).map((e) => `${e.m}:${e.id}`)
  assert.deepEqual(step({ story_scene: '' }, { story_scene: '02-a' }), ['scene:02-a'])
  assert.deepEqual(step({ story_scene: '02-a' }, { story_scene: '02-a' }), [])
  assert.deepEqual(step({ derby_played: 0 }, { derby_played: 1 }), ['egg:derby'])
  assert.deepEqual(step({ derby_played: 1 }, { derby_played: 2 }), [])
  assert.deepEqual(step({ eggs_arcade: 'idle' }, { eggs_arcade: 'flicker' }), ['egg:arcade'])
  assert.deepEqual(step({ eggs_arcade: 'gone' }, { eggs_arcade: 'idle' }), [])
  assert.deepEqual(step({ clocks_found: false, eggs_picked: 0, eggs_genie: false, eggs_yard_said: 0 }, { clocks_found: true, eggs_picked: 2, eggs_genie: true, eggs_yard_said: 1 }), ['egg:clocks', 'egg:mushroom', 'egg:genie', 'egg:yardman'])
  assert.deepEqual(step({ on_trap: false, in_car: false }, { on_trap: true, in_car: true }), ['first:car', 'first:trap'])
  assert.deepEqual(ev.eggsSeen(seen).sort(), ['arcade', 'clocks', 'derby', 'genie', 'mushroom', 'yardman'])
  assert.equal(ev.scenesSeen(seen), 1)
  // (a save loaded with the clocks found already: the first snapshot is not a find)
  assert.deepEqual(ev.diffSnapshot(null, { clocks_found: true }, new Set()), [])
})

test('the envelope stays under 4 KB with 30 worst-case events, and one event always goes', () => {
  const worst = ev.errEvent({ kind: 'rejection', msg: 'x'.repeat(400) })
  const queue = Array.from({ length: 40 }, () => ({ ...worst, t: 1e9 }))
  const p = ev.pack(queue, { sid: 'A'.repeat(16), seq: 99999, ver: 'beta99+0123456789abcdef.dirty', t: 1e9 })
  assert.ok(p.body.length <= ev.MAX_BYTES, `${p.body.length} bytes`)
  assert.ok(p.n >= 1 && p.n <= ev.MAX_EVENTS)
  assert.equal(ev.pack([], { sid: 'x', seq: 0, ver: '', t: 0 }), null)
  const huge = { k: 'end', t: 0, eggs: Array(2000).fill('derby') }
  assert.equal(ev.pack([huge, huge], { sid: 'A'.repeat(16), seq: 0, ver: 'v', t: 0 }).n, 1)
  // (the start event at its fullest is well inside the label and measure caps)
  const full = ev.startEvent({ version: { beta: 1, hash: 'abcdef0', dirty: true }, src: ev.parseCampaign('?utm_source=a&utm_medium=b&utm_campaign=c&utm_content=d', 'https://e.f/', 'Instagram', 'x'), dev: ev.deviceInfo({ browser: { name: 'Chrome', ver: 140, os: 'Android' }, lang: 'en' }), quality: { level: 'low', from: 'phone' } })
  assert.equal(ev.contractProblem(full), '')
})

test('the queue drops the oldest tick first, never the funnel', () => {
  const q = []
  for (const k of ['start', 'gpu', 'load', 'play']) ev.enqueue(q, { k }, 6)
  ev.enqueue(q, { k: 'tick', n: 1 }, 6); ev.enqueue(q, { k: 'ms', n: 2 }, 6); ev.enqueue(q, { k: 'tick', n: 3 }, 6)
  assert.deepEqual(q.map((e) => e.k), ['start', 'gpu', 'load', 'play', 'ms', 'tick'])
  ev.enqueue(q, { k: 'err' }, 6); ev.enqueue(q, { k: 'err' }, 6)
  assert.deepEqual(q.map((e) => e.k).slice(0, 4), ['start', 'gpu', 'load', 'play'])
  assert.equal(q.length, 6)
})

test('opt-out: ?stats=0, the switch, GPC and DNT, the harness, the config', () => {
  const on = { enabled: true, url: '/api/beacon', query: '' }
  assert.equal(ev.optOut(on), '')
  assert.equal(ev.optOut({ ...on, url: '' }), 'config')
  assert.equal(ev.optOut({ ...on, enabled: false }), 'config')
  assert.equal(ev.optOut({ ...on, query: '?stats=0' }), 'query')
  assert.equal(ev.optOut({ ...on, query: '?auto=test&stats=1&stats=0' }), 'query')
  assert.equal(ev.optOut({ ...on, stored: 'off' }), 'switch')
  assert.equal(ev.optOut({ ...on, gpc: true }), 'gpc')
  assert.equal(ev.optOut({ ...on, dnt: '1' }), 'dnt')
  assert.equal(ev.optOut({ ...on, query: '?auto=test' }), 'harness')
  assert.equal(ev.optOut({ ...on, query: '?auto=walk&stats=1' }), 'harness')
  // a harness run that asks sends, even before config.js is switched on, but not past an opt-out
  assert.equal(ev.optOut({ ...on, enabled: false, query: '?auto=test&stats=1' }), '')
  assert.equal(ev.optOut({ ...on, query: '?auto=test&stats=1', gpc: true }), 'gpc')
  // (outside the harness ?stats=1 turns nothing on)
  assert.equal(ev.optOut({ ...on, enabled: false, query: '?stats=1' }), 'config')
})

test('the version label and the session id', () => {
  assert.equal(ev.versionLabel({ beta: 1, hash: 'e3b1bdc9', dirty: false }), 'beta1+e3b1bdc9')
  assert.equal(ev.versionLabel({ beta: 2, hash: 'abc', dirty: true }), 'beta2+abc.dirty')
  assert.equal(ev.versionLabel({ beta: 1, hash: '' }), 'beta1+dev')
  const sid = ev.sessionId(new Uint8Array(16).map((_, i) => i * 17))
  assert.match(sid, /^[A-Za-z0-9]{16}$/)
})

test('the snapshot fields read are documented in the harness docs', () => {
  const docs = [path.join(HERE, '..', 'README.md'), ...fs.readdirSync(path.join(HERE, '..', 'docs')).map((f) => path.join(HERE, '..', 'docs', f))]
  const text = docs.filter((f) => f.endsWith('.md')).map((f) => fs.readFileSync(f, 'utf8')).join('\n')
  for (const f of ev.READS) assert.match(text, new RegExp(`\\b${f}\\b`), `${f} is not in harness/docs or README`)
})
