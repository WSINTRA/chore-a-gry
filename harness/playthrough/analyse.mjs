// The checks: what went wrong in a run, found in its log, and whose fault it was (the game's or
// the tool's).
import fs from 'node:fs'
import path from 'node:path'
import { spawnSync } from 'node:child_process'
import { ROOT } from '../lib/serve.mjs'
import { manifest } from './script.mjs'

// ------------------------------------------------------------------ the log
export function readLog(dir) {
  const f = path.join(dir, 'log.jsonl')
  if (!fs.existsSync(f)) return { snaps: [], events: [] }
  const snaps = [], events = []
  for (const l of fs.readFileSync(f, 'utf8').split('\n')) {
    if (!l) continue
    let r; try { r = JSON.parse(l) } catch (e) { continue }
    if (r.k === 's') snaps.push(r); else events.push(r)
  }
  snaps.sort((a, b) => a.c - b.c)
  events.sort((a, b) => a.c - b.c)
  return { snaps, events }
}

export function probeSecs(f) {
  const r = spawnSync('ffprobe', ['-v', 'error', '-show_entries', 'format=duration', '-of', 'csv=p=0', f], { encoding: 'utf8' })
  return Number((r.stdout || '').trim()) || 0
}

// ------------------------------------------------------------------ times and frames
export const mmss = (s) => s == null ? '' : `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`
export const frameAt = (sec) => `frames/t${String(Math.max(0, Math.floor(sec))).padStart(5, '0')}.jpg`

// the state at a video time (the last snapshot before it)
export function stateAt(snaps, vt) {
  let lo = 0, hi = snaps.length - 1, best = snaps[0]
  while (lo <= hi) { const m = (lo + hi) >> 1; if (snaps[m].vt <= vt) { best = snaps[m]; lo = m + 1 } else hi = m - 1 }
  return best || {}
}

// ------------------------------------------------------------------ the checks
const CODE = {
  stuck: 'core/src/story/director.rs (the stage), core/src/sim/moves.rs + world::collide_circle_at (what blocked him)',
  travel: 'map/src/world.rs collision, map/src/town/graph.rs (what stands on the route); or harness/playthrough/page.mjs (the driver)',
  timeout: 'core/src/story/director.rs, story/scenes/<scene>.txt',
  check: 'story/scenes/<scene>.txt, core/src/story/director.rs',
  story_errors: 'core/src/story/director.rs',
  console: 'see the message; executor-wasm/main.js, core/src/js.rs',
  http: 'executor-wasm/ (a file the page asks for), game/assets/, voice/manifest.json',
  fps: 'webgpu/src/ (the frame), map/src/town/dress.rs (LOD), core/src/crowd.rs (people)',
  teleport: 'core/src/story/director.rs (put/teleport), core/src/sim.rs, core/src/driven.rs',
  camera: 'core/src/sim/camera.rs, core/src/story/director.rs (the cut-scene camera)',
  popin: 'core/src/story/director/sight.rs, core/src/crowd.rs, core/src/animals.rs',
  walls: 'core/src/crowd.rs place_spots, world::inside_solid',
  geometry: 'core/src/sim/moves.rs footing, footing's TOPS',
  car: 'core/src/sim/cars.rs, footing::Footing::normal',
  joblost: 'core/src/jobs.rs (fail and retry), core/src/story/director.rs',
  objective: 'core/src/story/director.rs (the stage target), core/src/jobs.rs Sim::job_story',
  overlap: 'executor-wasm/styles.css (#sub against the HUD), executor-wasm/main.js drawStory',
  music: 'core/src/story/director.rs (music cues and stop), story/scenes/<scene>.txt',
  voice: 'core/src/story/director.rs (line timing), voice/takes',
  police: 'core/src/sim/police.rs, core/src/prejudice.rs',
  death: 'core/src/fight.rs, core/src/sim.rs',
  hud: 'core/src/app.rs (toasts, place and district names), core/src/jobs.rs (patches)',
}

