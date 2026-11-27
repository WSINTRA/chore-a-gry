// Routes over the town's road network, for a journey of the playthrough.

// ------------------------------------------------------------------ routes over the road network
// The page's map data (`town/graph.rs::map_json`): every edge of the road graph as a polyline with
// its class (0 dual .. 9 footpath). Edges meet at their end points.
export const ROAD_W = [18, 10, 13, 12, 9, 7.2, 3.4, 5.6, 3.4, 2]
export function buildGraph(places) {
  const net = places.net || []
  const nodes = [], grid = new Map()
  const nodeAt = (x, z) => {
    const gx = Math.round(x / 4), gz = Math.round(z / 4)
    for (let dx = -1; dx <= 1; dx++) for (let dz = -1; dz <= 1; dz++) for (const id of grid.get(`${gx + dx},${gz + dz}`) || []) if (Math.hypot(nodes[id].x - x, nodes[id].z - z) < 3) return id
    const id = nodes.length
    nodes.push({ x, z, adj: [] })
    const k = `${gx},${gz}`; (grid.get(k) || grid.set(k, []).get(k)).push(id)
    return id
  }
  const edges = []
  const segs = new Map()
  for (const r of net) {
    const p = r[2], pts = []
    for (let i = 0; i + 1 < p.length; i += 2) pts.push([p[i], p[i + 1]])
    if (pts.length < 2) continue
    const cum = [0]
    for (let i = 1; i < pts.length; i++) cum.push(cum[i - 1] + Math.hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1]))
    const e = { cls: r[0], pts, cum, len: cum[cum.length - 1], a: nodeAt(...pts[0]), b: nodeAt(...pts[pts.length - 1]) }
    const ei = edges.length
    edges.push(e)
    nodes[e.a].adj.push(ei); nodes[e.b].adj.push(ei)
    for (let i = 0; i + 1 < pts.length; i++) {
      const cx = Math.floor((pts[i][0] + pts[i + 1][0]) / 100), cz = Math.floor((pts[i][1] + pts[i + 1][1]) / 100)
      const k = `${cx},${cz}`; (segs.get(k) || segs.set(k, []).get(k)).push([ei, i])
    }
  }
  return { nodes, edges, segs }
}

function classCost(cls, mode) {
  if (mode === 'foot') return [6, 2, 1, 1, 1, 1, 1, 1, 1, 0.9][cls] ?? 1
  if (mode === 'horse') return [Infinity, 1.6, 1.1, 1, 1, 1, 1.2, 1, 1.1, Infinity][cls] ?? 1
  return [0.8, 0.85, 0.95, 1, 1, 1.1, 1.4, 1.05, 1.6, Infinity][cls] ?? 1
}
function sideOffset(cls, mode) {
  const w = ROAD_W[cls] ?? 6
  if (mode === 'foot') return cls <= 5 ? w / 2 + 1.3 : cls === 7 ? w / 2 + 0.3 : 0
  return cls <= 5 ? w / 4 + (cls === 0 ? 1.5 : 0) : cls === 7 ? 1.0 : 0
}

export function nearestOnNet(g, x, z, mode) {
  let best = null
  for (let r = 0; r <= 6 && !best; r++) {
    const cx = Math.floor(x / 50), cz = Math.floor(z / 50)
    for (let dx = -r - 1; dx <= r + 1; dx++) for (let dz = -r - 1; dz <= r + 1; dz++) {
      for (const [ei, i] of g.segs.get(`${cx + dx},${cz + dz}`) || []) {
        const e = g.edges[ei]
        if (!isFinite(classCost(e.cls, mode))) continue
        const [ax, az] = e.pts[i], [bx, bz] = e.pts[i + 1], ddx = bx - ax, ddz = bz - az, L2 = ddx * ddx + ddz * ddz || 1e-6
        let t = ((x - ax) * ddx + (z - az) * ddz) / L2; t = Math.max(0, Math.min(1, t))
        const qx = ax + ddx * t, qz = az + ddz * t, d = Math.hypot(x - qx, z - qz)
        if (!best || d < best.d) best = { ei, i, t, q: [qx, qz], d, s: e.cum[i] + Math.hypot(qx - ax, qz - az) }
      }
    }
  }
  return best
}

// the part of an edge between distance s0 and s1 along it (either way), as points
function edgePart(e, s0, s1) {
  const at = (s) => { let i = 0; while (i < e.cum.length - 2 && e.cum[i + 1] < s) i++; const L = e.cum[i + 1] - e.cum[i] || 1e-6, t = Math.max(0, Math.min(1, (s - e.cum[i]) / L)); return [e.pts[i][0] + (e.pts[i + 1][0] - e.pts[i][0]) * t, e.pts[i][1] + (e.pts[i + 1][1] - e.pts[i][1]) * t] }
  const out = [at(s0)]
  if (s1 >= s0) { for (let i = 0; i < e.cum.length; i++) if (e.cum[i] > s0 && e.cum[i] < s1) out.push(e.pts[i]) }
  else { for (let i = e.cum.length - 1; i >= 0; i--) if (e.cum[i] < s0 && e.cum[i] > s1) out.push(e.pts[i]) }
  out.push(at(s1))
  return out
}

