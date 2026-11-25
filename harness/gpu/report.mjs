#!/usr/bin/env node
// Builds harness/out/gpu/report.html: how far the WebGPU client can push the GPU, from the
// measurements gpuprobe.mjs took (copied into harness/gpu/data/) and the research below.
//
//   node harness/gpu/report.mjs [--import harness/out/gpu/data] [--data harness/gpu/data] [--out harness/out/gpu/report.html]
//   node harness/hw.mjs serve 4173   then open http://127.0.0.1:4173/__out/gpu/report.html
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { esc, num, big, load, table, grouped, GROUPS } from './lib.mjs'
import { SECTIONS } from './prose.mjs'
import { quickWins } from './quickwins.mjs'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const argv = process.argv.slice(2)
const flag = (n, d) => { const i = argv.indexOf('--' + n); return i < 0 ? d : argv[i + 1] }
const DATA = path.resolve(flag('data', path.join(HERE, 'data')))
const OUT = path.resolve(flag('out', path.join(HERE, '..', 'out', 'gpu', 'report.html')))
// --import <dir>: copy the probe's files from there (harness/out/gpu/data) into DATA, slimmed to
// what the report reads (the windows' duplicate copies and per-pass lists of the toggles dropped)
const IMPORT = flag('import', '')
if (IMPORT) {
  const slimWindow = (w) => w && { fps: w.fps, frameMs: w.frameMs, wasmMs: w.wasmMs, draws: w.draws, tris: w.tris, gpuMs: w.gpuMs, gpuSpanMs: w.gpuSpanMs, gpuBusyMs: w.gpuBusyMs }
  fs.mkdirSync(DATA, { recursive: true })
  for (const f of fs.readdirSync(IMPORT).filter((f) => f.endsWith('.json') && f !== 'smoke.json')) {
    const r = JSON.parse(fs.readFileSync(path.join(IMPORT, f), 'utf8'))
    for (const s of Object.values(r.spots)) {
      delete s.counted
      if (s.timed) delete s.timed.passes
      for (const t of Object.values(s.toggles || {})) { t.plain = slimWindow(t.plain); t.timed = slimWindow(t.timed) }
    }
    r.errors = (r.errors || []).slice(0, 20)
    fs.writeFileSync(path.join(DATA, f), JSON.stringify(r))
    console.log(`imported ${f}`)
  }
}
const D = load(DATA)

const base = D['baseline'] || D['1280x720']
const tog = D['1280x720']
const low = D['1280x720-low']
const prof = D['profile']
const SPOT_ORDER = ['centre-street', 'centre-aerial', 'wide-aerial', 'estate-night', 'high-street-night', 'fair-crowd', 'harbour-dusk', 'sea-front-fret']
const spots = SPOT_ORDER.filter((k) => base && base.spots[k] && !base.spots[k].failed)
const S = (k) => base.spots[k]
// GPU per frame: busy time (the union of the passes' intervals) when the probe had it
const gpuFrame = (w) => (w.gpuBusyMs ? w.gpuBusyMs.mean : w.gpuSpanMs ? w.gpuSpanMs.mean : null)

// ------------------------------------------------------------------ charts (inline SVG)
// Horizontal bars, one or two series, values in ms against a frame budget line.
function bars(rows, { series, max, budget, unit = 'ms', width = 640 }) {
  const lab = 150, pad = 8, bh = 12, gap = 4, groupH = series.length * (bh + gap) + 10
  const h = rows.length * groupH + 30
  const x = (v) => lab + (Math.min(v, max) / max) * (width - lab - 40)
  let s = `<svg class="chart" viewBox="0 0 ${width} ${h}" role="img" aria-label="${esc(series.map((s) => s.name).join(' and '))} by spot">`
  for (let t = 0; t <= max; t += max > 30 ? 10 : 5) s += `<line class="grid" x1="${x(t)}" x2="${x(t)}" y1="0" y2="${h - 22}"/><text class="tick" x="${x(t)}" y="${h - 8}" text-anchor="middle">${t}</text>`
  if (budget) s += `<line class="budget" x1="${x(budget)}" x2="${x(budget)}" y1="0" y2="${h - 22}"/><text class="tick" x="${x(budget) + 4}" y="10">${budget} ${unit} = 60 fps</text>`
  rows.forEach((r, i) => {
    const y0 = i * groupH + 14
    s += `<text class="lab" x="${lab - pad}" y="${y0 + (series.length * (bh + gap)) / 2}" text-anchor="end" dominant-baseline="middle">${esc(r.label)}</text>`
    series.forEach((se, j) => {
      const v = r.values[j]
      if (v === null || v === undefined) return
      const y = y0 + j * (bh + gap)
      s += `<g class="hit"><title>${esc(r.label)}: ${esc(se.name)} ${num(v, 2)} ${unit}</title><rect class="s${j + 1}" x="${lab}" y="${y}" width="${Math.max(2, x(v) - lab)}" height="${bh}" rx="3"/><text class="val" x="${x(v) + 4}" y="${y + bh / 2}" dominant-baseline="middle">${num(v, 1)}</text></g>`
    })
  })
  s += '</svg>'
  const legend = series.length > 1 ? `<div class="legend">${series.map((se, j) => `<span><i class="s${j + 1}"></i>${esc(se.name)}</span>`).join('')}</div>` : ''
  return legend + s
}

