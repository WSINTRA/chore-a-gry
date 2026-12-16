// The anonymous stats' raw events (one JSON object a line, as pull.mjs fetches them from the hub's
// telemetry_events) made into one row a visit and daily totals, for a spreadsheet, DuckDB or
// pandas. Pure functions, no files: sessions.mjs reads and writes; harness/telemetry/sessions.test.mjs
// tests. The fields are the page's (harness/docs/telemetry.md); a visit from before `tel` 2 has
// no `sum` or `end` summary, so its stage is worked out from its events.

// A raw row: { session, seq, idx, name, ts, ver, visitor, browser, os, bot, measures, labels }
export function parseLines(text) {
  const rows = []
  for (const line of String(text).split('\n')) {
    const l = line.trim()
    if (!l) continue
    try { rows.push(JSON.parse(l)) } catch (e) { /* a broken line: skipped */ }
  }
  return rows
}

const STAGES = ['page', 'gpu', 'mod', 'wasm', 'loaded', 'play']
const furthest = (a, b) => (STAGES.indexOf(b) > STAGES.indexOf(a) ? b : a)
const median = (xs) => { const v = xs.filter((x) => typeof x === 'number').sort((a, b) => a - b); if (!v.length) return null; const m = v.length >> 1; return v.length % 2 ? v[m] : (v[m - 1] + v[m]) / 2 }
const num = (x) => (typeof x === 'number' && Number.isFinite(x) ? x : x == null || x === '' ? null : Number.isFinite(Number(x)) ? Number(x) : null)

// What a visit was: a person's, a bot's, the author's own (`int`), or the deploy check
export function visitKind(evs) {
  if (evs.some((e) => e.ver === 'check')) return 'check'
  if (evs.some((e) => e.labels && e.labels.int === 'true')) return 'internal'
  if (evs.some((e) => e.bot)) return 'bot'
  return 'visit'
}

// The columns of sessions.csv, in order
export const SESSION_COLUMNS = ['session', 'day', 'first_ts', 'last_ts', 'kind', 'ver', 'tel', 'visitor', 'browser', 'os',
  'source', 'campaign', 'content', 'ref', 'in_app', 'channel', 'dev_kind', 'dev_os', 'dev_br', 'dev_brv', 'screen', 'dpr', 'touch', 'lang',
  'returning', 'nav', 'prev', 'prev_p', 'perf', 'quality', 'gpu', 'gpu_why', 'gpu_ms', 'webgl', 'gpu_vendor', 'gpu_arch',
  'load_ok', 'load_why', 'load_s', 'load_kb', 'cache', 'tex', 'net', 'played', 'play_how', 'play_input', 'save_scenes', 'save_jobs', 'since', 'since_pre',
  'stage', 'stop', 'download_pct', 'title_s', 'play_s', 'bucket', 'scenes', 'eggs', 'last_mode', 'last_district', 'heat', 'stage_id', 'since_fail_s',
  'ticks', 'act_s', 'foot_s', 'car_s', 'bike_s', 'scooter_s', 'trap_s', 'rec_hurt', 'rec_killed', 'rec_ch', 'rec_ar', 'rec_wr', 'rec_jb', 'rec_hs',
  'fps_p50', 'fps_p10', 'ft_p95', 'mem_mb', 'errors', 'error_kinds', 'ux', 'settings', 'last_word', 'release']

