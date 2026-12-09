// Chromium for the game: launched with WebGPU on, the page opened under ?auto=test and waited for,
// its errors reported, and its frames filmed by the DevTools screencast.
import fs from 'node:fs'
import path from 'node:path'

// headed: a window; uncapped: draw as fast as it can (to measure a frame); autoplay: sound
// without a click (filming with the takes); swiftshader: allow the software fallback.
// (Playwright is loaded here, not before: a runner's report-only modes work without it.)
// `browser`: 'chromium' (the default), or Playwright's own 'firefox' (WebGPU switched on by its
// prefs; `npx playwright install firefox` once) or 'webkit', to see the game in them (HW_BROWSER).
export async function launch({ headed = false, uncapped = false, autoplay = false, swiftshader = true, args = [], channel, browser = process.env.HW_BROWSER || 'chromium' } = {}) {
  if (browser === 'firefox') {
    const { firefox } = await import('playwright')
    return firefox.launch({ headless: !headed, firefoxUserPrefs: { 'dom.webgpu.enabled': true, 'gfx.webgpu.ignore-blocklist': true, ...(autoplay ? { 'media.autoplay.default': 0 } : {}) } })
  }
  if (browser === 'webkit') { const { webkit } = await import('playwright'); return webkit.launch({ headless: !headed }) }
  if (browser !== 'chromium') throw new Error(`--browser ${browser}: chromium, firefox or webkit`)
  const { chromium } = await import('playwright')
  return chromium.launch({
    headless: !headed,
    ...(channel ? { channel } : {}),
    args: ['--use-angle=metal', '--enable-gpu', '--ignore-gpu-blocklist', ...(swiftshader ? ['--enable-unsafe-swiftshader'] : []), ...(autoplay ? ['--autoplay-policy=no-user-gesture-required'] : []), '--enable-unsafe-webgpu', '--enable-features=WebGPU', ...args, ...(uncapped ? ['--disable-frame-rate-limit', '--disable-gpu-vsync'] : [])],
  })
}

// the game is up: main.js has a running game and its first snapshot (`polling`: how often to
// look, in ms; by default every frame of the page, which never comes where the page's frames
// are held: animq/page.mjs `hold`)
export const waitReady = (page, timeout = 180000, polling = 'raf') => page.waitForFunction(() => window.__hwReady && window.__hwSnap, null, { timeout, polling })

// opens the game on `page` (`query`: more of the address, `quality=low&..`); resolves the
// seconds it took to be ready
export async function openGame(page, base, { query = '', timeout = 180000, polling = 'raf' } = {}) {
  const t0 = Date.now()
  await page.goto(`${base}/?auto=test${query ? '&' + query : ''}`)
  await waitReady(page, timeout, polling)
  return (Date.now() - t0) / 1000
}

// the page's errors: a console error or a panic (not the audio's or the registry's usual noise),
// and an uncaught exception. (Not the browser's own network line for a beacon the stats server
// refused, "Failed to load resource" on /api/beacon: the page cannot keep the browser from
// writing it, and its telemetry.js logs nothing itself; scenario `telemetry-down`.)
const beaconRefused = (m) => /^Failed to load resource/.test(m.text()) && /\/api\/beacon$/.test((m.location() || {}).url || '')
export function onErrors(page, consoleError, pageError) {
  page.on('console', (m) => { const t = m.text(); if ((m.type() === 'error' || /panicked|RuntimeError/.test(t)) && !/AudioContext|resources\.registry/.test(t) && !beaconRefused(m)) consoleError(t) })
  page.on('pageerror', (e) => pageError(String(e)))
}

// Every painted frame of `page`, with the wall time it was painted at, as a jpeg in `dir`
// (f<n>.jpg, `pad` digits): `frames` is [{ wall, file }], `file` the full path, or the name in
// `dir` with `names: true`. start() and stop() the screencast; done() once the files are written.
export async function screencast(page, dir, { width, height, quality = 85, pad = 6, names = false } = {}) {
  const frames = [], writes = []
  let stopped = false // a frame can still arrive after stop(): kept, it is written after the files are gone
  const cdp = await page.context().newCDPSession(page)
  cdp.on('Page.screencastFrame', ({ data, metadata, sessionId }) => {
    if (stopped) return
    cdp.send('Page.screencastFrameAck', { sessionId }).catch(() => {})
    const now = Date.now()
    const ts = metadata && metadata.timestamp && Math.abs(metadata.timestamp * 1000 - now) < 5000 ? metadata.timestamp * 1000 : now
    const name = `f${String(frames.length).padStart(pad, '0')}.jpg`
    const file = path.join(dir, name)
    frames.push({ wall: ts, file: names ? name : file })
    writes.push(fs.promises.writeFile(file, Buffer.from(data, 'base64')))
  })
  return {
    frames,
    start: () => cdp.send('Page.startScreencast', { format: 'jpeg', quality, maxWidth: width, maxHeight: height, everyNthFrame: 1 }),
    stop: () => { stopped = true; return cdp.send('Page.stopScreencast').catch(() => {}) },
    done: () => Promise.all(writes),
  }
}
