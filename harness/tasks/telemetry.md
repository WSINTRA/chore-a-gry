# The anonymous stats

The plan is `docs/TELEMETRY_PLAN.md`; the page's side is `executor-wasm/telemetry.js` and
`telemetry-events.js` (`harness/docs/telemetry.md`); the server's is sentinalysis
`version2/docs/telemetry-client.md` and `DEPLOY.md` section 7.

- [x] **T1 The sender (plan phases 1 to 3a, page side).** `start gpu load play tick end err ms`,
  read from the page and `window.__hwSnap`; batching, fetch keepalive every 30 s, sendBeacon when
  hidden or left, a per-load `sid` in memory, `seq`; the breaker after three failures; the opt-outs
  (`?stats=0`, the menu's switch, GPC, DNT, the harness unless `?stats=1`). Off in config.js
  (`STATS = false`). Unit tests `node --test harness/telemetry/`; scenarios `telemetry`,
  `telemetry-down`.
- [x] **T2 The integration test.** `harness/integration/telemetry.sh` against a real daemon and
  hub (scenario `telemetry-live`, and again with `?stats=0`).
- [ ] **T3 Switch it on (the author).** Before `STATS = true` ships: the hub and the daemon
  deployed (sentinalysis `DEPLOY.md` 7.2 to 7.4: DNS and certificate for the hub, the daemon key
  with `--telemetry-app choreagry`, the nginx `location = /api/beacon` on the game server), its
  path checked end to end (`DEPLOY.md` 7.5), the PECR route decided (plan section 3: the DUAA
  statistical-purposes exemption in force, or a consent choice instead), the privacy note's
  controller and contact filled in (a `privacy.html` if wanted), and the privacy line
  (index.html), beta.js's header and `beta.md` B14 in the same release as `STATS = true`.
- [ ] **T4 The frame-cost check.** `smoke` with stats on (`--query stats=1`) against off: the mean
  frame time within noise (the "baseline do-no-harm" discipline). The sender does nothing per
  frame (the snapshot is looked at once a second), so this is a check, not a worry.
- [ ] **T5 Frame times (plan phase 2).** `ft.{p95,p99,o50,o100}` in perf ticks from
  `PerformanceObserver('long-animation-frame')` where there is one; not built (the ticks carry
  the snapshot's fps only).
- [ ] **T6 The core's firsts (plan P3b).** `Paid`, `Out{nicked}`, `Wanted`, `Matched{won}`,
  `FairWon` as `ms first` need `core/src/playstats.rs`; not built: nothing in the client doc or the
  dashboard reads them yet.
