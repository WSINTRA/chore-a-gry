// What a player may send (executor-wasm/feedback.js builds it), checked and capped. Anything not
// named here is dropped; a field over its cap is refused (the player's own words) or cut (the
// page's log, which the page caps already: kept from its end, the newest lines).

export const LIMITS = {
  text: 4000, // characters
  name: 100,
  email: 200,
  log: 64 * 1024, // bytes (UTF-8)
  detail: 400, // characters, each of the game's details
  body: 96 * 1024, // bytes, the whole request
}

// the game's details the page attaches (when the player leaves "include game details" on)
export const DETAIL_KEYS = [
  'build', // "Beta 1 · 1a2b3c4 · 2026-12-01" (pkg-webgpu/version.json)
  'scene', // the story's scene under way (story_scene)
  'stage', // and its stage (story_stage_id)
  'position', // "x, y, z" in metres
  'district',
  'street',
  'time', // the game's clock, "14:05"
  'day', // "Tuesday, three days till the fair"
  'browser', // "Chrome 140 on macOS"
  'ua', // the user agent
  'gpu', // the adapter: vendor / architecture / device / description
  'backend', // Metal / Direct3D 12 / Vulkan
  'quality', // the graphics preset
  'screen', // "1280x720 @2"
] as const
export type DetailKey = (typeof DETAIL_KEYS)[number]

export interface Entry {
  text: string
  rating: number | null
  name: string | null
  email: string | null
  details: Partial<Record<DetailKey, string>> | null
  log: string | null
}

export type Checked = { ok: true; entry: Entry } | { ok: false; error: string } | { ok: true; bot: true }

// control characters other than tab and newline, which have no business in any of it
const CONTROL = /[\u0000-\u0008\u000b\u000c\u000e-\u001f\u007f]/g
const clean = (s: string) => s.replace(/\r\n?/g, '\n').replace(CONTROL, '')

const bytes = (s: string) => Buffer.byteLength(s, 'utf8')

// the last `max` bytes of `s`, from a line's start where one is near
export function tail(s: string, max: number): string {
  if (bytes(s) <= max) return s
  const buf = Buffer.from(s, 'utf8')
  let cut = buf.subarray(buf.length - max).toString('utf8')
  // (a character split at the cut comes out as U+FFFD: drop it)
  cut = cut.replace(/^�+/, '')
  const nl = cut.indexOf('\n')
  return nl >= 0 && nl < 400 ? cut.slice(nl + 1) : cut
}

function optString(v: unknown, field: string, max: number): string | null | { error: string } {
  if (v === undefined || v === null) return null
  if (typeof v !== 'string') return { error: `${field} must be text` }
  const s = clean(v).trim()
  if (!s) return null
  if (s.length > max) return { error: `${field} is too long (at most ${max} characters)` }
  return s
}

export function check(body: unknown): Checked {
  if (!body || typeof body !== 'object' || Array.isArray(body)) return { ok: false, error: 'expected a JSON object' }
  const b = body as Record<string, unknown>
  // the honeypot: a field the page hides from people, which only a form-filling bot fills in
  if (typeof b.website === 'string' && b.website.trim() !== '') return { ok: true, bot: true }

  if (typeof b.text !== 'string') return { ok: false, error: 'text is required' }
  const text = clean(b.text).trim()
  if (!text) return { ok: false, error: 'text is required' }
  if (text.length > LIMITS.text) return { ok: false, error: `text is too long (at most ${LIMITS.text} characters)` }

  let rating: number | null = null
  if (b.rating !== undefined && b.rating !== null && b.rating !== '') {
    const r = typeof b.rating === 'string' ? Number(b.rating) : b.rating
    if (typeof r !== 'number' || !Number.isInteger(r) || r < 1 || r > 5) return { ok: false, error: 'rating must be a whole number from 1 to 5' }
    rating = r
  }

  const name = optString(b.name, 'name', LIMITS.name)
  if (name && typeof name === 'object') return { ok: false, ...name }
  const email = optString(b.email, 'email', LIMITS.email)
  if (email && typeof email === 'object') return { ok: false, ...email }
  if (typeof email === 'string' && !/^[^\s@]+@[^\s@]+$/.test(email)) return { ok: false, error: 'email does not look like an email address' }

  let details: Entry['details'] = null
  if (b.details !== undefined && b.details !== null) {
    if (typeof b.details !== 'object' || Array.isArray(b.details)) return { ok: false, error: 'details must be an object' }
    const d = b.details as Record<string, unknown>
    const out: Partial<Record<DetailKey, string>> = {}
    for (const k of DETAIL_KEYS) {
      const v = d[k]
      if (v === undefined || v === null) continue
      if (typeof v !== 'string' && typeof v !== 'number' && typeof v !== 'boolean') continue
      const s = clean(String(v)).trim().slice(0, LIMITS.detail)
      if (s) out[k] = s
    }
    if (Object.keys(out).length) details = out
  }

  let log: string | null = null
  if (b.log !== undefined && b.log !== null) {
    if (typeof b.log !== 'string') return { ok: false, error: 'log must be text' }
    const s = tail(clean(b.log), LIMITS.log)
    if (s.trim()) log = s
  }

  return { ok: true, entry: { text, rating, name: name as string | null, email: email as string | null, details, log } }
}
