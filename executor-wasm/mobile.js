// Chore-A-Gry - phones and tablets, and full screen (harness/docs/mobile.md):
//
// - What the device is: a phone or a tablet is a coarse pointer with touch on a small screen
//   (`device.kind`: 'phone' up to 520 CSS px across the short side, 'tablet' up to 1100, else
//   'desktop'; the user agent only tells iOS apart). `?mobile=phone|tablet|desktop` says so for a visit.
// - How many pixels a phone draws: `window.__cagAutoRatio` (read by the client before it starts,
//   webgpu/src/screen.rs) is 1.3 device pixels to a CSS pixel on a handheld screen whose own ratio
//   is higher, about half of a Pixel 7's 2.625 each way; the low preset draws at 0.75 of it (0.98).
//   `?dpr=` still overrides it. Phones start on the low preset (quality.js).
// - Full screen, on every platform: a video player's button (the four corners; the four corners
//   turned in while full screen) in the top-right corner of the title screen and the pause menu,
//   last in the pad's order there, and in play small beside the wanted level, fading after 3 s
//   and back on a touch or a click, or a key or a button after a quiet spell. Alt+Enter toggles it
//   (F11 is the browser's own, which the page cannot see). It puts the whole page full screen (the
//   root element), so the HTML HUD stays. On a phone or tablet it then locks the screen to
//   landscape where the browser lets it (Android); where it does not, the turn-sideways screen
//   below is what keeps it landscape. iOS has no full screen for a page: the button there says
//   to add the game to the home screen. On a desktop with the pointer locked, going full screen
//   (or back) by the key keeps the game running: the lock is asked for again if the browser
//   dropped it, and only if that fails does the pause menu come up.
// - Full screen on a phone or tablet, where the player may hold only a controller: a browser goes
//   full screen (and locks the orientation) only from a real touch, click or key, never from a
//   pad's button. So a tap on PLAY or RESUME carries it (`playTap`, the same gesture), and where
//   the pad started the game instead, or full screen was left (Back, a notification) or refused,
//   a large "Tap for full screen" prompt (`#fsask`) stays up until it is tapped or dismissed: in
//   the middle of the screen in play, by the corner button on the title screen and the pause
//   menu. What the browser said when it refused is on the prompt and in the debug info. Opened
//   from the home screen (manifest.json: `display: fullscreen`), none of it is needed.
// - Landscape only: in play on a phone or tablet held upright, a "Turn your phone sideways"
//   screen covers the game and holds it (`hw.active`) until it is turned. The title, the menus and
//   the credits may be read upright.
// - A phone or tablet with no controller: a gentle note under PLAY (touch controls are not ready).
//
// main.js hands over what is its (`attach`): whether the game has started, the menu, the pause,
// the game clock; and asks `holding()` (the game held by the turn-sideways screen) and
// `keepPlaying()` (the pointer lock lost to a full-screen change, to be asked for again).

const $ = (id) => document.getElementById(id)
const params = new URLSearchParams(location.search)
const mq = (q) => { try { return !!(window.matchMedia && matchMedia(q).matches) } catch (e) { return false } }

// ---------------------------------------------------------------- what the device is
function detect() {
  const ua = navigator.userAgent
  const ios = /iPhone|iPad|iPod/.test(ua) || (/Macintosh/.test(ua) && navigator.maxTouchPoints > 1)
  const touch = navigator.maxTouchPoints > 0
  const coarse = mq('(pointer: coarse)')
  const short = Math.min(screen.width || innerWidth, screen.height || innerHeight)
  let kind = 'desktop'
  if (touch && coarse) kind = short <= 520 ? 'phone' : short <= 1100 ? 'tablet' : 'desktop'
  const forced = params.get('mobile')
  if (['phone', 'tablet', 'desktop'].includes(forced)) kind = forced
  return { kind, ios, android: /Android/.test(ua), touch, coarse, short, dpr: window.devicePixelRatio || 1 }
}
export const device = detect()
export const handheld = device.kind !== 'desktop'
export const phone = device.kind === 'phone'

