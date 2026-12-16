// The analysis side of the anonymous stats (tools/telemetry/sessions-lib.mjs): raw events as the
// hub keeps them made into one row a visit and daily totals, for visits from before `tel` 2 (no
// summary: the stage from the events) and after (the summary, the ticks), with bots, the author's
// own and the deploy check left out.
//   node --test harness/telemetry/
import { test } from 'node:test'
import assert from 'node:assert/strict'
import { parseLines, sessionsFrom, dailyFrom, mergeDaily, toCsv, parseCsv, SESSION_COLUMNS, DAILY_COLUMNS } from '../../tools/telemetry/sessions-lib.mjs'

const row = (session, seq, idx, name, ts, labels = {}, measures = {}, more = {}) => ({ session, seq, idx, name, ts, ver: 'beta1+b004ad35', visitor: 'aaaaaaaaaaaaaaaa', browser: 'chrome', os: 'windows', bot: false, labels, measures, ...more })
// (as the first week's: a start and a gpu, nothing after)
const OLD = [
  row('deploycheck01', 0, 0, 'start', '2026-12-14T18:07:41Z', {}, {}, { ver: 'check', browser: 'firefox', os: 'linux' }),
  row('ld7hgJFHzNqX15xu', 0, 0, 'start', '2026-12-14T23:20:42Z', { 'dev.br': 'Firefox', 'dev.os': 'Linux' }, { 'dev.brv': 146, 'dev.dpr': 1 }),
  row('ld7hgJFHzNqX15xu', 0, 1, 'gpu', '2026-12-14T23:20:42Z', { ok: 'nogpu' }),
  row('zqJHx9tHDKLFSdHb', 0, 0, 'start', '2026-12-15T16:33:53Z', {}, {}, { bot: true }),
  row('zqJHx9tHDKLFSdHb', 0, 1, 'gpu', '2026-12-15T16:33:53Z', { ok: 'noadapter' }, {}, { bot: true }),
  row('t9IhhR88R9CltP7O', 0, 0, 'start', '2026-12-16T00:39:04Z', { 'src.ref': 'www.linkedin.com' }, {}, { ver: 'beta1+a5378666', visitor: 'bbbbbbbbbbbbbbbb' }),
  row('t9IhhR88R9CltP7O', 0, 1, 'gpu', '2026-12-16T00:39:05Z', { ok: 'ok' }, {}, { ver: 'beta1+a5378666', visitor: 'bbbbbbbbbbbbbbbb' }),
]
// (a visit with the new fields: crashed before, played, ticks, hidden once, then left)
const NEW = [
  row('NewVisit00000001', 0, 0, 'start', '2026-12-20T10:00:00Z', { tel: '2', 'src.s': 'linkedin', 'src.c': 'li-dec', 'dev.brv': '26', 'dev.dpr': '3', nav: 'reload', prev: 'wasm' }, { prev_p: 40 }),
  row('NewVisit00000001', 0, 1, 'gpu', '2026-12-20T10:00:01Z', { ok: 'ok' }, { ms: 30 }),
  row('NewVisit00000001', 1, 0, 'load', '2026-12-20T10:00:20Z', { ok: 'true', cache: 'cold', tex: 'astc' }, { 'ms.assets': 19400, kb: 90000 }),
  row('NewVisit00000001', 2, 0, 'play', '2026-12-20T10:00:30Z', { how: 'new', input: 'pad', since: '0' }),
  row('NewVisit00000001', 3, 0, 'tick', '2026-12-20T10:01:30Z', { mode: 'foot' }, { act: 60, 'fps.p50': 30, 'rec.jb': 1 }),
  row('NewVisit00000001', 3, 1, 'tick', '2026-12-20T10:02:30Z', { mode: 'car' }, { act: 50, 'fps.p50': 40, 'rec.ar': 1, mem: 700 }),
  row('NewVisit00000001', 4, 0, 'sum', '2026-12-20T10:02:40Z', { stage: 'play', bucket: '1-5' }, { play_s: 110, p: 100 }),
  row('NewVisit00000001', 5, 0, 'end', '2026-12-20T10:06:00Z', { stage: 'play', bucket: '5-15', mode: 'car', eggs: 'derby' }, { play_s: 320, p: 100, title_s: 9 }),
  row('Internal00000001', 0, 0, 'start', '2026-12-20T11:00:00Z', { tel: '2', int: 'true' }, {}, { bot: true }),
]

