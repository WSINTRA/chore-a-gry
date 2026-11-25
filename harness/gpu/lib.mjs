// Helpers for report.mjs: reading the probe's measurements and turning them into tables.
import fs from 'node:fs'
import path from 'node:path'

export const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c])
export const num = (x, d = 1) => (x === null || x === undefined || Number.isNaN(x) ? '–' : Number(x).toFixed(d))
export const big = (x) => (x >= 1e6 ? (x / 1e6).toFixed(2) + ' M' : x >= 1e3 ? (x / 1e3).toFixed(1) + ' k' : String(Math.round(x)))

export function load(dir) {
  const out = {}
  for (const f of fs.readdirSync(dir).filter((f) => f.endsWith('.json'))) out[f.replace(/\.json$/, '')] = JSON.parse(fs.readFileSync(path.join(dir, f), 'utf8'))
  return out
}

export function table(head, rows, cls = '') {
  return `<div class="tw"><table class="${cls}"><thead><tr>${head.map((h) => `<th>${h}</th>`).join('')}</tr></thead><tbody>${rows.map((r) => `<tr>${r.map((c) => `<td>${c}</td>`).join('')}</tr>`).join('')}</tbody></table></div>`
}

// GPU time grouped into what the reader thinks in, from Bevy's pass labels
export const GROUPS = [
  ['Sun shadows (4 cascades)', /shadow_directional/],
  ['Spot/point light shadows (headlamps)', /shadow_(spot|point)/],
  ['Depth prepass (+normals, motion)', /prepass/],
  ['Opaque main pass', /main_opaque/],
  ['Transparent + transmissive (water, glass, fire)', /main_transparent|main_transmissive/],
  ['Sky light probe refresh (env map from atmosphere)', /lightprobe/],
  ['Atmosphere LUTs + sky', /atmosphere|render_sky|environment_pass/],
  ['SSAO', /ssao/],
  ['Bloom', /bloom/],
  ['TAA', /taa/],
  ['Clustering (lights)', /cluster/],
  ['Mesh preprocessing (GPU transforms)', /preprocess|bin unpacking|mesh_preprocessing/],
  ['Tonemapping, upscaling, other post', /tonemapping|upscaling|post|fxaa|smaa|cas|contrast_adaptive|colour_grade/],
]
export function grouped(gpu) {
  const g = Object.fromEntries(GROUPS.map(([n]) => [n, 0]))
  g.Other = 0
  for (const p of gpu || []) {
    const hit = GROUPS.find(([, re]) => re.test(p.label))
    g[hit ? hit[0] : 'Other'] += p.ms
  }
  return g
}
