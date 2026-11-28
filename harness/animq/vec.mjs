// Small vector, quaternion and statistics helpers for the movement-quality measures
// (harness/docs/animq.md). Vectors are [x, y, z] (y up, metres), quaternions [i, j, k, w].
export const add = (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
export const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
export const mul = (a, s) => [a[0] * s, a[1] * s, a[2] * s]
export const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
export const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
export const len = (a) => Math.hypot(a[0], a[1], a[2])
export const norm = (a) => { const l = len(a); return l > 1e-9 ? mul(a, 1 / l) : [0, 0, 0] }
export const hdist = (a, b) => Math.hypot(a[0] - b[0], a[2] - b[2])
export const DEG = 180 / Math.PI

// the angle between two directions, radians
export const angle = (a, b) => { const c = dot(norm(a), norm(b)); return Math.acos(Math.max(-1, Math.min(1, c))) }

// a vector turned by a quaternion
export function rot(q, v) {
  const u = [q[0], q[1], q[2]]
  const t = mul(cross(u, v), 2)
  return add(add(v, mul(t, q[3])), cross(u, t))
}
export const qmul = (a, b) => [
  a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
  a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
  a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
  a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
]
export const qinv = (q) => [-q[0], -q[1], -q[2], q[3]]
// the angle of the turn from one quaternion to another, radians (the short way)
export const qangle = (a, b) => { const d = Math.abs(a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]); return 2 * Math.acos(Math.min(1, d)) }
export const qyaw = (h) => [0, Math.sin(h / 2), 0, Math.cos(h / 2)]
// an angle brought into -pi..pi
export const wrap = (a) => { a = (a + Math.PI) % (2 * Math.PI); return (a < 0 ? a + 2 * Math.PI : a) - Math.PI }
// a series of angles made continuous (no jumps of a whole turn)
export function unwrap(a) {
  const out = [a[0] ?? 0]
  for (let i = 1; i < a.length; i++) out.push(out[i - 1] + wrap(a[i] - a[i - 1]))
  return out
}

// ---- statistics over plain arrays (an empty array gives null, never NaN)
export const mean = (a) => (a.length ? a.reduce((s, x) => s + x, 0) / a.length : null)
export const max = (a) => (a.length ? a.reduce((s, x) => Math.max(s, x), -Infinity) : null)
export const min = (a) => (a.length ? a.reduce((s, x) => Math.min(s, x), Infinity) : null)
export const range = (a) => (a.length ? max(a) - min(a) : null)
export const rms = (a) => (a.length ? Math.sqrt(a.reduce((s, x) => s + x * x, 0) / a.length) : null)
export function quantile(a, q) {
  if (!a.length) return null
  const s = [...a].sort((x, y) => x - y)
  const k = (s.length - 1) * q, lo = Math.floor(k), hi = Math.ceil(k)
  return s[lo] + (s[hi] - s[lo]) * (k - lo)
}
export function corr(a, b) {
  const n = Math.min(a.length, b.length)
  if (n < 3) return null
  const ma = mean(a.slice(0, n)), mb = mean(b.slice(0, n))
  let sab = 0, saa = 0, sbb = 0
  for (let i = 0; i < n; i++) { sab += (a[i] - ma) * (b[i] - mb); saa += (a[i] - ma) ** 2; sbb += (b[i] - mb) ** 2 }
  return saa > 1e-12 && sbb > 1e-12 ? sab / Math.sqrt(saa * sbb) : null
}
// a series' rate of change over a time step
export const diff = (a, dt) => a.slice(1).map((x, i) => (x - a[i]) / dt)
export const round = (x, n = 2) => (x === null || x === undefined || !isFinite(x) ? null : Math.round(x * 10 ** n) / 10 ** n)

// The distance from a point to a segment, and between two segments.
export function ptSeg(p, a, b) {
  const ab = sub(b, a), t = Math.max(0, Math.min(1, dot(sub(p, a), ab) / Math.max(1e-12, dot(ab, ab))))
  return len(sub(p, add(a, mul(ab, t))))
}
export function segSeg(p1, q1, p2, q2) {
  const d1 = sub(q1, p1), d2 = sub(q2, p2), r = sub(p1, p2)
  const a = dot(d1, d1), e = dot(d2, d2), f = dot(d2, r)
  const c01 = (x) => Math.max(0, Math.min(1, x))
  let s, t
  if (a <= 1e-12 && e <= 1e-12) return len(r)
  if (a <= 1e-12) { s = 0; t = c01(f / e) }
  else {
    const c = dot(d1, r)
    if (e <= 1e-12) { t = 0; s = c01(-c / a) }
    else {
      const b = dot(d1, d2), den = a * e - b * b
      s = den > 1e-12 ? c01((b * f - c * e) / den) : 0
      t = (b * s + f) / e
      if (t < 0) { t = 0; s = c01(-c / a) } else if (t > 1) { t = 1; s = c01((b - c) / a) }
    }
  }
  return len(sub(add(p1, mul(d1, s)), add(p2, mul(d2, t))))
}

// The convex hull of points on the ground ([x, z] pairs), and how far outside it a point is
// (0 inside).
export function hull(pts) {
  const p = [...pts].sort((a, b) => a[0] - b[0] || a[1] - b[1])
  if (p.length < 3) return p
  const cr = (o, a, b) => (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
  const lower = [], upper = []
  for (const q of p) { while (lower.length >= 2 && cr(lower.at(-2), lower.at(-1), q) <= 0) lower.pop(); lower.push(q) }
  for (const q of [...p].reverse()) { while (upper.length >= 2 && cr(upper.at(-2), upper.at(-1), q) <= 0) upper.pop(); upper.push(q) }
  return lower.slice(0, -1).concat(upper.slice(0, -1))
}
export function outsideHull(h, p) {
  if (!h.length) return null
  if (h.length === 1) return Math.hypot(p[0] - h[0][0], p[1] - h[0][1])
  let inside = h.length >= 3, best = Infinity
  for (let i = 0; i < h.length; i++) {
    const a = h[i], b = h[(i + 1) % h.length]
    const ab = [b[0] - a[0], b[1] - a[1]], ap = [p[0] - a[0], p[1] - a[1]]
    if (ab[0] * ap[1] - ab[1] * ap[0] < 0) inside = false
    const t = Math.max(0, Math.min(1, (ap[0] * ab[0] + ap[1] * ab[1]) / Math.max(1e-12, ab[0] ** 2 + ab[1] ** 2)))
    best = Math.min(best, Math.hypot(ap[0] - ab[0] * t, ap[1] - ab[1] * t))
  }
  return inside ? 0 : best
}