// ---------------------------------------------------------------- how many pixels it draws
// (set before the client is loaded: main.js imports this file before it loads the game)
export const AUTO_RATIO = 1.3
if (handheld && !params.get('dpr') && device.dpr > AUTO_RATIO) window.__cagAutoRatio = AUTO_RATIO

// the canvas the game draws into, and its size in pixels
const gameCanvas = () => document.querySelector('canvas[data-raw-handle]') || [...document.querySelectorAll('canvas')].filter((c) => c.id !== 'map' && c.id !== 'perfg').sort((a, b) => b.width * b.height - a.width * a.height)[0]

// ---------------------------------------------------------------- what main.js hands over
let ctx = { started: () => false, menuOpen: () => false, pause: () => {}, clock: () => 0, test: false }
export function attach(c) {
  ctx = { ...ctx, ...c }
  build()
}

// ---------------------------------------------------------------- full screen
const root = document.documentElement
const api = {
  can: () => !!(document.fullscreenEnabled || document.webkitFullscreenEnabled),
  on: () => !!(document.fullscreenElement || document.webkitFullscreenElement),
  enter: () => (root.requestFullscreen ? root.requestFullscreen({ navigationUI: 'hide' }) : root.webkitRequestFullscreen ? Promise.resolve(root.webkitRequestFullscreen()) : Promise.reject(new Error('no fullscreen'))),
  exit: () => (document.exitFullscreen ? document.exitFullscreen() : document.webkitExitFullscreen ? Promise.resolve(document.webkitExitFullscreen()) : Promise.resolve()),
}
// launched from the home screen (iOS, or an installed page): already the whole screen
const standalone = () => !!navigator.standalone || mq('(display-mode: fullscreen)') || mq('(display-mode: standalone)')
// 'api' (the Fullscreen API), 'ios' (none: Add to Home Screen) or 'none' (no button)
const mode = () => (api.can() ? 'api' : device.ios && !standalone() ? 'ios' : 'none')

const fs = {
  // the last request and what came of it; the screen's orientation lock ('', 'locked', 'refused', 'none')
  asked: 0, keepLock: false, failed: '', orient: '', orientWhy: '', toggles: 0,
  // times requestFullscreen was called, what asked last ('button', 'key', 'pad', 'play', 'prompt')
  // and what came of it ('ok', 'refused', 'left'); when we last left it ourselves; whether the
  // player turned it down (left it by the button, or dismissed the prompt: PLAY no longer carries it)
  requests: 0, lastHow: '', lastResult: '', ours: -1e9, declined: false,
  // what the browser's user activation was as the pad started the game (the debug info)
  padStart: '',
  // in play: awake (shown) until `until` (performance.now ms)
  until: 0, quietSince: 0,
}
const ICON_OPEN = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3.5 9V3.5H9M15 3.5h5.5V9M20.5 15v5.5H15M9 20.5H3.5V15"/></svg>'
const ICON_SHUT = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 3.5V9H3.5M20.5 9H15V3.5M15 20.5V15h5.5M3.5 15H9v5.5"/></svg>'

