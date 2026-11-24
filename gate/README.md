# The gate

A turnstile in front of the hosted Chore-A-Gry. **The game itself is open source and free:** clone
the repo and run it at home (see the top-level README) and none of this is involved. The gate only
exists on the hosted copy, and it is a joke with a Lightning wallet bolted on.

Three ways in:

| | Cost | What you get |
|---|---|---|
| First go on the house | free | 3 tokens (1 token = 20 minutes), so an hour, once per browser |
| An hour on the machines | 20p of bitcoin | 3 tokens; the clock starts the first time the pass is used |
| Buy the lad a pint | £1 of bitcoin | unlocked for good |

Paid passes come with an **unlock code** (`CAG-XXXX-XXXX-XXXX`), shown on the page and emailed. With
the email address it unlocks any browser.

Stack: Bun, Hono, Zod, Drizzle on SQLite (libSQL), Vite for the page, Vitest.

## Run it

    cd gate
    bun install
    bun run build            # the page, into dist/web
    bun run dev:server       # http://localhost:8787  (the fake till, codes printed to the console)

`bun run dev` runs Vite on :5173 (hot reload for `web/`) with the server behind it. The game must be
built first (`node harness/hw.mjs build`); the gate serves `../executor-wasm` under `/play/`.

    bun run test             # vitest
    bun run typecheck

## How it works

```
browser ── /api/checkout ──> gate ── create invoice (GBP) ──> BTCPay
   │                                                           │
   └── pays with a Lightning wallet on BTCPay's checkout ──────┘
                                                               │
gate <── POST /api/webhooks/btcpay  (BTCPay-Sig: HMAC) ────────┘
  │  checks the signature, then asks BTCPay for the invoice itself (status, amount, currency)
  │  marks the order paid, makes a grant, emails the unlock code
browser <── /api/orders/:id (polling with its order secret): code + pass cookie
```

- **Pass**: an httpOnly JWT cookie naming the grant and its expiry. `/play/*` serves the game only with a
  live one, and adds `gate/guard.js` to the game page, which covers the game when the pass runs out.
- **Unlock codes** are derived as HMAC(`GATE_SECRET`, grant id); only their sha256 is stored.
- **Webhooks** are never trusted for amounts: the gate fetches the invoice from BTCPay and checks it
  matches the order (20p or £1, GBP) before unlocking. Repeats and races unlock once.
- If the webhook never arrives, the buyer's page polling asks BTCPay too, so a paid order still lands.
- Per-address rate limits on checkout, trial, order polling and code entry; CSRF origin checks; Zod on
  every input.

Known loopholes, on purpose: clearing cookies makes you a new visitor with a new free go, and the
whole game is on GitHub anyway.

## Taking real bitcoin

1. Run [BTCPay Server](https://docs.btcpayserver.org) (self-hosted, or a third-party host) with a
   **Lightning** node: 20p is far below what an on-chain payment costs to send.
2. Make a store; set its default currency to GBP.
3. Account > API keys: a key for the store with *create invoice* and *view invoices*.
4. Store > Settings > Webhooks: URL `https://<your gate>/api/webhooks/btcpay`, events *Invoice
   settled*, *Invoice expired*, *Invoice invalid*. Copy its secret.
5. Fill in `.env` from `.env.example` (`PAYMENT_PROVIDER=btcpay`). For email, a
   [Resend](https://resend.com) key and a sender on a verified domain, or `MAILER=log`.

The server refuses to start in production with the fake till or a short `GATE_SECRET`.

## Deploying

    bun install --production=false && bun run build
    bun run start            # NODE_ENV=production

Put it behind a TLS proxy (Caddy, nginx) with `TRUST_PROXY=true`. One process: the rate limiter
lives in memory. The SQLite file is at `DATABASE_URL`; back it up if you care about lifetime passes
(a lost database means their owners use the free route, which is fine). Migrations run on start;
after changing `src/db/schema.ts`, `bun run db:generate`.

## Where things are

- `src/app.ts` routes; `src/passes.ts` the rules (trials, orders, payment landing, codes)
- `src/payments/` `btcpay.ts` the real till, `fake.ts` the pretend one
- `src/db/` the Drizzle schema; `drizzle/` its migrations
- `src/shared/` Zod schemas and tier prices, used by the server and the page
- `web/` the page (Vite); `web/public/gate/guard.js` goes into the game page
- `test/` flows end to end against the app, with an in-memory database and a pretend clock
