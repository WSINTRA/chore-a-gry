// The API's shapes, validated on the server and trusted by the gate page.
import { z } from 'zod'

export const paidTier = z.enum(['hour', 'forever'])

export const email = z.string().trim().toLowerCase().pipe(z.email().max(254))

/** Unlock codes look like CAG-7KQ2-M9XD-F3HT; accept them in any case, with or without dashes. */
export const unlockCode = z
  .string()
  .trim()
  .toUpperCase()
  .transform((s) => s.replace(/[^0-9A-Z]/g, ''))
  .transform((s) => (s.startsWith('CAG') ? s.slice(3) : s))
  // read-aloud slips: O for 0, I or L for 1
  .transform((s) => s.replace(/O/g, '0').replace(/[IL]/g, '1'))
  .pipe(z.string().regex(/^[0-9A-HJKMNP-TV-Z]{12}$/, 'That does not look like an unlock code'))

export const checkoutRequest = z.object({ tier: paidTier, email })
export const checkoutResponse = z.object({
  orderId: z.string(),
  checkoutUrl: z.url(),
  orderSecret: z.string(),
})

export const redeemRequest = z.object({ email, code: unlockCode })

export const passKind = z.enum(['trial', 'hour', 'forever'])

export const status = z.object({
  active: z.boolean(),
  kind: passKind.nullable(),
  /** ISO time the pass runs out; null while active means forever. */
  expiresAt: z.iso.datetime().nullable(),
  trialAvailable: z.boolean(),
  repoUrl: z.url(),
})
export type Status = z.infer<typeof status>

export const orderStatus = z.object({
  status: z.enum(['pending', 'paid', 'expired', 'invalid']),
  tier: paidTier,
  /** Shown once payment lands (and emailed); keep it to unlock other browsers. */
  code: z.string().nullable(),
})
export type OrderStatus = z.infer<typeof orderStatus>

export const apiError = z.object({ error: z.string() })