const why = (e) => (e && e.name ? e.name + ': ' : '') + String((e && e.message) || e)
export async function toggleFullscreen(how = 'button') {
  const m = mode()
  if (m === 'ios') return note('iOS can’t put a web page full screen. In Safari, tap Share, then “Add to Home Screen”, and start the game from there: it opens on the whole screen.')
  if (m !== 'api') return
  // a phone or tablet: a pad's button is not a gesture the browser takes, so it is not asked;
  // the prompt says where to tap
  if (how === 'pad' && handheld && !api.on()) { raise('pad'); note('The browser only goes full screen from a touch: tap “Tap for full screen”.'); return }
  fs.toggles++
  fs.failed = ''
  fs.lastHow = how
  // the pointer locked (a desktop in play): a change of full screen may drop it; keep playing
  fs.keepLock = !!document.pointerLockElement
  fs.asked = performance.now()
  try {
    if (api.on()) {
      fs.ours = performance.now()
      // (left by the button: his choice, PLAY does not put it back)
      if (how === 'button') fs.declined = true
      await api.exit()
      fs.lastResult = 'left'
    } else {
      // (called before anything is awaited: still inside the tap, click or key that asked)
      fs.requests++
      await api.enter()
      fs.lastResult = 'ok'
      fs.declined = false
      ask.play = false; ask.error = ''
      if (handheld) lockLandscape()
    }
  } catch (e) {
    fs.failed = why(e).slice(0, 160)
    fs.lastResult = 'refused'
    fs.keepLock = false
    // a phone or tablet: the prompt says so, and stays to be tapped again
    if (handheld) { ask.error = fs.failed; raise('refused') }
    // (a pad's button is not a gesture the browser takes: say what is)
    else if (how === 'pad') note('The browser only goes full screen from a tap, a click or a key: tap the button, or press Alt+Enter.')
    else if (how !== 'test') note('The browser would not go full screen here.')
  }
  draw()
}
document.addEventListener('fullscreenerror', () => { if (!fs.failed) fs.failed = 'fullscreenerror (the browser gave no reason)' })

// Android lets a full-screen page lock the screen's orientation; elsewhere it is refused (and the
// turn-sideways screen does the job)
function lockLandscape() {
  const o = screen.orientation
  if (!o || !o.lock) { fs.orient = 'none'; return }
  fs.orientWhy = ''
  const no = (e) => { fs.orient = 'refused'; fs.orientWhy = why(e).slice(0, 120) }
  try { o.lock('landscape').then(() => { fs.orient = 'locked' }, no) } catch (e) { no(e) }
}

// ---------------------------------------------------------------- "Tap for full screen"
// in play: up (`play`) until tapped or dismissed, and why ('pad': the pad started the game; 'left':
// full screen was left by the browser's own way; 'refused': the browser said no, `error`); on the
// menus it is offered whenever the page is not full screen, unless dismissed there (`hideMenu`,
// until the menu next comes up)
const ask = { play: false, why: '', error: '', hideMenu: false, taps: 0, raised: 0, menuWas: false }
function raise(reason) {
  if (!ask.play) ask.raised++
  ask.play = true
  ask.why = reason
  ask.hideMenu = false
  draw()
}
// the user activation the browser has at this moment (Chromium's navigator.userActivation)
const activation = () => { const u = navigator.userActivation; return u ? (u.isActive ? 'active' : u.hasBeenActive ? 'spent' : 'none') : 'unknown' }
// main.js, on a click on the menu that plays or resumes, before anything else: a real tap on a
// phone or tablet goes full screen (and locks landscape) by that same tap; the pad's A (a click
// the page sent itself) cannot, so the prompt is raised for play
export function playTap(e) {
  if (!handheld || standalone() || mode() !== 'api' || api.on()) return
  if (e && e.isTrusted) { if (!fs.declined) toggleFullscreen('play') } else { fs.padStart = activation(); if (!fs.declined) raise('pad') }
}
// 'api' (tap it for full screen), 'advice' (no full screen in this browser: tap for what to do) or ''
function askMode() {
  if (!handheld || standalone() || $('bpanel')) return ''
  const m = mode()
  if (m === 'none') return device.android && ctx.menuOpen() && !ask.hideMenu ? 'advice' : ''
  if (m !== 'api' || api.on()) return ''
  if (ctx.menuOpen()) return ask.hideMenu ? '' : 'api'
  return ctx.started() && ask.play ? 'api' : ''
}
const HOME_ADVICE = 'This browser does not offer full screen to a web page. Open the browser’s menu, choose “Add to Home screen” (or “Install app”), and start the game from that icon: it opens on the whole screen.'

