// A batch's report: report.html with the videos, timelines and findings, findings.json and
// tasks-draft.md.
import fs from 'node:fs'
import path from 'node:path'
import { readLog, mmss, frameAt } from './analyse.mjs'

// ------------------------------------------------------------------ the report
const SEV = { high: 3, med: 2, low: 1 }
function esc(s) { return String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]) }

function timeline(dir) {
  const { snaps, events } = readLog(dir)
  const T = []
  let prev = null
  for (const s of snaps) {
    if (!prev || s.story_scene !== prev.story_scene) T.push([s.vt, 'scene', s.story_scene])
    if (!prev || s.story_stage_id !== prev.story_stage_id || s.story_n !== prev.story_n) T.push([s.vt, 'stage', `${s.story_stage_id} (${s.story_n} done) ${s.story_mode}`])
    else if (s.story_mode !== prev.story_mode) T.push([s.vt, 'mode', s.story_mode])
    if (s.story_cut && (!prev || s.story_shot !== prev.story_shot || s.story_cut !== prev.story_cut)) T.push([s.vt, 'shot', `${s.story_cut} #${s.story_shot}`])
    if (prev && s.in_car !== prev.in_car) T.push([s.vt, 'car', s.in_car ? 'in a vehicle' : 'on foot'])
    prev = s
  }
  for (const e of events) {
    const d = e.data
    switch (e.type) {
      case 'sub': if (d) T.push([e.vt, 'line', `${d.who ? d.who + ': ' : ''}${d.text}`]); break
      case 'obj': if (d) T.push([e.vt, 'objective', d]); break
      case 'choices': if (d) T.push([e.vt, 'choice', d]); break
      case 'title': T.push([e.vt, 'title', d]); break
      case 'toast': T.push([e.vt, 'toast', d]); break
      case 'big': T.push([e.vt, 'big', d.join(' / ')]); break
      case 'voice': T.push([e.vt, 'voice', d]); break
      case 'music': T.push([e.vt, 'music', d || '(stop)']); break
      case 'travel_start': T.push([e.vt, 'travel', `${d.kind} ${d.mode}${d.vehicle ? ' ' + d.vehicle : ''} ${d.len} m to ${d.to} (${d.how})`]); break
      case 'travel_end': T.push([e.vt, 'travel', `${d.outcome} after ${d.secs} s${d.left != null ? ', ' + d.left + ' m left' : ''}`]); break
      case 'travel_fallback': T.push([e.vt, 'fallback', `${d.why}: ${d.cmd}`]); break
      case 'tool_fallback': T.push([e.vt, 'tool', `${d.what}: ${d.why}${d.cmd ? ' (' + d.cmd + ')' : ''}`]); break
      case 'travel_replan': T.push([e.vt, 'travel', `planned again: ${d.why}`]); break
      case 'park_walk': T.push([e.vt, 'travel', `parked to walk (${d.why})`]); break
      case 'down': T.push([e.vt, 'down', `down (${d.why}) at ${d.at}`]); break
      case 'woke': T.push([e.vt, 'down', `came to at ${d.at}, ${d.moved} m away, after ${d.secs} s`]); break
      case 'ap_hit': T.push([e.vt, 'travel', `hit something at (${d.x}, ${d.z}), try ${d.tries}`]); break
      case 'ride_start': case 'ride_end': T.push([e.vt, 'ride', e.type === 'ride_start' ? 'driven' : `out after ${d.secs} s`]); break
      case 'timeout': T.push([e.vt, 'timeout', d.step]); break
      case 'check': T.push([e.vt, d.ok ? 'check' : 'FAILED', d.check]); break
      case 'console.error': case 'pageerror': case 'http': T.push([e.vt, 'error', typeof d === 'string' ? d.slice(0, 200) : JSON.stringify(d)]); break
      case 'cmd': T.push([e.vt, 'cmd', d]); break
      case 'remount': T.push([e.vt, 'travel', `story mount ${d.vehicle} again for ${d.stage}`]); break
      case 'dismount': T.push([e.vt, 'travel', `got down from the vehicle to finish ${d.stage}`]); break
      case 'continuity_jump': T.push([e.vt, 'jump', `${d.want} did not follow on`]); break
      case 'followed_on': T.push([e.vt, 'follow-on', d.scene]); break
      case 'days_block': T.push([e.vt, 'days', d.skip ? `${d.block}: skipped, ${d.skip}` : `${d.block}${d.attempt > 1 ? ' (try ' + d.attempt + ')' : ''}: until ${d.goal}`]); break
      case 'days_done': T.push([e.vt, 'days', `${d.block}: done`]); break
      case 'days_wait': T.push([e.vt, 'days', `waited in vain: ${d.step} (it was ${d.actual})`]); break
      case 'days_diag': T.push([e.vt, 'days', `not done (${d.source}): ${d.title}`]); break
      case 'days_retry': T.push([e.vt, 'days', `again, try ${d.attempt}`]); break
      case 'days_finding': T.push([e.vt, 'FAILED', `${d.source}: ${d.title}`]); break
      case 'search_stood': T.push([e.vt, 'travel', `stood for a stop and search at ${d.at}`]); break
      case 'bail': T.push([e.vt, 'travel', `out of the burning car at ${d.at}`]); break
    }
  }
  return T.sort((a, b) => a[0] - b[0])
}

