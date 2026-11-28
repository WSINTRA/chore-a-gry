# Performance: GPU buffers made every frame

Tasks of [the performance plan](README.md) (the lanes and how to measure are there).

- [x] **PF19 Buffers made and dropped every frame.** On the Air (PF5) the page made 2.6 GB of GPU
  buffers over a 76 s drive on `garth` (53,934 buffers, 710 a second) and 1.5 GB over 60 s in
  the `centre` (39,088, 650 a second), with 2.1–2.5 GB uploaded, and the overlay blamed "GPU
  upload" for 30–40 of the frames over 50 ms. wgpu never calls `destroy` on the web, so every
  buffer Bevy drops waits for the browser's garbage collector. Run: `drive.mjs` (now with a
  census of buffers by label, size and usage, writes by the buffer written, destroys counted, and
  `--stacks` for the call stacks on a symbols build; harness/README.md). Code: `webgpu/`. Lane M.
  **Done 11-27.** What made buffers, from `drive.mjs --route garth --kmh 120` on `main` at
  `5436749` (shipped build; stacks from a symbols build), per frame at 57 fps:

  | Source | Buffers a frame | Bytes a frame | Why |
  | --- | --- | --- | --- |
  | The three foliage materials (trees, hedges, grass: `surfaces.rs`) | 6 (`material uniform data 0`, 192 B, and the `Leaf` uniform, 32 B, each) | 0.7 KB | the wind's time was written into each material every frame, so Bevy prepared all three again: new uniform buffers and bind groups (and `as_bind_group`'s CPU work) |
  | Bevy's light clustering on the GPU (`bevy_pbr` `cluster/gpu.rs`) | 5 | 510 KB (index lists 256 KB and offsets 115 KB made mapped, Z slices 115 KB, scratch 12 KB, metadata) | Bevy 0.20 makes a view's clustering buffers anew every frame (`prepare_clusters_for_gpu_clustering`); no setting keeps them |
  | SSAO's settings (`ssao_settings_buffer`, 8 B) | 1 | 8 B | Bevy, every frame; its component's field is private |
  | The sky probe's filter constants (~10 × 24 B) | 0.4 | 0.1 KB | only on the few frames every 2 s the probe is refiltered (GP4): left |
  | The fire's material (`FxMat`, 48 B) | 0.4 on `garth` | – | its time and the dusk written every frame while sprites show |

  Not sources: the mirror (`mirror.rs`) touches `Assets<Mesh>` only for new nodes, and posing
  moves transforms and joints, never meshes (at a walk no mesh is uploaded at all). Of the
  upload, a walk is 220 KB a frame: 153 KB of it Bevy's skin uniforms (every skinned figure's
  joints, written whole each frame), the rest instance and view uniforms; at 120 km/h 580 KB a
  frame on average, the rest of it new tiles' and the far map's meshes (PF7, PF10).

  Fixes: the foliage's wind takes Bevy's own time (`globals.time` in `leaf.wesl` and
  `leaf_prepass.wesl`, the prepass's binding 1) and its materials are touched only when the
  settings change; the fire's shaders likewise, its material only when a value moves by over
  0.5%; the sky's glow, lamp, car-lamp and lit-window materials only when their glow moves by
  over 0.5% (once the hour moves they were rewritten every frame), the gloss material only when
  the settings change (`sky.rs`). Lights are clustered on the CPU (Bevy's older path and its
  fallback; `?clusters=gpu` gives the GPU path back), which makes two buffers a frame instead of
  five, both reachable, and `clusters.rs` destroys them once the frame that used them is
  submitted. Bevy offers no supported way to keep them from frame to frame (the fields and the
  stream `prepare_clusters_for_cpu_clustering` reads are private), so three buffers a frame
  (cluster offsets 115 KB and index lists, SSAO's 8 B) remain: Bevy's floor without a patched
  `bevy_pbr`. Night shots (`high-street-night`, `estate-night`, `gas-works-night`) are the same
  with either clustering but for the rain streaks; the main thread's time at the night spots is
  within noise (`gpuprobe`, ±0.5 ms).

  Studio, shipped builds of `5436749` (before) and this change (after), driven alternately, load
  in brackets; "left to the collector" is made minus destroyed:

  | Run | Buffers a second | Made MB/s | Left to the collector MB/s | Upload KB a frame (p50 / mean) | Main thread a frame (p50) | > 50 ms |
  | --- | --- | --- | --- | --- | --- | --- |
  | garth 120 km/h, before (32–56) | 716 | 28.0 | 28.0 | 337 / 593 | 8.6 ms | 7 |
  | garth 120 km/h, after (22–47) | 199 | 7.2 | 0.9 | 338 / 583 | 7.2 ms | 6 |
  | centre 120 km/h, before (31–43) | 708 | 27.1 | 27.1 | 332 / 518 | 8.8 ms | 10 |
  | centre 120 km/h, after (16–35) | 197 | 6.4 | 0.17 | 321 / 502 | 8.3 ms | 12 |
  | centre at 5 km/h (a walk), before (11–29) | 721 | 28.1 | 28.1 | 220 / 222 | 9.1 ms | 0 |
  | centre at 5 km/h, after (7–24) | 204 | 6.5 | 0.03 | 217 / 219 | 8.4 ms | 0 |

  Against the targets: buffers made a second fell 3.6× (not the 10× asked: the three a frame left
  are Bevy's own), and what is left for the garbage collector fell from 28 MB/s to under 1 MB/s
  (to 0.03 MB/s at a walk); the upload at a walk was already 220 KB a frame (under 1 MB). The
  frames over 50 ms on the Studio are the far map and tiles, as before (other tasks); none is an
  upload at a steady speed. The main thread saves ~0.5–1.4 ms a frame (no foliage materials
  prepared again each frame). Expected on the Air: ~200 buffers a second instead of 650–710, and
  ~70 MB over a 76 s drive left to the collector instead of 2.6 GB, so Chrome's GPU memory no
  longer climbs by gigabytes between collections; the overlay's "GPU upload or new buffers"
  hitches should fall to those of tile and far-map uploads, which PF7 and PF10 take on. Also
  fewer GPU passes (GPU clustering's five raster and compute passes and its readback each frame
  are gone), which helps the Air's GPU-bound frame a little. To be confirmed with
  `drive.mjs --air` (PF5).
  Further, if wanted: a `[patch]` of `bevy_pbr` keeping a view's cluster buffers between frames
  (write in place, as `StorageBuffer::write_buffer` already does when the size fits) would take
  the count to ~1 a frame; and the skin uniforms (153 KB a frame) shrink only with fewer posed
  figures.
