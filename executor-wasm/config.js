// The settings of a public build, in one place (harness/tasks/beta.md). The page reads them
// (beta.js) and `node harness/hw.mjs build` stamps BETA into the build's version
// (executor-wasm/pkg-webgpu/version.json, with the commit and its date), so change it here only.

// The beta's number: shown as "Beta 1" on the title screen and the pause menu and in the debug
// info. Raise it for each beta you hand out.
export const BETA = 1

// Where "Send feedback" goes: a web form's address ("https://...") or an email address
// ("mailto:someone@example.com"). Empty: the link is shown greyed out with "not set yet".
export const FEEDBACK = ''