export function writeReport(bdir) {
  const name = path.basename(bdir)
  const dirs = fs.readdirSync(bdir, { withFileTypes: true }).filter((d) => d.isDirectory() && fs.existsSync(path.join(bdir, d.name, 'meta.json'))).map((d) => d.name).sort((a, b) => (a === 'continuous') - (b === 'continuous') || a.localeCompare(b))
  const visual = fs.existsSync(path.join(bdir, 'visual.json')) ? JSON.parse(fs.readFileSync(path.join(bdir, 'visual.json'), 'utf8')).findings || [] : []
  const all = []
  const sections = []
  for (const d of dirs) {
    const meta = JSON.parse(fs.readFileSync(path.join(bdir, d, 'meta.json'), 'utf8'))
    const auto = fs.existsSync(path.join(bdir, d, 'findings.json')) ? JSON.parse(fs.readFileSync(path.join(bdir, d, 'findings.json'), 'utf8')) : []
    const vis = visual.filter((v) => v.dir === d).map((v) => ({ ...v, visual: true, at: v.at || mmss(v.vt), frame: v.frame || frameAt(v.vt) }))
    const fs_ = [...auto, ...vis].sort((a, b) => SEV[b.severity] - SEV[a.severity] || a.vt - b.vt)
    fs_.forEach((f, i) => { f.dir = d; f.id = f.id || `${d.slice(0, 2)}-${f.visual ? 'V' : 'A'}${i + 1}` })
    all.push(...fs_)
    const T = timeline(path.join(bdir, d))
    const vid = `v-${d}`
    const seek = (t, text) => `<a class="seek" href="#${esc(d)}" data-v="${vid}" data-t="${Math.max(0, t - 1).toFixed(1)}">${text ?? mmss(t)}</a>`
    const isTool = (f) => f.source === 'tool'
    const row = (f) => `<tr class="sev-${f.severity}"><td><span class="sev ${f.severity}">${f.severity}</span></td><td>${seek(f.vt)}${f.repeats && f.repeats.length ? `<div class="muted">+${f.repeats.length}: ${f.repeats.slice(0, 6).map((r) => seek(r.t, r.at)).join(' ')}</div>` : ''}</td>
      <td><a href="${esc(d)}/${esc(f.frame)}" target="_blank"><img loading="lazy" src="${esc(d)}/${esc(f.frame)}"></a></td>
      <td><b>${esc(f.title)}</b>${f.visual ? ' <span class="tag">seen</span>' : ''}<div>${esc(f.detail || '')}</div><div class="muted">${esc(f.category)} · ${esc(f.storyScene || '')} stage <code>${esc(f.stage)}</code> ${f.pos ? '· (' + f.pos.join(', ') + ')' : ''} ${esc(f.place || '')}</div><div class="muted">code: ${esc(f.code || '')}</div>${f.task ? `<div class="muted">task: ${esc(f.task)}</div>` : ''}${f.sourceWhy ? `<div class="muted">tool: ${esc(f.sourceWhy)}</div>` : ''}<details><summary>repro</summary><pre>${esc(repro(f, meta))}</pre></details></td></tr>`
    const gameF = fs_.filter((f) => !isTool(f)), toolF = fs_.filter(isTool)
    const rows = gameF.map(row).join('\n'), toolRows = toolF.map(row).join('\n')
    const tl = T.map(([t, k, v]) => `<tr class="k-${esc(k)}"><td>${seek(t)}</td><td>${esc(k)}</td><td>${esc(String(v).slice(0, 220))}</td></tr>`).join('\n')
    const counts = { high: 0, med: 0, low: 0 }
    for (const f of gameF) counts[f.severity]++
    const sheetsList = fs.existsSync(path.join(bdir, d, 'sheets')) ? fs.readdirSync(path.join(bdir, d, 'sheets')).filter((f) => f.endsWith('.jpg')).sort() : []
    sections.push(`<section id="${esc(d)}"><h2>${esc(d)} <span class="muted">${esc(meta.title || '')}</span></h2>
<p class="meta">${meta.continuous ? 'continuous: ' + esc((meta.chapters || []).map((c) => c.scene + (c.finished ? '' : ' (not finished)')).join(' → ')) + ' · ' : ''}${mmss(meta.seconds)} played · ${meta.realSeconds} s to film · ${meta.client} · ${esc(meta.audio || '')} · ${meta.finished ? 'finished' : '<b>not finished</b>'} · <span class="sev high">${counts.high}</span> <span class="sev med">${counts.med}</span> <span class="sev low">${counts.low}</span> game · ${toolF.length} the tool's${meta.toolFallbacks ? ` · ${meta.toolFallbacks} tool fallbacks${meta.toolFallbackKinds ? ' (' + Object.entries(meta.toolFallbackKinds).map(([k, v]) => `${esc(k)} ${v}`).join(', ') + ')' : ''}` : ''}${meta.daysRetries ? ` · ${meta.daysRetries} days blocks tried again` : ''}${meta.searchesStood ? ` · stood for ${meta.searchesStood} stop and searches` : ''}</p>
<video id="${vid}" controls preload="metadata"><source src="${esc(d)}/video.mp4" type="video/mp4"><source src="${esc(d)}/video-small.mp4" type="video/mp4"></video>
${(meta.chapters || []).length > 1 ? `<p>Chapters: ${meta.chapters.map((c) => seek(c.start, esc(c.scene))).join(' · ')}</p>` : ''}
${meta.warnings && meta.warnings.length ? `<details class="warn" open><summary>${meta.warnings.length} notes from the run</summary><ul>${meta.warnings.map((w) => `<li>${esc(w)}</li>`).join('')}</ul></details>` : ''}
<h3>Findings in the game (${gameF.length})</h3>${gameF.length ? `<table class="find"><thead><tr><th>sev</th><th>at</th><th>frame</th><th>what</th></tr></thead><tbody>${rows}</tbody></table>` : '<p class="muted">none</p>'}
<details class="toolf"${toolF.length ? '' : ' hidden'}><summary>Caused by the tool (${toolF.length}): its fallbacks and failed journeys, and what followed from them</summary><table class="find"><tbody>${toolRows}</tbody></table></details>
<details><summary>Timeline (${T.length} events)</summary><div class="tl"><table><tbody>${tl}</tbody></table></div></details>
<details><summary>Contact sheets (${sheetsList.length})</summary>${sheetsList.map((f) => `<a href="${esc(d)}/sheets/${esc(f)}" target="_blank">${esc(f)}</a>`).join(' · ')}</details>
<p class="muted">Files: <a href="${esc(d)}/log.jsonl">log.jsonl</a> · <a href="${esc(d)}/findings.json">findings.json</a> · <a href="${esc(d)}/meta.json">meta.json</a></p></section>`)
  }
  const counts = { high: 0, med: 0, low: 0 }
  const byCat = {}
  const toolAll = all.filter((f) => f.source === 'tool'), gameAll = all.filter((f) => f.source !== 'tool')
  for (const f of gameAll) { counts[f.severity]++; byCat[f.category] = (byCat[f.category] || 0) + 1 }
  const toolCounts = { high: 0, med: 0, low: 0 }, toolCat = {}
  for (const f of toolAll) { toolCounts[f.severity]++; toolCat[f.category] = (toolCat[f.category] || 0) + 1 }
  // the worst five: by severity, then what breaks play first, at most one from a run (a failed
  // run of the tool itself, `-try`, is left out)
  const W = { gameplay: 9, death: 8, check: 7, teleport: 7, popin: 6, joblost: 6, staging: 5, camera: 4, story: 4, continuity: 4, timeout: 3 }
  const worst = []
  for (const f of gameAll.filter((f) => !/-try\d/.test(f.dir)).sort((a, b) => SEV[b.severity] - SEV[a.severity] || (W[b.category] || 1) - (W[a.category] || 1) || (b.visual ? 1 : 0) - (a.visual ? 1 : 0) || (b.count || 1) - (a.count || 1))) {
    if (worst.length < 5 && !worst.some((w) => w.dir === f.dir)) worst.push(f)
  }
  const worstHtml = worst.map((f) => `<li><span class="sev ${f.severity}">${f.severity}</span> <a href="#${esc(f.dir)}">${esc(f.dir)}</a> ${`<a class="seek" href="#${esc(f.dir)}" data-v="v-${esc(f.dir)}" data-t="${Math.max(0, f.vt - 1).toFixed(1)}">${f.at}</a>`} <b>${esc(f.title)}</b> <span class="muted">${esc(f.category)}</span></li>`).join('')
  fs.writeFileSync(path.join(bdir, 'findings.json'), JSON.stringify({ batch: name, made: new Date().toISOString(), counts, byCategory: byCat, tool: { counts: toolCounts, byCategory: toolCat }, findings: all }, null, 1))
  const html = `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Playthrough ${esc(name)}</title>
<style>
:root{--bg:#fbfaf7;--fg:#1d1d1f;--muted:#6b6b70;--line:#e3e0d8;--card:#fff;--accent:#9a5b13;--hi:#c0392b;--med:#d98b10;--lo:#6c7a89}
@media (prefers-color-scheme: dark){:root{--bg:#15161a;--fg:#e9e7e2;--muted:#9a9aa2;--line:#2d2f36;--card:#1c1e23;--accent:#e8b86b}}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--fg);font:15px/1.5 -apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,Helvetica,Arial,sans-serif}
main{max-width:1280px;margin:0 auto;padding:20px 16px 80px}a{color:var(--accent)}.muted{color:var(--muted);font-size:.88em}
h1{font:600 1.8rem Georgia,serif;margin:.3em 0}h2{font:600 1.35rem Georgia,serif;margin:0}section{border-top:1px solid var(--line);margin-top:32px;padding-top:22px}
video{width:100%;max-height:72vh;aspect-ratio:16/9;background:#000;border-radius:6px}
.sev{display:inline-block;min-width:3.2em;text-align:center;border-radius:4px;color:#fff;font-size:.75em;font-weight:700;padding:0 5px;text-transform:uppercase}.sev.high{background:var(--hi)}.sev.med{background:var(--med)}.sev.low{background:var(--lo)}
table{border-collapse:collapse;width:100%;background:var(--card)}td,th{border-bottom:1px solid var(--line);padding:6px 8px;vertical-align:top;text-align:left}
.find img{width:220px;border-radius:4px;display:block}.find td:nth-child(2){white-space:nowrap}
.tl{max-height:420px;overflow:auto;font-size:.85em}.tl td:first-child{white-space:nowrap}.tl tr.k-line td:last-child{color:var(--accent)}.tl tr.k-FAILED,.tl tr.k-error,.tl tr.k-timeout,.tl tr.k-fallback,.tl tr.k-jump{background:rgba(192,57,43,.12)}
.tag{background:#2f7d4a;color:#fff;border-radius:3px;padding:0 4px;font-size:.72em}.summary{display:flex;gap:24px;flex-wrap:wrap}.summary>div{background:var(--card);border:1px solid var(--line);border-radius:8px;padding:10px 14px}
pre{white-space:pre-wrap;font-size:.8em;background:rgba(127,127,127,.12);padding:6px;border-radius:4px}code{font-size:.85em}
.warn{font-size:.88em;color:var(--muted)}
@media (max-width:700px){.find img{width:120px}}
</style></head><body><main>
<h1>Playthrough: ${esc(name)}</h1>
<p class="muted">Every story scene played through in the game at real speed by <code>harness/playthrough.mjs</code>: walked, driven and ridden over the road network, fights, choices and cut scenes as they play. Automatic findings come from the log; those the tool caused (its fallback jumps, its failed journeys and what followed from them) are counted apart and listed under each run's findings in the game; findings marked <span class="tag">seen</span> come from looking at the frames (<code>visual.json</code>). Click a time to jump the video there.</p>
<div class="summary"><div><b>${gameAll.length}</b> findings in the game<br><span class="sev high">${counts.high} high</span> <span class="sev med">${counts.med} med</span> <span class="sev low">${counts.low} low</span></div>
<div>By category: ${Object.entries(byCat).sort((a, b) => b[1] - a[1]).map(([k, v]) => `${esc(k)} ${v}`).join(' · ')}</div>
<div><b>${toolAll.length}</b> caused by the tool<br><span class="muted">${Object.entries(toolCat).sort((a, b) => b[1] - a[1]).map(([k, v]) => `${esc(k)} ${v}`).join(' · ') || 'none'}</span></div>
<div>Runs: ${dirs.map((d) => `<a href="#${esc(d)}">${esc(d)}</a>`).join(' · ')}</div></div>
<h3>The worst five</h3><ol>${worstHtml}</ol>
${sections.join('\n')}
<p class="muted">Made ${esc(new Date().toISOString().slice(0, 16).replace('T', ' '))} UTC.</p>
</main><script>
document.addEventListener('click', (e) => { const a = e.target.closest('a.seek'); if (!a) return; const v = document.getElementById(a.dataset.v); if (!v) return; e.preventDefault(); v.scrollIntoView({ behavior: 'smooth', block: 'center' }); v.currentTime = Number(a.dataset.t); v.play().catch(() => {}) })
</script></body></html>`
  fs.writeFileSync(path.join(bdir, 'report.html'), html)
  writeTasksDraft(bdir, gameAll)
  return { counts, byCat, n: gameAll.length, tool: toolAll.length, dirs }
}

