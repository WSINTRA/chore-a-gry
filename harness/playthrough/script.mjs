// What the playthrough plays: the story scenes and the days before the fair, read from the story's
// files and the generated scenarios, and a scenario's steps changed for playing through.
import fs from 'node:fs'
import path from 'node:path'
import { HARNESS, ROOT } from '../lib/serve.mjs'

// ------------------------------------------------------------------ story files
export function sceneIds() {
  // (a scene's own scenario: `story-actions.hw` and the like film a scene's parts, not a scene)
  return fs.readdirSync(path.join(HARNESS, 'scenarios')).filter((f) => /^story-.*\.hw$/.test(f)).map((f) => f.slice(6, -3)).filter((id) => fs.existsSync(path.join(ROOT, 'story', 'scenes', `${id}.txt`))).sort()
}
export function sceneInfo(id) {
  const f = path.join(ROOT, 'story', 'scenes', `${id}.txt`)
  const info = { id, title: id, stages: [] }
  if (!fs.existsSync(f)) return info
  for (const l of fs.readFileSync(f, 'utf8').split('\n')) {
    let m
    if ((m = /^title\s+"([^"]*)"/.exec(l))) info.title = m[1]
    if ((m = /^stage\s+(\S+)\s+(\S+)\s*(.*)$/.exec(l))) info.stages.push({ id: m[1], verb: m[2], args: m[3] })
    if ((m = /^time\s+(\S+)/.exec(l))) info.hour = Number(m[1])
    if ((m = /^start\s+(\S+)(\s+teleport)?/.exec(l))) info.teleport = !!m[2]
  }
  return info
}
// The week before the fair (core/src/story/director/days.rs) is lived between 04 and 05, and
// between 05 and 06, with no scene playing: a continuous run plays it as chapters of their own,
// the parts of scenarios/days.hw marked `#@ part <n>` (its `#@ standalone` lines, its own setting
// up and short cuts, are left out). Each part ends where the scene after it begins by itself.
export const DAYS_PARTS = [
  { id: 'days-1', after: '04-the-old-man', until: '05-crossing-over', title: 'The week before the fair: Monday evening to Wednesday' },
  { id: 'days-2', after: '05-crossing-over', until: '06-market-day', title: 'The week before the fair: Wednesday night to Thursday' },
]
function daysPart(n) {
  const out = []
  let on = false
  for (const l of fs.readFileSync(path.join(HARNESS, 'scenarios', 'days.hw'), 'utf8').split('\n')) {
    const m = /^#@\s*(part\s+(\d+)|standalone)/.exec(l.trim())
    if (m) { on = m[2] === String(n); continue }
    if (on) out.push(l)
  }
  return out.join('\n')
}
// A part of the days cut into its blocks (`# --- <what>` lines: a night's sleep, the chores, a
// day's graft, an evening), each with its goal: the condition of its last `until` (the day after,
// the errand done, the job paid, the next scene begun). The playthrough plays a block, checks
// its goal, and tries it again, or falls back, when it is not met.
export function daysBlocks(n) {
  const blocks = []
  let cur = null
  for (const l of daysPart(n).split('\n')) {
    const m = /^#\s*---\s*(.*)$/.exec(l.trim())
    if (m) { cur = { name: m[1].replace(/[:,].*$/, '').trim() || `block ${blocks.length + 1}`, title: m[1].trim(), text: [] }; blocks.push(cur); continue }
    if (!cur) { cur = { name: 'start', title: 'start', text: [] }; blocks.push(cur) }
    cur.text.push(l)
  }
  for (const b of blocks) {
    b.text = b.text.join('\n')
    // (not a wait for control to come or go: the night's getting up, `story_control == false`
    // after `story_day == tue`, holds at once at the block's start, and the night was skipped)
    const untils = [...b.text.matchAll(/^\s*until\s+(\S+)\s+(\S+)\s+(\S+)/gm)].filter((m) => m[1] !== 'story_control')
    const last = untils[untils.length - 1]
    b.goal = last ? [last[1], last[2], last[3]] : null
    // what kind of block: a night (the day after, or the next scene, after F at the bed), the
    // board's job, an errand
    b.kind = /story want bed/.test(b.text) ? 'bed' : /story want board/.test(b.text) ? 'job' : 'errand'
    const w = /story want (\S+)/.exec(b.text)
    b.want = w ? w[1] : ''
  }
  return blocks.filter((b) => b.text.trim())
}
export function manifest() { try { return JSON.parse(fs.readFileSync(path.join(ROOT, 'voice', 'manifest.json'), 'utf8')) } catch (e) { return { takes: {}, music: [] } } }

