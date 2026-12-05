// The way to a story's objective on the map (first-ten.md FT5 a): the shortest way on foot along
// the roads the map draws (`places.net`: each road's line from junction to junction, its ends
// meeting at the junctions), from the junction nearest him to the one nearest the objective.
// Walked: one-way roads either way. Worked out again when the objective changes or he has left
// the way (main.js `drawMap` draws it).

let graph = null // { nodes: [[x, z]], adj: [[[node, edge, forward]]], lines: [pts] }

// the junctions: every road line's two ends, ends within a couple of metres the same junction
function build(net) {
  const nodes = [], adj = [], lines = [], cell = new Map()
  const key = (x, z) => `${Math.round(x / 3)},${Math.round(z / 3)}`
  const node = (x, z) => {
    const cx = Math.round(x / 3), cz = Math.round(z / 3)
    for (let dx = -1; dx <= 1; dx++) for (let dz = -1; dz <= 1; dz++) {
      const k = cell.get(`${cx + dx},${cz + dz}`)
      if (k !== undefined && Math.hypot(nodes[k][0] - x, nodes[k][1] - z) < 3) return k
    }
    nodes.push([x, z]); adj.push([]); cell.set(key(x, z), nodes.length - 1)
    return nodes.length - 1
  }
  for (const r of net) {
    const p = r[2]
    if (!p || p.length < 4) continue
    const a = node(p[0], p[1]), b = node(p[p.length - 2], p[p.length - 1])
    let len = 0
    for (let i = 2; i < p.length; i += 2) len += Math.hypot(p[i] - p[i - 2], p[i + 1] - p[i - 1])
    const e = lines.push(p) - 1
    adj[a].push([b, e, true, len]); adj[b].push([a, e, false, len])
  }
  return { nodes, adj, lines }
}

function nearest(x, z) {
  let best = -1, bd = 1e18
  graph.nodes.forEach((n, k) => { const d = (n[0] - x) ** 2 + (n[1] - z) ** 2; if (d < bd && graph.adj[k].length) { bd = d; best = k } })
  return best
}

// a small binary heap of [cost, node]
function dijkstra(from, to) {
  const n = graph.nodes.length, best = new Float64Array(n).fill(Infinity), prev = new Int32Array(n).fill(-1), via = new Int32Array(n).fill(-1), fwd = new Uint8Array(n)
  const heap = [[0, from]]
  best[from] = 0
  const push = (c, k) => { heap.push([c, k]); let i = heap.length - 1; while (i > 0) { const j = (i - 1) >> 1; if (heap[j][0] <= heap[i][0]) break; [heap[i], heap[j]] = [heap[j], heap[i]]; i = j } }
  const pop = () => {
    const top = heap[0], last = heap.pop()
    if (heap.length) { heap[0] = last; let i = 0; for (;;) { const l = 2 * i + 1, r = l + 1; let m = i; if (l < heap.length && heap[l][0] < heap[m][0]) m = l; if (r < heap.length && heap[r][0] < heap[m][0]) m = r; if (m === i) break; [heap[i], heap[m]] = [heap[m], heap[i]]; i = m } }
    return top
  }
  while (heap.length) {
    const [c, u] = pop()
    if (c > best[u]) continue
    if (u === to) break
    for (const [v, e, f, len] of graph.adj[u]) {
      if (c + len < best[v]) { best[v] = c + len; prev[v] = u; via[v] = e; fwd[v] = f ? 1 : 0; push(c + len, v) }
    }
  }
  if (from !== to && prev[to] < 0) return null
  const parts = []
  for (let k = to; k !== from; k = prev[k]) {
    const p = graph.lines[via[k]]
    const pts = []
    for (let i = 0; i < p.length; i += 2) pts.push([p[i], p[i + 1]])
    if (!fwd[k]) pts.reverse()
    parts.push(pts)
  }
  return parts.reverse().flat()
}

let last = null // { tx, tz, pts }
// The way from (x, z) to (tx, tz) as [[x, z], ...], or null (no roads yet, no way).
export function way(net, x, z, tx, tz) {
  if (!net || !net.length) return null
  graph ||= build(net)
  const off = last && last.pts && Math.min(...last.pts.map((p) => Math.hypot(p[0] - x, p[1] - z)))
  if (last && Math.abs(last.tx - tx) < 1 && Math.abs(last.tz - tz) < 1 && off !== null && off < 40) return last.pts
  const a = nearest(x, z), b = nearest(tx, tz)
  const mid = a >= 0 && b >= 0 ? dijkstra(a, b) : null
  last = { tx, tz, pts: mid ? [[x, z], ...mid, [tx, tz]] : null }
  return last.pts
}
