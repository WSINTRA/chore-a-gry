// The public beta's part of the page (harness/tasks/beta.md): whether this browser can run the
// game, and a page that says so plainly when it cannot (or when the game stops); the build's
// version; "Feedback" (the form: feedback.js) and "Copy debug info"; saving the save to a file and
// loading it back; the credits screen. Nothing here sends anything itself: debug info goes to the
// clipboard, a save to a file the player keeps (the feedback form sends only what the player
// sends, and only to the site's own service). The anonymous stats (telemetry.js, when config.js
// STATS is on and the player has not opted out) hear the errors noted here through `errorTaps`:
// a scrubbed first line of each, with no quoted text, to the site's own server and no one else.
//
// main.js imports it first, so its error log starts before anything else runs. Settings the
// author fills in are in config.js.
import { BETA, FEEDBACK } from './config.js'
import { quality, reloadNeeded } from './quality.js'
import { debugLines as mobileLines } from './mobile.js'
import * as feedback from './feedback.js'

const $ = (id) => document.getElementById(id)
const params = new URLSearchParams(location.search)
const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]))

// ---------------------------------------------------------------- the last few errors
// Kept for the debug info only (never sent): console errors, uncaught errors, rejected promises,
// WebGPU validation errors. A panic of the game's (Rust's "panicked at") brings up the page
// that says the game has stopped, without the stack.
const errors = []
// listeners for the errors as they come (telemetry.js), each called with (kind, text): kind is
// console, panic, error, rejection, gpu or lost; empty while the stats are off
export const errorTaps = []
// listeners for the "can't run it" page's buttons (telemetry.js), each called with what was
// pressed: copy, feedback or reload
export const uxTaps = []
const ux = (what) => { for (const f of uxTaps) { try { f(what) } catch (e) { /* never in the way */ } } }
const tap = (kind, text) => { for (const f of errorTaps) { try { f(kind, String(text)) } catch (e) { /* never in the way */ } } }
const note = (s) => {
  const line = String(s).split('\n').filter((l) => l.trim() && !/^\s+at |^Stack:|^\s*$/.test(l)).slice(0, 3).join(' | ').slice(0, 320)
  errors.push(new Date().toISOString().slice(11, 19) + ' ' + line)
  if (errors.length > 8) errors.shift()
}
const show = (a) => (a && a.message ? a.message : typeof a === 'object' ? (() => { try { return JSON.stringify(a) } catch (e) { return String(a) } })() : String(a))
const consoleError = console.error
console.error = function (...a) {
  try {
    const text = a.map(show).join(' ')
    note(text)
    const panic = /panicked at|RuntimeError: unreachable/.test(text)
    tap(panic ? 'panic' : 'console', text)
    if (panic) stopped('panic', text)
  } catch (e) { /* the log must never break the page */ }
  return consoleError.apply(this, a)
}
addEventListener('error', (e) => { if (e.message || e.error) { note('error: ' + (e.message || show(e.error))); tap('error', e.message || show(e.error)) } })
addEventListener('unhandledrejection', (e) => { note('unhandled: ' + show(e.reason)); tap('rejection', show(e.reason)) })

// ---------------------------------------------------------------- the build's version
// `hw.mjs build` writes pkg-webgpu/version.json ({ beta, hash, date, dirty, built }); a page served
// without a build of its own says "dev".
export const version = { beta: BETA, hash: '', date: '', dirty: false, built: '', text: `Beta ${BETA} · dev` }
const versionReady = fetch('pkg-webgpu/version.json', { cache: 'no-cache' }).then((r) => (r.ok ? r.json() : null)).then((v) => {
  if (!v) return
  Object.assign(version, v)
  version.text = `Beta ${v.beta} · ${v.hash}${v.dirty ? '+' : ''} · ${v.date}`
}).catch(() => {}).finally(() => drawMenu())

