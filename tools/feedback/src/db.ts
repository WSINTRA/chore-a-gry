// The one SQLite file the entries are kept in (on the container's volume: /data/feedback.sqlite).
import { Database } from 'bun:sqlite'
import type { Entry } from './validate'

export interface Row {
  id: number
  created_at: string // ISO time, UTC
  text: string
  rating: number | null
  name: string | null
  email: string | null
  details: string | null // JSON
  log: string | null
  ip_hash: string
}

const SCHEMA = `
CREATE TABLE IF NOT EXISTS feedback (
  id         INTEGER PRIMARY KEY AUTOINCREMENT,
  created_at TEXT    NOT NULL,
  text       TEXT    NOT NULL,
  rating     INTEGER CHECK (rating BETWEEN 1 AND 5),
  name       TEXT,
  email      TEXT,
  details    TEXT,
  log        TEXT,
  ip_hash    TEXT    NOT NULL
);
CREATE INDEX IF NOT EXISTS feedback_created ON feedback (created_at);
`

export function open(path: string, { readonly = false } = {}): Database {
  const db = readonly ? new Database(path, { readonly: true }) : new Database(path, { create: true })
  if (!readonly) {
    db.exec('PRAGMA journal_mode = WAL')
    db.exec('PRAGMA busy_timeout = 3000')
    db.exec(SCHEMA)
  }
  return db
}

export function insert(db: Database, e: Entry, ipHash: string, now = new Date()): number {
  const q = db.query(
    'INSERT INTO feedback (created_at, text, rating, name, email, details, log, ip_hash) VALUES (?, ?, ?, ?, ?, ?, ?, ?) RETURNING id',
  )
  const r = q.get(now.toISOString(), e.text, e.rating, e.name, e.email, e.details ? JSON.stringify(e.details) : null, e.log, ipHash) as { id: number }
  return r.id
}

// newest first; `limit` 0 for all
export function list(db: Database, limit = 0): Row[] {
  const sql = 'SELECT * FROM feedback ORDER BY id DESC' + (limit > 0 ? ' LIMIT ?' : '')
  return (limit > 0 ? db.query(sql).all(limit) : db.query(sql).all()) as Row[]
}

export function get(db: Database, id: number): Row | null {
  return (db.query('SELECT * FROM feedback WHERE id = ?').get(id) as Row) ?? null
}

// entries older than `days` days removed (FEEDBACK_RETENTION_DAYS; 0 keeps everything)
export function prune(db: Database, days: number, now = new Date()): number {
  if (!(days > 0)) return 0
  const before = new Date(now.getTime() - days * 86400_000).toISOString()
  return db.query('DELETE FROM feedback WHERE created_at < ?').run(before).changes
}
