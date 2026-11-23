import { describe, expect, it } from 'vitest'
import { FakeProvider } from '../src/payments/fake'
import { type J, harness, PUBLIC } from './helpers'

describe('free first go', () => {
  it('gives one hour once per visitor, and opens the game', async () => {
    const h = await harness()
    const b = h.browser()
    expect((await b.req('/play/')).status).toBe(302)

    let s = await (await b.req('/api/status')).json() as J
    expect(s).toMatchObject({ active: false, trialAvailable: true })

    const r = await b.post('/api/trial')
    expect(r.status).toBe(200)
    s = await r.json() as J
    expect(s).toMatchObject({ active: true, kind: 'trial', trialAvailable: false })
    expect(Date.parse(s.expiresAt) - h.start.getTime()).toBe(60 * 60_000)

    const page = await b.req('/play/')
    expect(page.status).toBe(200)
    expect(await page.text()).toContain('/gate/guard.js')
    expect((await b.req('/play/main.js')).status).toBe(200)

    expect((await b.post('/api/trial')).status).toBe(409)
  })

  it('a brand-new browser cannot take two free goes', async () => {
    const h = await harness()
    const b = h.browser()
    const s = (await (await b.post('/api/trial')).json()) as J
    expect(s.trialAvailable).toBe(false)
    expect((await b.post('/api/trial')).status).toBe(409)
  })

  it('runs out after an hour', async () => {
    const h = await harness()
    const b = h.browser()
    await b.post('/api/trial')
    h.advance(59)
    expect((await (await b.req('/api/status')).json() as J).active).toBe(true)
    h.advance(2)
    expect((await (await b.req('/api/status')).json() as J).active).toBe(false)
    expect((await b.req('/play/')).headers.get('location')).toBe('/?expired=1')
  })

  it('a cleared browser is a new visitor (allowed loophole)', async () => {
    const h = await harness()
    await h.browser().post('/api/trial')
    expect((await h.browser().post('/api/trial')).status).toBe(200)
  })
})

async function buy(h: Awaited<ReturnType<typeof harness>>, tier: 'hour' | 'forever', email = 'Ladjo@Example.com') {
  const b = h.browser()
  const r = await b.post('/api/checkout', { tier, email })
  expect(r.status).toBe(200)
  const { orderId, checkoutUrl, orderSecret } = await r.json() as J
  expect(checkoutUrl).toMatch(`${PUBLIC}/dev/pay/`)
  const watch = () => b.req(`/api/orders/${orderId}`, { headers: { 'x-order-secret': orderSecret } })
  expect(await (await watch()).json() as J).toMatchObject({ status: 'pending', code: null })
  return { b, orderId, orderSecret, checkoutUrl: checkoutUrl as string, watch }
}

