// The rules of the turnstile: free first goes, orders, payment landing, unlock codes.
// No HTTP in here; app.ts turns these into routes.
import { and, eq, isNull } from 'drizzle-orm'
import type { Db } from './db/client'
import { grants, orders, visitors, type Grant, type Order } from './db/schema'
import { formatCode, randomToken, safeEqual, sha256, unlockCodeFor } from './crypto'
import type { Mailer } from './mail'
import type { PaymentProvider } from './payments/provider'
import { TIERS, penceToPounds, tierMinutes, type PaidTier } from './shared/tiers'

export type PassDeps = {
  db: Db
  provider: PaymentProvider
  mailer: Mailer
  secret: string
  publicUrl: string
  repoUrl: string
  now?: () => Date
}

export class GateError extends Error {
  constructor(readonly status: 400 | 403 | 404 | 409 | 410 | 502, message: string) {
    super(message)
  }
}

const addMinutes = (d: Date, m: number) => new Date(d.getTime() + m * 60_000)

export class Passes {
  private readonly now: () => Date
  constructor(private readonly d: PassDeps) {
    this.now = d.now ?? (() => new Date())
  }

  isLive(g: Grant): boolean {
    return g.expiresAt === null || g.expiresAt > this.now()
  }

  async grant(id: string): Promise<Grant | undefined> {
    return this.d.db.query.grants.findFirst({ where: eq(grants.id, id) })
  }

  async trialAvailable(visitorId: string): Promise<boolean> {
    const v = await this.d.db.query.visitors.findFirst({ where: eq(visitors.id, visitorId) })
    return !v?.trialClaimedAt
  }

  /** The free first go: three tokens, clock running now. Once per visitor cookie. */
  async claimTrial(visitorId: string): Promise<Grant> {
    const now = this.now()
    const minutes = tierMinutes('trial')!
    return this.d.db.transaction(async (tx) => {
      await tx.insert(visitors).values({ id: visitorId, createdAt: now }).onConflictDoNothing()
      const claimed = await tx
        .update(visitors)
        .set({ trialClaimedAt: now })
        .where(and(eq(visitors.id, visitorId), isNull(visitors.trialClaimedAt)))
      if (claimed.rowsAffected !== 1) throw new GateError(409, 'You have had your free go. Fair play though.')
      const [g] = await tx
        .insert(grants)
        .values({ id: crypto.randomUUID(), kind: 'trial', visitorId, minutes, activatedAt: now, expiresAt: addMinutes(now, minutes), createdAt: now })
        .returning()
      return g!
    })
  }

  /** Opens an order and an invoice for it. The secret lets the buyer's browser watch the order. */
  async checkout(tier: PaidTier, email: string): Promise<{ orderId: string; checkoutUrl: string; orderSecret: string }> {
    const id = crypto.randomUUID()
    const secret = randomToken()
    const pence = TIERS[tier].pence
    await this.d.db.insert(orders).values({
      id,
      tier,
      email,
      pence,
      currency: 'GBP',
      provider: this.d.provider.name,
      secretHash: await sha256(secret),
      status: 'pending',
      createdAt: this.now(),
    })
    let inv
    try {
      inv = await this.d.provider.createInvoice({
        orderId: id,
        amount: penceToPounds(pence),
        currency: 'GBP',
        email,
        description: `Chore-A-Gry: ${TIERS[tier].label}`,
        returnUrl: `${this.d.publicUrl.replace(/\/$/, '')}/?order=${id}`,
      })
    } catch (e) {
      console.error('[gate] invoice failed', e)
      await this.d.db.update(orders).set({ status: 'invalid' }).where(eq(orders.id, id))
      throw new GateError(502, 'The bitcoin till is not answering. Try again shortly.')
    }
    await this.d.db.update(orders).set({ invoiceId: inv.id, checkoutUrl: inv.checkoutUrl }).where(eq(orders.id, id))
    return { orderId: id, checkoutUrl: inv.checkoutUrl, orderSecret: secret }
  }

