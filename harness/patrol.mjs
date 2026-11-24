#!/usr/bin/env node
// Patrol: sweeps the map for visual bugs. Lists locations from the road network (every named
// place, junctions, roundabouts, bridges, the viaduct deck, steep roads, lanes, a spread of road
// points, the edges and streets of the districts), stands at each one and shoots it from fixed
// cameras (along the road both ways at eye level, low over the surface, a 3/4 aerial; for a
// subset at night and in rain), then lays the shots out on contact sheets with a manifest.
// See docs/patrol.md.
//
//   node patrol.mjs [--client webgpu|webgl] [--batch name] [--only text] [--limit N]
//                   [--size 1280x720] [--jpeg 80] [--per-sheet 4] [--no-weather] [--headed]
//   node patrol.mjs --list [--only text] [--limit N]        the locations, without running
//   node patrol.mjs --report <batch>                        findings.json -> report.html
//   node patrol.mjs --repro <batch> <location> [view]       print a .hw scenario for one spot
//   node patrol.mjs --sheets <batch>                        redo the contact sheets of a batch
//
// It uses only the harness's game commands (tp, place, goto, photo, time, gfx, seed) and the
// page's window.hwTest hooks, the way hw.mjs drives them, under ?auto=test (fixed steps, one
// seed), so the same command shoots the same frames. Shots go to out/patrol/<batch>/.
import { chromium } from 'playwright'
import http from 'node:http'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const ROOT = path.resolve(HERE, '..')
const WEB = process.env.HW_WEB || path.join(ROOT, 'executor-wasm')
// PATROL_OUT: another folder for the batches (default out/patrol), e.g. a checkout's that the shots were copied to
const PATROL = path.resolve(process.env.PATROL_OUT || path.join(HERE, 'out', 'patrol'))
const OUT = path.dirname(PATROL)
const MIME = { '.html': 'text/html', '.js': 'text/javascript', '.mjs': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.png': 'image/png', '.jpg': 'image/jpeg', '.json': 'application/json', '.registry': 'application/json', '.hwm': 'application/octet-stream', '.wav': 'audio/wav', '.ogg': 'audio/ogg', '.opus': 'audio/ogg', '.mp3': 'audio/mpeg' }

// ------------------------------------------------------------------ the map, read from core/map
const r1 = (v) => Math.round(v * 10) / 10
const r3 = (v) => Math.round(v * 1000) / 1000
const dist = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1])
const norm = (v) => { const l = Math.hypot(v[0], v[1]) || 1; return [v[0] / l, v[1] / l] }
const slug = (s) => s.toLowerCase().replace(/['’]/g, '').replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '')
const RANK = { dual: 9, a: 8, main: 7, street: 6, estate: 5, terrace: 4, alley: 3, lane: 2, track: 1, path: 0 }
// half the carriageway (m) by class, for where the low camera looks along the kerb
const HALF = { dual: 3.6, a: 3.6, main: 4.2, street: 3.2, estate: 3.0, terrace: 2.6, alley: 1.6, lane: 2.0, track: 1.4, path: 1.0 }

function readNetwork() {
  const raw = fs.readFileSync(path.join(ROOT, 'core/map/network.txt'), 'utf8').split('\n')
  const lines = []
  for (const l of raw) {
    const t = l.replace(/#.*/, '')
    if (!t.trim()) continue
    if (/^\s/.test(t) && lines.length) lines[lines.length - 1] += ' ' + t.trim()
    else lines.push(t.trim())
  }
  const pts = (s) => s.trim().split(/\s+/).filter(Boolean).map((p) => p.split(',').map(Number))
  const net = { roads: [], junctions: [], bridges: [], viaducts: [], rails: [], water: [], districts: [], areas: [], places: [] }
  for (const l of lines) {
    let m
    if ((m = /^road (\w+) "([^"]*)"([^:]*):(.*)$/.exec(l))) net.roads.push({ cls: m[1], name: m[2], straight: /straight/.test(m[3]), pts: pts(m[4]) })
    else if ((m = /^junction (\w+) (\S+)(?: (\S+))?/.exec(l))) net.junctions.push({ kind: m[1], p: m[2].split(',').map(Number), r: Number(m[3] || 0) })
    else if ((m = /^bridge (\S+)/.exec(l))) net.bridges.push(m[1].split(',').map(Number))
    else if ((m = /^viaduct (\S+) (\S+)/.exec(l))) net.viaducts.push([m[1].split(',').map(Number), m[2].split(',').map(Number)])
    else if ((m = /^rail "([^"]*)"\s*:(.*)$/.exec(l))) net.rails.push({ name: m[1], pts: pts(m[2]) })
    else if ((m = /^water (\S+) "([^"]*)"\s*:(.*)$/.exec(l))) net.water.push({ name: m[2], pts: pts(m[3]) })
    else if ((m = /^district (\w+) "([^"]*)"([^:]*):(.*)$/.exec(l))) net.districts.push({ pattern: m[1], name: m[2], pts: pts(m[4]) })
    else if ((m = /^area (\w+) "([^"]*)"\s*:(.*)$/.exec(l))) net.areas.push({ kind: m[1], name: m[2], pts: pts(m[3]) })
    else if ((m = /^place (\w+) "([^"]*)" (\S+)/.exec(l))) net.places.push({ kind: m[1], name: m[2], p: m[3].split(',').map(Number) })
  }
  return net
}

// the plan's heights (core/map/height.txt: 80 m blocks from x -2800, z -1680), for steep roads
function readHeights() {
  const rows = fs.readFileSync(path.join(ROOT, 'core/map/height.txt'), 'utf8').split('\n').filter((l) => /^\s*-?\d/.test(l)).map((l) => l.trim().split(/\s+/).map(Number))
  return (x, z) => {
    const fx = (x + 2800) / 80 - 0.5, fz = (z + 1680) / 80 - 0.5
    const i = Math.max(0, Math.min(rows[0].length - 2, Math.floor(fx))), j = Math.max(0, Math.min(rows.length - 2, Math.floor(fz)))
    const u = Math.max(0, Math.min(1, fx - i)), v = Math.max(0, Math.min(1, fz - j))
    return (rows[j][i] * (1 - u) + rows[j][i + 1] * u) * (1 - v) + (rows[j + 1][i] * (1 - u) + rows[j + 1][i + 1] * u) * v
  }
}

// the same curve as roads::spline (uniform Catmull-Rom through the points), every `step` m
function spline(c, step = 4) {
  const out = [c[0]]
  if (c.length < 3) { for (let i = 0; i + 1 < c.length; i++) { const m = Math.max(1, Math.ceil(dist(c[i], c[i + 1]) / step)); for (let k = 1; k <= m; k++) out.push([c[i][0] + (c[i + 1][0] - c[i][0]) * k / m, c[i][1] + (c[i + 1][1] - c[i][1]) * k / m]) } return out }
  const n = c.length
  const get = (i) => i < 0 ? [2 * c[0][0] - c[1][0], 2 * c[0][1] - c[1][1]] : i >= n ? [2 * c[n - 1][0] - c[n - 2][0], 2 * c[n - 1][1] - c[n - 2][1]] : c[i]
  for (let i = 0; i < n - 1; i++) {
    const [p0, p1, p2, p3] = [get(i - 1), c[i], c[i + 1], get(i + 2)]
    const m = Math.max(2, Math.ceil(dist(p1, p2) / step))
    for (let k = 1; k <= m; k++) {
      const t = k / m
      const f = (a, b, cc, d) => 0.5 * (2 * b + (cc - a) * t + (2 * a - 5 * b + 4 * cc - d) * t * t + (3 * (b - cc) + d - a) * t * t * t)
      out.push([f(p0[0], p1[0], p2[0], p3[0]), f(p0[1], p1[1], p2[1], p3[1])])
    }
  }
  return out
}
function straightLine(p) { const out = [p[0]]; for (let i = 0; i + 1 < p.length; i++) { const m = Math.max(1, Math.ceil(dist(p[i], p[i + 1]) / 4)); for (let k = 1; k <= m; k++) out.push([p[i][0] + (p[i + 1][0] - p[i][0]) * k / m, p[i][1] + (p[i + 1][1] - p[i][1]) * k / m]) } return out }
const tangent = (line, i) => norm([line[Math.min(line.length - 1, i + 1)][0] - line[Math.max(0, i - 1)][0], line[Math.min(line.length - 1, i + 1)][1] - line[Math.max(0, i - 1)][1]])
function nearestOn(line, p) { let best = 0, bd = Infinity; for (let i = 0; i < line.length; i++) { const d = dist(line[i], p); if (d < bd) { bd = d; best = i } } return { i: best, d: bd } }
function segX(a, b, c, d) {
  const r = [b[0] - a[0], b[1] - a[1]], s = [d[0] - c[0], d[1] - c[1]], den = r[0] * s[1] - r[1] * s[0]
  if (Math.abs(den) < 1e-9) return null
  const t = ((c[0] - a[0]) * s[1] - (c[1] - a[1]) * s[0]) / den, u = ((c[0] - a[0]) * r[1] - (c[1] - a[1]) * r[0]) / den
  return t >= 0 && t <= 1 && u >= 0 && u <= 1 ? [a[0] + r[0] * t, a[1] + r[1] * t] : null
}
function crossings(A, B) { const out = []; for (let i = 0; i + 1 < A.length; i += 1) for (let j = 0; j + 1 < B.length; j++) { const x = segX(A[i], A[i + 1], B[j], B[j + 1]); if (x && !out.some((o) => dist(o.p, x) < 20)) out.push({ p: x, i, j }) } return out }
function inPoly(poly, p) { let inside = false; for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) { const [a, b] = [poly[i], poly[j]]; if ((a[1] > p[1]) !== (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]) inside = !inside } return inside }

// every location the patrol visits, in a stable order
function locations() {
  const net = readNetwork(), H = readHeights()
  const roads = net.roads.map((r, k) => ({ ...r, k, line: r.straight ? straightLine(r.pts) : spline(r.pts) }))
  const districtOf = (p) => { const d = net.districts.find((d) => inPoly(d.pts, p)); if (d) return d.name; const a = net.areas.find((a) => inPoly(a.pts, p)); return a ? a.name : 'country' }
  const out = []
  const taken = (p, r) => out.some((l) => l.at && dist(l.at, p) < r)
  const add = (l) => { l.district = districtOf(l.at); l.slug = slug(l.slug); out.push(l) }
  const roadAt = (p) => { let best = null; for (const r of roads) { const n = nearestOn(r.line, p); if (!best || n.d < best.d) best = { r, ...n } } return best }

  // 1. every named place
  for (const pl of net.places) add({ slug: `place-${pl.name}`, kind: 'place', name: pl.name, placeKind: pl.kind, at: pl.p, anchor: { type: 'place', name: pl.name.toLowerCase() } })

  // 2. junctions: where roads cross or one ends on another
  const js = []
  for (let a = 0; a < roads.length; a++) for (let b = a + 1; b < roads.length; b++) {
    for (const x of crossings(roads[a].line, roads[b].line)) js.push({ p: x.p, roads: [roads[a], roads[b]] })
    for (const [r, o] of [[roads[a], roads[b]], [roads[b], roads[a]]]) for (const e of [r.line[0], r.line[r.line.length - 1]]) if (nearestOn(o.line, e).d < 9) js.push({ p: e, roads: [r, o] })
  }
  const merged = []
  for (const j of js) { const m = merged.find((m) => dist(m.p, j.p) < 25); if (m) { for (const r of j.roads) if (!m.roads.includes(r)) m.roads.push(r) } else merged.push({ p: j.p, roads: [...j.roads] }) }
  for (const j of merged) {
    const br = net.bridges.find((b) => dist(b, j.p) < 40)
    const main = j.roads.slice().sort((x, y) => RANK[y.cls] - RANK[x.cls] || x.k - y.k)[0]
    const t = tangent(main.line, nearestOn(main.line, j.p).i)
    const names = [...new Set(j.roads.map((r) => r.name || r.cls))].join(' x ')
    if (br) {
      const lower = j.roads.slice().sort((x, y) => RANK[x.cls] - RANK[y.cls])[0]
      add({ slug: `bridge-deck-${names}`, kind: 'bridge', name: `${names} (deck)`, at: j.p, centre: j.p, dir: t, half: HALF[main.cls], dy: 7, cls: main.cls, anchor: { type: 'tp' } })
      add({ slug: `bridge-under-${names}`, kind: 'bridge', name: `${names} (under)`, at: [j.p[0] + 0.1, j.p[1]], centre: j.p, dir: tangent(lower.line, nearestOn(lower.line, j.p).i), half: HALF[lower.cls], dy: 0, cls: lower.cls, anchor: { type: 'tp' }, back: 20 })
      continue
    }
    const jn = net.junctions.find((k) => dist(k.p, j.p) < 35)
    const kind = jn ? jn.kind : 'junction'
    const back = (jn && jn.r ? jn.r : 0) + 22
    add({ slug: `${kind}-${names}`, kind: jn && jn.kind === 'roundabout' ? 'roundabout' : 'junction', name: `${names}${jn ? ' (' + jn.kind + ')' : ''}`, at: j.p, centre: j.p, dir: t, half: HALF[main.cls], dy: 0, cls: main.cls, anchor: { type: 'tp' }, back, along: main.line })
  }
  // roundabouts the crossing search merged away or missed
  for (const jn of net.junctions) if (!taken(jn.p, 40)) { const n = roadAt(jn.p); add({ slug: `${jn.kind}-${n.r.name || n.r.cls}`, kind: jn.kind === 'roundabout' ? 'roundabout' : 'junction', name: `${n.r.name} (${jn.kind})`, at: jn.p, centre: jn.p, dir: tangent(n.r.line, n.i), half: HALF[n.r.cls], dy: 0, cls: n.r.cls, anchor: { type: 'tp' }, back: (jn.r || 0) + 22, along: n.r.line }) }

  // 3. roads over the railway (dual and A roads are lifted) and level crossings; roads over the becks
  for (const rail of net.rails) {
    const rl = spline(rail.pts)
    for (const r of roads) for (const x of crossings(r.line, rl)) {
      if (taken(x.p, 40)) continue
      const t = tangent(r.line, x.i), lifted = r.cls === 'dual' || r.cls === 'a'
      if (lifted) {
        add({ slug: `railbridge-deck-${r.name || r.cls}`, kind: 'bridge', name: `${r.name} over the ${rail.name} (deck)`, at: x.p, centre: x.p, dir: t, half: HALF[r.cls], dy: 7, cls: r.cls, anchor: { type: 'tp' } })
        add({ slug: `railbridge-under-${r.name || r.cls}`, kind: 'bridge', name: `${r.name} over the ${rail.name} (under, along the line)`, at: [x.p[0] + 0.1, x.p[1]], centre: x.p, dir: tangent(rl, x.j), half: 2, dy: 0, cls: 'track', anchor: { type: 'tp' }, back: 20 })
      } else add({ slug: `level-crossing-${r.name || r.cls}`, kind: 'crossing', name: `${r.name} level crossing (${rail.name})`, at: x.p, centre: x.p, dir: t, half: HALF[r.cls], dy: 0, cls: r.cls, anchor: { type: 'tp' }, back: 22, along: r.line })
    }
  }
  for (const w of net.water) {
    const wl = spline(w.pts)
    for (const r of roads) for (const x of crossings(r.line, wl)) {
      if (taken(x.p, 40) || Math.abs(x.p[0]) > 3000) continue
      add({ slug: `beck-${w.name}-${r.name || r.cls}`, kind: 'beck', name: `${r.name || r.cls} over ${w.name}`, at: x.p, centre: x.p, dir: tangent(r.line, x.i), half: HALF[r.cls], dy: 0, cls: r.cls, anchor: { type: 'tp' }, back: 18, along: r.line })
    }
  }

  // 4. the viaduct's deck, end to end
  for (const [a, b] of net.viaducts) {
    const n = roadAt(a), m = nearestOn(n.r.line, b)
    const [i0, i1] = [Math.min(n.i, m.i), Math.max(n.i, m.i)]
    for (let i = i0, k = 0; i <= i1; i += 18, k++) add({ slug: `viaduct-${k}`, kind: 'viaduct', name: `${n.r.name} on the viaduct (${k})`, at: n.r.line[i], centre: n.r.line[i], dir: tangent(n.r.line, i), half: HALF[n.r.cls], dy: 0, cls: n.r.cls, anchor: { type: 'tp' } })
  }

  // 5. the steepest stretch of every road that climbs (grade from the plan's heights)
  const steep = []
  for (const r of roads) {
    let best = null
    for (let i = 5; i + 5 < r.line.length; i += 2) {
      const g = Math.abs(H(...r.line[i + 5]) - H(...r.line[i - 5])) / dist(r.line[i + 5], r.line[i - 5])
      if (!best || g > best.g) best = { i, g }
    }
    if (best && best.g > 0.04) steep.push({ r, ...best })
  }
  for (const { r, i, g } of steep.sort((a, b) => b.g - a.g).slice(0, 10)) {
    const best = { i, g }
    if (!taken(r.line[best.i], 40)) add({ slug: `steep-${r.name || r.cls}-${r.k}`, kind: 'steep', name: `${r.name || r.cls} at its steepest (${Math.round(best.g * 100)}%)`, at: r.line[best.i], centre: r.line[best.i], dir: tangent(r.line, best.i), half: HALF[r.cls], dy: 0, cls: r.cls, anchor: { type: 'tp' }, grade: best.g })
  }

  // 6. a spread of points along every road: every 260 m in the town, 900 m in the country
  for (const r of roads) {
    let acc = 0
    for (let i = 1; i < r.line.length; i++) {
      acc += dist(r.line[i - 1], r.line[i])
      const p = r.line[i], town = p[0] > -1350 && p[0] < 300 && p[1] > -1600 && p[1] < 800
      const every = town ? 260 : 900
      if (acc < every / 2) continue
      if (Math.abs(p[0]) > 4200 || Math.abs(p[1]) > 3400) continue
      if (taken(p, town ? 110 : 300)) continue
      acc = 0
      add({ slug: `road-${r.name || r.cls}-${r.k}-${Math.round(p[0])}-${Math.round(p[1])}`, kind: ['lane', 'track', 'path'].includes(r.cls) ? 'lane' : 'road', name: `${r.name || 'unnamed ' + r.cls} (${r.cls})`, at: p, centre: p, dir: tangent(r.line, i), half: HALF[r.cls], dy: 0, cls: r.cls, anchor: { type: 'tp' } })
    }
  }

  // 7. the districts: the middle of each edge (snapped to the road drawn along it) and a street inside
  for (const [k, d] of net.districts.entries()) {
    for (let i = 0; i < d.pts.length; i++) {
      const a = d.pts[i], b = d.pts[(i + 1) % d.pts.length]
      if (dist(a, b) < 120) continue
      let p = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2], t = norm([b[0] - a[0], b[1] - a[1]]), cls = 'street'
      const n = roadAt(p)
      if (n.d < 35) { p = n.r.line[n.i]; t = tangent(n.r.line, n.i); cls = n.r.cls }
      if (taken(p, 90)) continue
      add({ slug: `edge-${d.name}-${k}-${i}`, kind: 'edge', name: `edge of ${d.name} (${d.pattern})`, at: p, centre: p, dir: t, half: HALF[cls], dy: 0, cls, anchor: { type: 'tp' } })
    }
    const c = d.pts.reduce((s, p) => [s[0] + p[0] / d.pts.length, s[1] + p[1] / d.pts.length], [0, 0])
    add({ slug: `streets-${d.name}-${k}`, kind: 'streets', name: `a street in ${d.name} (${d.pattern})`, at: c, anchor: { type: 'plate', x: c[0], z: c[1] } })
  }

  // a tour: nearest next from the start, so the game streams as little as it can between stops
  const left = out.slice(), tour = []
  let here = [-72.7, 16]
  while (left.length) { let bi = 0; for (let i = 1; i < left.length; i++) if (dist(left[i].at, here) < dist(left[bi].at, here)) bi = i; const l = left.splice(bi, 1)[0]; tour.push(l); here = l.at }
  const seen = new Map()
  tour.forEach((l, i) => { const n = seen.get(l.slug) || 0; seen.set(l.slug, n + 1); if (n) l.slug += '-' + (n + 1); l.seed = 1 + ([...l.slug].reduce((h, ch) => (h * 31 + ch.charCodeAt(0)) >>> 0, 7) % 9973) })
  return tour
}

// ------------------------------------------------------------------ the views of a location
// `P` stand on the road, `D` along it, `C` the middle for the aerial, `dy` deck height. The heights
// of `photo` are above the ground at each point.
const DAY = 11, NIGHT = 22.5
function viewSteps(loc, P, D, C, dy, half, front, weather, idx) {
  const n = [D[1], -D[0]] // the left of D (x east, z south)
  const at = (p, a, b) => [r1(p[0] + D[0] * a + n[0] * b), r1(p[1] + D[1] * a + n[1] * b)]
  const photo = (c, cy, t, ty) => `photo ${c[0]} ${r1(cy)} ${c[1]} ${t[0]} ${r1(ty)} ${t[1]}`
  const v = []
  const view = (name, steps, extra = {}) => v.push({ name, steps, ...extra })
  const lane = Math.min(1.8, half * 0.5)
  view('eye-a', [photo(at(P, 0, lane), 1.6 + dy, at(P, 40, lane), 1.2 + dy)])
  view('eye-b', [photo(at(P, 0, -lane), 1.6 + dy, at(P, -40, -lane), 1.2 + dy)])
  view('low', [photo(at(P, 0, half * 0.5), 0.35 + dy, at(P, 20, half + 1), 0.3 + dy)])
  view('aerial', [photo(at(C, -38, 22), 30 + dy, C.map(r1), dy)], { hud: true })
  if (front) view('front', [photo(front.cam, 1.7, front.target, 3)])
  if (weather && idx % 4 === 0) view('night', [`time ${NIGHT}`, photo(at(P, 0, lane), 1.6 + dy, at(P, 40, lane), 1.2 + dy)], { wait: 1.5, after: [`time ${DAY}`], hour: NIGHT })
  if (weather && idx % 4 === 2) view('rain', ['gfx rain 1', 'gfx wet 1', photo(at(P, 0, -lane), 1.6 + dy, at(P, -40, -lane), 1.2 + dy)], { wait: 1.5, after: ['gfx rain 0', 'gfx wet 0.3'], rain: true })
  return v
}

// ------------------------------------------------------------------ the page
function serve() {
  const server = http.createServer((req, res) => {
    const p = decodeURIComponent(new URL(req.url, 'http://x').pathname)
    const file = p.startsWith('/__out/') ? path.join(OUT, p.slice(7)) : path.join(WEB, p === '/' ? 'index.html' : p)
    if (!file.startsWith(OUT) && !file.startsWith(WEB)) { res.writeHead(403); return res.end() }
    if (p === '/music/index.json' && !fs.existsSync(file)) { res.writeHead(200, { 'content-type': 'application/json' }); return res.end('[]') }
    fs.readFile(file, (err, data) => {
      if (err) { res.writeHead(404); return res.end('not found') }
      res.writeHead(200, { 'content-type': MIME[path.extname(file)] || 'application/octet-stream', 'cache-control': 'no-store' })
      res.end(data)
    })
  })
  return new Promise((resolve) => server.listen(0, '127.0.0.1', () => resolve({ server, port: server.address().port })))
}

async function openGame(browser, base, client, size, log) {
  const page = await browser.newPage({ viewport: size })
  page.on('console', (m) => { const t = m.text(); if ((m.type() === 'error' || /panicked|RuntimeError/.test(t)) && !/AudioContext|resources\.registry/.test(t)) log.push(t.slice(0, 300)) })
  page.on('pageerror', (e) => log.push('PAGEERROR ' + String(e).slice(0, 400)))
  await page.goto(`${base}/?auto=test&client=${client}`)
  await page.waitForFunction(() => window.__hwReady && window.__hwSnap, null, { timeout: 180000 })
  const call = (fn, ...a) => page.evaluate(([fn, a]) => window.hwTest[fn](...a), [fn, a])
  const wait = async (s) => { if (!(await call('after', s, Math.max(60, 30 * s)))) throw new Error(`the game clock stopped (waiting ${s} s)`) }
  await wait(0.6)
  return { page, call, wait, snap: () => page.evaluate(() => window.hwTest.snapshot()) }
}

// runs hw steps (the subset patrol writes: game commands, wait, hud) on the page
async function runSteps(g, steps) {
  for (const raw of steps) {
    const [op, ...a] = raw.split(/\s+/)
    if (op === 'wait') await g.wait(Number(a[0]))
    else if (op === 'hud') await g.page.evaluate((on) => { const h = document.getElementById('hud'); if (h) h.style.visibility = on ? 'visible' : 'hidden' }, a[0] !== 'off')
    else { await g.call('cmd', raw); await g.wait(0.08) }
  }
}

// ------------------------------------------------------------------ a sweep
async function sweep(opts) {
  let list = locations()
  if (opts.only) { const w = opts.only.toLowerCase(); list = list.filter((l) => [l.slug, l.name, l.district, l.kind].some((s) => String(s).toLowerCase().includes(w))) }
  if (opts.limit && list.length > opts.limit) { const k = list.length / opts.limit; list = Array.from({ length: opts.limit }, (_, i) => list[Math.floor(i * k)]) }
  if (opts.listOnly) { for (const [i, l] of list.entries()) console.log(`${String(i).padStart(3)} ${l.kind.padEnd(10)} ${l.slug.padEnd(52)} ${r1(l.at[0])},${r1(l.at[1])}  ${l.district}`); console.log(`${list.length} locations`); return }
  const client = opts.client, weather = opts.weather && client === 'webgpu'
  const dir = path.join(PATROL, opts.batch)
  fs.rmSync(dir, { recursive: true, force: true })
  fs.mkdirSync(path.join(dir, 'shots'), { recursive: true })
  const wasm = client === 'webgpu' ? 'pkg-webgpu/chore_client_bg.wasm' : 'pkg/executor_wasm_bg.wasm'
  if (!fs.existsSync(path.join(WEB, wasm))) { console.error(`no ${client} build: node hw.mjs build --client ${client}`); process.exit(2) }
  const t0 = Date.now()
  const { server, port } = await serve()
  const base = `http://127.0.0.1:${port}`
  const browser = await chromium.launch({ headless: !opts.headed, args: ['--use-angle=metal', '--enable-gpu', '--ignore-gpu-blocklist', '--enable-unsafe-swiftshader', ...(client === 'webgpu' ? ['--enable-unsafe-webgpu', '--enable-features=WebGPU'] : [])] })
  const manifest = { batch: opts.batch, client, size: opts.size, started: new Date().toISOString(), command: process.argv.slice(2).join(' '), locations: [], shots: [] }
  let log = [], g = null, sinceLoad = 0
  const save = () => fs.writeFileSync(path.join(dir, 'manifest.json'), JSON.stringify(manifest, null, 1))
  for (const [i, loc] of list.entries()) {
    // a fresh page now and then (and after a failure): one bad spot does not spoil the rest
    if (!g || sinceLoad >= opts.reloadEvery) {
      if (g) await g.page.close().catch(() => {})
      log = []
      g = await openGame(browser, base, client, opts.size, log)
      sinceLoad = 0
    }
    sinceLoad++
    const id = String(i + 1).padStart(3, '0')
    const rec = { id, slug: loc.slug, kind: loc.kind, name: loc.name, district: loc.district, at: loc.at.map(r1), steps: [], setup: [], views: [], shots: [], errors: [] }
    const errs0 = log.length
    try {
      const head = ['hud off', `time ${DAY}`, `seed ${loc.seed}`, 'photo off']
      let P, D, C, dy = loc.dy || 0, half = loc.half || 3, front = null, pre
      if (loc.anchor.type === 'tp') {
        P = loc.at; D = loc.dir; C = loc.centre || loc.at
        if (loc.back && loc.along) {
          // walk back along the road from the junction (forward where the road starts there), looking in
          const l = loc.along, i0 = nearestOn(l, C).i
          const walk = (step) => { let i = i0, d = 0; while (i + step >= 0 && i + step < l.length && d < loc.back) { d += dist(l[i], l[i + step]); i += step } return { i, d } }
          let w = walk(-1); if (w.d < loc.back * 0.8) { const f = walk(1); if (f.d > w.d) w = f }
          P = l[w.i].map(r1); D = norm([C[0] - P[0], C[1] - P[1]])
        } else if (loc.back) P = [r1(C[0] - D[0] * loc.back), r1(C[1] - D[1] * loc.back)]
        const n = [D[1], -D[0]], stand = [r1(P[0] - n[0] * 10), r1(P[1] - n[1] * 10)]
        pre = [...head, `tp ${stand[0]} ${stand[1]} ${r3(Math.atan2(D[0], D[1]))}`, 'wait 3']
        await runSteps(g, pre)
      } else {
        pre = [...head, ...(loc.anchor.type === 'place' ? [`place ${loc.anchor.name}`] : [`tp ${r1(loc.anchor.x)} ${r1(loc.anchor.z)}`, 'wait 1', 'goto plate']), 'wait 3']
        const before = await g.snap()
        await runSteps(g, pre)
        await g.wait(0.3)
        const s = await g.snap()
        if (loc.anchor.type === 'place' && !s.place && Math.hypot(s.x - before.x, s.z - before.z) < 1) throw new Error(`place "${loc.anchor.name}" not found`)
        const S = [s.x, s.z], F = [Math.sin(s.heading), Math.cos(s.heading)]
        D = [F[1], -F[0]]; P = [r1(S[0] - F[0] * 4), r1(S[1] - F[1] * 4)]; C = [r1(S[0] + F[0] * 12), r1(S[1] + F[1] * 12)]
        rec.stand = { x: r1(s.x), z: r1(s.z), heading: r3(s.heading), place: s.place, street: s.street }
        if (loc.anchor.type === 'place') front = { cam: [r1(S[0] - F[0] * 5), r1(S[1] - F[1] * 5)], target: [r1(S[0] + F[0] * 25), r1(S[1] + F[1] * 25)] }
        const away = [r1(S[0] - F[0] * 12), r1(S[1] - F[1] * 12)]
        pre.push(`tp ${away[0]} ${away[1]} ${r3(s.heading)}`, 'wait 0.5')
        await runSteps(g, pre.slice(-2))
        if (loc.anchor.type === 'plate') C = [r1(S[0]), r1(S[1])]
      }
      rec.steps.push(...pre)
      rec.setup = pre.slice()
      rec.cam = { P, D: D.map(r3), C, dy }
      for (const v of viewSteps(loc, P, D, C, dy, half, front, weather, i)) {
        const steps = [...(v.hud ? ['hud on'] : []), ...v.steps, `wait ${v.wait || 0.6}`]
        await runSteps(g, steps)
        const file = `shots/${id}-${loc.slug}-${v.name}.jpg`
        await g.page.screenshot({ path: path.join(dir, file), type: 'jpeg', quality: opts.jpeg })
        const s = await g.snap()
        const after = [...(v.hud ? ['hud off'] : []), ...(v.after || [])]
        if (after.length) await runSteps(g, after)
        rec.views.push({ name: v.name, steps: [...steps, `shot ${id}-${v.name}`, ...after] })
        rec.steps.push(...steps, `shot ${id}-${v.name}`, ...after)
        const shot = { id: `${id}-${v.name}`, location: loc.slug, name: loc.name, kind: loc.kind, district: loc.district, view: v.name, hour: v.hour || DAY, rain: !!v.rain, client, shot: file, cam: v.steps.find((x) => x.startsWith('photo')), player: { x: s.x, z: s.z }, place: s.place, street: s.street, snap_district: s.district, fps: s.fps }
        rec.shots.push(file); manifest.shots.push(shot)
      }
      console.log(`${id} ${loc.slug}  ${rec.shots.length} shots  (${Math.round((Date.now() - t0) / 1000)} s)`)
    } catch (e) {
      rec.errors.push(String(e).slice(0, 300))
      console.log(`${id} ${loc.slug}  FAILED: ${String(e).slice(0, 200)}`)
      await g.page.close().catch(() => {}); g = null
    }
    rec.errors.push(...log.slice(errs0))
    manifest.locations.push(rec)
    if (i % 10 === 9) save()
  }
  if (g) await g.page.close().catch(() => {})
  manifest.seconds = Math.round((Date.now() - t0) / 1000)
  manifest.finished = new Date().toISOString()
  save()
  // the whole batch as one scenario, which hw.mjs can run as it stands
  fs.writeFileSync(path.join(dir, 'batch.hw'), `# patrol ${opts.batch} (${client}): ${manifest.locations.length} locations, generated by patrol.mjs\n` + manifest.locations.map((l) => `# ${l.id} ${l.name}\n` + l.steps.join('\n')).join('\n') + '\n')
  await contactSheets(browser, base, dir, manifest, opts.perSheet)
  await browser.close()
  server.close()
  const failed = manifest.locations.filter((l) => l.errors.length)
  console.log(`patrol ${opts.batch} [${client}]: ${manifest.locations.length} locations, ${manifest.shots.length} shots, ${manifest.seconds} s, ${failed.length} with errors -> ${dir}`)
  for (const l of failed) console.log(`  ! ${l.id} ${l.slug}: ${l.errors[0]}`)
}

// one sheet per few locations: a band per location with its views side by side
async function contactSheets(browser, base, dir, manifest, per) {
  const rel = path.relative(OUT, dir)
  fs.mkdirSync(path.join(dir, 'sheets'), { recursive: true })
  const locs = manifest.locations.filter((l) => l.shots.length)
  const page = await browser.newPage({ viewport: { width: 1920, height: 1080 } })
  for (let k = 0; k * per < locs.length; k++) {
    const part = locs.slice(k * per, k * per + per)
    const html = `<!doctype html><style>body{margin:0;background:#111;font:bold 15px monospace;color:#fff;width:1920px}h2{margin:0;padding:3px 6px;font-size:16px;background:#333}.row{display:grid;grid-template-columns:repeat(4,480px)}figure{margin:0;position:relative}img{width:480px;display:block}figcaption{position:absolute;left:5px;top:3px;text-shadow:0 0 4px #000,0 0 4px #000}</style>` +
      part.map((l) => `<h2>${l.id} ${l.name} &middot; ${l.district} &middot; ${l.at.join(', ')}</h2><div class=row>` + l.shots.map((f) => `<figure><img src="/__out/${rel}/${f}"><figcaption>${path.basename(f, '.jpg').slice(4)}</figcaption></figure>`).join('') + '</div>').join('')
    const name = `sheet-${String(k + 1).padStart(3, '0')}`
    fs.writeFileSync(path.join(dir, 'sheets', name + '.html'), html)
    await page.goto(`${base}/__out/${rel}/sheets/${name}.html`, { waitUntil: 'load' })
    await page.screenshot({ path: path.join(dir, 'sheets', name + '.jpg'), type: 'jpeg', quality: 85, fullPage: true })
    fs.rmSync(path.join(dir, 'sheets', name + '.html'))
  }
  await page.close()
}

// ------------------------------------------------------------------ findings -> report.html
const esc = (s) => String(s ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c])
function report(batch) {
  const dir = path.join(PATROL, batch)
  const f = JSON.parse(fs.readFileSync(path.join(dir, 'findings.json'), 'utf8'))
  const m = fs.existsSync(path.join(dir, 'manifest.json')) ? JSON.parse(fs.readFileSync(path.join(dir, 'manifest.json'), 'utf8')) : null
  const SEV = { high: 0, med: 1, low: 2 }
  const list = (f.findings || []).slice().sort((a, b) => SEV[a.severity] - SEV[b.severity])
  const count = (k) => Object.entries(list.reduce((o, x) => ((o[x[k]] = (o[x[k]] || 0) + 1), o), {})).map(([a, b]) => `${esc(a)} ${b}`).join(' &middot; ')
  const body = list.map((x) => {
    const where = x.where && x.where.length ? x.where : [{ location: x.location, view: x.view, shot: x.shot }]
    return `<section class="${esc(x.severity)}"><h2><span class=sev>${esc(x.severity)}</span> <span class=cat>${esc(x.category)}</span> ${esc(x.id)} ${esc(x.title || '')}</h2><p>${esc(x.description)}</p>` +
      `<p class=code>Code: ${esc(x.code)}</p>${x.task ? `<p class=code>Task: ${esc(x.task)}${x.scenario ? ' &middot; scenario ' + esc(x.scenario) : ''}</p>` : ''}` +
      `<div class=shots>${where.map((w) => `<a href="${esc(w.shot)}"><img loading=lazy src="${esc(w.shot)}"><span>${esc(w.location)} &middot; ${esc(w.view)}</span></a>`).join('')}</div></section>`
  }).join('\n')
  const html = `<!doctype html><meta charset=utf-8><title>Patrol ${esc(batch)}</title><style>
:root{--bg:#f6f5f2;--fg:#1d1d1b;--mute:#6b6a66;--card:#fff;--line:#ddd;--high:#c0392b;--med:#d68910;--low:#2e86c1}
@media (prefers-color-scheme:dark){:root{--bg:#161616;--fg:#eee;--mute:#999;--card:#222;--line:#333}}
body{margin:0 auto;max-width:1400px;padding:16px;background:var(--bg);color:var(--fg);font:15px/1.4 system-ui,sans-serif}
h1{margin:0 0 4px}section{background:var(--card);border:1px solid var(--line);border-left:6px solid var(--low);border-radius:6px;padding:10px 14px;margin:12px 0}
section.high{border-left-color:var(--high)}section.med{border-left-color:var(--med)}h2{font-size:17px;margin:0 0 6px}
.sev,.cat{font-size:12px;text-transform:uppercase;padding:2px 6px;border-radius:4px;background:var(--line)}.high .sev{background:var(--high);color:#fff}.med .sev{background:var(--med);color:#fff}
.code{color:var(--mute);font:13px ui-monospace,monospace;margin:2px 0}.shots{display:flex;flex-wrap:wrap;gap:8px;margin-top:8px}
.shots a{display:block;width:320px;color:var(--mute);font-size:12px;text-decoration:none}.shots img{width:320px;border-radius:4px;display:block}p{margin:4px 0}</style>
<h1>Patrol ${esc(batch)}</h1><p>${m ? `${esc(m.client)} &middot; ${m.locations.length} locations &middot; ${m.shots.length} shots &middot; ${m.seconds} s &middot; ${esc(m.started)}` : ''}</p>
<p>${list.length} findings: ${count('severity')}<br>${count('category')}</p>${body}`
  fs.writeFileSync(path.join(dir, 'report.html'), html)
  console.log(path.join(dir, 'report.html'))
}

