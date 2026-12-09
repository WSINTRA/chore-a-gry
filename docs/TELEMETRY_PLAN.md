# Telemetry plan: Chore-A-Gry beacons into sentinalysis

Status: plan only (2026-12-09). No code has been changed in either repo.

**Goal.** Count visits to https://choreagry.com/ and attribute them to the Instagram campaign,
then see how the game loads and runs on players' machines, and how players move through it. The
game sends small, anonymous, versioned events from the page. A new ingest slice in
**sentinalysis** (the author's Rust monitoring hub) receives and stores them and shows a
dashboard. The site keeps no access logs, and this plan keeps it that way: no IP address is ever
written down.

Contents: 0. What I found · 1. Event model · 2. Client · 3. Privacy and UK law · 4. Server in
sentinalysis · 5. Dashboard and observability · 6. Deploy and ops · 7. Testing · 8. Phasing ·
9. Open questions

---

## 0. What I found

### The game (this repo)

- **The page already knows most of what is worth reporting.** No core change is needed for the
  MVP or for most of the later phases.
  - The build: `executor-wasm/beta.js` `version`, from `pkg-webgpu/version.json` (`{beta, hash,
    date, dirty, built}`, written by `harness/hw.mjs build`).
  - The browser: `beta.browser()` gives name, major version, OS and backend.
  - WebGPU support: `beta.preflight()` resolves `null` or `{why: nogpu|noadapter|short, detail}`.
    `beta.gpu.adapter` and `beta.gpu.game` hold vendor, architecture, device, description and
    fallback, plus the limits against `NEEDS`.
  - Failures: `beta.unsupported()` / `stopped()` covers `panic | load | lost`, and `beta.js` already
    hooks `console.error`, `error` and `unhandledrejection` into its `note()`.
  - Quality: `executor-wasm/quality.js` `quality.level`, `quality.from` and `quality.boot`.
  - Device class: `mobile.js` (`device.kind`, `handheld`, `phone`).
  - Returning visit: whether there is a save (`beta.hasSave(SAVE_KEY)`). This tells a returning
    player apart without any new identifier.
  - Load phases: the boot chain in `main.js`, roughly lines 2048–2115: `preflight` →
    `import('./pkg-webgpu/chore_client.js')` → `init()` → `boot()` → `hw.loading(p)` →
    `whenLoaded` → `start()` / `main()`.
- **The game's snapshot reaches the page four times a second in normal play.**
  - `App::frame` (`core/src/app.rs` ~l.545, `snap_t >= 0.25`) calls `js::snapshot`, and
    `main.js` stores the result in `window.__hwSnap`. `feedback.js` already reads it in
    production.
  - It carries `fps` (wall-clock frames over each 0.25 s window), `story_scene`,
    `story_stage_id` and `story_done`, the egg fields (`eggs_picked`, `eggs_genie`,
    `eggs_yard_said`, `eggs_arcade`, `eggs_streak`), `clocks_found`, the derby fields (`derby`,
    `derby_played`, `derby_won`), `in_car`, `district`, `heat` and more.
  - So scene reached, egg triggered and derby played can be read as **changes in the snapshot**,
    page-side, at no extra cost.
- **The core's event path for anything the snapshot lacks.**
  - `sim::Event` lives in `core/src/sim/systems.rs:125` and is heard through `app::systems::HEARS`
    (`core/src/app/systems.rs`).
  - The type is `Hear = fn(&mut Sim, &Event)`, so a hearer has no `self`. Its state is kept in
    `sim::Parts`, as `derby::hear` does with `Knocks`.
  - The useful events are `Paid(kind)`, `Out{nicked}`, `Wanted{from,to}`, `Matched{won}`,
    `FairWon`, `BoutSettled`, `Wrecked` and `Booked`.
  - The eggs are not events: they are the `Eggs` feature's own state (`core/src/eggs.rs`), plus
    `Sim::finds` bits for the clocks and the mushroom.
- **There is a precedent: the feedback service** (`tools/feedback/`).
  - It is a Bun + SQLite container on the Linode, bound to `127.0.0.1:8787`.
  - It is reached same-origin at `https://choreagry.com/api/feedback` through an nginx snippet
    (`tools/feedback/nginx-feedback.conf`) included in the 443 server block.
  - It caps the body size, passes `X-Real-IP`, hashes the IP with a secret salt and keeps only the
    hash, rate-limits in memory, and turns access logging off.
  - `harness/hw.mjs` stubs it with `page stub feedback` (Playwright `page.route`), and the
    scenario `harness/scenarios/feedback.hw` checks it.
  - **This plan copies that shape.**
- **Three privacy statements become untrue and must change in the same release** (see §3):
  - the title-screen line `executor-wasm/index.html:138`: "Privacy: nothing is collected (no
    cookies, no tracking …)";
  - `beta.js`'s header: "Nothing here sends anything anywhere";
  - `harness/tasks/beta.md` B14 and the testers' note (l.287): "Nothing is collected or sent: no
    tracking, no analytics."
- **The harness fails a run that logs a `console.error`** (`js.rs` doc). The beacon must never log
  an error, even when the endpoint is down.

### sentinalysis (Mac Studio, `/Users/ws/formasimplex/sentinalysis`, read only)

What I checked:

- `README.md`, `AGENTS.md`, `PLAN.md`, `SPEC.md`, `AGILE.md`, `Cargo.toml` (workspace),
  `crates/*/Cargo.toml` and `crates/*/src/*.rs`, `Dockerfile.hub`, `Dockerfile.agent`,
  `.github/workflows/ci.yml`, `rustfmt.toml` and `.gitignore`.
- `git log` (one commit, `8ddf26f M0: workspace scaffold + CI/CD + health endpoints`,
  2026-10-23), `git branch` (only `main`), `git remote -v` (**none**), the parent
  `formasimplex/AGENTS.md`, and the design transcript `session-ses_e9b3.md`, searched for
  "dashboard".

What it is:

- **Stack.**
  - Rust 1.99.1, edition 2021, a cargo workspace of `crates/core` (`sentinalysis-core`),
    `crates/agent` and `crates/hub`.
  - actix-web 4.17 on tokio, serde, `tracing`, `thiserror` / `anyhow`.
  - `sqlx 0.8` (Postgres, chrono) is declared in the workspace but **not used yet**.
  - `rustfmt.toml`: max width 100, style edition 2024.
- **Architecture.**
  - Hexagonal. `core` is pure: domain types plus port traits named `<Noun><Verb>`, with no I/O.
  - Adapters are named `<Tech><Port>` and live in `agent` / `hub`.
  - TDD against an executable spec: `SPEC.md` behaviours B1–B7 map 1:1 to test files, and test
    names read as requirements.
  - Trunk-based, with short branches named `<milestone>-<slug>`.
  - CI runs `fmt --check`, `clippy -D warnings`, `cargo test` and the release build, then pushes
    images to GHCR on `main`.
- **State.**
  - **Milestone M0 only.** Both binaries serve just `GET /health` → `{"status":"ok"}` and
    `GET /` (a banner). The hub binds `HUB_BIND_ADDR` (default `0.0.0.0:9000`).
  - Nothing else exists yet: no `MetricsSample`, no ports, no ingest, no store, no `migrations/`,
    no auth and no dashboard.
- **Planned (PLAN / AGILE).**
  - Agent→hub `POST /ingest` with a bearer token (M3), and an in-memory plus Postgres
    `MetricsStore` with a semi-normalised `samples(host_id, ts, metric, value, unit, labels
    jsonb)` table.
  - `GET /hosts` and `GET /metrics`; Timescale in M4.
  - **The dashboard is external by design.** The hub "serves REST to dashboards", and no
    dashboard technology was chosen.
- **Deploy story.** It is meant to be pull-based images from GHCR
  (`ghcr.io/<IMAGE_ORG>/sentinalysis-{agent,hub}`). With no git remote, CI has never run and no
  image exists. Nothing is deployed anywhere.
- **Tests.** Five passing tests: health and banner for each binary, plus the version check in
  core.

The consequence: **this is the first real slice of both the agent and the hub.** (The author has
since decided the design in §4 and §6, and another agent is building it on the branch
`app-telemetry` on the Studio.) The plan adds a "web beacon" vertical
slice in sentinalysis's own style:

- core types and ports;
- adapters in `hub`;
- spec behaviours B8–B15 in `SPEC.md`;
- an ADR row in `PLAN.md` Key Decisions;
- a milestone `MW` in `AGILE.md`.

It brings forward the Postgres adapter work (AGILE C4) that M2 would need anyway. It does not
build a parallel app.

What I could not check:

- **The Linode itself.** `ssh ws@choreagry.com` is refused from the laptop (the deploy key is on
  the Studio), and I did not hop through the Studio.
- So I do not know whether Docker (the feedback README installs it), a Postgres server, how much
  free RAM or disk there is, or the data centre region. These are listed in §9.

---

## 1. Event model

Rules for the model:

- **One envelope**, versioned at the top level.
- **Short keys.** Every value is a number, a bool or a short enum or string with a length cap.
- **`t`** is whole milliseconds since navigation start (`performance.now()`). The server stamps
  received time. Clocks on players' machines are never trusted.
- **`sid`** is 16 random base62 characters, made per page load with `crypto.getRandomValues` and
  kept **in memory only** (never stored). It joins one visit's events and nothing more.
- **Sizes.** A batch is at most 30 events and 4 KB. The server rejects anything over 8 KB.

### Envelope (v1)

```json
{
  "v": 1,
  "sid": "q7Z2mX0bYk4uTn1a",
  "seq": 3,
  "evs": [ { "k": "tick", "t": 80500, "...": "..." } ]
}
```

`seq` counts the batches of this session, starting at 0. The server uses it to drop duplicates
(a sendBeacon retried by the browser) and to spot gaps.

