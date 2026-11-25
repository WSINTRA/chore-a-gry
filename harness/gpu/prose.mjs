// The words of the GPU report (report.mjs). Numbers come from the measurements through `c`, so a
// re-run of gpuprobe.mjs and report.mjs keeps the text and the tables in step; judgements that
// depend on a number say which one.
export function SECTIONS(c) {
  const { S, num, big, sgn, table, D, tog, gpuFrame } = c
  const has = (k) => c.spots.includes(k)
  const F = (k) => (has(k) ? S(k).plain.frameMs.mean : NaN)
  const W = (k) => (has(k) && S(k).plain.wasmMs ? S(k).plain.wasmMs.mean : NaN)
  const R = (size, k) => { const d = c.sweep(size); return d && d.spots[k] && d.spots[k].plain ? d.spots[k].plain.frameMs.mean : NaN }
  const T = (k, label, src = tog) => {
    const s = src && src.spots[k]
    const t = s && s.toggles && s.toggles[label]
    if (!t) return { f: NaN, w: NaN, d: NaN }
    return c.toggleDelta(s, t)
  }
  const T4 = (k, label) => T(k, label, D['3840x2160-toggles'])
  const pass = (k, re) => (has(k) ? S(k).plain.passes.filter((p) => re.test(p.label)) : [])
  const sum = (a, f) => a.reduce((s, x) => s + f(x), 0)
  const shadowDraws = sum(pass('centre-street', /shadow_directional/), (p) => p.draws)
  const shadowTris = sum(pass('centre-street', /shadow_directional/), (p) => p.tris)
  const allDraws = has('centre-street') ? S('centre-street').plain.draws : NaN
  const allTris = has('centre-street') ? S('centre-street').plain.tris : NaN
  const c3 = pass('centre-street', /cascade_3/)[0] || { draws: NaN, tris: NaN }
  const mem = c.memTable()
  const tex = mem.m.texMB
  const rgba = (mem.m.texMBByFormat['rgba8unorm-srgb'] || 0) + (mem.m.texMBByFormat['rgba8unorm'] || 0)
  const rg = mem.m.texMBByFormat['rg8unorm'] || 0
  const dl = c.base.download || {}
  const dlAssets = Object.values(dl).reduce((a, b) => a + b, 0)
  const P = c.prof && c.prof.spots['centre-street'] && c.prof.spots['centre-street'].profile
  const st = (n) => (P ? P.perFrame[n] : NaN)
  const worst = c.spots.reduce((a, k) => (F(k) > F(a) ? k : a), c.spots[0])
  const best = c.spots.reduce((a, k) => (F(k) < F(a) ? k : a), c.spots[0])
  // which spots the GPU is level with the frame at (busy within 85% of it), and which it is well under
  const G = (k) => (has(k) ? gpuFrame(S(k).timed) : NaN)
  // the main thread's cost of one more draw, from the two shadow-reach changes at the town centre
  const perDraw = (() => {
    const a = T('centre-street', 'sun shadows to 40 m'), b = T('centre-street', 'sun shadows to 600 m')
    const xs = [a, b].filter((t) => Math.abs(t.d) > 100).map((t) => (1000 * t.f) / t.d)
    return xs.length ? xs.reduce((s, x) => s + x, 0) / xs.length : NaN
  })()
  const item = (title, tags, rows) => `<div class="item"><h4>${title}</h4>${tags.map((t) => `<span class="tag">${t}</span>`).join('')}<dl>${rows.map(([k, v]) => `<dt>${k}</dt><dd>${v}</dd>`).join('')}</dl></div>`
  const ms = (x, d = 1) => `${num(x, d)} ms`

  return [
    {
      id: 'summary',
      title: 'The short answer',
      html: `
<div class="kpis">
 <div class="kpi"><b>${num(F(best), 1)}–${num(F(worst), 1)} ms</b><span>uncapped frame at 1280×720 over eight heavy spots (${num(1000 / F(worst), 0)}–${num(1000 / F(best), 0)} fps); 60 fps is 16.7 ms</span></div>
 <div class="kpi"><b>CPU first, GPU close</b><span>one wasm thread sets the pace where much is drawn (Bevy's render world and the browser calls); at night, on water and from the air the GPU is level with it</span></div>
 <div class="kpi"><b>${big(allDraws)} draws</b><span>a frame in the town centre, ${num((100 * shadowDraws) / allDraws, 0)}% of them in the four sun shadow cascades</span></div>
 <div class="kpi"><b>${num(R('3840x2160', 'high-street-night') / R('1280x720', 'high-street-night') || F('high-street-night') && R('3840x2160', 'high-street-night') / F('high-street-night'), 1)}×</b><span>how much longer the wet night street's frame gets from 720p to 4K: night, rain and water are where the GPU starts to bind</span></div>
 <div class="kpi"><b>${num(tex, 0)} MB</b><span>of textures in GPU memory, all uncompressed RGBA8/RG8; ${num(dlAssets, 0)} MB downloaded at start-up</span></div>
</div>
<p><b>Headroom.</b> On the Mac Studio at 1280×720 every spot measured runs between ${num(1000 / F(worst), 0)} and ${num(1000 / F(best), 0)} fps uncapped: ${num(16.7 - F(worst), 1)} to ${num(16.7 - F(best), 1)} ms spare against 60 fps. The GPU is busy for this share of each frame: ${[...c.spots].sort((a, b) => G(a) / F(a) - G(b) / F(b)).map((k) => `${k} ${num((100 * G(k)) / F(k), 0)}%`).join(', ')}. Where many things are drawn (the fair, the town centre) the CPU is clearly the limit, and the town centre's frame grows only from ${ms(R('1280x720', 'centre-street') || F('centre-street'))} to ${ms(R('3840x2160', 'centre-street'))} when the canvas grows nine times (720p to 4K). At night, on the water and in the wide views the GPU is level with the CPU already at 720p. (These GPU times were taken while other agents shared the GPU, so they are an upper bound; the time inside the game's <code>requestAnimationFrame</code> callback also includes waiting on the GPU when it is behind, which is why it tracks the frame everywhere.)</p>
<p><b>The bottleneck</b> is Bevy's render world on wasm's single thread: extracting ~${big(S('centre-street').snap.nodes)} scene nodes into the render world, preparing, queueing and encoding ~${big(allDraws)} draws, and the wasm→JavaScript→WebGPU call for each of them (${P ? `${ms(st('bevy extract (to render world)'), 1)} extract, ${ms(st('bevy render graph run (encode)'), 1)} encoding, ${ms(st('JS glue (__wbg)'), 1)} in the JS glue` : 'see the profile'} per frame in the town centre). The game's own simulation and posing are ${ms(st('core App::frame (sim + posing)'), 1)} of it. Draw count is the lever: the four sun shadow cascades are ${num((100 * shadowDraws) / allDraws, 0)}% of draws and ${num((100 * shadowTris) / allTris, 0)}% of the ${big(allTris)} triangles a frame, and pulling the shadows in to 40 m saved ${ms(-T('centre-street', 'sun shadows to 40 m').w, 1)} of wasm a frame. Measured both ways (shadows in to 40 m, out to 600 m), <b>each draw costs the main thread about ${num(perDraw, 1)} µs</b> on this machine, all of Bevy's per-draw work and the browser call together: ${big(allDraws)} draws are ~${ms((perDraw * allDraws) / 1000, 1)} of the frame.</p>
<p><b>Where the GPU binds</b> is fill rate at night and on water: the wet High Street at night goes from ${ms(R('1280x720', 'high-street-night') || F('high-street-night'))} at 720p to ${ms(R('2560x1440', 'high-street-night'))} at 1440p and ${ms(R('3840x2160', 'high-street-night'))} at 4K, the harbour from ${ms(R('1280x720', 'harbour-dusk') || F('harbour-dusk'))} to ${ms(R('3840x2160', 'harbour-dusk'))}. A Retina Mac draws at device pixels, so a full-window game on the author's own screen is already at 1440p–4K. On an integrated GPU, which has a tenth or less of an M2 Ultra's throughput, that is where frames will be lost first.</p>
<p><b>What to do</b>, in short: (1) cap the render resolution on high-DPI screens; (2) cut what casts sun shadows; (3) stop refiltering the sky's light probe every frame; (4) ship compressed textures (KTX2: BC on desktop, ASTC on Apple and mobile); (5) sharpen after TAA and grade through a LUT for the 1990s print look. Over weeks: halve the CPU frame by drawing fewer things (crowd and car levels of detail, static cells), volumetric sea fret round the sodium lamps, better wet roads, and the skin and hair shading for Ladjo. Over months: lighting baked into the procedural town (both clients get it), the simulation in a worker, and GPU-driven rendering once wgpu exposes what Chrome is shipping. Meshlets, ray tracing, bindless probes and decals, and Bevy's GPU culling are not available on the web today.</p>`,
    },
    {
      id: 'where',
      title: 'Where we are: the pipeline and what it costs',
      html: `
<h3>The frame, pass by pass</h3>
<p>One frame of the WebGPU client at the town centre, in Bevy's order, as the probe saw it (${num(S('centre-street').plain.passesPerFrame, 0)} passes, ${num(S('centre-street').plain.submitsPerFrame, 0)} submits a frame):</p>
<ol>
<li><b>Compute, every frame:</b> mesh preprocessing (transforms on the GPU; Bevy's GPU <i>culling</i> is not available on the web), light clustering (Bevy's GPU clustering), the atmosphere's lookup tables, and the sky light probe: the atmosphere is rendered into a cubemap and filtered into radiance and irradiance maps (<code>lightprobe_*</code>) <i>every frame</i>, although the hour moves slowly.</li>
<li><b>Sun shadows:</b> four cascades of 2048², first cascade to 14 m, last to 240 m; at night, the shadow of the nearest pair of headlamps (one spot light).</li>
<li><b>Depth prepass</b> with normals and motion vectors (needed by SSAO, TAA, the contact shadows, the wet-ground reflections).</li>
<li><b>SSAO</b> (Bevy's visibility-bitmask AO, a GTAO descendant: compute, three passes). Bevy's documentation still says SSAO is not supported on WebGPU; it is, and runs here.</li>
<li><b>Opaque pass:</b> Bevy's PBR with this game's extensions (wet ground with its own screen-space reflections, foliage in the wind, car paint and glass, the characters' skin and cloth), clustered forward lights (up to 86 street lamps, shop fronts, head and tail lamps at high quality), contact shadows from near lamps.</li>
<li><b>Sky, transmissive and transparent:</b> the atmosphere behind everything, the water (blended over the bed, its own reflections), glass, fire and smoke sprites.</li>
<li><b>Post:</b> TAA, bloom (a first pass plus 7 down and 7 up), tonemapping (ACES fitted) with colour grading, upscaling to the canvas.</li>
</ol>
${c.gallery}
<h3>Budget at each heavy spot (1280×720, best of three windows)</h3>
${c.budgetTable()}
${c.budgetChart()}
<p class="sub">"Wasm ms" is the time the page spends inside the game's <code>requestAnimationFrame</code> callback: Bevy's update, the core's simulation and posing, the render world, command encoding and every WebGPU call, and any wait when the browser's command queue to the GPU is full. "GPU ms" is the GPU's busy time a frame: the union of every pass's interval, from timestamp queries the probe adds to every pass (other agents were using the GPU too, so this is an upper bound). Where the GPU bar is well short of the wasm bar the CPU sets the pace; where they meet, both do.</p>

<h3>Where the wasm frame goes</h3>
<p>Chrome's sampling profiler over a build with symbols (the same code, not stripped). Stages are inclusive and overlap: the render graph run contains the wgpu calls, which contain the JS glue.</p>
${c.profileTable()}
<details><summary>The hottest functions in the town centre (self time)</summary>${c.topFunctions()}</details>
<details><summary>The game's own systems in the town centre (inclusive time)</summary>${c.gameFunctions()}</details>
<p>Reading it: about two thirds of the frame is Bevy's render world (extract, prepare, queue, encode) and its calls into the browser. The parts that scale with the number of <i>drawn things</i> (the mesh allocator's hash lookups, <code>RenderMeshInstances</code>, bind group and draw calls through <code>wasm-to-js</code>) dominate the list; the core's own frame (<code>App::frame</code>: the simulation, ${ms(st('  core sim'), 1)}, of which people walking and colliding with the town, <code>Sim::ped_update</code> and <code>World::collide_circle_at</code>, are most; the posing, ${ms(st('  core render posing'), 1)}) is ${ms(st('core App::frame (sim + posing)'), 1)} in all, and ~0.2 ms of it is the harness's own snapshot, which real play does not pay. On native Bevy this work is spread over threads and pipelined with the next frame; on wasm it is not (Bevy's multithreaded executor and pipelined rendering are native-only).</p>

<h3>Draws and triangles by pass (town centre)</h3>
${c.passTable()}
<p>${num((100 * shadowDraws) / allDraws, 0)}% of draws and ${num((100 * shadowTris) / allTris, 0)}% of triangles are sun shadows; the last cascade alone (to 240 m) draws ${num(c3.draws, 0)} times and ${big(c3.tris)} triangles. The prepass and the opaque pass draw the same ~${num(pass('centre-street', /early prepass/)[0]?.draws, 0)} things twice. Bevy instances identical meshes with identical materials automatically, so the town's cells (one merged mesh per material per 80 m cell) are one draw per material each, and cars' wheels and doors, people's parts and props batch where they share a mesh.</p>

<h3>Where the GPU frame goes</h3>
<p>Per pass, from timestamps. <b>Treat these as relative, not absolute.</b> Other agents were running browser scenarios on the Studio throughout (load averages 30–57 on 24 cores), the GPU was shared, and on Apple's tiled GPUs a pass's begin and end timestamps include time spent waiting behind other work, so passes overlap and the sum overstates the frame (see the last two rows). The many small bloom passes are inflated most. The resolution sweep below is the trustworthy measure of GPU load.</p>
${c.gpuTable()}

<h3>The cost of each feature</h3>
<p>Each feature turned off (or changed) alone with <code>gfx</code>, measured A/B/A: the spot as it stands just before and just after (last column), the change compared with their mean. At 720p a change in the frame is mostly a change in CPU time (draws, lights, materials to prepare); the 4K table below shows GPU cost. Differences under ~0.5 ms at 720p and ~2 ms at 4K are within the noise of a shared machine; the GPU busy column compares with the spot's own timed window, not A/B/A, and is noisier still.</p>
${c.toggleTable()}
${D['3840x2160-toggles'] ? `<h3>The same at 4K (3840×2160), where the GPU binds</h3>${c.toggleTable(D['3840x2160-toggles'])}` : ''}

<h3>Resolution: fill rate</h3>
<p>One session (the first run, all sizes back to back), so the sizes compare with each other; its 720p figures differ a little from the baseline above.</p>
${c.resTable()}
<p>The town centre and the wide aerial are CPU-bound up to 1440p and only start to feel the canvas at 4K. The wet High Street at night and the harbour at dusk are not: wet-ground reflections, water, ${'86'} clustered lights, bloom and TAA over every pixel make them GPU-bound from about 1440p on this machine. A Retina display doubles both axes: a 1280×720 CSS window is 2560×1440 pixels to the GPU.</p>

<h3>Every spot at 2560×1440 (a 1280×720 window on a Retina screen)</h3>
<p>Taken last, when other work on the machine was heaviest, so these frames are pessimistic against the 720p baseline beside them; the GPU busy column is what to read.</p>
${c.retinaTable()}

<h3>Low quality</h3>
${c.lowTable()}
<p><code>?quality=low</code> drops reflections, puddles, wind, grass tufts, contact and headlamp shadows and most lights; it saves a little CPU (fewer lights and grass meshes) and much GPU at night, but barely changes the draw count by day: the shadows and the town are the same.</p>

<h3>Memory and download</h3>
<div class="kpis"><div class="kpi"><b>${num(tex, 0)} MB</b><span>textures (with mips), ${num(rgba, 0)} MB of it RGBA8 colour and roughness, ${num(rg, 0)} MB RG8 normal maps</span></div><div class="kpi"><b>${num(mem.m.texMBByFormat['depth32float'], 0)} MB</b><span>depth: four 2048² cascades, the prepass, a headlamp's shadow</span></div>${(() => { const k4 = D['3840x2160-toggles'] && D['3840x2160-toggles'].spots['centre-street']; return k4 && k4.plain ? `<div class="kpi"><b>+${num(k4.plain.mem.texMB - tex, 0)} MB</b><span>more texture memory at 4K than at 720p (${num(k4.plain.mem.texMB, 0)} MB): the HDR target, depth, the prepass's normals and motion, TAA's history, bloom and SSAO all scale with the canvas, another reason for item 1's cap</span></div>` : '' })()}
<div class="kpi"><b>${num(dlAssets, 0)} MB</b><span>assets downloaded before play (+ 7.8 MB gzipped wasm, 31 MB raw); ready in ${num(c.base.loadSecs, 1)} s from a local server</span></div></div>
${mem.vram}
${mem.dl}
<p>Nothing is compressed on the GPU. Every shipped atlas is a PNG decoded in wasm, its mip chain built on the CPU (<code>mats.rs</code>), and uploaded as RGBA8. Block compression would cut colour and roughness to a quarter (BC7/ASTC 4×4: 1 byte a texel) and normal maps to half (BC5/EAC RG: 1 byte), from ${num(rgba + rg, 0)} MB to about ${num(rgba / 4 + rg / 2, 0)} MB, and skip the CPU mip building at start-up. Buffer memory is reported by the probe as created minus freed; the browser frees some only when collected, so the ~${num(mem.m.bufMB, 0)} MB it shows is an upper bound.</p>

<h3>What machine this was, and what the floor is</h3>
${c.adapterBlock()}
<p>The Mac Studio's M2 Ultra is not the player's machine. Its GPU has ~27 TFLOPS and 800 GB/s; an M1/M2 MacBook Air has 2.6–3.6 TFLOPS, Intel Iris Xe ~2.1 TFLOPS on shared memory, a 2018 UHD 620 ~0.4 TFLOPS. On the CPU side the gap is smaller: one M2 Ultra performance core is perhaps 1.2–1.5× a 2022 mid-range laptop core and 2× a 2018 one. Rough extrapolation from these measurements: a mid-range 2022 laptop would spend ~10–15 ms of CPU a frame at 720p (playable at 60 fps on the light spots, ~45–60 on the fair and the aerials), and its integrated GPU would be the limit at night and on water well before 1080p. These are estimates; task GP1 is to measure the floor on the author's MacBook Air and an Intel/Chromebook laptop with the same probe.</p>`,
    },
    {
      id: 'web-vs-native',
      title: 'What WebGPU in browsers allows today, against native',
      html: `
<p>As of November 2026. "Bevy on web" is what Bevy 0.20.1 with wgpu 30 can use in a browser; a browser feature is no use to this game until wgpu's WebGPU backend maps it (its list is fixed: 16 features).</p>
${table(['Capability', 'Native (Metal/Vulkan/DX12) with Bevy', 'Browsers today', 'Bevy 0.20.1 on web (this game)'], [
  ['Shipping', '—', 'Chrome/Edge 113+ (Win, macOS, ChromeOS), Android 121+, Linux (Intel Gen12+, 144); Safari 26 (macOS, iOS, iPadOS, visionOS); Firefox 141 Windows, 147 macOS (Apple Silicon); ~83% of visitors get an adapter', 'yes; WebGL2 client is the fallback'],
  ['Threads', 'multithreaded ECS, pipelined rendering', 'wasm threads with SharedArrayBuffer only when the page is cross-origin isolated (COOP/COEP headers)', '<b>single thread</b>: <code>multi_threaded</code> and pipelined rendering are native-only; wgpu web objects are not Send'],
  ['wasm SIMD / memory', '—', 'SIMD128 everywhere; relaxed SIMD Chrome/Firefox; memory64 Chrome 133+, Firefox 134+, Safari behind a flag; 4 GB wasm32 heap', 'wasm32, 4 GB heap'],
  ['Call overhead', 'direct driver calls', 'every call wasm → JS → GPU process (Dawn wire / WebKit IPC); render bundles amortise it', 'every draw crosses wasm→JS; no render bundles in Bevy; measured ~2 ms/frame of glue at 2,000 draws'],
  ['Timestamp queries', 'yes (Bevy diagnostics on Vulkan/DX12)', 'Chrome: yes, quantised to 100 µs unless developer features are on; Safari: exposed by WebKit on Metal (shipping status unverified); Firefox: unverified', 'requested by wgpu; Bevy records CPU time only on WebGPU. This report injected its own'],
  ['Indirect draws', 'yes, multi-draw-indirect(-count)', 'drawIndirect core; <code>indirect-first-instance</code> ~100%; multi-draw-indirect only as Chrome-experimental behind a flag (gpuweb#2315 still a draft)', 'MDI emulated as a loop of single indirect draws; no saving'],
  ['GPU culling (Bevy)', 'frustum + occlusion culling on GPU', 'needs immediates (push constants): Chrome ships them in 149–150', '<b>preprocessing only</b>: culling needs IMMEDIATES (not mapped by wgpu 30) and 12 storage textures per stage (Chrome on this Mac reports 8)'],
  ['Bindless / binding arrays', 'yes', 'not in WebGPU 1.0; proposals in design (2026)', 'none: no reflection probes, irradiance volumes, clustered decals, light cookies, bindless material slabs'],
  ['Subgroups', 'yes', 'Chrome 134+ (67% of adapters)', 'not mapped by wgpu 30'],
  ['f16 in shaders', 'yes', 'Chrome 120+ (94%), Safari on Apple Silicon', 'requested (<code>shader-f16</code>)'],
  ['64-bit atomics', 'yes (meshlets)', 'no', 'no'],
  ['Ray tracing / mesh shaders', 'Solari (Vulkan, now Metal); mesh shaders', 'no', 'no'],
  ['Texture compression', 'all formats', 'BC on desktop (87%); ETC2/ASTC on Apple and mobile (49%); Apple Silicon Macs expose BC and ASTC', 'all three requested; the game ships none'],
  ['MSAA', '2/4/8×', '1 or 4 only', 'off (TAA instead)'],
  ['Storage buffers / textures per stage', 'large', 'default 8 / 4; real adapters ≥10 (98%) / ≥8 (94%)', 'this Mac in Chrome: 10 / 8'],
  ['Max buffer / binding size', 'GBs', 'default 256 / 128 MiB; real ≥2 GB on 76%', '4 GB here'],
  ['Memory budget', 'driver queries', 'no API; out-of-memory errors or a lost device', 'none'],
  ['Compute', 'yes', 'yes', 'yes: atmosphere, SSAO, clustering, preprocessing, light probes'],
  ['Volumetric fog, auto exposure, DoF, SSR (deferred), OIT, forward decals, motion blur', 'yes', '—', 'yes on WebGPU (not WebGL2)'],
])}
<p class="sub">Sources: gpuweb implementation status wiki (Oct 2026); Chrome "What's new in WebGPU" 120–146; web3dsurvey.com; MDN GPUSupportedLimits; wgpu v30 <code>backend/webgpu.rs</code>; Bevy 0.20.1 sources (<code>gpu_preprocessing.rs</code>, <code>ssao/mod.rs</code>, <code>light_probe/*.rs</code>, <code>meshlet/mod.rs</code>, <code>bevy_tasks</code>), Bevy 0.16 and 0.20 release notes; WebKit <code>HardwareCapabilities.mm</code>. Full list at the end.</p>
<h3>How far shipping WebGPU work pushes it</h3>
<ul>
<li><b>Babylon.js</b> "snapshot rendering" records a whole scene into render bundles once, which is how it gets tens of thousands of objects past the per-call cost; its own forum says tens of thousands of plain draw calls a frame are not sustainable.</li>
<li><b>three.js</b> WebGPURenderer with render bundles: 8,000 meshes from 23.7 to 15.9 ms a frame.</li>
<li><b>Unity 6</b> ships a WebGPU backend (with a compatibility-mode fallback); missing: async compute, wave intrinsics, 64-bit integers.</li>
<li><b>nanite-webgpu</b> (Scthe): a hand-written meshlet LOD hierarchy and software rasteriser in WebGPU drawing scenes of hundreds of millions to 1.7 billion triangles: virtual geometry is possible on the web, but not through Bevy, and only as a large bespoke renderer.</li>
<li>Gaussian splatting viewers and path tracers in WebGPU compute show raw compute throughput is there; what the web lacks is the binding model and threading, not shader power.</li>
</ul>`,
    },
    {
      id: 'quick',
      title: 'Quick wins (days)',
      html: `
<p>Small, low-risk, each with how to measure it with <code>harness/gpu/gpuprobe.mjs</code> (spot names as in the tables) and a scenario for the look. Ordered by payoff for this game.</p>
${item('1. Cap the render resolution on high-DPI screens', ['GPU', 'night, water', 'top 5'], [
  ['Gain', `The wet night street goes ${ms(R('1280x720', 'high-street-night') || F('high-street-night'))} → ${ms(R('2560x1440', 'high-street-night'))} → ${ms(R('3840x2160', 'high-street-night'))} from 720p to 1440p to 4K. A Retina screen renders at device pixels, so capping the internal resolution (e.g. at 1440p, or a scale of 0.75 above it, TAA keeping edges clean) keeps the GPU-heavy scenes under the CPU's frame time on the author's machine and is the single biggest lever on integrated GPUs.`],
  ['Cost', 'Half a day to a day: a <code>?scale=</code> setting and a cap in <code>webgpu/src/lib.rs</code> (the window\'s scale-factor override, or a render target with an upscale), defaulting by canvas size.'],
  ['Risk', 'Low: softer image at the cap; add CAS (item 5) to compensate.'],
  ['WebGL parity', 'None needed; the same cap is worth having there.'],
  ['Measure', '<code>gpuprobe --size 2560x1440 --spots high-street-night,harbour-dusk</code> before and after; scenario <code>night</code>, <code>water</code> for the look.'],
])}
${item('2. Cut what casts sun shadows', ['CPU', 'every daytime spot', 'top 5'], [
  ['Gain', `Shadows are ${num((100 * shadowDraws) / allDraws, 0)}% of draws (${num(shadowDraws, 0)} a frame in the centre); pulling them in to 40 m saved ${ms(-T('centre-street', 'sun shadows to 40 m').w)} of wasm in the centre and ${ms(-T('fair-crowd', 'sun shadows to 40 m').w)} at the fair, and pushing them to 600 m cost ${ms(T('centre-street', 'sun shadows to 600 m').w)}. Keep 240 m but stop the far cascade drawing small things: far stand-ins, middle and far tree LODs, street furniture and kerbs beyond ~60 m as <code>NotShadowCaster</code> (the core's per-node <code>shadows</code> flag already exists), and consider 3 cascades. Expected: 1–2 ms of CPU a frame by day, the same draws again in GPU vertex work.`],
  ['Cost', 'One to two days: flags in <code>core/src/render.rs</code> / <code>town/dress.rs</code> for the far forms, cascade settings in <code>sky.rs</code>.'],
  ['Risk', 'Distant shadows thin out; at 150–240 m they are mostly lost in the haze already. Check the aerials (<code>new-aerial</code>, <code>views</code>).'],
  ['WebGL parity', 'Shared: the flag is in the core; the WebGL client has one cascade and benefits too.'],
  ['Measure', 'Draws in <code>shadow_directional_light_1_cascade_3</code> and wasm ms at <code>centre-street</code>, <code>fair-crowd</code>, <code>wide-aerial</code>.'],
])}
${item('3. Refilter the sky light probe only when the sky changes', ['GPU, fixed cost', 'top 5'], [
  ['Gain', 'Every frame Bevy renders the atmosphere into a 128² cubemap and filters radiance and irradiance maps from it, plus the atmosphere lookup tables: a fixed cost that does not shrink with resolution, which matters most on integrated GPUs. The hour moves a degree of sun in minutes. On the Studio the timestamps put it among the largest compute passes; on a weak GPU it is likely 1–3 ms.'],
  ['Cost', 'Hours for <code>AtmosphereEnvironmentMapLight { size: 64×64 }</code>; one to two days to run the probe node only when the hour, weather or indoors changes (Bevy 0.20 has no setting for this: a small plugin that swaps the probe for a captured, filtered map between updates).'],
  ['Risk', 'Low: reflections in paint and glass come from it; check <code>materials</code>, <code>haze</code>, <code>dusk</code> for banding at 64².'],
  ['WebGL parity', 'None (WebGL has a painted sky).'],
  ['Measure', 'The <code>lightprobe_*</code> and <code>atmosphere_luts</code> rows of the GPU table at every daytime spot.'],
])}
${item('4. Ship compressed textures (KTX2)', ['memory, start-up', 'top 5'], [
  ['Gain', `GPU texture memory ${num(rgba + rg, 0)} → ~${num(rgba / 4 + rg / 2, 0)} MB for the colour, roughness and normal maps; no PNG decode and mip building in wasm at start-up (the slowest part of loading), so faster to play. Download roughly unchanged (zstd-packed blocks are about PNG's size). Lets a low-memory laptop or phone hold the whole town.`],
  ['Cost', 'Two to four days: <code>tools/maps</code> writes <code>.ktx2</code> (BC7 + BC5 for desktop, ASTC 4×4 for Apple/mobile; ETC2 fallback) next to the PNGs; <code>mats.rs</code> picks the format from the adapter\'s features (Bevy\'s <code>ktx2</code> and <code>zstd</code> features are already on). Generated textures (<code>tex.rs</code>) stay RGBA8.'],
  ['Risk', 'Block artefacts in atlases with hard edges; the character ID pass (red of the roughness map, read nearest) must stay uncompressed.'],
  ['WebGL parity', 'WebGL keeps its compiled-in PNGs; the WebGPU assets are already a separate folder.'],
  ['Measure', 'Texture MB by format in the probe, <code>node load.mjs --client webgpu</code> for start-up.'],
])}
${item('5. Sharpen after TAA, and grade through a LUT', ['look', 'top 5'], [
  ['Gain', 'TAA softens brick, slate and signs; contrast-adaptive sharpening (<code>ContrastAdaptiveSharpening</code>, in <code>bevy_anti_alias</code>, works on WebGPU and WebGL) restores them for one full-screen pass (well under 0.1 ms on the Studio). A 3D LUT after tonemapping gives the late-90s print look (warm sodium, cyan-green shadows, muted greens) in one texture lookup; grade it once in an image editor from a game frame.'],
  ['Cost', 'Hours for CAS; one to two days for a LUT pass (a post node after tonemapping, the LUT as a 32³ texture) and the grade itself.'],
  ['Risk', 'Halos with too much sharpening; a LUT fights the existing per-hour <code>ColorGrading</code> unless one of them is kept neutral.'],
  ['WebGL parity', 'Fyrox has a colour-grading LUT too: the same LUT file can serve both.'],
  ['Measure', 'Scenarios <code>materials</code>, <code>night</code>, <code>haze</code>; the probe\'s frame time for the cost.'],
])}
${item('6. Make the night\'s lights cheaper per pixel', ['GPU', 'night'], [
  ['Gain', `Every lamp within 40 m marches the depth buffer for its contact shadows, per pixel. At 4K the estate at night spends ${ms(-T4('estate-night', 'lights').f)} of its ${ms(D['3840x2160-toggles']?.spots['estate-night']?.plain.frameMs.mean)} frame on the street lamps, shop fronts and headlamps as lights, and ${ms(-T4('estate-night', 'contact').f)} on contact shadows (screen-space shadows marched per light). Shorter ranges (fewer lights per cluster), contact shadows only from the nearest one or two lamps and the headlamps, and a dimmer fill instead of a light for the far lamps' pools would roughly halve both. At 720p the same changes are worth ${ms(-T('estate-night', 'lights').f)} and ${ms(-T('estate-night', 'contact').f)}: small, because there the CPU leads.`],
  ['Cost', 'One to two days in <code>webgpu/src/lights.rs</code>: today every lamp, headlamp and roof light within 40 m has <code>contact_shadows_enabled</code> (line ~154); make it the nearest two, and shorten the ranges.'],
  ['Risk', 'Lamp pools shrink; judge the sodium pools on <code>night</code> and <code>dusk</code>.'],
  ['WebGL parity', 'None: WebGL has a handful of lights.'],
  ['Measure', '<code>gpuprobe --size 3840x2160 --toggles --spots estate-night,high-street-night</code>.'],
])}
<h3>Also evaluated</h3>
${table(['Idea', 'Verdict', 'Measured or expected', 'WebGL'], [
  ['GTAO/SSAO', 'Already GTAO-class (Bevy\'s visibility-bitmask AO, quality High). Use <code>Medium</code> above 1440p and at low quality; keep High at 720p–1080p, where it is free.', `off: ${sgn(T('centre-street', 'ssao').f)} ms at 720p, ${sgn(T4('centre-street', 'ssao').f)} ms at 4K (centre), ${sgn(T4('estate-night', 'ssao').f)} ms at 4K (estate at night)`, 'not possible (no depth texture)'],
  ['TAA plus sharpening', 'Keep TAA; add CAS (item 5).', `TAA off: ${sgn(T('centre-street', 'taa').f)} ms at 720p, ${sgn(T4('centre-street', 'taa').f)} ms at 4K`, 'FXAA only'],
  ['Better shadow cascades', 'Fewer casters (item 2) before more resolution; <code>ShadowFilteringMethod::Temporal</code> with TAA for softer sodium-lit edges costs nothing.', `40 m: ${sgn(T('centre-street', 'sun shadows to 40 m').w)} ms CPU, ${sgn(T('centre-street', 'sun shadows to 40 m').d, 0)} draws`, 'one cascade'],
  ['Bloom tuning', 'Mostly look: the sea fret wants wider, softer lamp halos (more <code>low_frequency_boost</code>). Bevy skips bloom at intensity 0, so by day the figure below is the whole of bloom\'s 15 passes (at night <code>sky.rs</code> adds 0.08, so <code>gfx bloom 0</code> leaves it on and the night figure is noise). Fewer mips at low quality and above 1440p.', `bloom off: ${sgn(T4('centre-street', 'bloom').f)} ms at 4K, ${sgn(T('centre-street', 'bloom').f)} ms at 720p (centre, noon)`, 'Fyrox bloom'],
  ['Auto exposure', 'Not yet: the hand-made exposure by hour is tuned; auto exposure (compute, WebGPU-only) would help only going indoors (the warehouse) and risks pumping under police lights.', 'not measured', 'no'],
  ['Contact shadows', 'Expensive at night: Bevy marches the depth buffer per pixel for every light that casts them. Keep them for the sun and the nearest one or two lamps, or half resolution; see item 6.', `off: ${sgn(T('estate-night', 'contact').f)} ms at 720p, ${sgn(T4('estate-night', 'contact').f)} ms at 4K (estate at night)`, 'no'],
  ['Decals for grime and puddles', 'Bevy\'s <code>ForwardDecal</code> works on WebGPU (needs the depth prepass and MSAA off: both true here). Clustered decals do not (bindless). A week for oil stains, kerb grime, damp patches; puddles stay in <code>ground.wesl</code>.', 'one draw per decal material', 'bake into textures, or skip'],
  ['LOD and impostor tuning', 'Trees switch at 85/200 m, the far map is its own low form; the CPU cost is in what is near. Tighten the people and car levels of detail instead (medium, M1).', '—', 'shared (core)'],
  ['Mesh instancing', 'Already automatic (same mesh + material = one instanced draw); cells are unique merged meshes. No quick gain.', '—', '—'],
  ['Vertex format', 'Positions, normals, UVs, tangents as f32 (48 bytes a vertex): packing would save memory and bandwidth but Bevy\'s standard attributes fix the formats. Later.', '—', '—'],
])}`,
    },
    {
      id: 'medium',
      title: 'Medium (weeks)',
      html: `
${item('M1. Halve the CPU frame: fewer drawn things', ['CPU', 'the main lever'], [
  ['Why', `The frame is the wasm frame, and its render-world part scales with drawn entities. The fair with ${S('fair-crowd').snap.humans} people runs at ${ms(F('fair-crowd'))} against ${ms(F('centre-street'))} in the centre; each person is 11 rigid parts or a skinned mesh on 11+ bone entities, each car body, wheels, doors and lamps.`],
  ['What', `Levels of detail for people and cars beyond ~25–40 m (one skinned mesh with fewer bones, posed every 2nd–4th frame; the far car already has a simple form), merged static props per cell, and nothing that is not seen spawned at all (the core already streams cells). Target: draws from ~2,000 to ~1,000 in the centre, which at ~${num(perDraw, 1)} µs a draw is ~${ms(perDraw, 1).replace(' ms', '')} ms of CPU, plus the extraction and transform work of the entities that go (people are 11+ entities each): 2–4 ms in all.`],
  ['Where', '<code>core/src/render.rs</code> (<code>build_human</code>, <code>build_car</code>, <code>sync_props</code>), <code>core/src/crowd.rs</code>; the client only mirrors.'],
  ['WebGL', 'Shared: the core does it, both clients gain.'],
  ['Measure', 'wasm ms and draws at <code>fair-crowd</code>, <code>centre-street</code>, <code>centre-aerial</code>.'],
])}
${item('M2. Sea fret you can see the lamps through (volumetric fog)', ['look', 'GPU'], [
  ['Why', 'The signature of the setting: sodium lamps haloed in a sea fret. The atmosphere\'s fog today is a height fog in the sky\'s scattering medium; it has no light shafts.'],
  ['What', 'Bevy\'s <code>VolumetricFog</code> + <code>FogVolume</code> (WebGPU-only on the web) over the low ground by the sea when <code>fog</code> is up, <code>VolumetricLight</code> on the nearest 4–8 lamps and the headlamps. Its froxel ray march costs per volumetric light: budget it like the lamps.'],
  ['Where', '<code>webgpu/src/sky.rs</code>, <code>lights.rs</code>.'],
  ['WebGL', 'None; keeps the height fog. Accept the divergence: it is look, not play.'],
  ['Measure', '<code>sea-front-fret</code> at 1440p; scenarios <code>haze</code>, <code>night</code> with <code>gfx fog 4</code>.'],
])}
${item('M3. Wet roads that mirror properly', ['look', 'GPU'], [
  ['Why', `The wet night street is the most GPU-bound place measured (${ms(R('3840x2160', 'high-street-night'))} at 4K); its reflections are a fixed-step march in <code>ground.wesl</code> (28 steps).`],
  ['What', 'A min-depth (Hi-Z) pyramid from one compute pass so the march takes big steps, a roughness-dependent blur of the reflected colour, reprojection of last frame\'s colour (TAA\'s history) so lamps\' streaks are stable. Bevy\'s own SSR needs the deferred path; the custom one fits the forward renderer.'],
  ['WebGL', 'Keeps darken-and-gloss.'],
  ['Measure', '<code>high-street-night</code> at 1440p and 4K, toggle <code>ssr</code>; scenario <code>wet</code>.'],
])}
${item('M4. Street lamps: more of them as lights, cheaper', ['look', 'CPU+GPU'], [
  ['Why', `Lights are clustered (Bevy's GPU clustering on WebGPU). Turning all lights off at the estate saved ${ms(-T('estate-night', 'lights').f)} at 720p; doubling the budget cost ${ms(T('estate-night', 'lights x2').f)} at 720p and ${ms(T4('estate-night', 'lights x2').f)} at 4K.`],
  ['What', 'Raise the lamp budget at high quality, shorter ranges, sodium colour from a spectral lookup; light cookies for the lamp\'s pool are not on the web (bindless), so shape the pool in the ground shader.'],
  ['WebGL', 'Fyrox lights a handful; keep the emissive lamps.'],
  ['Measure', '<code>estate-night</code>, <code>high-street-night</code>, toggles <code>lights</code>, <code>lights x2</code>.'],
])}
${item('M5. Light for the estates and interiors without probes', ['look'], [
  ['Why', 'Bevy\'s reflection probes and irradiance volumes do not run on the web (binding arrays; irradiance volumes are compiled out on wasm). Only the camera\'s environment map works.'],
  ['What', 'Swap the camera\'s environment map going indoors (a captured, filtered cubemap of the warehouse) and a coarse grid of baked L1 spherical-harmonic probes per cell in a storage buffer, read by the game\'s own extended materials (ground, characters, paint already extend the standard one). Bridges to the long-term GI below.'],
  ['WebGL', 'Bake into vertex colours (the long-term route).'],
  ['Measure', 'Scenarios <code>warehouse</code>, <code>estate</code>, <code>backyards</code>.'],
])}
${item('M6. Water', ['look'], [
  ['What', 'Use the Hi-Z march of M3 for the harbour, a fallback to the sky probe where the march misses, foam from depth, and the fret\'s colour. Planar reflections (Bevy 0.20 has a mirror example) would draw the scene twice: too costly for a CPU-bound game.'],
  ['Measure', '<code>harbour-dusk</code>; scenario <code>water</code>.'],
])}
${item('M7. Skin and hair for Ladjo and the cast', ['look', 'characters'], [
  ['What', 'The player already has a skin and cloth material (<code>character.wesl</code>: scattering, sheen, tweed). Extend it to the townspeople as their bakes get an ID pass, and add hair: alpha-tested cards with TAA-friendly dithering (MSAA is off, so no alpha-to-coverage) and an anisotropic highlight. GPU cost is small (few characters close up); the work is in the bakes.'],
  ['WebGL', 'Standard material; acceptable.'],
  ['Measure', '<code>ladjo-ref</code>, <code>faces</code>; <code>fair-crowd</code> for the cost of many.'],
])}
${item('M8. Crowds at the fair', ['CPU'], [
  ['What', `Part of M1, aimed at the fair: background people as instanced figures posed on the GPU from a small set of baked loops (vertex animation textures), only the near dozen fully simulated and posed. The fair today costs ${ms(F('fair-crowd') - F('centre-street'))} more than the town centre.`],
  ['WebGL', 'Needs a WebGL2 vertex-texture path; or keep the full figures there with fewer of them.'],
  ['Measure', '<code>fair-crowd</code> with 40, 80, 160 extra people.'],
])}`,
    },
    {
      id: 'long',
      title: 'Long term (months), and what is not viable on the web',
      html: `
${item('L1. Lighting baked into the procedural town (GI that works on the web)', ['look', 'both clients', 'bet 1'], [
  ['Why', 'Ray-traced GI (Bevy\'s Solari) is native-only and screen-space GI is noisy and costly on the GPUs that matter. The town is generated in code, so its lighting can be generated with it.'],
  ['What', 'When a cell is built, compute per-vertex sky visibility and one bounce of sky and sun light (a few hundred rays per vertex on the CPU, cached per cell, or in a compute pass on WebGPU), and per-cell L1 probes for moving things. Dark closes and yards, light bouncing off pale walls, warm interiors at night. The estates and back alleys gain most.'],
  ['Cost', 'Six to ten weeks.'],
  ['WebGL', 'Shared: vertex colours work in Fyrox too. The strongest case for the clients converging.'],
])}
${item('L2. A CPU frame half what it is: the simulation in a worker, render bundles for the static town', ['CPU', 'bet 2'], [
  ['Why', `The single wasm thread is the limit by day. Bevy will not run multithreaded in the browser soon (wgpu web objects are not Send). The core's own frame (simulation and posing) is ${ms(st('core App::frame (sim + posing)'), 1)} of the town centre's ${ms(c.prof && c.prof.spots['centre-street'] ? c.prof.spots['centre-street'].plain.frameMs.mean : NaN, 1)}: that much can move off the main thread; the rest is Bevy and stays.`],
  ['What', 'Run the core simulation (<code>chore_core</code>) in a Web Worker with its own wasm instance and hand the scene changes over through a SharedArrayBuffer (the page must be served cross-origin isolated: COOP/COEP headers, or a service-worker shim on hosts that cannot set them); draw the static cells from render bundles recorded once per cell (a custom render node), so a static draw no longer crosses into JavaScript each frame.'],
  ['Cost', 'Two to three months; the render bundle work fights Bevy\'s phases and may wait for upstream.'],
  ['WebGL', 'The worker split helps both; bundles are WebGPU-only.'],
])}
${item('L3. GPU-driven rendering when wgpu catches up', ['GPU+CPU', 'bet 3: watch, then adopt'], [
  ['Why', 'Bevy\'s GPU culling and indirect drawing would take most per-draw CPU work off the frame, but on the web it needs immediates (Chrome ships them in 149–150, wgpu 30 does not map them) and 12 storage textures per stage (Chrome on this Mac reports 8). Multi-draw-indirect is still an experiment.'],
  ['What', 'Track wgpu\'s WebGPU backend and Bevy\'s <code>GpuPreprocessingSupport</code>; when the culling mode turns on in the browser, add a depth prepass occlusion test and drop CPU frustum culling.'],
  ['Cost', 'Weeks once available; nothing now.'],
])}
${item('L4. Streaming and texture memory', ['memory'], [
  ['What', 'Sparse textures and bindless, which virtual texturing needs, are not on the web. A hand-made virtual texture (an indirection texture and a page atlas in the game\'s own shaders) is possible but large; for an atlas-and-procedural game KTX2 plus per-cell mip streaming (drop the top mips of cells far away) gets most of it.'],
])}
${item('L5. Animation on the GPU for crowds', ['CPU'], [
  ['What', 'Compute skinning and posing are possible on WebGPU (compute and storage buffers are there); the saving is the CPU posing, so it belongs with M8\'s baked loops rather than a general compute animation system.'],
])}
${item('L6. A render-graph restructure', ['—'], [
  ['Verdict', 'Little to gain until GPU-driven rendering works: the passes are Bevy\'s, the prepass is needed by SSAO, TAA, contact shadows and the wet-ground march, and the deferred path (which Bevy\'s SSR needs) would change every material extension. Revisit with L3.'],
])}
<h3>Not viable on the web (today, and why)</h3>
${table(['Feature', 'Why not', 'Instead'], [
  ['Meshlets / virtual geometry (Bevy)', '64-bit texture atomics, subgroups and immediates; Bevy says Vulkan and Metal only', 'Not needed: the town is low-poly and procedural'],
  ['Ray tracing, Solari, RT GI or reflections', 'No ray queries in WebGPU', 'L1, M3'],
  ['Mesh shaders', 'Not in WebGPU', '—'],
  ['Bevy GPU occlusion culling, multi-draw-indirect', 'Immediates not mapped by wgpu 30; storage texture limit; MDI emulated', 'L3 when available; M1 now'],
  ['Reflection probes, irradiance volumes, clustered decals, light cookies, bindless material slabs', 'Binding arrays (bindless) are not in WebGPU', 'Camera env map swap, own SH probe grid (M5), forward decals'],
  ['Bevy multithreading, pipelined rendering', 'Native-only; wgpu web objects not Send', 'Worker for the simulation (L2)'],
  ['MSAA 8×, DLSS', 'WebGPU allows 1 or 4 samples; DLSS needs NVIDIA on Vulkan', 'TAA + CAS'],
  ['GPU memory budget queries', 'No API', 'Stay well under: compress textures (item 4)'],
  ['Bevy\'s GPU timing diagnostics', 'Bevy records CPU time only on WebGPU', '<code>harness/gpu/gpuprobe.mjs</code>'],
])}`,
    },
    {
      id: 'webgl',
      title: 'The WebGL client: what each WebGPU-only feature costs in parity',
      html: `
<p>WebGL2 cannot read the depth buffer as a texture in Bevy's or Fyrox's forward path, has no compute and no storage buffers, and the Fyrox client is the reference for play, not for light. Every screen-space and compute feature is therefore WebGPU-only already: SSAO, TAA, SSR on wet ground and paint, contact shadows, the atmosphere, clustered lights, volumetric fog, forward decals.</p>
${table(['Feature', 'On WebGL', 'Parity cost'], [
  ['Render-resolution cap (QW1)', 'Same idea (canvas size)', 'none: do both'],
  ['Shadow casters trimmed (QW2)', 'Shared in the core', 'none: both gain'],
  ['Sky probe refresh (QW3)', 'No atmosphere', 'none'],
  ['KTX2 textures (QW4)', 'Keeps compiled-in PNGs', 'two asset paths, already the case'],
  ['CAS + LUT grade (QW5)', 'FXAA; Fyrox colour-grading LUT', 'one LUT file for both: cheap parity'],
  ['Fewer drawn things, crowd LOD (M1, M8)', 'Shared in the core', 'none; VAT crowd needs a WebGL path or fewer people there'],
  ['Volumetric fog (M2)', 'Height fog only', 'accept divergence'],
  ['Wet-road and water reflections (M3, M6)', 'Darken and gloss', 'accept divergence'],
  ['Street lamps as lights (M4)', 'A few lights, emissive lamps', 'accept divergence'],
  ['Probes / baked GI (M5, L1)', 'Vertex colours', 'L1 is the one feature that brings the clients closer'],
  ['Skin and hair (M7)', 'Standard material', 'accept divergence'],
  ['Sim in a worker (L2)', 'Same worker', 'shared'],
])}
<p><b>Recommendation.</b> Let WebGPU diverge on <i>light and surface</i> (post, reflections, fog, lamps, skin) and keep the two in step on <i>content and play</i>: everything that moves, exists, is placed or is levelled-of-detail stays in the core and shows in both. Put the big look investment that works in both (baked lighting, the LUT grade, crowd and car levels of detail) first, so the WebGL fallback for the ~15–20% without WebGPU improves too. With Safari 26 and Firefox on Windows and Apple Silicon now shipping WebGPU, the WebGL client should become a supported fallback with its own lighter look, not a second reference.</p>`,
    },
    {
      id: 'roadmap',
      title: 'A recommended roadmap',
      html: `
${table(['When', 'What', 'Payoff for the look (late-90s Teesside, sodium nights, wet streets, sea fret, Ladjo)', 'Measured by'], [
  ['Week 1', 'GP1 measure the floor; GP2 resolution cap; GP3 shadow casters; GP18 cheaper night lights; GP4 probe refresh', `Headroom first: ${ms(-T('centre-street', 'sun shadows to 40 m').w)} of CPU a frame by day from shadows; at night, ${ms(-T4('estate-night', 'contact').f)} of GPU at 4K from contact shadows alone, and the night street held near its 720p cost on a Retina screen`, '<code>gpuprobe</code> spots, <code>--size 2560x1440</code>, <code>--size 3840x2160 --toggles</code>'],
  ['Weeks 2–3', 'GP5 KTX2; GP6 CAS + LUT grade; GP7 temporal shadow filtering', 'The 90s print look in one LUT; crisp brick; memory down by ~half', '<code>materials</code>, <code>night</code>, <code>haze</code>; texture MB'],
  ['Weeks 3–8', 'GP8 crowd and car LOD (CPU −2 to −4 ms); GP9 volumetric sea fret round the lamps; GP10 wet-road reflections; GP12 forward decals', 'Sodium halos in fret, wet streets that mirror the lamps, grime on the kerbs; the fair full of people at 60 fps', '<code>fair-crowd</code>, <code>sea-front-fret</code>, <code>high-street-night</code>'],
  ['Weeks 6–10', 'GP11 skin and hair for Ladjo and the cast; GP13 interiors\' env map', 'The character uplift; the warehouse lit like a warehouse', '<code>ladjo-ref</code>, <code>warehouse</code>'],
  ['Months 3–5', 'GP14 baked lighting in the procedural town (both clients); GP15 simulation in a worker', 'Estates and alleys with real shade and bounce; CPU headroom for more of everything', '<code>estate</code>, <code>backyards</code>; wasm ms'],
  ['When upstream lands', 'GP16 GPU-driven culling and indirect drawing', 'More town in view at the same cost', 'draws, wasm ms'],
])}
<p>The order follows the measurements: the CPU frame is the limit wherever much is drawn (at ~2 µs a draw), so the first and largest gains are fewer draws; the GPU binds at night, on water and at high resolution, which is where the look is most distinctive, so spend the GPU headroom there (fret, wet roads, lamps) and protect it with the resolution cap.</p>`,
    },
    {
      id: 'method',
      title: 'How this was measured, and how to measure again',
      html: `
<ul>
<li><code>harness/gpu/gpuprobe.mjs</code> runs the shipped WebGPU build in Playwright's Chromium (headless, Metal, frame rate uncapped, device pixel ratio 1) on the Mac Studio, walks to each spot with the game's own commands, and measures windows of ${'3'} s. <code>harness/gpu/probe-page.js</code> is injected before the game loads and wraps the browser's WebGPU objects, not the game: frames, time in <code>requestAnimationFrame</code>, draws, triangles, passes, uploads, GPU memory, and a timestamp query on every pass (it adds <code>timestamp-query</code> to the device the game requests, one query set per frame).</li>
<li><code>--profile</code> samples the main thread with Chrome's profiler over a build with symbols (<code>CARGO_PROFILE_RELEASE_STRIP=false wasm-pack build</code> into <code>webgpu/target/prof-pkg</code>, served with <code>--pkg</code>).</li>
<li><code>--toggles</code> turns each renderer feature off with <code>gfx</code> and measures A/B/A: the spot as it stands just before, with the change, and just after, the change compared with the mean of the two, so that drifting load cancels; <code>--repeat N</code> keeps the fastest of N windows; <code>--size</code> changes the canvas.</li>
<li>The data: <code>baseline</code> (best of three, every spot, 720p), <code>profile</code>, <code>1280x720</code> and <code>3840x2160-toggles</code> (A/B/A), <code>retina-2560x1440</code> were taken in one batch; the resolution sweep (<code>sweep-*</code>) and <code>1280x720-low</code> in an earlier one.</li>
<li><b>Caveats.</b> Other agents ran browser scenarios on the Studio throughout (load averages 30–57 on 24 cores), so absolute numbers are a little pessimistic and differences under ~0.5 ms are noise. Per-pass GPU timestamps on Apple GPUs overlap and include waiting; they rank passes, they do not add up. Headless Chromium at DPR 1 is not Safari on a Retina display.</li>
</ul>
<pre><code>CAG_SLOT=gpuperf harness/remote.sh build --client webgpu --no-test
CAG_SLOT=gpuperf harness/remote.sh sh 'cd harness &amp;&amp; node gpu/gpuprobe.mjs --repeat 3 --tag baseline'
CAG_SLOT=gpuperf harness/remote.sh sh 'cd harness &amp;&amp; node gpu/gpuprobe.mjs --toggles --repeat 2 --tag 1280x720 --no-shots'
rsync -az -e "ssh -p 2323" ws@192.168.1.120:eggbox/cag-work/gpuperf/harness/out/gpu/ harness/out/gpu/
node harness/gpu/report.mjs --import harness/out/gpu/data    # slims them into harness/gpu/data/, builds harness/out/gpu/report.html
node harness/hw.mjs serve 4173                               # then http://127.0.0.1:4173/__out/gpu/report.html</code></pre>
<h3>Sources</h3>
<ul class="sub">
<li>gpuweb implementation status: https://github.com/gpuweb/gpuweb/wiki/Implementation-Status</li>
<li>Chrome, What's new in WebGPU (120, 121, 131, 134, 142, 144, 146): https://developer.chrome.com/docs/web-platform/webgpu/news</li>
<li>Immediates intent to ship: https://groups.google.com/a/chromium.org/g/blink-dev/c/8LdEcW1CkNo</li>
<li>web3dsurvey WebGPU features and limits: https://web3dsurvey.com/webgpu</li>
<li>MDN GPUSupportedLimits, GPUOutOfMemoryError: https://developer.mozilla.org/en-US/docs/Web/API/GPUSupportedLimits</li>
<li>Multi-draw-indirect proposal: https://github.com/gpuweb/gpuweb/pull/2315</li>
<li>wgpu v30 WebGPU backend: https://github.com/gfx-rs/wgpu/blob/v30.0.0/wgpu/src/backend/webgpu.rs</li>
<li>Bevy 0.16 (GPU-driven rendering platform table): https://bevy.org/news/bevy-0-16/ ; Bevy 0.20: https://bevy.org/news/bevy-0-20/</li>
<li>Bevy 0.20.1 sources: bevy_render <code>batching/gpu_preprocessing.rs</code>, <code>diagnostic/mod.rs</code>; bevy_pbr <code>ssao/mod.rs</code>, <code>ssr/mod.rs</code>, <code>meshlet/mod.rs</code>, <code>light_probe/*.rs</code>, <code>decal/*.rs</code>, <code>atmosphere/*.rs</code>; bevy_light <code>volumetric.rs</code>, <code>cascade.rs</code>; bevy_tasks</li>
<li>WebKit hardware capabilities: https://github.com/WebKit/WebKit/blob/main/Source/WebGPU/WebGPU/HardwareCapabilities.mm</li>
<li>WebAssembly feature status: https://webassembly.org/features/</li>
<li>Render bundles: https://toji.dev/webgpu-best-practices/render-bundles ; three.js PR 28347; Babylon.js snapshot rendering: https://doc.babylonjs.com/setup/support/webGPU/webGPUOptimization/webGPUSnapshotRendering</li>
<li>Unity WebGPU limitations: https://docs.unity.com/en-us/engine/current/manual/platform-specific/webgl/develop/graphics/web-gpu/limitations</li>
<li>nanite-webgpu: https://github.com/Scthe/nanite-webgpu</li>
<li>Apple M2 Ultra: https://www.apple.com/newsroom/2023/06/apple-introduces-m2-ultra/ ; Iris Xe and M1 figures from cpu-monkey and notebookcheck</li>
</ul>`,
    },
  ]
}