// Which findings are the tool's and which the game's (`source`, with `sourceWhy`): the tool's own
// journeys that failed or were blocked, its fallbacks, what a fallback jump left behind (a jump,
// a camera cut, things popping) and what follows in a stage it jumped (a timeout, a failed
// check, a long stage); a crash, a burnt-out car or going down after the driver hit things
// again and again. The rest is the game's. A journey that arrived and the stage did not finish,
// or a scene vehicle not there for a ride stage, stays the game's. (Logs from before the tool
// logged `tool_fallback` are read from `travel_fallback`.)
function tagSources(F, events, snaps) {
  const tools = events.filter((e) => e.type === 'tool_fallback')
  if (!tools.length) for (const e of events) if (e.type === 'travel_fallback') tools.push({ vt: e.vt, data: { what: 'jump', why: 'journey ' + e.data.why, n: stateAt(snaps, e.vt).story_n ?? null } })
  // (walking home is no jump; nor is an errand left with no command)
  const moved = (e) => e.data.what !== 'spawn' && e.data.what !== 'home' && !(e.data.what === 'skip-errand' && !e.data.cmd)
  const jumpSpans = tools.filter(moved).map((e) => [e.vt - 1, e.vt + 5, e.data.why])
  const notGame = (why) => !/did not complete/.test(why || '')
  // the stages (by story_n) that had a tool jump, and the time of the first in each
  const jumpedStage = new Map()
  for (const e of tools) if (moved(e) && notGame(e.data.why) && e.data.n !== null && !jumpedStage.has(e.data.n)) jumpedStage.set(e.data.n, [e.vt, e.data.why])
  const knocks = events.filter((e) => (e.type === 'ap_hit' || e.type === 'ap_stuck') && e.data.mode === 'drive').map((e) => e.vt)
  // a scenario step the tool does not play (`record demo`: the scenario's own made-up record):
  // what the scenario waits for after it, until the next scene, may hang on it
  const scenes = events.filter((e) => e.type === 'scene').map((e) => e.vt)
  // the stages in which the tool stood idle for 20 s with a job on and its target away from him
  // (before it learned to go on with a job while its end was waited for): what failed there is
  // the tool's
  const idle = new Map()
  { let a = null; for (const s of snaps) { const on = s.job && s.job !== '' && (s.job_dist ?? 0) > 3 && !s.ap && (s.speed || 0) < 0.3 && !(s.car_kmh > 1) && !['cut', 'talk', 'choose'].includes(s.story_mode); if (on) { a ??= s; if (s.vt - a.vt > 20 && !idle.has(a.story_n)) idle.set(a.story_n, a.vt) } else a = null } }
  const skipped = events.filter((e) => e.type === 'step_skipped').map((e) => [e.vt, scenes.find((t) => t > e.vt) ?? Infinity, e.data.step])
  for (const f of F) {
    let why = null
    if (f.presetSource) { f.source = f.presetSource; if (f.presetWhy) f.sourceWhy = f.presetWhy; delete f.presetSource; delete f.presetWhy; continue }
    if (f.category === 'tool') why = 'a tool fallback'
    else if (f.category === 'travel' && !/did not complete|when ride stage/.test(f.title)) why = /^blocked/.test(f.title) ? 'the driver was blocked (look at the frames for a game obstacle)' : 'a journey of the tool failed'
    else if (['teleport', 'camera', 'popin'].includes(f.category)) { const j = jumpSpans.find(([a, b]) => f.vt >= a && f.vt <= b); if (j) why = `the tool's jump (${j[2]})` }
    else if (['timeout', 'check', 'stuck', 'objective'].includes(f.category)) {
      const j = jumpedStage.get(f.n), sk = skipped.find(([a, b]) => f.vt >= a && f.vt <= b + 2)
      if (j) why = `the tool jumped in this stage (${j[1]})`
      else if (sk && f.category !== 'stuck') why = `the tool did not play the scenario's \`${sk[2]}\` before it`
      else if (f.category === 'objective' && /did not go down/.test(f.title) && knocks.some((t) => t >= f.vt - 5 && t <= f.vt + 65)) why = 'the driver was blocked'
    }
    if (!why && ['timeout', 'check', 'stuck', 'objective', 'joblost'].includes(f.category) && idle.has(f.n) && (f.category === 'stuck' || f.vt >= idle.get(f.n) - 25)) why = 'the tool stood idle with a job on and its target away from him'
    if (why) { f.source = 'tool'; f.sourceWhy = why; continue }
    if (['death', 'joblost', 'car', 'geometry'].includes(f.category)) {
      if (knocks.filter((t) => t <= f.vt + 1 && t >= f.vt - 45).length >= 2) why = 'the driver hit things again and again just before'
    }
    f.source = why ? 'tool' : 'game'
    if (why) f.sourceWhy = why
  }
}

