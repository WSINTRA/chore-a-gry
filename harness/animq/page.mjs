// The movement-quality harness's recorder in the page (harness/docs/animq.md). The game hands
// the page a snapshot every frame under ?auto=test (`hw.snapshot`); with the probe on (`animq 1`)
// each carries the figures as drawn (`aq`). The recorder sits on that call: every frame it plays
// the next steps of a movement's script and keeps the frame, so the script's keys go down on
// exact frames and every frame is kept, however loaded the machine is.
//
// A script is a list of steps played in order:
//   ['wait', seconds]                  frames of the game (60 a second)
//   ['down'|'up'|'tap', key]           the game's keys by name (hwTest.bits)
//   ['cmd', 'tp -40 -30 0']            a game command
//   ['mouse', dx, dy]                  the mouse, in pixels
//   ['pad', op, ...args]               the stand-in controller (hwTest.pad)
//   ['here', dx, dz, heading]          stands him that far (metres) from where he is, facing `heading`
//   ['lookby', yaw, pitch]             turns the camera by `yaw` (radians) from where it looks, to `pitch`
//   ['mark', name]                     names this frame for the measures
//   ['until', field, op, value, secs]  waits for a snapshot field (at most `secs`); a timeout
//                                      is kept in `timeouts` and the script goes on
// Keys pressed on frame i are read by the game in the same frame, and the pose made from them is
// in frame i + 1's record: `LAG_FRAMES` is that one frame, taken off every latency.

export const LAG_FRAMES = 1

// the snapshot fields kept with every frame, beside `aq`
export const KEEP = ['clock', 'move', 'in_car', 'ragdoll', 'on_trap', 'boarding', 'riding', 'moto_on', 'moto_mount', 'fists', 'speed', 'stamina', 'air_h', 'snap_now', 'blends', 'blend_held', 'story_bed', 'story_control', 'story_inside', 'fov', 'cam_yaw', 'cam_pitch', 'heading']

// Holds the game still whenever no script is being played. The game runs on by itself between
// two scripts (and from its first frame until the recorder is in) for as long as the harness
// takes to come back to it: the time to hand a movement's frames over and measure them, which is
// a number of the game's frames that goes by the machine's load and the build, not by the game.
// A fight left going by one movement was at a different moment when the next began, and
// whoever walks the town had walked a different way (`be-hit` began 26 frames after
// `guard-punch` ended in one run and 33 in the next, and its hands read 0.2 cm off and 3.5).
// So the page's frames (requestAnimationFrame, which drives the game) are kept back from the
// game's first snapshot once it is ready until a script starts, and again from a script's last
// frame until the next: every script begins on the same frame of the game in every run.
//
// `holdFrames` is what runs in the page, before any of its scripts (`w`: its window). It leaves
// `w.__aqHold`: `on` (frames are kept back), `release()` (lets them go, in the order they were
// asked for). A page whose frames are held never answers a wait that looks every frame: wait for
// the game by the clock (`openGame`'s `polling`).
export function holdFrames(w) {
  const raf = w.requestAnimationFrame.bind(w)
  const h = (w.__aqHold = { on: false, begun: false, held: [] })
  const ask = (cb) => raf((t) => { if (h.on) h.held.push(cb); else cb(t) })
  w.requestAnimationFrame = ask
  h.release = () => { h.on = false; for (const cb of h.held.splice(0)) ask(cb) }
  // (the game's first snapshot once it has said it is ready: `main.js` keeps each in `__hwSnap`)
  let snap
  Object.defineProperty(w, '__hwSnap', {
    configurable: true,
    get: () => snap,
    set: (v) => { snap = v; if (!h.begun && w.__hwReady) { h.begun = true; h.on = true } },
  })
}

// has the page hold its frames between scripts (`holdFrames`): call before the game is opened
export async function hold(page) {
  await page.addInitScript(`(${holdFrames})(window)`)
}