// ---------------------------------------------------------------- the browser
// Which browser on which system, from the user agent (for the advice on the "cannot run" page and
// the debug info; a guess, never used to refuse anyone), and the GPU backend that browser uses
// there (WebGPU does not say: Metal on Apple systems, Direct3D 12 on Windows, Vulkan elsewhere).
export function browser() {
  const ua = navigator.userAgent
  const os = /iPhone|iPad|iPod/.test(ua) || (/Macintosh/.test(ua) && navigator.maxTouchPoints > 1) ? (/iPhone|iPod/.test(ua) ? 'iOS' : 'iPadOS')
    : /Android/.test(ua) ? 'Android' : /CrOS/.test(ua) ? 'ChromeOS' : /Windows/.test(ua) ? 'Windows' : /Mac OS X|Macintosh/.test(ua) ? 'macOS' : /Linux/.test(ua) ? 'Linux' : 'an unknown system'
  let m, name = 'an unknown browser', ver = 0
  if ((m = ua.match(/Firefox\/(\d+)/))) { name = 'Firefox'; ver = +m[1] }
  else if ((m = ua.match(/Edg[A-Z]?\/(\d+)/))) { name = 'Edge'; ver = +m[1] }
  else if ((m = ua.match(/OPR\/(\d+)/))) { name = 'Opera'; ver = +m[1] }
  else if ((m = ua.match(/(?:Chrome|CriOS)\/(\d+)/))) { name = 'Chrome'; ver = +m[1] }
  else if ((m = ua.match(/Version\/(\d+(?:\.\d+)?).*Safari/))) { name = 'Safari'; ver = +m[1] }
  const backend = /macOS|iOS|iPadOS/.test(os) ? 'Metal' : os === 'Windows' ? 'Direct3D 12' : /Linux|Android|ChromeOS/.test(os) ? 'Vulkan' : 'unknown'
  return { name, ver, os, backend, ua }
}

// ---------------------------------------------------------------- what the game needs of the GPU
// The game asks WebGPU for everything the adapter has (Bevy's default), so nothing is refused at
// the start, but it then uses more than WebGPU promises every adapter: measured (harness/browsers.mjs
// `probe`, in Chromium and Firefox on the Studio, 2026-11-27; harness/tasks/beta.md) it binds 18
// sampled textures and 6 storage textures to one stage (16 and 4 promised). Its biggest buffer is
// 32 MB since PF3 capped the mesh slabs (it was 459 MB), well inside the 256 MB promised. The rest
// is within the promised minimums, listed so that the debug info shows them. The texture families (BC, ASTC) are not needed:
// without them it downloads PNG copies (`?tex=`). An adapter short of any of these is told so
// before the big download, not after it. Re-measure after a renderer change.
export const NEEDS = {
  features: [],
  limits: {
    maxSampledTexturesPerShaderStage: 18,
    maxStorageTexturesPerShaderStage: 6,
    maxTextureDimension2D: 4096,
    maxTextureDimension3D: 256,
    maxTextureArrayLayers: 256,
    maxBindGroups: 4,
    maxSamplersPerShaderStage: 16,
    maxStorageBuffersPerShaderStage: 8,
    maxUniformBuffersPerShaderStage: 12,
    maxUniformBufferBindingSize: 65536,
    maxStorageBufferBindingSize: 134217728,
    maxBufferSize: 268435456,
    maxVertexBuffers: 8,
    maxColorAttachments: 4,
    maxComputeWorkgroupStorageSize: 16384,
    maxComputeInvocationsPerWorkgroup: 256,
  },
}

// what this browser gave: the adapter the check asked for, and the game's own adapter and device
export const gpu = { has: 'gpu' in navigator && !!navigator.gpu, adapter: null, device: null, game: null, lost: '', checkMs: null }
const LIMIT_KEYS = Object.keys(NEEDS.limits)
// (true while the check below asks for its own adapter, so that it is not taken for the game's)
let checking = false
const describe = (a) => {
  if (!a) return null
  const i = a.info || {}
  const limits = {}
  for (const k of LIMIT_KEYS) limits[k] = a.limits ? a.limits[k] : undefined
  return { vendor: i.vendor || '', architecture: i.architecture || '', device: i.device || '', description: i.description || '', fallback: !!(a.isFallbackAdapter || i.isFallbackAdapter), features: a.features ? [...a.features].sort() : [], limits }
}
// The game's adapter and device as Bevy makes them, and the device being lost (a driver reset, the
// GPU process stopping): watched by wrapping the two calls, which costs nothing per frame.
if (gpu.has && window.GPU && window.GPUAdapter) {
  const ra = GPU.prototype.requestAdapter
  GPU.prototype.requestAdapter = async function (...a) {
    const ad = await ra.apply(this, a)
    if (ad && !checking) gpu.game = describe(ad)
    return ad
  }
  const rd = GPUAdapter.prototype.requestDevice
  GPUAdapter.prototype.requestDevice = async function (...a) {
    const d = await rd.apply(this, a)
    if (d && !checking) {
      gpu.device = { features: d.features ? [...d.features].length : 0 }
      d.addEventListener && d.addEventListener('uncapturederror', (e) => { note('WebGPU: ' + (e.error && e.error.message || e)); tap('gpu', e.error && e.error.message || e) })
      if (d.lost) d.lost.then((info) => { gpu.lost = `${info.reason || 'unknown'}: ${info.message || ''}`; if (info.reason !== 'destroyed') { tap('lost', gpu.lost); stopped('lost', gpu.lost) } })
    }
    return d
  }
}

