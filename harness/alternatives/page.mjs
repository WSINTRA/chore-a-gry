// Writes harness/out/alternatives/index.html: where to get the big third-party models without
// spending Blendswap's five downloads a day. Data: candidates.json (what was found, per target:
// source, URL, licence, author, thumbnail, polycount, fit, recommendation) and trials.json (what
// was downloaded and trialled, what we modelled ourselves, the download plan).
//
//   node harness/alternatives/page.mjs
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const cand = JSON.parse(readFileSync(join(here, "candidates.json"), "utf8"));
const trials = JSON.parse(readFileSync(join(here, "trials.json"), "utf8"));
const out = join(here, "..", "out", "alternatives");
mkdirSync(out, { recursive: true });

const esc = (s) => String(s ?? "").replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
const link = (u, t) => (u && /^https?:/.test(u) ? `<a href="${esc(u)}" rel="noreferrer">${esc(t ?? u)}</a>` : esc(t ?? u));
const verdict = (r) => {
  const w = String(r).split(/[:.;]/)[0].trim().toLowerCase();
  const k = w.startsWith("use") ? "use" : w.startsWith("trial") ? "trial" : w.startsWith("backup") ? "backup" : w.startsWith("skip") ? "skip" : "other";
  return `<span class="tag ${k}">${esc(w || "?")}</span>`;
};
const stars = (n) => `<span class="stars" title="fit ${n} of 5">${"●".repeat(n)}${"○".repeat(5 - n)}</span>`;

function card(c) {
  const lic = `${esc(c.licence)}${c.nc ? ' <span class="tag nc">NC</span>' : ""}`;
  const thumb = c.thumb ? `<img loading="lazy" src="${esc(c.thumb)}" alt="">` : `<div class="nothumb">no thumbnail without signing in</div>`;
  return `<article class="card">
  <div class="thumb">${thumb}</div>
  <div class="body">
    <h4>${link(c.url, c.name)}</h4>
    <p class="meta">${esc(c.source)} · ${esc(c.author)} · ${lic} · ${esc(c.polycount)}</p>
    <p>${stars(c.rating ?? 0)} ${verdict(c.recommendation)}</p>
    <p class="fit">${esc(c.fit)}</p>
    <p class="rec">${esc(c.recommendation)}</p>
    <p class="dl">Download: ${link(c.download, c.download)}</p>
  </div>
</article>`;
}

const order = { use: 0, trial: 1, backup: 2, other: 3, skip: 4 };
const rank = (c) => order[verdict(c.recommendation).match(/tag (\w+)/)[1]] * 10 - (c.rating ?? 0);

const targets = cand.targets
  .map(
    (t) => `<section id="${esc(t.id)}">
  <h3>${esc(t.title)}</h3>
  ${trials.verdicts?.[t.id] ? `<p class="verdict">${esc(trials.verdicts[t.id])}</p>` : ""}
  <div class="grid">${[...t.candidates].sort((a, b) => rank(a) - rank(b)).map(card).join("\n")}</div>
</section>`,
  )
  .join("\n");

const phOther = `<div class="grid">${cand.polyhaven_other.map(card).join("\n")}</div>`;

const row = (cells, th = false) => `<tr>${cells.map((c) => (th ? `<th>${c}</th>` : `<td>${c}</td>`)).join("")}</tr>`;
const trialRows = trials.trialled
  .map((t) => row([link(t.url, t.name), esc(t.licence), esc(t.source_tris), esc(t.out_tris), esc(t.tex), t.sheet ? `<a href="${esc(t.sheet)}">sheet</a>` : "", esc(t.verdict)]))
  .join("");
const ownRows = trials.modelled
  .map((m) => row([esc(m.family), esc(m.parts), esc(m.tris), esc(m.kb), esc(m.replaces), esc(m.placed), esc(m.rating), `<code>${esc(m.switch)}</code>`]))
  .join("");
const needRows = trials.needs
  .map((n, i) => row([String(i + 1), esc(n.site), link(n.url, n.title), esc(n.licence), esc(n.author), esc(n.why)]))
  .join("");
const plan = trials.plan
  .map((d) => `<li><b>${esc(d.day)}</b><ol>${d.items.map((i) => `<li>${link(i.url, i.title)} <span class="meta">${esc(i.note)}</span></li>`).join("")}</ol></li>`)
  .join("");
const notes = [
  `<li><b>Sketchfab and AI:</b> ${esc(cand.notes.sketchfab_ai)}</li>`,
  `<li><b>Kenney:</b> ${esc(cand.notes.kenney)}</li>`,
  cand.notes.other ? `<li><b>Other:</b> ${esc(typeof cand.notes.other === "string" ? cand.notes.other : JSON.stringify(cand.notes.other))}</li>` : "",
]
  .join("")
  .concat(
    `<li><b>Blendswap authors elsewhere:</b><ul>${cand.notes.authors
      .map((a) => `<li>${esc(a.author)}: ${a.elsewhere ? link(a.elsewhere) : "not found"} ${a.note ? `<span class="meta">${esc(a.note)}</span>` : ""}</li>`)
      .join("")}</ul></li>`,
  );

