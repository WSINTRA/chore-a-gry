// What the turnstile sells. Shared by the server and the gate page.
// A token is twenty minutes on the machines; three of them make an hour.

export const TOKEN_MINUTES = 20

export const TIERS = {
  trial: { label: 'First go on the house', tokens: 3, pence: 0 },
  hour: { label: 'An hour on the machines', tokens: 3, pence: 20 },
  forever: { label: 'Buy the lad a pint', tokens: null, pence: 100 },
} as const satisfies Record<string, { label: string; tokens: number | null; pence: number }>

export type TierId = keyof typeof TIERS
export type PaidTier = Exclude<TierId, 'trial'>

/** Minutes of play a tier gives, or null for no limit. */
export function tierMinutes(tier: TierId): number | null {
  const t = TIERS[tier].tokens
  return t === null ? null : t * TOKEN_MINUTES
}

/** "0.20" for 20p: the amount string payment processors expect. */
export function penceToPounds(pence: number): string {
  return (pence / 100).toFixed(2)
}