// ------------------------------------------------------------------ measured tables
function budgetTable() {
  return table(
    ['Spot', 'Uncapped fps', 'Frame ms (p95)', 'Wasm ms / frame', 'GPU ms / frame', 'Draws', 'Triangles', 'Passes', 'Scene nodes', 'People', 'Cars'],
    spots.map((k) => {
      const s = S(k), p = s.plain, t = s.timed
      return [`<b>${k}</b><br><small>${esc(s.what)}</small>`, num(p.fps, 0), `${num(p.frameMs.mean)} (${num(p.frameMs.p95)})`, num(p.wasmMs && p.wasmMs.mean), num(gpuFrame(t)), big(p.draws), big(p.tris), num(p.passesPerFrame, 0), s.snap.nodes, s.snap.humans, s.snap.cars]
    }),
  )
}

function budgetChart() {
  const max = Math.ceil(Math.max(...spots.map((k) => Math.max(S(k).plain.frameMs.mean, S(k).plain.wasmMs ? S(k).plain.wasmMs.mean : 0, gpuFrame(S(k).timed) || 0))) / 5) * 5 + 5
  return bars(spots.map((k) => ({ label: k, values: [S(k).plain.wasmMs && S(k).plain.wasmMs.mean, gpuFrame(S(k).timed)] })), { series: [{ name: 'Wasm (CPU) per frame' }, { name: 'GPU per frame' }], max: Math.max(max, 20), budget: 16.7 })
}

function profileTable() {
  if (!prof) return '<p>No profile.</p>'
  const ks = SPOT_ORDER.filter((k) => prof.spots[k] && prof.spots[k].profile && prof.spots[k].profile.frames)
  // (left out: `Mirror::apply` is inlined into the frame system, and the client-systems pattern
  // also matches Bevy's generic material systems over the game's own material types)
  const stages = prof.spots[ks[0]].profile.stages.map(([n]) => n).filter((n) => !/Mirror::apply|lights\/grass/.test(n))
  const rows = stages.map((st) => [st.startsWith('  ') ? `&nbsp;&nbsp;&nbsp;${esc(st.trim())}` : esc(st), ...ks.map((k) => num(prof.spots[k].profile.perFrame[st], 2))])
  rows.push(['<b>Frame (uncapped, profiled build)</b>', ...ks.map((k) => `<b>${num(prof.spots[k].plain.frameMs.mean, 2)}</b>`)])
  return table(['Stage (ms per frame, inclusive)', ...ks], rows, 'num')
}

function topFunctions(k = 'centre-street', n = 18) {
  const p = prof && prof.spots[k] && prof.spots[k].profile
  if (!p) return ''
  const f = p.frames || 1
  return table(['Function (self time)', 'ms / frame'], p.topFunctions.slice(0, n).map(([fn, ms]) => [`<code>${esc(fn.slice(0, 120))}</code>`, num(ms / f, 2)]), 'num')
}

function gameFunctions(k = 'centre-street', n = 20) {
  const p = prof && prof.spots[k] && prof.spots[k].profile
  if (!p || !p.gameInclusive) return ''
  const f = p.frames || 1
  return table(['The game\'s own functions (inclusive)', 'ms / frame'], p.gameInclusive.slice(0, n).map(([fn, ms]) => [`<code>${esc(fn)}</code>`, num(ms / f, 2)]), 'num')
}

