#!/usr/bin/env node
// The anonymous stats end to end: the game's page (executor-wasm/telemetry.js) through a real
// sentinalysis daemon and hub into Postgres, and out through the hub's insights API. Run on the
// Studio, after a build, by harness/integration/telemetry.sh (see harness/README.md,
// "Integration tests"):
//
//   CAG_SLOT=telemetry harness/remote.sh build --no-test
//   CAG_SLOT=telemetry harness/remote.sh sh 'sh harness/integration/telemetry.sh'
//
// 1. builds `sentinel` from the sentinalysis checkout (read only; its own target folder);
// 2. makes a throwaway database, starts a hub (gRPC and its loopback HTTP side), makes a daemon
//    key allowed `choreagry` and a reader key, starts a daemon with the beacon route on
//    127.0.0.1:9100 whose allowed origin is the test page's (http://localhost:4190), flushing
//    every 3 s; the configs and logs go in harness/out/integration/telemetry/;
// 3. runs the scenario `telemetry-live` with the page's /api/beacon passed on to the daemon
//    (HW_BEACON; hw.mjs's server does what nginx does on the site), stats on (`?stats=1`);
// 4. checks through the insights API (the reader key) and Postgres what was stored; then a
//    beacon from a wrong Origin (403, nothing added) and the same scenario with `?stats=0`
//    (nothing sent);
// 5. stops everything and drops the database, whatever happened, and prints PASS or FAIL.
//
// Settings (environment): SENTINALYSIS_DIR (/Users/ws/formasimplex/sentinalysis-gh/version2),
// PROTOC ($HOME/.cache/sentinel-protoc/bin/protoc), SENTINEL_TARGET
// ($HOME/.cache/chore-a-gry/sentinel-it-target), IT_DB (sentinel_it), IT_PG
// (postgresql://ws@localhost), IT_KEEP=1 (leave the database and the logs for a look).
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { spawn, spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { versionLabel } from '../../executor-wasm/telemetry-events.js'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const HARNESS = path.resolve(HERE, '..')
const ROOT = path.resolve(HARNESS, '..')
const OUT = path.join(HARNESS, 'out', 'integration', 'telemetry')
const SENT = process.env.SENTINALYSIS_DIR || '/Users/ws/formasimplex/sentinalysis-gh/version2'
const TARGET = process.env.SENTINEL_TARGET || path.join(os.homedir(), '.cache', 'chore-a-gry', 'sentinel-it-target')
const PROTOC = process.env.PROTOC || path.join(os.homedir(), '.cache', 'sentinel-protoc', 'bin', 'protoc')
const DB = process.env.IT_DB || 'sentinel_it'
const PG = process.env.IT_PG || 'postgresql://ws@localhost'
const DATABASE_URL = `${PG}/${DB}`
const KEEP = process.env.IT_KEEP === '1'
const APP = 'choreagry'
const PORTS = { grpc: 50071, http: 8091, beacon: 9100, page: 4190 }
const ORIGIN = `http://localhost:${PORTS.page}`
const FLUSH_S = 3
const BIN = path.join(TARGET, 'release', 'sentinel')

const results = []
const ok = (name, pass, detail = '') => { results.push({ name, pass: !!pass, detail }); console.log(`  ${pass ? 'PASS' : 'FAIL'} ${name}${detail ? `  (${detail})` : ''}`) }
const sleep = (ms) => new Promise((r) => setTimeout(r, ms))
const procs = []
let dbMade = false

function sh(cmd, args, opts = {}) {
  const r = spawnSync(cmd, args, { encoding: 'utf8', maxBuffer: 1 << 26, ...opts })
  return { code: r.status, out: (r.stdout || '') + (r.stderr || '') }
}
const psql = (sql) => sh('psql', [DATABASE_URL, '-v', 'ON_ERROR_STOP=1', '-Atc', sql])

function start(name, args, env = {}) {
  const log = fs.openSync(path.join(OUT, `${name}.log`), 'w')
  const p = spawn(BIN, args, { cwd: OUT, env: { ...process.env, RUST_LOG: process.env.RUST_LOG || 'info', ...env }, stdio: ['ignore', log, log] })
  procs.push({ name, p })
  return p
}
async function waitHttp(url, secs, what) {
  for (let i = 0; i < secs * 4; i++) {
    try { const r = await fetch(url); if (r.ok) return true } catch (e) { /* not up yet */ }
    await sleep(250)
  }
  throw new Error(`${what} did not come up at ${url} (see ${OUT})`)
}
// (each run writes out/webgpu/telemetry-live/; its report is read before the next run)
function hwRun(extra = []) {
  console.log(`$ node hw.mjs run telemetry-live ${extra.join(' ')}`)
  const r = sh('node', ['hw.mjs', 'run', 'telemetry-live', ...extra], {
    cwd: HARNESS, env: { ...process.env, HW_BEACON: `http://127.0.0.1:${PORTS.beacon}/v1/telemetry/${APP}`, HW_HOST: 'localhost', HW_PORT: String(PORTS.page), HW_HUMAN: '1' },
  })
  console.log(r.out.split('\n').filter((l) => /^(ok|FAILED)|PASS|FAIL|^\s+!/.test(l)).map((l) => '    ' + l.trim()).join('\n'))
  let report = null
  try { report = JSON.parse(fs.readFileSync(path.join(HARNESS, 'out', 'webgpu', 'telemetry-live', 'report.json'), 'utf8')) } catch (e) { /* no report */ }
  return { code: r.code, report }
}
const reader = { key: '' }
async function insights() {
  const r = await fetch(`http://127.0.0.1:${PORTS.http}/api/v1/telemetry/insights?app=${APP}&days=1`, { headers: { authorization: `Bearer ${reader.key}` } })
  if (!r.ok) throw new Error(`insights: HTTP ${r.status}`)
  return r.json()
}
const count = () => Number(psql(`SELECT count(*) FROM telemetry_events WHERE app = '${APP}'`).out.trim())
// waits until the stored events stop changing for two flushes (and `want` holds, if given)
async function settle(want = () => true, secs = 60) {
  let last = -1, still = 0
  for (let i = 0; i < secs; i++) {
    const n = count()
    still = n === last ? still + 1 : 0
    last = n
    if (still >= FLUSH_S * 2 && want(n)) return n
    await sleep(1000)
  }
  return last
}

function teardown() {
  for (const { p } of procs) { try { p.kill('SIGTERM') } catch (e) { /* gone */ } }
  if (dbMade && !KEEP) sh('dropdb', ['--if-exists', '--maintenance-db', `${PG}/postgres`, DB])
}
for (const sig of ['SIGINT', 'SIGTERM']) process.on(sig, () => { teardown(); process.exit(130) })

async function main() {
  fs.rmSync(OUT, { recursive: true, force: true })
  fs.mkdirSync(OUT, { recursive: true })
  if (!fs.existsSync(path.join(ROOT, 'executor-wasm', 'pkg-webgpu', 'chore_client_bg.wasm'))) throw new Error('no game build: run `harness/remote.sh build` first')

  // ---------------------------------------------------------------- 1. the binary
  console.log(`== building sentinel from ${SENT} (target ${TARGET})`)
  const b = sh('cargo', ['build', '--release', '--locked', '--bin', 'sentinel', '--manifest-path', path.join(SENT, 'Cargo.toml'), '--target-dir', TARGET], { env: { ...process.env, PROTOC } })
  if (b.code !== 0) { console.log(b.out.split('\n').slice(-40).join('\n')); throw new Error('sentinel did not build') }
  ok('sentinel builds', true)

  // ---------------------------------------------------------------- 2. database, hub, keys, daemon
  for (const [what, port] of Object.entries(PORTS)) {
    const busy = sh('lsof', ['-nP', `-iTCP:${port}`, '-sTCP:LISTEN']).out.trim()
    if (busy) throw new Error(`port ${port} (${what}) is taken:\n${busy}`)
  }
  sh('dropdb', ['--if-exists', '--maintenance-db', `${PG}/postgres`, DB])
  const made = sh('createdb', ['--maintenance-db', `${PG}/postgres`, DB])
  if (made.code !== 0) throw new Error('createdb: ' + made.out)
  dbMade = true
  const hubYaml = path.join(OUT, 'hub.yaml')
  fs.writeFileSync(hubYaml, `# made by harness/integration/telemetry.mjs
hub:
  enabled: true
  grpc_host: 127.0.0.1
  grpc_port: ${PORTS.grpc}
  http:
    enabled: true
    host: 127.0.0.1
    port: ${PORTS.http}
    public_url: http://127.0.0.1:${PORTS.http}
daemon:
  enabled: false
`)
  start('hub', ['--hub', '-c', hubYaml], { DATABASE_URL })
  await waitHttp(`http://127.0.0.1:${PORTS.http}/api/v1/health`, 60, 'the hub')
  const keyOf = (out) => (/^\s*key:\s+(snt_\S+)/m.exec(out) || [])[1]
  const dk = sh(BIN, ['-c', hubYaml, 'hub-key', 'create', 'it-daemon', '--telemetry-app', APP], { cwd: OUT, env: { ...process.env, DATABASE_URL } })
  const rk = sh(BIN, ['-c', hubYaml, 'hub-key', 'create-reader', 'it-reader'], { cwd: OUT, env: { ...process.env, DATABASE_URL } })
  const daemonKey = keyOf(dk.out)
  reader.key = keyOf(rk.out)
  if (!daemonKey || !reader.key) throw new Error('hub-key did not give keys:\n' + dk.out + rk.out)
  const daemonYaml = path.join(OUT, 'daemon.yaml')
  fs.writeFileSync(daemonYaml, `# made by harness/integration/telemetry.mjs
hub:
  enabled: false
daemon:
  enabled: true
  hub_addr: 127.0.0.1:${PORTS.grpc}
  api_key: ${daemonKey}
  logs_enabled: false
  containers: []
  metrics_interval_secs: 300
  telemetry:
    enabled: true
    listen: 127.0.0.1:${PORTS.beacon}
    apps:
      - name: ${APP}
        origins: ["${ORIGIN}"]
    trust_x_real_ip: true
    flush_interval_secs: ${FLUSH_S}
`)
  fs.chmodSync(daemonYaml, 0o600)
  start('daemon', ['--daemon', '-c', daemonYaml])
  await waitHttp(`http://127.0.0.1:${PORTS.beacon}/healthz`, 30, 'the daemon\'s beacon route')
  ok('database, hub, keys and daemon up', true, `db ${DB}, hub ${PORTS.grpc}/${PORTS.http}, beacon ${PORTS.beacon}, origin ${ORIGIN}`)

  // ---------------------------------------------------------------- 3. the game, stats on
  console.log('== the game with stats on')
  const run = hwRun()
  ok('scenario telemetry-live passes (stats on)', run.code === 0 && run.report && !run.report.failed, run.report ? `${run.report.checks.filter((c) => c.ok).length}/${run.report.checks.length} checks, ${run.report.console.length} errors` : 'no report')
  const fin = (run.report && run.report.final) || {}
  ok('the page sent and nothing failed', fin.telemetry_on === true && fin.telemetry_failed === 0 && fin.telemetry_batches > 0, `batches ${fin.telemetry_batches}, kinds ${fin.telemetry_kinds}`)

  // ---------------------------------------------------------------- 4. what the hub has
  const stored = await settle((n) => n > 0)
  const ins = await insights()
  fs.writeFileSync(path.join(OUT, 'insights.json'), JSON.stringify(ins, null, 2))
  const names = new Set(ins.events.map((e) => e.name))
  const measures = new Set(ins.measures.map((m) => `${m.name} ${m.measure}`))
  const vjson = JSON.parse(fs.readFileSync(path.join(ROOT, 'executor-wasm', 'pkg-webgpu', 'version.json'), 'utf8'))
  const label = versionLabel(vjson)
  ok('no bot traffic (the run looks like a person\'s browser)', ins.totals.bot_sessions === 0, `bot_sessions ${ins.totals.bot_sessions}`)
  ok('one session', ins.totals.sessions === 1, `sessions ${ins.totals.sessions}, bot sessions ${ins.totals.bot_sessions}, events ${ins.totals.events} (${stored} rows)`)
  ok('one unique visitor', ins.totals.visitor_days === 1, `visitor_days ${ins.totals.visitor_days}`)
  ok('played', ins.totals.played_sessions === 1, `played_sessions ${ins.totals.played_sessions}`)
  for (const k of ['start', 'gpu', 'load', 'play', 'sum', 'end']) ok(`event ${k} present`, names.has(k))
  const egg = (id) => ins.milestones.find((m) => m.kind === 'egg' && m.id === id)
  ok('egg arcade counted', egg('arcade') && egg('arcade').sessions === 1, JSON.stringify(egg('arcade') || null))
  ok('egg derby counted', egg('derby') && egg('derby').sessions === 1, JSON.stringify(egg('derby') || null))
  ok('load timings present', ['pre', 'mod', 'wasm', 'assets'].every((m) => measures.has(`load ms.${m}`)), [...measures].filter((m) => m.startsWith('load')).join(', '))
  ok('frame rate present', measures.has('tick fps.p50') && measures.has('tick fps.p10'), [...measures].filter((m) => m.startsWith('tick')).join(', '))
  ok('download and check timings present', measures.has('load kb') && measures.has('gpu ms'), [...measures].filter((m) => /^(load|gpu) /.test(m)).join(', '))
  ok('the summary says how far it got', measures.has('end p') && measures.has('end play_s') && measures.has('sum play_s'), [...measures].filter((m) => /^(end|sum) /.test(m)).join(', '))
  const gpuWhy = (ins.outcomes || []).filter((o) => o.name === 'gpu')
  ok('the gpu outcome is ok with no reason', gpuWhy.length === 1 && gpuWhy[0].outcome === 'ok' && gpuWhy[0].why === '', JSON.stringify(gpuWhy))
  const labels = psql(`SELECT labels->>'tel' || '/' || coalesce(labels->>'dev.brv', '') || '/' || coalesce(labels->>'nav', '') FROM telemetry_events WHERE name = 'start'`).out.trim()
  ok('start says its events\' version, the browser version as a label, how it was reached', /^2\/\d+\/navigate$/.test(labels), labels)
  const tickMode = psql(`SELECT string_agg(DISTINCT labels->>'mode', ',') FROM telemetry_events WHERE name = 'tick'`).out.trim()
  ok('ticks say what he was on', /\b(foot|car)\b/.test(tickMode), tickMode)
  ok('version label is the build stamp', ins.versions.length === 1 && ins.versions[0].version === label, `${ins.versions.map((v) => v.version).join(', ')} vs ${label}`)
  const src = ins.sources[0] || {}
  ok('source is direct (no campaign in the address)', ins.sources.length === 1 && src.source === 'direct', JSON.stringify(ins.sources))

  // ---------------------------------------------------------------- 5. nothing personal in Postgres
  const tables = psql("SELECT string_agg(table_name, ',') FROM information_schema.tables WHERE table_schema = 'public' AND table_name LIKE 'telemetry%'").out.trim()
  const cols = psql("SELECT string_agg(column_name, ',') FROM information_schema.columns WHERE table_schema = 'public' AND table_name LIKE 'telemetry%' AND column_name ~* '(^ip|_ip$|addr|agent_string|user_agent|^ua$)'").out.trim()
  const leaks = []
  for (const t of tables.split(',').filter(Boolean)) {
    const n = psql(`SELECT count(*) FROM ${t} r WHERE row_to_json(r)::text ~* '127\\.0\\.0\\.1|::1|::ffff|localhost|mozilla/|applewebkit|khtml|headlesschrome|gecko\\)|safari/'`).out.trim()
    if (n !== '0') leaks.push(`${t}: ${n} rows`)
  }
  ok('no IP address or user agent string in the telemetry tables', !cols && !leaks.length && tables, `tables ${tables}; suspicious columns: ${cols || 'none'}; rows: ${leaks.join(', ') || 'none'}`)
  const browsers = psql(`SELECT string_agg(DISTINCT browser || '/' || os, ',') FROM telemetry_events`).out.trim()
  ok('only the coarse browser and system families are kept', /^[a-z]+\/[a-z]+(,[a-z]+\/[a-z]+)*$/.test(browsers), browsers)

  // ---------------------------------------------------------------- 6. a wrong Origin
  const before = count()
  const bad = await fetch(`http://127.0.0.1:${PORTS.beacon}/v1/telemetry/${APP}`, {
    method: 'POST', headers: { origin: 'https://evil.example', 'content-type': 'text/plain', 'x-real-ip': '203.0.113.9', 'user-agent': 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36' },
    body: JSON.stringify({ v: 1, sid: 'wrongorigin01', seq: 0, ver: label, t: 10, evs: [{ k: 'start', t: 5 }] }),
  })
  const afterBad = await settle()
  ok('a beacon from a wrong Origin gets 403', bad.status === 403, `HTTP ${bad.status}`)
  ok('... and adds nothing', afterBad === before, `${before} -> ${afterBad} rows`)

  // ---------------------------------------------------------------- 7. opted out
  console.log('== the game with ?stats=0')
  const out = hwRun(['--query', 'stats=0'])
  const of = (out.report && out.report.final) || {}
  ok('scenario telemetry-live passes with ?stats=0', out.code === 0 && out.report && !out.report.failed, out.report ? `${out.report.checks.filter((c) => c.ok).length}/${out.report.checks.length} checks` : 'no report')
  ok('the page sent nothing', of.telemetry_on === false && of.telemetry_off === 'query' && of.telemetry_batches === 0, `on ${of.telemetry_on}, off ${of.telemetry_off}, batches ${of.telemetry_batches}`)
  const afterOut = await settle()
  const ins2 = await insights()
  ok('... and the hub has nothing new', afterOut === afterBad && ins2.totals.sessions === 1, `${afterBad} -> ${afterOut} rows, sessions ${ins2.totals.sessions}`)
}

let crashed = null
try { await main() } catch (e) { crashed = e; ok('the run got through', false, String(e && e.message || e)) }
finally { teardown() }
const failed = results.filter((r) => !r.pass)
console.log(`\n${failed.length ? 'FAIL' : 'PASS'}  telemetry integration: ${results.length - failed.length}/${results.length} checks passed${failed.length ? '; failed: ' + failed.map((r) => r.name).join('; ') : ''}`)
console.log(`  logs, configs and insights.json: ${OUT}${KEEP ? `; database ${DB} kept` : ''}`)
process.exit(failed.length || crashed ? 1 : 0)