function offsetPolyline(pts, off) {
  if (!off) return pts
  return pts.map((p, i) => {
    const a = pts[Math.max(0, i - 1)], b = pts[Math.min(pts.length - 1, i + 1)]
    const dx = b[0] - a[0], dz = b[1] - a[1], L = Math.hypot(dx, dz) || 1
    return [p[0] + (dz / L) * off, p[1] - (dx / L) * off]
  })
}

export function planRoute(g, from, to, mode) {
  const straight = Math.hypot(to[0] - from[0], to[1] - from[1])
  if (straight < 40 || !g) return { pts: [from, to], len: straight, how: 'straight' }
  const S = nearestOnNet(g, from[0], from[1], mode), T = nearestOnNet(g, to[0], to[1], mode)
  if (!S || !T) return { pts: [from, to], len: straight, how: 'straight (no road near)' }
  const es = g.edges[S.ei], et = g.edges[T.ei]
  // Dijkstra/A* from the two ends of the start edge to the two ends of the target edge
  const N = g.nodes.length, dist = new Float64Array(N).fill(Infinity), prev = new Int32Array(N).fill(-1), via = new Int32Array(N).fill(-1)
  const heap = []
  const push = (n, f) => { heap.push([f, n]); let i = heap.length - 1; while (i > 0) { const p = (i - 1) >> 1; if (heap[p][0] <= heap[i][0]) break; [heap[p], heap[i]] = [heap[i], heap[p]]; i = p } }
  const pop = () => { const top = heap[0], last = heap.pop(); if (heap.length) { heap[0] = last; let i = 0; for (;;) { const l = 2 * i + 1, r = l + 1; let m = i; if (l < heap.length && heap[l][0] < heap[m][0]) m = l; if (r < heap.length && heap[r][0] < heap[m][0]) m = r; if (m === i) break; [heap[m], heap[i]] = [heap[i], heap[m]]; i = m } } return top }
  const hz = (n) => Math.hypot(g.nodes[n].x - to[0], g.nodes[n].z - to[1]) * 0.8
  const cs = classCost(es.cls, mode)
  const startA = S.s * cs, startB = (es.len - S.s) * cs
  if (startA < dist[es.a]) { dist[es.a] = startA; prev[es.a] = -2; push(es.a, startA + hz(es.a)) }
  if (startB < dist[es.b]) { dist[es.b] = startB; prev[es.b] = -3; push(es.b, startB + hz(es.b)) }
  const done = new Uint8Array(N)
  while (heap.length) {
    const [, n] = pop()
    if (done[n]) continue
    done[n] = 1
    if (n === et.a && n === et.b) break
    for (const ei of g.nodes[n].adj) {
      const e = g.edges[ei], c = classCost(e.cls, mode)
      if (!isFinite(c)) continue
      const m = e.a === n ? e.b : e.a
      const nd = dist[n] + e.len * c
      if (nd < dist[m]) { dist[m] = nd; prev[m] = n; via[m] = ei; push(m, nd + hz(m)) }
    }
  }
  const ct = classCost(et.cls, mode)
  const endA = dist[et.a] + T.s * ct, endB = dist[et.b] + (et.len - T.s) * ct
  // the same edge: straight along it may be best
  let direct = Infinity
  if (S.ei === T.ei) direct = Math.abs(S.s - T.s) * cs
  if (!isFinite(Math.min(endA, endB, direct))) return { pts: [from, to], len: straight, how: 'straight (no route)' }
  const parts = [] // [points, cls]
  // the junctions passed (three or more roads it may use meet), to slow for
  const junc = []
  const isJunc = (n) => g.nodes[n].adj.filter((ei) => isFinite(classCost(g.edges[ei].cls, mode)) && g.edges[ei].cls !== 9).length >= 3
  if (direct <= Math.min(endA, endB)) parts.push([edgePart(es, S.s, T.s), es.cls])
  else {
    const endNode = endA <= endB ? et.a : et.b
    const chain = []
    let n = endNode
    while (prev[n] >= 0) { chain.push([via[n], prev[n], n]); n = prev[n] }
    chain.reverse()
    for (const m of [n, ...chain.map((c) => c[2])]) if (isJunc(m)) junc.push([g.nodes[m].x, g.nodes[m].z])
    parts.push([prev[n] === -2 ? edgePart(es, S.s, 0) : edgePart(es, S.s, es.len), es.cls])
    for (const [ei, a] of chain) { const e = g.edges[ei]; parts.push([e.a === a ? e.pts : [...e.pts].reverse(), e.cls]) }
    parts.push([endNode === et.a ? edgePart(et, 0, T.s) : edgePart(et, et.len, T.s), et.cls])
  }
  const pts = [from]
  for (const [p, cls] of parts) for (const q of offsetPolyline(p, sideOffset(cls, mode))) {
    const last = pts[pts.length - 1]
    if (Math.hypot(q[0] - last[0], q[1] - last[1]) > 0.5) pts.push(q)
  }
  pts.push(to)
  let len = 0
  for (let i = 1; i < pts.length; i++) len += Math.hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1])
  return { pts, len, how: `road (${parts.length} edges)`, junc }
}
