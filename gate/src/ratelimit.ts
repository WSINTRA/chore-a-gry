// A fixed-window limiter in memory: enough to stop someone hammering checkout or guessing codes
// from one address. One process only; a restart forgets.
import type { MiddlewareHandler } from 'hono'

export function rateLimit(opts: { limit: number; windowMs: number; key: (c: Parameters<MiddlewareHandler>[0]) => string }): MiddlewareHandler {
  const hits = new Map<string, { n: number; reset: number }>()
  return async (c, next) => {
    const now = Date.now()
    if (hits.size > 10_000) for (const [k, v] of hits) if (v.reset <= now) hits.delete(k)
    const k = opts.key(c)
    let h = hits.get(k)
    if (!h || h.reset <= now) hits.set(k, (h = { n: 0, reset: now + opts.windowMs }))
    if (++h.n > opts.limit) {
      c.header('Retry-After', String(Math.ceil((h.reset - now) / 1000)))
      return c.json({ error: 'Steady on. Try again in a bit.' }, 429)
    }
    await next()
  }
}