function gpuTable() {
  const names = [...GROUPS.map(([n]) => n), 'Other']
  const g = Object.fromEntries(spots.map((k) => [k, grouped(S(k).timed.gpu)]))
  const rows = names.filter((n) => spots.some((k) => g[k][n] > 0.005)).map((n) => [esc(n), ...spots.map((k) => num(g[k][n], 2))])
  rows.push(['<b>Sum of passes</b>', ...spots.map((k) => `<b>${num(S(k).timed.gpuMs, 2)}</b>`)])
  rows.push(['<b>GPU busy (union of the passes)</b>', ...spots.map((k) => `<b>${num(S(k).timed.gpuBusyMs && S(k).timed.gpuBusyMs.mean, 2)}</b>`)])
  rows.push(['GPU span (first pass begun to last ended)', ...spots.map((k) => num(S(k).timed.gpuSpanMs && S(k).timed.gpuSpanMs.mean, 2))])
  return table(['GPU ms per frame', ...spots], rows, 'num')
}

function passTable(k = 'centre-street') {
  const p = S(k).plain.passes.filter((x) => x.draws > 0)
  return table(['Pass', 'Draws', 'Triangles', 'Pipelines set', 'Bind groups set'], p.map((x) => [`<code>${esc(x.label.slice(2))}</code>`, num(x.draws, 0), big(x.tris), num(x.pipes, 0), num(x.binds, 0)]), 'num')
}

function toggleTable(src = tog) {
  if (!src) return ''
  const rows = []
  for (const k of SPOT_ORDER) {
    const s = src.spots[k]
    if (!s || !s.toggles) continue
    for (const [label, t] of Object.entries(s.toggles)) {
      const d = toggleDelta(s, t)
      const dG = gpuFrame(t.timed) !== null && gpuFrame(s.timed) !== null ? gpuFrame(t.timed) - gpuFrame(s.timed) : NaN
      rows.push([k, esc(label), sgn(d.f), sgn(d.w), sgn(dG), sgn(d.d, 0), t.pre ? `${num(t.pre, 1)} / ${num(t.post, 1)}` : '–'])
    }
  }
  return table(['Spot', 'Feature changed', 'Δ frame ms', 'Δ wasm ms', 'Δ GPU busy ms', 'Δ draws', 'Base before / after (ms)'], rows, 'num')
}
// a change against the spot measured just before and after it (A/B/A), or else against the spot's baseline
export function toggleDelta(s, t) {
  if (t.ref) return { f: t.plain.frameMs.mean - t.ref.frame, w: (t.plain.wasmMs?.mean ?? 0) - t.ref.wasm, d: t.plain.draws - t.ref.draws }
  return { f: t.plain.frameMs.mean - s.plain.frameMs.mean, w: (t.plain.wasmMs?.mean ?? 0) - (s.plain.wasmMs?.mean ?? 0), d: t.plain.draws - s.plain.draws }
}
const sgn = (v, d = 2) => (v === null || Number.isNaN(v) ? '–' : (v > 0 ? '+' : '') + Number(v).toFixed(d))

// the run that stands for a canvas size in the sweep: one session's files (sweep-<size>.json) so
// that load from other work on the machine is alike across sizes; else the baseline and loose files
export const sweep = (s) => D['sweep-' + s] || (s === '1280x720' ? D['baseline'] || D['1280x720'] : D[s])
function resTable() {
  const sizes = ['1280x720', '1920x1080', '2560x1440', '3840x2160'].filter((s) => sweep(s))
  const ks = ['centre-street', 'high-street-night', 'harbour-dusk', 'wide-aerial']
  const rows = []
  for (const k of ks) for (const s of sizes) {
    const w = sweep(s).spots[k]
    if (!w || w.failed) continue
    rows.push([k, s, num(w.plain.fps, 0), num(w.plain.frameMs.mean), num(w.plain.wasmMs && w.plain.wasmMs.mean), num(gpuFrame(w.timed)), num(w.timed.gpuMs)])
  }
  return table(['Spot', 'Canvas', 'Uncapped fps', 'Frame ms', 'Wasm ms', 'GPU frame ms', 'Sum of passes ms'], rows, 'num')
}

function retinaTable() {
  const r = D['retina-2560x1440']
  if (!r) return ''
  return table(['Spot', '2560×1440 frame ms (p95)', 'Wasm ms', 'GPU busy ms', 'Texture MB', '720p frame ms (baseline)'], spots.filter((k) => r.spots[k] && !r.spots[k].failed).map((k) => {
    const w = r.spots[k]
    return [k, `${num(w.plain.frameMs.mean)} (${num(w.plain.frameMs.p95)})`, num(w.plain.wasmMs && w.plain.wasmMs.mean), num(gpuFrame(w.timed)), num(w.plain.mem.texMB, 0), num(S(k).plain.frameMs.mean)]
  }), 'num')
}