// `keepPlaying()`: main.js asks, as the pointer is let go, whether that is a full-screen change
// of ours (then the lock is asked for again, not the pause menu brought up)
export function keepPlaying() {
  return fs.keepLock && performance.now() - fs.asked < 1500
}
function relock() {
  if (!fs.keepLock) return
  fs.keepLock = false
  if (document.pointerLockElement || !ctx.started() || ctx.menuOpen()) return
  let done = false
  const ok = () => { done = true; cleanup() }
  const no = () => { if (!done) { done = true; cleanup(); ctx.pause() } }
  const cleanup = () => { document.removeEventListener('pointerlockchange', ok); document.removeEventListener('pointerlockerror', no) }
  document.addEventListener('pointerlockchange', ok, { once: true })
  document.addEventListener('pointerlockerror', no, { once: true })
  try { const p = document.body.requestPointerLock(); if (p && p.catch) p.catch(no) } catch (e) { no() }
  setTimeout(() => { if (!document.pointerLockElement) no() }, 1200)
}
for (const ev of ['fullscreenchange', 'webkitfullscreenchange']) {
  document.addEventListener(ev, () => {
    if (!api.on() && screen.orientation && screen.orientation.unlock) { try { screen.orientation.unlock() } catch (e) { /* not locked */ } fs.orient = '' }
    // a phone or tablet in play: full screen left by the browser's own way (Back, a notification,
    // the screen turned): offer it again, once (not when it was left by our button or key)
    if (api.on()) { ask.play = false; ask.error = '' }
    else if (handheld && ctx.started() && !fs.declined && performance.now() - fs.ours > 1500) raise('left')
    // (the browser's own way out, Esc or Back, frees the pointer too on a desktop: that is the
    // pause, as Esc always is; a change of ours keeps the game running)
    if (fs.keepLock && !document.pointerLockElement) relock()
    else if (document.pointerLockElement) fs.keepLock = false
    wake()
    draw()
  })
}
// Alt+Enter: on and off (before main.js's keys, so that Enter is not also F, "use", to the game)
addEventListener('keydown', (e) => {
  if (e.code !== 'Enter' && e.code !== 'NumpadEnter') return
  if (!e.altKey) return
  e.preventDefault()
  e.stopImmediatePropagation()
  if (!e.repeat) toggleFullscreen('key')
}, true)

// ---------------------------------------------------------------- the buttons
let menuBtn = null, playBtn = null, noteEl = null, rotateEl = null, padNote = null, askEl = null, askKey = ''
function button(id, cls) {
  const b = document.createElement('button')
  b.type = 'button'; b.id = id; b.className = 'fsbtn ' + cls
  b.addEventListener('click', (e) => {
    // (a click on the menu plays: not this one)
    e.stopPropagation()
    if (b === playBtn && !awake()) { wake(); return }
    toggleFullscreen(e.detail === 0 && !e.isTrusted ? 'pad' : 'button')
  })
  return b
}
function build() {
  if (menuBtn) return
  const menu = $('menu')
  menuBtn = button('fsmenu', 'fsm')
  if (menu) menu.append(menuBtn)
  playBtn = button('fsplay', 'fsp')
  const tr = $('tr')
  if (tr) tr.prepend(playBtn)
  // "Tap for full screen": the prompt and its "not now"
  askEl = document.createElement('div')
  askEl.id = 'fsask'
  askEl.setAttribute('role', 'group')
  askEl.innerHTML = `<button type="button" class="go">${ICON_OPEN}<span><b></b><small></small></span></button><button type="button" class="no" aria-label="Not now" title="Not now">×</button>`
  // (a click on the menu plays: not these)
  askEl.querySelector('.go').addEventListener('click', (e) => {
    e.stopPropagation()
    ask.taps++
    if (askMode() === 'advice') note(HOME_ADVICE)
    else toggleFullscreen('prompt')
  })
  askEl.querySelector('.no').addEventListener('click', (e) => {
    e.stopPropagation()
    ask.play = false; ask.error = ''; ask.hideMenu = true; fs.declined = true
    draw()
  })
  document.body.append(askEl)
  // the turn-sideways screen
  rotateEl = document.createElement('div')
  rotateEl.id = 'rotate'
  rotateEl.setAttribute('role', 'alertdialog')
  rotateEl.setAttribute('aria-labelledby', 'rotate-h')
  rotateEl.innerHTML = `<div class="rcol">
    <svg class="rphone" viewBox="0 0 120 120" aria-hidden="true"><g class="rturn"><rect x="38" y="14" width="44" height="92" rx="8"/><circle cx="60" cy="96" r="3.5"/><path class="rscreen" d="M44 26h32v62H44z"/></g><path class="rarrow" d="M96 44a40 40 0 0 1-6 46m0 0l-1-10m1 10l-10-1"/></svg>
    <h2 id="rotate-h">Turn your phone sideways</h2>
    <p>Chore-A-Gry plays in landscape. The game is paused until you do.</p>
  </div>`
  document.body.append(rotateEl)
  // a phone or tablet with no controller: a gentle note under PLAY
  const go = $('go')
  if (handheld && go) {
    padNote = document.createElement('p')
    padNote.id = 'padnote'
    padNote.innerHTML = '<b>Connect a controller to play</b> (touch controls aren’t ready yet): pair it, then press a button on it.'
    go.after(padNote)
  }
  document.body.classList.toggle('handheld', handheld)
  document.body.classList.toggle('phone', phone)
  draw()
  ;(function frame() { try { tick() } catch (e) { console.error('mobile', e) } requestAnimationFrame(frame) })()
}

