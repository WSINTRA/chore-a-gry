// Renders REPORT.md to report.html (small Markdown subset: headings, tables, lists, code, bold).
import fs from 'node:fs';
const dir = new URL('.', import.meta.url).pathname; const SRC = process.argv[2] || dir + 'SIGNOFF.md', DST = process.argv[3] || dir + 'page.html';
const md = fs.readFileSync(SRC, 'utf8').split('\n');

const esc = s => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
const inline = s => esc(s)
  .replace(/`([^`]+)`/g, '<code>$1</code>')
  .replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>')
  .replace(/(^|[^*])\*([^*\s][^*]*)\*/g, '$1<em>$2</em>');
const slug = s => s.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');

let out = [], toc = [], i = 0, para = [];
const flush = () => { if (para.length) { out.push(`<p>${inline(para.join(' '))}</p>`); para = []; } };
const cells = l => l.trim().replace(/^\||\|$/g, '').split('|').map(c => c.trim());

while (i < md.length) {
  const l = md[i];
  let m;
  if ((m = l.match(/^(#{1,4}) (.*)/))) {
    flush();
    const n = m[1].length, id = slug(m[2]);
    if (n === 2) toc.push([id, m[2]]);
    out.push(`<h${n} id="${id}">${inline(m[2])}</h${n}>`);
    i++;
  } else if (/^\s*\|/.test(l) && md[i + 1] && /^\s*\|[\s:|-]+\|\s*$/.test(md[i + 1])) {
    flush();
    const head = cells(l); i += 2;
    const rows = [];
    while (i < md.length && /^\s*\|/.test(md[i])) rows.push(cells(md[i++]));
    const num = c => /^[-+]?[\d.,%/:x×\s→>-]+$/.test(c) && /\d/.test(c);
    out.push('<div class="tw"><table><thead><tr>' + head.map(h => `<th>${inline(h)}</th>`).join('') +
      '</tr></thead><tbody>' + rows.map(r => '<tr>' + r.map(c => `<td${num(c) ? ' class="n"' : ''}>${inline(c)}</td>`).join('') + '</tr>').join('') +
      '</tbody></table></div>');
  } else if ((m = l.match(/^(\s*)([-*]|\d+\.) (.*)/))) {
    flush();
    const ordered = /\d/.test(m[2]);
    const items = [];
    while (i < md.length && (m = md[i].match(/^(\s*)([-*]|\d+\.) (.*)/))) {
      let text = m[3], depth = m[1].length; i++;
      while (i < md.length && md[i].trim() && !/^\s*([-*]|\d+\.) /.test(md[i]) && !/^#|^\s*\|/.test(md[i])) text += ' ' + md[i++].trim();
      items.push([depth, text]);
    }
    let html = '', stack = [];
    for (const [d, t] of items) {
      while (stack.length && d < stack[stack.length - 1]) { html += '</li></ul>'; stack.pop(); }
      if (!stack.length || d > stack[stack.length - 1]) { html += stack.length ? '<ul>' : (ordered ? '<ol>' : '<ul>'); stack.push(d); }
      else html += '</li>';
      html += `<li>${inline(t)}`;
    }
    while (stack.length > 1) { html += '</li></ul>'; stack.pop(); }
    html += ordered ? '</li></ol>' : '</li></ul>';
    out.push(html);
  } else if (!l.trim()) { flush(); i++; }
  else if (/^>/.test(l)) { flush(); const q=[]; while (i<md.length && /^>/.test(md[i])) q.push(md[i++].replace(/^> ?/,"")); out.push("<blockquote>"+q.map(x=>x.trim()?"<p>"+inline(x)+"</p>":"").join("")+"</blockquote>"); }
  else if (/^---+$/.test(l.trim())) { flush(); out.push("<hr>"); i++; }
  else { para.push(l.trim()); i++; }
}
flush();

// Score card from the first scores table.
const scoreRows = [];
for (const l of md) {
  const m = l.match(/^\| (\d+) \| ([^|]+) \| (\d+)% \| ([\d.]+) \|$/);
  if (m) scoreRows.push({ n: m[1], name: m[2].trim(), w: +m[3], s: +m[4] });
}
const overall = (md.join('\n').match(/Overall: ([\d.]+)/) || [])[1] || '?';
const band = s => s < 4 ? 'bad' : s < 6 ? 'mid' : 'good';
const card = `<section class="card"><div class="big"><span class="${band(+overall)}">${overall}</span><small>/ 10 overall</small></div>
<div class="bars">${scoreRows.map(r => `<div class="bar"><span class="lbl">${r.n}. ${esc(r.name)} <em>${r.w}%</em></span>
<span class="track"><span class="fill ${band(r.s)}" style="width:${r.s * 10}%"></span></span><span class="val">${r.s}</span></div>`).join('')}</div></section>`;

const html = `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Story Sign-off</title>
<style>
:root{--bg:#f7f6f3;--fg:#1d1d1b;--mute:#6b6a66;--line:#dedcd5;--panel:#fff;--code:#efede7;--accent:#2f5d8a;--bad:#c0392b;--mid:#d68910;--good:#2e8b57}
@media (prefers-color-scheme:dark){:root{--bg:#161616;--fg:#e8e6e1;--mute:#9a978f;--line:#333;--panel:#1f1f1f;--code:#2a2a2a;--accent:#7fb0e0}}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--fg);font:15px/1.6 -apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif}
nav{position:fixed;top:0;left:0;width:250px;height:100vh;overflow:auto;padding:24px 16px;border-right:1px solid var(--line);font-size:13px}
nav a{display:block;color:var(--mute);text-decoration:none;padding:3px 0}nav a:hover{color:var(--accent)}nav b{display:block;margin-bottom:10px;color:var(--fg)}
main{margin-left:250px;max-width:1100px;padding:32px 40px 80px}
h1{font-size:28px;margin:0 0 8px}h2{margin-top:48px;padding-top:12px;border-top:1px solid var(--line);font-size:21px}h3{font-size:16px;margin-top:28px}
code{background:var(--code);padding:1px 5px;border-radius:4px;font:12.5px ui-monospace,Menlo,monospace}
.tw{overflow-x:auto;margin:12px 0}table{border-collapse:collapse;font-size:13px;background:var(--panel)}
th,td{border:1px solid var(--line);padding:5px 9px;text-align:left;vertical-align:top}th{background:var(--code)}td.n{text-align:right;font-variant-numeric:tabular-nums;white-space:nowrap}
li{margin:3px 0}blockquote{margin:10px 0;padding:8px 14px;border-left:4px solid var(--accent);background:var(--panel);border-radius:0 6px 6px 0}blockquote p{margin:4px 0}hr{border:0;border-top:1px solid var(--line);margin:24px 0}td{max-width:420px}
.card{display:flex;gap:32px;align-items:center;background:var(--panel);border:1px solid var(--line);border-radius:10px;padding:20px 24px;margin:20px 0}
.big span{font-size:56px;font-weight:700}.big small{display:block;color:var(--mute)}
.bars{flex:1}.bar{display:grid;grid-template-columns:260px 1fr 40px;gap:10px;align-items:center;font-size:13px;margin:4px 0}
.lbl em{color:var(--mute);font-style:normal}.track{height:10px;background:var(--code);border-radius:5px;overflow:hidden}.fill{display:block;height:100%}
.val{text-align:right;font-variant-numeric:tabular-nums}
.bad{color:var(--bad)}.mid{color:var(--mid)}.good{color:var(--good)}.fill.bad{background:var(--bad)}.fill.mid{background:var(--mid)}.fill.good{background:var(--good)}
@media (max-width:900px){nav{display:none}main{margin:0;padding:20px 16px}.card{flex-direction:column;align-items:stretch}.bar{grid-template-columns:1fr 2fr 34px}}
</style></head><body>
<nav><b>Contents</b>${toc.map(([id, t]) => `<a href="#${id}">${inline(t)}</a>`).join('')}</nav>
<main>${out[0]}${out.slice(1).join('\n')}</main></body></html>`;
fs.writeFileSync(DST, html);
console.log('wrote', DST, html.length);