const within = (p, ms) => Promise.race([p, new Promise((_, no) => setTimeout(() => no(new Error(`no answer in ${ms / 1000} s`)), ms))])
// Whether this browser can run the game: resolves null when it can, else what is wrong
// ({ why: 'nogpu' | 'noadapter' | 'short', sub, ms, detail }: `sub` how, for the stats: `missing`
// (no navigator.gpu), `null` (requestAdapter gave none), `threw`, `timeout` (no answer in 15 s),
// `short`, `sim` (pretended); `ms` how long requestAdapter took, also kept in `gpu.checkMs`).
// `?unsupported=nogpu|noadapter|short|panic` shows the page as if it were so (to look at it, in
// any browser).
export async function preflight() {
  const sim = params.get('unsupported')
  if (sim === 'panic') { setTimeout(() => console.error('panicked at src/lib.rs:1:1:\na pretend panic (?unsupported=panic)'), 1500); return null }
  if (sim === 'nogpu') return { why: 'nogpu', sub: 'sim' }
  if (!gpu.has) return { why: 'nogpu', sub: 'missing' }
  let adapter = null
  checking = true
  const t0 = performance.now()
  const took = () => (gpu.checkMs = Math.round(performance.now() - t0))
  try { adapter = await within(navigator.gpu.requestAdapter({ powerPreference: 'high-performance' }), 15000) } catch (e) { const timeout = /no answer in/.test(show(e)); return { why: 'noadapter', sub: timeout ? 'timeout' : 'threw', ms: took(), detail: show(e) } } finally { checking = false }
  took()
  if (sim === 'noadapter') return { why: 'noadapter', sub: 'sim', ms: gpu.checkMs }
  if (!adapter) return { why: 'noadapter', sub: 'null', ms: gpu.checkMs }
  gpu.adapter = describe(adapter)
  const short = []
  for (const f of NEEDS.features) if (!adapter.features.has(f)) short.push(`the feature ${f}`)
  for (const [k, v] of Object.entries(NEEDS.limits)) if (!(adapter.limits[k] >= v)) short.push(`${k} ${adapter.limits[k]} (needs ${v})`)
  if (sim === 'short') short.push('maxStorageTexturesPerShaderStage 4 (needs 6) [pretend: ?unsupported=short]')
  return short.length ? { why: 'short', sub: sim === 'short' ? 'sim' : 'short', ms: gpu.checkMs, detail: short.join(', ') } : null
}

