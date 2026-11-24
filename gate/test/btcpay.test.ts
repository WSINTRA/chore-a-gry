import { describe, expect, it } from 'vitest'
import { hmacHex, unlockCodeFor, formatCode } from '../src/crypto'
import { BtcPayProvider } from '../src/payments/btcpay'
import { unlockCode } from '../src/shared/schemas'
import { type J, harness } from './helpers'

function fakeBtcPay(amount = '0.20') {
  const calls: { url: string; body: unknown }[] = []
  const invoices = new Map<string, Record<string, unknown>>()
  const f = (async (url: string | URL, init?: RequestInit) => {
    const u = String(url)
    const body = init?.body ? JSON.parse(String(init.body)) : undefined
    calls.push({ url: u, body })
    if (init?.method === 'POST') {
      const inv = { id: 'inv1', checkoutLink: 'https://pay.example/i/inv1', status: 'New', amount, currency: 'GBP', metadata: body.metadata }
      invoices.set('inv1', inv)
      return Response.json(inv)
    }
    return Response.json(invoices.get(u.split('/').pop()!))
  }) as typeof fetch
  const p = new BtcPayProvider({ url: 'https://pay.example', storeId: 'store1', apiKey: 'k', webhookSecret: 'whsec', fetch: f })
  return { p, calls, invoices }
}

const hook = async (body: object, secret = 'whsec') => {
  const raw = JSON.stringify(body)
  return { raw, headers: new Headers({ 'btcpay-sig': 'sha256=' + (await hmacHex(secret, raw)) }) }
}

describe('BTCPay', () => {
  it('prices invoices in pounds and checks webhook signatures', async () => {
    const { p, calls } = fakeBtcPay()
    await p.createInvoice({ orderId: 'o1', amount: '0.20', currency: 'GBP', email: 'a@b.co', description: 'x', returnUrl: 'https://g/?order=o1' })
    expect(calls[0]!.url).toBe('https://pay.example/api/v1/stores/store1/invoices')
    expect(calls[0]!.body).toMatchObject({ amount: '0.20', currency: 'GBP', metadata: { orderId: 'o1' } })

    const good = await hook({ deliveryId: 'd', type: 'InvoiceSettled', invoiceId: 'inv1', storeId: 'store1' })
    expect(await p.verifyWebhook(good.raw, good.headers)).toMatchObject({ invoiceId: 'inv1' })
    const bad = await hook({ deliveryId: 'd', type: 'InvoiceSettled', invoiceId: 'inv1' }, 'wrong')
    expect(await p.verifyWebhook(bad.raw, bad.headers)).toBeNull()
    const otherStore = await hook({ deliveryId: 'd', type: 'InvoiceSettled', invoiceId: 'inv1', storeId: 'store2' })
    expect(await p.verifyWebhook(otherStore.raw, otherStore.headers)).toBeNull()
  })

  it('unlocks on a settled webhook, after asking BTCPay itself', async () => {
    const { p, invoices } = fakeBtcPay()
    const h = await harness({ provider: p })
    const b = h.browser()
    const { orderId, orderSecret } = await (await b.post('/api/checkout', { tier: 'hour', email: 'a@b.co' })).json() as J

    // a genuine webhook arrives before the invoice settles: nothing happens
    const early = await hook({ deliveryId: 'd1', type: 'InvoiceReceivedPayment', invoiceId: 'inv1', storeId: 'store1' })
    await h.app.request('/api/webhooks/btcpay', { method: 'POST', body: early.raw, headers: early.headers })
    expect(h.mail).toHaveLength(0)

    invoices.get('inv1')!.status = 'Settled'
    const settled = await hook({ deliveryId: 'd2', type: 'InvoiceSettled', invoiceId: 'inv1', storeId: 'store1' })
    const r = await h.app.request('/api/webhooks/btcpay', { method: 'POST', body: settled.raw, headers: settled.headers })
    expect(r.status).toBe(200)
    // redelivered: still one grant
    await h.app.request('/api/webhooks/btcpay', { method: 'POST', body: settled.raw, headers: settled.headers })
    expect(h.mail).toHaveLength(1)
    const o = await (await b.req(`/api/orders/${orderId}`, { headers: { 'x-order-secret': orderSecret } })).json() as J
    expect(o.status).toBe('paid')
  })

  it('refuses to unlock when the invoice amount is not what the order asked', async () => {
    const { p, invoices } = fakeBtcPay('0.01')
    const h = await harness({ provider: p })
    const b = h.browser()
    const { orderId, orderSecret } = await (await b.post('/api/checkout', { tier: 'hour', email: 'a@b.co' })).json() as J
    invoices.get('inv1')!.status = 'Settled'
    const o = await (await b.req(`/api/orders/${orderId}`, { headers: { 'x-order-secret': orderSecret } })).json() as J
    expect(o.status).toBe('invalid')
    expect(h.mail).toHaveLength(0)
  })
})

describe('unlock codes', () => {
  it('are stable per grant and forgiving to type', async () => {
    const raw = await unlockCodeFor('secret', 'grant-1')
    expect(raw).toBe(await unlockCodeFor('secret', 'grant-1'))
    expect(raw).not.toBe(await unlockCodeFor('other', 'grant-1'))
    expect(raw).toMatch(/^[0-9A-HJKMNP-TV-Z]{12}$/)
    const pretty = formatCode(raw)
    expect(unlockCode.parse(pretty.toLowerCase())).toBe(raw)
    expect(unlockCode.parse(' cag ' + raw.slice(0, 6) + ' ' + raw.slice(6))).toBe(raw)
    expect(unlockCode.parse('CAG-O0IL-0000-0000')).toBe('001100000000')
  })
})