  /**
   * Brings an order up to date with what the processor says. Called by the webhook (which only
   * says "invoice X changed") and by the buyer's polling, so a lost webhook still lands.
   * Never trusts the webhook body for amounts: it asks the processor.
   */
  async reconcile(order: Order): Promise<Order> {
    if (order.status !== 'pending' || !order.invoiceId) return order
    const inv = await this.d.provider.getInvoice(order.invoiceId)
    if (inv.state === 'pending') return order
    if (inv.state === 'expired' || inv.state === 'invalid') {
      await this.d.db.update(orders).set({ status: inv.state }).where(and(eq(orders.id, order.id), eq(orders.status, 'pending')))
      return { ...order, status: inv.state }
    }
    const pence = Math.round(Number(inv.amount) * 100)
    if (inv.currency !== order.currency || pence !== order.pence || (inv.orderId !== null && inv.orderId !== order.id)) {
      console.error('[gate] invoice does not match its order; not unlocking', { order: order.id, inv })
      await this.d.db.update(orders).set({ status: 'invalid' }).where(and(eq(orders.id, order.id), eq(orders.status, 'pending')))
      return { ...order, status: 'invalid' }
    }
    return this.fulfil(order)
  }

  private async fulfil(order: Order): Promise<Order> {
    const now = this.now()
    const grantId = crypto.randomUUID()
    const code = await unlockCodeFor(this.d.secret, grantId)
    const won = await this.d.db.transaction(async (tx) => {
      // only the first of any racing webhook/poll gets to mark it paid
      const r = await tx
        .update(orders)
        .set({ status: 'paid', paidAt: now, grantId })
        .where(and(eq(orders.id, order.id), eq(orders.status, 'pending')))
      if (r.rowsAffected !== 1) return false
      await tx.insert(grants).values({
        id: grantId,
        kind: order.tier,
        email: order.email,
        codeHash: await sha256(code),
        minutes: tierMinutes(order.tier),
        createdAt: now,
      })
      return true
    })
    const fresh = (await this.d.db.query.orders.findFirst({ where: eq(orders.id, order.id) }))!
    if (won) {
      this.d.mailer
        .sendUnlock({ to: order.email, code: formatCode(code), tier: order.tier, gateUrl: this.d.publicUrl, repoUrl: this.d.repoUrl })
        .catch((e) => console.error('[gate] could not mail the unlock code', order.id, e))
    }
    return fresh
  }

  async onWebhook(invoiceId: string): Promise<void> {
    const order = await this.d.db.query.orders.findFirst({ where: eq(orders.invoiceId, invoiceId) })
    if (order) await this.reconcile(order)
  }

  /** What the buyer's browser sees while it waits; once paid, the code and the grant to play on. */
  async orderStatus(orderId: string, secret: string): Promise<{ order: Order; code: string | null; grant: Grant | null }> {
    let order = await this.d.db.query.orders.findFirst({ where: eq(orders.id, orderId) })
    if (!order || !safeEqual(order.secretHash, await sha256(secret))) throw new GateError(404, 'No such order.')
    order = await this.reconcile(order)
    if (order.status !== 'paid' || !order.grantId) return { order, code: null, grant: null }
    const grant = await this.activate(order.grantId)
    return { order, code: formatCode(await unlockCodeFor(this.d.secret, order.grantId)), grant }
  }

  /** Email + unlock code, from any browser. */
  async redeem(email: string, code: string): Promise<Grant> {
    const g = await this.d.db.query.grants.findFirst({ where: eq(grants.codeHash, await sha256(code)) })
    if (!g || !g.email || !safeEqual(g.email, email)) throw new GateError(404, 'No pass with that email and code.')
    const live = await this.activate(g.id)
    if (!this.isLive(live)) throw new GateError(410, "That hour's been spent. Another 20p and you're back on.")
    return live
  }

  /** Starts an hour pass's clock the first time it is used. */
  private async activate(grantId: string): Promise<Grant> {
    const g = (await this.grant(grantId))!
    if (g.activatedAt || g.minutes === null) return g
    const now = this.now()
    await this.d.db
      .update(grants)
      .set({ activatedAt: now, expiresAt: addMinutes(now, g.minutes) })
      .where(and(eq(grants.id, grantId), isNull(grants.activatedAt)))
    return (await this.grant(grantId))!
  }
}