// One row a visit from its raw events. `campaigns`: a Map of campaign tag to its row (channel),
// `releases`: a Map of build hash to its row (date).
export function sessionRow(evs, { campaigns = new Map(), releases = new Map() } = {}) {
  evs = [...evs].sort((a, b) => (a.seq ?? 0) - (b.seq ?? 0) || (a.idx ?? 0) - (b.idx ?? 0) || String(a.ts).localeCompare(String(b.ts)))
  const first = (name) => evs.find((e) => e.name === name)
  const last = (name) => [...evs].reverse().find((e) => e.name === name)
  const L = (e, k) => (e && e.labels ? e.labels[k] ?? null : null)
  const M = (e, k) => (e && e.measures ? num(e.measures[k]) : null)
  const ts = evs.map((e) => e.ts).filter(Boolean).sort()
  const start = first('start'), gpu = first('gpu'), load = first('load'), play = first('play')
  const word = last('end') || last('sum')
  const ticks = evs.filter((e) => e.name === 'tick')
  const r = Object.fromEntries(SESSION_COLUMNS.map((c) => [c, null]))
  Object.assign(r, {
    session: evs[0].session, first_ts: ts[0] || null, last_ts: ts[ts.length - 1] || null, day: ts[0] ? String(ts[0]).slice(0, 10) : null,
    kind: visitKind(evs), ver: evs[0].ver, visitor: evs.find((e) => e.visitor)?.visitor || null, browser: evs[0].browser, os: evs[0].os,
  })
  if (start) {
    Object.assign(r, {
      tel: L(start, 'tel') || '1', source: L(start, 'src.s') || L(start, 'src.ref') || 'direct', campaign: L(start, 'src.c'), content: L(start, 'src.ct'),
      ref: L(start, 'src.ref'), in_app: L(start, 'src.app'), dev_kind: L(start, 'dev.kind'), dev_os: L(start, 'dev.os'), dev_br: L(start, 'dev.br'),
      // (before tel 2 the browser's version and the pixel ratio were numbers)
      dev_brv: L(start, 'dev.brv') ?? (M(start, 'dev.brv') !== null ? String(M(start, 'dev.brv')) : null),
      dpr: L(start, 'dev.dpr') ?? (M(start, 'dev.dpr') !== null ? String(M(start, 'dev.dpr')) : null),
      screen: L(start, 'dev.scr'), touch: L(start, 'dev.touch'), lang: L(start, 'dev.lang'), returning: L(start, 'ret'), nav: L(start, 'nav'),
      prev: L(start, 'prev'), prev_p: M(start, 'prev_p'), perf: L(start, 'perf'), quality: L(start, 'q.level'),
    })
    const c = r.campaign && campaigns.get(r.campaign)
    if (c) r.channel = c.channel || null
  }
  if (gpu) Object.assign(r, { gpu: L(gpu, 'ok'), gpu_why: L(gpu, 'why'), gpu_ms: M(gpu, 'ms'), webgl: L(gpu, 'webgl'), gpu_vendor: L(gpu, 'vendor'), gpu_arch: L(gpu, 'arch') })
  if (load) Object.assign(r, { load_ok: L(load, 'ok'), load_why: L(load, 'why'), load_s: M(load, 'ms.assets') === null ? null : Math.round(M(load, 'ms.assets') / 100) / 10, load_kb: M(load, 'kb'), cache: L(load, 'cache'), tex: L(load, 'tex'), net: L(load, 'net') })
  if (play) Object.assign(r, { played: 'true', play_how: L(play, 'how'), play_input: L(play, 'input'), save_scenes: M(play, 'sv.scenes'), save_jobs: M(play, 'sv.jobs'), since: L(play, 'since'), since_pre: L(play, 'since_pre') })
  else r.played = 'false'
  // how far it got: the summary's word, else worked out from the events (visits before tel 2)
  let stage = 'page'
  if (gpu && L(gpu, 'ok') === 'ok') stage = 'gpu'
  if (load && L(load, 'ok') === 'true') stage = 'loaded'
  if (play) stage = 'play'
  if (word) stage = furthest(stage, L(word, 'stage') || 'page')
  r.stage = stage
  r.stop = (word && L(word, 'stop')) || (gpu && L(gpu, 'ok') !== 'ok' ? L(gpu, 'ok') : null) || (load && L(load, 'ok') === 'false' ? L(load, 'why') : null)
  if (word) {
    Object.assign(r, {
      download_pct: M(word, 'p'), title_s: M(word, 'title_s'), play_s: M(word, 'play_s'), bucket: L(word, 'bucket'), scenes: M(word, 'scenes'), eggs: L(word, 'eggs'),
      last_mode: L(word, 'mode'), last_district: L(word, 'district'), heat: M(word, 'heat'), stage_id: L(word, 'stage_id'), since_fail_s: M(word, 'since_fail_s'),
    })
  }
  r.last_word = last('end') ? 'end' : last('sum') ? 'sum' : 'none'
  r.ticks = ticks.length
  r.act_s = ticks.reduce((n, e) => n + (M(e, 'act') || 0), 0)
  if (r.play_s === null && ticks.length) r.play_s = r.act_s
  for (const m of ['foot', 'car', 'bike', 'scooter', 'trap']) r[m + '_s'] = ticks.filter((e) => (L(e, 'mode') || (L(e, 'in_car') === 'true' ? 'car' : 'foot')) === m).reduce((n, e) => n + (M(e, 'act') || 0), 0)
  for (const k of ['hurt', 'killed', 'ch', 'ar', 'wr', 'jb', 'hs']) r['rec_' + k] = ticks.reduce((n, e) => n + (M(e, 'rec.' + k) || 0), 0)
  r.fps_p50 = median(ticks.map((e) => M(e, 'fps.p50')))
  r.fps_p10 = median(ticks.map((e) => M(e, 'fps.p10')))
  r.ft_p95 = median(ticks.map((e) => M(e, 'ft.p95')))
  const mems = ticks.map((e) => M(e, 'mem')).filter((x) => x !== null)
  r.mem_mb = mems.length ? Math.max(...mems) : null
  const errs = evs.filter((e) => e.name === 'err')
  r.errors = new Set(errs.map((e) => L(e, 'fp'))).size
  r.error_kinds = [...new Set(errs.map((e) => L(e, 'kind')).filter(Boolean))].join(',') || null
  r.ux = evs.filter((e) => e.name === 'ux').map((e) => L(e, 'what')).join(',') || null
  r.settings = evs.filter((e) => e.name === 'set').length
  const hash = String(r.ver || '').replace(/^beta\d+\+/, '').replace(/\.dirty$/, '')
  const rel = releases.get(hash)
  if (rel) r.release = rel.date || null
  return r
}

