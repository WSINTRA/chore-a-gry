// How many entries one address may send in a while, kept in memory (a restart forgets it, which
// is fine for a game's feedback form). Keyed by the address's salted hash, never the address.
export class RateLimit {
  private hits = new Map<string, number[]>()
  constructor(readonly max = 5, readonly windowMs = 10 * 60_000) {}

  // true if this one is allowed (and counts it); false, with the seconds to wait, if not
  take(key: string, now = Date.now()): { ok: true } | { ok: false; retryAfter: number } {
    const since = now - this.windowMs
    const list = (this.hits.get(key) || []).filter((t) => t > since)
    if (list.length >= this.max) {
      this.hits.set(key, list)
      return { ok: false, retryAfter: Math.max(1, Math.ceil((list[0] + this.windowMs - now) / 1000)) }
    }
    list.push(now)
    this.hits.set(key, list)
    return { ok: true }
  }

  // forgets the addresses that have gone quiet (called now and then, so the map does not grow)
  sweep(now = Date.now()) {
    const since = now - this.windowMs
    for (const [k, list] of this.hits) if (!list.some((t) => t > since)) this.hits.delete(k)
  }

  get size() {
    return this.hits.size
  }
}