function lowTable() {
  if (!low) return ''
  // high from the same session as low where there is one
  const hi = sweep('1280x720')
  return table(['Spot', 'High: frame / wasm ms', 'Low: frame / wasm ms', 'High draws', 'Low draws'], spots.filter((k) => low.spots[k] && !low.spots[k].failed && hi.spots[k] && !hi.spots[k].failed).map((k) => {
    const h = hi.spots[k], l = low.spots[k]
    return [k, `${num(h.plain.frameMs.mean)} / ${num(h.plain.wasmMs && h.plain.wasmMs.mean)}`, `${num(l.plain.frameMs.mean)} / ${num(l.plain.wasmMs && l.plain.wasmMs.mean)}`, big(h.plain.draws), big(l.plain.draws)]
  }), 'num')
}

function memTable() {
  const m = S('centre-street').plain.mem
  const fm = Object.entries(m.texMBByFormat).slice(0, 10)
  const dl = base.download || {}
  return {
    vram: table(['Texture format', 'MB (with mips)'], fm.map(([f, mb]) => [`<code>${f}</code>`, num(mb, 0)]).concat([['<b>All textures</b>', `<b>${num(m.texMB, 0)}</b>`], ['Buffers (live, created minus freed)', num(m.bufMB, 0)]]), 'num'),
    dl: table(['Downloaded at start-up', 'MB'], Object.entries(dl).filter(([, v]) => v > 0.05).sort((a, b) => b[1] - a[1]).map(([k, v]) => [esc(k), num(v, 1)]), 'num'),
    m,
  }
}

function adapterBlock() {
  const a = base.adapter
  return `<p><b>${esc(a.info.description || a.info.vendor)}</b> (${esc(a.info.architecture)}), ${esc(a.ua.match(/HeadlessChrome\/[\d.]+/)?.[0] || a.ua)}, ${a.cores} logical cores, cross-origin isolated: ${a.crossOriginIsolated}.</p>
  <details><summary>Adapter features (${a.features.length}) and what the game's device asked for (${a.deviceFeatures.length})</summary>
  <p><b>Adapter:</b> ${a.features.map((f) => `<code>${f}</code>`).join(' ')}</p>
  <p><b>Device (wgpu 30 asks for these):</b> ${a.deviceFeatures.map((f) => `<code>${f}</code>`).join(' ')}</p>
  <p><b>Offered but not used</b> (wgpu's WebGPU backend has no mapping for them): ${a.features.filter((f) => !a.deviceFeatures.includes(f)).map((f) => `<code>${f}</code>`).join(' ')}</p>
  <p><b>Limits:</b> ${Object.entries(a.limits).map(([k, v]) => `<code>${k}</code> ${v}`).join(', ')}</p></details>`
}

const shots = spots.filter((k) => fs.existsSync(path.join(path.dirname(OUT), 'shots', `${k}.png`)))
const gallery = `<div class="shots">${shots.map((k) => `<figure><img src="shots/${k}.png" alt="${esc(S(k).what)}" loading="lazy"><figcaption><b>${k}</b>: ${esc(S(k).what)}</figcaption></figure>`).join('')}</div>`

const ctx = { toggleDelta, sweep, D, base, tog, low, prof, S, spots, gpuFrame, num, big, sgn, esc, table, budgetTable, budgetChart, profileTable, topFunctions, gameFunctions, gpuTable, passTable, toggleTable, resTable, retinaTable, lowTable, memTable, adapterBlock, gallery, grouped }
const body = SECTIONS(ctx)
// the quick wins measured before and after, after the summary
const after = quickWins(ctx)
if (after) body.splice(1, 0, after)
const toc = body.map((s) => `<li><a href="#${s.id}">${esc(s.title)}</a></li>`).join('')

