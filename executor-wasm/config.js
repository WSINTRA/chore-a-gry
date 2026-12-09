// The settings of a public build, in one place (harness/tasks/beta.md). The page reads them
// (beta.js) and `node harness/hw.mjs build` stamps BETA into the build's version
// (executor-wasm/pkg-webgpu/version.json, with the commit and its date), so change it here only.

// The beta's number: shown as "Beta 1" on the title screen and the pause menu and in the debug
// info. Raise it for each beta you hand out.
export const BETA = 1

// Where the "Feedback" form posts (feedback.js): the feedback service behind the site's nginx
// (tools/feedback). Its health is asked at `${FEEDBACK}/health` before the form is shown; with no
// service there (tools/serve/serve.mjs, the harness) the form says it isn't available. Empty:
// the button is shown greyed out with "not set yet".
export const FEEDBACK = '/api/feedback'

// The developer's menu (executor-wasm/dev.js: jump to any story scene or stage, the testing
// switches, dev saves). Leave it false here: turn it on for one visit with `?dev=1` in the page's
// address, or set it true in a local copy only (`?dev=0` then turns it off). A public build must
// never have it on: `node harness/hw.mjs build` warns when it is.
export const DEV = false

// How fast the day goes by: real minutes to one hour of the game's day (core/src/daytime.rs,
// `MINUTES_PER_HOUR`, is the same default). 2 makes a waking day, 07:00 to 23:00, about 32
// minutes; 4 makes it about an hour. The harness ignores it (its clock starts stopped).
export const CLOCK_MINUTES = 2

// The anonymous stats (telemetry.js; docs/TELEMETRY_PLAN.md): small events about the visit sent
// to the site's own `STATS_URL`, where the sentinalysis daemon takes them (nginx proxies it; the
// server's contract is sentinalysis version2/docs/telemetry-client.md). Off until the hub is
// deployed (and nginx's /api/beacon is in place): switching it on is the whole release, as the
// title screen's privacy line follows it (index.html, two lines; telemetry.js drawSwitch). `?stats=0`, the menu's switch,
// Global Privacy Control and Do Not Track turn it off for a player; the harness only sends when
// a run asks (`?stats=1`).
export const STATS = false
export const STATS_URL = '/api/beacon'
// Share of sessions whose minute ticks also carry the frame rate (0..1)
export const STATS_PERF = 0.5