// a short note by the button, for a few seconds (or until a tap)
function note(text) {
  if (!noteEl) {
    noteEl = document.createElement('div')
    noteEl.id = 'fsnote'
    noteEl.setAttribute('role', 'status')
    noteEl.addEventListener('click', (e) => { e.stopPropagation(); noteEl.classList.remove('on') })
    document.body.append(noteEl)
  }
  noteEl.textContent = text
  noteEl.classList.add('on')
  clearTimeout(note.t)
  note.t = setTimeout(() => noteEl.classList.remove('on'), 7000)
}

function draw() {
  const m = mode(), on = api.on()
  document.body.classList.toggle('fs-on', on)
  document.body.classList.toggle('fs-none', m === 'none')
  for (const b of [menuBtn, playBtn]) {
    if (!b) continue
    const html = on ? ICON_SHUT : ICON_OPEN
    if (b.dataset.on !== String(on)) { b.innerHTML = html; b.dataset.on = String(on) }
    const label = m === 'ios' ? 'Full screen: add the game to your home screen' : on ? 'Leave full screen (Alt+Enter)' : 'Full screen (Alt+Enter)'
    if (b.title !== label) { b.title = label; b.setAttribute('aria-label', label) }
    b.hidden = m === 'none'
  }
  drawAsk()
}
// the prompt: shown or not, where (by the corner button on the menus, mid-screen in play) and
// what it says
function drawAsk() {
  if (!askEl) return
  const am = askMode(), menu = ctx.menuOpen()
  const head = am === 'advice' ? 'No full screen here' : 'Tap for full screen'
  const sub = am === 'advice' ? 'Tap for what to do'
    : ask.error ? 'The browser refused: ' + ask.error + '. Tap again'
    : menu ? ''
    : ask.why === 'pad' ? 'The browser wants one touch: a controller button won’t do'
    : ask.why === 'left' ? 'You left full screen' : ''
  // (a letterboxed cut scene: at the very top, in the bar, clear of the scene's title and line)
  const story = $('story'), cut = !menu && !!story && story.classList.contains('lb')
  const key = [am, menu, cut, head, sub].join('|')
  if (key === askKey) return
  askKey = key
  askEl.classList.toggle('on', !!am)
  askEl.classList.toggle('menu', menu)
  askEl.classList.toggle('cut', cut)
  askEl.classList.toggle('bad', !!ask.error)
  askEl.querySelector('b').textContent = head
  const sm = askEl.querySelector('small')
  sm.textContent = sub; sm.hidden = !sub
}

