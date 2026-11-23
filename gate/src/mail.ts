// Sends the unlock code. "log" prints it (development); "resend" uses resend.com's HTTP API.
import type { PaidTier } from './shared/tiers'

export type UnlockMail = { to: string; code: string; tier: PaidTier; gateUrl: string; repoUrl: string }

export interface Mailer {
  sendUnlock(m: UnlockMail): Promise<void>
}

export function unlockText(m: UnlockMail): { subject: string; text: string } {
  const what = m.tier === 'forever' ? 'Skelby is yours for good. Ta for the pint.' : 'An hour on the machines, starting when you first use it.'
  return {
    subject: 'Your Chore-A-Gry unlock code',
    text: [
      `Your unlock code: ${m.code}`,
      '',
      what,
      `Use it with this email address at ${m.gateUrl} on any browser.`,
      '',
      `The whole game is open source and free to run at home, no paywall: ${m.repoUrl}`,
    ].join('\n'),
  }
}

export const logMailer: Mailer = {
  async sendUnlock(m) {
    const { subject, text } = unlockText(m)
    console.log(`[gate] mail to ${m.to}: ${subject}\n${text}`)
  },
}

export function resendMailer(apiKey: string, from: string, f: typeof fetch = fetch): Mailer {
  return {
    async sendUnlock(m) {
      const { subject, text } = unlockText(m)
      const res = await f('https://api.resend.com/emails', {
        method: 'POST',
        headers: { Authorization: `Bearer ${apiKey}`, 'Content-Type': 'application/json' },
        body: JSON.stringify({ from, to: [m.to], subject, text }),
        signal: AbortSignal.timeout(15_000),
      })
      if (!res.ok) throw new Error(`Resend: HTTP ${res.status}`)
    },
  }
}
