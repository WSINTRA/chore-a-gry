// Injected into the page before the game loads (gpuprobe.mjs, page.addInitScript). It wraps the
// browser's WebGPU objects, not the game, so it measures any build as shipped:
//   - frames (one getCurrentTexture per presented frame) and the gaps between them,
//   - time spent in requestAnimationFrame callbacks (the wasm frame: simulation, Bevy's update
//     and render-world extraction, command encoding, submit),
//   - per pass: draws, triangles (indexed/vertex count x instances / 3), pipeline and bind group
//     changes, by the pass's label,
//   - bytes uploaded with writeBuffer / writeTexture,
//   - live GPU buffer and texture memory as created (sizes x formats x mips) less what is destroyed,
//   - GPU time per pass: 'timestamp-query' is added to the device the game asks for (when the
//     adapter has it) and every render and compute pass is given timestampWrites into the
//     frame's query set, resolved and read back at the next frame.
// window.__gp.on(count, time) starts counting, window.__gp.take() returns and resets the totals.
(() => {
  if (!('gpu' in navigator)) return
  const gp = (window.__gp = {
    count: false,
    time: false,
    adapter: null,
    deviceFeatures: [],
    limits: {},
    hasTimestamps: false,
    mem: { buf: 0, tex: 0, texN: 0, bufN: 0, texByFormat: {} },
  })
  const now = () => performance.now()
  let acc
  const reset = () => {
    acc = { t0: now(), frames: 0, gaps: [], rafMs: [], rafN: 0, passes: {}, upBuf: 0, upTex: 0, submits: 0, gpuSpan: [], gpuBusy: [], gpu: {}, gpuMissed: 0 }
  }
  reset()
  let lastFrame = 0
  const passRec = (label) => (acc.passes[label] ||= { n: 0, draws: 0, tris: 0, indirect: 0, pipes: 0, binds: 0 })

  // ---- requestAnimationFrame: the wasm side of a frame
  const raf = window.requestAnimationFrame.bind(window)
  window.requestAnimationFrame = (cb) => raf((t) => {
    const a = now()
    try { cb(t) } finally { if (gp.count) { acc.rafMs.push(now() - a); acc.rafN++ } }
  })

  // ---- formats, for memory
  const BPP = { r8unorm: 1, r8snorm: 1, r8uint: 1, r8sint: 1, rg8unorm: 2, rg8snorm: 2, r16float: 2, r16uint: 2, r16sint: 2, depth16unorm: 2, rgba8unorm: 4, 'rgba8unorm-srgb': 4, bgra8unorm: 4, 'bgra8unorm-srgb': 4, rgba8snorm: 4, rgba8uint: 4, rg16float: 4, r32float: 4, r32uint: 4, r32sint: 4, rg11b10ufloat: 4, rgb10a2unorm: 4, rgb9e5ufloat: 4, depth32float: 4, depth24plus: 4, 'depth24plus-stencil8': 4, 'depth32float-stencil8': 5, rgba16float: 8, rgba16uint: 8, rg32float: 8, rg32uint: 8, rgba32float: 16, rgba32uint: 16 }
  const texBytes = (d) => {
    const s = d.size
    let [w, h, l] = Array.isArray(s) || s[Symbol.iterator] ? [...s] : [s.width, s.height, s.depthOrArrayLayers]
    h ||= 1; l ||= 1
    const bpp = BPP[d.format] ?? (String(d.format).startsWith('bc') || String(d.format).startsWith('astc') || String(d.format).startsWith('etc') ? 1 : 4)
    let total = 0
    for (let m = 0; m < (d.mipLevelCount || 1); m++) total += Math.max(1, w >> m) * Math.max(1, h >> m) * (d.dimension === '3d' ? Math.max(1, l >> m) : l)
    return total * bpp * (d.sampleCount || 1)
  }

  // ---- device: ask for timestamps, keep the limits
  const reqDev = GPUAdapter.prototype.requestDevice
  GPUAdapter.prototype.requestDevice = async function (desc = {}) {
    const want = [...(desc.requiredFeatures || [])]
    if (this.features.has('timestamp-query') && !want.includes('timestamp-query')) want.push('timestamp-query')
    let info = {}
    try { const i = this.info || (await this.requestAdapterInfo?.()); info = { vendor: i.vendor, architecture: i.architecture, device: i.device, description: i.description } } catch (e) { /* none */ }
    gp.adapter = { info, features: [...this.features].sort(), limits: Object.fromEntries(Object.keys(Object.getPrototypeOf(this.limits)).map((k) => [k, this.limits[k]]).filter(([, v]) => typeof v === 'number')) }
    const dev = await reqDev.call(this, { ...desc, requiredFeatures: want })
    gp.device = dev
    gp.deviceFeatures = [...dev.features].sort()
    gp.hasTimestamps = dev.features.has('timestamp-query')
    gp.requested = { features: [...(desc.requiredFeatures || [])], limits: desc.requiredLimits ? Object.fromEntries(Object.entries(desc.requiredLimits)) : {} }
    return dev
  }

  // ---- memory
  // (a texture or buffer leaves the tally when destroyed or, if it never is, when collected)
  const cTex = GPUDevice.prototype.createTexture
  const texSize = new WeakMap()
  const texGone = (r) => { if (r.live) { r.live = false; gp.mem.tex -= r.b; gp.mem.texN--; gp.mem.texByFormat[r.f] -= r.b } }
  const texReg = new FinalizationRegistry(texGone)
  GPUDevice.prototype.createTexture = function (d) {
    const t = cTex.call(this, d)
    const r = { b: texBytes(d), f: d.format, live: true }
    texSize.set(t, r)
    texReg.register(t, r)
    gp.mem.tex += r.b; gp.mem.texN++
    gp.mem.texByFormat[d.format] = (gp.mem.texByFormat[d.format] || 0) + r.b
    return t
  }
  const dTex = GPUTexture.prototype.destroy
  GPUTexture.prototype.destroy = function () {
    const r = texSize.get(this)
    if (r) texGone(r)
    return dTex.call(this)
  }
  const cBuf = GPUDevice.prototype.createBuffer
  const bufSize = new WeakMap()
  const bufGone = (r) => { if (r.live) { r.live = false; gp.mem.buf -= r.b; gp.mem.bufN-- } }
  const bufReg = new FinalizationRegistry(bufGone)
  GPUDevice.prototype.createBuffer = function (d) {
    const b = cBuf.call(this, d)
    const r = { b: d.size, live: true }
    bufSize.set(b, r)
    bufReg.register(b, r)
    gp.mem.buf += d.size; gp.mem.bufN++
    gp.mem.bufMade = (gp.mem.bufMade || 0) + 1
    return b
  }
  const dBuf = GPUBuffer.prototype.destroy
  GPUBuffer.prototype.destroy = function () {
    const r = bufSize.get(this)
    if (r) bufGone(r)
    return dBuf.call(this)
  }

  // ---- uploads
  const wBuf = GPUQueue.prototype.writeBuffer
  GPUQueue.prototype.writeBuffer = function (buf, off, data, dOff, size) {
    if (gp.count) acc.upBuf += size !== undefined ? size * (data.BYTES_PER_ELEMENT || 1) : data.byteLength - (dOff || 0) * (data.BYTES_PER_ELEMENT || 1)
    return wBuf.apply(this, arguments)
  }
  const wTex = GPUQueue.prototype.writeTexture
  GPUQueue.prototype.writeTexture = function (dst, data) {
    if (gp.count) acc.upTex += data.byteLength || 0
    return wTex.apply(this, arguments)
  }

  // ---- frames
  const gct = GPUCanvasContext.prototype.getCurrentTexture
  GPUCanvasContext.prototype.getCurrentTexture = function () {
    const t = now()
    if (gp.count) { acc.frames++; if (lastFrame) acc.gaps.push(t - lastFrame) }
    lastFrame = t
    flush()
    return gct.call(this)
  }
  let flush = () => {}

  // ---- timestamps: one large query set per frame, from a pool of four (Metal allows only a few
  // counter sample buffers per device, so sets are never made per encoder: that broke frames). Every
  // render and compute pass of a frame writes into the frame's set; at the next frame's
  // getCurrentTexture, by which time Bevy has submitted every encoder of the last one, the set is
  // resolved, copied and read back.
  const MAXQ = 2048
  const pool = []
  let made = 0
  let cur = null
  const takeSet = () => {
    if (cur) return cur
    cur = pool.pop() || null
    if (!cur && made < 4 && gp.device) {
      made++
      const d = gp.device
      cur = { qs: d.createQuerySet({ type: 'timestamp', count: MAXQ }), res: cBuf.call(d, { size: 8 * MAXQ, usage: GPUBufferUsage.QUERY_RESOLVE | GPUBufferUsage.COPY_SRC }), rd: cBuf.call(d, { size: 8 * MAXQ, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST }), labels: [] }
    }
    if (!cur) acc.gpuMissed++
    return cur
  }
  const stamp = (enc, desc, kind) => {
    if (!gp.time || !gp.hasTimestamps || !desc || desc.timestampWrites) return desc
    const it = takeSet()
    if (!it || 2 * it.labels.length + 2 > MAXQ) return desc
    const i = it.labels.length
    it.labels.push(kind + ':' + (desc.label || '?'))
    return { ...desc, timestampWrites: { querySet: it.qs, beginningOfPassWriteIndex: 2 * i, endOfPassWriteIndex: 2 * i + 1 } }
  }
  const bRP = GPUCommandEncoder.prototype.beginRenderPass
  GPUCommandEncoder.prototype.beginRenderPass = function (desc) {
    const p = bRP.call(this, stamp(this, desc, 'R'))
    p.__l = 'R:' + ((desc && desc.label) || '?')
    if (gp.count) passRec(p.__l).n++
    return p
  }
  const bCP = GPUCommandEncoder.prototype.beginComputePass
  GPUCommandEncoder.prototype.beginComputePass = function (desc = {}) {
    const p = bCP.call(this, stamp(this, desc, 'C'))
    p.__l = 'C:' + ((desc && desc.label) || '?')
    if (gp.count) passRec(p.__l).n++
    return p
  }
  const sub = GPUQueue.prototype.submit
  const cEnc = GPUDevice.prototype.createCommandEncoder
  flush = () => {
    const it = cur
    cur = null
    if (!it) return
    const n = it.labels.length
    if (!n) { pool.push(it); return }
    const d = gp.device
    const e = cEnc.call(d)
    e.resolveQuerySet(it.qs, 0, 2 * n, it.res, 0)
    e.copyBufferToBuffer(it.res, 0, it.rd, 0, 16 * n)
    sub.call(d.queue, [e.finish()])
    const target = acc
    it.rd.mapAsync(GPUMapMode.READ, 0, 16 * n).then(() => {
      const a = new BigInt64Array(it.rd.getMappedRange(0, 16 * n))
      if (target === acc) {
        // the frame's span on the GPU: first pass begun to last pass ended (passes overlap on a
        // tiled GPU, so the sum of the passes overstates it)
        // A slot whose pass was never submitted keeps an old value, so only passes within 50 ms
        // of the frame's median begin count. Busy = the union of the pass intervals.
        const iv = []
        for (let i = 0; i < n; i++) { const b = a[2 * i], e = a[2 * i + 1]; if (b > 0n && e >= b) iv.push([b, e]) }
        if (iv.length) {
          const mid = [...iv].sort((x, y) => (x[0] < y[0] ? -1 : 1))[iv.length >> 1][0]
          const near = iv.filter(([b]) => (b > mid ? b - mid : mid - b) < 50000000n).sort((x, y) => (x[0] < y[0] ? -1 : 1))
          let busy = 0n, cs = null, ce = null
          for (const [b, e] of near) { if (ce === null || b > ce) { if (ce !== null) busy += ce - cs; cs = b; ce = e } else if (e > ce) ce = e }
          if (ce !== null) busy += ce - cs
          acc.gpuSpan.push(Number(near[near.length - 1][1] - near[0][0]) / 1e6)
          acc.gpuBusy.push(Number(busy) / 1e6)
        }
        for (let i = 0; i < n; i++) {
          const dt = Number(a[2 * i + 1] - a[2 * i]) / 1e6
          if (dt >= 0 && dt < 1000) { const g = (acc.gpu[it.labels[i]] ||= { ms: 0, n: 0 }); g.ms += dt; g.n++ }
        }
      }
      it.rd.unmap()
      it.labels = []
      pool.push(it)
    }, () => { it.labels = []; pool.push(it) })
  }
  GPUQueue.prototype.submit = function (cbs) {
    if (gp.count) acc.submits++
    return sub.call(this, cbs)
  }

  // ---- draws
  const P = GPURenderPassEncoder.prototype
  const dI = P.drawIndexed, dr = P.draw, dII = P.drawIndexedIndirect, dIn = P.drawIndirect, sp = P.setPipeline, sb = P.setBindGroup
  P.drawIndexed = function (ic, inst = 1) { if (gp.count) { const r = passRec(this.__l); r.draws++; r.tris += (ic * inst) / 3 } return dI.apply(this, arguments) }
  P.draw = function (vc, inst = 1) { if (gp.count) { const r = passRec(this.__l); r.draws++; r.tris += (vc * inst) / 3 } return dr.apply(this, arguments) }
  P.drawIndexedIndirect = function () { if (gp.count) { const r = passRec(this.__l); r.draws++; r.indirect++ } return dII.apply(this, arguments) }
  P.drawIndirect = function () { if (gp.count) { const r = passRec(this.__l); r.draws++; r.indirect++ } return dIn.apply(this, arguments) }
  P.setPipeline = function () { if (gp.count) passRec(this.__l).pipes++; return sp.apply(this, arguments) }
  P.setBindGroup = function () { if (gp.count) passRec(this.__l).binds++; return sb.apply(this, arguments) }

  gp.on = (count, time) => { gp.count = !!count; gp.time = !!time; reset() }
  gp.take = () => {
    const out = { ...acc, secs: (now() - acc.t0) / 1000, mem: { ...gp.mem, texByFormat: { ...gp.mem.texByFormat } } }
    reset()
    return out
  }
})()
