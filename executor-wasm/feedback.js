// The feedback form (tools/feedback: the service it posts to; harness/scenarios/feedback.hw):
// "Feedback" on the title screen, the pause menu and the "cannot run" page (beta.js) opens it
// over the page. The player writes what they like, may give a 1-5 for fun and, if they want a
// reply, a name or email; "include game details" (on unless they untick it) adds the build,
// where he is in the story and the town, the time of day, the browser and GPU and the page's
// last 200 lines of log, all shown under "What's sent" exactly as they go. One POST to
// /api/feedback (config.js FEEDBACK), nothing else and nowhere else.
//
// While it is open the game is held (main.js `hw.active`) and the keys typed are the form's,
// never the game's: its own listener, ahead of the page's others (main.js imports this file
// first; only mobile.js's Alt+Enter comes before it), keeps them from the rest. A page with no service
// behind it (tools/serve/serve.mjs, the harness, the service down) says only "Feedback isn't
// available right now".
import { FEEDBACK } from './config.js'
import { quality } from './quality.js'

const $ = (id) => document.getElementById(id)
const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]))

// what the service takes (tools/feedback/src/validate.ts LIMITS)
const MAX_TEXT = 4000
const MAX_NAME = 100
const MAX_EMAIL = 200
const MAX_LOG_BYTES = 60 * 1024 // under the service's 64 KB
const LOG_LINES = 200

// ---------------------------------------------------------------- the page's recent log
// The last 200 lines the page and the game wrote to the console (log, info, warn, error, debug),
// uncaught errors and rejected promises: kept here only, sent only with a form the player sends.
const log = []
const show = (a) => {
  if (typeof a === 'string') return a
  if (a instanceof Error) return a.message
  if (a && typeof a === 'object') { try { return JSON.stringify(a).slice(0, 400) } catch (e) { return String(a) } }
  return String(a)
}
const keep = (level, text) => {
  log.push(`${new Date().toISOString().slice(11, 19)} ${level} ${String(text).replace(/\s+$/, '').slice(0, 1000)}`)
  if (log.length > LOG_LINES) log.shift()
}
for (const level of ['log', 'info', 'warn', 'error', 'debug']) {
  const was = console[level]
  console[level] = function (...a) {
    try {
      // (a styled line, as the game's own log writes them: the %c marks and their CSS left out)
      let b = a
      if (typeof a[0] === 'string' && a[0].includes('%c')) b = [a[0].replace(/%c/g, ''), ...a.slice(1 + (a[0].match(/%c/g) || []).length)]
      keep(level, b.map(show).join(' '))
    } catch (e) { /* the log must never break the page */ }
    return was.apply(this, a)
  }
}
addEventListener('error', (e) => keep('error', e.message || show(e.error)))
addEventListener('unhandledrejection', (e) => keep('error', 'unhandled: ' + show(e.reason)))

// the newest lines that fit under the cap
function recentLog() {
  const enc = new TextEncoder()
  let lines = log.slice(-LOG_LINES), size = enc.encode(lines.join('\n')).length
  while (lines.length && size > MAX_LOG_BYTES) { size -= enc.encode(lines[0]).length + 1; lines = lines.slice(1) }
  return lines.join('\n')
}

// ---------------------------------------------------------------- the game's details
// From what the page already has: the build (beta.js, pkg-webgpu/version.json), the snapshot the
// game sends four times a second (main.js `hw.snapshot`: the story's scene and stage, where he
// is, the time of day), the day on the HUD, the browser and the GPU the game was given (beta.js).
// Before the game is up, only the build, the browser and the screen.
export function gameDetails() {
  const beta = window.__beta || {}
  const s = window.__hwSnap && !window.__hwSnap.error ? window.__hwSnap : null
  const b = beta.browser ? beta.browser() : { name: '?', ver: 0, os: '?', backend: '?', ua: navigator.userAgent }
  const g = beta.gpu && (beta.gpu.game || beta.gpu.adapter)
  const d = {
    build: beta.version ? beta.version.text : 'unknown',
    scene: s ? s.story_scene || '(none)' : undefined,
    stage: s && s.story_scene ? s.story_stage_id || '' : undefined,
    position: s && typeof s.x === 'number' ? `${s.x.toFixed(1)}, ${s.y.toFixed(1)}, ${s.z.toFixed(1)}${s.in_car ? ' (in a vehicle)' : ''}` : undefined,
    district: s ? s.district : undefined,
    street: s ? s.street : undefined,
    time: s ? s.clock_text : undefined,
    day: ($('day') && $('day').textContent) || undefined,
    browser: `${b.name}${b.ver ? ' ' + b.ver : ''} on ${b.os}`,
    ua: b.ua,
    gpu: g ? [g.vendor, g.architecture, g.device, g.description].filter(Boolean).join(' / ') + (g.fallback ? ' (software fallback)' : '') || '(the browser does not say)' : 'none',
    backend: b.backend,
    quality: quality.level,
    screen: `${innerWidth}x${innerHeight} @${devicePixelRatio}`,
  }
  for (const k of Object.keys(d)) if (d[k] === undefined || d[k] === '') delete d[k]
  return d
}

