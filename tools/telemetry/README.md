# Looking at the anonymous stats

The page's events (`harness/docs/telemetry.md`) are kept by the sentinalysis hub for 90 days
(`telemetry_retention_days`), with no daily totals, and its dashboard and insights API show
totals only. These two scripts keep a copy of the raw days on this machine for the same 90 days,
make one row a visit for a spreadsheet, DuckDB or pandas, and keep daily totals for good.

The repository is public: the scripts are here, the data never is. It lives in
`~/cag-telemetry/` (`--dir`, `CAG_STATS_DIR`), readable by you only:

    ~/cag-telemetry/raw/<day>.ndjson   the hub's rows for one UTC day (deleted after 90 days)
    ~/cag-telemetry/sessions.csv       one row a visit (bots, the author's own, the deploy check left out)
    ~/cag-telemetry/daily.csv          visits, visitors, got past the check, loaded, played, played 5 min, by day and source; kept
    ~/cag-telemetry/campaigns.csv      yours, optional: tag,channel,date,spend,clicks,post (tag = the link's utm_campaign or ?c=)
    ~/cag-telemetry/releases.csv       yours, optional: hash,date,what (hash = the build's commit, as in `ver`)

## Pulling

    node tools/telemetry/pull.mjs --ssh <hub host>

It runs `psql` on the hub's host over ssh (`--psql`, default `sudo -n -u postgres psql -d
sentinel`), a day at a time from the newest day it has (the first time from 2026-12-09) to today,
then `sessions.mjs`, then deletes raw days over 90 days old (daily.csv has their totals by then).
`-n` means sudo must not ask: run it by hand once with `--psql 'sudo -u postgres psql -d sentinel'`
from a terminal where ssh can ask, or let your user run that one command without a password
(a line in `sudoers.d`, or a read-only Postgres role of your own with `--psql 'psql -d sentinel'`).

Weekly, so no day passes 90 days without its totals (a launchd job, `~/Library/LaunchAgents/com.choreagry.stats.plist`):

    <plist version="1.0"><dict>
      <key>Label</key><string>com.choreagry.stats</string>
      <key>ProgramArguments</key><array><string>/opt/homebrew/bin/node</string>
        <string>/Users/ws/eggbox/chore-a-gry/tools/telemetry/pull.mjs</string><string>--ssh</string><string>HUBHOST</string></array>
      <key>StartCalendarInterval</key><dict><key>Weekday</key><integer>1</integer><key>Hour</key><integer>9</integer></dict>
      <key>StandardOutPath</key><string>/Users/ws/cag-telemetry/pull.log</string>
      <key>StandardErrorPath</key><string>/Users/ws/cag-telemetry/pull.log</string>
    </dict></plist>

    launchctl load ~/Library/LaunchAgents/com.choreagry.stats.plist

## The visit's row

`sessions.csv` has one row a page load, oldest first. Where the visit came from (`source`
is the hub's: the utm source, else the referrer's host, else `direct`; `campaign`, `in_app`,
`channel` from campaigns.csv), the device (`dev_*`, `screen`, `dpr`), how it was reached (`nav`;
`prev`: the last page in this tab died at that stage, a crash), the check (`gpu`, `gpu_why`,
`webgl`), the load (`load_s`, `load_kb`, `cache`, `tex`), whether and how it played, how far it
got (`stage`: page, gpu, mod, wasm, loaded, play; `stop`), the time on the title and in play, what
he was on (`foot_s` ... `trap_s`) and what the run record counted (`rec_*`), the frame rate, the
errors, the buttons pressed on the "can't run it" page (`ux`), and `last_word` (`end`, `sum`, or
`none`: the page went without a word, as the first week's all did). Visits from before
2026-12-16 (`tel` 1) have no summary: their stage is worked out from their events.

## A few questions, in DuckDB

    duckdb -c "SELECT stage, stop, count(*) FROM '~/cag-telemetry/sessions.csv' GROUP BY ALL ORDER BY 3 DESC"
    duckdb -c "SELECT dev_os, dev_br, gpu, gpu_why, webgl, count(*) FROM '~/cag-telemetry/sessions.csv' GROUP BY ALL ORDER BY 6 DESC"
    duckdb -c "SELECT source, count(*) visits, count(*) FILTER (gpu = 'ok') can_run, count(*) FILTER (played) played FROM '~/cag-telemetry/sessions.csv' GROUP BY ALL"
    duckdb -c "SELECT day, sum(sessions), sum(played) FROM '~/cag-telemetry/daily.csv' GROUP BY ALL ORDER BY 1"

Read a rate with its count: a handful of visits says where the game breaks, not how often. Keep it
to what the privacy line says (improving the game, knowing its reach): no sharing rows, no ads.