function repro(f, meta) {
  const sc = f.storyScene || (meta.scenes && meta.scenes[0]) || ''
  const lines = [`# ${f.title}`, `# ${f.dir} at ${f.at} (video), stage ${f.stage}, ${f.n} stages done`, `node playthrough.mjs --scene ${sc} --batch repro`, '# or as a scenario (jumps through the stages before it):', 'story reset', `story start ${sc}`, `until story_scene == ${sc} 10`]
  for (let i = 0; i < (f.n || 0); i++) lines.push('story skip', 'wait 1.0')
  if (f.pos) lines.push(`# he was at ${f.pos.join(' ')}`)
  lines.push('wait 2', 'shot repro')
  return lines.join('\n')
}

function writeTasksDraft(bdir, all) {
  const out = [`# Draft tasks from playthrough batch ${path.basename(bdir)} (high and med; edit before copying to its section in harness/tasks/playthrough/)`, '']
  for (const f of all.filter((f) => f.severity !== 'low')) {
    out.push(`- [ ] **${f.title}** (${f.severity}, ${f.category}). ${f.dir} at ${f.at}${f.repeats && f.repeats.length ? ` (+${f.repeats.length} more: ${f.repeats.slice(0, 5).map((r) => r.at).join(', ')})` : ''}, stage \`${f.stage}\`${f.place ? ', ' + f.place : ''}. Frame \`${f.dir}/${f.frame}\`. ${f.detail || ''} Code: ${f.code}. Fixed when: a re-run of \`node playthrough.mjs --scene ${f.storyScene || f.dir}\` shows no such finding.`)
  }
  fs.writeFileSync(path.join(bdir, 'tasks-draft.md'), out.join('\n') + '\n')
}