// ---------------------------------------------------------------- the form
let box = null // the panel while it is open
let frozen = null // the details and the log as they were when it opened (what is shown is what is sent)
let status = '' // '', 'checking', 'form', 'sending', 'sent', 'unavailable', 'error'
let draft = ''
// for the harness (feedback.hw): how far the game clock went on while the form was last open,
// how many of the game's keys got past it, and what the last post carried
let clockAt = 0, moved = 0, leaked = 0, opened = 0, sent = null
const gameClock = () => (window.hwTest && window.hwTest.clock ? window.hwTest.clock() : 0)

export const isOpen = () => !!box
// main.js counts a game key that reached it while the form was open (there should be none)
export function leak() { leaked++ }

export function state() {
  return {
    feedback_open: !!box, feedback_status: status, feedback_opened: opened,
    feedback_moved: box ? +(gameClock() - clockAt).toFixed(3) : moved, feedback_leaked: leaked,
    feedback_sent: sent ? Object.keys(sent).filter((k) => sent[k] !== '' && sent[k] !== null).join(',') : '',
    feedback_sent_text: sent ? sent.text.slice(0, 80) : '', feedback_sent_rating: sent ? sent.rating : null,
    feedback_sent_details: sent && sent.details ? Object.keys(sent.details).join(',') : '',
    feedback_log_lines: sent && sent.log ? sent.log.split('\n').length : 0,
  }
}

const PRIVACY = 'Stored: what you write, your rating, your contact if you give one (optional) and, if ticked, the game details below; your address only as a one-way hash against spam. Nothing goes to anyone else.'

export async function open() {
  if (box) return
  if (document.pointerLockElement) document.exitPointerLock()
  opened++
  clockAt = gameClock()
  frozen = { details: gameDetails(), log: recentLog() }
  box = document.createElement('div')
  box.id = 'fbpanel'
  box.innerHTML = '<div class="bbox fbbox" role="dialog" aria-modal="true" aria-labelledby="fb-h"><h2 id="fb-h">Feedback</h2><div class="fbbody"><p class="fbwait">Just a moment…</p></div></div>'
  // (a click on the page behind is not a click to play, nor a click in the menu; it closes a
  // message, never a form being written)
  box.addEventListener('click', (e) => { e.stopPropagation(); if (e.target === box && !$('fbform')) close() })
  for (const t of ['mousedown', 'pointerdown', 'contextmenu']) box.addEventListener(t, (e) => e.stopPropagation())
  document.body.append(box)
  status = 'checking'
  if (!FEEDBACK) return unavailable()
  // is there a service behind the page (none under tools/serve or the harness)
  let up = false
  try {
    const r = await fetch(FEEDBACK + '/health', { cache: 'no-store', signal: AbortSignal.timeout ? AbortSignal.timeout(6000) : undefined })
    up = r.ok && /json/.test(r.headers.get('content-type') || '') && !!(await r.json()).ok
  } catch (e) { up = false }
  if (!box) return
  if (!up) return unavailable()
  drawForm()
}

export function close() {
  if (!box) return
  moved = +(gameClock() - clockAt).toFixed(3)
  // (what was written and not sent is there again next time)
  if ($('fb-text')) draft = $('fb-text').value
  box.remove()
  box = null
  frozen = null
  const back = $('bfeedback')
  if (back && document.contains(back)) back.focus()
}

function unavailable() {
  status = 'unavailable'
  body(`<p class="fbmsg">Feedback isn’t available right now.</p><p><button type="button" class="ubtn" data-do="close">Close</button></p>`)
}

function body(html) {
  if (!box) return
  box.querySelector('.fbbody').innerHTML = html
  const c = box.querySelector('[data-do=close]')
  if (c) { c.addEventListener('click', close); c.focus() }
}

