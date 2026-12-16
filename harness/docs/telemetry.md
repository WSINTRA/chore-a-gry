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
address wins. A harness run that sends always samples the frame rate. `?stats=internal` (kept as
the switch's value, which then reads "on (internal)"; a press makes it plain on) is for the
author's own devices: sent, with `wd: true` in every batch and `int: true` on `start`, so the
hub files them with the bots and the counts leave them out.

## What it sends

One envelope per batch, `{ v: 1, sid, seq, ver, t, evs }`: `sid` 16 random base62 characters
made per page load and kept in memory only, `seq` the batch number, `ver` the build
(`beta<N>+<hash>`, `.dirty` for a build with changes not committed, `dev` with no build stamp),
`t` and each event's `t` the page's milliseconds since it loaded. At most 30 events and about
4 KB a batch.

The hub keeps a string or a bool as a label (counted by) and a number as a measure (taken
percentiles of), so a category goes as a string even when it looks like a number (`dev.brv`
`"154"`). `start`'s `tel` is the events' version (`telemetry-events.js` `TEL`): no `tel` before
2026-12-16, `"2"` since; raise it with any change to a field.

| `k` | When | Fields |
| --- | --- | --- |
| `start` | the page has run its modules (sent when idle) | `tel`, `src.{s,m,c,ct,ref,app}` (utm tags or `?c=ig…`/`li…`/`fb…`/`tt…`, the referrer's host, the in-app browser: Instagram, Facebook, TikTok, LinkedIn), `dev.{kind,os,br,brv,scr,dpr,touch,lang}` (classes, not pixels; `brv` and `dpr` strings), `q.{level,from}`, `ret` (a save exists), `perf` (perf-sampled), `nav` (`navigate reload back_forward prerender`), `prev` and `prev_p` (the stage and download % the last page in this tab reached when it went without a word: a crash or a kill), `hw.{cores,mem}` (perf-sampled: CPU threads 2/4/8/16, deviceMemory), `int` (internal), `wd` (navigator.webdriver or internal; only when true). The build is the envelope's `ver` |
| `gpu` | the browser check is done | `ok` (`ok nogpu noadapter short`), `why` on a failure (`missing null threw timeout short sim`), `ms` (requestAdapter's time), `webgl` on a failure (`hw sw none`: WebGL2 with hardware, software only, or none), `vendor`, `arch`, `fallback`, `short` (names of the limits it falls short on) |
| `load` | the download is done, or failed | `ok`; `ms.{pre,mod,wasm,assets}` (page ms at each step) or `why` (`load`, `panic`); `kb` and `cache` (`cold warm mixed`: the site's files over the wire or from the cache), `tex` (`bc astc png`), `net` (effectiveType, Chromium) |
| `play` | the first PLAY / CONTINUE (or the harness starting the game) | `how` (`new continue`), `input` (`mouse pad touch`), `sv.{scenes,jobs,rep}` (continuing: how far the save had got), `since` (months since this browser first played, `0`-`11` or `12+`) and `since_pre` (that month only when the stats first saw a save already there) |
| `tick` | each minute of play, and what there was of one when the page is hidden or left | `act` (seconds of active play), `q`, `mode` (`foot car bike scooter trap`), `district`, `scene`, `rec.*` (what the run record rose by: `hurt killed pc ch ar wr cw jb hs se`), in perf-sampled sessions (config.js `STATS_PERF`) `fps.{p50,p10,min}`, `ft.{p95,p99,o50,o100}` (frame times, ms, and frames over 50 and 100 ms) and `mem` (the game's memory, MB) |
| `ms` | a milestone, once a visit, from the snapshot (looked at once a second) | `m` (`scene egg first`), `id`: a `story_scene`; `clocks mushroom genie yardman arcade derby`; `car trap` |
| `err` | the first of each error (beta.js's `errorTaps`) | `kind`, `fp` (FNV-1a of the normalised message), `msg` (first line, quoted text, URLs and hex scrubbed, 200 characters), `n` |
| `ux` | a button on the "can't run it" page (beta.js's `uxTaps`) | `what` (`copy feedback reload`) |
| `set` | the player changes a setting | `what` (`graphics hints`), `from`, `to` |
| `sum` | the page hidden: the first time, then at most once a minute when it has changed, 30 a visit | the visit so far: `stage` (`page gpu mod wasm loaded play`: the furthest reached), `stop` (`nogpu noadapter short load panic lost`), `p` (download %), `ms.*`, `title_s` (on the title before PLAY), `play_s`, `bucket`, `scenes`, `eggs`, `errs.<fp>`, `q`; once played `mode`, `district`, `heat`, `stage_id` (the story's), `input`, `since_fail_s` (since the run record last counted an arrest or a wreck) |
| `end` | `pagehide` | `why` and the same as `sum` |

A phone or an in-app browser may kill a hidden page without `pagehide`, so a visit's last word is
its last `sum` or its `end`; iOS kills a page that runs out of memory and reloads it, and the next
page's `start` then says `prev` and `nav: reload`.

Kept in the browser, only while the stats are on: `chore-a-gry-since` (localStorage: the month of
the first PLAY, `YYYY-MM`, `~` after it when a save was already there; forgotten when the switch
is turned off) and `chore-a-gry-crumb` (sessionStorage, this tab only: the stage and download %
this page has got to, `end` once it goes).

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
| `page hide`, `page show` | the page hidden and shown again, as a player switching tabs or apps: the document says hidden and `visibilitychange` is fired (the browser keeps drawing), so a `sum` goes |
| `page leave` | leave the page for a blank one, as a player closing the tab: its last beacon goes. No step that asks the game can follow; the report's `final` is the snapshot from just before |

For a real daemon instead of the stand-in, `hw.mjs` takes `HW_BEACON=<url>` (the page's
`/api/beacon` passed on there as nginx does: the address in `X-Real-IP`, Origin and User-Agent as
they came, 8 KB), `HW_HOST=localhost` and `HW_PORT=<port>` (where the page is opened, for the
daemon's origin check, which takes only `https://` or `http://localhost` origins) and
`HW_HUMAN=1` (navigator.webdriver false and a desktop Chrome user agent, so the daemon's bot
filter does not set the run aside). `harness/integration/telemetry.sh` sets them all; by hand,
`node tools/serve/serve.mjs --beacon <url>` does the same for play.

## Scenarios

`telemetry` (the funnel's events, a milestone and a `sum` against the stand-in), `telemetry-down` (the
breaker opens after three failures, no console error, the game runs on), `telemetry-live` (run by
the integration test against a real daemon and hub; with `--query stats=0` it checks nothing is
sent). `node browsers.mjs pages` checks the stats of a browser that cannot run the game: the
`gpu` event's outcome, how and WebGL's class, the copy button's `ux`, the `sum` stopped at the
check, and `wd` in every batch.

## The integration test

`harness/integration/telemetry.sh` (on the Studio, after a build) builds sentinalysis's
`sentinel` from its read-only checkout, starts a throwaway database, a hub and a daemon, runs
`telemetry-live` with the stats going to the daemon, and checks through the hub's insights API and
Postgres: one session, one visitor, the funnel's events, the arcade and derby eggs, the load and
frame-rate measures, the check's time and the download's size, the `sum` and `end` summaries, the
gpu outcome with no reason, `start`'s `tel`, `dev.brv` and `nav` labels and the ticks' `mode`, the
version label equal to the build stamp, no IP address or user agent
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
