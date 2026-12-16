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
- [x] **T4 The frame-cost check.** `smoke` with stats on (`--query stats=1`, perf-sampled, with
  T8-T10's fields) against off, 2026-12-16 on the laptop, mean/min fps: off 60/60, 59/56, 60/60,
  55/50; on 58/53, 59/57, 60/60. Within noise.
- [x] **T5 Frame times (plan phase 2).** Done in T10: `ft.{p95,p99,o50,o100}` from one count a
  frame (requestAnimationFrame) in perf-sampled sessions, not long-animation-frame (which gives
  only the long ones, and only in Chromium).
- [ ] **T6 The core's firsts (plan P3b).** Mostly done in T9 without the core: the run record's
  rises (`tick` `rec.*`) count jobs, arrests, chases and wrecks. Left: `Matched{won}` (the derby's
  `derby_won` is in the snapshot) as an `ms first`, if wanted.

The first week's data (2026-12-14 to 16: 7 visits, none played) showed the funnel ending at the
browser check, with nothing to say why, and the two iPhone visits that passed it going silent
18 s apart (most likely iOS killing the page during the download and reloading it). T7 to T12
are the plan made from it.

- [x] **T7 Data hygiene.** Categories as strings (`dev.brv`, `dev.dpr`), the build left to the
  envelope's `ver`; `start` says `tel` (TEL, the events' version), `perf` and `nav`; `wd: true` in
  every batch of a webdriver or of `?stats=internal` (the author's devices, kept as the switch's
  value, `int: true`), since the daemon files bots batch by batch; LinkedIn's in-app browser; the
  `?c=` short form for `ig li fb tt`. Unit tests.
- [x] **T8 Why visitors don't get in.** `gpu` `why`/`ms`/`webgl`; `ux` on the "can't run it"
  page; `load` `kb`/`cache`/`tex`/`net`; `sum` when the page is hidden and the same fields on
  `end` (stage, stop, download %, the load's phases, time on the title); the tab's crumb, so the
  page after a crash says `prev`. Checks: `node --test harness/telemetry/`, `browsers.mjs pages`
  (the four failures), scenario `telemetry` (`page hide`), the integration test's new checks.
- [x] **T9 Play.** `tick` `mode`, `district`, `rec.*` (the run record's rises); the summary's
  state at the end (`mode district heat stage_id input since_fail_s`); `play` `sv.*` (the save's
  depth) and `since` (months since the first play, kept as `chore-a-gry-since` while the stats are
  on); `set` for graphics and hints.
- [x] **T10 Performance.** `ft.*` and `mem` on perf-sampled ticks, `hw.{cores,mem}` on their
  `start`. T4's frame-cost check passed with all of it on.
- [x] **T11 Looking at the data.** `tools/telemetry/` (`pull.mjs`, `sessions.mjs`; README):
  raw days kept 90 days off the hub, `sessions.csv` one row a visit, `daily.csv` kept for good.
  Left: the weekly launchd job on the machine that pulls (README), before the hub's 90 days take
  December (mid-March 2027).
- [ ] **T12 Sentinalysis (the author, or by agreement in that repo).** The deploy check in
  sentinalysis `DEPLOY.md` 7.5 sends `"wd":true` (it is counted as a visit today); a raw-events
  read route (`GET /api/v1/telemetry/events`, NDJSON, the reader key) so `pull.mjs` need not go
  through ssh and psql.
