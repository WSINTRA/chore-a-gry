// Where the main thread's time goes, from a Chrome CPU profile (CDP `Profiler.stop`) of a build
// with symbols: self time by crate, inclusive time by stage, the top functions. Used by
// gpuprobe.mjs (--profile, a whole window) and drive.mjs (only the samples inside chosen frames).

// Inclusive time by stage, for a stack with any frame matching the pattern (first match of each
// stage; stages overlap). Methods are named `<crate::Type>::method`. A pattern is tested on the
// function's name, or with `url: true` on its script's address.
export const STAGES = [
  ['core App::frame (sim + posing)', /chore_core::app::App>?::frame/],
  ['  core sim', /chore_core::sim::Sim>?::(update|step)$/],
  ['    world.ensure (new tiles)', /chore_map::world::World>?::ensure/],
  ['    absorb_fresh_cells (parked cars, props)', /chore_core::sim::Sim>?::absorb_fresh_cells/],
  ['  core render posing', /chore_core::render::Render>?::/],
  ['    render sync_cells (tiles to nodes)', /chore_core::render::Render>?::sync_cells/],
  ['    far map (render/far.rs)', /chore_core::render::far::Far>?::sync/],
  ['  core snapshot JSON', /snapshot_json|ground_snapshot|animals_snapshot/],
  ['client Mirror::apply', /chore_client::mirror::Mirror>?::apply/],
  ['client frame system (all)', /chore_client::frame/],
  ['client lights/grass/fire/etc', /^<?chore_client::(lights|grass|fire|rain|stars|surfaces|character)::/],
  ['bevy extract (to render world)', /extract/i],
  ['bevy visibility / culling', /check_visibility|calculate_bounds|visibility_range|update_frusta|check_dir_light_mesh_visibility|check_point_light_mesh_visibility/],
  ['bevy transform propagation', /propagate|transform_system|sync_simple_transforms/],
  ['bevy queue / specialize', /queue_material|specialize|queue_shadows|queue_prepass/i],
  ['bevy prepare / batch', /batch_and_prepare|prepare_|write_batched_instance|collect_meshes|MeshInputUniform/i],
  // (by the function's own name: a system's name carries the types of its parameters, so
  // `Res<PipelineCache>` in any system would match a bare type name)
  ['  bevy mesh upload (allocator)', /^<bevy_render::mesh::allocator::MeshAllocator>::|^bevy_render::mesh::allocator::allocate_and_free_meshes|^<bevy_render::slab_allocator::SlabAllocator<[^>]*>>::(allocate|grow|free|copy)/],
  ['  bevy pipeline cache (compiles)', /^<bevy_render::render_resource::pipeline_cache::PipelineCache>::(process_queue|process_pipeline|start_create|create)|^<bevy_render::render_resource::pipeline_cache::ShaderCache|create_render_pipeline|create_shader_module|^naga::|^<naga::/],
  ['bevy render graph run (encode)', /RenderGraphRunner|render_system|ViewNode|::run::/],
  ['wgpu (all)', /^wgpu|<wgpu/],
  ['JS glue (__wbg)', /^__wbg|__wbindgen/],
  ['native WebGPU calls', /^(draw|drawIndexed|setBindGroup|setPipeline|setVertexBuffer|setIndexBuffer|beginRenderPass|end|writeBuffer|submit|createBindGroup|finish|createCommandEncoder|beginComputePass|dispatchWorkgroups|setViewport|setScissorRect|createBuffer|createTexture|getCurrentTexture|copyBufferToBuffer|writeTexture|createView|createRenderPipeline|createShaderModule)$/],
  ['page main.js (HUD, minimap, snapshot parse)', /main\.js/, { url: true }],
  ['garbage collector', /^\(garbage collector\)$/],
  ['idle / program', /^\((idle|program)\)$/],
]

// The sample times of a profile (ms, on the profile's own clock).
export function sampleTimes(p) {
  const t = new Array(p.samples.length)
  let at = p.startTime
  for (let i = 0; i < p.samples.length; i++) { at += p.timeDeltas[i] ?? 0; t[i] = at / 1000 }
  return t
}

// `keep(i, t)`: only the samples it returns true for (index, time in ms on the profile's clock).
export function analyseProfile(p, keep = null) {
  // (wasm function names carry the crate's hash: bevy_ecs[0123456789abcdef]::...)
  for (const n of p.nodes) n.callFrame.functionName = (n.callFrame.functionName || '').replace(/\[[0-9a-f]{16}\]/g, '')
  const byId = new Map(p.nodes.map((n) => [n.id, n]))
  const parent = new Map()
  for (const n of p.nodes) for (const c of n.children || []) parent.set(c, n.id)
  const crate = (n) => {
    const f = n.callFrame.functionName || '(anon)'
    const url = n.callFrame.url || ''
    if (/^\(/.test(f)) return f
    if (url.endsWith('.wasm') || url.startsWith('wasm://')) {
      const m = f.replace(/^<+/, '').match(/^([a-zA-Z_][a-zA-Z0-9_]*)::/)
      return 'wasm ' + (m ? m[1] : f.startsWith('__wbg') ? 'wbg' : f.slice(0, 40))
    }
    if (url.includes('chore_client') || url.includes('pkg-webgpu')) return 'JS glue'
    if (url.includes('probe-page') || url.includes('trace-page') || url.startsWith('__playwright') || url === '') return url === '' ? 'native: ' + f : 'probe'
    return 'JS page'
  }
  const times = keep ? sampleTimes(p) : null
  const self = {}, stage = {}, fns = {}, gameIncl = {}
  let total = 0
  for (let i = 0; i < p.samples.length; i++) {
    if (keep && !keep(i, times[i])) continue
    const dt = (p.timeDeltas[i + 1] ?? 0) / 1000
    const leaf = byId.get(p.samples[i])
    if (!leaf) continue
    total += dt
    const c = crate(leaf)
    self[c] = (self[c] || 0) + dt
    const fname = leaf.callFrame.functionName
    fns[fname] = (fns[fname] || 0) + dt
    const hit = new Set()
    for (let id = leaf.id; id !== undefined; id = parent.get(id)) {
      const cf = byId.get(id).callFrame
      for (const [name, re, o] of STAGES) if (!hit.has(name) && re.test(o && o.url ? cf.url || '' : cf.functionName)) hit.add(name)
    }
    for (const h of hit) stage[h] = (stage[h] || 0) + dt
    // inclusive time of the game's own functions (each counted once per sample)
    const own = new Set()
    for (let id = leaf.id; id !== undefined; id = parent.get(id)) {
      const f = byId.get(id).callFrame.functionName
      if (/chore_(client|core|map)/.test(f)) own.add(f.slice(0, 120))
    }
    for (const f of own) gameIncl[f] = (gameIncl[f] || 0) + dt
  }
  const sorted = (o, k = 30) => Object.entries(o).sort((a, b) => b[1] - a[1]).slice(0, k).map(([n, ms]) => [n, Math.round(ms * 10) / 10])
  return { totalMs: Math.round(total), self: sorted(self, 25), stages: STAGES.map(([n]) => [n, Math.round((stage[n] || 0) * 10) / 10]), topFunctions: sorted(fns, 40), gameInclusive: sorted(gameIncl, 40) }
}