// ------------------------------------------------------------------ the scenario, changed for playing through
// Returns steps; `# stage <id> (<verb> <n>)` comments become `stage` markers so that a journey knows
// what kind of stage it is in.
export function playSteps(text, scene, opts) {
  const steps = []
  let verb = '', afterSeek = false, dropTapF = false, afterGoto = false
  const lines = text.split('\n')
  for (let i = 0; i < lines.length; i++) {
    const full = lines[i]
    const sm = /^#\s*stage\s+(\S+)\s+\((\S+)\s+(\d+)\)/.exec(full.trim())
    if (sm) { verb = sm[2]; steps.push({ op: 'stage', args: [sm[1], sm[2], sm[3]], raw: full.trim() }); continue }
    for (const part of full.replace(/#.*/, '').split(';')) {
      const l = part.trim()
      if (!l) continue
      const [op, ...args] = l.split(/\s+/)
      // the days: the scenario's `tp` beside the job's vehicle and `tap f` are a walk to it and F
      // (`mountwalk`, which presses F itself), with `job goto` (beside it) if that fails
      if (opts.days && !opts.noTravel && op === 'tp') { steps.push({ op: 'walkf', args, raw: l }); dropTapF = true; continue }
      if (dropTapF && op === 'tap' && args[0] === 'f') { dropTapF = false; continue }
      // (the days: `tap f` to get in again, after the bales, is a walk back to where he left his
      // motor and F; the scenario's `job goto` had put him beside it)
      if (opts.days && !opts.noTravel && op === 'tap' && args[0] === 'f' && /^\s*until\s+in_car\s+==\s+true/.test(lines[i + 1] || '')) { steps.push({ op: 'boardcar', args: [], raw: l }); continue }
      // (the generator writes `story seek X; wait 0.3; story seek X; wait 0.9` for each held shot)
      if (op === 'story' && args[0] === 'seek') { afterSeek = true; continue }
      if (op === 'wait' && afterSeek) { afterSeek = false; continue }
      afterSeek = false
      if (op === 'story' && (args[0] === 'play' || args[0] === 'next')) continue
      if (op === 'tap' && args[0] === 'space') continue
      // (the scenario's made-up record is not the player's: not played, logged as `step_skipped`)
      if (op === 'record' && args[0] === 'demo') { steps.push({ op: 'unplayed', args, raw: l }); continue }
      if (op === 'shot' || op === 'burst') { steps.push({ op: 'note', args: [args[0] || 'shot'], raw: l }); continue }
      if (op === 'expect' || op === 'state') { steps.push({ op: 'check', args, raw: l, kind: op }); continue }
      if (opts.followOn && op === 'story' && args[0] === 'reset') continue
      if (opts.followOn && op === 'story' && args[0] === 'start') { steps.push({ op: 'await-scene', args: [args[1]], raw: l }); continue }
      // (a journey waits until its stage is done, so a stage's `act` played on arrival is over by
      // then: the scenario's wait for it would only run out, 40 s idle in the next stage)
      if (afterGoto && op === 'until' && args[0] === 'story_mode' && args[1] === '==' && args[2] === 'act') { afterGoto = false; continue }
      afterGoto = false
      if (op === 'until') {
        const t = Number(args[3] ?? 15)
        const long = args[0] === 'story_mode' && args[1] === '!=' && args[2] === 'cut'
        steps.push({ op, args: [args[0], args[1], args[2], String(long ? 900 : Math.max(30, t * 4))], raw: l })
        if (args[0] === 'story_done') steps.push({ op: 'wait', args: ['2.0'], raw: 'wait 2.0' })
        continue
      }
      if (op === 'tap' && /^[1-4]$/.test(args[0])) steps.push({ op: 'wait', args: ['3.0'], raw: 'wait 3.0 (the choice on screen)' })
      if (!opts.noTravel && op === 'story' && args[0] === 'goto') { steps.push({ op: verb === 'passenger' ? 'ridealong' : 'travel', args: ['story', verb], raw: l }); afterGoto = true; continue }
      // getting on the scene's vehicle: walk to it and get up, as a player would (the scenario sits him on it wherever he is)
      if (!opts.noTravel && op === 'story' && args[0] === 'mount') { steps.push({ op: 'mountwalk', args: [args[1]], raw: l }); continue }
      if (!opts.noTravel && op === 'job' && args[0] === 'goto') { steps.push({ op: 'travel', args: ['job', verb], raw: l }); continue }
      steps.push({ op, args, raw: l })
    }
  }
  return steps
}
