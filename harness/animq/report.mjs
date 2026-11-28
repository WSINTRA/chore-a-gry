// The movement-quality harness's tables (harness/docs/animq.md): the headline scores, the
// per-movement table, two runs side by side, and a strip of poses of a movement for a diagram.
import { CATEGORIES } from './norms.mjs'
import { playerTrack } from './measure.mjs'
import { sub, dot } from './vec.mjs'

const pad = (s, n) => String(s ?? '').padEnd(n)
const num = (x) => (x === null || x === undefined ? '-' : String(x))
const buildOf = (run) => `${run.build?.hash ?? '?'}${run.build?.dirty ? '+' : ''}`

// the measured movements of a run, worst first
export const worst = (run, n = 5) => run.movements.filter((m) => !m.missing && m.score?.overall !== null && m.score?.overall !== undefined).sort((a, b) => a.score.overall - b.score.overall).slice(0, n)

// a check's band in words: "at most 2", "56 to 68", "at least 12"
export function bandText(c) {
  const [lo, hi] = c.good
  return lo === null && hi === null ? 'any' : lo === null ? `at most ${hi}` : hi === null ? `at least ${lo}` : `${round2(lo)} to ${round2(hi)}`
}
const round2 = (x) => Math.round(x * 100) / 100

export function printHeadline(run) {
  const lines = [`Movement quality: ${run.name} (build ${buildOf(run)})`, '']
  for (const [cat, title] of CATEGORIES) if (run.headline[cat] !== undefined) lines.push(`  ${pad(title, 26)} ${String(run.headline[cat]).padStart(3)}`)
  lines.push(`  ${pad('Overall (mean of those)', 26)} ${String(run.headline.overall).padStart(3)}`, '', 'Worst movements:')
  for (const m of worst(run)) {
    const low = [...m.checks].sort((a, b) => a.score - b.score).slice(0, 3).map((c) => `${c.id} ${num(c.value)} (${bandText(c)})`)
    lines.push(`  ${pad(m.id, 14)} ${String(m.score.overall).padStart(3)}  ${low.join('; ')}`)
  }
  const missing = run.movements.filter((m) => m.missing)
  if (missing.length) lines.push('', `Not measured: ${missing.map((m) => `${m.id} (${m.missing})`).join('; ')}`)
  return lines.join('\n')
}

// The per-movement table and every check that is not at 100, as Markdown.
export function tableMd(run) {
  const cats = CATEGORIES.filter(([c]) => run.headline[c] !== undefined)
  const out = [`# Movement quality: ${run.name}`, '', `Build ${buildOf(run)} (${run.build?.date ?? ''}), taken ${run.taken}. Scores are 0 to 100; a band's origin is human (a norm of human movement), games, baseline (the build before) or chosen. See harness/docs/animq.md.`, '']
  out.push(`| Movement | Overall | ${cats.map(([, t]) => t).join(' | ')} |`, `| --- | --- | ${cats.map(() => '---').join(' | ')} |`)
  for (const m of run.movements) out.push(m.missing ? `| ${m.title} | ${m.missing} | ${cats.map(() => '').join(' | ')} |` : `| ${m.title} | **${num(m.score.overall)}** | ${cats.map(([c]) => num(m.score[c])).join(' | ')} |`)
  out.push(`| **All** | **${run.headline.overall}** | ${cats.map(([c]) => `**${num(run.headline[c])}**`).join(' | ')} |`, '')
  for (const m of run.movements) {
    if (m.missing) continue
    const low = m.checks.filter((c) => c.score < 100).sort((a, b) => a.score - b.score)
    out.push(`## ${m.title} (\`${m.id}\`): ${m.score.overall}`, '')
    if (!low.length) { out.push('Every check in its band.', ''); continue }
    out.push('| Check | Value | Wanted | Score | From | Note |', '| --- | --- | --- | --- | --- | --- |')
    for (const c of low) out.push(`| ${c.cat}: ${c.id} | ${num(c.value)} | ${bandText(c)} | ${c.score} | ${c.from}${c.src ? ` (${c.src})` : ''} | ${c.note ?? c.why ?? ''} |`)
    out.push('')
  }
  return out.join('\n')
}

