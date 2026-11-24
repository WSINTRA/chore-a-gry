// BTCPay Server (https://btcpayserver.org): self-hosted, open source, no middleman.
// Use it with Lightning: 20p is far below what an on-chain payment costs to send.
//
// Greenfield API:  POST /api/v1/stores/{store}/invoices,  GET /api/v1/stores/{store}/invoices/{id}
// Webhooks carry   BTCPay-Sig: sha256=<hex HMAC-SHA256 of the raw body with the webhook secret>
import { z } from 'zod'
import { hmacHex, safeEqual } from '../crypto'
import type { CreateInvoice, Invoice, InvoiceState, PaymentProvider, WebhookEvent } from './provider'

const invoiceBody = z.object({
  id: z.string(),
  checkoutLink: z.string(),
  status: z.string(),
  amount: z.string(),
  currency: z.string(),
  metadata: z.object({ orderId: z.string().optional() }).loose().nullish(),
})

const webhookBody = z.object({
  deliveryId: z.string(),
  type: z.string(),
  invoiceId: z.string().optional(),
  storeId: z.string().optional(),
})

const STATES: Record<string, InvoiceState> = {
  New: 'pending',
  Processing: 'pending',
  Settled: 'paid',
  Expired: 'expired',
  Invalid: 'invalid',
}

export type BtcPayOptions = { url: string; storeId: string; apiKey: string; webhookSecret: string; fetch?: typeof fetch }

export class BtcPayProvider implements PaymentProvider {
  readonly name = 'btcpay'
  private readonly f: typeof fetch
  constructor(private readonly o: BtcPayOptions) {
    this.f = o.fetch ?? fetch
  }

  private async call(path: string, init?: RequestInit): Promise<Invoice> {
    const base = this.o.url.replace(/\/$/, '')
    const res = await this.f(`${base}/api/v1/stores/${encodeURIComponent(this.o.storeId)}${path}`, {
      ...init,
      headers: { Authorization: `token ${this.o.apiKey}`, 'Content-Type': 'application/json' },
      signal: AbortSignal.timeout(15_000),
    })
    if (!res.ok) throw new Error(`BTCPay ${init?.method ?? 'GET'} ${path}: HTTP ${res.status}`)
    const inv = invoiceBody.parse(await res.json())
    return {
      id: inv.id,
      checkoutUrl: inv.checkoutLink,
      state: STATES[inv.status] ?? 'pending',
      amount: inv.amount,
      currency: inv.currency,
      orderId: inv.metadata?.orderId ?? null,
    }
  }

  createInvoice(r: CreateInvoice): Promise<Invoice> {
    return this.call('/invoices', {
      method: 'POST',
      body: JSON.stringify({
        amount: r.amount,
        currency: r.currency,
        metadata: { orderId: r.orderId, buyerEmail: r.email, itemDesc: r.description },
        checkout: { redirectURL: r.returnUrl, redirectAutomatically: true, expirationMinutes: 30 },
      }),
    })
  }

  getInvoice(id: string): Promise<Invoice> {
    return this.call(`/invoices/${encodeURIComponent(id)}`)
  }

  async verifyWebhook(raw: string, headers: Headers): Promise<WebhookEvent | null> {
    const sig = headers.get('btcpay-sig') ?? ''
    if (!sig.startsWith('sha256=')) return null
    const want = await hmacHex(this.o.webhookSecret, raw)
    if (!safeEqual(sig.slice(7).toLowerCase(), want)) return null
    let body: unknown
    try {
      body = JSON.parse(raw)
    } catch {
      return null
    }
    const p = webhookBody.safeParse(body)
    if (!p.success || !p.data.invoiceId) return null
    if (p.data.storeId && p.data.storeId !== this.o.storeId) return null
    return { invoiceId: p.data.invoiceId, type: p.data.type, deliveryId: p.data.deliveryId }
  }
}
