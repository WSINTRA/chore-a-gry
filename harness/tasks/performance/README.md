# Performance: stutter at speed, the frame budget, memory, load and the build loop

What the game costs and what to do about it, measured on 2026-11-27, with tasks numbered PF (they
do not clash with `gpu.md`'s GP or `webgpu.md`'s G). Read `gpu.md` first: its quick wins (GP2–GP6,
GP18) are in, and its medium and long-term tasks (GP8, GP15, GP16) overlap with some here, which
say so.

## Decisions (2026-11-27)

- The target on the MacBook Air is a **steady** frame rate with no hitch over 50 ms, not peak fps.
- The `low` preset keeps the grass tufts.
- The game always starts on `high`.
- The host is a Linode 2 GB Debian Nginx VPS (may change).
- Told-golden re-blesses are OK when intended.

**Why now.** In a smoke test on the MacBook Air, driving fast dropped frames and stuttered. That is
the headline of the report (`report.md`), and it is not mainly the draw distance: it is the main thread building the
map in big lumps as he drives, the worst a third of a second long every 320 m.

## The files

One file per group of tasks, so that agents working on different tasks do not edit the same
file. Find a task by its id: `grep -rn "\*\*PF7 " harness/tasks/performance/`. A new task takes the
next free number (`grep -rhoE "\*\*PF[0-9]+" harness/tasks/performance/ | sort -V | tail -1`) and
goes in a new file of its own here, with a line in this table; what was measured for a task
goes under the task, not in the report.

| File | What |
| --- | --- |
| [report.md](report.md) | the report of 2026-11-27: how it was measured, the stutter at speed, the steady frame, memory and start-up, the build and test loop, the options |
| [quick-wins.md](quick-wins.md) | quick wins (hours each): PF1, PF2, PF3, PF4, PF5, PF6 |
| [medium.md](medium.md) | medium (a day or two each): PF7, PF8, PF9, PF10, PF11, PF12, PF13, PF16 |
| [deep.md](deep.md) | deep (weeks): PF14, PF15 |
| [developer-loop.md](developer-loop.md) | the developer loop: PF17, PF18 |
| [gpu-buffers.md](gpu-buffers.md) | GPU buffers made every frame: PF19 |

## Tasks

Each task: the run that shows the problem, how to tell it is fixed, the files, the size (agent
hours), what it waits on, the trade-off. Measure before and after with `drive.mjs` on the same day
under the same load (repeat a run taken over load 20). Lanes: tasks in different lanes touch
different files and can run in parallel; tasks in one lane go in order.

- Lane F (far map): `core/src/render/far.rs`, `map/src/town/far.rs`
- Lane T (tiles): `map/src/world.rs`, `map/src/town/graph.rs` and its builders, `core/src/sim.rs` (`absorb_fresh_cells`, `step`), `core/src/app.rs` (`App::frame` only)
- Lane G (ground heights): `map/src/roads/ground.rs`
- Lane M (client meshes): `webgpu/src/mirror.rs`, `webgpu/src/lib.rs`
- Lane Q (quality): `webgpu/src/sky.rs`, `webgpu/src/screen.rs`, `webgpu/src/lib.rs` `Quality`, `executor-wasm/main.js`
- Lane H (harness, page): `harness/`, `executor-wasm/main.js` (not with Q's page work)
- Lane D (developer loop): `webgpu/Cargo.toml`, the slow tests' files (`map/src/roads/tests_height.rs`, `core/src/render.rs`, `core/src/jobs.rs`: their test modules only)

## First batch

PF1 + PF2 (one agent, lane F: the same function), PF3 (lane M), PF4 (lane T) and PF5 (lane H) can
start together: no file in common. Expected on the Studio: the far-tile freeze from ~0.4 s to
~0.15 s (PF2 removes ~210 ms of it; PF3 the 448 MB growth), the town centre's freezes nearly
gone (PF1), the tile hitches from ~100 ms to ~30 ms (PF4), and a way to see all of it on the Air
(PF5). Then PF7 (takes the far-map frame under 50 ms) and PF8 in parallel, PF16 for start-up, and
PF11 once PF5 has the Air's numbers. PF17 can go any time in lane D.

## Questions for the author

1. What frame rate should the Air hold, and at what window size: 60 fps at the laptop's own
   window (1470 × 956 CSS pixels at a pixel ratio of 1), or 30 fps steady with no hitch over
   50 ms? It decides how low `low` must go.
2. How low may `low` look: render scale 0.75, two shadow cascades to 80 m, no SSAO, no grass tufts,
   a 1.3 km far map? Which of those would you rather keep?
3. Should the game pick its quality itself from a start-up probe, or always start on `high`?
4. Where will the game be hosted? Brotli compression, `application/wasm` and, for any worker
   with shared memory, cross-origin isolation headers are the host's settings.
5. Is a told-golden re-bless acceptable for PF4 (tiles arriving one a frame changes when `cells`
   and the parked cars appear in the stream)?