// Every visit's row, oldest first; `all`: keep bots, the author's own and the deploy check too
export function sessionsFrom(rows, { all = false, campaigns, releases } = {}) {
  const by = new Map()
  for (const e of rows) { if (!e || !e.session) continue; if (!by.has(e.session)) by.set(e.session, []); by.get(e.session).push(e) }
  const out = [...by.values()].map((evs) => sessionRow(evs, { campaigns, releases }))
  return out.filter((r) => all || r.kind === 'visit').sort((a, b) => String(a.first_ts).localeCompare(String(b.first_ts)))
}

// Daily totals by source (people's visits only): kept for good, after the raw days are gone
export const DAILY_COLUMNS = ['day', 'source', 'sessions', 'visitors', 'gpu_ok', 'loaded', 'played', 'played_5m', 'crashed_before', 'play_s_sum']
export function dailyFrom(sessions) {
  const by = new Map()
  for (const s of sessions) {
    if (s.kind !== 'visit') continue
    const key = `${s.day}\u0000${s.source || 'direct'}`
    if (!by.has(key)) by.set(key, { day: s.day, source: s.source || 'direct', sessions: 0, visitors: new Set(), gpu_ok: 0, loaded: 0, played: 0, played_5m: 0, crashed_before: 0, play_s_sum: 0 })
    const d = by.get(key)
    d.sessions++
    d.visitors.add(s.visitor || s.session)
    if (s.gpu === 'ok') d.gpu_ok++
    if (STAGES.indexOf(s.stage) >= STAGES.indexOf('loaded')) d.loaded++
    if (s.played === 'true') d.played++
    if ((s.play_s || 0) >= 300) d.played_5m++
    if (s.prev) d.crashed_before++
    d.play_s_sum += s.play_s || 0
  }
  return [...by.values()].map((d) => ({ ...d, visitors: d.visitors.size })).sort((a, b) => a.day.localeCompare(b.day) || a.source.localeCompare(b.source))
}
// The kept daily totals with the fresh ones: a day the raw files still have is made again, a day
// they no longer have is kept as it was
export function mergeDaily(kept, fresh, rawDays) {
  const have = new Set(rawDays)
  return [...kept.filter((d) => !have.has(d.day)), ...fresh].sort((a, b) => a.day.localeCompare(b.day) || a.source.localeCompare(b.source))
}

// ---------------------------------------------------------------- CSV
const cell = (v) => { if (v === null || v === undefined) return ''; const s = String(v); return /[",\n\r]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s }
export const toCsv = (rows, columns) => [columns.join(','), ...rows.map((r) => columns.map((c) => cell(r[c])).join(','))].join('\n') + '\n'
export function parseCsv(text) {
  const rows = [], out = []
  let row = [], f = '', q = false
  const s = String(text || '')
  for (let i = 0; i < s.length; i++) {
    const c = s[i]
    if (q) { if (c === '"' && s[i + 1] === '"') { f += '"'; i++ } else if (c === '"') q = false; else f += c; continue }
    if (c === '"') q = true
    else if (c === ',') { row.push(f); f = '' }
    else if (c === '\n' || c === '\r') { if (c === '\r' && s[i + 1] === '\n') i++; row.push(f); f = ''; rows.push(row); row = [] }
    else f += c
  }
  if (f !== '' || row.length) { row.push(f); rows.push(row) }
  const [head, ...body] = rows.filter((r) => r.length > 1 || r[0] !== '')
  if (!head) return out
  for (const r of body) out.push(Object.fromEntries(head.map((h, i) => [h.trim(), r[i] ?? ''])))
  return out
}
