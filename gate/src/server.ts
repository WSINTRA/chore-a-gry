// Entry point: bun run src/server.ts
import { loadConfig } from './config'
import { openDb } from './db/client'
import { createApp } from './app'
import { BtcPayProvider } from './payments/btcpay'
import { FakeProvider } from './payments/fake'
import { logMailer, resendMailer } from './mail'
import { resolve } from 'node:path'

const config = loadConfig()
const db = await openDb(config.DATABASE_URL)

const provider =
  config.PAYMENT_PROVIDER === 'btcpay'
    ? new BtcPayProvider({
        url: config.BTCPAY_URL!,
        storeId: config.BTCPAY_STORE_ID!,
        apiKey: config.BTCPAY_API_KEY!,
        webhookSecret: config.BTCPAY_WEBHOOK_SECRET!,
      })
    : new FakeProvider(config.PUBLIC_URL)

const mailer = config.MAILER === 'resend' ? resendMailer(config.RESEND_API_KEY!, config.MAIL_FROM!) : logMailer

const app = createApp({
  config: { ...config, GAME_DIR: resolve(config.GAME_DIR), WEB_DIR: resolve(config.WEB_DIR) },
  db,
  provider,
  mailer,
})

const server = Bun.serve({
  port: config.PORT,
  fetch: (req, srv) => app.fetch(req, { ip: srv.requestIP(req)?.address }),
})

console.log(`[gate] ${provider.name} till, ${config.MAILER} mail, game from ${resolve(config.GAME_DIR)}`)
console.log(`[gate] listening on http://localhost:${server.port}  (public ${config.PUBLIC_URL})`)
