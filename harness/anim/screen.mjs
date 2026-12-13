// The animation audit's screen layer (harness/docs/anim.md): a few actions played on the real
// client, every frame stepped by hand and screenshotted at the gameplay camera, and what the
// picture does measured: how much the figure's part of the picture changes from frame to frame,
// how even that is, and the spikes (a pop on screen). The figure's box on the picture comes from
// the movement-quality probe's figures (`animq 1`, harness/docs/animq.md) projected through the
// probe's camera. Writes a contact sheet per check (`<check>.png`) beside the report.
import fs from 'node:fs'
import path from 'node:path'
import { decode, encode, blank, paste, rect, grey } from './png.mjs'

// The game held, and let go a frame at a time (`step`). Holding the page's animation frames is not
// enough: the client's loop is not driven by them, and the game ran 3 to 17 frames between two
// screenshots. So the gate is the page's own pause, `hw.active` (what a menu or a lost pointer
// does: the world is not stepped and the game clock stands): each frame decides once, at its
// start (its first `hw.cmd`), whether it is one of those asked for. Counted by the game clock
// (`hw.clock`, called once a frame).
function gate(w) {
  const hw = w.hw
  const g = (w.__anGate = { budget: Infinity, start: false, live: true, clock: 0, ran: 0 })
  const cmd = hw.cmd, active = hw.active, clock = hw.clock
  hw.cmd = () => { g.start = true; return cmd() }
  hw.active = () => {
    if (g.start) { g.start = false; g.live = g.budget > 0; if (g.live && g.budget !== Infinity) g.budget-- }
    return g.live && active()
  }
  hw.clock = (t) => { if (t !== g.clock) g.ran++; g.clock = t; return clock(t) }
  // n frames run; resolves once the last has been drawn (two animation frames after it)
  g.step = (n) => new Promise((done) => {
    const want = g.ran + n
    g.budget = n
    const f = () => (g.ran >= want ? w.requestAnimationFrame(() => w.requestAnimationFrame(() => done(g.ran))) : setTimeout(f, 1))
    f()
  })
}

const KEYS = { w: 'w', s: 's', a: 'a', d: 'd', shift: 'shift', space: 'space', f: 'f', fire: 'fire', alt: 'alt' }

// The screen checks: setup (commands and keys, run free), then `frames` frames captured, with
// keys and commands at given frames of the capture.
export const SCREEN = [
  { name: 'screen.moto.mount.left', setup: [['cmd', 'time 7.5'], ['cmd', 'moto put -695 -40 0 1'], ['cmd', 'moto at -1.4 0.2'], ['wait', 60]], frames: 84, at: { 2: [['tap', 'f']] } },
  { name: 'screen.moto.turn.left', setup: [['cmd', 'time 7.5'], ['cmd', 'tp -672 25 3.1416'], ['cmd', 'moto ride 0'], ['wait', 40], ['down', 'w'], ['wait', 150]], frames: 72, at: { 4: [['down', 'a']] } },
  { name: 'screen.scooter.turn.left', setup: [['cmd', 'tp 160 -1010 0'], ['cmd', 'goto open 20'], ['cmd', 'look 0 0.28'], ['wait', 30], ['cmd', 'scooter ride'], ['wait', 40], ['down', 'w'], ['wait', 240]], frames: 84, at: { 4: [['down', 'a']] } },
  { name: 'screen.foot.run.stop', setup: [['cmd', 'tp 205 -230 0'], ['cmd', 'look 0 0.28'], ['wait', 80], ['down', 'w'], ['wait', 150]], frames: 72, at: { 6: [['up', 'w']] } },
  { name: 'screen.fight.punch.jab', setup: [['cmd', 'tp -40 -30 0'], ['cmd', 'look 0 0.28'], ['wait', 60], ['cmd', 'box spar brawler 1'], ['wait', 20], ['cmd', 'box lock'], ['cmd', 'box foe near 12 1.2'], ['wait', 80]], frames: 48, at: { 3: [['down', 'fire']], 9: [['up', 'fire']] } },
  { name: 'screen.car.hatch.get_in', setup: [['cmd', 'time 12'], ['cmd', 'goto open 16'], ['wait', 30], ['cmd', 'spawn hatch'], ['wait', 30], ['cmd', 'goto round 0'], ['wait', 60]], frames: 96, at: { 2: [['tap', 'f']] } },
]

const W = 960, H = 540

async function act(page, steps) {
  for (const [op, a] of steps) {
    if (op === 'cmd') await page.evaluate((c) => window.hwTest.cmd(c), a)
    else if (op === 'down' || op === 'up' || op === 'tap') await page.evaluate(([o, k]) => window.hwTest[o](k), [op, KEYS[a] || a])
    // (the HUD hidden, as the scenarios' `hud off` step: a prompt coming up over him is no pop of his)
    else if (op === 'hud') await page.evaluate((on) => { document.getElementById('hud').style.visibility = on ? 'visible' : 'hidden' }, a === 'on')
    else if (op === 'wait') await page.evaluate((n) => window.__anGate.step(n), a)
  }
}

