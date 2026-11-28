#!/usr/bin/env node
// The game on phones and tablets, emulated (Playwright's device emulation in Chromium: the screen,
// the pixel ratio, touch and the user agent), and on a desktop for comparison: the title screen,
// the HUD in play, a conversation's choices, a work board, the pause menu, the full-screen button
// on and off, full screen by a tap on PLAY and by the "Tap for full screen" prompt after the pad
// started the game (which must not ask for it), and the turn-sideways screen, with checks (executor-wasm/mobile.js;
// harness/docs/mobile.md; scenario `mobile` checks the same at 915x412 under hw.mjs).
//
//   node phones.mjs [--only pixel7,desktop] -> out/phones/<device>/NN-<label>.png, report.json,
//                                             out/phones/contact.png (every shot, a row a device)
//
// The phones' HUD is shot under ?auto=test (the game held still, the harness's layout demo:
// harness/README.md `layout`); the title screen and its full-screen button on the page as a
// player opens it. Exit 1 if a check fails or the page logs an error.
import fs from 'node:fs'
import path from 'node:path'
import { HARNESS, needBuild, serve } from './lib/serve.mjs'
import { launch, onErrors, waitReady } from './lib/browser.mjs'
import { game } from './lib/snap.mjs'
import { options } from './lib/args.mjs'

const { flag } = options()
const only = (flag('only', '') || '').split(',').filter(Boolean)
const { devices } = await import('playwright')
const ANDROID_UA = (model) => `Mozilla/5.0 (Linux; Android 15; ${model}) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0.0.0 Mobile Safari/537.36`
const phone = (viewport, screen, dpr, ua) => ({ viewport, screen, deviceScaleFactor: dpr, isMobile: true, hasTouch: true, userAgent: ua })
const strip = ({ defaultBrowserType, ...d }) => d
// [name, context options, what it is, a script before the page's]
// (iOS has no Fullscreen API for an element: the iPhone's is taken away, as Safari's is missing)
const NO_FULLSCREEN = () => {
  for (const k of ['fullscreenEnabled', 'webkitFullscreenEnabled']) Object.defineProperty(Document.prototype, k, { get: () => false, configurable: true })
}
const DEVICES = [
  ['pixel7', phone({ width: 915, height: 412 }, { width: 915, height: 412 }, 2.625, ANDROID_UA('Pixel 7')), 'Pixel 7, landscape, full screen (915x412, 20:9)'],
  ['pixel7-bars', strip(devices['Pixel 7 landscape']), 'Pixel 7, landscape, with the browser’s bars (863x360)'],
  ['pixel7-portrait', strip(devices['Pixel 7']), 'Pixel 7, upright (412x839)'],
  ['iphone15', strip(devices['iPhone 15 landscape']), 'iPhone 15, landscape in Safari (734x343)', NO_FULLSCREEN],
  ['xperia-21x9', phone({ width: 960, height: 411 }, { width: 960, height: 411 }, 4, ANDROID_UA('XQ-DQ54')), 'a 21:9 phone, landscape (960x411)'],
  ['ipad-mini', strip(devices['iPad Mini landscape']), 'iPad Mini, landscape (1024x768), a small tablet'],
  ['desktop', { viewport: { width: 1280, height: 720 }, deviceScaleFactor: 1 }, 'a desktop window, 16:9 (1280x720)'],
].filter(([n]) => !only.length || only.includes(n))

needBuild()
const OUT = path.join(HARNESS, 'out', 'phones')
fs.rmSync(OUT, { recursive: true, force: true })
const { server, base } = await serve({ music: 'none', mounts: { '/__out/': path.join(HARNESS, 'out') } })
const browser = await launch()
let failed = false
const all = []

