// How the gate talks to whoever takes the bitcoin.

export type InvoiceState = 'pending' | 'paid' | 'expired' | 'invalid'

export type Invoice = {
  id: string
  checkoutUrl: string
  state: InvoiceState
  /** As the processor priced it, e.g. "0.20" and "GBP". */
  amount: string
  currency: string
  orderId: string | null
}

export type CreateInvoice = {
  orderId: string
  amount: string
  currency: 'GBP'
  email: string
  description: string
  /** Where the processor sends the buyer once they have paid. */
  returnUrl: string
}

/** A webhook that has passed its signature check: which invoice changed. */
export type WebhookEvent = { invoiceId: string; type: string; deliveryId: string }

export interface PaymentProvider {
  readonly name: string
  createInvoice(req: CreateInvoice): Promise<Invoice>
  /** Asks the processor directly; webhooks only say "go and look". */
  getInvoice(id: string): Promise<Invoice>
  /** Checks the signature on the raw body; null when it is not genuine. */
  verifyWebhook(rawBody: string, headers: Headers): Promise<WebhookEvent | null>
}