// puts the recorder in the page (once)
export async function install(page) {
  await page.evaluate((KEEP) => {
    if (window.__aq) return
    const cmp = (a, op, w) => {
      if (a === undefined) return false
      const v = w === 'true' ? true : w === 'false' ? false : isNaN(Number(w)) ? w : Number(w)
      return op === '==' ? a === v : op === '!=' ? a !== v : op === '>' ? a > v : op === '<' ? a < v : op === '>=' ? a >= v : op === '<=' ? a <= v : String(a).includes(String(v))
    }
    const aq = (window.__aq = { run: null })
    const inner = window.hw.snapshot
    window.hw.snapshot = (s) => {
      inner(s)
      const r = aq.run
      if (!r) return
      const snap = window.__hwSnap || {}
      // this frame's record (the pose of the frame before: see LAG_FRAMES)
      if (snap.aq && typeof snap.aq === 'object') {
        const a = snap.aq
        if (!r.layout) r.layout = a.layout
        const keep = {}
        for (const k of KEEP) if (snap[k] !== undefined) keep[k] = snap[k]
        r.frames.push({ i: r.i, keys: a.keys, dt: a.dt, cam: a.cam, p: a.p, n: a.n, d: a.d, h: a.h, a: a.a, f: a.f, s: keep })
      }
      // the script's steps for this frame
      for (;;) {
        if (r.wait > 0) { r.wait--; break }
        if (r.until) {
          const u = r.until
          if (cmp(snap[u.field], u.op, u.value)) { r.marks[`${u.field}${u.op}${u.value}`] = r.i; r.until = null }
          else if (--u.left <= 0) { r.timeouts.push(`${u.field} ${u.op} ${u.value}`); r.until = null }
          else break
        }
        const st = r.steps[r.at++]
        if (!st) { aq.run = null; if (window.__aqHold) window.__aqHold.on = true; r.done({ layout: r.layout, frames: r.frames, marks: r.marks, timeouts: r.timeouts, length: r.i }); break }
        const [op, ...a] = st
        if (op === 'wait') r.wait = Math.max(0, Math.round(a[0] * 60))
        else if (op === 'down' || op === 'up' || op === 'tap') window.hwTest[op](a[0])
        else if (op === 'cmd') window.hwTest.cmd(a[0])
        else if (op === 'mouse') window.hwTest.mouse(a[0], a[1])
        else if (op === 'pad') window.hwTest.pad(...a)
        else if (op === 'release') { window.hwTest.releaseAll(); try { window.hwTest.pad('release') } catch (e) { /* no pad */ } }
        else if (op === 'here') window.hwTest.cmd(`tp ${(snap.x + a[0]).toFixed(2)} ${(snap.z + a[1]).toFixed(2)} ${a[2]}`)
        else if (op === 'lookby') window.hwTest.cmd(`look ${(snap.cam_yaw + a[0]).toFixed(4)} ${a[1]}`)
        else if (op === 'mark') r.marks[a[0]] = r.i
        else if (op === 'until') r.until = { field: a[0], op: a[1], value: a[2], left: Math.round((a[3] ?? 10) * 60) }
      }
      r.i++
    }
    aq.start = (steps) => new Promise((done) => { aq.run = { steps, at: 0, i: 0, wait: 0, until: null, frames: [], marks: {}, timeouts: [], layout: null, done }; if (window.__aqHold) window.__aqHold.release() })
  }, KEEP)
}

// Plays a script and gives back its frames in the shape `measure.mjs` reads (`f.aq`), with the
// marks (name to frame) and the waits that timed out.
export async function record(page, steps) {
  const r = await page.evaluate((steps) => window.__aq.start(steps), steps)
  const frames = r.frames.map((f) => ({ i: f.i, keys: f.keys, s: f.s, aq: { dt: f.dt, layout: r.layout, cam: f.cam, p: f.p, n: f.n, d: f.d, h: f.h, a: f.a, f: f.f } }))
  return { frames, marks: r.marks, timeouts: r.timeouts, length: r.length }
}