// the figure's points in the world from the probe's numbers (`aq.p`: 7 of the simulation, then
// the figure as `aq.layout` names it)
function figurePoints(aq) {
  if (!aq || typeof aq !== 'object' || !aq.p) return null
  const at = {}
  let i = 7
  for (const f of aq.layout.split(' ')) { const [n, c] = f.split(':'); at[n] = i; i += Number(c) }
  const v = aq.p
  const root = [v[at.root], v[at.root + 1], v[at.root + 2]], q = [v[at.root_q], v[at.root_q + 1], v[at.root_q + 2], v[at.root_q + 3]], s = v[at.scale]
  const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
  const rot = (p) => { // q * p (q = i j k w): p + w t + v x t, t = 2 v x p
    const u = [q[0], q[1], q[2]], t = cross(u, p).map((x) => 2 * x), c = cross(u, t)
    return [p[0] + q[3] * t[0] + c[0], p[1] + q[3] * t[1] + c[1], p[2] + q[3] * t[2] + c[2]]
  }
  const names = ['pelvis', 'chest', 'neck', 'shoulder_l', 'elbow_l', 'wrist_l', 'knee_l', 'ankle_l', 'toe_l', 'heel_l', 'shoulder_r', 'elbow_r', 'wrist_r', 'knee_r', 'ankle_r', 'toe_r', 'heel_r']
  const pts = names.map((n) => { const l = [v[at[n]] * s, v[at[n] + 1] * s, v[at[n] + 2] * s], r = rot(l); return [root[0] + r[0], root[1] + r[1], root[2] + r[2]] })
  const neck = pts[2]
  pts.push([neck[0], neck[1] + 0.3 * s, neck[2]]) // the top of the head
  return pts
}

// a point on the W by H picture from the probe's camera (`aq.cam`: place, target, fov)
function project(cam, p) {
  const [cx, cy, cz, tx, ty, tz, fov] = cam
  let f = [tx - cx, ty - cy, tz - cz]; const fl = Math.hypot(...f); f = f.map((x) => x / fl)
  let r = [-f[2], 0, f[0]]; const rl = Math.hypot(...r); r = r.map((x) => x / rl) // f x up
  const u = [r[1] * f[2] - r[2] * f[1], r[2] * f[0] - r[0] * f[2], r[0] * f[1] - r[1] * f[0]]
  const d = [p[0] - cx, p[1] - cy, p[2] - cz], z = d[0] * f[0] + d[1] * f[1] + d[2] * f[2]
  if (z < 0.05) return null
  const t = Math.tan(fov / 2)
  return [W / 2 + (H / 2) * (d[0] * r[0] + d[1] * r[1] + d[2] * r[2]) / (z * t), H / 2 - (H / 2) * (d[0] * u[0] + d[1] * u[1] + d[2] * u[2]) / (z * t)]
}

const median = (a) => { const s = [...a].sort((x, y) => x - y); return s.length ? s[Math.floor(s.length / 2)] : 0 }
const rms = (a) => Math.sqrt(a.reduce((s, x) => s + x * x, 0) / Math.max(1, a.length))