### Event kinds

| `k` | When | Phase |
|---|---|---|
| `start` | Once, as soon as the page has run its modules, before the big download | MVP |
| `gpu` | When `beta.preflight()` resolves (WebGPU ok, or why not) | MVP |
| `load` | When loading succeeds (`whenLoaded`) or fails (`unsupported` with `load`/`panic` before play) | MVP |
| `play` | The first `start()`: the player pressed PLAY / CONTINUE | MVP |
| `tick` | Every 60 s while the game is started and the tab visible (heartbeat; carries perf in sampled sessions) | MVP heartbeat, perf in P2 |
| `end` | `pagehide` (flushed with `sendBeacon`) | MVP |
| `err` | First time an error fingerprint is seen in the session | P2 |
| `ms` | A milestone: a scene reached, an egg found, a first (car, horse, job paid …) | P3 |

### Examples

**`start`** (MVP; this event is what counts a visit):

```json
{ "k": "start", "t": 412,
  "build": { "beta": 1, "hash": "a1b2c3d", "dirty": false },
  "src": { "s": "instagram", "m": "social", "c": "launch-dec", "ct": "story1",
           "ref": "l.instagram.com", "app": "instagram" },
  "dev": { "kind": "phone", "os": "iOS", "br": "Safari", "brv": 26,
           "scr": "m", "dpr": 3, "touch": true, "lang": "en" },
  "q": { "level": "low", "from": "phone" },
  "ret": false, "wd": false }
```

- **`src`** comes from the address.
  - `utm_source` / `utm_medium` / `utm_campaign` / `utm_content` map to `s` / `m` / `c` / `ct`.
  - A short form `?c=ig-launch` sets `c` and implies `s=instagram` when the value starts `ig`.
  - `ref` is **the referrer's host only**, never the path.
  - `app` is the in-app browser, taken from the user agent: `Instagram`, `FBAN|FBAV`
    (facebook), `TikTok`, or null.
  - Instagram's link shim usually leaves `ref` as `l.instagram.com` or empty, so **the tags are
    the reliable signal**.
- **`dev.scr`** is a size class, not pixels: `xs` < 400, `s` < 768, `m` < 1280, `l` < 1920,
  `xl` ≥ 1920 CSS px on the long side. `dpr` is rounded to 1, 1.5, 2 or 3. `lang` is the primary
  subtag only. `os` may also be `Xbox` (UA token), which matters for the Xbox target.
- **`ret`** says whether a save exists in this browser. **`wd`** is `navigator.webdriver`, a bot
  signal.
- **The user agent string is not sent.** The page sends its own parse (`beta.browser()`). The
  agent on the game server reads the UA header only to flag bots and to take the browser family
  for the visitor hash. It does not forward or store the header.

**`gpu`**:

```json
{ "k": "gpu", "t": 1830, "ok": "ok", "vendor": "apple", "arch": "metal-3",
  "fallback": false, "short": [] }
```

- `ok` is one of `ok | nogpu | noadapter | short`. `short` lists the names of the limits the
  adapter falls short on (from `NEEDS`), never their values. Vendor and architecture are WebGPU's
  own coarse `GPUAdapterInfo` strings, at most 32 characters each.
- `device` and `description` are **not** sent: on some systems they are precise model strings
  that add to fingerprinting.

**`load`**:

```json
{ "k": "load", "t": 14210, "ok": true,
  "ms": { "pre": 1830, "mod": 2900, "wasm": 4020, "assets": 14100 } }
```

```json
{ "k": "load", "t": 9120, "ok": false, "why": "load" }
```

The `ms` fields are cumulative from navigation start:

- `pre`: preflight done;
- `mod`: the module imported;
- `wasm`: `init()` done;
- `assets`: `hw.loading(1)`.

**`play`**:

```json
{ "k": "play", "t": 20500, "how": "continue", "input": "mouse" }
```

`how` is `new | continue` (from `beta.hasSave` at the click). `input` is `mouse | pad | touch`.

**`tick`** (heartbeat; the `fps` and `ft` blocks only in perf-sampled sessions, from P2):

```json
{ "k": "tick", "t": 80500, "act": 58, "q": "high", "in_car": true, "scene": "02-a",
  "fps": { "p50": 59, "p10": 48, "min": 31 },
  "ft":  { "p95": 21.4, "p99": 38.0, "o50": 2, "o100": 0 } }
```

- `act` is the seconds of active play in this minute: tab visible, game started, menu not up.
- `scene` is `story_scene` from the snapshot, empty when none is on.

**`err`** (P2):

```json
{ "k": "err", "t": 95321, "kind": "panic", "fp": "9f3c21aa",
  "msg": "panicked at core/src/sim/graph.rs:412:9: index out of bounds", "n": 1 }
```

- `kind` is one of `panic | lost | load | console | rejection | gpu`.
- `fp` is a 32-bit FNV-1a hash, in hex, of `kind` plus the **normalised** message. Normalising
  strips numbers other than `file:line:col`, URLs, quoted strings and hex runs.
- `msg` is the first line, at most 200 characters, with anything in quotes replaced by `"…"`.
  This guards against a player's typed name ever leaking.

**`ms`** (P3):

```json
{ "k": "ms", "t": 301200, "m": "scene", "id": "02-the-green" }
{ "k": "ms", "t": 412800, "m": "egg",   "id": "derby" }
{ "k": "ms", "t": 33000,  "m": "first", "id": "car" }
```

`m` takes one of three sets of ids:

- **`scene`**: an id from `story/scenes`, via `story_scene` and `story_done`.
- **`egg`**: one of `clocks | mushroom | genie | yardman | arcade | derby`.
- **`first`**: one of `car | horse | trap | job_paid | wanted | nicked | fair_won | match_won`.

**`end`**:

```json
{ "k": "end", "t": 1800000, "why": "pagehide", "play_s": 1650, "bucket": "15-30",
  "scenes": 3, "eggs": ["clocks", "derby"], "errs": { "9f3c21aa": 3 } }
```

- `bucket` is one of `0 | 0-1 | 1-5 | 5-15 | 15-30 | 30-60 | 60+` minutes of active play.
- `errs` gives the counts of each fingerprint seen in the session (the first sighting already
  went as `err`).

### Volume

A 20-minute session comes to about 30 events in about 8 batches, around 6 KB in all. Ten
thousand campaign sessions make about 300k event rows: small for one Postgres.

---

## 2. Client side

### Where it lives

Two new page files, following the page's pattern of one module per concern (`feedback.js`,
`quality.js`):

- **`executor-wasm/telemetry-events.js`**: pure functions with no DOM and no globals.
  - It holds the envelope builder, `classifyScreen`, `bucket`, `parseCampaign`, `inAppBrowser`,
    `fingerprint`, `scrubMessage`, the percentile helpers, and `diffSnapshot(prev, next)` (which
    returns the `ms` events between two `__hwSnap`s).
  - It can be imported by `node --test`.
- **`executor-wasm/telemetry.js`**: the side-effecting part.
  - It runs the opt-out check and holds the in-memory queue, the timers, the transport, the
    perf sampler and the error tap.
  - It exports `state()` for the harness snapshot (as `feedback.state()` does) and `send(ev)`.
- **`executor-wasm/config.js`** gets the settings, in the file the author already edits:

  ```js
  // Where the page sends its anonymous stats (telemetry.js; docs/TELEMETRY_PLAN.md). Empty: off.
  export const STATS = '/api/beacon'
  // Share of sessions that also send frame-time percentiles in their ticks (0..1).
  export const STATS_PERF = 0.5
  ```

The hooks are small and named, and each is in an existing file:

| File | Hook | Line count |
|---|---|---|
| `main.js` | `import * as telemetry from './telemetry.js'` right after `beta.js` (so its error tap sees early errors) | 1 |
| `main.js` | the boot chain marks `telemetry.mark('pre' \| 'mod' \| 'wasm' \| 'assets')`, and on failure `telemetry.loadFailed(why)` | ~5 |
| `main.js` | `start()` calls `telemetry.played(how, input)` the first time | 1 |
| `main.js` | the `hw.snapshot` handler calls `telemetry.snap(window.__hwSnap)` after parsing (4 Hz; a cheap diff of a dozen fields) | 1 |
| `main.js` | `hwTest`'s `snapshot()` spreads in `...telemetry.state()` | 1 |
| `beta.js` | `note()` and `stopped()` call any functions in an exported `errorTaps` list (empty when telemetry is off) | ~3 |
| `beta.js` / `index.html` | the menu's "Share anonymous stats" switch (beside Hints and Graphics) and the new privacy line | ~10 |

### The core hook (P3b, only for what the snapshot lacks)

Scenes, eggs, the derby, cars and districts are already in the snapshot. The core is needed only
for the **firsts that are events**: `Paid`, `Out{nicked}`, `Wanted` (highest level),
`Matched{won}` and `FairWon`. This follows CLAUDE.md's feature rules:

- A **new file `core/src/playstats.rs`** with:
  - `pub(crate) fn hear(s: &mut Sim, ev: &Event)`, which counts those events into a
    `PlayStats` struct kept with the world: `s.parts.own::<PlayStats>()`, read with its own
    `of`, as `record.rs` and `derby::Knocks` are. **It is not a field of `Sim`, and it has no
    `impl Sim`.**
  - `struct Stats` implementing `Feature`. Its `snapshot_keys()` are `["stat_paid",
    "stat_out", "stat_nicked", "stat_wanted_max", "stat_matched_won", "stat_fair_won"]` and its
    `snapshot()` writes them from `of(sim)`. Nothing else: no commands, no HUD, no `frame`.
- **One line at the end of `HEARS`** in `core/src/app/systems.rs`
  (`crate::playstats::hear,`), and **one line at the end of `app::features::all`**
  (`Box::new(crate::playstats::Stats),`). `mod playstats;` goes in alphabetical order.
