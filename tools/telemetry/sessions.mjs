#!/usr/bin/env node
// One row a visit, and daily totals, from the raw days pull.mjs keeps (tools/telemetry/README.md).
//
//   node tools/telemetry/sessions.mjs [--dir ~/cag-telemetry] [--all]
//
// Reads <dir>/raw/*.ndjson and, if they are there, <dir>/campaigns.csv (tag, channel, ...) and
// <dir>/releases.csv (hash, date, ...); writes <dir>/sessions.csv (people's visits; `--all` keeps
// bots, the author's own and the deploy check, with their `kind`) and <dir>/daily.csv, whose days
// are kept after their raw files are gone. Nothing here leaves the machine.
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { parseLines, sessionsFrom, dailyFrom, mergeDaily, toCsv, parseCsv, SESSION_COLUMNS, DAILY_COLUMNS } from './sessions-lib.mjs'

const args = process.argv.slice(2)
const flag = (n, d) => { const i = args.indexOf('--' + n); return i >= 0 ? args[i + 1] : d }
const dir = flag('dir', process.env.CAG_STATS_DIR || path.join(os.homedir(), 'cag-telemetry')).replace(/^~/, os.homedir())
const all = args.includes('--all')
const raw = path.join(dir, 'raw')
if (!fs.existsSync(raw)) { console.error(`no raw days in ${raw}: run pull.mjs first`); process.exit(1) }

const read = (f) => (fs.existsSync(f) ? fs.readFileSync(f, 'utf8') : '')
const files = fs.readdirSync(raw).filter((f) => /^\d{4}-\d\d-\d\d\.ndjson$/.test(f)).sort()
const rows = files.flatMap((f) => parseLines(read(path.join(raw, f))))
const campaigns = new Map(parseCsv(read(path.join(dir, 'campaigns.csv'))).map((c) => [c.tag, c]))
const releases = new Map(parseCsv(read(path.join(dir, 'releases.csv'))).map((r) => [r.hash, r]))

const sessions = sessionsFrom(rows, { all, campaigns, releases })
fs.writeFileSync(path.join(dir, 'sessions.csv'), toCsv(sessions, SESSION_COLUMNS))
const visits = all ? sessions.filter((s) => s.kind === 'visit') : sessions
const daily = mergeDaily(parseCsv(read(path.join(dir, 'daily.csv'))), dailyFrom(visits), files.map((f) => f.slice(0, 10)))
fs.writeFileSync(path.join(dir, 'daily.csv'), toCsv(daily, DAILY_COLUMNS))
console.log(`${files.length} raw days, ${rows.length} events -> ${sessions.length} sessions (sessions.csv), ${daily.length} day-source rows (daily.csv) in ${dir}`)
