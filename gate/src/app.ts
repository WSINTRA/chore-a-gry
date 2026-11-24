// The gate's HTTP surface.
//
//   /                  the turnstile page (built by Vite into WEB_DIR)
//   /api/status        is there a pass on this browser, and is the free go still available
//   /api/trial         take the free first go
//   /api/checkout      start paying for an hour or for good
//   /api/orders/:id    watch an order (needs the X-Order-Secret it was started with)
//   /api/redeem        email + unlock code -> pass on this browser
//   /api/webhooks/btcpay   the processor saying an invoice changed
//   /play/*            the game itself, only with a live pass
//   /dev/pay/:id       the pretend till (fake provider only)
import { Hono, type Context } from 'hono'
import { csrf } from 'hono/csrf'
import { secureHeaders } from 'hono/secure-headers'
import type { z } from 'zod'
import type { Config } from './config'
import type { Db } from './db/client'
import type { Grant } from './db/schema'
import type { Mailer } from './mail'
import { FakeProvider } from './payments/fake'
import type { PaymentProvider } from './payments/provider'
import { GateError, Passes } from './passes'
import { rateLimit } from './ratelimit'
import { clearPass, issuePass, readPass, visitorId } from './session'
import { checkoutRequest, redeemRequest, type OrderStatus, type Status } from './shared/schemas'
import { fileResponse, findFile, readText } from './static'

export type AppDeps = {
  config: Pick<Config, 'GATE_SECRET' | 'PUBLIC_URL' | 'REPO_URL' | 'GAME_DIR' | 'WEB_DIR' | 'TRUST_PROXY' | 'NODE_ENV'>
  db: Db
  provider: PaymentProvider
  mailer: Mailer
  now?: () => Date
}

/** Bun.serve passes the socket address in as env.ip. */
type Env = { Bindings: { ip?: string } }

const GUARD_TAG = '<script src="/gate/guard.js" defer></script>'