// ------------------------------------------------------------------ one spot as a scenario
// (a manifest without `setup` and `views`: cut its steps at the first camera and at each shot)
function splitViews(l) {
  const AFTER = new Set(['hud off', `time ${DAY}`, 'gfx rain 0', 'gfx wet 0.3'])
  const first = l.steps.findIndex((s) => /^photo -?\d/.test(s) || s === 'hud on' || /^time 2/.test(s) || s === 'gfx rain 1')
  l.setup = l.steps.slice(0, first); l.views = []
  let cur = []
  for (const s of l.steps.slice(first)) {
    if (!cur.done) { cur.push(s); if (s.startsWith('shot ')) { cur.done = true; l.views.push({ name: s.split('-').slice(1).join('-'), steps: cur }) } }
    else if (AFTER.has(s)) cur.push(s)
    else { cur = [s] }
  }
}
function repro(batch, which, view) {
  const m = JSON.parse(fs.readFileSync(path.join(PATROL, batch, 'manifest.json'), 'utf8'))
  const l = m.locations.find((l) => l.slug === which || l.id === which || `${l.id}-${l.slug}` === which) || m.locations.find((l) => l.slug.includes(which))
  if (!l) { console.error(`no location "${which}" in ${batch}`); process.exit(2) }
  let steps = l.steps
  if (view) {
    if (!l.views || !l.views.length) splitViews(l)
    const v = l.views.find((v) => v.name === view)
    if (!v) { console.error(`no view "${view}" at ${l.slug}: ${(l.views || []).map((v) => v.name).join(' ')}`); process.exit(2) }
    steps = [...l.setup, ...v.steps]
  }
  return `# Patrol repro: ${l.name} (${l.district}), ${view || 'every view'}; from batch ${batch} on ${m.client}\n${steps.join('\n')}\n`
}