// ---------------------------------------------------------------- the "cannot run it" page
// Which browsers run it, kept here to be kept up to date (sources and dates: harness/tasks/beta.md).
const BROWSERS = [
  ['Chrome or Edge', 'Windows, macOS, ChromeOS (version 113 or later)'],
  ['Firefox', 'Windows (141 or later) and Macs with Apple silicon (147 or later)'],
  ['Safari', '26, on macOS 26 Tahoe'],
  ['On a phone or tablet', 'Chrome on Android 12 or later, Safari on iOS or iPadOS 26, with a controller (touch controls aren’t ready yet)'],
]
// what to try in this browser
function advice(b) {
  if (b.name === 'Firefox') {
    if (b.os === 'Linux') return 'Firefox has no WebGPU on Linux yet. Chrome on Linux has it for newer Intel and NVIDIA graphics.'
    if (b.os === 'Android') return 'Firefox for Android has no WebGPU yet: try Chrome (Android 12 or later), with a controller. Or play it on a computer.'
    if (b.os === 'macOS') return b.ver && b.ver < 147 ?
      'Update Firefox: version 147 or later has WebGPU on Macs with Apple silicon. On an Intel Mac, Firefox has none yet: use Chrome, Edge or Safari 26.' :
      'Firefox has WebGPU on Macs with Apple silicon, but not yet on Intel Macs: there, use Chrome, Edge or Safari 26. If this Mac has Apple silicon, check that hardware acceleration is on (Firefox Settings, General, Performance) and look at about:support, "WebGPU".'
    if (b.os === 'Windows') return b.ver && b.ver < 141 ?
      'Update Firefox: version 141 or later has WebGPU on Windows.' :
      'Check that hardware acceleration is on (Firefox Settings, General, Performance), and look at about:support, "WebGPU": your graphics driver may be on its block list. Updating the graphics driver often helps.'
  }
  if (b.name === 'Safari') return b.os === 'macOS' ? 'Safari has WebGPU from Safari 26 on macOS 26 Tahoe. On an older macOS, use Chrome, Edge or Firefox.' : 'Safari has WebGPU from iOS and iPadOS 26: update the system, and play with a controller. Or play it on a computer.'
  if (/Chrome|Edge|Opera/.test(b.name)) {
    if (b.os === 'Linux') return 'Chrome on Linux turns WebGPU on only for some graphics (newer Intel, and NVIDIA on Wayland). Elsewhere it is behind chrome://flags, "Unsafe WebGPU Support", at your own risk.'
    if (b.os === 'iOS' || b.os === 'iPadOS') return 'On an iPhone or iPad every browser draws as Safari does: WebGPU needs iOS or iPadOS 26. Or play it on a computer.'
    if (b.os === 'Android') return 'Chrome on Android has WebGPU from Android 12 on most recent phones: update Chrome, and check chrome://gpu. You’ll need a controller (touch controls aren’t ready yet). Or play it on a computer.'
    return `Update ${b.name}, and check that hardware acceleration is on (Settings, System). ${b.name === 'Edge' ? 'edge://gpu' : 'chrome://gpu'} says whether WebGPU is working.`
  }
  return 'Try an up-to-date Chrome, Edge or Firefox.'
}
const WHY = {
  nogpu: ['This browser can’t run Chore-A-Gry', 'The game is drawn with WebGPU, and this browser doesn’t have it (or has it switched off).'],
  noadapter: ['No graphics card for the game', 'This browser has WebGPU, but it offered the game no graphics card. Hardware acceleration may be off, or your graphics driver may be on the browser’s block list.'],
  short: ['Your graphics card is a little short', 'WebGPU is working, but your graphics card can’t do everything the game asks of it'],
  panic: ['The game has stopped', 'Something went wrong inside the game and it can’t go on. Reloading the page usually gets it going again; your progress is saved as you go.'],
  load: ['The game didn’t load', 'Part of the game failed to download or to start. Check your connection and reload the page.'],
  lost: ['The graphics stopped', 'The browser lost the graphics card (its driver may have restarted). Reload the page to carry on; your progress is saved as you go.'],
}
let stoppedOnce = false
// The page that says what is wrong: over everything, in the title screen's colours, with which
// browsers to use, what to try in this one, and the debug info and feedback (no stack trace).
export function unsupported(r) {
  if (stoppedOnce) return
  stoppedOnce = true
  if (r.detail) note(`${r.why}: ${r.detail}`)
  const b = browser()
  const [title, what] = WHY[r.why] || WHY.panic
  const running = r.why === 'panic' || r.why === 'lost' || r.why === 'load'
  const page = document.createElement('div')
  page.id = 'unsup'
  page.setAttribute('role', 'alertdialog')
  page.setAttribute('aria-labelledby', 'unsup-h')
  page.innerHTML = `<div class="ucol">
    <h1 class="logo"><span class="mast">Chore-A-Gry</span><span class="strap">Skelby &middot; the late nineties</span></h1>
    <h2 id="unsup-h">${esc(title)}</h2>
    <p class="what">${esc(what)}${r.why === 'short' && r.detail ? `: <span class="detail">${esc(r.detail)}</span>.` : ''}</p>
    ${running ? '<p><button type="button" class="ubtn" data-do="reload">Reload the page</button></p>' : `
    <p class="try"><b>You’re using ${esc(b.name)}${b.ver ? ' ' + b.ver : ''} on ${esc(b.os)}.</b> ${esc(advice(b))}</p>
    <h3>Browsers that run it</h3>
    <ul class="ubrowsers">${BROWSERS.map(([n, w]) => `<li><b>${esc(n)}</b> ${esc(w)}</li>`).join('')}</ul>
    <p class="small">It needs a keyboard and mouse or a controller, and a computer from the last few years: a Mac with Apple silicon, or a PC with a graphics card or recent built-in graphics. A recent phone can run it, with a controller.</p>`}
    <p class="uhelp">Still stuck? <button type="button" class="ulink" data-do="feedback">Send feedback</button> (it can say which browser and graphics card you have), or <button type="button" class="ulink" data-do="copy">copy debug info</button> to paste where you like.</p>
    <p class="small uver">${esc(version.text)}</p>
  </div>`
  document.body.append(page)
  // (the version may come in after the page is up: the check does not wait for it)
  versionReady.then(() => { page.querySelector('.uver').textContent = version.text })
  hookFeedback(page.querySelector('[data-do=feedback]'))
  page.querySelector('[data-do=feedback]').addEventListener('click', () => ux('feedback'))
  page.querySelector('[data-do=copy]').addEventListener('click', (e) => { ux('copy'); copyDebug(e.currentTarget) })
  const rl = page.querySelector('[data-do=reload]')
  if (rl) rl.addEventListener('click', () => { ux('reload'); location.reload() })
  const menu = $('menu')
  if (menu) menu.style.display = 'none'
  if (document.pointerLockElement) document.exitPointerLock()
  window.__hwUnsupported = r.why
}
// the game stopped (a panic, the device lost): before it was ready or while playing
function stopped(why, detail) { unsupported({ why, detail: String(detail).split('\n').slice(0, 2).join(' ') }) }