for (const [name, opts, what, init] of DEVICES) {
  console.log(`== ${name}: ${what}`)
  const dir = path.join(OUT, name)
  fs.mkdirSync(dir, { recursive: true })
  const report = { device: name, what, checks: [], shots: [], console: [] }
  const check = (label, ok, detail = '') => { report.checks.push({ label, ok, detail }); if (!ok) failed = true; console.log(`  ${ok ? 'ok  ' : 'FAIL'} ${label}${detail !== '' ? ' (' + String(detail).slice(0, 220) + ')' : ''}`) }
  let n = 0
  const shot = async (page, label) => { const file = `${String(++n).padStart(2, '0')}-${label}.png`; await page.screenshot({ path: path.join(dir, file) }); report.shots.push(file); all.push({ device: name, file }) }
  const open = async (query) => {
    const ctx = await browser.newContext(opts)
    if (init) await ctx.addInitScript(init)
    const page = await ctx.newPage()
    onErrors(page, (t) => report.console.push(t.slice(0, 300)), (e) => report.console.push('PAGEERROR ' + e.slice(0, 300)))
    await page.goto(`${base}/${query}`)
    return { ctx, page }
  }
  const st = (page) => page.evaluate(() => window.hwTest.snapshot() || {})
  const portraitDevice = opts.viewport.height > opts.viewport.width
  const handheld = name !== 'desktop'

  // ---- the title screen, as a player opens it
  {
    const { ctx, page } = await open('')
    await page.waitForFunction(() => /CLICK TO PLAY|PLAY|FAILED|WEBGPU/.test(document.getElementById('go').textContent), null, { timeout: 240000 })
    await page.waitForTimeout(600)
    const m = await page.evaluate(() => ({ kind: document.body.classList.contains('phone') ? 'phone' : document.body.classList.contains('handheld') ? 'tablet' : 'desktop', btn: !!document.getElementById('fsmenu') && document.getElementById('fsmenu').checkVisibility(), note: !!document.getElementById('padnote') && document.getElementById('padnote').checkVisibility(), auto: window.__cagAutoRatio || 0, dbg: window.__beta.debugText() }))
    fs.writeFileSync(path.join(dir, 'debug-title.txt'), m.dbg)
    check('device kind', handheld ? m.kind !== 'desktop' : m.kind === 'desktop', m.kind)
    check('full-screen button on the title', m.btn)
    check(handheld ? 'no controller: the note under PLAY' : 'no controller note on a desktop', m.note === handheld)
    check('the render scale: auto on a high-ratio handheld only', handheld && opts.deviceScaleFactor > 1.3 ? m.auto === 1.3 : m.auto === 0, m.auto)
    check('debug info has the device, render scale and full screen', /Device: /.test(m.dbg) && /Render scale: /.test(m.dbg) && /Full screen: /.test(m.dbg), (m.dbg.match(/Render scale: .*/) || [''])[0])
    if (handheld && name !== 'ipad-mini') check('a phone starts on the low preset', /Quality: low \(the default on a phone\)/.test(m.dbg), (m.dbg.match(/Quality: .*/) || [''])[0])
    else check('a desktop or tablet starts on high', /Quality: high \(the default\)/.test(m.dbg), (m.dbg.match(/Quality: .*/) || [''])[0])
    await shot(page, 'title')
    // a pad connects: the note goes
    if (handheld) {
      await page.evaluate(() => window.hwTest.pad('connect'))
      await page.waitForTimeout(300)
      check('a controller connected: the note goes', !(await page.evaluate(() => document.getElementById('padnote').checkVisibility())))
    }
    // the full-screen button: on, then off
    const fsMode = await page.evaluate(() => window.__beta && document.getElementById('fsmenu').title)
    if (init === NO_FULLSCREEN) {
      await page.click('#fsmenu')
      await page.waitForTimeout(400)
      const t = await page.evaluate(() => document.getElementById('fsnote') && document.getElementById('fsnote').classList.contains('on') ? document.getElementById('fsnote').textContent : '')
      check('iOS: the button says Add to Home Screen', /Add to Home Screen/.test(t), t.slice(0, 80))
      await shot(page, 'title-ios-fullscreen-note')
    } else {
      await page.click('#fsmenu')
      await page.waitForTimeout(700)
      const on = await page.evaluate(() => [!!document.fullscreenElement && document.fullscreenElement === document.documentElement, document.getElementById('fsmenu').dataset.on, document.getElementById('menu').style.display !== 'none'])
      check('the button puts the whole page full screen, the menu still up (not a click to play)', on[0] && on[1] === 'true' && on[2], JSON.stringify(on) + ' ' + fsMode)
      await shot(page, 'title-fullscreen')
      await page.click('#fsmenu')
      await page.waitForTimeout(700)
      check('and back', await page.evaluate(() => !document.fullscreenElement && document.getElementById('fsmenu').dataset.on === 'false'))
      // Alt+Enter, the keyboard's way
      await page.keyboard.press('Alt+Enter')
      await page.waitForTimeout(700)
      check('Alt+Enter: full screen', await page.evaluate(() => !!document.fullscreenElement && document.getElementById('menu').style.display !== 'none'))
      await page.keyboard.press('Alt+Enter')
      await page.waitForTimeout(700)
      check('Alt+Enter again: back', await page.evaluate(() => !document.fullscreenElement))
    }
    // the pad's order on the title: up from PLAY is the button
    await page.evaluate(() => window.hwTest.pad('connect'))
    await page.evaluate(() => window.hwTest.pad('tap', 'up'))
    await page.waitForTimeout(250)
    const focus = (await st(page)).pad_focus
    check('pad: up from PLAY reaches the full-screen button', focus === 'fsmenu', focus)
    await shot(page, 'title-pad-focus')
    await ctx.close()
  }

  // ---- full screen where the player may hold only a controller (a phone or tablet with the
  // Fullscreen API): a tap on PLAY carries it; the pad's A cannot and must not ask, but raises
  // the prompt, whose tap does it; left by the browser's own way, the prompt comes back; a
  // refusal is said on it and in the debug info
  if (handheld && init !== NO_FULLSCREEN && !portraitDevice) {
    // every call of requestFullscreen, and whether it was on the root element
    const SPY = () => {
      window.__fsCalls = []
      const real = Element.prototype.requestFullscreen
      Element.prototype.requestFullscreen = function (...a) { window.__fsCalls.push(this === document.documentElement ? 'root' : this.id || this.tagName); return window.__fsRefuse ? Promise.reject(new TypeError(window.__fsRefuse)) : real.apply(this, a) }
    }
    const ready = (page) => page.waitForFunction(() => /^(CLICK TO )?PLAY$/.test(document.getElementById('go').textContent), null, { timeout: 240000 })
    const inPlay = (page) => page.waitForFunction(() => document.getElementById('menu').style.display === 'none', null, { timeout: 60000 })
    const ms = (page) => page.evaluate(() => ({ ...window.__mobile.state(), calls: window.__fsCalls.join(','), root: document.fullscreenElement === document.documentElement, text: document.getElementById('fsask').innerText.replace(/\s+/g, ' ').trim() }))
    const size = (page, sel) => page.evaluate((q) => { const r = document.querySelector(q).getBoundingClientRect(); return [Math.round(r.width), Math.round(r.height)] }, sel)
    {
      const { ctx, page } = await open('')
      await ctx.addInitScript(SPY)
      await page.reload()
      await ready(page)
      const t = await ms(page)
      check('the title, not full screen: the prompt is offered, nothing asked yet', t.fs_ask && t.calls === '' && /Tap for full screen/.test(t.text), JSON.stringify({ ask: t.fs_ask, calls: t.calls, text: t.text }))
      await shot(page, 'title-prompt')
      await page.tap('#go', { force: true })
      await inPlay(page)
      await page.waitForTimeout(500)
      const p = await ms(page)
      check('PLAY tapped: full screen by that tap, on the root element, no prompt left', p.calls === 'root' && p.root && p.fs_on && !p.fs_ask && p.fs_last === 'play:ok', JSON.stringify({ calls: p.calls, root: p.root, on: p.fs_on, ask: p.fs_ask, last: p.fs_last, orient: p.fs_orient }))
      await ctx.close()
    }
    {
      const { ctx, page } = await open('')
      await ctx.addInitScript(SPY)
      await page.reload()
      await ready(page)
      await page.evaluate(() => window.hwTest.pad('connect'))
      await page.evaluate(() => window.hwTest.pad('tap', 'a'))
      await inPlay(page)
      await page.waitForTimeout(500)
      const a = await ms(page)
      check('the pad’s A starts the game and does not ask for full screen', a.calls === '' && !a.fs_on && a.pad_note === false, JSON.stringify({ calls: a.calls, on: a.fs_on }))
      const big = await size(page, '#fsask .go')
      check('and the prompt is up in play: large, on nothing, why it is there', a.fs_ask && a.fs_ask_why === 'pad' && a.fs_ask_overlap === 'none' && big[0] >= 200 && big[1] >= 56 && /Tap for full screen/.test(a.text), JSON.stringify({ ask: a.fs_ask, why: a.fs_ask_why, overlap: a.fs_ask_overlap, size: big, text: a.text }))
      await shot(page, 'play-prompt')
      await page.waitForTimeout(4000)
      check('it stays (no fading)', (await ms(page)).fs_ask)
      // the browser refuses: said on the prompt and in the debug info, and it stays
      await page.evaluate(() => { window.__fsRefuse = 'Permissions check failed' })
      await page.tap('#fsask .go')
      await page.waitForTimeout(400)
      const r = await ms(page)
      const dbg = await page.evaluate(() => window.__beta.debugText())
      check('a refusal is shown on the prompt and recorded for Copy debug info', r.fs_ask && r.fs_ask_why === 'refused' && /refused: TypeError: Permissions check failed/.test(r.text) && /last by prompt: refused/.test(dbg) && /last refused: TypeError: Permissions check failed/.test(dbg), JSON.stringify({ why: r.fs_ask_why, text: r.text, dbg: (dbg.match(/Full screen asked.*/) || [''])[0] }))
      await shot(page, 'play-prompt-refused')
      fs.writeFileSync(path.join(dir, 'debug-refused.txt'), dbg)
      // one tap on it: full screen, the root element, the prompt gone
      await page.evaluate(() => { window.__fsRefuse = ''; window.__fsCalls = [] })
      await page.tap('#fsask .go')
      await page.waitForTimeout(700)
      const b = await ms(page)
      check('a tap on the prompt: full screen, on the root element, the prompt gone', b.calls === 'root' && b.root && b.fs_on && !b.fs_ask && b.fs_last === 'prompt:ok', JSON.stringify({ calls: b.calls, root: b.root, ask: b.fs_ask, last: b.fs_last }))
      // left by the browser's own way (Back, a notification): offered again, once
      await page.evaluate(() => document.exitFullscreen())
      await page.waitForTimeout(700)
      const l = await ms(page)
      check('full screen left by the browser: the prompt again', !l.fs_on && l.fs_ask && l.fs_ask_why === 'left', JSON.stringify({ on: l.fs_on, ask: l.fs_ask, why: l.fs_ask_why }))
      await page.tap('#fsask .no')
      await page.waitForTimeout(300)
      check('dismissed: gone, and the game plays on', !(await ms(page)).fs_ask)
      // the pause menu offers it again
      await page.evaluate(() => window.hwTest.pad('tap', 'start'))
      await page.waitForTimeout(500)
      const m = await ms(page)
      check('the pause menu offers it again', m.fs_ask && m.menu_open !== false, JSON.stringify({ ask: m.fs_ask }))
      await shot(page, 'pause-prompt')
      await ctx.close()
    }
  }

  // ---- in play (the harness's game: held still, the HUD's layout demo)
  {
    const { ctx, page } = await open('?auto=test')
    await waitReady(page, 240000)
    const g = game(page)
    const cmd = (c) => g.cmd(c)
    if (portraitDevice) {
      // upright in play: the turn-sideways screen, the game held
      await page.waitForTimeout(800)
      const s = await st(page)
      const c0 = await g.clock()
      await page.waitForTimeout(800)
      const c1 = await g.clock()
      check('upright in play: turn your phone sideways', s.rotate_up === true, JSON.stringify({ rotate_up: s.rotate_up, kind: s.mobile_kind }))
      check('and the game is held', c1 - c0 < 0.02, `clock ran ${(c1 - c0).toFixed(3)} s in 0.8 s`)
      await shot(page, 'rotate')
      // the pause menu may be read upright
      await page.evaluate(() => { const m = document.getElementById('menu'); m.classList.add('pause'); m.style.display = 'flex'; document.getElementById('go').textContent = 'CLICK TO RESUME' })
      await page.waitForTimeout(300)
      check('the pause menu may be read upright', !(await st(page)).rotate_up)
      await shot(page, 'pause-upright')
      // turned: the game goes on
      await page.evaluate(() => { document.getElementById('menu').style.display = 'none' })
      await page.setViewportSize({ width: opts.viewport.height, height: opts.viewport.width })
      await page.waitForTimeout(600)
      await g.wait(0.5)
      check('turned sideways: the screen goes, the game runs', !(await st(page)).rotate_up)
      await shot(page, 'turned')
    } else {
      await cmd('time 12')
      await g.wait(1.5)
      const s0 = await st(page)
      if (handheld) check('render scale on the phone', s0.render_scale >= 0.9 && s0.render_scale <= 1.35, `canvas ${s0.canvas_w}x${s0.canvas_h} for ${s0.css_w}x${s0.css_h} CSS px: ${s0.render_scale} (cap ${s0.render_cap}, quality ${s0.quality})`)
      else check('render scale on a desktop as before (1 at ratio 1)', s0.render_scale === 1, s0.render_scale)
      await shot(page, 'play')
      // the button in play: up on a touch, gone after 3 s
      await page.mouse.click(Math.round(opts.viewport.width / 2), Math.round(opts.viewport.height / 2))
      await page.waitForTimeout(300)
      const a = await st(page)
      check('in play: the button shows on a touch or a click', a.fs_awake && a.fs_play_btn, JSON.stringify({ awake: a.fs_awake, shown: a.fs_play_btn }))
      check('in play: the button sits on nothing', a.fs_overlap === 'none', a.fs_overlap)
      await shot(page, 'play-button-awake')
      await page.waitForTimeout(3600)
      check('in play: it fades after 3 s', !(await st(page)).fs_awake)
      for (const m of ['play', 'talk', 'cut']) {
        await g.call('layout', m)
        await page.waitForTimeout(200)
        await g.wait(0.3)
        const s = await st(page)
        check(`layout ${m}: no HUD box on another`, s.hud_overlap === 'none', s.hud_overlap)
        if (m !== 'cut') check(`layout ${m}: the button sits on nothing`, s.fs_overlap === 'none', s.fs_overlap)
        await shot(page, `layout-${m}`)
      }
      await g.call('layout', 'off')
      // a work board's list
      await cmd('job board camp')
      await g.until((s) => s.at_board === true, 6)
      await g.wait(1.5)
      const b = await st(page)
      const work = await page.evaluate(() => { const w = document.getElementById('work').getBoundingClientRect(); return { t: Math.round(w.top), b: Math.round(w.bottom), h: innerHeight, scroll: document.getElementById('work').scrollHeight > document.getElementById('work').clientHeight + 2 } })
      check('the work board: on the screen, no box on another', b.hud_overlap === 'none' && work.t >= 0 && work.b <= work.h, JSON.stringify({ ...work, overlap: b.hud_overlap }))
      await shot(page, 'board')
      await cmd('tp -72.7 16 0')
      // the perf overlay over play
      await g.call('perf', true)
      await page.mouse.click(10, 10)
      await g.wait(0.5)
      const p = await st(page)
      const perf = await page.evaluate(() => { const r = document.getElementById('perf').getBoundingClientRect(); const hit = ['bl', 'tr', 'br', 'job'].filter((id) => { const e = document.getElementById(id); if (!e || !e.checkVisibility()) return false; const b = e.getBoundingClientRect(); return r.left < b.right && b.left < r.right && r.top < b.bottom && b.top < r.bottom }); return { hit: hit.join(',') || 'none', in: r.top >= 0 && r.bottom <= innerHeight && r.left >= 0 && r.right <= innerWidth } })
      check('the frame-time overlay: on the screen, clear of the corner blocks', perf.in && perf.hit === 'none' && p.fs_overlap === 'none', JSON.stringify(perf))
      await shot(page, 'perf')
      await g.call('perf', false)
      // the pause menu, over the game
      await page.evaluate(() => { const m = document.getElementById('menu'); m.classList.add('pause'); m.style.display = 'flex'; document.getElementById('go').textContent = 'CLICK TO RESUME' })
      await page.waitForTimeout(400)
      await shot(page, 'pause')
      await page.evaluate(() => { document.getElementById('menu').style.display = 'none' })
      // a phone turned upright in play
      if (handheld) {
        await page.setViewportSize({ width: opts.viewport.height, height: opts.viewport.width })
        await page.waitForTimeout(600)
        const r = await st(page)
        check('turned upright in play: turn your phone sideways', r.rotate_up === true)
        await shot(page, 'rotate')
        await page.setViewportSize(opts.viewport)
        await page.waitForTimeout(600)
        await g.wait(0.3)
        const r2 = await st(page)
        check('turned back: the game goes on, the clock held while upright', !r2.rotate_up && r2.rotate_seen === 1 && r2.rotate_gain < 0.05, JSON.stringify({ seen: r2.rotate_seen, gain: r2.rotate_gain }))
      }
    }
    fs.writeFileSync(path.join(dir, 'debug-playing.txt'), await page.evaluate(() => window.__beta.debugText()))
    await ctx.close()
  }
  if (report.console.length) { failed = true; for (const c of report.console) console.log('  ! ' + c) }
  fs.writeFileSync(path.join(dir, 'report.json'), JSON.stringify(report, null, 2))
}