- **No new `js.rs` function.** The counts travel in the existing snapshot (the existing bridge),
  and the page turns a count's first rise into `ms first …`. This keeps the bridge narrow and
  the told golden's page channel unchanged.
- **The told golden.** The new snapshot fields name their channel in `app/tests/told.rs` in the
  same commit, then `TOLD_BLESS=1`. The commit message says which fields moved (only the new
  `stat_*`).
- **Docs.** `harness/docs/playstats.md` documents the fields, so that
  `every_snapshot_field_is_listed_and_documented` passes.
- It does not save. The counts are the session's: a first is the first since this page load.

### Transport, batching, sampling

- **The queue** is an array in memory. A flush happens:
  - `start` is flushed once the page is idle (`requestIdleCallback`, with a `setTimeout(…, 2000)`
    fallback), so even a bounce during the download is counted;
  - `gpu`, `load` and `play` are flushed at once, since they are the funnel;
  - otherwise every 30 s if anything is queued;
  - on `visibilitychange` → hidden;
  - on `pagehide`.
- **Normal flushes** use `fetch(STATS, { method: 'POST', body, keepalive: true, headers:
  {'content-type': 'application/json'}, credentials: 'omit' })`. This lets the client see the
  status for its circuit breaker, and the harness's `page.route` can see it.
- **`pagehide`** uses `navigator.sendBeacon(STATS, new Blob([body], {type:
  'application/json'}))`. It is same-origin, so no CORS preflight.
- **Sampling.**
  - Every session sends `start / gpu / load / play / tick / end / ms / err`. They are tiny and
    the funnel needs all of them.
  - Only `STATS_PERF` of sessions add `fps` / `ft` to their ticks. The choice is made once per
    load with `Math.random()`.
  - The server may answer `{"perf":0}` to switch perf off. That is a cheap kill switch if ingest
    struggles mid-campaign.
- **The perf sampler** (P2, sampled sessions only):
  - **fps percentiles** come from the snapshot's `fps`. It arrives 4 Hz anyway, so 240 values a
    minute go into a `Uint16Array(121)` histogram, at no extra cost.
  - **Frame-time percentiles and long frames** come from
    `PerformanceObserver({type: 'long-animation-frame'})` where supported (Chromium 123+),
    which costs nothing per frame. Elsewhere one `requestAnimationFrame` callback adds
    `hist[min(200, ms|0)]++` to a 201-bin histogram.
  - The sampler never allocates per frame. It never runs while the tab is hidden or the
    `?perf=1` overlay is up (that overlay has its own wrappers).

### Never hurting frames or loading

- Nothing runs before the first paint. `start` waits for idle, and the module is a few KB with
  no dependencies.
- No work per frame beyond one histogram increment, and that only in sampled sessions without
  LoAF.
- JSON is built at flush time only, at most once every 30 s.
- Nothing is sent while the download runs except the one small `start` / `gpu` POST.

### Failing silently

- **Everything is wrapped in `try {} catch {}`.** There is **no `console.error` or
  `console.warn`**: the harness fails a run on a console error, and players should never see one.
- **A circuit breaker.** After 3 failures in a row (network error, or status ≥ 500 or 429) the
  session stops sending and drops its queue. A `429` with `Retry-After` pauses instead.
- The queue is capped at 100 events. The oldest `tick` is dropped first, never `start` / `load`
  / `play`.
- No retries beyond the next flush. No storage of unsent events.

### Opt-out

Telemetry is **off** when any of these holds, checked once at module load:

1. `STATS` is empty in `config.js`.
2. The address has `?stats=0`, for this visit.
3. The menu switch "Share anonymous stats" is off. It is kept in `localStorage`
   `chore-a-gry-stats = off`. Storing a preference the player set is strictly necessary under
   PECR.
4. `navigator.globalPrivacyControl === true`, or `navigator.doNotTrack === '1'`.
5. The page runs under the harness (`?auto=test`), unless a scenario turns it on (§7), so test
   runs never pollute the data.
6. `?dev=1` or a `dirty` build. These are still sent, but marked `build.dirty: true` so the
   dashboard can filter them out. It is cheaper than a second rule.

Turning it off mid-session sends nothing more; the queue is dropped.

---

## 3. Privacy and UK law

*This is a reasoned reading for a hobby project, not legal advice. Points to check are marked.*

### What the design does

- **No cookies.**
  - No persistent identifier is written. `sid` is in memory for one page load.
  - The only `localStorage` key added is the opt-out preference.
  - `ret` reads whether the game's own save exists, but does not read its contents.
- **No IP address is stored, ever, and it never leaves the game server.**
  - nginx on the game server passes `X-Real-IP` to the **local sentinalysis agent** on
    `127.0.0.1`, as it does for feedback. The agent uses the IP in memory for two things only,
    then drops it before anything is forwarded:
    - **Rate limiting**, keyed by `HMAC-SHA256(salt_today, ip)`.
    - **Unique visitors per day** (decided). It computes
      `vh = first 16 hex of HMAC-SHA256(salt_today, ip || ua_family || app)` and attaches only
      `vh` to the batch it forwards. `ua_family` is the browser family and major version from
      the UA header (for example `Safari 26`), and `app` is the in-app browser (`instagram` or
      empty). The hub stores `vh` on the session row and counts `DISTINCT vh` per day.
  - `salt_today` is 32 random bytes made by the agent at midnight UTC and **held in memory only**.
    It is never written and never sent to the hub, so yesterday's hashes cannot be recomputed or
    joined to today's, and the hub could not reverse a `vh` even with the database. A restart
    makes a new salt; the cost is a small overcount of that day's visitors.
  - The agent forwards to the hub only the validated body, `vh`, a bot flag, and its own receive
    time. There is no IP, no UA string and no `X-Forwarded-For`.
  - nginx keeps `access_log off` on the beacon location.
  - Neither the agent's nor the hub's `tracing` ever logs the IP, the UA or a body, only counts
    and reasons.
- **The fallback path** (direct browser → hub with CORS, for apps with no agent) has the hub do
  the same hashing with its own in-memory salt. The IP then reaches the hub's host, but it is
  still never stored. Chore-A-Gry does not use this path.
- **Data minimisation.**
  - Size classes, not exact resolutions.
  - GPU vendor and architecture, not device strings.
  - The referrer host, not the URL.
  - The browser's own parse, not the UA string.
  - Error messages scrubbed of quoted text.
- **Retention.**
  - Raw sessions and events: **90 days**.
  - Daily rollups with no session-level rows: kept.
  - Error fingerprints: kept while they are still being seen, deleted 180 days after
    `last_seen`.
- **No third parties.** Self-hosted: no analytics SaaS and no scripts from other sites. The
  stats go only to the author's own server.

### PECR (regulation 6: storage and access on the device)

- **Why it is in scope.** Reading the screen size, the GPU adapter info, `navigator.webdriver`
  and whether a save exists, all for analytics, is "gaining access to information stored in
  terminal equipment". The ICO's guidance on storage and access technologies treats such reads
  like cookies. So reg 6 applies even with no cookie.
- **The analytics exemption.** The **Data (Use and Access) Act 2025** amended PECR to add
  exemptions from consent. One covers **statistical purposes**: information collected only to
  see how the service is used, so as to improve it. Its conditions are:
  - clear and comprehensive information about the purpose;
  - a simple, free way to object;
  - no use for any other purpose.
  - This design meets them: the notice on the title screen, the opt-out switch and `?stats=0`,
    GPC honoured, and purpose-bound use.
- **Check:** that these DUAA provisions on storage and access are **in force** at launch (they
  were commenced in stages), against the ICO's current guidance.
- **If they are not in force yet.** The strict reading of the old rules wants **consent** for
  analytics reads. The safe options are:
  - **(a)** Ship MVP **phase 0** only (§8): an nginx hit counter that reads nothing from the
    device. It only sends the campaign tag already in the URL, so it arguably falls outside
    reg 6. The full beacon waits for commencement.
  - **(b)** Show a one-click "Share anonymous stats?" choice on the title screen, default off
    until answered. It costs data: many Instagram visitors will never answer.
- **Not covered by any exemption.** Using the data for anything but improving the game, such as
  advertising or sharing.

### UK GDPR

- **Is it personal data?** Probably, in part. A per-load `sid` with a device class, GPU and
  browser could single someone out in a small population, and the IP is processed transiently.
  Treat it as personal data and make the processing light.
- **Lawful basis.** Legitimate interests (Art 6(1)(f)): understanding reach and fixing crashes in
  a free game. Write a short legitimate-interests assessment (half a page) in the sentinalysis
  repo, under `docs/`.
- **Transparency (Art 13).** The privacy note must name the controller and a contact, the
  purposes, the basis, the retention and the right to object.
- **Rights.** With no identifiers, access and erasure requests can rarely be matched to a
  person. Say so. The opt-out is the effective right to object.
- **Security.**
  - The agent listens on localhost only, and the IP never leaves the game server.
  - The agent→hub link is HTTPS with a bearer token. Postgres is never published, and the
    dashboard is behind auth.
  - Backups are encrypted.
- **No processors** beyond the hosting providers. **Check the regions** of the game server (where
  IPs are processed transiently) and of the hub's host for `sentinalysis.formasimplex.com` (where
  the pseudonymous rows live). A non-UK/EEA region is a restricted transfer (US: the UK-US data
  bridge, if the provider is certified).
- **Data protection fee.** An individual processing personal data for a non-household purpose
  may owe the ICO fee. **Check** whether an exemption applies to this hobby case.
- **Children.** If under-18s are likely to play, the ICO's Children's Code expects
  high-privacy defaults. This design (no profiling, no identifiers) is already close. A default
  of off for handheld devices is an option.

### A short privacy note for the site