describe('paying', () => {
  it('20p: webhook marks it paid, code shown and mailed, hour starts on first use', async () => {
    const h = await harness()
    const { b, checkoutUrl, watch } = await buy(h, 'hour')
    const pay = await b.req(new URL(checkoutUrl).pathname, { method: 'POST' })
    expect(pay.status).toBe(302)

    expect(h.mail).toHaveLength(1)
    expect(h.mail[0]).toMatchObject({ to: 'ladjo@example.com', tier: 'hour' })
    const o = await (await watch()).json() as J
    expect(o.status).toBe('paid')
    expect(o.code).toBe(h.mail[0]!.code)
    expect(o.code).toMatch(/^CAG-[0-9A-Z]{4}-[0-9A-Z]{4}-[0-9A-Z]{4}$/)

    const s = await (await b.req('/api/status')).json() as J
    expect(s).toMatchObject({ active: true, kind: 'hour' })
    expect((await b.req('/play/')).status).toBe(200)

    // another browser, same code: same hour, not a fresh one
    h.advance(30)
    const other = h.browser()
    const r = await other.post('/api/redeem', { email: 'LADJO@example.com ', code: o.code.toLowerCase() })
    expect(r.status).toBe(200)
    const s2 = await r.json() as J
    expect(s2.expiresAt).toBe(s.expiresAt)

    h.advance(31)
    expect((await other.post('/api/redeem', { email: 'ladjo@example.com', code: o.code })).status).toBe(410)
  })

  it('£1: unlocked for good', async () => {
    const h = await harness()
    const { b, checkoutUrl, watch } = await buy(h, 'forever')
    await b.req(new URL(checkoutUrl).pathname, { method: 'POST' })
    const { code } = await (await watch()).json() as J
    h.advance(60 * 24 * 400)
    const other = h.browser()
    const s = await (await other.post('/api/redeem', { email: 'ladjo@example.com', code })).json() as J
    expect(s).toMatchObject({ active: true, kind: 'forever', expiresAt: null })
    expect((await other.req('/play/')).status).toBe(200)
  })

  it('polling settles a paid order even if the webhook never came', async () => {
    const provider = new FakeProvider(PUBLIC)
    const h = await harness({ provider })
    const { checkoutUrl, watch } = await buy(h, 'hour')
    await provider.settle(checkoutUrl.split('/').pop()!) // paid, but no webhook sent
    expect((await (await watch()).json() as J).status).toBe('paid')
    await watch()
    expect(h.mail).toHaveLength(1) // still only one grant and one mail
  })

  it('rejects wrong order secrets, wrong emails and bad webhook signatures', async () => {
    const h = await harness()
    const { b, orderId, checkoutUrl, watch } = await buy(h, 'hour')
    await b.req(new URL(checkoutUrl).pathname, { method: 'POST' })
    const { code } = await (await watch()).json() as J

    expect((await b.req(`/api/orders/${orderId}`, { headers: { 'x-order-secret': 'nope' } })).status).toBe(404)
    expect((await h.browser().post('/api/redeem', { email: 'someone@else.com', code })).status).toBe(404)
    expect((await h.browser().post('/api/redeem', { email: 'ladjo@example.com', code: 'CAG-0000-0000-0000' })).status).toBe(404)
    expect((await h.browser().post('/api/redeem', { email: 'ladjo@example.com', code: 'hello' })).status).toBe(400)

    const forged = await h.browser().req('/api/webhooks/btcpay', {
      method: 'POST',
      body: JSON.stringify({ deliveryId: 'x', type: 'InvoiceSettled', invoiceId: 'fake_x' }),
      headers: { 'btcpay-sig': 'sha256=' + '0'.repeat(64), 'content-type': 'application/json' },
    })
    expect(forged.status).toBe(401)
  })

  it('validates checkout input', async () => {
    const h = await harness()
    const b = h.browser()
    expect((await b.post('/api/checkout', { tier: 'hour', email: 'not-an-email' })).status).toBe(400)
    expect((await b.post('/api/checkout', { tier: 'trial', email: 'a@b.co' })).status).toBe(400)
  })

  it('limits how fast one address can guess codes', async () => {
    const h = await harness()
    const b = h.browser()
    const codes = []
    for (let i = 0; i < 21; i++) codes.push((await b.post('/api/redeem', { email: 'a@b.co', code: 'CAG-0000-0000-0000' })).status)
    expect(codes.at(-1)).toBe(429)
  })
})

describe('serving the game', () => {
  it('will not leave the game folder, and answers range requests', async () => {
    const h = await harness()
    const b = h.browser()
    await b.post('/api/trial')
    for (const p of ['/play/..%2Fcag-secret.txt', '/play/%2e%2e/cag-secret.txt', '/play/..%5Ccag-secret.txt', '/play/%2e%2e%2f%2e%2e%2fcag-secret.txt'])
      expect(await (await b.req(p)).text()).not.toContain('outside')
    const r = await b.req('/play/music/track.mp3', { headers: { range: 'bytes=-4' } })
    expect(r.status).toBe(206)
    expect(r.headers.get('content-range')).toBe('bytes 6-9/10')
    expect(await r.text()).toBe('6789')
  })

  it('asset requests without a pass get 401, not the game', async () => {
    const h = await harness()
    expect((await h.browser().req('/play/main.js')).status).toBe(401)
  })
})
