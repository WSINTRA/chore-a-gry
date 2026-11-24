// A pretend processor for local runs and tests: invoices live in memory and are "paid" from a
// page on the gate itself (/dev/pay/:id), which then posts a properly signed webhook.
// Refused in production by the config.
import { hmacHex, randomToken, safeEqual } from '../crypto'
import type { CreateInvoice, Invoice, PaymentProvider, WebhookEvent } from './provider'

export class FakeProvider implements PaymentProvider {
  readonly name = 'fake'
  readonly invoices = new Map<string, Invoice & { returnUrl: string }>()
  readonly webhookSecret = randomToken()
  constructor(private readonly publicUrl: string) {}

  async createInvoice(r: CreateInvoice): Promise<Invoice> {
    const id = 'fake_' + randomToken(9)
    const inv = {
      id,
      checkoutUrl: `${this.publicUrl.replace(/\/$/, '')}/dev/pay/${id}`,
      state: 'pending' as const,
      amount: r.amount,
      currency: r.currency,
      orderId: r.orderId,
      returnUrl: r.returnUrl,
    }
    this.invoices.set(id, inv)
    return inv
  }

  async getInvoice(id: string): Promise<Invoice> {
    const inv = this.invoices.get(id)
    if (!inv) throw new Error('no such fake invoice')
    return inv
  }

  /** Marks an invoice paid and returns the webhook request BTCPay would have sent. */
  async settle(id: string): Promise<{ body: string; headers: Record<string, string> }> {
    const inv = this.invoices.get(id)
    if (!inv) throw new Error('no such fake invoice')
    inv.state = 'paid'
    const body = JSON.stringify({ deliveryId: randomToken(9), type: 'InvoiceSettled', invoiceId: id })
    return { body, headers: { 'content-type': 'application/json', 'btcpay-sig': 'sha256=' + (await hmacHex(this.webhookSecret, body)) } }
  }

  async verifyWebhook(raw: string, headers: Headers): Promise<WebhookEvent | null> {
    const sig = headers.get('btcpay-sig') ?? ''
    if (!safeEqual(sig, 'sha256=' + (await hmacHex(this.webhookSecret, raw)))) return null
    const b = JSON.parse(raw) as { invoiceId: string; type: string; deliveryId: string }
    return { invoiceId: b.invoiceId, type: b.type, deliveryId: b.deliveryId }
  }
}