// ---------------------------------------------------------------- in play: the button fades
const AWAKE_MS = 3000
const awake = () => performance.now() < fs.until
// a touch or a click (or the mouse moved, the pointer free) shows it for 3 s more; a key or a pad's
// button shows it only after 3 s with no input at all, so that it does not stay up through play
function wake(strong = true) {
  const now = performance.now()
  if (strong || now - fs.quietSince > AWAKE_MS) fs.until = now + AWAKE_MS
  fs.quietSince = now
}
addEventListener('pointerdown', () => wake(true), true)
addEventListener('mousemove', () => { if (!document.pointerLockElement) wake(true) }, true)
addEventListener('touchstart', () => wake(true), { capture: true, passive: true })
addEventListener('keydown', (e) => { if (!e.repeat) wake(false) }, true)
let padStamp = 0

// ---------------------------------------------------------------- landscape
const portrait = () => innerHeight > innerWidth
const rot = { up: false, seen: 0, at: 0, gain: 0 }
// the game is held while the turn-sideways screen is up (main.js `hw.active`)
export const holding = () => rot.up

function tick() {
  // the pad: any button pressed is input (the sticks are play, not reaching for the button)
  const pads = navigator.getGamepads ? navigator.getGamepads() : []
  for (const g of pads) if (g && g.connected && g.timestamp !== padStamp) { padStamp = g.timestamp; if (g.buttons.some((b) => b.pressed)) wake(false) }
  // the turn-sideways screen: a handheld held upright, in play, the menu down
  const want = handheld && portrait() && ctx.started() && !ctx.menuOpen()
  if (want !== rot.up) {
    rot.up = want
    rotateEl.classList.toggle('on', want)
    document.body.classList.toggle('rotated', want)
    if (want) { rot.seen++; rot.at = ctx.clock() } else rot.gain = Math.max(rot.gain, ctx.clock() - rot.at)
  }
  // the map block's top, for the work board's list on a short screen (mobile.css)
  const bl = $('bl')
  if (bl) { const t = Math.round(bl.getBoundingClientRect().top); if (t > 0 && t !== tick.bl) { tick.bl = t; root.style.setProperty('--hud-bl-top', t + 'px') } }
  if (playBtn) {
    const a = awake()
    if (playBtn.classList.contains('awake') !== a) playBtn.classList.toggle('awake', a)
  }
  // the menu up again: the prompt is offered there again
  const menuNow = ctx.menuOpen()
  if (menuNow !== ask.menuWas) { ask.menuWas = menuNow; if (menuNow) ask.hideMenu = false }
  drawAsk()
  if (padNote) {
    const has = [...pads].some((g) => g && g.connected)
    if (padNote.hidden !== has) padNote.hidden = has
  }
}

