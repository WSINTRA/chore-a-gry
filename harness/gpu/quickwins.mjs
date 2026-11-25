// "After the quick wins" (harness/tasks/gpu.md GP1-GP6, GP18): the spots measured with the build
// before them and after them on the same day, A/B/A toggles that put each change back on the
// build after, and the MacBook Air (the author's low-end machine). Data files: base-720,
// after-720, base-4k, after-4k, base-720@2x, after-720@2x, after-720-png (Studio); mba-base-720,
// mba-after-720, mba-after-720@2x (MacBook Air).
export function quickWins(c) {
  const { D, num, big, table, esc, gpuFrame, toggleDelta } = c
  const sgn = (v, d = 2) => (v === null || v === undefined || Number.isNaN(v) ? '–' : (v > 0 ? '+' : '') + Number(v).toFixed(d))
  const ORDER = ['centre-street', 'centre-aerial', 'wide-aerial', 'estate-night', 'high-street-night', 'fair-crowd', 'harbour-dusk']
  const ok = (d, k) => d && d.spots[k] && !d.spots[k].failed && d.spots[k].plain
  const busy = (s) => (s.timed ? gpuFrame(s.timed) : null)
  // one row per spot: frame, wasm, GPU busy, draws, texture MB, before -> after
  const compare = (a, b) => table(
    ['Spot', 'Frame ms', 'Wasm ms', 'GPU busy ms', 'Draws', 'Texture MB'],
    ORDER.filter((k) => ok(a, k) && ok(b, k)).map((k) => {
      const x = a.spots[k], y = b.spots[k]
      const cell = (p, q, d = 2) => `${num(p, d)} → <b>${num(q, d)}</b> <small>(${sgn(q - p, d)})</small>`
      return [k, cell(x.plain.frameMs.mean, y.plain.frameMs.mean), cell(x.plain.wasmMs?.mean, y.plain.wasmMs?.mean), cell(busy(x), busy(y)), cell(x.plain.draws, y.plain.draws, 0), cell(x.plain.mem.texMB, y.plain.mem.texMB, 0)]
    }),
    'num',
  )
  const toggles = (src) => {
    if (!src) return '<p>Not measured.</p>'
    const rows = []
    for (const k of ORDER) {
      const s = src.spots[k]
      if (!s || !s.toggles) continue
      for (const [label, t] of Object.entries(s.toggles)) {
        const d = toggleDelta(s, t)
        const dG = t.timed && s.timed && gpuFrame(t.timed) !== null && gpuFrame(s.timed) !== null ? gpuFrame(t.timed) - gpuFrame(s.timed) : NaN
        rows.push([k, esc(label), sgn(d.f), sgn(d.w), sgn(dG), sgn(d.d, 0), `${num(t.pre, 1)} / ${num(t.post, 1)}`])
      }
    }
    return table(['Spot', 'Put back as it was', 'Δ frame ms', 'Δ wasm ms', 'Δ GPU busy ms', 'Δ draws', 'Base before / after (ms)'], rows, 'num')
  }
  const fmt = (d, k = 'centre-street') => (ok(d, k) ? d.spots[k].plain.mem : null)
  const memRows = () => {
    const runs = [['Before (PNG)', D['base-720']], ['After, KTX2 (BC7/BC5)', D['after-720']], ['After, ?tex=png', D['after-720-png']]].filter(([, d]) => fmt(d))
    const formats = [...new Set(runs.flatMap(([, d]) => Object.keys(fmt(d).texMBByFormat)))].filter((f) => runs.some(([, d]) => (fmt(d).texMBByFormat[f] || 0) >= 1))
    const rows = formats.map((f) => [`<code>${f}</code>`, ...runs.map(([, d]) => num(fmt(d).texMBByFormat[f] || 0, 0))])
    rows.push(['<b>All textures</b>', ...runs.map(([, d]) => `<b>${num(fmt(d).texMB, 0)}</b>`)])
    return table(['Texture memory at centre-street, 1280×720 (MB)', ...runs.map(([n]) => n)], rows, 'num')
  }
  const dlRows = () => {
    const runs = [['Before', D['base-720']], ['After', D['after-720']]].filter(([, d]) => d && d.download)
    const keys = [...new Set(runs.flatMap(([, d]) => Object.keys(d.download)))].filter((k) => runs.some(([, d]) => (d.download[k] || 0) > 0.05))
    const rows = keys.map((k) => [esc(k), ...runs.map(([, d]) => num(d.download[k] || 0, 1))])
    rows.push(['<b>All</b>', ...runs.map(([, d]) => `<b>${num(Object.values(d.download).reduce((a, b) => a + b, 0), 1)}</b>`)])
    rows.push(['Ready in (s, cold, local)', ...runs.map(([, d]) => num(d.loadSecs, 1))])
    return table(['Downloaded at start-up (MB, as stored: before any HTTP compression)', ...runs.map(([n]) => n)], rows, 'num')
  }
  const shotPairs = (dirA, dirB, ks) => `<div class="shots">${ks.map((k) => `<figure><img src="${dirA}/${k}.png" loading="lazy" alt="${k} before"><figcaption><b>${k}</b>, before</figcaption></figure><figure><img src="${dirB}/${k}.png" loading="lazy" alt="${k} after"><figcaption><b>${k}</b>, after</figcaption></figure>`).join('')}</div>`
  if (!D['after-720']) return null
  return {
    id: 'after',
    title: 'After the quick wins (GP2–GP6, GP18)',
    html: `
<p>The same seven spots with the build before the quick wins (<code>base-*</code>) and after them (<code>after-*</code>), on the Mac Studio the same afternoon while other agents were building on it (so single numbers carry ±1 ms of noise; the A/B/A tables, which measure each change against the spot just before and just after it, are the better guide). Then the MacBook Air M2 (16 GB), the author's low-end machine, in Playwright's Chromium (no Chrome is installed on it), 3-second windows.</p>
<h3>What changed</h3>
<ul>
<li><b>GP2, render resolution</b> (<code>webgpu/src/screen.rs</code>): the page's <code>devicePixelRatio</code> is capped before the engine starts (default 1 device pixel to a CSS pixel and 2.1 million pixels; <code>?dpr=</code>, <code>?mpix=</code>, <code>gfx dpr</code>, <code>gfx mpix</code>), and winit sizes the canvas from it. Found on the way: in the harness's headless Chromium the build before already drew a ratio-2 window at its CSS size (winit took the canvas's device-pixel size from the ResizeObserver, which reported CSS pixels there), so <code>base-720@2x</code> is not a Retina frame; the row <i>dpr uncapped</i> below (ratio 2 forced) is what a browser that reports device pixels would draw.</li>
<li><b>GP3, sun-shadow casters</b> (<code>webgpu/src/mirror.rs</code>, <code>shadow_free</code>): the flat ground of a cell (tarmac, paving, setts, grass, fields, sand, banks), glowing things (lamp lanterns, police lights, job beams) and the middle and far forms of trees cast no sun shadow, and small things (people, cars, street furniture: no side over 6 m) cast only within 60 m of the camera. <code>gfx shadow_cull 0</code> and <code>gfx shadow_small 0</code> put them back. At <code>centre-street</code> the last cascade's draws fell from 861 to 484 and all four cascades' from 1,313 to 806.</li>
<li><b>GP18, lights at night</b> (<code>webgpu/src/lights.rs</code>): contact shadows from the nearest two lamps or headlamps only (<code>contact_n</code>); lamp reach measured at 40 m and 30 m (<code>lamp_range</code>): 30 m saved nothing measurable at 4K, so the 40 m sodium pools stay.</li>
<li><b>GP4, sky light probe</b> (<code>webgpu/src/sky.rs</code>, <code>probe_gate</code>): the camera's <code>GeneratedEnvironmentMapLight</code> is taken off between changes of the sky (hour, haze and fog, a 40 m change of height), with 3 frames on after a change and 3 in every 120 as a safety net; the filtered maps keep lighting the scene in between.</li>
<li><b>GP6, CAS and a 3D LUT</b> (<code>webgpu/src/grade.rs</code>, <code>grade.wesl</code>, <code>tools/maps/src/grade.rs</code>): Bevy's contrast-adaptive sharpening at 0.5 after TAA; a 32³ grade after tone mapping, neutral and a late-90s print shipped (<code>gfx grade 0|1|2</code>, <code>gfx grade_k</code>).</li>
<li><b>GP5, KTX2</b> (<code>tools/maps/src/ktx.rs</code>, <code>webgpu/src/mats.rs</code>): BC7 (colour, roughness) and BC5 (normal maps), and ASTC 4×4, zstd-packed, mips made offline as the client made them; the client picks BC where the GPU samples it, else ASTC, else the PNGs (<code>?tex=</code>).</li>
</ul>
<h3>Mac Studio, 1280×720</h3>${compare(D['base-720'], D['after-720'])}
<h3>Mac Studio, 3840×2160</h3>${compare(D['base-4k'], D['after-4k'])}
<h3>Mac Studio, 1280×720 window at device pixel ratio 2</h3>${compare(D['base-720@2x'], D['after-720@2x'])}
<h3>MacBook Air M2, 1280×720</h3>
<p>Read these with care: the two runs were taken half an hour apart on a fanless laptop, whose frame times wander by several milliseconds from one window to the next (p95 frames of 100–250 ms in both; <code>wide-aerial</code> was 20 ms in one run and 37 ms in the other with nothing changed there). The A/B/A tables below, measured within seconds, are what the MacBook Air numbers in <code>tasks/gpu.md</code> come from.</p>${compare(D['mba-base-720'], D['mba-after-720'])}
<h3>Each change put back, A/B/A</h3>
<p>Positive numbers are what the change saves (putting it back costs that much).</p>
<h4>Mac Studio, 1280×720</h4>${toggles(D['after-720'])}
<h4>Mac Studio, 3840×2160</h4>${toggles(D['after-4k'])}
<h4>Mac Studio, ratio-2 window</h4>${toggles(D['after-720@2x'])}
<h4>MacBook Air, 1280×720</h4>${toggles(D['mba-after-720'])}
<h4>MacBook Air, ratio-2 window</h4>${toggles(D['mba-after-720@2x'])}
<h3>Texture memory and download</h3>
<p>The shipped textures (colour atlases and the models' maps) went from ~490 MB to ~105 MB of BC7/BC5 (ASTC: the same); what is left in RGBA8 and RG8 (~135 MB) is the textures the game generates in code, which stay uncompressed, and the rest is render targets, which grow with the window. The download is ~7 MB smaller (the PNGs were already compressed; block-compressed data packs less well under zstd) and the page is ready ~0.6 s sooner on the Studio (no PNG decoding or mip-making in wasm).</p>${memRows()}${dlRows()}
<h3>Before and after</h3>${shotPairs('quick/base', 'quick/after', ORDER)}
`,
  }
}