// Two runs side by side: the headline scores, each movement's, and the checks that moved most.
export function compareRuns(a, b) {
  const lines = [`Comparison: ${a.name} (build ${buildOf(a)}) -> ${b.name} (build ${buildOf(b)})`, '', `  ${pad('', 26)} ${pad(a.name, 10)} ${pad(b.name, 10)} change`]
  const row = (title, x, y) => lines.push(`  ${pad(title, 26)} ${pad(num(x), 10)} ${pad(num(y), 10)} ${typeof x !== 'number' || typeof y !== 'number' ? '' : (y - x > 0 ? '+' : '') + (y - x)}`)
  for (const [cat, title] of CATEGORIES) if (a.headline[cat] !== undefined || b.headline[cat] !== undefined) row(title, a.headline[cat], b.headline[cat])
  row('Overall', a.headline.overall, b.headline.overall)
  lines.push('', 'By movement (overall):')
  const moves = []
  for (const mb of b.movements) {
    const ma = a.movements.find((m) => m.id === mb.id)
    const x = ma && !ma.missing ? ma.score.overall : null, y = !mb.missing ? mb.score.overall : null
    moves.push({ id: mb.id, a: x, b: y })
    row(mb.id, x ?? (ma ? 'missing' : 'none'), y ?? 'missing')
  }
  // the checks both runs have, by how far their score moved
  const moved = []
  for (const mb of b.movements) {
    const ma = a.movements.find((m) => m.id === mb.id)
    if (!ma || ma.missing || mb.missing) continue
    for (const cb of mb.checks) {
      if (cb.from === 'baseline') continue
      const ca = ma.checks.find((c) => c.cat === cb.cat && c.id === cb.id)
      if (ca) moved.push({ move: mb.id, cat: cb.cat, id: cb.id, a: ca.value, b: cb.value, sa: ca.score, sb: cb.score, d: cb.score - ca.score, want: bandText(cb) })
    }
  }
  const worse = moved.filter((m) => m.d < 0).sort((x, y) => x.d - y.d).slice(0, 15), better = moved.filter((m) => m.d > 0).sort((x, y) => y.d - x.d).slice(0, 15)
  const list = (title, ms) => { lines.push('', title); for (const m of ms) lines.push(`  ${pad(m.move, 13)} ${pad(`${m.cat}: ${m.id}`, 40)} ${pad(`${num(m.a)} -> ${num(m.b)}`, 22)} score ${m.sa} -> ${m.sb}  (wanted ${m.want})`); if (!ms.length) lines.push('  none') }
  list('Worse (the checks whose score fell most):', worse)
  list('Better (the checks whose score rose most):', better)
  // do no harm: the baseline checks that fail in b
  const harm = b.movements.flatMap((m) => (m.missing ? [] : m.checks.filter((c) => c.from === 'baseline' && c.score < 100).map((c) => `${m.id} ${c.id}: ${c.value} (${c.why})`)))
  lines.push('', `Do no harm (against the reference build: no slower by more than a fifth, the limbs swinging no less than nine tenths as far): ${harm.length ? '' : 'all pass'}`)
  for (const h of harm) lines.push('  ' + h)
  return { text: lines.join('\n'), moves, worse, better, harm }
}

// Eight poses of the player through a recorded movement, seen from his side at the start
// (centimetres: x along the way he first faced, y above where he first stood), for a diagram.
const DRAW = ['pelvis', 'chest', 'neck', 'shoulder_l', 'elbow_l', 'wrist_l', 'hip_l', 'knee_l', 'ankle_l', 'heel_l', 'toe_l', 'shoulder_r', 'elbow_r', 'wrist_r', 'hip_r', 'knee_r', 'ankle_r', 'heel_r', 'toe_r']
export function strip(rec, count = 8) {
  const t = playerTrack(rec.frames)
  if (t.frames.length < count) return []
  const first = t.frames[0], fwd = [Math.sin(first.yaw), 0, Math.cos(first.yaw)]
  const floor = Math.min(first.P.heel_l[1], first.P.heel_r[1], first.P.toe_l[1], first.P.toe_r[1])
  const out = []
  for (let k = 0; k < count; k++) {
    const F = t.frames[Math.round(k * (t.frames.length - 1) / (count - 1))]
    const pts = {}
    for (const n of DRAW) pts[n] = [Math.round(dot(sub(F.P[n], first.root), fwd) * 100), Math.round((F.P[n][1] - floor) * 100)]
    out.push({ t: Math.round((F.i - first.i) / 60 * 100) / 100, pts })
  }
  return out
}