const html = `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>GPU Headroom Report</title>
<style>
:root{--bg:#fcfcfb;--fg:#0b0b0b;--fg2:#52514e;--muted:#8a8984;--line:#e4e3df;--card:#f4f3f0;--accent:#2a78d6;--s1:#2a78d6;--s2:#eb6834;--warn:#b26a00;--good:#007a3d;color-scheme:light}
@media (prefers-color-scheme:dark){:root:not([data-theme="light"]){--bg:#1a1a19;--fg:#f0efec;--fg2:#c3c2b7;--muted:#8f8e86;--line:#343431;--card:#232321;--accent:#3987e5;--s1:#3987e5;--s2:#d95926;--warn:#e0a03a;--good:#3fbf7f;color-scheme:dark}}
:root[data-theme="dark"]{--bg:#1a1a19;--fg:#f0efec;--fg2:#c3c2b7;--muted:#8f8e86;--line:#343431;--card:#232321;--accent:#3987e5;--s1:#3987e5;--s2:#d95926;--warn:#e0a03a;--good:#3fbf7f;color-scheme:dark}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--fg);font:15px/1.55 system-ui,-apple-system,"Segoe UI",sans-serif}
main{max-width:1100px;margin:0 auto;padding:24px 16px 80px}h1{font-size:28px;margin:8px 0 4px}h2{font-size:21px;margin:40px 0 8px;padding-top:12px;border-top:1px solid var(--line)}h3{font-size:16px;margin:24px 0 6px}
p,li{color:var(--fg)}small,.sub{color:var(--fg2)}a{color:var(--accent)}code{font:12.5px ui-monospace,Menlo,monospace;background:var(--card);padding:1px 4px;border-radius:4px;word-break:break-word}
.tw{overflow-x:auto;margin:10px 0 16px}table{border-collapse:collapse;font-size:13px;min-width:100%}th,td{border-bottom:1px solid var(--line);padding:5px 8px;text-align:left;vertical-align:top}th{color:var(--fg2);font-weight:600;background:var(--card);position:sticky;top:0}
table.num td:not(:first-child){font-variant-numeric:tabular-nums}
.card{background:var(--card);border-radius:10px;padding:14px 16px;margin:14px 0}.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(180px,1fr));gap:10px;margin:16px 0}.kpi{background:var(--card);border-radius:10px;padding:12px}.kpi b{display:block;font-size:24px}.kpi span{color:var(--fg2);font-size:13px}
.tag{display:inline-block;font-size:11.5px;padding:1px 7px;border-radius:9px;border:1px solid var(--line);color:var(--fg2);margin-right:4px}
.chart{width:100%;max-width:760px;height:auto;display:block}.chart .grid{stroke:var(--line)}.chart .budget{stroke:var(--fg2);stroke-dasharray:4 3}.chart .tick,.chart .val{font-size:10.5px;fill:var(--fg2)}.chart .lab{font-size:11.5px;fill:var(--fg)}.chart .s1{fill:var(--s1)}.chart .s2{fill:var(--s2)}.chart .hit:hover rect{opacity:.8}
.legend{display:flex;gap:14px;font-size:12.5px;color:var(--fg2);margin:6px 0}.legend i{display:inline-block;width:10px;height:10px;border-radius:2px;margin-right:5px;vertical-align:-1px}.legend i.s1{background:var(--s1)}.legend i.s2{background:var(--s2)}
.shots{display:grid;grid-template-columns:repeat(auto-fill,minmax(250px,1fr));gap:10px}.shots img{width:100%;border-radius:6px;display:block}.shots figure{margin:0}.shots figcaption{font-size:12px;color:var(--fg2)}
.item{border-left:3px solid var(--line);padding:2px 0 2px 12px;margin:14px 0}.item h4{margin:0 0 4px;font-size:15px}.item dl{display:grid;grid-template-columns:150px 1fr;gap:2px 10px;margin:4px 0;font-size:13.5px}.item dt{color:var(--fg2)}.item dd{margin:0}
nav ol{columns:2;font-size:14px}@media(max-width:640px){nav ol{columns:1}.item dl{grid-template-columns:1fr}}
details{margin:8px 0}summary{cursor:pointer;color:var(--fg2)}
</style></head><body><main>
<h1>How far can we push the GPU on WebGPU?</h1>
<p class="sub">Chore-A-Gry's Bevy 0.20.1 client: measured on the Mac Studio (${esc(base.adapter.info.description)}), ${esc(base.when.slice(0, 10))}. Built by <code>harness/gpu/report.mjs</code> from <code>harness/gpu/data/*.json</code> (taken by <code>harness/gpu/gpuprobe.mjs</code>).</p>
<nav><ol>${toc}</ol></nav>
${body.map((s) => `<section id="${s.id}"><h2>${esc(s.title)}</h2>${s.html}</section>`).join('\n')}
</main></body></html>`
fs.mkdirSync(path.dirname(OUT), { recursive: true })
fs.writeFileSync(OUT, html)
console.log(`-> ${OUT} (${(html.length / 1024).toFixed(0)} kB)`)