function drawForm() {
  status = 'form'
  body(`<form id="fbform" novalidate>
    <label class="fbl" for="fb-text">What’s on your mind? A bug, something you liked, an idea</label>
    <textarea id="fb-text" name="text" rows="6" maxlength="${MAX_TEXT}" required></textarea>
    <div class="fbcount"><span id="fb-count">0</span> / ${MAX_TEXT}</div>
    <fieldset class="fbrate"><legend>How much fun is it? <span class="fbopt">(optional)</span></legend>
      ${[1, 2, 3, 4, 5].map((n) => `<input type="radio" name="rating" id="fb-rate-${n}" value="${n}"><label for="fb-rate-${n}" title="${n} of 5">${n}</label>`).join('')}
      <span class="fbends">1 not much · 5 loads</span>
    </fieldset>
    <label class="fbcheck"><input type="checkbox" id="fb-details" checked> Include game details (build, where you are, recent log)</label>
    <details id="fb-what"><summary>What’s sent</summary><pre id="fb-preview"></pre></details>
    <fieldset class="fbcontact"><legend>Contact <span class="fbopt">(optional: only if you’d like a reply)</span></legend>
      <input type="text" id="fb-name" name="name" maxlength="${MAX_NAME}" placeholder="Name" autocomplete="name">
      <input type="email" id="fb-email" name="email" maxlength="${MAX_EMAIL}" placeholder="Email" autocomplete="email">
    </fieldset>
    <div class="fbhp" aria-hidden="true"><label for="fb-website">Leave this empty</label><input type="text" id="fb-website" name="website" tabindex="-1" autocomplete="off"></div>
    <p class="fbprivacy">${esc(PRIVACY)}</p>
    <p class="fberr" id="fb-err" role="alert"></p>
    <p class="fbbtns"><button type="submit" class="ubtn" id="fb-send">Send</button> <button type="button" class="fblink" id="fb-cancel">Cancel</button></p>
  </form>`)
  const f = $('fbform'), text = $('fb-text')
  const preview = () => { if ($('fb-what').open) $('fb-preview').textContent = JSON.stringify(payload(), null, 2) }
  f.addEventListener('input', () => { $('fb-count').textContent = String(text.value.length); preview() })
  f.addEventListener('change', preview)
  $('fb-what').addEventListener('toggle', preview)
  $('fb-cancel').addEventListener('click', close)
  f.addEventListener('submit', (e) => { e.preventDefault(); submit() })
  text.value = draft
  $('fb-count').textContent = String(text.value.length)
  text.focus()
}

// exactly what goes to the service
function payload() {
  const v = (id) => ($(id) ? $(id).value.trim() : '')
  const r = document.querySelector('#fbform input[name=rating]:checked')
  const withDetails = $('fb-details') ? $('fb-details').checked : true
  return {
    text: v('fb-text'),
    rating: r ? Number(r.value) : null,
    name: v('fb-name'),
    email: v('fb-email'),
    website: $('fb-website') ? $('fb-website').value : '',
    details: withDetails && frozen ? frozen.details : null,
    log: withDetails && frozen ? frozen.log : null,
  }
}

async function submit() {
  if (status === 'sending') return
  const p = payload()
  const err = (s) => { const e = $('fb-err'); if (e) e.textContent = s }
  if (!p.text) { err('Write something first.'); $('fb-text').focus(); return }
  if (p.email && !/^[^\s@]+@[^\s@]+$/.test(p.email)) { err('That email doesn’t look right (or leave it empty).'); $('fb-email').focus(); return }
  err('')
  status = 'sending'
  const btn = $('fb-send')
  btn.disabled = true; btn.textContent = 'Sending…'
  let r = null
  try {
    r = await fetch(FEEDBACK, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(p), cache: 'no-store' })
  } catch (e) { r = null }
  if (!box) return
  // no service there (any more): that and nothing else
  if (!r || [404, 405, 501, 502, 503, 504].includes(r.status)) return unavailable()
  if (r.ok) {
    sent = p
    status = 'sent'
    draft = ''
    return body(`<p class="fbmsg">Thanks! It’s in. Every message gets read.</p><p><button type="button" class="ubtn" data-do="close">Close</button></p>`)
  }
  btn.disabled = false; btn.textContent = 'Send'
  let why = ''
  try { why = (await r.json()).error || '' } catch (e) { /* not JSON */ }
  if (r.status === 429) err('You’ve sent a few already. Try again in ten minutes or so.')
  else if (r.status === 413) err('That’s too long to send: untick the game details or shorten it.')
  else if (r.status === 400 && why) err(`That didn’t go: ${why}.`)
  else err('Something went wrong sending it. Try again in a minute.')
  status = 'error'
}

// ---------------------------------------------------------------- the keys while it is open
// Every key goes to the form and nowhere else: this listener comes before the page's others
// (main.js imports this file first), and it stops a key from reaching any of them. Typing, Tab and the
// rest still do what they do in a form (stopping an event does not cancel what the browser does
// with it). Esc closes it; Tab stays inside it. Key-ups go on, so that a key held when it opened
// is let go in the game too.
const keys = (e) => {
  if (!box) return
  e.stopImmediatePropagation()
  if (e.type !== 'keydown') return
  if (e.key === 'Escape') { e.preventDefault(); if (status !== 'sending') close(); return }
  if (e.key === 'Tab') {
    const f = [...box.querySelectorAll('button, input:not([tabindex="-1"]), textarea, summary')].filter((x) => !x.disabled && x.offsetParent !== null)
    if (!f.length) return
    const i = f.indexOf(document.activeElement)
    if (e.shiftKey && i <= 0) { e.preventDefault(); f[f.length - 1].focus() }
    else if (!e.shiftKey && (i === f.length - 1 || i < 0)) { e.preventDefault(); f[0].focus() }
  }
}
addEventListener('keydown', keys, true)
addEventListener('keypress', keys, true)

window.__feedback = { open, close, isOpen, state, gameDetails }