// ------------------------------------------------------------------ CLI
const argv = process.argv.slice(2)
const flag = (name, dflt) => { const i = argv.indexOf('--' + name); if (i < 0) return dflt; const v = argv[i + 1]; argv.splice(i, 2); return v }
const has = (name) => { const i = argv.indexOf('--' + name); if (i < 0) return false; argv.splice(i, 1); return true }
const rep = flag('report', null), rp = flag('repro', null), sh = flag('sheets', null)
if (rep) report(rep)
else if (rp) process.stdout.write(repro(rp, argv[0], argv[1]))
else if (sh) {
  const dir = path.join(PATROL, sh), m = JSON.parse(fs.readFileSync(path.join(dir, 'manifest.json'), 'utf8'))
  const { server, port } = await serve(), browser = await chromium.launch()
  fs.rmSync(path.join(dir, 'sheets'), { recursive: true, force: true })
  await contactSheets(browser, `http://127.0.0.1:${port}`, dir, m, Number(flag('per-sheet', 4)))
  await browser.close(); server.close()
} else {
  const client = flag('client', process.env.HW_CLIENT || 'webgpu')
  if (!['webgl', 'webgpu'].includes(client)) { console.error('--client webgl|webgpu'); process.exit(2) }
  const [w, h] = flag('size', '1280x720').split('x').map(Number)
  const opts = { client, batch: flag('batch', null), only: flag('only', null), limit: Number(flag('limit', 0)), size: { width: w, height: h }, jpeg: Number(flag('jpeg', 80)), perSheet: Number(flag('per-sheet', 4)), reloadEvery: Number(flag('reload-every', 40)), weather: !has('no-weather'), headed: has('headed'), listOnly: has('list') }
  opts.batch ||= `${client}-${new Date().toISOString().slice(0, 10)}`
  await sweep(opts)
}
