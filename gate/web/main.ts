import { checkoutResponse, orderStatus, status, apiError, type Status } from '../src/shared/schemas'
import type { z } from 'zod'

const $ = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T

async function api<T extends z.ZodType>(path: string, schema: T, init?: RequestInit): Promise<z.infer<T>> {
  const res = await fetch(path, {
    ...init,
    headers: { 'Content-Type': 'application/json', ...init?.headers },
    credentials: 'same-origin',
  })
  const json: unknown = await res.json().catch(() => ({}))
  if (!res.ok) throw new Error(apiError.safeParse(json).data?.error ?? `HTTP ${res.status}`)
  return schema.parse(json)
}

function flash(msg: string, bad = false) {
  const f = $('flash')
  f.textContent = msg
  f.classList.toggle('bad', bad)
  f.hidden = !msg
}

// ---- the pass on this browser ----

let tick: number | undefined
function showStatus(s: Status) {
  $<HTMLAnchorElement>('repo-link').href = s.repoUrl
  $('clone-cmd').textContent = `git clone ${s.repoUrl}`
  const trial = $<HTMLButtonElement>('take-trial')
  trial.disabled = !s.trialAvailable
  trial.textContent = s.trialAvailable ? '> take my free go' : '> free go used'
  $('tier-trial').classList.toggle('spent', !s.trialAvailable)

  $('pass').hidden = !s.active
  clearInterval(tick)
  if (!s.active) return
  $('pass-kind').textContent = { trial: 'free go', hour: 'one hour', forever: 'root access' }[s.kind!]
  const left = $('pass-left')
  if (!s.expiresAt) {
    left.textContent = 'no clock. ta for the pint.'
    return
  }
  const end = Date.parse(s.expiresAt)
  const draw = () => {
    const ms = end - Date.now()
    if (ms <= 0) {
      clearInterval(tick)
      refresh()
      return
    }
    const m = Math.floor(ms / 60_000)
    const sec = Math.floor((ms % 60_000) / 1000)
    left.textContent = `T-${String(m).padStart(2, '0')}:${String(sec).padStart(2, '0')} until disconnect`
  }
  draw()
  tick = window.setInterval(draw, 1000)
}

const refresh = () => api('/api/status', status).then(showStatus, (e) => flash(String(e.message ?? e), true))

// ---- free go ----

$('take-trial').addEventListener('click', async () => {
  try {
    showStatus(await api('/api/trial', status, { method: 'POST', body: '{}' }))
    flash('three tokens loaded. off you go.')
  } catch (e) {
    flash((e as Error).message, true)
  }
})

// ---- paying ----

const secretKey = (id: string) => `cag-order:${id}`
const store = {
  get: (k: string) => { try { return localStorage.getItem(k) } catch { return null } },
  set: (k: string, v: string) => { try { localStorage.setItem(k, v) } catch { /* private mode */ } },
}

for (const b of document.querySelectorAll<HTMLButtonElement>('button[data-tier]')) {
  b.addEventListener('click', async () => {
    const input = $<HTMLInputElement>('email')
    if (!input.checkValidity() || !input.value) {
      input.focus()
      input.reportValidity()
      flash('Pop your email in first, so we can send you the unlock code.', true)
      return
    }
    b.disabled = true
    try {
      const r = await api('/api/checkout', checkoutResponse, {
        method: 'POST',
        body: JSON.stringify({ tier: b.dataset.tier, email: input.value }),
      })
      store.set(secretKey(r.orderId), r.orderSecret)
      store.set('cag-email', input.value)
      location.assign(r.checkoutUrl)
    } catch (e) {
      flash((e as Error).message, true)
      b.disabled = false
    }
  })
}

async function watchOrder(id: string) {
  const secret = store.get(secretKey(id))
  if (!secret) return
  $('order').hidden = false
  for (let i = 0; i < 225; i++) {
    let o
    try {
      o = await api(`/api/orders/${encodeURIComponent(id)}`, orderStatus, { headers: { 'X-Order-Secret': secret } })
    } catch (e) {
      $('order-msg').textContent = (e as Error).message
      return
    }
    if (o.status === 'paid') {
      $('order-h').textContent = o.tier === 'forever' ? '> root access granted. ta for the pint.' : '> payment received. access granted.'
      $('order-msg').textContent = ''
      $('order-code').hidden = false
      $('code').textContent = o.code
      await refresh()
      return
    }
    if (o.status !== 'pending') {
      $('order-h').textContent = o.status === 'expired' ? '> invoice expired' : '> transfer failed'
      $('order-msg').textContent = 'Nothing was unlocked. Have another go below.'
      return
    }
    await new Promise((r) => setTimeout(r, 4000))
  }
  $('order-msg').textContent = "Still waiting. If you paid, your code will arrive by email; enter it below."
}

// ---- unlock code ----

$<HTMLFormElement>('redeem-form').addEventListener('submit', async (ev) => {
  ev.preventDefault()
  const f = new FormData(ev.currentTarget as HTMLFormElement)
  try {
    showStatus(await api('/api/redeem', status, { method: 'POST', body: JSON.stringify({ email: f.get('email'), code: f.get('code') }) }))
    flash('access granted. in you go.')
  } catch (e) {
    flash((e as Error).message, true)
  }
})

$('copy-clone').addEventListener('click', () => {
  navigator.clipboard?.writeText($('clone-cmd').textContent ?? '').then(() => flash('Copied. Instructions are in the README.'))
})

// ---- start ----

const params = new URLSearchParams(location.search)
const saved = store.get('cag-email')
if (saved) {
  $<HTMLInputElement>('email').value = saved
  ;(document.querySelector('#redeem-form input[name=email]') as HTMLInputElement).value = saved
}
if (params.has('expired')) flash("Time's up on that pass. Another token, or run it at home for free.")
refresh()
const order = params.get('order')
if (order) watchOrder(order)