// ---------------------------------------------------------------- the harness and the debug info
// The snapshot's fields (harness/docs/mobile.md)
export function state() {
  const c = gameCanvas()
  const cap = window.__cagCap
  return {
    mobile_kind: device.kind,
    mobile_portrait: portrait(),
    rotate_up: rot.up, rotate_seen: rot.seen, rotate_gain: +rot.gain.toFixed(3),
    fs_mode: mode(), fs_on: api.on(), fs_awake: awake(), fs_toggles: fs.toggles, fs_failed: fs.failed, fs_orient: fs.orient,
    fs_menu_btn: !!menuBtn && !menuBtn.hidden && menuBtn.checkVisibility(),
    fs_play_btn: !!playBtn && !playBtn.hidden && playBtn.checkVisibility({ opacityProperty: true, visibilityProperty: true }),
    pad_note: !!padNote && !padNote.hidden && padNote.checkVisibility(),
    render_auto: window.__cagAutoRatio || 0,
    render_cap: cap ? cap.ratio : 0,
    real_dpr: +(window.__cagRealDpr || device.dpr).toFixed(3),
    canvas_w: c ? c.width : 0, canvas_h: c ? c.height : 0,
    css_w: innerWidth, css_h: innerHeight,
    // device pixels drawn to a CSS pixel across
    render_scale: c && innerWidth ? +(c.width / innerWidth).toFixed(2) : 0,
    fs_overlap: fsOverlap(playBtn),
    // the "Tap for full screen" prompt: shown, why, the HUD boxes it sits on; calls of
    // requestFullscreen and the last one's asker and outcome
    fs_ask: !!askEl && askEl.classList.contains('on') && askEl.checkVisibility(), fs_ask_why: ask.error ? 'refused' : ask.play ? ask.why : '', fs_ask_overlap: fsOverlap(askEl, ['tr', 'bl', 'br', 'radio', 'sub', 'choices', 'prompt']),
    fs_requests: fs.requests, fs_last: fs.lastHow ? fs.lastHow + ':' + fs.lastResult : '',
  }
}
// the HUD's boxes the in-play button (or the prompt) sits on (whether it is faded or not), or "none"
function fsOverlap(el, more = []) {
  if (!el || el.hidden || !el.checkVisibility({ visibilityProperty: true })) return 'none'
  const a = el.getBoundingClientRect()
  const hit = ['job', 'sobj', 'toast', 'banner', 'search', 'work', 'sbook', 'stitle', 'perf', ...more].filter((id) => {
    const e = $(id)
    if (!e || !e.checkVisibility({ opacityProperty: true, visibilityProperty: true })) return false
    const b = e.getBoundingClientRect()
    return b.width > 1 && a.left < b.right - 2 && b.left < a.right - 2 && a.top < b.bottom - 2 && b.top < a.bottom - 2
  })
  return hit.length ? hit.join(',') : 'none'
}
// (for the emulated-phone checks on the page as a player opens it, where there is no snapshot)
window.__mobile = { state }
// what the debug info says of it (beta.js)
export function debugLines() {
  const s = state()
  const real = s.real_dpr
  const scale = s.canvas_w && s.css_w ? s.canvas_w / s.css_w : 0
  const L = [`Device: ${device.kind}${device.touch ? ', touch' : ''}${device.coarse ? ', coarse pointer' : ''}, screen ${screen.width}x${screen.height}, ${s.mobile_portrait ? 'portrait' : 'landscape'}`]
  L.push(`Render scale: ${s.render_auto ? `phone/tablet auto, at most ${s.render_auto} device pixels to a CSS pixel (${(s.render_auto / real).toFixed(2)} of the screen's ${real})` : params.get('dpr') ? `?dpr=${params.get('dpr')}` : 'the default'}; now ${scale ? scale.toFixed(2) : '?'} (canvas ${s.canvas_w}x${s.canvas_h}${scale && real ? `, ${(scale / real).toFixed(2)} of native` : ''})`)
  L.push(`Full screen: ${s.fs_mode === 'api' ? (s.fs_on ? 'on' : 'off') : s.fs_mode === 'ios' ? 'not offered by iOS (Add to Home Screen)' : 'not available'}${s.fs_orient ? `, orientation lock ${s.fs_orient}${fs.orientWhy ? ` (${fs.orientWhy})` : ''}` : ''}${s.fs_failed ? `, last refused: ${s.fs_failed}` : ''}`)
  // why it is not full screen, if it is not: what the browser offers, who asked and what it said
  const dm = ['fullscreen', 'standalone', 'minimal-ui'].find((m) => mq(`(display-mode: ${m})`)) || 'browser'
  let top = true
  try { top = window.top === window } catch (e) { top = false }
  L.push(`Full screen asked: ${fs.requests} time${fs.requests === 1 ? '' : 's'}${fs.lastHow ? `, last by ${fs.lastHow}: ${fs.lastResult}` : ''}; fullscreenEnabled ${document.fullscreenEnabled === undefined ? 'missing' : document.fullscreenEnabled}${document.webkitFullscreenEnabled !== undefined ? `, webkit ${document.webkitFullscreenEnabled}` : ''}; display-mode ${dm}; ${top ? 'top frame' : 'inside a frame'}; prompt ${s.fs_ask ? `up${s.fs_ask_why ? ` (${s.fs_ask_why})` : ''}` : fs.declined ? 'dismissed' : 'down'}, raised ${ask.raised}, tapped ${ask.taps}${fs.padStart ? `; started from the pad (activation ${fs.padStart})` : ''}`)
  return L
}