Replace the line at `executor-wasm/index.html:138` and add a `privacy.html` (served like
`assets/CREDITS.txt`; `deploy.sh` would need it added to its include list):

> **Privacy.** No accounts, no cookies, no ads. To see how many people play and whether the game
> runs well, this page sends **anonymous** counts to our own server and to no one else. They
> cover which build you have, how long it took to load, your browser and kind of graphics card,
> the frame rate, any errors, and how far you get (scenes reached, secrets found). Your IP address
> is never stored and never leaves the game's server. To count people rather than page loads, a
> visit is turned into a one-way code that only matches other visits **on the same day** and
> cannot be reversed; the key is thrown away each midnight. Raw records are deleted after 90 days;
> only daily totals are kept. **Turn it off** with "Share anonymous stats" in the menu, your
> browser's Global Privacy Control, or `?stats=0`. Your save stays in your browser. Feedback keeps
> only what you send. Questions: *[contact]*. Controller: *[name]*.

In the same release, also update:

- `beta.js`'s header comment;
- `harness/tasks/beta.md` B14 and the testers' note;
- `feedback.js` `PRIVACY`, which is still true as it stands.

---

## 4. Server side in sentinalysis

### The path (decided)

```
browser ──POST same-site──▶ choreagry.com/api/beacon            (nginx, game server)
          ──proxy──▶ sentinalysis AGENT on 127.0.0.1:9001 /beacon (same game server)
                     edge checks, bot flag, vh = HMAC(day salt, ip || ua_family || app),
                     IP dropped, buffered
          ──HTTPS + bearer token──▶ sentinalysis HUB  https://sentinalysis.formasimplex.com/ingest/beacons
                     validate again, store, roll up, serve /dash and /insights/*
```

- **The agent is the edge.** Chore-A-Gry runs on a server that also runs the sentinalysis agent
  (`crates/agent`). This fits sentinalysis's own topology (agents on each host push to the hub
  with a token; PLAN decisions #3, #4 and M3's ingest token). The beacon becomes one more thing
  an agent collects.
- **What it gains.** The IP never leaves the game server. There is no CORS: the page posts to its
  own site. The hub's ingest stays authenticated (bearer token), so the hub has no public,
  tokenless write route on the main path. And a hub outage does not lose beacons, because the
  agent buffers.
- **The fallback for apps without an agent:** `POST https://sentinalysis.formasimplex.com/beacon`
  directly from the browser, with CORS restricted per app (`Access-Control-Allow-Origin` from an
  allowlist, `Vary: Origin`, `POST` only, no credentials). The client sends
  `Content-Type: text/plain`, because cross-origin `sendBeacon` with `application/json` needs a
  preflight that browsers refuse for beacons. The hub runs the same edge checks and hashing
  itself. Chore-A-Gry does not use this path.
- **Route names.** The names here (`/beacon` on the agent, `/ingest/beacons` and `/beacon` on the
  hub) are this plan's proposal. The sentinalysis side is being built on the branch
  `app-telemetry` on the Studio (at the time of writing, uncommitted work under
  `crates/core/src/telemetry/`, `ports.rs`, `labels.rs`, `error.rs`). Where they differ,
  **that branch wins**, and this document and `config.js` follow it.

### Fitting the hexagon

The slice goes in sentinalysis's own layers and naming. The module names are indicative; the
branch decides.

```
crates/core/src/
  telemetry/             BeaconBatch, BeaconEvent (serde, #[serde(tag = "k")]), ForwardedBatch
                         (the batch + vh + bot + agent receive time; no IP field exists),
                         validate() (pure: caps, enums, clamps, monotonic t), normalise_campaign,
                         ua_family(&str), ua_is_bot(&str), playtime_bucket
  ports.rs               + trait BeaconSink    (agent outbound: forward batches to the hub)
                         + trait BeaconIngest  (hub inbound: accept a forwarded batch)
                         + trait BeaconStore   (hub outbound: append, upsert session, rollup, purge)
                         + trait InsightsQuery (hub inbound: the dashboard's read model)
                         + trait AlertNotify   (hub outbound: send an alert line)
crates/agent/src/
  beacon/edge.rs         actix: POST /beacon on 127.0.0.1 (origin, size, token bucket, shed,
                         validate, bot flag)
  beacon/privacy.rs      DaySalt (in-memory, rotates 00:00 UTC): HMAC for rate-limit keys and vh
  beacon/buffer.rs       bounded queue; flush every 2 s or 200 events; retry with backoff (B7's
                         rule); spills to a capped file only if the author agrees (§9)
  sink.rs                RestBeaconSink: POST batches to the hub with the bearer token
crates/hub/src/
  beacon/ingest.rs       actix: POST /ingest/beacons (bearer token) + the CORS fallback POST /beacon
  beacon/writer.rs       bounded mpsc -> batched INSERTs every 1 s or 500 events
  store/memory.rs        InMemoryBeaconStore (tests/dev)
  store/postgres.rs      PostgresBeaconStore (sqlx)
  insights.rs            GET /insights/*
  dash.rs                GET /dash: one static page, include_str!
  ops.rs                 GET /ops/metrics + counters
  alerts.rs              the alert task + notifier adapters
crates/hub/dash/         index.html, dash.js, uplot.min.js (vendored, MIT), dash.css
migrations/              20261210000001_web_beacons.sql, 20261210000002_web_rollups.sql
loadtest/                beacon.k6.js
```

- **New workspace dependencies:**
  - agent: `hmac`, `sha2`, `rand`, and an HTTP client (`awc`, which comes with actix, or
    `reqwest`);
  - hub: `actix-cors` (fallback path only), `metrics` and `metrics-exporter-prometheus`, and
    `sqlx` with runtime-checked `query`/`query_as`, so CI needs no database at compile time;
  - test-only: `testcontainers` or `sqlx::test` for Postgres.
- **The `PLAN.md` Key Decision row** belongs on the branch: "Web beacons are collected at the
  edge by the agent beside the app, hashed and stripped of IP there, and pushed to the hub with
  the agent's token. A CORS route on the hub is a fallback for apps without an agent." The risk
  register gains: *public edge endpoint → abuse, junk data* (mitigated at the agent) and *CORS
  fallback → public tokenless write on the hub* (allowlist, rate limits, off unless configured).

### The agent's edge endpoint (`POST /beacon` on `127.0.0.1:9001`)

The public URL is `POST https://choreagry.com/api/beacon`. nginx proxies it, as an exact
`location =`, to the agent. It is same-site, first-party, and avoids `collect` / `analytics` /
`track` in the path, which ad blockers' generic lists match more often.

**Checks, in order, each with a counter `beacon_rejected_total{reason}`:**

1. **Method and size.** `POST` only. `Content-Length` ≤ 8192 (nginx `client_max_body_size 8k`,
   with actix `web::JsonConfig::limit(8192)` as a second wall) → otherwise `413`.
2. **Origin.** `Origin` must be in `BEACON_ORIGINS` (default `https://choreagry.com`), or, when
   there is no Origin, `Sec-Fetch-Site: same-origin` → otherwise `403`. It is not real auth (curl
   can forge it), but it removes drive-by noise.
3. **Rate limit.**
   - nginx `limit_req zone=cag_beacon` (2 r/s per address, burst 20).
   - Then the agent's token bucket per `HMAC(salt, ip)`: 60 batches and 600 events per 10
     minutes.
   - Then a global shed: 300 req/s, beyond which `503`.
   - Over a limit → `429` with `Retry-After`.
4. **Schema** (`core` validate) → `400` with `{"ok":false,"error":"…"}`:
   - `v` must be 1, and `sid` must match `[0-9A-Za-z]{16}`;
   - 1 to 30 events;
   - unknown `k` inside v1 are **dropped and counted**, not rejected, for forward compatibility;
   - strings are capped at 200, enums are whitelisted, numbers are clamped (`t` 0..6 h, load ms
     0..600 000, fps 0..500);
   - unknown fields are ignored and not forwarded.
5. **Bot flag (forwarded and stored, not rejected, so it can be audited).** It is set by any of:
   - the UA header matching
     `bot|crawl|spider|slurp|HeadlessChrome|Lighthouse|PTST|facebookexternalhit|Instagram.*Preview`;
   - `wd: true` in the body.
   The hub adds a third rule in its rollup: a `start` with no `gpu` and no further event within
   30 minutes. Dashboard queries add `WHERE NOT bot`. JS-only beacons already exclude crawlers
   that run no scripts, including Instagram's link-preview fetcher.
6. **Hash and strip.** The agent computes `vh` from the IP, the UA family and `app`, then drops
   the IP and the UA header. It enqueues `{batch, vh, bot, recv_at}` and answers **`204` at
   once**. If the queue (10 000 events) is full: `503`, and `beacon_dropped_total` goes up.
7. **Forward.**
   - The agent flushes every 2 s or 200 events to the hub's `POST /ingest/beacons` with
     `Authorization: Bearer <AGENT_TOKEN>`.
   - It retries with bounded exponential backoff (1 s up to 60 s, as SPEC B7) while the hub is
     down, holding up to the queue's cap. The oldest `tick` events are dropped first when full,
     never `start` / `load` / `play`.
   - It sends `Content-Encoding: gzip` for batches over 4 KB.

- **Response to the page.** `204`, empty. Or `200 {"perf":0}` when perf sampling is switched off.
  The agent learns that from the hub's last answer, or from its own `BEACON_PERF=0`.
- **Latency target.** p99 < 2 ms at the agent (no network or database on the request path).

### The hub's ingest

- **`POST /ingest/beacons`** takes a bearer token (one per agent or app) and an array of
  forwarded batches.
  - It validates again with the same `core` function (defence in depth: a stolen token still
    cannot write junk).
  - It deduplicates `(sid, seq)`, so a retried forward is harmless.
  - A batch with `seq > 0` for an unknown `sid` is held for 10 minutes waiting for its `start`,
    then dropped. A session is capped at 500 events.
  - It answers `200 {"accepted":n,"dropped":m}`, or `401` / `400` / `413` / `503`.
