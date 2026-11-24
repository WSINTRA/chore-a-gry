// Small crypto helpers on Web Crypto, so they run the same under Bun and Vitest.

const enc = new TextEncoder()

export const hex = (b: ArrayBuffer | Uint8Array) =>
  Array.from(b instanceof Uint8Array ? b : new Uint8Array(b), (x) => x.toString(16).padStart(2, '0')).join('')

export async function sha256(s: string): Promise<string> {
  return hex(await crypto.subtle.digest('SHA-256', enc.encode(s)))
}

export async function hmac(key: string, msg: string): Promise<Uint8Array> {
  const k = await crypto.subtle.importKey('raw', enc.encode(key), { name: 'HMAC', hash: 'SHA-256' }, false, ['sign'])
  return new Uint8Array(await crypto.subtle.sign('HMAC', k, enc.encode(msg)))
}

export async function hmacHex(key: string, msg: string): Promise<string> {
  return hex(await hmac(key, msg))
}

/** Compares two strings in time that does not depend on where they differ. */
export function safeEqual(a: string, b: string): boolean {
  const x = enc.encode(a)
  const y = enc.encode(b)
  let diff = x.length ^ y.length
  for (let i = 0; i < Math.max(x.length, y.length); i++) diff |= (x[i] ?? 0) ^ (y[i] ?? 0)
  return diff === 0
}

/** A random token for URLs and headers (32 bytes, base64url). */
export function randomToken(bytes = 32): string {
  const b = crypto.getRandomValues(new Uint8Array(bytes))
  return btoa(String.fromCharCode(...b)).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '')
}

/** Crockford base32: no I, L, O or U, so codes survive being read out or written down. */
const CROCKFORD = '0123456789ABCDEFGHJKMNPQRSTVWXYZ'

/** The unlock code for a grant: twelve characters (60 bits) of HMAC(secret, grant id). */
export async function unlockCodeFor(secret: string, grantId: string): Promise<string> {
  const mac = await hmac(secret, 'unlock-code:' + grantId)
  let bits = 0n
  for (let i = 0; i < 8; i++) bits = (bits << 8n) | BigInt(mac[i]!)
  let out = ''
  for (let i = 0; i < 12; i++) out += CROCKFORD[Number((bits >> BigInt(59 - i * 5)) & 31n)]
  return out
}

/** CAG-7KQ2-M9XD-F3HT */
export const formatCode = (raw: string) => `CAG-${raw.slice(0, 4)}-${raw.slice(4, 8)}-${raw.slice(8, 12)}`