// ---------------------------------------------------------------- feedback
// The form over the page (feedback.js), from the menu's row and the "cannot run" page.
function hookFeedback(a) {
  if (!a || a.dataset.hooked) return
  a.dataset.hooked = '1'
  if (FEEDBACK) a.addEventListener('click', (e) => { e.preventDefault(); e.stopPropagation(); feedback.open() })
  else {
    a.classList.add('unset')
    a.title = 'The feedback service is not set yet (executor-wasm/config.js, FEEDBACK)'
    a.addEventListener('click', (e) => { e.preventDefault(); e.stopPropagation() })
  }
}

// ---------------------------------------------------------------- debug info
// Plain text for the player to paste into their feedback: what build, what browser and GPU,
// the settings, the screen, the frame times (if the frame-time overlay has been up), where he is
// and how far the story has got, and the last few errors. Copied to the clipboard, never sent.
let saveKey = ''
export function debugText() {
  const b = browser()
  const L = []
  const g = gpu.game || gpu.adapter
  L.push('Chore-A-Gry debug info (copied to your clipboard only; nothing was sent)')
  L.push(`Version: ${version.text}${version.built ? ` (built ${version.built})` : ''}`)
  L.push(`Time: ${new Date().toISOString()}`)
  L.push(`Browser: ${b.name}${b.ver ? ' ' + b.ver : ''} on ${b.os}`)
  L.push(`User agent: ${b.ua}`)
  L.push(`WebGPU: ${gpu.has ? 'yes' : 'no'}${window.__hwUnsupported ? ` (stopped: ${window.__hwUnsupported})` : ''}${gpu.lost ? ` (device lost: ${gpu.lost})` : ''}`)
  if (g) {
    L.push(`GPU adapter: ${[g.vendor, g.architecture, g.device, g.description].filter(Boolean).join(' / ') || '(the browser does not say)'}${g.fallback ? ' (software fallback)' : ''}`)
    L.push(`Backend: ${b.backend} (the browser's, from the system)`)
    L.push(`Features: ${g.features.join(' ') || 'none'}`)
    L.push(`Limits: ${Object.entries(g.limits).map(([k, v]) => `${k.replace(/^max/, '')} ${v}`).join(', ')}`)
  } else L.push('GPU adapter: none')
  L.push(`Quality: ${quality.level} (${{ address: 'from the address', saved: 'chosen before', default: 'the default', phone: 'the default on a phone', menu: 'chosen in the menu' }[quality.from]}${quality.boot !== quality.level ? `; the page started on ${quality.boot}${reloadNeeded() ? ', water and wet roads still as that until reloaded' : ''}` : ''})${['tex', 'dpr', 'mpix'].filter((k) => params.get(k)).map((k) => `, ${k}=${params.get(k)}`).join('')}`)
  L.push(`Screen: window ${innerWidth}x${innerHeight}, screen ${screen.width}x${screen.height}, pixel ratio ${devicePixelRatio}${window.__cagRealDpr && window.__cagRealDpr !== devicePixelRatio ? ` (the screen's own ${window.__cagRealDpr}, capped for the game)` : ''}`)
  // the device, the render scale, full screen (mobile.js)
  for (const l of mobileLines()) L.push(l)
  const pd = window.__padDebug && window.__padDebug()
  if (pd) L.push(`Pad: ${pd.id} (mapping ${pd.mapping || 'none'}, set up ${pd.remap ? 'yes' : 'no'})`)
  const perf = window.hwTest && window.hwTest.perfStats && window.hwTest.perfStats()
  if (perf) L.push(`Frames (the overlay, ${perf.frames} frames): mean ${perf.mean} fps, 1% low ${perf.low} fps, worst of the last 10 s ${perf.worst10} ms, over 50 ms ${perf.over50}, over 100 ms ${perf.over100}${perf.hitches.length ? `; last hitches: ${perf.hitches.join('; ')}` : ''}`)
  else L.push('Frames: not counted (press the key left of 1, ` or §, to put the frame-time overlay up, play a minute, then copy this again)')
  const h = window.__hwState
  if (h) L.push(`Where: ${h.district || '?'}${h.street ? ', ' + h.street : ''} at (${Math.round(h.x)}, ${Math.round(h.z)})${h.in_car ? ', in a vehicle' : ''}`)
  else L.push('Where: not playing yet')
  const save = readSave()
  const sc = /(?:^|;)sc=([^;]*)/.exec(save), sd = /(?:^|;)sd=([^;]*)/.exec(save)
  const obj = ($('sobj') && $('sobj').textContent) || '', job = ($('job') && $('job').style.display !== 'none' && $('job').querySelector('h3').textContent) || ''
  L.push(`Story: scene ${sc && sc[1] ? sc[1] : '(none running)'}; ${sd && sd[1] ? sd[1].split('|').length : 0} scenes done${obj ? `; on screen: "${obj}"` : ''}${job ? `; job: ${job}` : ''}`)
  L.push(`Save: ${save ? save.length + ' characters' : 'none'}${saveNote ? ` (${saveNote})` : ''}`)
  // (the developer's menu, dev.js: off for every player)
  L.push(`Dev: ${window.__devOn ? 'on' : 'off'}`)
  L.push(`Errors (last ${errors.length}):${errors.length ? '\n  ' + errors.join('\n  ') : ' none'}`)
  return L.join('\n')
}
async function copyDebug(btn) {
  const text = debugText()
  let ok = false
  try { await navigator.clipboard.writeText(text); ok = true } catch (e) { /* not allowed here: shown to copy by hand */ }
  if (ok) {
    const was = btn.textContent
    btn.textContent = 'Copied'
    setTimeout(() => { btn.textContent = was }, 2000)
  } else panel('Debug info', `<p>Your browser would not let the page copy it: select it all and copy it (Ctrl+C, or Cmd+C on a Mac).</p><textarea readonly rows="16">${esc(text)}</textarea>`, (p) => { const t = p.querySelector('textarea'); t.focus(); t.select() })
}
window.__beta = { debugText, version, gpu, preflight, browser, NEEDS }

// ---------------------------------------------------------------- saves
// The save is one string in localStorage (main.js SAVE_KEY; its parts: core/src/jobs.rs
// `save_string`, story/director.rs `State::save`, gang.rs `extra_save`). The core reads what it
// can of any string and ignores the rest, so a broken one would start a game neither fresh nor
// saved: it is checked here first. Not a save: kept aside (SAVE_KEY + '-unreadable') and the
// game starts fresh, with a note on the title screen.
const NUMERIC = new Set(['cash', 'rep', 'done', 'own', 'up', 'kit', 'gk', 'bw', 'bl', 'pm', 'bk', 'bg', 'fd'])
export function checkSave(s) {
  if (typeof s !== 'string') return 'not text'
  if (s.length > 200000) return 'far too long'
  if (!s.startsWith('v1;')) return 'it does not start as a save does'
  if (/[\u0000-\u0008\u000b-\u001f\u007f]/.test(s)) return 'it has stray characters in it'
  for (const kv of s.slice(3).split(';')) {
    if (!kv) continue
    const i = kv.indexOf('=')
    const k = kv.slice(0, i)
    if (i < 1 || !/^[a-z]{1,8}$/.test(k)) return `a part of it ("${kv.slice(0, 20)}") is not a setting`
    if (NUMERIC.has(k) && !/^-?\d+(\.\d+)?$/.test(kv.slice(i + 1))) return `"${k}" is not a number`
  }
  return null
}
let saveNote = ''
const readSave = () => { try { return localStorage.getItem(saveKey) || '' } catch (e) { return '' } }
// what main.js's `hw.load` hands the game
export function loadSave(key) {
  saveKey = key
  const s = readSave()
  if (!s) return ''
  const bad = checkSave(s)
  if (!bad) return s
  try { localStorage.setItem(key + '-unreadable', s); localStorage.removeItem(key) } catch (e) { /* private mode */ }
  saveNote = `the saved game could not be read (${bad}), so this is a fresh start; the old one is kept aside`
  note('save: ' + saveNote)
  drawMenu()
  return ''
}
const saveGet = (s, k) => (new RegExp(`(?:^|;)${k}=([^;]*)`).exec(s) || [])[1] || ''
const summary = (s) => {
  const get = (k) => saveGet(s, k)
  const done = get('sd') ? get('sd').split('|').length : 0
  return `£${Number(get('cash') || 0).toLocaleString()}, ${get('done') || 0} jobs done, ${done} story scene${done === 1 ? '' : 's'} done`
}
// How far a save has got, as numbers (for the stats' `play`): story scenes done, jobs done, rep;
// null with no readable save
export function saveDepth() {
  const s = readSave()
  if (!s || checkSave(s)) return null
  const get = (k) => saveGet(s, k)
  return { scenes: get('sd') ? get('sd').split('|').length : 0, jobs: Number(get('done')) || 0, rep: Number(get('rep')) || 0 }
}
// Where a save is in the story, in words: the scene's title and the stage's objective
// (`sx=`, story/director.rs `Director::save_note`), "" for a save from before it or out of a scene
const whereIn = (s) => { const [t, o] = saveGet(s, 'sx').split('|'); return t ? (o ? `${t}: ${o}` : t) : '' }

// ---------------------------------------------------------------- the title screen knows the save
// With a save (a readable one), the title's button says CONTINUE, and a line under it says what
// the save is (where in the story, the money, the jobs and scenes done) beside a small "New game"
// that wipes it, as "Reset saved progress" does (first-ten.md FT4). Without one, as before.
export function hasSave(key) { if (key) saveKey = key; const s = readSave(); return !!s && !checkSave(s) }
export function saveLine(key, newGame) {
  if (key) saveKey = key
  const box = $('saveline')
  if (!box) return
  const s = readSave()
  if (!s || checkSave(s)) { box.style.display = 'none'; return }
  const w = whereIn(s)
  box.innerHTML = `<span class="sl-what">${esc(w ? 'Continue: ' + w : 'Continue your game')} <span class="sl-sum">(${esc(summary(s))})</span></span> <button id="newgame" type="button" title="Wipe the saved game and start again from the prison gate">New game</button>`
  box.style.display = 'block'
  box.querySelector('#newgame').addEventListener('click', (e) => { e.stopPropagation(); newGame() })
}
function exportSave() {
  const s = readSave()
  if (!s) return panel('Export save', '<p>Nothing is saved yet: play a little first.</p>')
  const day = new Date().toISOString().slice(0, 10)
  const text = `Chore-A-Gry save\n${version.text}\n${new Date().toISOString()}\n${s}\n`
  const a = document.createElement('a')
  a.href = URL.createObjectURL(new Blob([text], { type: 'text/plain' }))
  a.download = `chore-a-gry-save-${day}.txt`
  document.body.append(a); a.click(); a.remove()
  setTimeout(() => URL.revokeObjectURL(a.href), 5000)
}
// a file of exportSave's (or a bare save string): checked, summed up, confirmed, then the page is
// reloaded on it (the running game must not save over it first)
function importSave() {
  const input = document.createElement('input')
  input.type = 'file'
  input.accept = '.txt,text/plain'
  input.addEventListener('change', async () => {
    const f = input.files && input.files[0]
    if (!f) return
    if (f.size > 300000) return panel('Import save', '<p>That file is far too big to be a save.</p>')
    const text = await f.text()
    const line = text.split(/\r?\n/).map((l) => l.trim()).find((l) => l.startsWith('v1;')) || text.trim()
    const bad = checkSave(line)
    if (bad) return panel('Import save', `<p>That file isn’t a Chore-A-Gry save: ${esc(bad)}. Nothing was changed.</p>`)
    const now = readSave()
    const ask = now ? `Replace your saved game (${summary(now)}) with the one in the file (${summary(line)})? Your current one can't be got back, unless you export it first.` : `Load the saved game in the file (${summary(line)})?`
    if (!confirm(ask)) return
    if (window.hw) window.hw.save = () => {}
    try {
      if (now) localStorage.setItem(saveKey + '-before-import', now)
      localStorage.setItem(saveKey, line)
    } catch (e) { return panel('Import save', '<p>This browser would not store it (a private window?). Nothing was changed.</p>') }
    location.reload()
  })
  input.click()
}
window.__beta.checkSave = checkSave

// ---------------------------------------------------------------- a panel over the menu
// The credits, debug info to copy by hand, a message: one at a time, closed with Esc, the button
// or a click outside it.
function panel(title, html, then) {
  closePanel()
  const p = document.createElement('div')
  p.id = 'bpanel'
  p.innerHTML = `<div class="bbox" role="dialog" aria-label="${esc(title)}"><h2>${esc(title)}</h2>${html}<p><button type="button" class="ubtn" data-do="close">Close</button></p></div>`
  p.addEventListener('click', (e) => { e.stopPropagation(); if (e.target === p || e.target.dataset.do === 'close') closePanel() })
  document.body.append(p)
  p.querySelector('[data-do=close]').focus()
  if (then) then(p)
}
function closePanel() { const p = $('bpanel'); if (p) p.remove() }
addEventListener('keydown', (e) => { if (e.key === 'Escape' && $('bpanel')) { e.stopPropagation(); closePanel() } }, true)

// The credits: the people whose work is in the game (game/assets/CREDITS.txt, shipped beside it,
// is the one list) and the licences of the code it is built with (assets/THIRD-PARTY.txt).
async function credits() {
  panel('Credits', `<pre class="cred">Loading…</pre><p><a href="assets/THIRD-PARTY.txt" target="_blank" rel="noopener">The software’s licences (THIRD-PARTY.txt)</a> &nbsp;·&nbsp; <a href="assets/CREDITS.txt" target="_blank" rel="noopener">These credits as a file</a></p><p class="small">${esc(version.text)}</p>`)
  let text = ''
  try { const r = await fetch('assets/CREDITS.txt', { cache: 'no-cache' }); if (r.ok) text = await r.text() } catch (e) { /* offline */ }
  const pre = document.querySelector('#bpanel pre')
  if (!pre) return
  // (the file's paragraphs are wrapped for a text editor: joined again here, so that the panel
  // wraps them at its own width; indented lines stay lines)
  if (text) text = text.replace(/\r\n/g, '\n').replace(/([^\n])\n(?!\n| )/g, '$1 ')
  pre.innerHTML = text ? esc(text).replace(/https?:\/\/[^\s)]+/g, (u) => `<a href="${u}" target="_blank" rel="noopener">${u}</a>`) : 'The credits could not be loaded.'
}

// ---------------------------------------------------------------- the title screen and the pause menu
// Under the controls: the version, Feedback, Copy debug info, the credits, and the save to a
// file and back (index.html #beta); a note when a broken save was put aside.
function drawMenu() {
  const box = $('beta')
  if (!box) return
  if (!box.dataset.made) {
    box.dataset.made = '1'
    box.innerHTML = `<p class="brow"><button id="bfeedback" type="button" data-do="feedback" title="Tell us what you think, or report a bug">Feedback</button> <button id="bcopy" type="button" data-do="copy">Copy debug info</button> <button id="bcredits" type="button" data-do="credits">Credits</button> <button id="bexport" type="button" data-do="export" title="Download your saved game as a small text file">Export save</button> <button id="bimport" type="button" data-do="import" title="Load a saved game from a file you exported">Import save</button></p><p class="bnote"></p><p class="bver"></p>`
    box.addEventListener('click', (e) => {
      e.stopPropagation()
      const d = e.target.dataset && e.target.dataset.do
      if (d === 'copy') copyDebug(e.target)
      else if (d === 'credits') credits()
      else if (d === 'export') exportSave()
      else if (d === 'import') importSave()
    })
    // the old credits link opens the screen in place of the bare file
    for (const a of document.querySelectorAll('#menu .credits a')) a.addEventListener('click', (e) => { e.preventDefault(); e.stopPropagation(); credits() })
  }
  hookFeedback(box.querySelector('[data-do=feedback]'))
  box.querySelector('.bver').textContent = version.text
  const n = box.querySelector('.bnote')
  n.textContent = saveNote ? 'Your ' + saveNote.replace(/^the /, '') + '.' : ''
  n.style.display = saveNote ? 'block' : 'none'
}
if (document.readyState === 'loading') addEventListener('DOMContentLoaded', drawMenu)
else drawMenu()

// ---------------------------------------------------------------- the first steps
// A new game (nothing saved) opens on a cut scene; the first time the player has him after it
// (the HUD up and not in a scene's letterbox), one line of the keys (or the pad's) is shown at the foot of the
// screen until he moves, or for 15 s. Not under the harness (?auto), where it would be in shots.
// (F is not in it: the trap teaches it when it is wanted, and the rest are told the first time
// they are needed: core/src/firsts.rs)
let firstDone = false
function firstSteps() {
  if (firstDone || params.get('auto')) return
  const hud = $('hud')
  if (!hud) return
  firstDone = true
  const look = setInterval(() => {
    if (hud.style.display !== 'block' || hud.classList.contains('cine') || !(document.pointerLockElement || document.body.classList.contains('pad'))) return
    clearInterval(look)
    const tip = document.createElement('div')
    tip.id = 'firsttip'
    tip.innerHTML = '<span class="k-only"><kbd>W A S D</kbd> walk &nbsp; <kbd>Mouse</kbd> look &nbsp; <kbd>Esc</kbd> pause and the controls</span>' +
      '<span class="p-only"><kbd>Left stick</kbd> walk &nbsp; <kbd>Right stick</kbd> look &nbsp; <kbd>Menu</kbd> pause and the controls</span>'
    document.body.append(tip)
    const t0 = performance.now()
    const done = () => { tip.classList.add('out'); setTimeout(() => tip.remove(), 800); removeEventListener('keydown', moved, true); clearTimeout(timer) }
    const moved = (e) => { if (/^Key[WASD]$|^Arrow/.test(e.code) && performance.now() - t0 > 2500) done() }
    addEventListener('keydown', moved, true)
    const timer = setTimeout(done, 15000)
  }, 500)
}
export function freshGame() { if (!readSave()) firstSteps() }
export { versionReady }
