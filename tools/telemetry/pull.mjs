#!/usr/bin/env node
// The anonymous stats' raw events, a UTC day to a file, from the sentinalysis hub's Postgres
// (telemetry_events) to this machine; then raw days past 90 are deleted, as the hub deletes its
// own, so the privacy line's "raw records go after 90 days" holds for this copy too
// (tools/telemetry/README.md).
//
//   node tools/telemetry/pull.mjs --ssh <host> [--psql '<command>'] [--from YYYY-MM-DD] [--to YYYY-MM-DD] [--dir ~/cag-telemetry]
//
// --ssh: the hub's host, as ssh knows it (CAG_STATS_SSH); --psql: the command there that runs
// psql on the hub's database (CAG_STATS_PSQL; default `sudo -n -u postgres psql -d sentinel`,
// which needs that one command allowed without a password for a run nobody watches). Days from
// --from (default: the day of the newest file kept, else 2026-12-09) to --to (default: today,
// whose file is made again on the next run). Writes <dir>/raw/<day>.ndjson, then runs
// sessions.mjs (sessions.csv, daily.csv) before any raw day is deleted.
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { spawnSync } from 'node:child_process'

const args = process.argv.slice(2)
const flag = (n, d) => { const i = args.indexOf('--' + n); return i >= 0 ? args[i + 1] : d }
const dir = flag('dir', process.env.CAG_STATS_DIR || path.join(os.homedir(), 'cag-telemetry')).replace(/^~/, os.homedir())
const host = flag('ssh', process.env.CAG_STATS_SSH || '')
const psql = flag('psql', process.env.CAG_STATS_PSQL || 'sudo -n -u postgres psql -d sentinel')
const APP = 'choreagry'
const KEEP_DAYS = 90
if (!host) { console.error('pull.mjs: --ssh <host> (or CAG_STATS_SSH) is needed: the hub\'s host'); process.exit(2) }

const raw = path.join(dir, 'raw')
fs.mkdirSync(raw, { recursive: true, mode: 0o700 })
const day = (d) => d.toISOString().slice(0, 10)
const kept = fs.readdirSync(raw).filter((f) => /^\d{4}-\d\d-\d\d\.ndjson$/.test(f)).sort()
const from = new Date((flag('from', kept.length ? kept[kept.length - 1].slice(0, 10) : '2026-12-09')) + 'T00:00:00Z')
const to = new Date(flag('to', day(new Date())) + 'T00:00:00Z')
if (!(from <= to)) { console.error('pull.mjs: --from must not be after --to'); process.exit(2) }

// one JSON object a row, the columns analysis needs (no IP or user agent exists in the table)
const query = (d0, d1) => `SELECT json_build_object('session', session, 'seq', seq, 'idx', idx, 'name', name, 'ts', timestamp, 'ver', app_version, 'visitor', visitor, 'browser', browser, 'os', os, 'bot', bot, 'measures', measures, 'labels', labels) FROM telemetry_events WHERE app = '${APP}' AND timestamp >= '${d0}' AND timestamp < '${d1}' ORDER BY session, seq, idx`
// (the remote command is one string for the remote shell: the query in single quotes)
const q1 = (s) => `'${s.replace(/'/g, `'\\''`)}'`

let total = 0
for (let d = new Date(from); d <= to; d = new Date(d.getTime() + 86400000)) {
  const d0 = day(d), d1 = day(new Date(d.getTime() + 86400000))
  const r = spawnSync('ssh', ['-o', 'BatchMode=yes', host, `${psql} -X -v ON_ERROR_STOP=1 -At -c ${q1(query(d0, d1))}`], { encoding: 'utf8', maxBuffer: 1 << 28 })
  if (r.status !== 0) { console.error(`pull.mjs: ${d0}: ${(r.stderr || '').trim() || 'ssh failed'}`); process.exit(1) }
  const lines = r.stdout.split('\n').filter((l) => l.startsWith('{'))
  fs.writeFileSync(path.join(raw, d0 + '.ndjson'), lines.join('\n') + (lines.length ? '\n' : ''), { mode: 0o600 })
  total += lines.length
  console.log(`${d0}: ${lines.length} events`)
}

// the visits and daily totals made again (sessions.mjs), so daily.csv has every day before its raw
// file goes; then raw days past KEEP_DAYS go, as on the hub
const made = spawnSync(process.execPath, [path.join(path.dirname(new URL(import.meta.url).pathname), 'sessions.mjs'), '--dir', dir], { stdio: 'inherit' })
if (made.status !== 0) { console.error('pull.mjs: sessions.mjs failed: no raw day deleted'); process.exit(1) }
const cut = day(new Date(Date.now() - KEEP_DAYS * 86400000))
for (const f of fs.readdirSync(raw)) if (/^\d{4}-\d\d-\d\d\.ndjson$/.test(f) && f.slice(0, 10) < cut) { fs.unlinkSync(path.join(raw, f)); console.log(`${f.slice(0, 10)}: deleted (over ${KEEP_DAYS} days)`) }
console.log(`${total} events in ${raw}`)
