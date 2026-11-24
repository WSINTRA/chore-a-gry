// The pass cookie: a signed JWT naming the grant and when it runs out.
import type { Context } from 'hono'
import { getCookie, setCookie, deleteCookie, getSignedCookie, setSignedCookie } from 'hono/cookie'
import { sign, verify } from 'hono/jwt'
import type { Grant } from './db/schema'

export const PASS_COOKIE = 'cag_pass'
export const VISITOR_COOKIE = 'cag_visitor'
const YEAR = 365 * 24 * 3600
/** Browsers cap cookies at 400 days. */
const MAX_COOKIE = 400 * 24 * 3600

export type Pass = { gid: string; kind: Grant['kind']; exp: number; forever: boolean }

const secure = (c: Context) => new URL(c.req.url).protocol === 'https:'

/** Sets the pass cookie. A forever pass gets a year, renewed whenever the gate sees it. */
export async function issuePass(c: Context, secret: string, grant: Grant, at = new Date()): Promise<void> {
  const now = Math.floor(at.getTime() / 1000)
  const forever = grant.expiresAt === null
  const exp = forever ? now + YEAR : Math.floor(grant.expiresAt!.getTime() / 1000)
  const token = await sign({ gid: grant.id, kind: grant.kind, exp, forever }, secret + ':pass', 'HS256')
  setCookie(c, PASS_COOKIE, token, {
    httpOnly: true,
    sameSite: 'Lax',
    secure: secure(c),
    path: '/',
    maxAge: Math.max(0, exp - now),
  })
}

export async function readPass(c: Context, secret: string): Promise<Pass | null> {
  const token = getCookie(c, PASS_COOKIE)
  if (!token) return null
  try {
    const p = await verify(token, secret + ':pass', 'HS256')
    return { gid: String(p.gid), kind: p.kind as Pass['kind'], exp: Number(p.exp), forever: Boolean(p.forever) }
  } catch {
    return null
  }
}

export const clearPass = (c: Context) => deleteCookie(c, PASS_COOKIE, { path: '/' })

/** The visitor id cookie, made on first sight. Clearing cookies makes a new visitor: that is allowed. */
const minted = new WeakMap<Request, string>()

export async function visitorId(c: Context, secret: string): Promise<string> {
  const have = (await getSignedCookie(c, secret + ':visitor', VISITOR_COOKIE)) || minted.get(c.req.raw)
  if (have) return have
  // one id per request, however many times it is asked for before the cookie comes back
  const id = crypto.randomUUID()
  minted.set(c.req.raw, id)
  await setSignedCookie(c, VISITOR_COOKIE, id, secret + ':visitor', {
    httpOnly: true,
    sameSite: 'Lax',
    secure: secure(c),
    path: '/',
    maxAge: MAX_COOKIE,
  })
  return id
}