- **`POST /beacon` (the CORS fallback)** runs the agent's edge checks and hashing in the hub
  itself. It is off unless `BEACON_CORS_ORIGINS` is set.
- **The writer** is a bounded channel feeding batched inserts, as below.

### Storage schema (Postgres)

```sql
-- migrations/20261210000001_web_beacons.sql
CREATE TABLE web_sessions (
  sid            text PRIMARY KEY,               -- per page load, random, client-made
  day            date        NOT NULL,           -- UTC day of first receipt
  started_at     timestamptz NOT NULL,           -- server time of first receipt
  last_seen      timestamptz NOT NULL,
  vh             text,                           -- same-day visitor hash (16 hex) from the agent
  bot            boolean     NOT NULL DEFAULT false,
  beta           smallint, build_hash text, build_dirty boolean,
  src_source     text, src_medium text, src_campaign text, src_content text,
  ref_host       text, in_app text,
  dev_kind       text, os text, browser text, browser_major smallint,
  screen_class   text, dpr real, touch boolean, lang text,
  returning      boolean,
  quality        text, quality_from text,
  gpu_ok         text, gpu_vendor text, gpu_arch text, gpu_fallback boolean, gpu_short text[],
  load_ok        boolean, load_why text,
  load_pre_ms int, load_mod_ms int, load_wasm_ms int, load_assets_ms int,
  played         boolean NOT NULL DEFAULT false, play_how text, play_input text, play_at_ms int,
  active_s       int     NOT NULL DEFAULT 0,
  scenes         int     NOT NULL DEFAULT 0,
  eggs           text[]  NOT NULL DEFAULT '{}',
  ended          boolean NOT NULL DEFAULT false
);
CREATE INDEX web_sessions_day      ON web_sessions (day) WHERE NOT bot;
CREATE INDEX web_sessions_campaign ON web_sessions (day, src_campaign) WHERE NOT bot;
CREATE INDEX web_sessions_live     ON web_sessions (last_seen);
CREATE INDEX web_sessions_build    ON web_sessions (build_hash, started_at);

CREATE TABLE web_events (                         -- append-only, the raw record
  sid          text        NOT NULL,
  seq          int         NOT NULL,
  idx          smallint    NOT NULL,             -- position in the batch
  received_at  timestamptz NOT NULL,
  t_ms         int         NOT NULL,
  kind         text        NOT NULL,             -- start|gpu|load|play|tick|end|err|ms
  data         jsonb       NOT NULL,             -- the validated event, known fields only
  PRIMARY KEY (sid, seq, idx)
);
CREATE INDEX web_events_kind_time ON web_events (kind, received_at);

CREATE TABLE web_perf (                           -- one row per perf-bearing tick
  sid text NOT NULL, received_at timestamptz NOT NULL,
  quality text, in_car boolean, scene text,
  fps_p50 smallint, fps_p10 smallint, fps_min smallint,
  ft_p95 real, ft_p99 real, over50 smallint, over100 smallint
);
CREATE INDEX web_perf_time ON web_perf (received_at);

CREATE TABLE web_errors (                         -- one row per fingerprint
  fp text PRIMARY KEY, kind text NOT NULL, sample text NOT NULL,
  first_seen timestamptz NOT NULL, last_seen timestamptz NOT NULL,
  first_build text, last_build text
);
CREATE TABLE web_error_days (
  day date NOT NULL, fp text NOT NULL REFERENCES web_errors(fp) ON DELETE CASCADE,
  build_hash text NOT NULL DEFAULT '', sessions int NOT NULL, hits int NOT NULL,
  PRIMARY KEY (day, fp, build_hash)
);
```

```sql
-- migrations/20261210000002_web_rollups.sql   (kept after raw rows are purged)
CREATE TABLE web_daily (
  day date NOT NULL, src_source text NOT NULL DEFAULT '', src_campaign text NOT NULL DEFAULT '',
  src_content text NOT NULL DEFAULT '', in_app text NOT NULL DEFAULT '',
  dev_kind text NOT NULL DEFAULT '', browser text NOT NULL DEFAULT '', gpu_ok text NOT NULL DEFAULT '',
  sessions int NOT NULL, visitors int NOT NULL,         -- visitors: distinct vh per day
  gpu_okay int NOT NULL, loaded int NOT NULL, played int NOT NULL,
  played_5m int NOT NULL, reached_scene2 int NOT NULL, found_egg int NOT NULL,
  load_p50_ms int, load_p90_ms int, active_s_sum bigint NOT NULL,
  PRIMARY KEY (day, src_source, src_campaign, src_content, in_app, dev_kind, browser, gpu_ok)
);
CREATE TABLE web_daily_perf (
  day date NOT NULL, gpu_vendor text NOT NULL DEFAULT '', browser text NOT NULL DEFAULT '',
  quality text NOT NULL DEFAULT '', ticks int NOT NULL,
  fps_p50_med smallint, fps_p10_med smallint, ft_p95_med real, over100_sum int,
  PRIMARY KEY (day, gpu_vendor, browser, quality)
);
CREATE TABLE web_daily_ms (
  day date NOT NULL, m text NOT NULL, id text NOT NULL, sessions int NOT NULL,
  PRIMARY KEY (day, m, id)
);
```

- **The writer task** upserts `web_sessions` from `start`, `gpu`, `load`, `play`, `tick` and
  `end`:
  - It updates `last_seen`, `active_s += act`, `scenes` and the `eggs` array.
  - It appends each event to `web_events`, `web_perf` rows from perf ticks, and `web_errors` /
    `web_error_days` from `err` and `end.errs`.
  - It works in one transaction per flush.
- **Rollups.** A tokio interval task:
  - **Every 10 min:** recomputes **today and yesterday** into `web_daily*` (`INSERT … ON
    CONFLICT DO UPDATE`). Idempotent, so a missed run heals itself.
  - **Daily at 03:00 UTC:**
    `DELETE FROM web_events / web_perf / web_sessions WHERE received_at/started_at < now() - interval '90 days'`
    (`BEACON_RETENTION_DAYS`), and deletes `web_errors` whose `last_seen` is older than 180 days.
  - The purge only runs if the rollup for those days exists.
- **MVP shortcut.** At campaign volumes the dashboard can query `web_sessions` directly. The
  rollup tables matter from the first purge (day 90), so they can land in P2.
- **Timescale** (sentinalysis M4) is not needed at this scale. The tables are plain and partition
  cleanly later if ever needed.

---

## 5. Dashboard and observability

### Technology

sentinalysis has none yet ("external dashboards" consume the REST API). Two options:

- **A. Recommended: a REST read model in the hub plus one static page served by the hub.**
  - `GET /insights/*` returns JSON (the `InsightsQuery` port, which also serves any future
    external dashboard).
  - `GET /dash` serves one HTML page built into the binary (`include_str!`): vanilla JS plus
    vendored **uPlot** (45 KB, MIT). No build step, no Node in the Rust repo, one container.
    Charts poll every 30 s, and the live panel every 10 s.
  - It fits "hub serves REST to dashboards" and keeps all logic behind ports.
- **B. Grafana** (OSS container) reading Postgres through a read-only role.
  - More panels for free, and alerting built in.
  - But one more service to run and update. It bypasses the REST port and couples the dashboard
    to the table layout.
  - Good for P2+ if the author wants ad-hoc exploration (§9).

### Read API (hub, on `sentinalysis.formasimplex.com` behind the dashboard's auth)

| Route | Returns |
|---|---|
| `GET /insights/visits?from=&to=&by=day\|hour` | sessions, visitors, played per bucket |
| `GET /insights/campaigns?from=&to=` | per `src_source/src_campaign/src_content/in_app`: sessions, gpu-ok %, played %, played ≥5 min %, egg % |
| `GET /insights/funnel?from=&to=&campaign=` | landed → WebGPU ok → loaded → played → 5 min → scene 2 reached → egg found |
| `GET /insights/support?from=&to=` | `gpu_ok` by browser/os/in_app (what share cannot run it, and why) |
| `GET /insights/load?from=&to=&by=gpu\|browser\|dev_kind` | load_assets_ms p50/p90/p99, as histogram buckets |
| `GET /insights/perf?from=&to=&by=gpu\|browser\|quality` | fps p50/p10 medians, ft p95, % ticks with over100 |
| `GET /insights/errors?from=&to=` | top fingerprints: kind, sample, sessions affected, error-session rate, first/last build |
| `GET /insights/versions?hours=72` | sessions per hour by `build_hash` (adoption after a deploy) |
| `GET /insights/live` | sessions with `last_seen > now() - 2 min`: count, by scene / dev_kind / campaign |
| `GET /insights/milestones?from=&to=` | sessions reaching each scene id / egg / first |
| `GET /insights/ops` | the hub's own health (below), as JSON for the Ops panel |

Example queries behind them:

```sql
-- visits per day by campaign
SELECT day, coalesce(nullif(src_campaign,''),'(none)') AS campaign,
       count(*) AS sessions, count(DISTINCT coalesce(vh, sid)) AS visitors,
       count(*) FILTER (WHERE played) AS played
FROM web_sessions WHERE NOT bot AND day BETWEEN $1 AND $2
GROUP BY 1, 2 ORDER BY 1, 3 DESC;

-- funnel
SELECT count(*)                                         AS landed,
       count(*) FILTER (WHERE gpu_ok = 'ok')            AS webgpu_ok,
       count(*) FILTER (WHERE load_ok)                  AS loaded,
       count(*) FILTER (WHERE played)                   AS played,
       count(*) FILTER (WHERE active_s >= 300)          AS played_5m,
       count(*) FILTER (WHERE scenes >= 2)              AS reached_scene2,
       count(*) FILTER (WHERE cardinality(eggs) > 0)    AS found_egg
FROM web_sessions WHERE NOT bot AND day BETWEEN $1 AND $2
  AND ($3::text IS NULL OR src_campaign = $3);
```