// Plays the screen checks on `browser` (the game served at `base`), writes the contact sheets to
// `dir`, and gives back measure lines as the pose layer's: { check, name, value, unit, better, at }
export async function screenLayer(browser, base, dir, only, openGame) {
  const out = []
  const list = SCREEN.filter((c) => only(c.name))
  for (const c of list) {
    const page = await browser.newPage({ viewport: { width: W, height: H } })
    const errors = []
    page.on('pageerror', (e) => errors.push(String(e)))
    await openGame(page, base, { query: 'quality=high', timeout: 240000, polling: 100 })
    // (the game held from here: everything below is on exact frames)
    await page.evaluate(`(${gate})(window); window.__anGate.budget = 0`)
    await act(page, [['hud', 'off'], ['cmd', 'dev noheat 1'], ['cmd', 'dev god 1'], ['cmd', 'time 11'], ['wait', 30], ...c.setup, ['cmd', 'animq 1'], ['wait', 2]])
    const shots = [], boxes = [], clocks = []
    for (let k = 0; k < c.frames; k++) {
      if (c.at[k]) await act(page, c.at[k])
      await page.evaluate(() => window.__anGate.step(1))
      const png = await page.screenshot({ type: 'png' })
      const [aq, clock] = await page.evaluate(() => [window.__hwSnap && window.__hwSnap.aq, window.hwTest.clock()])
      clocks.push(clock)
      shots.push(decode(png))
      const pts = figurePoints(aq), cam = aq && aq.cam
      const px = pts && cam ? pts.map((p) => project(cam, p)).filter(Boolean) : []
      boxes.push(px.length ? [Math.min(...px.map((p) => p[0])), Math.min(...px.map((p) => p[1])), Math.max(...px.map((p) => p[0])), Math.max(...px.map((p) => p[1]))] : null)
    }
    await page.close()
    // per frame: the mean change of grey level inside the figure's box (the union of this
    // frame's and the last's, 10% larger) and over the whole picture
    const g = shots.map((s) => grey(s))
    const fig = [], all = [], heights = []
    for (let k = 1; k < g.length; k++) {
      let sa = 0
      for (let i = 0; i < g[k].length; i++) sa += Math.abs(g[k][i] - g[k - 1][i])
      all.push(sa / g[k].length)
      const a = boxes[k], b = boxes[k - 1]
      if (!a || !b) continue
      const pad = 0.1 * Math.max(a[3] - a[1], 8)
      const x0 = Math.max(0, Math.floor(Math.min(a[0], b[0]) - pad)), y0 = Math.max(0, Math.floor(Math.min(a[1], b[1]) - pad))
      const x1 = Math.min(W - 1, Math.ceil(Math.max(a[2], b[2]) + pad)), y1 = Math.min(H - 1, Math.ceil(Math.max(a[3], b[3]) + pad))
      if (x1 <= x0 || y1 <= y0) continue
      let s = 0, n = 0
      for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) { const i = y * W + x; s += Math.abs(g[k][i] - g[k - 1][i]); n++ }
      fig.push({ k, d: s / n })
      heights.push(a[3] - a[1])
    }
    const fd = fig.map((x) => x.d)
    const peak = fig.reduce((m, x) => (x.d > m.d ? x : m), { k: -1, d: 0 })
    const second = fd.slice(1).map((x, i) => x - fd[i])
    const allPeak = all.reduce((m, x, i) => (x > m[0] ? [x, i + 1] : m), [0, 0])
    const push = (name, value, unit, better, at = '') => out.push({ check: c.name, name, value, unit, better, at })
    push('driven', fd.length > c.frames / 2 && !errors.length ? 1 : 0, '', 'higher', errors[0] || `${fd.length} frames with the figure`)
    // (each captured frame should be one game frame, 1/60 s: a frame that took more or none
    // would make the picture's change mean nothing)
    const dts = clocks.slice(1).map((t, i) => (typeof t === 'number' && typeof clocks[i] === 'number' ? t - clocks[i] : NaN))
    const odd = dts.filter((d) => !(Math.abs(d - 1 / 60) < 0.002)).length
    push('frames_off_step', odd, '', 'lower', dts.length ? `dt ${Math.min(...dts).toFixed(4)}..${Math.max(...dts).toFixed(4)} s` : 'no clock')
    if (fd.length > 3) {
      push('fig_change_mean', fd.reduce((a, b) => a + b, 0) / fd.length, 'grey', 'near')
      push('fig_pop_ratio', peak.d / Math.max(1e-3, median(fd)), 'x', 'lower', `f${peak.k}`)
      push('fig_unevenness', rms(second) / Math.max(1e-3, median(fd)), 'x', 'lower')
      push('frame_pop_ratio', allPeak[0] / Math.max(1e-3, median(all)), 'x', 'lower', `f${allPeak[1]}`)
      push('fig_height_px', median(heights), 'px', 'near')
    }
    // the contact sheet: every third frame, the figure's box drawn, with a strip of the change
    const step = 3, cols = 6, tw = 240, th = 135, n = Math.ceil(shots.length / step), rows = Math.ceil(n / cols)
    const sheet = blank(cols * tw, rows * th + 60)
    for (let i = 0; i < n; i++) {
      const k = i * step, x = (i % cols) * tw, y = Math.floor(i / cols) * th
      paste(sheet, shots[k], x, y, tw - 2, th - 2)
      const b = boxes[k]
      if (b) rect(sheet, x + b[0] * tw / W, y + b[1] * th / H, x + b[2] * tw / W, y + b[3] * th / H, [255, 200, 0])
    }
    // (the strip: the figure's change each frame, as bars, the peak red)
    const most = Math.max(1e-3, ...fd)
    for (const { k, d } of fig) {
      const x = Math.floor((k / shots.length) * sheet.width), hgt = Math.round((d / most) * 56)
      for (let yy = 0; yy < hgt; yy++) for (let xx = x; xx < Math.min(sheet.width, x + Math.max(2, Math.floor(sheet.width / shots.length) - 1)); xx++) sheet.data.set(k === peak.k ? [230, 60, 60] : [120, 200, 120], ((sheet.height - 2 - yy) * sheet.width + xx) * 3)
    }
    fs.writeFileSync(path.join(dir, `${c.name}.png`), encode(sheet))
    console.log(`  ${c.name.padEnd(28)} ${fd.length} frames, pop ratio ${(peak.d / Math.max(1e-3, median(fd))).toFixed(2)} at f${peak.k}`)
  }
  return out
}
