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
  // Steering a ridden bike along a road (the `moto` route): the snapshot (4 times a second) gives
  // where he is, his heading and speed; between snapshots both are carried on (the heading by its
  // last rate of turn). The aim is the point of the road `ahead` metres on from the nearest; A is
  // held while the aim is to the left of the heading, D to the right (heading 0 faces +z, a
  // larger one is a turn to the left), neither within `slack` radians. Past the road's last
  // point he is done.
  tr.setSteer = (pts, ahead = 30, slack = 0.035) => {
    const cum = [0]
    for (let i = 1; i < pts.length; i++) cum.push(cum[i - 1] + Math.hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1]))
    tr.steer = { pts, cum, ahead, slack, key: '', snap: null, at: 0, rate: 0, s: 0 }
    tr.done = false
  }
  const wrapPi = (a) => Math.atan2(Math.sin(a), Math.cos(a))
  // the point `d` metres along the road
  const pointAt = (st, d) => {
    let i = 0
    while (i < st.cum.length - 2 && st.cum[i + 1] < d) i++
    const f = Math.min(1, Math.max(0, (d - st.cum[i]) / Math.max(1e-6, st.cum[i + 1] - st.cum[i])))
    return [st.pts[i][0] + (st.pts[i + 1][0] - st.pts[i][0]) * f, st.pts[i][1] + (st.pts[i + 1][1] - st.pts[i][1]) * f]
  }
  // how far along the road the nearest point to (x, z) is
  const alongRoad = (st, x, z) => {
    let best = 1e18, at = 0
    for (let i = 0; i + 1 < st.pts.length; i++) {
      const [p, q] = [st.pts[i], st.pts[i + 1]], dx = q[0] - p[0], dz = q[1] - p[1], L2 = dx * dx + dz * dz || 1
      const f = Math.min(1, Math.max(0, ((x - p[0]) * dx + (z - p[1]) * dz) / L2))
      const d = Math.hypot(p[0] + dx * f - x, p[1] + dz * f - z)
      if (d < best) { best = d; at = st.cum[i] + f * Math.sqrt(L2) }
    }
    return at
  }
  const steerFrame = (a) => {
    const st = tr.steer, s = window.__hwSnap, k = window.hwTest
    if (!s || !k || s.x === undefined) return
    // (the way he is going and how fast, from the last two snapshots' places: the snapshot's
    // `heading` is his own, not the bike's)
    if (s !== st.snap) {
      if (st.snap && s.clock > st.snap.clock) {
        const ds = s.clock - st.snap.clock, dx = s.x - st.snap.x, dz = s.z - st.snap.z
        st.v = Math.hypot(dx, dz) / ds
        if (st.v > 2) { const h = Math.atan2(dx, dz); st.rate = st.h === undefined ? 0 : wrapPi(h - st.h) / ds; st.h = h + st.rate * ds / 2 }
      }
      st.snap = s; st.at = a
    }
    if (st.h === undefined) return
    const dt = (a - st.at) / 1000, v = st.v
    const h = st.h + st.rate * dt
    const x = s.x + Math.sin(h) * v * dt, z = s.z + Math.cos(h) * v * dt
    st.s = alongRoad(st, x, z)
    if (st.s >= st.cum[st.cum.length - 1] - 5) { tr.done = true; return }
    const [tx, tz] = pointAt(st, st.s + st.ahead)
    const err = wrapPi(Math.atan2(tx - x, tz - z) - h)
    const want = err > st.slack ? 'a' : err < -st.slack ? 'd' : ''
    if (want !== st.key) { if (st.key) k.up(st.key); if (want) k.down(want); st.key = want }
  }
  tr.start = () => { tr.frames = []; tr.on = true; tr.t0 = now(); cur = null; tr.done = false; tr.resetCensus && tr.resetCensus() }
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
    if (tr.on && tr.steer && !tr.done) { steerFrame(a); if (cur) cur.s = Math.round(tr.steer.s) }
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
  // The buffer census (performance.md PF19): every buffer made and every write, grouped by the
  // buffer's label, size and usage, with (`__trace.stacks = true`, a symbols build) the call
  // stack of the first few of each group; `destroy`s counted. __trace.census() reads it.
  const meta = new WeakMap()
  const census = (tr.cen = { made: {}, writes: {}, destroyed: 0, destroyedBytes: 0 })
  const stackOf = () => { const l = Error.stackTraceLimit; Error.stackTraceLimit = 60; const s = new Error().stack; Error.stackTraceLimit = l; return s.split('\n').slice(3).map((x) => x.trim().replace(/^at /, '').replace(/\s*\(.*\)$/, '')).filter((x) => !/^(wasm-function|<anonymous>)/.test(x)).slice(0, 40) }
  const keyOf = (d) => `${d.label || '?'}|${d.size}|${d.usage}${d.mappedAtCreation ? '|mapped' : ''}`
  const bump = (g, k, bytes) => { const e = (g[k] ||= { n: 0, bytes: 0, stacks: [] }); e.n++; e.bytes += bytes; if (tr.stacks && e.stacks.length < 2) e.stacks.push(stackOf()) }
  const ob = D.createBuffer
  D.createBuffer = function (d) {
    const b = ob.apply(this, arguments)
    meta.set(b, keyOf(d))
    if (tr.on) { tr.c.bufs++; tr.c.bufKB += (d.size || 0) / 1024; bump(census.made, keyOf(d), d.size || 0) }
    return b
  }
  const od = GPUBuffer.prototype.destroy
  GPUBuffer.prototype.destroy = function () { if (tr.on) { census.destroyed++; census.destroyedBytes += Number((meta.get(this) || '').split('|')[1]) || 0 } return od.apply(this, arguments) }
  tr.census = (top = 40) => {
    const sort = (g) => Object.entries(g).sort((a, b) => b[1].bytes - a[1].bytes || b[1].n - a[1].n).slice(0, top).map(([k, e]) => ({ k, ...e }))
    return { made: sort(census.made), writes: sort(census.writes), destroyed: census.destroyed, destroyedBytes: census.destroyedBytes }
  }
  tr.resetCensus = () => { census.made = {}; census.writes = {}; census.destroyed = 0; census.destroyedBytes = 0; if (tr.big) tr.big.length = 0 }
  // (textures the same way: every write by the texture's label, size and format, and each single
  // write of a megabyte or more with when it was and the game's hour: `__trace.big`, clockcost.mjs)
  const oct = D.createTexture
  D.createTexture = function (d) {
    const t = oct.apply(this, arguments)
    const z = d.size || []
    meta.set(t, `${d.label || '?'}|${z.width ?? z[0]}x${z.height ?? z[1] ?? 1}x${z.depthOrArrayLayers ?? z[2] ?? 1}|${d.format}`)
    if (tr.on) tr.c.texs++
    return t
  }
  tr.big = []
  const big = (k, bytes) => { if (bytes >= 1 << 20 && tr.big.length < 5000) tr.big.push({ t: Math.round(now()), hour: (window.__hwSnap || {}).hour, mb: Math.round(bytes / 10485.76) / 100, k }) }
  const len = (x) => (x && (x.byteLength ?? x.length)) || 0
  wrap(GPUQueue.prototype, 'writeBuffer', (b, off, data, dOff, size) => {
    const bytes = size !== undefined ? size * (data.BYTES_PER_ELEMENT || 1) : len(data) - (dOff || 0) * (data.BYTES_PER_ELEMENT || 1)
    tr.c.upKB += bytes / 1024
    bump(census.writes, meta.get(b) || 'unknown', bytes)
    big(meta.get(b) || 'unknown', bytes)
  })
  wrap(GPUQueue.prototype, 'writeTexture', (dst, data) => {
    const k = 'texture ' + ((dst && meta.get(dst.texture)) || 'unknown')
    tr.c.texKB += len(data) / 1024
    bump(census.writes, k, len(data))
    big(k, len(data))
  })
})()
