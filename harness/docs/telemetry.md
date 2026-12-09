# The anonymous stats

`executor-wasm/telemetry.js` sends small anonymous events about a visit to the site's own
`/api/beacon`; `executor-wasm/telemetry-events.js` builds them (pure functions, tested by
`node --test harness/telemetry/`). On the site nginx passes them to the sentinalysis daemon on the
same server, which drops the address and the user agent and forwards the events to the hub (the
server's side and its contract: sentinalysis `version2/docs/telemetry-client.md`, `DEPLOY.md`
section 7; the plan: `docs/TELEMETRY_PLAN.md`).

**Off until config.js `STATS` is switched on**, and then off for a player with `?stats=0`, the
menu's "Share anonymous stats" switch (localStorage `chore-a-gry-stats = off`), Global Privacy
Control or Do Not Track. Under the harness it is off unless the run asks with `?stats=1`
(`#@ query stats=1`), which turns it on even while `STATS` is off; a `stats=0` anywhere in the
address wins. A harness run that sends always samples the frame rate.

## What it sends

One envelope per batch, `{ v: 1, sid, seq, ver, t, evs }`: `sid` 16 random base62 characters
made per page load and kept in memory only, `seq` the batch number, `ver` the build
(`beta<N>+<hash>`, `.dirty` for a build with changes not committed, `dev` with no build stamp),
`t` and each event's `t` the page's milliseconds since it loaded. At most 30 events and about
4 KB a batch.

| `k` | When | Fields |
| --- | --- | --- |
| `start` | the page has run its modules (sent when idle) | `build.{beta,hash,dirty}`, `src.{s,m,c,ct,ref,app}` (utm tags or `?c=ig…`, the referrer's host, the in-app browser), `dev.{kind,os,br,brv,scr,dpr,touch,lang}` (classes, not pixels), `q.{level,from}`, `ret` (a save exists), `wd` (navigator.webdriver) |
| `gpu` | the browser check is done | `ok` (`ok nogpu noadapter short`), `vendor`, `arch`, `fallback`, `short` (names of the limits it falls short on) |
| `load` | the download is done, or failed | `ok`; `ms.{pre,mod,wasm,assets}` (page ms at each step) or `why` (`load`, `panic`) |
| `play` | the first PLAY / CONTINUE (or the harness starting the game) | `how` (`new continue`), `input` (`mouse pad touch`) |
| `tick` | each minute of play, and what there was of one when the page is hidden or left | `act` (seconds of active play), `q`, `in_car`, `scene`, `fps.{p50,p10,min}` in perf-sampled sessions (config.js `STATS_PERF`) |
| `ms` | a milestone, once a visit, from the snapshot (looked at once a second) | `m` (`scene egg first`), `id`: a `story_scene`; `clocks mushroom genie yardman arcade derby`; `car trap` |
| `err` | the first of each error (beta.js's `errorTaps`) | `kind`, `fp` (FNV-1a of the normalised message), `msg` (first line, quoted text, URLs and hex scrubbed, 200 characters), `n` |
| `end` | `pagehide` | `why`, `play_s`, `bucket`, `scenes`, `eggs`, `errs.<fp>` |

`start`, `gpu`, `load` and `play` go at once (fetch with keepalive); the rest every 30 s, and
everything left by `sendBeacon` when the page is hidden or left. After three failed sends in a
row (a network error or any answer but 2xx) it stops for the visit and drops its queue; a 429
pauses it for `Retry-After`. It never logs to the console.

The snapshot fields it reads are listed in `READS` (`telemetry-events.js`); a test checks each is
documented in these files.

## Commands

none: the stats are the page's; the runner's `page` steps below drive them.

## Steps

| Step | Meaning |
| --- | --- |
| `page stub telemetry [down]` | a stand-in for `/api/beacon`, there from before the page opens wherever the step is: 204 (or 503 every time with `down`); the bodies are kept in the report's `telemetry` |
| `page stats flush` | send what is queued now (not waiting 30 s) |
| `page leave` | leave the page for a blank one, as a player closing the tab: its last beacon goes. No step that asks the game can follow; the report's `final` is the snapshot from just before |

For a real daemon instead of the stand-in, `hw.mjs` takes `HW_BEACON=<url>` (the page's
`/api/beacon` passed on there as nginx does: the address in `X-Real-IP`, Origin and User-Agent as
they came, 8 KB), `HW_HOST=localhost` and `HW_PORT=<port>` (where the page is opened, for the
daemon's origin check, which takes only `https://` or `http://localhost` origins) and
`HW_HUMAN=1` (navigator.webdriver false and a desktop Chrome user agent, so the daemon's bot
filter does not set the run aside). `harness/integration/telemetry.sh` sets them all; by hand,
`node tools/serve/serve.mjs --beacon <url>` does the same for play.

## Scenarios

`telemetry` (the funnel's events and a milestone against the stand-in), `telemetry-down` (the
breaker opens after three failures, no console error, the game runs on), `telemetry-live` (run by
the integration test against a real daemon and hub; with `--query stats=0` it checks nothing is
sent).

## The integration test

`harness/integration/telemetry.sh` (on the Studio, after a build) builds sentinalysis's
`sentinel` from its read-only checkout, starts a throwaway database, a hub and a daemon, runs
`telemetry-live` with the stats going to the daemon, and checks through the hub's insights API and
Postgres: one session, one visitor, the funnel's events, the arcade and derby eggs, the load and
frame-rate measures, the version label equal to the build stamp, no IP address or user agent
anywhere in the telemetry tables; then that a beacon from a wrong Origin gets 403 and adds nothing,
and that the run with `?stats=0` sends nothing. It stops everything and drops the database even
when it fails, and ends with PASS or FAIL.

    CAG_SLOT=telemetry harness/remote.sh build --no-test
    CAG_SLOT=telemetry harness/remote.sh sh 'sh harness/integration/telemetry.sh'

## Snapshot fields

The page's (`telemetry.state()`): `telemetry_on` (sending: on and the breaker closed),
`telemetry_off` (why not: `config query switch gpc dnt harness error`, or empty),
`telemetry_sent` (events the server took), `telemetry_batches` (batches it took),
`telemetry_failed` (failed sends in a row), `telemetry_queued` (events waiting),
`telemetry_kinds` (the kinds of event sent, a comma list), `telemetry_open` (the breaker is open:
nothing more this visit).
