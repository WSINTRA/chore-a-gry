// The service: `bun run start` (in the container: docker compose up -d). Settings from the
// environment (.env.example):
//   FEEDBACK_SALT            the secret the addresses are hashed with (required, 16+ characters)
//   FEEDBACK_DB              the SQLite file (default /data/feedback.sqlite)
//   FEEDBACK_PORT            the port (default 8787); FEEDBACK_HOST (default 0.0.0.0 in the
//                            container, whose port compose publishes on 127.0.0.1 only)
//   FEEDBACK_RATE            entries per address per 10 minutes (default 5)
//   FEEDBACK_RETENTION_DAYS  entries older than this are deleted, checked hourly (default 0: kept)
import { app } from './app'
import { open, prune } from './db'
import { RateLimit } from './limit'
import { LIMITS } from './validate'

const env = process.env
const salt = env.FEEDBACK_SALT || ''
if (salt.length < 16) {
  console.error('feedback: set FEEDBACK_SALT to a long random secret (openssl rand -hex 32); see .env.example')
  process.exit(1)
}
const file = env.FEEDBACK_DB || '/data/feedback.sqlite'
const port = Number(env.FEEDBACK_PORT || 8787)
const hostname = env.FEEDBACK_HOST || '0.0.0.0'
const retention = Number(env.FEEDBACK_RETENTION_DAYS || 0)

const db = open(file)
const limit = new RateLimit(Number(env.FEEDBACK_RATE || 5), 10 * 60_000)
const tidy = () => {
  limit.sweep()
  const n = prune(db, retention)
  if (n) console.log(`feedback: deleted ${n} entries older than ${retention} days`)
}
tidy()
setInterval(tidy, 60 * 60_000)

const server = Bun.serve({ port, hostname, maxRequestBodySize: LIMITS.body, fetch: app({ db, salt, limit }) })
console.log(`feedback: listening on ${server.hostname}:${server.port}, database ${file}${retention > 0 ? `, keeping ${retention} days` : ''}`)

for (const sig of ['SIGINT', 'SIGTERM'] as const)
  process.on(sig, () => {
    server.stop()
    db.close()
    process.exit(0)
  })
