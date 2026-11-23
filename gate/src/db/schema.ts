import { sqliteTable, text, integer, index } from 'drizzle-orm/sqlite-core'

const time = (name: string) => integer(name, { mode: 'timestamp_ms' })

/** A browser, known by its cookie. Only used to hand out the free first go once (per cookie). */
export const visitors = sqliteTable('visitors', {
  id: text('id').primaryKey(),
  createdAt: time('created_at').notNull(),
  trialClaimedAt: time('trial_claimed_at'),
})

/** One attempt to pay. The browser that started it holds a secret to watch it. */
export const orders = sqliteTable(
  'orders',
  {
    id: text('id').primaryKey(),
    tier: text('tier', { enum: ['hour', 'forever'] }).notNull(),
    email: text('email').notNull(),
    pence: integer('pence').notNull(),
    currency: text('currency').notNull(),
    provider: text('provider').notNull(),
    invoiceId: text('invoice_id').unique(),
    checkoutUrl: text('checkout_url'),
    secretHash: text('secret_hash').notNull(),
    status: text('status', { enum: ['pending', 'paid', 'expired', 'invalid'] }).notNull(),
    grantId: text('grant_id'),
    createdAt: time('created_at').notNull(),
    paidAt: time('paid_at'),
  },
  (t) => [index('orders_email').on(t.email)],
)

/**
 * The right to play. Trials belong to a visitor; paid passes to an email and an unlock code.
 * An hour pass starts its clock the first time it is used, not when it is bought.
 */
export const grants = sqliteTable('grants', {
  id: text('id').primaryKey(),
  kind: text('kind', { enum: ['trial', 'hour', 'forever'] }).notNull(),
  email: text('email'),
  /** sha256 of the unlock code; the code itself is derived from the id and the gate secret. */
  codeHash: text('code_hash').unique(),
  visitorId: text('visitor_id'),
  /** Length of play; null is forever. */
  minutes: integer('minutes'),
  activatedAt: time('activated_at'),
  expiresAt: time('expires_at'),
  createdAt: time('created_at').notNull(),
})

export type Grant = typeof grants.$inferSelect
export type Order = typeof orders.$inferSelect