test('raw lines: one event a line, broken lines skipped', () => {
  assert.equal(parseLines(OLD.map((r) => JSON.stringify(r)).join('\n') + '\n{broken\n\n').length, OLD.length)
})

test('the first week\'s visits: the deploy check and the bot left out, the stage from the events', () => {
  const s = sessionsFrom(OLD)
  assert.deepEqual(s.map((r) => r.session), ['ld7hgJFHzNqX15xu', 't9IhhR88R9CltP7O'])
  const [ff, ios] = s
  assert.deepEqual([ff.tel, ff.gpu, ff.stage, ff.stop, ff.dev_brv, ff.dpr, ff.played, ff.last_word], ['1', 'nogpu', 'page', 'nogpu', '146', '1', 'false', 'none'])
  assert.deepEqual([ios.source, ios.stage, ios.stop, ios.day], ['www.linkedin.com', 'gpu', null, '2026-12-16'])
  assert.deepEqual(sessionsFrom(OLD, { all: true }).map((r) => r.kind), ['check', 'visit', 'bot', 'visit'])
})

test('a visit with the summary and ticks: the end\'s word over the sum\'s, time by mode, the record, the campaign\'s channel', () => {
  const campaigns = new Map([['li-dec', { tag: 'li-dec', channel: 'linkedin-post' }]])
  const releases = new Map([['b004ad35', { hash: 'b004ad35', date: '2026-12-14' }]])
  const [v] = sessionsFrom(NEW, { campaigns, releases })
  assert.equal(v.session, 'NewVisit00000001')
  assert.deepEqual([v.stage, v.played, v.play_s, v.bucket, v.last_mode, v.eggs, v.title_s, v.last_word], ['play', 'true', 320, '5-15', 'car', 'derby', 9, 'end'])
  assert.deepEqual([v.prev, v.prev_p, v.nav, v.load_s, v.load_kb, v.cache, v.tex], ['wasm', 40, 'reload', 19.4, 90000, 'cold', 'astc'])
  assert.deepEqual([v.ticks, v.act_s, v.foot_s, v.car_s, v.rec_jb, v.rec_ar, v.fps_p50, v.mem_mb], [2, 110, 60, 50, 1, 1, 35, 700])
  assert.deepEqual([v.channel, v.release], ['linkedin-post', '2026-12-14'])
})

test('daily totals: people only, kept for days whose raw files are gone', () => {
  const s = sessionsFrom([...OLD, ...NEW])
  const d = dailyFrom(s)
  assert.deepEqual(d.map((r) => [r.day, r.source, r.sessions, r.gpu_ok, r.played, r.played_5m, r.crashed_before]), [
    ['2026-12-14', 'direct', 1, 0, 0, 0, 0], ['2026-12-16', 'www.linkedin.com', 1, 1, 0, 0, 0], ['2026-12-20', 'linkedin', 1, 1, 1, 1, 1],
  ])
  const kept = [{ day: '2026-09-01', source: 'direct', sessions: '5' }, { day: '2026-12-14', source: 'direct', sessions: '99' }]
  const merged = mergeDaily(kept, d, ['2026-12-14', '2026-12-16', '2026-12-20'])
  assert.deepEqual(merged.map((r) => [r.day, String(r.sessions)]), [['2026-09-01', '5'], ['2026-12-14', '1'], ['2026-12-16', '1'], ['2026-12-20', '1']])
})

test('CSV: quoted cells round-trip, every column written', () => {
  const s = sessionsFrom([...OLD, ...NEW])
  const back = parseCsv(toCsv(s, SESSION_COLUMNS))
  assert.equal(back.length, s.length)
  assert.deepEqual(Object.keys(back[0]), SESSION_COLUMNS)
  assert.deepEqual(parseCsv(toCsv([{ day: 'a,"b"', source: 'x\ny' }], DAILY_COLUMNS))[0].day, 'a,"b"')
})