// every shot on one sheet, a row a device
{
  const rows = DEVICES.map(([name, , what]) => `<h2>${name}: ${what}</h2><div class="row">${all.filter((s) => s.device === name).map((s) => `<figure><img src="/__out/phones/${name}/${s.file}"><figcaption>${s.file}</figcaption></figure>`).join('')}</div>`).join('')
  fs.writeFileSync(path.join(OUT, 'contact.html'), `<!doctype html><style>body{margin:0;background:#111;color:#eee;font:14px sans-serif}h2{margin:10px 8px 4px;font-size:15px}.row{display:flex;flex-wrap:wrap;gap:6px;padding:0 6px}figure{margin:0;position:relative}img{height:200px;display:block}figcaption{position:absolute;left:4px;top:2px;font:bold 12px monospace;color:#fff;text-shadow:0 0 3px #000,0 0 3px #000}</style>${rows}`)
  const sheet = await browser.newPage({ viewport: { width: 1900, height: 1000 } })
  await sheet.goto(`${base}/__out/phones/contact.html`, { waitUntil: 'load' })
  await sheet.screenshot({ path: path.join(OUT, 'contact.png'), fullPage: true })
  await sheet.close()
}
await browser.close()
server.close()
console.log(`${failed ? 'FAILED' : 'ok'} -> ${OUT}`)
process.exit(failed ? 1 : 0)