const html = `<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>Model Alternatives Shortlist</title>
<style>
:root { --bg:#f6f5f1; --fg:#1d1d1b; --muted:#66645e; --card:#ffffff; --line:#dedbd3; --accent:#2f5d50;
  --use:#2e7d4f; --trial:#2f5d8a; --backup:#8a6d2f; --skip:#8a3b2f; --nc:#7a2f8a; }
@media (prefers-color-scheme: dark) { :root:not([data-theme="light"]) { --bg:#171816; --fg:#e8e6df; --muted:#a19e95; --card:#22231f; --line:#3a3a35; --accent:#8cc5b0;
  --use:#6cc08e; --trial:#7aa8d8; --backup:#d0b06a; --skip:#d88a7a; --nc:#c08ad0; } }
:root[data-theme="dark"] { --bg:#171816; --fg:#e8e6df; --muted:#a19e95; --card:#22231f; --line:#3a3a35; --accent:#8cc5b0;
  --use:#6cc08e; --trial:#7aa8d8; --backup:#d0b06a; --skip:#d88a7a; --nc:#c08ad0; }
* { box-sizing: border-box; }
body { margin:0; background:var(--bg); color:var(--fg); font:15px/1.5 system-ui, -apple-system, "Segoe UI", sans-serif; }
main { max-width: 1180px; margin: 0 auto; padding: 24px 16px 64px; }
h1 { font-size: 1.7rem; margin: 0 0 4px; } h2 { margin-top: 2.2em; border-bottom: 1px solid var(--line); padding-bottom: 4px; }
h3 { margin: 1.6em 0 0.4em; } h4 { margin: 0 0 4px; font-size: 1rem; }
a { color: var(--accent); } .meta { color: var(--muted); font-size: 0.86rem; margin: 0; }
nav a { margin-right: 12px; white-space: nowrap; }
.grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(300px, 1fr)); gap: 12px; }
.card { background: var(--card); border: 1px solid var(--line); border-radius: 8px; overflow: hidden; display: flex; flex-direction: column; }
.thumb img, .nothumb { width: 100%; aspect-ratio: 16/9; object-fit: cover; display: block; background: var(--line); }
.nothumb { display: grid; place-items: center; color: var(--muted); font-size: 0.8rem; }
.body { padding: 10px 12px; } .body p { margin: 4px 0; } .fit, .rec { font-size: 0.9rem; } .dl { font-size: 0.8rem; word-break: break-all; color: var(--muted); }
.tag { display: inline-block; font-size: 0.75rem; padding: 0 7px; border-radius: 9px; border: 1px solid currentColor; text-transform: uppercase; letter-spacing: 0.03em; }
.tag.use { color: var(--use); } .tag.trial { color: var(--trial); } .tag.backup { color: var(--backup); } .tag.skip { color: var(--skip); } .tag.nc { color: var(--nc); } .tag.other { color: var(--muted); }
.stars { color: var(--accent); letter-spacing: 1px; }
.verdict { background: var(--card); border-left: 3px solid var(--accent); padding: 8px 12px; border-radius: 4px; }
.tablewrap { overflow-x: auto; } table { border-collapse: collapse; width: 100%; font-size: 0.9rem; }
th, td { text-align: left; padding: 6px 8px; border-bottom: 1px solid var(--line); vertical-align: top; } th { color: var(--muted); font-weight: 600; }
code { font-size: 0.85em; } ol, ul { padding-left: 1.3em; }
</style></head>
<body><main>
<h1>Model alternatives shortlist</h1>
<p class="meta">Chore-A-Gry, third-party models for Skelby. Checked ${esc(cand.checked)}. Generated by <code>harness/alternatives/page.mjs</code> from <code>candidates.json</code> and <code>trials.json</code>.</p>
<p>${esc(trials.summary)}</p>
<nav>${cand.targets.map((t) => `<a href="#${esc(t.id)}">${esc(t.title)}</a>`).join("")}<a href="#modelled">Modelled here</a><a href="#trialled">Trialled</a><a href="#needs">Still to download</a><a href="#plan">Blendswap plan</a></nav>

<h2 id="modelled">Street furniture we modelled ourselves (no download needed)</h2>
<p>${esc(trials.modelled_note)}</p>
<div class="tablewrap"><table>${row(["family", "parts", "triangles", "download", "replaces", "placed", "rating", "switch"], true)}${ownRows}</table></div>

<h2>Candidates by target</h2>
${targets}

<h3>Other useful Poly Haven models (CC0, direct download)</h3>
${phOther}

<h2 id="trialled">Downloaded and trialled</h2>
<p>${esc(trials.trial_note)}</p>
<div class="tablewrap"><table>${row(["model", "licence", "source tris", "after import", "atlas", "look", "verdict"], true)}${trialRows}</table></div>

<h2 id="needs">Still needs the author to download</h2>
<p>${esc(trials.needs_note)}</p>
<div class="tablewrap"><table>${row(["#", "site", "model", "licence", "author", "why"], true)}${needRows}</table></div>

<h2 id="plan">Blendswap: five a day</h2>
<p>${esc(trials.plan_note)}</p>
<ol>${plan}</ol>

<h2>Notes</h2>
<ul>${notes}</ul>
</main></body></html>
`;
writeFileSync(join(out, "index.html"), html);
console.log("wrote", join(out, "index.html"));
