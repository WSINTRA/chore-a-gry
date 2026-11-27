// The settings of a public build, in one place (harness/tasks/beta.md). The page reads them
// (beta.js) and `node harness/hw.mjs build` stamps BETA into the build's version
// (executor-wasm/pkg-webgpu/version.json, with the commit and its date), so change it here only.

// The beta's number: shown as "Beta 1" on the title screen and the pause menu and in the debug
// info. Raise it for each beta you hand out.
export const BETA = 1

// Where "Send feedback" goes: a web form's address ("https://...") or an email address
// ("mailto:someone@example.com"). Empty: the link is shown greyed out with "not set yet".
export const FEEDBACK = ''

// The developer's menu (executor-wasm/dev.js: jump to any story scene or stage, the testing
// switches, dev saves). Leave it false here: turn it on for one visit with `?dev=1` in the page's
// address, or set it true in a local copy only (`?dev=0` then turns it off). A public build must
// never have it on: `node harness/hw.mjs build` warns when it is.
export const DEV = false