### Panels on `/dash`

1. **Visits per day**: sessions and visitors as stacked bars by source (instagram, direct,
   other), with played as a line.
2. **Campaign attribution**: a table by campaign / content (bio link, story sticker, ad) and
   in-app browser, with the conversion columns.
3. **Funnel**: horizontal bars, with drop-off %, filterable by campaign and device kind.
4. **Can't run it**: the `gpu_ok` breakdown by browser / OS / in-app browser. For the Instagram
   crowd (phones inside Instagram's in-app browser) this is likely **the** number to watch.
5. **Load time**: the distribution of `load_assets_ms` by device kind and GPU vendor, with
   p50/p90.
6. **Frame rate**: median fps p50/p10 and % of minutes with frames over 100 ms, by GPU vendor ×
   quality, and by browser.
7. **Errors**: the error-session rate per day, and the top 10 fingerprints with sample message,
   kind, sessions affected and the builds it was seen in.
8. **Version adoption**: sessions per hour by build hash over the last 72 h, with a marker at
   each new hash's first sighting (or at an explicit deploy marker; see §6).
9. **Live now**: sessions seen in the last 2 minutes, which scene they are in, and their device
   kind.
10. **Milestones**: % of played sessions reaching each story scene, each egg and each first.
11. **Playtime**: the distribution of `end.bucket` / `active_s`.
12. **Ops**: see below.

### Observability of the ingest itself

- **In-process metrics** (`metrics` crate) on both sides. The hub exposes its own at
  `GET /ops/metrics` (Prometheus text, for later scraping), and each agent reports its counters
  to the hub with every forward. `/insights/ops` summarises both. The agent's counters are:
  - `beacon_requests_total{status}`, `beacon_rejected_total{reason}`, `beacon_dropped_total`;
  - `forward_queue_depth`, `forward_retries_total`, `forward_last_success_timestamp`, and the
    age of the oldest buffered event.

  The hub's counters are:
  - `beacon_requests_total{status}` and `beacon_request_seconds` (histogram, handler time);
  - `beacon_rejected_total{reason=size|origin|rate|schema|dupe|cap}`,
    `beacon_events_total{kind}` and `beacon_dropped_total`;
  - `beacon_queue_depth`, `writer_flush_seconds`, `writer_errors_total`;
  - `rollup_last_success_timestamp` and `purge_last_success_timestamp`;
  - `db_pool_in_use` and `db_up`.
- **Game server health.** The same agent that forwards beacons runs on the game server. When
  its system collector lands (sentinalysis M1–M3), it reports that server's RAM and disk to the
  hub as well. The Ops panel then shows the box the game is served from, which is
  sentinalysis's original purpose.
- **Alerts.** A tokio task evaluates the rules each minute and sends through the `AlertNotify`
  port. The adapter (ntfy.sh, Telegram or SMTP) is an open question.
  - **No beacons in 30 min** while the campaign window is on (`ALERT_QUIET_MIN`): a dead-man
    switch for the ingest path or a broken page.
  - **Beacon `5xx` > 1%** or **p99 handler > 50 ms** over 5 min.
  - **An agent silent for 5 min**, or its forward queue more than 10 minutes old: the hub is
    unreachable from the game server, or the token is wrong.
  - **`writer_errors_total` rising**, or the queue > 80% full.
  - **Error-session rate > 5%** in the last hour (with at least 20 sessions), or **a new `panic`
    fingerprint** seen in more than 3 sessions.
  - **Rollup or purge not succeeded in 26 h.**
  - Disk > 80%, once the agent reports it.
  - Each alert fires once and then re-arms after recovery, so there are no floods.
- **External dead-man.** The hub cannot report its own death. A `launchd` job on the Studio (or
  any free uptime checker) runs two checks every 5 minutes and notifies on failure:
  - `curl -fsS https://choreagry.com/api/beacon/health`, an nginx `location =` proxied to the
    agent's `/health`. The agent answers 503 if it has not forwarded successfully in 10 min, so
    this one check covers the whole path.
  - `curl -fsS https://sentinalysis.formasimplex.com/health` for the hub itself.

---

## 6. Deploy and ops

### Topology (decided)

```
player ──https──▶ choreagry.com (nginx, game server: the Linode)
                     ├─ /                      static game (/var/www/choreagry)
                     ├─ = /api/feedback        → 127.0.0.1:8787 (feedback container)
                     ├─ = /api/beacon          → 127.0.0.1:9001/beacon (sentinalysis AGENT)
                     └─ = /api/beacon/health   → 127.0.0.1:9001/health
agent ──https + bearer token──▶ sentinalysis.formasimplex.com/ingest/beacons
author ──https──▶ sentinalysis.formasimplex.com (nginx, auth)
                     ├─ /dash, /insights/*, /ops/metrics → hub
                     ├─ /ingest/*  (token, agents only)  → hub
                     ├─ /beacon    (CORS fallback; off unless configured) → hub
                     └─ everything else 404
hub ◀──▶ postgres (container network only, never published)
```

- **The game server runs the agent**, in Docker Compose beside the feedback container, bound to
  `127.0.0.1:9001` only. nginx's exact location is the one way in from outside. The agent holds
  no database: only its in-memory buffer and the day salt.
- **The hub and the dashboard run on `sentinalysis.formasimplex.com`** (decided; "probably" this
  name). Which machine serves that name is open (§9). The hub needs a public HTTPS name for agents
  and for the author, Postgres beside it, and backups. It could share the Linode, as another
  compose project behind its own nginx server block, or use a host of its own.
- The Studio is not a good home for the hub. It is on a home LAN (`192.168.1.120`), so exposing
  it means a tunnel and the uptime of the home connection.

### Files, in sentinalysis (on the `app-telemetry` branch, not this repo)

**For the game server (the agent):**

- `deploy/agent/docker-compose.yml`:
  - `agent`: image `ghcr.io/<org>/sentinalysis-agent:sha-…`, `127.0.0.1:9001:9001`,
    `read_only`, `cap_drop: [ALL]`, `mem_limit: 128m`, json-file logs capped at 1 MB × 2.
  - Later, read-only mounts of `/proc` and the disks for the system collector.
- `deploy/agent/.env.example`:
  - `AGENT_BIND_ADDR=0.0.0.0:9001` (inside the container) and
    `HUB_URL=https://sentinalysis.formasimplex.com`;
  - `AGENT_TOKEN=<from the hub>` and `AGENT_HOST=choreagry`;
  - `BEACON_APP=chore-a-gry` and `BEACON_ORIGINS=https://choreagry.com`;
  - `BEACON_PERF=1` and `BEACON_QUEUE_MAX=10000`.
- `deploy/agent/nginx-beacon.conf`: a snippet included in the choreagry.com 443 block next to the
  feedback one, as `include /etc/nginx/snippets/choreagry-beacon*.conf;`:

  ```nginx
  location = /api/beacon {
      limit_except POST { deny all; }
      limit_req zone=cag_beacon burst=20 nodelay;
      limit_req_status 429;
      client_max_body_size 8k;
      client_body_buffer_size 8k;
      proxy_pass http://127.0.0.1:9001/beacon;
      proxy_http_version 1.1;
      proxy_set_header Host $host;
      proxy_set_header X-Real-IP $remote_addr;       # hashed by the agent in memory, then dropped
      proxy_set_header X-Forwarded-For "";
      proxy_connect_timeout 2s; proxy_send_timeout 5s; proxy_read_timeout 5s;
      access_log off;
      add_header Cache-Control "no-store" always;
      add_header X-Content-Type-Options "nosniff" always;
  }
  location = /api/beacon/health {
      limit_except GET { deny all; }
      proxy_pass http://127.0.0.1:9001/health;
      access_log off;
      add_header Cache-Control "no-store" always;
  }
  location ^~ /api/beacon/ { return 404; }
  ```

- `deploy/agent/nginx-zone-cag-beacon.conf`: goes in `/etc/nginx/conf.d/` (http context, where
  `limit_req_zone` must live). It holds one line:
  `limit_req_zone $binary_remote_addr zone=cag_beacon:1m rate=2r/s;`

**For the hub's host:**

- `deploy/hub/docker-compose.yml`:
  - `hub`: image `ghcr.io/<org>/sentinalysis-hub:sha-…`, published on `127.0.0.1:9000`,
    `read_only`, `cap_drop: [ALL]`, `mem_limit: 256m`.
  - `db`: `postgres:17-alpine`, volume `sentinalysis-pg`, `mem_limit: 384m`, not published. An
    existing Postgres on that host can be used instead, with its own role and database.
- `deploy/hub/.env.example`:
  - `DATABASE_URL` and `HUB_BIND_ADDR=0.0.0.0:9000`;
  - `AGENT_TOKENS=<name>:<sha256 of token>,…` (the hub stores only token hashes);
  - `BEACON_CORS_ORIGINS=` (empty: the fallback is off);
  - `BEACON_RETENTION_DAYS=90` and `DASH_KEY=<random>`;
  - `ALERT_NOTIFY=ntfy|telegram|smtp` and its settings, and `ALERT_QUIET_MIN=30`.
- `deploy/hub/nginx-sentinalysis.conf`:
  - `server_name sentinalysis.formasimplex.com;` with `access_log off`.
  - `/dash`, `/insights/` and `/ops/metrics` sit behind `auth_basic` (`.htpasswd-sentinalysis`),
    with `proxy_set_header X-Dash-Key <DASH_KEY>`. The hub refuses those routes without the key,
    as defence in depth.
  - `/ingest/` has no basic auth (the bearer token is the auth), `client_max_body_size 256k`, and
    `limit_req` per address.
  - `/beacon` is proxied only once the CORS fallback is turned on. `/health` is public.
  - Everything else returns 404.

### Tokens

- The author makes one token per agent on the hub's host: `openssl rand -hex 32`. Its SHA-256 goes
  in `AGENT_TOKENS`, and the token itself goes in the game server's agent `.env` (mode 600).
  Tokens never go in git, and are never logged (AGENTS.md: "mask the ingest token").
- Rotation: add the new token's hash, update the agent, then remove the old one.

### TLS

- The beacon path uses choreagry.com's existing Let's Encrypt certificate. The page never talks
  to another name.
- `sentinalysis.formasimplex.com` needs a DNS A/AAAA record to the hub's host and
  `sudo certbot --nginx -d sentinalysis.formasimplex.com` there.
- The agent verifies the hub's certificate (rustls with the system roots; no `insecure` flag).

### Building the image

sentinalysis's intended path is CI → GHCR → pull. It has **no git remote**, so to get there:

1. Create the GitHub repo, push `main`, and set `IMAGE_ORG`. CI already builds and pushes
   `linux/amd64` images.
2. On the game server: `cd /opt/sentinalysis-agent && docker compose pull && docker compose up -d`.
   On the hub's host, the same in `/opt/sentinalysis-hub`.

Fallback if the remote is not wanted yet: `docker buildx build --platform linux/amd64` on the
Studio (it is arm64, so this is emulated and slow: expect 15–30 min), then `docker save | ssh …
docker load`. Do not compile Rust on the Linode itself: actix and sqlx need about 2 GB of RAM to
build. Both images are needed, `sentinalysis-agent` and `sentinalysis-hub`; CI already builds
both.

### Migrations

The hub runs `sqlx::migrate!()` at start-up. The migrations are additive, and the hub refuses to
start if a migration fails (`db_up` = 0, `/health` 503).

### Deploying the game side

- This is a page-only change. `telemetry.js`, `telemetry-events.js`, `config.js`, `main.js`,
  `beta.js`, `index.html` and `privacy.html` go up with the next `deploy.sh` run, or by CLAUDE.md's
  page-only route (copy plus `gzip -9 -k -f`).
- `deploy.sh`'s include list already covers `/*.js`. Add `--include '/privacy.html'`.
- **Order:**
  1. The hub, with its token, checked with `curl https://sentinalysis.formasimplex.com/health`.
  2. The agent on the game server, checked with `curl http://127.0.0.1:9001/health`. It answers
     ok only once it has reached the hub with its token.
  3. The nginx snippet, checked with
     `curl -X POST -H 'Origin: https://choreagry.com' -d @start.json https://choreagry.com/api/beacon`
     → 204, and the session then showing on `/dash`.
  4. The page last.
  A page that goes up first just hits a 404, and its circuit breaker stops it quietly.

### Deploy marker (optional)

`deploy.sh` could end with
`curl -fsS -X POST -H "X-Dash-Key: $CAG_STATS_KEY" https://sentinalysis.formasimplex.com/insights/deploys -d "{\"hash\":\"…\"}"`.
The key lives only on the Studio. Without it, the versions panel infers a deploy from a hash's
first sighting, which is good enough.

### Backups

A nightly `pg_dump | gzip` to `/var/backups/sentinalysis/`, keeping 14 days. Rollups are the
part worth keeping.

### Runbook additions

Add a `docs/RUNBOOK.md` section in sentinalysis covering: restart, how to read the logs, the kill
switches, and purging all telemetry. The kill switches are:

- `BEACON_PERF=0` (on the agent);
- nginx `return 204` on `/api/beacon` on the game server, to stop collecting without touching the
  page;
- stopping the agent (the page's beacons then get 502s and its circuit breaker stops them);
- `STATS = ''` in the game's `config.js` to stop the page sending.

---

## 7. Testing

### Game (this repo)

- **Unit tests for the event builder.** `harness/telemetry/events.test.mjs` (`node --test`, the
  convention of `harness/animq/*.test.mjs`) imports `executor-wasm/telemetry-events.js` and
  checks:
  - campaign parsing: `utm_*`, `?c=ig…`, the referrer host only, in-app detection for the
    Instagram, Facebook, TikTok and Xbox UAs;
  - screen and dpr classes; playtime buckets; percentile maths on a known histogram;
  - error normalisation (same panic at a different address → same `fp`; quoted text scrubbed);
  - `diffSnapshot` (a scene change emits `ms scene` once; `derby_played` 0→1 emits `ms egg
    derby`; a repeat emits nothing);
  - the envelope stays under 4 KB with 30 worst-case events;
  - opt-out precedence (`?stats=0`, stored off, GPC, under test).
- **Contract tests.** The schema's owner is sentinalysis. Shared **golden fixtures** are kept in
  both repos:
  - `sentinalysis/crates/core/tests/fixtures/beacon/v1/*.json`, one valid file per event kind
    plus `invalid/*.json`;
  - an identical copy in `heatwave/harness/telemetry/fixtures/v1/`.
  - sentinalysis: `crates/core/tests/beacon_contract.rs` checks that every valid fixture
    deserialises and validates, and that every invalid one is rejected with the expected error.
  - Game: `events.test.mjs` checks that what the builder produces for scripted inputs **equals**
    the fixtures, after masking `t` and `sid`.
  - A drift check, `harness/telemetry/fixtures.sha256`, is compared by the test against the
    sentinalysis copy when `SENTINALYSIS_DIR` is set. That is a manual step when either side
    changes; note it in both READMEs. Bump `v` for any breaking change.
- **Snapshot fields the page reads.** A node test parses the field names `telemetry-events.js`
  reads (an exported `READS` list) and checks each appears in `harness/docs/*.md`. This is the
  documentation the core test `every_snapshot_field_is_listed_and_documented` already keeps
  complete. A renamed snapshot field then fails a test instead of silently zeroing a
  dashboard panel.
- **Core (P3b).** A unit test in `core/src/playstats.rs` checks that telling `Paid`, `Out`,
  `Wanted` and `Matched` moves the counts and that unrelated events do not. Plus the told
  re-bless.
- **Harness scenarios.**
  - `harness/hw.mjs` gets `page stub telemetry [down]` beside `stub feedback`.
    - It routes `/api/beacon`: `204`, or `503` with `down`.
    - It keeps the parsed bodies in `report.telemetry`.
    - It turns telemetry on for the page under test (`window.__cagStatsTest = true`, read by
      `telemetry.js` before its first flush, with `page.addInitScript` so it is set before the
      modules run).
  - `telemetry.state()` adds the snapshot fields `telemetry_on`, `telemetry_sent` (events
    accepted), `telemetry_batches`, `telemetry_failed`, `telemetry_kinds` (a comma list of
    kinds sent) and `telemetry_open` (breaker state). They are documented in
    `harness/docs/telemetry.md`.
  - **`harness/scenarios/telemetry.hw`:**
    - `page stub telemetry`;
    - `wait 3` → `expect telemetry_kinds ~ start`, `expect telemetry_kinds ~ gpu`,
      `expect telemetry_kinds ~ load`;
    - press play → `expect telemetry_kinds ~ play`;
    - `story start 02-a` → `until story_scene == 02-a 10` → wait for a flush (a harness command
      `telemetry flush` avoids a 30 s wait) → `expect telemetry_kinds ~ ms`;
    - zero console errors (the harness's own gate).
  - **`harness/scenarios/telemetry-down.hw`:** `page stub telemetry down` → play 30 s →
    `expect telemetry_open == true`, `expect telemetry_failed <= 3`, no console errors, and the
    game snapshot moving as normal (the fps gate as in `smoke`).
  - **`harness/scenarios/telemetry-optout.hw`:** with `?stats=0` → `expect telemetry_on == false`
    and `report.telemetry` empty.
  - `node harness/browsers.mjs pages` (no service at all) must still pass with no console
    error.
  - **A frame-cost check:** `smoke` with telemetry on and perf sampling forced to 1, compared
    with off. Mean frame time within noise. Follow the "baseline do-no-harm" guardrail; this is
    not a feel change, but the same discipline applies.
- **A new task file**, `harness/tasks/telemetry.md` (one file per area, as CLAUDE.md asks), lists
  the phases with their scenarios.

### sentinalysis

- **New SPEC behaviours,** each mapping 1:1 to a test file in sentinalysis style. The numbers and
  names are this plan's proposal; the `app-telemetry` branch decides.
  - **B8** `agent_accepts_valid_beacon_with_204_and_queues_it` (`crates/agent/tests/beacon_edge.rs`).
  - **B9** `agent_rejects_oversize_unknown_version_malformed_and_foreign_origin` (400/403/413).
  - **B10** `agent_rate_limits_per_address_hash` (429, with a fake clock).
  - **B11** `forwarded_batch_carries_no_ip_or_user_agent`. A test agent with a mock hub sends a
    beacon with a known IP and UA, then scans the forwarded bytes and the captured `tracing`
    output for both. The same test runs against the hub's CORS fallback and its stored rows.
  - **B12** `visitor_hash_is_stable_within_a_day_and_changes_when_the_salt_rotates` (fake
    clock; same IP, family and app → same `vh`; a different app → a different `vh`).
  - **B13** `agent_buffers_and_retries_with_backoff_while_hub_is_down` (B7's rule for beacons;
    the oldest ticks are dropped first at the cap).
  - **B14** `hub_ingest_requires_a_valid_agent_token_and_dedupes_seq` (401 without it; a retried
    forward is stored once).
  - **B15** `rollup_is_idempotent_and_purge_keeps_rollups` (Postgres via testcontainers).
  - **B16** `insights_funnel_and_visitors_return_documented_json` (the B5 style, with a contract
    JSON in SPEC.md).
  - **B17** `alert_fires_once_when_an_agent_or_beacons_go_quiet_and_rearms` (fake clock, fake
    notifier).
- **Unit tests in `core`:** validation edge cases, bot UA classification, `ua_family`, campaign
  normalisation, buckets.
- **Load test:** `loadtest/beacon.k6.js`, run with k6 from the Studio against a local agent →
  hub → Postgres in Docker, then once against production at low rate before the campaign.
  - Steady 200 req/s with 5-event batches for 10 min at the agent: agent p99 < 5 ms, no drops,
    the forward queue stays under a few seconds old, the hub's writer keeps up, agent RSS < 64 MB
    and hub RSS < 128 MB.
  - Spike to 1000 req/s for 60 s: `503` shedding, not timeouts; the queue recovers; no OOM.
  - Hub down for 10 min during a steady 50 req/s: the agent buffers, then drains on recovery
    with no duplicates in the database.
  - Abuse: one address at 50 req/s → `429` after the burst, while the others are unaffected.
  - Junk: 10% malformed bodies → counted under `beacon_rejected_total{schema}`, with no panics.
  - Throughput estimate: Instagram campaigns rarely exceed a few sessions per second at peak.
    200 req/s is a margin of over 50 times.

---

## 8. Phasing

### Phase 0: the stopgap, only if the agent and hub cannot be live before the post (about 1–2 h)

**Do this only if the Instagram date comes before phase 1 can land.**

- nginx counts hits at `location = /api/hello { access_log /var/log/nginx/choreagry-hello.log cag_hello; return 204; }`.
  The log format goes in a conf.d file:
  `log_format cag_hello '$time_iso8601 $arg_c $arg_s $arg_d $arg_g $arg_v';`
  It has **no `$remote_addr`**. logrotate keeps 30 days.
- `telemetry.js` in a minimal form calls
  `fetch('/api/hello?c=…&s=…&d=phone&g=ok&v=a1b2c3d', {keepalive:true})` once at start and once
  at play.
- Count with `awk` over the log.
- **Risks.** It reopens an access log the author turned off on purpose (B14), though without
  addresses. It needs the same privacy-line change. The data cannot be imported into
  sentinalysis later (or only by a one-off parse).

### Phase 1: MVP, visits and campaign attribution (game ~1 day; sentinalysis ~3–4 days)

- **Game.**
  - `telemetry-events.js` / `telemetry.js` with `start`, `gpu`, `load`, `play`, heartbeat
    `tick` (no perf) and `end`.
  - The opt-out (switch, `?stats=0`, GPC), the `config.js` `STATS`, and the privacy line plus
    `privacy.html`.
  - `page stub telemetry`, `telemetry.hw` and `telemetry-optout.hw`, and the node unit tests.
- **sentinalysis** (in progress on `app-telemetry`).
  - `core` telemetry types, validation, `ua_family` and the ports.
  - **Agent:** the `POST /beacon` edge (guards, bot flag, day salt and `vh`, IP dropped), the
    buffer, and the `RestBeaconSink` with token and retry.
  - **Hub:** `POST /ingest/beacons` with the agent token check, the in-memory store, then the
    Postgres store and the first migration; the writer task;
    `GET /insights/{visits,campaigns,funnel,support,live}`; `/dash` with panels 1–4 and 9.
  - SPEC B8–B14 and B16; the PLAN ADR; AGILE milestone MW.
  - The GitHub remote plus CI images for both binaries; the agent's compose and nginx snippet on
    the game server; the hub's compose, nginx and certificate at `sentinalysis.formasimplex.com`;
    the agent token.
- **Campaign links.** Fix the tags before posting:
  - bio link: `https://choreagry.com/?utm_source=instagram&utm_medium=social&utm_campaign=<name>&utm_content=bio`;
  - story stickers: `utm_content=story-<n>`;
  - ads: `utm_medium=paid`.
- **Done when:**
  - a real visit from Instagram on a phone shows in the dashboard with the right campaign and
    in-app flag within 60 s;
  - the harness scenarios pass;
  - a load test at 200 req/s passes.
- **Risks.**
  - **Time.** sentinalysis is at M0, so Postgres, migrations, CI, the image path and now two
    deployables (agent and hub on different hosts) are all first-time work.
  - **One more hop.** If the agent cannot reach the hub (DNS, certificate, token), beacons pile up
    in the agent's memory and are lost on its restart. The agent's `/health` and the
    agent-silent alert catch this. Check the whole path end to end before posting.
  - **Legal.** PECR commencement (§3): decide before shipping.
  - **Ad blockers.** uBlock and similar may still block `/api/beacon`, so visits are
    undercounted. Say so on the dashboard. The phase-0 log is just as exposed.
  - **Instagram's in-app browser.** It may kill the page before `pagehide`, losing `end`.
    `start` / `play` are sent early for that reason.

### Phase 2: performance and errors (game ~1 day; sentinalysis ~1.5–2 days)

- **Game.**
  - Perf sampling (snapshot fps histogram, LoAF or rAF frame-time histogram) in `tick`.
  - `err` events via `beta.js` `errorTaps`, with fingerprinting and dedupe.
  - `telemetry-down.hw` and the frame-cost check.
- **sentinalysis.**
  - `web_perf`, `web_errors` and the rollup tables plus the rollup and purge tasks.
  - `/insights/{load,perf,errors,versions,ops}`, panels 5–8 and 12.
  - `/ops/metrics`, the agent's counters on the Ops panel, the alert task plus one notifier, and
    the external dead-man checks.
  - B15 and B17; the k6 spike, abuse and hub-down runs.
- **Risks.**
  - Error text could carry something personal. The scrubber plus a 200-character cap mitigate
    it; review the top 50 samples by hand after the first week.
  - LoAF is Chromium-only, so Safari and Firefox numbers come from the rAF fallback and are not
    exactly comparable. The dashboard splits by browser.
  - Alert noise: tune the thresholds after a week.

### Phase 3: gameplay insights (game ~1–1.5 days; sentinalysis ~1 day)

- **P3a, page only.** `ms` events from snapshot diffs:
  - scenes from `story_scene` / `story_done`;
  - eggs from `clocks_found`, `eggs_picked`, `eggs_genie`, `eggs_yard_said`, `eggs_arcade`
    leaving idle, and `derby_played`;
  - firsts from `in_car` and the vehicle kind.
  - `end.bucket`, `scenes` and `eggs`.
- **P3b, core.** `core/src/playstats.rs` (the hear function plus a snapshot-only feature, two
  list lines, the told re-bless, the docs) for `Paid` / `Out` / `Wanted` / `Matched` / `FairWon`.
- **sentinalysis.** `web_daily_ms`, `/insights/milestones`, and panels 10–11.
- **Risks.**
  - **Snapshot field drift.** The `READS` test covers it.
  - **Spoilers.** The egg ids are names on a private dashboard, so this is fine. They are also
    visible in the page source, which is already public.
  - **Scope creep into gameplay.** None. This reads only; no game behaviour changes, in line with
    "scope to the ask".

### Totals

About 3.5 days for the game and 6.5–8 days for sentinalysis, across all three phases (the agent
edge and its forwarding add about a day over a hub-only design). Phase 1 alone is about 5–6 days.

---

## 9. Open questions for the author

Decided since the first draft, and no longer asked:

- the hub and dashboard live on their own subdomain, probably `sentinalysis.formasimplex.com`;
- unique visitors are counted per day with a daily-salted hash;
- the page posts to its own site (`choreagry.com/api/beacon`), and the sentinalysis agent on the
  game server is the edge.

Still open:

1. **When is the Instagram post?** If it is within about 5 days, do you want the phase-0 nginx
   hit counter (it reopens a minimal, IP-free access log for one path) or no counting until
   phase 1 is live?
2. **PECR route.** Go with the DUAA statistical-purposes exemption (notice plus opt-out, on by
   default), once you have confirmed it is in force? Or put an explicit "Share anonymous stats?"
   choice on the title screen?
3. **The hub's host.** Which machine serves `sentinalysis.formasimplex.com`: the same Linode as
   the game (a second compose project), or a server of its own? And is the name final?
4. **Dashboard.** Option A, the hub-served page (recommended), or Grafana?
5. **sentinalysis repo.** May the plan assume a GitHub remote so CI and GHCR images work for both
   binaries? Which org/user should be `IMAGE_ORG`?
6. **The game server.** Is Docker already installed (the feedback README's step 2), how much free
   RAM and disk is there, and which region is it in? The same for the hub's host, plus whether it
   has a Postgres to reuse. Both regions matter for the UK GDPR transfer question.
7. **Agent buffering.** Should the agent keep its buffer in memory only (lost on restart while the
   hub is down), or spill to a small capped file on the game server? The file would hold `vh`
   values, but never IPs.
8. **Alerts.** Which channel: ntfy, Telegram (there are Telegram bot projects in formasimplex),
   or email? Which hours should the quiet-ingest and agent-silent alerts cover?
9. **Retention.** Is 90 days raw / rollups kept forever / 180 days for error fingerprints right?
10. **Controller and contact** for the privacy note: your name or a project name, and an
    address? Do you want me to check whether the ICO data protection fee applies to you?
11. **Children.** Is the game meant for adults (it is a crime satire)? Should telemetry default
    off on handheld devices, or for everyone until chosen?
12. **Campaign shape.** Bio link only, story link stickers, or paid ads (`utm_medium=paid`)? One
    campaign name or several posts to compare?
13. **Perf sampling rate.** Is 50% of sessions right? And should dev/dirty builds be dropped at
    the edge, or kept with a filter?
14. **Instagram's in-app browser.** Many visitors will land in it on a phone, where WebGPU may be
    missing and the game wants a controller. Do you want the funnel to show this first? Is an
    "open in your browser" hint a separate task for later? It is not in this plan.