export function createApp(deps: AppDeps) {
  const { config, provider } = deps
  const secret = config.GATE_SECRET
  const passes = new Passes({
    db: deps.db,
    provider,
    mailer: deps.mailer,
    secret,
    publicUrl: config.PUBLIC_URL,
    repoUrl: config.REPO_URL,
    now: deps.now,
  })
  const now = deps.now ?? (() => new Date())
  const app = new Hono<Env>()

  const ip = (c: Context<Env>) =>
    (config.TRUST_PROXY && c.req.header('x-forwarded-for')?.split(',')[0]?.trim()) || c.env?.ip || 'local'

  async function body<T extends z.ZodType>(c: Context, schema: T): Promise<z.infer<T>> {
    let raw: unknown
    try {
      raw = await c.req.json()
    } catch {
      throw new GateError(400, 'Expected JSON.')
    }
    const p = schema.safeParse(raw)
    if (!p.success) throw new GateError(400, p.error.issues[0]?.message ?? 'Bad request.')
    return p.data
  }

  /** The pass on this browser. `fresh` is a grant whose cookie this response is setting. */
  async function currentStatus(c: Context<Env>, fresh?: Grant): Promise<Status> {
    const vid = await visitorId(c, secret)
    const trialAvailable = await passes.trialAvailable(vid)
    let g = fresh
    if (!g) {
      const pass = await readPass(c, secret)
      g = pass ? await passes.grant(pass.gid) : undefined
      if (pass && !(g && passes.isLive(g))) clearPass(c)
      // keep a forever pass from ever reaching its cookie's end
      else if (pass && g && g.expiresAt === null && pass.exp - now().getTime() / 1000 < 300 * 24 * 3600) await issuePass(c, secret, g, now())
    }
    const live = g && passes.isLive(g) ? g : null
    return {
      active: live !== null,
      kind: live?.kind ?? null,
      expiresAt: live?.expiresAt?.toISOString() ?? null,
      trialAvailable,
      repoUrl: config.REPO_URL,
    }
  }

  app.onError((err, c) => {
    if (err instanceof GateError) return c.json({ error: err.message }, err.status)
    console.error('[gate]', err)
    return c.json({ error: 'Something went wrong at our end.' }, 500)
  })

  app.use('*', secureHeaders({ crossOriginEmbedderPolicy: false, crossOriginResourcePolicy: false }))
  app.use('/api/*', async (c, next) => {
    c.header('Cache-Control', 'no-store')
    await next()
  })
  const origins = [new URL(config.PUBLIC_URL).origin]
  if (config.NODE_ENV !== 'production') origins.push('http://localhost:5173', 'http://127.0.0.1:5173')
  const sameSite = csrf({ origin: origins })
  app.use('/api/*', (c, next) => (c.req.path.startsWith('/api/webhooks/') ? next() : sameSite(c, next)))

  const limited = (limit: number, minutes: number) => rateLimit({ limit, windowMs: minutes * 60_000, key: (c) => c.req.path.split('/')[2] + '|' + ip(c as Context<Env>) })

  app.get('/api/status', async (c) => c.json(await currentStatus(c)))

  app.post('/api/trial', limited(10, 60), async (c) => {
    const g = await passes.claimTrial(await visitorId(c, secret))
    await issuePass(c, secret, g, now())
    return c.json(await currentStatus(c, g))
  })

  app.post('/api/checkout', limited(10, 10), async (c) => {
    const { tier, email } = await body(c, checkoutRequest)
    return c.json(await passes.checkout(tier, email))
  })

  app.get('/api/orders/:id', limited(120, 10), async (c) => {
    const { order, code, grant } = await passes.orderStatus(c.req.param('id'), c.req.header('x-order-secret') ?? '')
    if (grant && passes.isLive(grant)) await issuePass(c, secret, grant, now())
    return c.json({ status: order.status, tier: order.tier, code } satisfies OrderStatus)
  })

  app.post('/api/redeem', limited(20, 10), async (c) => {
    const { email, code } = await body(c, redeemRequest)
    const g = await passes.redeem(email, code)
    await issuePass(c, secret, g, now())
    return c.json(await currentStatus(c, g))
  })

  app.post('/api/leave', async (c) => {
    clearPass(c)
    return c.json({ ok: true })
  })

  app.post('/api/webhooks/btcpay', async (c) => {
    const raw = await c.req.text()
    const ev = await provider.verifyWebhook(raw, c.req.raw.headers)
    if (!ev) return c.json({ error: 'bad signature' }, 401)
    await passes.onWebhook(ev.invoiceId)
    return c.json({ ok: true })
  })

  // ---- the game, behind the pass ----

  app.get('/play', (c) => c.redirect('/play/' + (new URL(c.req.url).search || ''), 301))
  app.on(['GET', 'HEAD'], '/play/*', async (c) => {
    const rel = c.req.path.slice('/play'.length)
    const isPage = rel === '/' || rel === '/index.html'
    const pass = await readPass(c, secret)
    const live = pass && (pass.forever || pass.exp * 1000 > now().getTime())
    if (!live) {
      if (isPage) return c.redirect('/?expired=1')
      return c.text('No pass. See ' + config.PUBLIC_URL, 401)
    }
    const f = await findFile(config.GAME_DIR, rel)
    if (!f) return c.notFound()
    if (f.path.endsWith('.html')) {
      // the game page gets the little watcher that ends the session when the pass runs out
      const html = (await readText(f)).replace('</head>', `  ${GUARD_TAG}\n  </head>`)
      return c.html(html, 200, { 'Cache-Control': 'no-store' })
    }
    return fileResponse(f, c.req.raw, { 'Cache-Control': 'private, max-age=3600' })
  })

  // ---- the pretend till ----

  if (provider instanceof FakeProvider) {
    app.get('/dev/pay/:id', async (c) => {
      const inv = provider.invoices.get(c.req.param('id'))
      if (!inv) return c.notFound()
      return c.html(`<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width">
<title>Pretend till</title>
<body style="font:16px system-ui;max-width:28rem;margin:3rem auto;padding:0 1rem">
<h1>Pretend bitcoin till</h1>
<p>This is the development stand-in for BTCPay. Nothing real happens.</p>
<p>Invoice <code>${inv.id}</code>: <b>£${inv.amount}</b> (${inv.state})</p>
<form method="post"><button style="font-size:1.1rem;padding:.6rem 1.2rem">Pay it (pretend)</button></form>
</body>`)
    })
    app.post('/dev/pay/:id', async (c) => {
      const id = c.req.param('id')
      const inv = provider.invoices.get(id)
      if (!inv) return c.notFound()
      const hook = await provider.settle(id)
      await app.request('/api/webhooks/btcpay', { method: 'POST', body: hook.body, headers: hook.headers })
      return c.redirect(inv.returnUrl)
    })
  }

  // ---- the turnstile page ----

  app.on(['GET', 'HEAD'], '*', async (c) => {
    const f = (await findFile(config.WEB_DIR, c.req.path)) ?? (await findFile(config.WEB_DIR, '/index.html'))
    if (!f) return c.text('The gate page is not built: run `bun run build` in gate/.', 503)
    const cache = c.req.path.startsWith('/assets/') ? 'public, max-age=31536000, immutable' : 'no-cache'
    return fileResponse(f, c.req.raw, { 'Cache-Control': cache })
  })

  return app
}