export function analyse(dir, sceneLabel) {
  const meta = fs.existsSync(path.join(dir, 'meta.json')) ? JSON.parse(fs.readFileSync(path.join(dir, 'meta.json'), 'utf8')) : {}
  const { snaps, events } = readLog(dir)
  const F = []
  const add = (f) => {
    const s = stateAt(snaps, f.t)
    F.push({ scene: sceneLabel, severity: 'low', ...f, vt: +f.t.toFixed(1), at: mmss(f.t), frame: frameAt(f.t), stage: f.stage ?? s.story_stage_id ?? '', storyScene: s.story_scene || '', n: s.story_n ?? 0, mode: s.story_mode || '', pos: s.x !== undefined ? [Math.round(s.x), Math.round(s.z)] : null, place: s.place || s.street || s.district || '', code: f.code || CODE[f.category] || '' })
  }
  if (!snaps.length) { return [] }
  const end = snaps[snaps.length - 1].vt

  // spans of things that explain a jump: commands, fallbacks, scene starts, cuts, stage changes
  const explained = []
  for (const e of events) {
    if (['cmd', 'travel_fallback', 'tool_fallback', 'scene', 'continuity_jump', 'start'].includes(e.type)) explained.push([e.vt - 0.4, e.vt + 2.0])
    if (e.type === 'letterbox' || e.type === 'fade') explained.push([e.vt - 0.6, e.vt + 0.8])
  }
  let prev = null
  for (const s of snaps) {
    if (prev && (s.story_stage_id !== prev.story_stage_id || s.story_n !== prev.story_n || s.story_scene !== prev.story_scene || s.story_mode !== prev.story_mode)) explained.push([s.vt - 0.6, s.vt + 1.2])
    if (prev && (s.story_cut !== prev.story_cut || s.story_shot !== prev.story_shot)) explained.push([s.vt - 0.3, s.vt + 0.5])
    if (prev && s.in_car !== prev.in_car) explained.push([s.vt - 1.0, s.vt + 1.0])
    prev = s
  }
  const bins = new Uint8Array(Math.ceil(end * 10) + 40)
  for (const [a, b] of explained) for (let i = Math.max(0, Math.floor(a * 10)); i <= Math.min(bins.length - 1, Math.ceil(b * 10)); i++) bins[i] = 1
  const isExplained = (t) => !!bins[Math.max(0, Math.min(bins.length - 1, Math.round(t * 10)))]
  const travels = []
  { let cur = null; for (const e of events) { if (e.type === 'travel_start') cur = { a: e.vt, data: e.data }; if (e.type === 'travel_end' && cur) { cur.b = e.vt; cur.end = e.data; travels.push(cur); cur = null } } }
  const inTravel = (t) => travels.some((x) => t >= x.a && t <= x.b)
  const staged = (s) => ['cut', 'talk', 'choose'].includes(s.story_mode) || s.sub

  // -- story_errors
  { let last = 0; for (const s of snaps) if ((s.story_errors || 0) > last) { add({ t: s.vt, severity: 'high', category: 'story_errors', title: `story_errors rose to ${s.story_errors}`, detail: 'the director met an error (see the console events around this time)' }); last = s.story_errors } }
  // -- timeouts and failed checks
  for (const e of events) {
    if (e.type === 'timeout') add({ t: e.vt, severity: /story_done|story_n/.test(e.data.step) ? 'high' : 'med', category: 'timeout', title: `timed out: ${e.data.step}`, detail: `it was ${e.data.actual}; stage ${e.data.stage}, mode ${e.data.mode}`, key: e.data.step })
    if (e.type === 'check' && !e.data.ok) add({ t: e.vt, severity: 'high', category: 'check', title: `check failed: ${e.data.check}`, detail: `actual ${e.data.actual}`, key: e.data.check })
    if (e.type === 'continuity_jump') add({ t: e.vt, severity: 'high', category: 'stuck', title: `${e.data.want} did not follow on from ${e.data.was}`, detail: `story_done "${e.data.done}"; the run jumped with story start`, key: 'followon ' + e.data.want })
  }
  // -- console errors and warnings, failed requests
  const seen = {}
  for (const e of events) {
    if (!['console.error', 'console.warn', 'pageerror', 'http'].includes(e.type)) continue
    const msg = typeof e.data === 'string' ? e.data : JSON.stringify(e.data)
    if (/AudioContext|resources\.registry|autoplay|play\(\) request was interrupted|favicon/i.test(msg)) continue
    // a media element aborts its first request and asks again by ranges: not a failure
    if (e.type === 'http' && /ERR_ABORTED/.test(msg) && /\.(opus|ogg|mp3|m4a|wav|flac)\b/i.test(msg)) continue
    const key = e.type + ' ' + msg.replace(/\d+(\.\d+)?/g, '#').slice(0, 120)
    if (seen[key]) { seen[key].count++; continue }
    const sev = e.type === 'pageerror' || /panicked|RuntimeError/.test(msg) ? 'high' : e.type === 'console.warn' ? 'low' : 'med'
    seen[key] = { count: 1 }
    add({ t: e.vt, severity: sev, category: e.type === 'http' ? 'http' : 'console', title: `${e.type}: ${msg.slice(0, 140)}`, detail: msg.slice(0, 600), key, counter: seen[key] })
  }
  for (const e of events) if (e.type === 'dismount') add({ t: e.vt, severity: 'low', category: 'objective', title: `stage ${e.data.stage} (${e.data.verb}) did not finish with him there in a vehicle`, detail: `at (${e.data.at}); the run got down and walked it. If it needs him on foot, the objective should say so`, key: `dismount ${e.data.stage}` })
  for (const e of events) if (e.type === 'remount' && e.data.vehicle && !/spawned/.test(e.data.vehicle)) add({ t: e.vt, severity: 'med', category: 'travel', title: `not on the ${e.data.vehicle} when ride stage ${e.data.stage} began`, detail: '`story mount` did not take (or he had got down): the run mounted again. Check the frames: is the vehicle where the stage expects it?', key: `remount ${e.data.stage}` })
  // -- travel that had to jump
  for (const x of travels) if (x.end && !['done', 'arrived'].includes(x.end.outcome)) add({ t: x.b, severity: x.end.outcome === 'arrived, the stage did not complete' ? 'med' : 'low', category: 'travel', title: `${x.data.kind} journey ${x.end.outcome} (stage ${x.data.stage}, ${x.data.mode}${x.data.vehicle ? ' ' + x.data.vehicle : ''})`, detail: `from ${x.data.from} to ${x.data.to}, route ${x.data.len} m (${x.data.how}); after ${x.end.secs} s at ${x.end.at}, ${x.end.left} m left; fell back to the jump. ${x.end.outcome === 'arrived, the stage did not complete' ? 'He stood on the target and the stage did not finish.' : 'Look at the frames: a wall, a fence, a parked car, or the driver.'}`, key: `travel ${x.data.stage}` })
  // -- blocked on the way (the driver jumping, sidestepping or reversing at one spot), even when it got there in the end
  {
    const st = events.filter((e) => e.type === 'ap_stuck')
    for (let i = 0; i < st.length;) {
      let j = i
      while (j + 1 < st.length && st[j + 1].vt - st[j].vt < 12 && Math.hypot(st[j + 1].data.x - st[i].data.x, st[j + 1].data.z - st[i].data.z) < 15) j++
      if (j > i) {
        const s = stateAt(snaps, st[i].vt)
        add({ t: Math.max(0, st[i].vt - 3), severity: 'low', category: 'travel', title: `blocked on the way for ${Math.round(st[j].vt - st[i].vt + 3)} s at (${st[i].data.x}, ${st[i].data.z}) ${s.street || s.place || ''} (${st[i].data.mode})`, detail: `${j - i + 1} tries to get round; look at the frames: something on the pavement or the road (a wall, a building on the pavement, a parked car, a bollard), or the driver's route`, key: `blocked ${Math.round(st[i].data.x / 20)},${Math.round(st[i].data.z / 20)}` })
      }
      i = j + 1
    }
  }
  // -- fps dips (relative to the run's own median, since filming costs frames)
  {
    const fs_ = snaps.map((s) => s.fps).filter((f) => f > 0).sort((a, b) => a - b)
    const med = fs_.length ? fs_[fs_.length >> 1] : 60
    const lim = Math.min(med * 0.6, 40)
    let a = null, low = 99
    for (const s of snaps) {
      if (s.fps > 0 && s.fps < lim) { if (a === null) { a = s; low = 99 } low = Math.min(low, s.fps) }
      else if (a !== null) {
        if (s.vt - a.vt >= 2) add({ t: a.vt + 0.5, severity: low < 15 ? 'med' : 'low', category: 'fps', title: `frame rate down to ${low} fps for ${Math.round(s.vt - a.vt)} s (median ${med}) at ${a.place || a.street || a.district}`, detail: `mode ${a.story_mode}${a.story_cut ? ', cut ' + a.story_cut + ' shot ' + a.story_shot : ''}; nodes ${a.nodes}, cars ${a.cars}, people ${a.humans}, props ${a.props}, cells ${a.cells}, cops ${a.cops}${a.in_car ? ', driving ' + Math.round(a.car_kmh) + ' km/h' : ''}`, key: `fps ${a.place || a.street || a.district}` })
        a = null
      }
    }
  }
  // -- jumps in position and camera
  prev = null
  for (const s of snaps) {
    if (prev && s.c - prev.c < 0.4 && s.c > prev.c) {
      const d = Math.hypot(s.x - prev.x, s.z - prev.z), dt = s.c - prev.c
      const vmax = (prev.in_car || s.in_car) ? 70 : 25
      if (d > Math.max(6, vmax * dt * 2) && !isExplained(s.vt)) add({ t: s.vt, severity: 'high', category: 'teleport', title: `the player jumped ${Math.round(d)} m in ${dt.toFixed(2)} s with nothing to explain it`, detail: `(${Math.round(prev.x)},${Math.round(prev.z)}) -> (${Math.round(s.x)},${Math.round(s.z)}); mode ${prev.story_mode} -> ${s.story_mode}, in_car ${prev.in_car} -> ${s.in_car}${s.ragdoll ? ', ragdoll' : ''}`, key: `jump ${s.story_stage_id}` })
      if (s.cam && prev.cam && !s.story_cut && !prev.story_cut && !staged(s) && !staged(prev)) {
        const dc = Math.hypot(s.cam[0] - prev.cam[0], s.cam[2] - prev.cam[2])
        if (dc > Math.max(12, d * 3 + 8) && !isExplained(s.vt)) add({ t: s.vt, severity: 'med', category: 'camera', title: `the camera jumped ${Math.round(dc)} m in play`, detail: `player moved ${d.toFixed(1)} m; mode ${s.story_mode}`, key: `camjump ${s.story_stage_id}` })
      }
    }
    prev = s
  }
  // -- things popping in or out: the scene's horses and traps near him at once; crowds of people or cars at once
  prev = null
  for (let si = 0; si < snaps.length; si++) {
    const s = snaps[si]
    if (prev && s.c - prev.c < 0.4 && !isExplained(s.vt)) {
      // (traps: the game counts those that come or go in sight, `trap_pops`; the count of traps
      // about changes with one far off and out of sight as often as not)
      if (s.trap_pops !== undefined && prev.trap_pops !== undefined && s.trap_pops > prev.trap_pops) add({ t: s.vt, severity: 'med', category: 'popin', title: `a horse and trap came or went in sight (trap_pops ${prev.trap_pops} -> ${s.trap_pops})`, detail: `traps ${prev.traps} -> ${s.traps}, nearest ${s.trap_dist} m; check the frame`, key: `trappop ${s.story_stage_id}` })
      // (anything within 80 m of the camera, in sight, coming, going or jumping in a step: the
      // game watches for it itself, `pops` (core/src/sim/pops.rs). The counts of the whole
      // loaded town change whenever a tile 240 to 480 m off is made or dropped, which is what
      // the older checks below took for pops (intD: "horses 10 -> 2" was the Cob Close and Fair
      // Field tile dropped 440 m behind him): they are only for logs from before the field.)
      if (s.pops !== undefined && prev.pops !== undefined) {
        if (s.pops > prev.pops) add({ t: s.vt, severity: 'med', category: 'popin', title: `${s.pop_last} in one frame, in sight of the camera (pops ${prev.pops} -> ${s.pops})`, detail: `${s.place || s.street || ''}; check the frame`, key: `pops ${(s.pop_last || '').split(' ').slice(0, 2).join(' ')} ${s.story_stage_id}` })
        if (s.people_pops > prev.people_pops) add({ t: s.vt, severity: 'low', category: 'popin', title: `somebody came, went or jumped in one frame within 80 m in sight (people_pops ${prev.people_pops} -> ${s.people_pops})`, detail: `last: ${s.pop_last}; ${s.place || s.street || ''}`, key: `peoplepops ${s.story_stage_id}` })
        prev = s
        continue
      }
      for (const [k, dk, near] of [['horses', 'horse_dist', 60], ['traps', 'trap_dist', 60]]) {
        if (k === 'traps' && s.trap_pops !== undefined) continue
        if (s[k] !== undefined && prev[k] !== undefined && s[k] !== prev[k]) {
          const dn = Math.min(prev[dk] ?? 999, s[dk] ?? 999)
          if (dn >= 0 && dn < near) add({ t: s.vt, severity: 'med', category: 'popin', title: `${k} ${prev[k]} -> ${s[k]} at once with one ${Math.round(dn)} m away`, detail: `${dk} ${prev[dk]} -> ${s[dk]}; check the frame: did it vanish or appear in view?`, key: `${k} ${s.story_stage_id}` })
        }
      }
      // (crossing into another district streams its people, parked cars and props: not counted)
      let border = null
      const atBorder = () => { if (border === null) { border = false; for (let q = Math.max(0, si - 120); q < Math.min(snaps.length, si + 120); q++) { const o = snaps[q]; if (Math.abs(o.vt - s.vt) < 3 && (o.district !== s.district || o.cells !== s.cells)) { border = true; break } } } return border }
      for (const [k, lim] of [['humans', 4], ['cars', 8], ['props', 10]]) {
        const d = (s[k] ?? 0) - (prev[k] ?? 0)
        if (Math.abs(d) >= lim && !atBorder()) add({ t: s.vt, severity: 'low', category: 'popin', title: `${k} ${d > 0 ? '+' : ''}${d} in one frame with no cells loading`, detail: `${prev[k]} -> ${s[k]}; ${s.place || s.street || ''}. Look at the frame for something that popped.`, key: `${k}pop ${s.story_stage_id}` })
      }
    }
    prev = s
  }
  // -- runs of a condition: people in walls, falling, ragdoll, cars on their side, wet
  const runs = (pred, minSecs, mk) => {
    let a = null, worst = null
    for (const s of snaps) {
      if (pred(s)) { if (!a) { a = s; worst = s } else if (mk.worse && mk.worse(s, worst)) worst = s }
      else if (a) { if (s.vt - a.vt >= minSecs) mk.add(a, s, worst); a = null }
    }
    if (a && end - a.vt >= minSecs) mk.add(a, snaps[snaps.length - 1], worst)
  }
  runs((s) => (s.humans_in_walls || 0) > 0, 0.5, { worse: (s, w) => s.humans_in_walls > w.humans_in_walls, add: (a, b, w) => add({ t: a.vt, severity: 'med', category: 'walls', title: `${w.humans_in_walls} people inside walls for ${Math.round(b.vt - a.vt)} s near ${a.place || a.street || a.district}`, detail: `humans_in_walls > 0 from ${mmss(a.vt)} to ${mmss(b.vt)} at (${Math.round(a.x)},${Math.round(a.z)})${w.in_wall ? `: ${w.in_wall}` : ''}`, key: `walls ${a.place || a.street || a.district}` }) })
  runs((s) => s.move === 'air' && !s.in_car, 2.5, { add: (a, b) => add({ t: a.vt, severity: 'high', category: 'geometry', title: `in the air for ${(b.vt - a.vt).toFixed(1)} s (falling?)`, detail: `y ${a.y} -> ${b.y}, air_h ${a.air_h}`, key: `air ${a.story_stage_id}` }) })
  runs((s) => s.ragdoll && !s.box_lock && !(s.box_foes > 0), 6, { add: (a, b) => add({ t: a.vt, severity: 'med', category: 'geometry', title: `on the floor (ragdoll) for ${Math.round(b.vt - a.vt)} s outside a fight`, detail: `at (${Math.round(a.x)},${Math.round(a.z)}), mode ${a.story_mode}`, key: `ragdoll ${a.story_stage_id}` }) })
  runs((s) => s.in_car && (s.car_tilt || 0) > 55, 0.4, { add: (a, b) => add({ t: a.vt, severity: 'high', category: 'car', title: `vehicle on its side or roof (tilt ${Math.round(a.car_tilt)} deg)`, detail: `for ${(b.vt - a.vt).toFixed(1)} s at (${Math.round(a.x)},${Math.round(a.z)})`, key: `tilt ${a.story_stage_id}` }) })
  runs((s) => s.in_car && (s.car_wet || 0) > 1, 0.5, { add: (a, b) => add({ t: a.vt, severity: 'high', category: 'car', title: 'vehicle in the water', detail: `car_wet ${a.car_wet} at (${Math.round(a.x)},${Math.round(a.z)})`, key: `wet ${a.story_stage_id}` }) })
  runs((s) => !s.in_car && s.swim, 1, { add: (a, b) => add({ t: a.vt, severity: 'med', category: 'geometry', title: `in the water for ${Math.round(b.vt - a.vt)} s`, detail: `at (${Math.round(a.x)},${Math.round(a.z)})`, key: `swim ${a.story_stage_id}` }) })
  runs((s) => s.in_car && /w/.test(s.keys || '') && (s.car_kmh || 0) < 2 && s.ap === 'go', 8, { add: (a, b) => add({ t: a.vt, severity: 'low', category: 'car', title: `vehicle not moving with the throttle on for ${Math.round(b.vt - a.vt)} s`, detail: `at (${Math.round(a.x)},${Math.round(a.z)}) ${a.street || ''}`, key: `carstuck ${a.story_stage_id}` }) })
  // -- standing still while the stage waits (not in a cut, a conversation or a line)
  runs((s) => !staged(s) && ['job', 'approach', 'play'].includes(s.story_mode) && (s.speed || 0) < 0.3 && !(s.car_kmh > 1), 45, { add: (a, b) => add({ t: a.vt, severity: 'med', category: 'stuck', title: `not moving for ${Math.round(b.vt - a.vt)} s while stage ${a.story_stage_id} waits`, detail: `objective "${a.job_text || ''}", ${a.job_dist ?? '?'} m to go`, key: `still ${a.story_stage_id}` }) })
  // -- the stage making no progress
  { let a = snaps[0]; for (const s of snaps) { if (s.story_n !== a.story_n || s.story_scene !== a.story_scene) { if (s.vt - a.vt > 300 && !['cut'].includes(a.story_mode)) add({ t: a.vt, severity: 'med', category: 'stuck', title: `stage ${a.story_stage_id} took ${Math.round(s.vt - a.vt)} s`, detail: 'long for a stage: see the timeline', key: `long ${a.story_stage_id}` }); a = s } } }
  // -- the distance to the objective not going down while travelling
  for (const x of travels) {
    const ss = snaps.filter((s) => s.vt >= x.a && s.vt <= x.b && s.job_dist !== undefined)
    let a = ss[0]
    for (const s of ss) {
      if (s.job_dist < (a.job_dist ?? 0) - 5 || s.job_tx !== a.job_tx) a = s
      else if (s.vt - a.vt > 60) { add({ t: a.vt, severity: 'low', category: 'objective', title: `the distance to "${a.job_text || a.story_stage_id}" did not go down for 60 s`, detail: `${a.job_dist} m at ${mmss(a.vt)}, ${s.job_dist} m at ${mmss(s.vt)}`, key: `dist ${a.story_stage_id}` }); break }
    }
  }
  // -- the objective text flickering
  { const objs = events.filter((e) => e.type === 'obj'); for (let i = 0; i + 5 < objs.length; i++) if (objs[i + 5].vt - objs[i].vt < 10) { add({ t: objs[i].vt, severity: 'low', category: 'objective', title: 'the objective text changed 6 times in 10 s', detail: objs.slice(i, i + 6).map((e) => JSON.stringify(e.data)).join(' / ').slice(0, 400), key: `objflick ${objs[i].vt}` }); i += 5 } }
  // -- jobs failing again and again (the old JOB LOST loop)
  {
    const fails = []
    prev = null
    for (const s of snaps) { if (prev && s.job_last !== prev.job_last && /^failed/.test(s.job_last || '')) fails.push(s); prev = s }
    const bigs = events.filter((e) => (e.type === 'big' && /LOST|FAIL|WASTED|BUSTED|NICKED|FLOGGED/i.test(e.data.join(' '))) || (e.type === 'toast' && /job.*lost|lost.*job|failed/i.test(e.data) && !/muskra|police/i.test(e.data)))
    if (fails.length >= 2 || bigs.length >= 2) add({ t: (fails[0] || bigs[0]).vt, severity: 'high', category: 'joblost', title: `a job failed ${Math.max(fails.length, bigs.length)} times`, detail: [...fails.map((s) => `${mmss(s.vt)} ${s.job_last}`), ...bigs.map((e) => `${mmss(e.vt)} ${JSON.stringify(e.data)}`)].join('; ').slice(0, 600), key: 'joblost' })
    else if (fails.length === 1) add({ t: fails[0].vt, severity: 'med', category: 'joblost', title: `job failed: ${fails[0].job_last}`, detail: `stage ${fails[0].story_stage_id}`, key: 'jobfail' })
    for (const e of events) if (e.type === 'big' && /WASTED|BUSTED|NICKED|DEAD|FLOGGED/i.test(e.data.join(' '))) add({ t: e.vt, severity: 'high', category: 'death', title: `big message: ${e.data.join(' / ')}`, detail: '', key: 'big ' + e.data[0] })
  }
  // -- the same toast again and again (a place name flickering at a boundary)
  {
    const ts = events.filter((e) => e.type === 'toast'), done = new Set()
    for (let i = 0; i < ts.length; i++) {
      if (done.has(ts[i].data)) continue
      const same = ts.filter((e) => e.data === ts[i].data && e.vt >= ts[i].vt && e.vt - ts[i].vt < 30)
      if (same.length >= 3) { done.add(ts[i].data); add({ t: ts[i].vt, severity: 'low', category: 'hud', title: `toast "${ts[i].data}" shown ${same.length} times in 30 s`, detail: 'a place or district name toggling at a boundary, or a message repeated: ' + same.map((e) => mmss(e.vt)).join(', '), key: 'toast ' + ts[i].data }) }
    }
  }
  // -- police about in a story scene
  runs((s) => (s.heat || 0) >= 2, 3, { add: (a, b) => add({ t: a.vt, severity: 'low', category: 'police', title: `police heat ${a.heat} for ${Math.round(b.vt - a.vt)} s`, detail: `${a.cops} cops; stage ${a.story_stage_id}`, key: `heat ${a.story_stage_id}` }) })
  // -- subtitles over the HUD
  { const ov = {}; for (const e of events) if (e.type === 'overlap' && e.data) { const k = e.data.ids.join(','); if (!ov[k]) { ov[k] = 1; add({ t: e.vt, severity: 'med', category: 'overlap', title: `the subtitle overlaps the HUD: ${k}`, detail: `subtitle box ${e.data.sub}`, key: `overlap ${k}` }) } } }
  // -- the score playing on into play (the author's rule: music only over staged moments)
  {
    let cue = null, from = null
    const man = manifest()
    const musicEv = events.filter((e) => e.type === 'music')
    let mi = 0, reported = new Set()
    let freeSince = null
    for (const s of snaps) {
      while (mi < musicEv.length && musicEv[mi].vt <= s.vt) { cue = musicEv[mi].data && (man.music || []).includes(musicEv[mi].data) ? musicEv[mi].data : (musicEv[mi].data ? musicEv[mi].data + ' (not on this machine)' : null); from = musicEv[mi].vt; mi++; freeSince = null }
      const free = !staged(s) && s.story_mode !== 'narrate' && !s.sub
      if (cue && free) { freeSince ??= s.vt; if (s.vt - freeSince > 15 && !reported.has(from)) { reported.add(from); add({ t: freeSince, severity: 'med', category: 'music', title: `music "${cue}" plays on into play`, detail: `started at ${mmss(from)}; still playing ${Math.round(s.vt - freeSince)} s after control came back (stage ${s.story_stage_id}, mode ${s.story_mode})`, key: `music ${cue}` }) } }
      else freeSince = null
    }
  }
  // -- voice lines: cut off, and long gaps inside a conversation or cut
  {
    const subs = events.filter((e) => e.type === 'sub')
    const voices = events.filter((e) => e.type === 'voice')
    const man = manifest()
    for (let i = 0; i + 1 < voices.length; i++) {
      const f = man.takes && man.takes[voices[i].data]
      const file = f && path.join(ROOT, 'voice', 'takes', f)
      if (!file || !fs.existsSync(file)) continue
      const d = probeSecs(file), gap = voices[i + 1].vt - voices[i].vt
      if (d > 0 && gap < d - 0.35) add({ t: voices[i + 1].vt, severity: 'med', category: 'voice', title: `take ${voices[i].data} cut off by ${voices[i + 1].data}`, detail: `the take lasts ${d.toFixed(1)} s; the next began ${gap.toFixed(1)} s after it`, key: `cut ${voices[i].data}` })
    }
    let lastEnd = null
    for (const e of subs) {
      const s = stateAt(snaps, e.vt)
      if (!e.data) { lastEnd = { vt: e.vt, mode: s.story_mode, cut: s.story_cut, n: s.story_n }; continue }
      if (lastEnd && (['talk', 'cut', 'choose'].includes(s.story_mode)) && s.story_n === lastEnd.n && s.story_mode === lastEnd.mode) {
        const gap = e.vt - lastEnd.vt
        if (gap > 3) add({ t: lastEnd.vt, severity: 'low', category: 'voice', title: `${gap.toFixed(1)} s of silence between lines (${s.story_mode}${s.story_cut ? ' ' + s.story_cut : ''})`, detail: `before "${e.data.who}: ${String(e.data.text).slice(0, 80)}"`, key: `gap ${e.vt}` })
      }
      lastEnd = null
    }
  }
  // -- what the tool did that a player could not (a jump, a mount, a spawned car, a scene
  // started): each is a finding of its own, and marks what followed from it as the tool's
  // -- the days before the fair: a block (a night, the chores, the board's job, an evening) that
  // did not reach its goal after its tries, and why: the game's (a path its own way cannot find,
  // a prompt never shown, an item never picked up) or the tool's (it went down, its journey
  // failed); the source is the diagnosis's, not guessed again here
  for (const e of events) if (e.type === 'days_finding') {
    const d = e.data || {}
    // (a regular's greeting heard in the 5 minutes before: said as he passed the board)
    if (/does not greet/.test(d.title || '') && events.some((v) => v.type === 'voice' && /^days-neighbours\./.test(v.data) && v.vt <= e.vt && v.vt > e.vt - 300)) continue
    add({ t: e.vt, severity: d.severity || (d.source === 'game' ? 'high' : 'med'), category: 'days', title: d.title, detail: `${d.block ? d.block + '. ' : ''}${d.detail || ''}${d.goal ? ` (goal: ${d.goal})` : ''}`, key: `days ${d.title}`, presetSource: d.source === 'game' ? 'game' : 'tool', presetWhy: d.source === 'game' ? null : `the days: ${d.title}`, code: d.source === 'game' ? 'core/src/story/director/days.rs, story/scenes/days-*.txt, core/src/jobs.rs (see the detail)' : 'harness/playthrough/play.mjs (the days)' })
  }
  const tools = events.filter((e) => e.type === 'tool_fallback')
  for (const e of tools) {
    if (e.data.what === 'jump' && /^journey /.test(e.data.why)) continue // (the travel finding says it)
    add({ t: e.vt, severity: e.data.what === 'spawn' ? 'low' : 'med', category: 'tool', title: `tool fallback (${e.data.what}): ${e.data.why}`, detail: `${e.data.cmd ? 'sent `' + e.data.cmd + '`' : ''} at (${e.data.at}), stage ${e.data.stage}`, key: `tool ${e.data.what} ${e.data.stage}`, code: 'harness/playthrough/play.mjs' })
  }
  tagSources(F, events, snaps)
  // group repeats of the same thing
  const out = []
  const byKey = {}
  for (const f of F) {
    const k = f.category + '|' + (f.key || f.title)
    if (byKey[k]) { byKey[k].repeats.push({ t: f.vt, at: f.at, frame: f.frame }); continue }
    f.repeats = []
    byKey[k] = f
    out.push(f)
  }
  for (const f of out) { if (f.counter) { f.count = f.counter.count; delete f.counter } delete f.key; f.count = (f.count || 1) + f.repeats.length }
  return out
}
