// Reading the entries, on the server (the database is opened read-only):
//
//   bun run list                 the newest 50, one line each
//   bun run list --all           every one
//   bun run list --limit 10
//   bun run show 12              one in full: the text, the contact, the game's details, the log
//   bun run export > feedback.csv     every entry as CSV (the log too; --no-log leaves it out)
//
// In the container: docker compose exec feedback bun run list (and so on; for the CSV add -T:
// docker compose exec -T feedback bun run export > feedback.csv).
import { get, list, open, type Row } from './db'

export function csvCell(v: unknown): string {
  if (v === null || v === undefined) return ''
  let s = String(v)
  // (a cell a spreadsheet would take for a formula is kept as text)
  if (/^[=+\-@\t\r]/.test(s)) s = "'" + s
  return /[",\n\r]/.test(s) ? '"' + s.replace(/"/g, '""') + '"' : s
}

const DETAIL_COLS = ['build', 'scene', 'stage', 'position', 'district', 'street', 'time', 'day', 'browser', 'ua', 'gpu', 'backend', 'quality', 'screen']

export function toCsv(rows: Row[], { withLog = true } = {}): string {
  const cols = ['id', 'created_at', 'rating', 'text', 'name', 'email', ...DETAIL_COLS, ...(withLog ? ['log'] : [])]
  const out = [cols.join(',')]
  for (const r of rows) {
    const d = r.details ? (JSON.parse(r.details) as Record<string, string>) : {}
    const rec: Record<string, unknown> = { ...d, id: r.id, created_at: r.created_at, rating: r.rating, text: r.text, name: r.name, email: r.email, log: r.log }
    out.push(cols.map((c) => csvCell(rec[c])).join(','))
  }
  return out.join('\r\n') + '\r\n'
}

export function line(r: Row): string {
  const d = r.details ? (JSON.parse(r.details) as Record<string, string>) : {}
  const who = [r.name, r.email].filter(Boolean).join(' ')
  const text = r.text.replace(/\s+/g, ' ')
  return [
    String(r.id).padStart(4),
    r.created_at.slice(0, 16).replace('T', ' '),
    r.rating ? `${r.rating}/5` : ' - ',
    (d.build || '').split(' · ')[1] || '-',
    (text.length > 70 ? text.slice(0, 69) + '…' : text).padEnd(70),
    who,
  ].join('  ')
}

export function full(r: Row): string {
  const L = [`#${r.id}  ${r.created_at}  ${r.rating ? `fun ${r.rating}/5` : 'no rating'}`]
  if (r.name || r.email) L.push(`From: ${[r.name, r.email].filter(Boolean).join(' ')}`)
  L.push('', r.text, '')
  if (r.details) for (const [k, v] of Object.entries(JSON.parse(r.details))) L.push(`${k}: ${v}`)
  if (r.log) L.push('', '--- log ---', r.log)
  return L.join('\n')
}

if (import.meta.main) {
  const [cmd = 'list', ...args] = process.argv.slice(2)
  const file = process.env.FEEDBACK_DB || '/data/feedback.sqlite'
  let db
  try {
    db = open(file, { readonly: true })
  } catch (e) {
    console.error(`cannot open ${file}: ${(e as Error).message} (set FEEDBACK_DB, or run it in the container)`)
    process.exit(1)
  }
  if (cmd === 'list') {
    const i = args.indexOf('--limit')
    const n = args.includes('--all') ? 0 : i >= 0 ? Number(args[i + 1]) || 50 : 50
    const rows = list(db, n)
    for (const r of rows) console.log(line(r))
    console.log(`(${rows.length} shown${n ? `, newest ${n} at most: --all for every one` : ''}; bun run show <id> for one in full)`)
  } else if (cmd === 'show') {
    const r = get(db, Number(args[0]))
    if (!r) {
      console.error(`no entry ${args[0]}`)
      process.exit(1)
    }
    console.log(full(r))
  } else if (cmd === 'export') {
    process.stdout.write(toCsv(list(db).reverse(), { withLog: !args.includes('--no-log') }))
  } else {
    console.error('usage: bun run list [--all | --limit N] | bun run show <id> | bun run export [--no-log] > feedback.csv')
    process.exit(2)
  }
}
