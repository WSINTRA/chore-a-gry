// Injected into the page before the game loads (drive.mjs, page.addInitScript): a record of every
// displayed frame, to find the hitches of a fast drive. It wraps the browser's objects, not the game.
//   - per presented frame (from one getCurrentTexture to the next): when it started, the time to
//     the next, and the time spent in requestAnimationFrame callbacks (the wasm frame and the page's),
//   - what was asked of the GPU in it: pipelines and shader modules made (a first sight of a
//     material), buffers and textures made, bytes written to them (new meshes, uniforms),
//   - the snapshot's position and loaded cells (`?auto=test&step=real` publishes it 4 times a second),
//   - the route: given one, the player's car is put along it at a set speed before each frame
//     (`cartp lane`), so every run drives the same road at the same speed.
// window.__trace.start() / stop() / take(); __trace.mark() spins 25 ms to line the page's clock
// up with the CPU profile's.
(() => {
  const now = () => performance.now()
  const zero = () => ({ pipes: 0, shaders: 0, bufs: 0, bufKB: 0, texs: 0, texKB: 0, upKB: 0, groups: 0 })
  const tr = (window.__trace = { on: false, frames: [], c: zero(), route: null, t0: 0 })
  let cur = null // the frame being recorded: { t: when it was presented, busy, s }
  let push = true // the route's next command is owed (once a presented frame)
  // a frame ends when the game asks for the next canvas texture (one a presented frame)
  const present = () => {
    const t = now()
    if (cur && tr.on) {
      const s = window.__hwSnap || {}
      const c = tr.c
      tr.frames.push({ t: Math.round(cur.t * 100) / 100, next: Math.round((t - cur.t) * 100) / 100, busy: Math.round(cur.busy * 100) / 100, pipes: c.pipes, shaders: c.shaders, bufs: c.bufs, bufKB: Math.round(c.bufKB), texs: c.texs, texKB: Math.round(c.texKB), upKB: Math.round(c.upKB), groups: c.groups, x: s.x, z: s.z, cells: s.cells, heap: performance.memory ? Math.round(performance.memory.usedJSHeapSize / 1048576) : null, s: cur.s })
    }
    tr.c = zero()
    cur = { t, busy: 0, s: null }
    push = true
  }
  // where along the route (metres) at page time `a`, and the command that puts the car there
  const along = (a) => {
    const r = tr.route
    let d = (r.mps * (a - tr.t0)) / 1000
    if (d >= r.total) return null
    let i = 0
    while (i < r.cum.length - 2 && r.cum[i + 1] < d) i++
    const [p, q] = [r.pts[i], r.pts[i + 1]]
    const f = Math.min(1, Math.max(0, (d - r.cum[i]) / Math.max(1e-6, r.cum[i + 1] - r.cum[i])))
    const x = p[0] + (q[0] - p[0]) * f, z = p[1] + (q[1] - p[1]) * f
    return [d, `cartp lane ${x.toFixed(1)} ${z.toFixed(1)} ${Math.atan2(q[0] - p[0], q[1] - p[1]).toFixed(3)}`]
  }
  tr.setRoute = (pts, mps) => {
    const cum = [0]
    for (let i = 1; i < pts.length; i++) cum.push(cum[i - 1] + Math.hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1]))
    tr.route = { pts, cum, mps, total: cum[cum.length - 1] }
    tr.done = false
  }
  tr.start = () => { tr.frames = []; tr.on = true; tr.t0 = now(); cur = null; tr.done = false }
  tr.stop = () => { tr.on = false }
  tr.take = () => { const f = tr.frames; tr.frames = []; return f }
  tr.mark = function __cagMark() { const a = now(); while (now() - a < 25) { /* spin */ } return a }

  // (a frame's time in callbacks: every requestAnimationFrame callback between two presents)
  const raf = window.requestAnimationFrame.bind(window)
  window.requestAnimationFrame = (cb) => raf((t) => {
    const a = now()
    if (push && tr.on && tr.route && !tr.done) {
      push = false
      const at = along(a)
      if (at) { if (cur) cur.s = Math.round(at[0]); window.hwTest && window.hwTest.cmd(at[1]) } else tr.done = true
    }
    try { cb(t) } finally { if (cur) cur.busy += now() - a }
  })

  if (!('gpu' in navigator)) return
  const wrap = (proto, name, f) => {
    const orig = proto[name]
    if (orig) proto[name] = function (...args) { if (tr.on) f(...args); return orig.apply(this, args) }
  }
  const gct = GPUCanvasContext.prototype.getCurrentTexture
  GPUCanvasContext.prototype.getCurrentTexture = function () { present(); return gct.apply(this, arguments) }
  const D = GPUDevice.prototype
  for (const n of ['createRenderPipeline', 'createRenderPipelineAsync', 'createComputePipeline', 'createComputePipelineAsync']) wrap(D, n, () => tr.c.pipes++)
  wrap(D, 'createShaderModule', () => tr.c.shaders++)
  wrap(D, 'createBindGroup', () => tr.c.groups++)
  wrap(D, 'createBuffer', (d) => { tr.c.bufs++; tr.c.bufKB += (d.size || 0) / 1024 })
  wrap(D, 'createTexture', () => tr.c.texs++)
  const len = (x) => (x && (x.byteLength ?? x.length)) || 0
  wrap(GPUQueue.prototype, 'writeBuffer', (b, off, data, dOff, size) => { tr.c.upKB += (size !== undefined ? size * (data.BYTES_PER_ELEMENT || 1) : len(data) - (dOff || 0) * (data.BYTES_PER_ELEMENT || 1)) / 1024 })
  wrap(GPUQueue.prototype, 'writeTexture', (dst, data) => { tr.c.texKB += len(data) / 1024 })
})()
