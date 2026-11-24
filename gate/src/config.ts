import { z } from 'zod'

const bool = z
  .enum(['true', 'false', '1', '0', ''])
  .optional()
  .transform((v) => v === 'true' || v === '1')

const env = z
  .object({
    NODE_ENV: z.enum(['development', 'production', 'test']).default('development'),
    PORT: z.coerce.number().int().positive().default(8787),
    /** Where visitors reach the gate; used for payment redirects and CSRF origin checks. */
    PUBLIC_URL: z.url().default('http://localhost:8787'),
    DATABASE_URL: z.string().default('file:./data/gate.db'),
    /** Signs pass cookies and derives unlock codes. At least 32 characters in production. */
    GATE_SECRET: z.string().optional(),
    /** The built game: the folder holding index.html, main.js, pkg/ and the asset links. */
    GAME_DIR: z.string().default('../executor-wasm'),
    WEB_DIR: z.string().default('./dist/web'),
    REPO_URL: z.url().default('https://github.com/WSINTRA/chore-a-gry'),
    /** Behind a reverse proxy, take the client address from X-Forwarded-For. */
    TRUST_PROXY: bool,

    PAYMENT_PROVIDER: z.enum(['fake', 'btcpay']).default('fake'),
    BTCPAY_URL: z.url().optional(),
    BTCPAY_STORE_ID: z.string().optional(),
    BTCPAY_API_KEY: z.string().optional(),
    BTCPAY_WEBHOOK_SECRET: z.string().optional(),

    MAILER: z.enum(['log', 'resend']).default('log'),
    RESEND_API_KEY: z.string().optional(),
    MAIL_FROM: z.string().optional(),
  })
  .superRefine((e, ctx) => {
    const need = (keys: (keyof typeof e)[], why: string) => {
      for (const k of keys) if (!e[k]) ctx.addIssue({ code: 'custom', path: [k], message: `required ${why}` })
    }
    if (e.PAYMENT_PROVIDER === 'btcpay')
      need(['BTCPAY_URL', 'BTCPAY_STORE_ID', 'BTCPAY_API_KEY', 'BTCPAY_WEBHOOK_SECRET'], 'when PAYMENT_PROVIDER=btcpay')
    if (e.MAILER === 'resend') need(['RESEND_API_KEY', 'MAIL_FROM'], 'when MAILER=resend')
    if (e.NODE_ENV === 'production') {
      if (!e.GATE_SECRET || e.GATE_SECRET.length < 32)
        ctx.addIssue({ code: 'custom', path: ['GATE_SECRET'], message: 'at least 32 characters in production' })
      if (e.PAYMENT_PROVIDER === 'fake')
        ctx.addIssue({ code: 'custom', path: ['PAYMENT_PROVIDER'], message: 'the fake provider gives passes away; not in production' })
    }
  })

export type Config = z.infer<typeof env> & { GATE_SECRET: string }

export function loadConfig(source: Record<string, string | undefined> = process.env): Config {
  const parsed = env.safeParse(source)
  if (!parsed.success) {
    throw new Error('Bad gate configuration:\n' + z.prettifyError(parsed.error))
  }
  const c = parsed.data
  let secret = c.GATE_SECRET
  if (!secret) {
    secret = crypto.randomUUID() + crypto.randomUUID()
    console.warn('[gate] GATE_SECRET not set: using a random one, so passes and codes die on restart')
  }
  return { ...c, GATE_SECRET: secret }
}
