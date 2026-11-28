// Playing one scene, or a run of them, on a page: the scenario's steps, the journeys, the days
// before the fair a block at a time; filmed and logged. See playthrough.mjs.
import fs from 'node:fs'
import path from 'node:path'
import { HARNESS } from '../lib/serve.mjs'
import { compare } from '../lib/steps.mjs'
import { openGame, screencast } from '../lib/browser.mjs'
import { game } from '../lib/snap.mjs'
import { initScript } from './page.mjs'
import { ROAD_W, buildGraph, nearestOnNet, planRoute } from './route.mjs'
import { daysBlocks, playSteps } from './script.mjs'

// ------------------------------------------------------------------ playing one scene (or a run of them) on a page
// `o`: { width, height, every (log every N frames), maxMin (wall-clock limit), noTravel,
// continuous, stopOnFail }
export async function play(browser, base, todo, dir, label, o) {
  const { width: W, height: H, every: EVERY, maxMin: MAX_MIN, noTravel, continuous, stopOnFail, clockRun, perfOn } = o
  fs.rmSync(dir, { recursive: true, force: true })
  const work = path.join(dir, '.work')
  fs.mkdirSync(work, { recursive: true })
  const logFile = fs.openSync(path.join(dir, 'log.jsonl'), 'w')
  const page = await browser.newPage({ viewport: { width: W, height: H } })
  await page.addInitScript(initScript(EVERY))
  const nodeEv = [] // events seen on this side before the clock is known
  page.on('pageerror', (e) => nodeEv.push(['pageerror', String(e).slice(0, 600)]))
  page.on('response', (r) => { if (r.status() >= 400) nodeEv.push(['http', `${r.status()} ${r.url().replace(base, '')}`]) })
  page.on('requestfailed', (r) => nodeEv.push(['http', `failed ${r.url().replace(base, '')} ${r.failure() && r.failure().errorText}`]))
  const t0 = Date.now()
  const loadSeconds = await openGame(page, base)

  // the snapshot, with `_fade` (how black the story panel has the screen: going down, a stage
  // set up again, a cut's fade)
  const snap = () => page.evaluate(() => { const s = window.hwTest.snapshot(); if (s && typeof s === 'object') s._fade = (window.__pt && window.__pt.st.fadeV) || 0; return s })
  const theGame = game(page, { stall: 90 })
  const { call, wait } = theGame
  const commands = await theGame.commands()
  const ev = (type, data) => page.evaluate(([t, d]) => window.__pt.evf(t, d), [type, data])
  await wait(0.6)
  // --clock: the time of day runs as in play (under the harness it starts stopped); --perf: the
  // frame-time overlay counts (hidden from the film), its hitches logged as `hitch` events
  if (clockRun) await call('cmd', 'clock run')
  if (perfOn) { await page.addStyleTag({ content: '#perf{display:none!important}' }); await page.evaluate(() => window.hwTest.perf(true)) }
  let perfAt = 0

  // the road graph, from the page's map data
  let graph = null
  try { const pj = await page.evaluate(() => window.__pt.places); if (pj) graph = buildGraph(JSON.parse(pj)) } catch (e) { console.log('   ! no road graph: ' + e) }

  // drain the page's logs to disk every so often
  let clock0 = null, lastClock = 0
  const clk = []
  const drain = async () => {
    const d = await page.evaluate(() => { const P = window.__pt; const o = { log: P.log, ev: P.ev, clk: P.clk, clock: P.clock }; P.log = []; P.ev = []; P.clk = []; return o })
    lastClock = d.clock
    for (const e of nodeEv.splice(0)) d.ev.push([lastClock, e[0], e[1]])
    if (perfOn) {
      const pl = await page.evaluate(() => window.hwTest.perfLog()).catch(() => [])
      for (const h of pl) if (h.at > perfAt) { perfAt = h.at; d.ev.push([lastClock, 'hitch', h]) }
    }
    const lines = []
    for (const r of d.log) { if (clock0 !== null && r.c >= clock0) lines.push(JSON.stringify({ k: 's', vt: +(r.c - clock0).toFixed(3), ...r })) }
    for (const e of d.ev) { if (clock0 !== null && e[0] >= clock0 - 0.5) lines.push(JSON.stringify({ k: 'e', vt: +(Math.max(0, e[0] - clock0)).toFixed(3), c: e[0], type: e[1], data: e[2] })) }
    if (lines.length) fs.writeSync(logFile, lines.join('\n') + '\n')
    for (const c of d.clk) clk.push(c)
  }

  // every painted frame, with the wall time it was painted at
  const film = await screencast(page, work, { width: W, height: H, quality: 82, pad: 7 })

  let radPerPx = null
  let curScene = null
  const camBearing = (s) => typeof s.cam_yaw === 'number' ? s.cam_yaw : Math.atan2(s.x - s.cam[0], s.z - s.cam[2])
  const wrapA = (a) => { while (a > Math.PI) a -= 2 * Math.PI; while (a < -Math.PI) a += 2 * Math.PI; return a }
  const calibrate = async () => {
    const a = await snap()
    await call('mouse', 120, 0); await wait(0.4)
    const b = await snap()
    const d = wrapA(camBearing(b) - camBearing(a))
    radPerPx = Math.abs(d) > 0.02 ? d / 120 : 0.003
    await page.evaluate((k) => { window.__pt.radPerPx = k }, radPerPx)
    await ev('ap_cal', { radPerPx })
  }

  // ---- the game's way round what is solid (`way`, core/src/sim/way.rs) for the first stretch of
  // a route, off the road graph (out of a field by its gate, round a bench, out of a doorway)
  const askWay = async (a, b, r) => {
    const prev = (await snap()).way
    await call('cmd', `way ${a[0].toFixed(1)} ${a[1].toFixed(1)} ${b[0].toFixed(1)} ${b[1].toFixed(1)} ${r}`)
    let s
    for (let k = 0; k < 12; k++) { await wait(0.05); s = await snap(); if (s.way !== prev) break }
    return !s.way || s.way === 'none' ? null : s.way.split(';').map((q) => q.split(',').map(Number))
  }
  const plan = async (from, to, m) => {
    const route = planRoute(graph, from, to, m)
    const pts = route.pts
    if (pts.length < 2 || Math.hypot(pts[1][0] - pts[0][0], pts[1][1] - pts[0][1]) < 1.5) return route
    const w = await askWay(pts[0], pts[1], m === 'foot' ? 0.45 : m === 'horse' ? 1.0 : 1.2)
    if (!w || w.length <= 2) return route
    const out = [...w, ...pts.slice(2)]
    let len = 0
    for (let i = 1; i < out.length; i++) len += Math.hypot(out[i][0] - out[i - 1][0], out[i][1] - out[i - 1][1])
    // (off the road, over the verge and the pavement: at a walk, as a player would)
    return { ...route, pts: out, len, how: route.how + ' + a way round', slow: w.length }
  }

  // ---- going down: he is knocked down, or the car burns out under him, the screen fades and he
  // wakes where the stage began (its retry point). Hands off while he is down: no keys, no
  // commands; then the journey is planned again from where he wakes.
  const isDown = (s) => !!s && (s.dead || (s._fade || 0) > 0.3)
  // (what happened, for the days' diagnosis of a block that did not reach its goal)
  const downs = [], travelLog = []
  const awaitUp = async (why) => {
    let s = await snap()
    if (!isDown(s)) return s
    await page.evaluate(() => window.__pt.stopDriving())
    await call('releaseAll')
    const from = [Math.round(s.x), Math.round(s.z)], t0 = await call('clock')
    downs.push({ dead: !!s.dead, heat: s.heat || 0, in_car: !!s.in_car, at: from, scene: s.story_scene || '' })
    await ev('down', { why, dead: !!s.dead, fade: +(s._fade || 0).toFixed(2), at: from, stage: s.story_stage_id, heat: s.heat || 0 })
    console.log(`     down (${why}${s.dead ? ', dead' : ', faded'}) at ${from}: waiting for him to come to`)
    while (isDown(s) && (await call('clock')) - t0 < 30) { await wait(0.25); s = await snap() }
    await wait(0.3); s = await snap()
    const at = [Math.round(s.x), Math.round(s.z)]
    await ev('woke', { why, secs: Math.round((await call('clock')) - t0), at, moved: Math.round(Math.hypot(at[0] - from[0], at[1] - from[1])), down: isDown(s), stage: s.story_stage_id, in_car: !!s.in_car })
    console.log(`     came to at ${at} (${Math.round(Math.hypot(at[0] - from[0], at[1] - from[1]))} m from where he went down)`)
    return s
  }
  // ---- what the tool does that a player could not (a jump, a mount, a spawned car, a scene
  // started): logged as `tool_fallback`, so that the checks can tell the tool's findings from the
  // game's; never sent while he is down
  let toolFallbacks = 0
  const toolFallbackKinds = {}
  const toolFallback = async (what, why, cmds, extra = {}) => {
    const s = await awaitUp('before a fallback')
    toolFallbacks++
    toolFallbackKinds[what] = (toolFallbackKinds[what] || 0) + 1
    await ev('tool_fallback', { what, why, cmd: cmds || '', stage: s.story_stage_id, n: s.story_n, at: [Math.round(s.x), Math.round(s.z)], ...extra })
    console.log(`     tool fallback (${what}): ${why}${cmds ? ' -> ' + cmds : ''}`)
    for (const c of (cmds || '').split(';').map((x) => x.trim()).filter(Boolean)) { await call('cmd', c); await wait(0.3) }
  }

  // ---- where a car stops for a target off the road: the kerb of the nearest road it may drive
  // on, on the target's side (`off`: the target is not on that road's carriageway)
  const kerbFor = (tgt) => {
    if (!graph) return null
    const T = nearestOnNet(graph, tgt[0], tgt[1], 'car')
    if (!T) return null
    const half = (ROAD_W[graph.edges[T.ei].cls] ?? 6) / 2
    const dx = tgt[0] - T.q[0], dz = tgt[1] - T.q[1], L = Math.hypot(dx, dz) || 1, k = Math.max(0, Math.min(T.d, half - 1.4))
    return { off: T.d > half + 0.6, d: T.d, kerb: [T.q[0] + dx / L * k, T.q[1] + dz / L * k] }
  }
  // brake to a stand and get out (F), as a player parks
  const getOut = async (why) => {
    let s = await snap()
    if (!s.in_car) return s
    await page.evaluate(() => window.__pt.stopDriving())
    await call('releaseAll')
    let lim = (await call('clock')) + 5
    if ((s.car_kmh || 0) > 2) { await call('down', 's'); while ((s.car_kmh || 0) > 2 && (await call('clock')) < lim) { await wait(0.1); s = await snap() } await call('up', 's') }
    await ev('park_walk', { why, at: [Math.round(s.x), Math.round(s.z)], stage: s.story_stage_id })
    console.log(`     parked (${why}): getting out to walk`)
    for (let k = 0; k < 2 && s.in_car; k++) {
      await call('tap', 'f')
      lim = (await call('clock')) + 4
      do { await wait(0.25); s = await snap() } while (s.in_car && (await call('clock')) < lim)
    }
    await wait(0.6)
    return snap()
  }
  const nextStage = (id) => { const st = curScene ? curScene.stages : []; const i = st.findIndex((x) => x.id === id); return i >= 0 ? st[i + 1] : null }
  const FOOT_VERBS = new Set(['go', 'fetch', 'deliver', 'talk'])

  // ---- a journey to where the stage wants him (what `story goto` / `job goto` would jump to)
  let outOfSeat = 0, drainedAt = 0
  // (a `point` journey: to a place the script names, his own motor by the estate)
  let pointGoal = null, lastCar = null
  const travel = async (kind, verb, raw, again = false, depth = 0) => {
    let s = await awaitUp('before a journey')
    // no scene on, in the week before the fair: where `story want` points (an errand's start,
    // the bed, the board), walked to as a player would; F there is the scenario's next step
    if (kind === 'story' && s.story_mode === 'none' && s.story_want) kind = 'want'
    const n0 = s.story_n, st0 = s.job_stage, jl0 = s.job_last, job0 = s.job, sc0 = s.story_scene, mode0 = s.story_mode
    if (depth > 12) { await toolFallback('jump', 'the journey was planned again 12 times', raw); return }
    const careful0 = !!(curScene && curScene.days)
    // (a stage failed and is being set up again: its target comes back after a moment)
    if ((s.job_tx === undefined || !s.job) && kind === 'story' && ['job', 'approach', 'play'].includes(s.story_mode)) {
      const lim = (await call('clock')) + 6
      while ((s.job_tx === undefined || !s.job) && s.story_n === n0 && (await call('clock')) < lim) { await wait(0.5); s = await snap() }
      if (s.story_n !== n0) return
    }
    if (kind !== 'want' && kind !== 'point' && (s.job_tx === undefined || !s.job)) {
      // a talk that began at once (he was close enough), a cut, a line: nothing to go to
      if (kind === 'story' && !['job', 'approach', 'play'].includes(s.story_mode)) { await ev('travel_skip', { kind, verb, why: `no target: the stage is under way (${s.story_mode})` }); return }
      // (the scenarios send a `job goto` for each stage a job might have: once it is done there
      // is none, and the jump would do nothing)
      if (kind === 'job' && !s.job) { await ev('travel_skip', { kind, verb, why: `no job under way (last ${s.job_last || 'none'})` }); return }
      await ev('travel_skip', { kind, verb, why: 'no target in the snapshot' })
      await toolFallback('jump', 'no target in the snapshot', raw)
      return
    }
    // a ride stage on the scene's vehicle with him not on it (the scenario's `story mount` did not
    // take, or a follow-on left him elsewhere): mount it again, as the scenario does
    const stg = curScene && curScene.stages.find((x) => x.id === s.story_stage_id)
    if (kind !== 'mount' && stg && stg.verb === 'ride' && !s.in_car) {
      const veh = stg.args.split(/\s+/)[0]
      await ev('remount', { vehicle: veh, stage: stg.id })
      await toolFallback('mount', `not on the ${veh} for a ride stage`, `story mount ${veh}`)
      const lim = (await call('clock')) + 8
      do { await wait(0.25); s = await snap() } while (!s.in_car && (await call('clock')) < lim)
    }
    // a chase or drive stage with no motor (it was wrecked, or he was pulled out, or he woke on
    // foot): another one, as the scenario gets its first
    if (kind !== 'mount' && stg && (stg.verb === 'chase' || stg.verb === 'drive') && !s.in_car) {
      await ev('remount', { vehicle: 'hatch (spawned)', stage: stg.id })
      await toolFallback('spawn', `no motor for a ${stg.verb} stage`, 'spawn hatch; mount')
      const lim = (await call('clock')) + 8
      do { await wait(0.25); s = await snap() } while (!s.in_car && (await call('clock')) < lim)
    }
    // (the days: a job's target far off with him on foot is a stage to drive: the scenario's next
    // step gets him in his motor first; a player would not walk it)
    if (kind === 'job' && careful0 && !s.in_car && s.job_tx !== undefined && Math.hypot(s.job_tx - s.x, s.job_tz - s.z) > 150) { await ev('travel_skip', { kind, verb, why: `on foot, ${Math.round(Math.hypot(s.job_tx - s.x, s.job_tz - s.z))} m from a target to drive to` }); return }
    let goal = kind === 'want' ? [s.story_want_x, s.story_want_z] : kind === 'point' ? pointGoal : [s.job_tx, s.job_tz]
    let mode = s.in_car ? 'drive' : 'foot'
    let vehicle = s.in_car ? ((s.gait ?? -1) >= 0 || s.on_trap ? 'horse' : 'car') : ''
    // a stage he finishes on foot (a door, a talk, a fetch) with the target off the road, or a
    // talk next: as a player would, park at the kerb nearest it (or here, when it is close),
    // get out and walk the rest (talks are never through a windscreen)
    let leg = 'goal', aim = goal
    const sv = stg ? stg.verb : verb
    // (the days: an errand's start, the bed, the board are all on foot, in the camp or at a
    // gate: never driven up to)
    if (((kind === 'story' && FOOT_VERBS.has(sv)) || kind === 'want') && mode === 'drive' && vehicle === 'car') {
      const k = kerbFor(goal), nx = kind === 'want' ? null : nextStage(s.story_stage_id)
      if (kind === 'want' || sv === 'talk' || (nx && nx.verb === 'talk') || !k || k.off) {
        if (!k || Math.hypot(goal[0] - s.x, goal[1] - s.z) < 70 || Math.hypot(k.kerb[0] - s.x, k.kerb[1] - s.z) < 25) {
          s = await getOut(kind === 'want' ? 'on foot from here' : sv === 'talk' ? 'a talk' : nx && nx.verb === 'talk' ? 'a talk next' : 'the target is off the road')
          if (!s.in_car) { mode = 'foot'; vehicle = '' }
        } else { leg = 'kerb'; aim = k.kerb }
      }
    }
    if (mode === 'foot' && radPerPx === null) await calibrate()
    s = await snap()
    const rFor = () => leg === 'kerb' ? 3.5 : (kind === 'mount' || kind === 'point') ? 2.6 : kind === 'job' ? (mode === 'foot' ? 1.3 : 6) : (mode === 'foot' ? 1.5 : 5)
    let r = rFor()
    let route = await plan([s.x, s.z], aim, mode === 'foot' ? 'foot' : vehicle)
    const careful = !!(curScene && curScene.days)
    const setAp = (rt) => page.evaluate(([pts, mode, vehicle, r, slow, junc, careful]) => { window.__pt.ap = { pts, mode, vehicle, r, slow, junc, careful, i: 0, status: 'go', started: window.__pt.clock, prog: window.__pt.clock } }, [rt.pts, mode === 'foot' ? 'foot' : 'drive', vehicle, r, rt.slow || 0, rt.junc || [], careful])
    const wayNone0 = await page.evaluate(() => window.__pt.wayNone || 0)
    await setAp(route)
    const start = await call('clock')
    const legBudget = (len) => 45 + len / (mode === 'foot' ? 3.2 : vehicle === 'horse' ? 4 : 6) * 2.2
    let budget = start + legBudget(route.len)
    await ev('travel_start', { kind, verb, mode, vehicle, from: [Math.round(s.x), Math.round(s.z)], to: goal.map(Math.round), leg, aim: aim.map(Math.round), len: Math.round(route.len), how: route.how, stage: s.story_stage_id, budget: Math.round(budget - start), depth })
    console.log(`   travel ${kind}/${verb} ${mode}${vehicle ? ' ' + vehicle : ''} ${Math.round(route.len)} m (${route.how})${leg === 'kerb' ? ' to the kerb' : ''} stage ${s.story_stage_id}${depth ? ' (again ' + depth + ')' : ''}`)
    let outcome = null, arrivedAt = null, replans = 0, outAt = null, replanWhy = null
    let last = [s.x, s.z, s.in_car]
    try {
      for (;;) {
        await wait(0.25)
        // (the log on disk kept up to date on a long journey)
        if (Date.now() - drainedAt > 3000) { drainedAt = Date.now(); await drain() }
        s = await snap()
        if (Date.now() - wallStart > MAX_MIN * 60000) { outcome = 'wall-clock limit'; break }
        if (s.story_n !== n0 || s.story_scene !== sc0) { outcome = 'done'; break }
        if (kind === 'story' && ['cut', 'talk', 'choose'].includes(s.story_mode) && s.story_mode !== mode0) { outcome = 'done'; break }
        // down, or a fade (going down, the stage set up again): wait, then plan again from where he is
        if (isDown(s)) {
          s = await awaitUp('on the way')
          if (s.story_n !== n0 || s.story_scene !== sc0) { outcome = 'done'; break }
          outcome = 'replan'; replanWhy = 'went down or faded'; break
        }
        // a jump in position (a story teleport, a stage put him somewhere): plan again from there
        if (Math.hypot(s.x - last[0], s.z - last[1]) > 25 && s.in_car === last[2]) { outcome = 'replan'; replanWhy = `moved ${Math.round(Math.hypot(s.x - last[0], s.z - last[1]))} m at once`; break }
        last = [s.x, s.z, s.in_car]
        // a job's stage moving on is done; a story stage is done only when the story moves on:
        // its job failing (wrecked, flogged, nicked) and being set up again is not that: go
        // after the new target once there is one
        if (kind === 'job' && (s.job_stage !== st0 || s.job_last !== jl0 || s.job !== job0)) { outcome = 'done'; break }
        if (kind === 'story' && (s.job_last !== jl0 || !s.job)) {
          await page.evaluate(() => window.__pt.stopDriving())
          await call('releaseAll')
          s = await awaitUp('the stage failed')
          await ev('stage_retry', { stage: s.story_stage_id, job_last: s.job_last })
          const lim = (await call('clock')) + 20
          while ((!s.job || s.job_tx === undefined) && s.story_n === n0 && (await call('clock')) < lim) { await wait(0.5); s = await snap() }
          if (s.story_n !== n0) { outcome = 'done'; break }
          if (!s.job || s.job_tx === undefined) { outcome = 'the stage was not set up again'; break }
          outcome = 'replan'; replanWhy = 'the stage was set up again'; break
        }
        if (kind !== 'want' && kind !== 'point' && s.job_tx !== undefined && Math.hypot(s.job_tx - goal[0], s.job_tz - goal[1]) > 6) {
          // the target moved: someone walking (a talk stage) or the next one of a job
          if (kind === 'job' && Math.hypot(s.job_tx - goal[0], s.job_tz - goal[1]) > 25) { outcome = 'done'; break }
          goal = [s.job_tx, s.job_tz]
          if (++replans > 40) { outcome = 'target kept moving'; break }
          if (leg === 'kerb') { const k = kerbFor(goal); if (k) aim = k.kerb } else aim = goal
          route = await plan([s.x, s.z], aim, mode === 'foot' ? 'foot' : vehicle)
          await setAp(route)
          arrivedAt = null
        }
        const st = await page.evaluate(() => window.__pt.ap ? window.__pt.ap.status : 'none')
        if ((kind === 'mount' || kind === 'point') && (s.in_car || st === 'arrived' || Math.hypot(goal[0] - s.x, goal[1] - s.z) < 3.2)) { outcome = 'arrived'; break }
        if (kind === 'want' && leg === 'goal' && (st === 'arrived' || Math.hypot(goal[0] - s.x, goal[1] - s.z) < 1.6)) { outcome = 'arrived'; break }
        // standing for a stop and search: the time it takes is not the journey's
        if (s.search === 'approach' || s.search === 'search') budget += 0.3
        // the car on fire: out, and on from there on foot
        if (st === 'bail') {
          await call('releaseAll')
          for (let k = 0; k < 3 && s.in_car; k++) { await call('tap', 'f'); await wait(0.4); s = await snap() }
          // (a few steps clear of it before it goes up)
          await call('down', 'w'); await call('down', 'shift'); await wait(2.5); await call('up', 'w'); await call('up', 'shift')
          s = await snap()
          await ev('bail', { at: [Math.round(s.x), Math.round(s.z)], out: !s.in_car })
          outcome = 'replan'; replanWhy = 'the car caught fire: got out'; break
        }
        if (st === 'arrived' && leg === 'kerb') {
          // at the kerb: out, and walk the rest
          s = await getOut('at the kerb')
          if (!s.in_car) { mode = 'foot'; vehicle = '' }
          leg = 'goal'; aim = goal; r = rFor()
          if (mode === 'foot' && radPerPx === null) await calibrate()
          s = await snap()
          route = await plan([s.x, s.z], aim, mode === 'foot' ? 'foot' : vehicle)
          await setAp(route)
          budget = (await call('clock')) + legBudget(route.len)
          await ev('travel_start', { kind, verb, mode, vehicle, from: [Math.round(s.x), Math.round(s.z)], to: goal.map(Math.round), leg, aim: aim.map(Math.round), len: Math.round(route.len), how: route.how, stage: s.story_stage_id, budget: Math.round(budget - (await call('clock'))), depth, walk: true })
          last = [s.x, s.z, s.in_car]
          continue
        }
        if (st === 'arrived') {
          // a job's target may be a horse or a trap that has moved on: arrived only within reach of it
          const near = s.job_tx === undefined || Math.hypot(s.job_tx - s.x, s.job_tz - s.z) <= r + 1.0
          if (kind === 'job' && !near && ++replans <= 40) {
            await wait(0.3); s = await snap()
            goal = aim = [s.job_tx, s.job_tz]
            route = await plan([s.x, s.z], aim, mode === 'foot' ? 'foot' : vehicle)
            await setAp(route)
            continue
          }
          if (kind === 'job') { outcome = 'arrived'; break }
          arrivedAt ??= s.clock
          if (s.clock - arrivedAt > 5) { outcome = 'arrived, the stage did not complete'; break }
        }
        if (st === 'stuck') { outcome = 'stuck'; break }
        if (s.clock > budget) { outcome = 'took too long'; break }
        // driving and out of the seat (pulled out by Mallone's lads, thrown off): on his feet
        // again, start over, which gets him back in a vehicle as a player would
        if (mode === 'drive' && !s.in_car && !s.boarding && !s.ragdoll) {
          outAt ??= s.clock
          if (s.clock - outAt > 2.5 && outOfSeat < 3) { outcome = 'out of the seat'; break }
        } else outAt = null
      }
    } finally {
      await page.evaluate(() => window.__pt.stopDriving())
      await call('releaseAll')
    }
    s = await snap()
    const left = s.job_tx !== undefined ? Math.round(Math.hypot(s.job_tx - s.x, s.job_tz - s.z)) : null
    const wayNone = (await page.evaluate(() => window.__pt.wayNone || 0)) - wayNone0
    travelLog.push({ kind, outcome, wayNone, at: [Math.round(s.x), Math.round(s.z)], to: goal.map(Math.round), left: left ?? Math.round(Math.hypot(goal[0] - s.x, goal[1] - s.z)), mode })
    await ev('travel_end', { kind, verb, outcome, why: replanWhy || undefined, secs: Math.round(s.clock - start), at: [Math.round(s.x), Math.round(s.z)], left, leg, wayNone: wayNone || undefined })
    console.log(`     -> ${outcome}${replanWhy ? ' (' + replanWhy + ')' : ''} after ${Math.round(s.clock - start)} s${left !== null ? `, ${left} m left` : ''}`)
    if (outcome === 'replan') {
      await ev('travel_replan', { why: replanWhy, stage: s.story_stage_id, at: [Math.round(s.x), Math.round(s.z)], depth: depth + 1 })
      return travel(kind, verb, raw, again, depth + 1)
    }
    // there in a vehicle and the stage wants him on foot (a talk, a fetch): get down and walk it, as a player would
    if (outcome === 'arrived, the stage did not complete' && s.in_car && !again) {
      await ev('dismount', { stage: s.story_stage_id, verb, at: [Math.round(s.x), Math.round(s.z)] })
      console.log('     dismounting to finish the stage on foot')
      await call('tap', 'f'); await wait(2.5)
      return travel(kind, verb, raw, true, depth + 1)
    }
    if (outcome === 'out of the seat') {
      outOfSeat++
      await ev('remount', { stage: s.story_stage_id, why: 'out of the seat' })
      return travel(kind, verb, raw, again, depth + 1)
    }
    if (!['done', 'arrived'].includes(outcome)) {
      await ev('travel_fallback', { kind, verb, why: outcome, at: [Math.round(s.x), Math.round(s.z)], left, cmd: raw })
      await toolFallback('jump', `journey ${outcome}`, raw, { left })
    }
  }

  // ---- the steps of each scene in turn
  const warnings = []
  const chapters = []
  let wallStart = Date.now()
  await film.start()
  clock0 = await call('clock')
  await ev('start', { label, scenes: todo.map((t) => t.id) })
  // ---- one step of a scene's script: 'ok', 'timeout' (an `until` ran out) or 'stop'
  let pollAt = 0
  const runStep = async (st, sc, chapter, opts = {}) => {
    if (Date.now() - wallStart > MAX_MIN * 60000) { chapter.warnings.push(`stopped: past ${MAX_MIN} minutes of real time`); return 'stop' }
    if (Date.now() - pollAt > 1500) { pollAt = Date.now(); await drain() }
    const a = st.args
    let res = 'ok'
    try {
      switch (st.op) {
        case 'stage': await ev('stage_step', { id: a[0], verb: a[1], n: Number(a[2]) }); break
        case 'note': await ev('note', a[0]); break
        case 'wait': await wait(Number(a[0])); break
        case 'key': await call(a[1] === 'up' ? 'up' : 'down', a[0]); break
        case 'hold': { const keys = a[0].split('+'); for (const k of keys) await call('down', k); await wait(Number(a[1] ?? 1)); for (const k of keys) await call('up', k); break }
        case 'tap': {
          // (the days: where he leaves his motor, to walk back to it)
          if (opts.days && a[0] === 'f') { const s = await snap(); if (s.in_car) lastCar = [s.x, s.z] }
          await call('tap', a[0]); await wait(0.12); break
        }
        case 'fire': await call('down', 'fire'); await wait(Number(a[0] ?? 0.15)); await call('up', 'fire'); break
        case 'click': await call('down', 'fire'); await wait(0.12); await call('up', 'fire'); break
        case 'mouse': { const [dx, dy, secs] = [Number(a[0]), Number(a[1] ?? 0), Number(a[2] ?? 0.4)]; const k = Math.max(1, Math.round(secs * 30)); for (let i = 0; i < k; i++) { await call('mouse', dx / k, dy / k); await wait(1 / 30) } break }
        case 'release': await call('releaseAll'); break
        case 'travel': await travel(a[0], a[1], st.raw); break
        case 'boardcar': {
          let s = await snap()
          if (s.in_car) break
          if (lastCar && Math.hypot(lastCar[0] - s.x, lastCar[1] - s.z) > 3.2) { pointGoal = lastCar; await travel('point', 'go', 'tap f') }
          await call('tap', 'f')
          const lim = (await call('clock')) + 5
          do { await wait(0.25); s = await snap() } while (!s.in_car && (await call('clock')) < lim)
          if (!s.in_car) { await toolFallback('spawn', `no motor where he left it${lastCar ? ' (' + lastCar.map(Math.round) + ')' : ''}`, 'spawn hatch; mount'); await wait(1.0) }
          break
        }
        case 'walkf': {
          // the days: the scenario's `tp` to his own motor by the estate (and its `tap f`): a walk
          // there and F, as a player would; the `tp` and F if that does not get him in
          let s = await snap()
          pointGoal = [Number(a[0]), Number(a[1])]
          if (!s.in_car && Math.hypot(pointGoal[0] - s.x, pointGoal[1] - s.z) > 3.2) await travel('point', 'go', st.raw)
          s = await snap()
          if (!s.in_car) {
            await call('tap', 'f')
            const lim = (await call('clock')) + 5
            do { await wait(0.25); s = await snap() } while (!s.in_car && (await call('clock')) < lim)
          }
          if (!s.in_car) { await toolFallback('mount', 'walking to his motor and F did not get him in', st.raw); await wait(0.4); await call('tap', 'f'); await wait(1.5); s = await snap() }
          // (his motor is not there: left at a farm gate on a try before)
          if (!s.in_car) { await toolFallback('spawn', 'no motor where his motor is kept', 'spawn hatch; mount'); await wait(1.0) }
          break
        }
        case 'mountwalk': {
          // the stage's job asks him to get up on its vehicle (its target is the vehicle): walk there, F to get up
          let s = await snap()
          const lim0 = (await call('clock')) + 4
          while (!s.in_car && (!s.job || s.job_tx === undefined) && (await call('clock')) < lim0) { await wait(0.25); s = await snap() }
          if (!s.in_car && s.job && s.job_tx !== undefined && Math.hypot(s.job_tx - s.x, s.job_tz - s.z) > 3.2) await travel('mount', 'mount', st.raw)
          s = await snap()
          if (!s.in_car && s.job_tx !== undefined && Math.hypot(s.job_tx - s.x, s.job_tz - s.z) < 5) {
            await call('tap', 'f')
            const lim = (await call('clock')) + 5
            do { await wait(0.25); s = await snap() } while (!s.in_car && (await call('clock')) < lim)
          }
          if (!s.in_car) {
            await toolFallback('mount', 'walking to the vehicle and F did not get him up', st.raw)
            // (the days: `job goto` stands him beside it; F gets in)
            if (st.raw === 'job goto') { await wait(0.4); await call('tap', 'f'); await wait(1.5) }
          }
          break
        }
        case 'ridealong': {
          // somebody else drives: let them, at real speed (the scenario jumps to the end of the ride)
          const start = await call('clock')
          let s = await snap(), still = 0
          await ev('ride_start', { at: [Math.round(s.x), Math.round(s.z)] })
          while (s.in_car && (await call('clock')) - start < 600) {
            await wait(0.5); s = await snap()
            still = (s.car_kmh || 0) < 1 ? still + 0.5 : 0
            if (still > 40) { await ev('travel_fallback', { kind: 'passenger', why: 'the ride stood still for 40 s', at: [Math.round(s.x), Math.round(s.z)], cmd: st.raw }); await toolFallback('jump', 'the ride stood still for 40 s', st.raw); break }
          }
          await ev('ride_end', { secs: Math.round((await call('clock')) - start), in_car: s.in_car })
          break
        }
        case 'await-scene': {
          // continuous: the scene should begin by itself once the last one is done
          const limit = (await call('clock')) + 30
          let s = await snap()
          while (s.story_scene !== a[0] && (await call('clock')) < limit) { await wait(0.25); s = await snap() }
          if (s.story_scene !== a[0]) {
            await ev('continuity_jump', { want: a[0], was: s.story_scene, done: s.story_done })
            chapter.warnings.push(`${a[0]} did not follow on by itself (story_scene "${s.story_scene}"): jumped with story start`)
            await toolFallback('start', `${a[0]} did not follow on by itself`, `story start ${a[0]}`)
          } else await ev('followed_on', { scene: a[0], at: [Math.round(s.x), Math.round(s.z)] })
          break
        }
        case 'check': {
          await wait(0.3)
          const s = await snap()
          if (st.kind === 'state') break
          const ok = compare(s[a[0]], a[1], a.slice(2).join(' '))
          await ev('check', { check: st.raw, ok, actual: s[a[0]] === undefined ? null : String(s[a[0]]).slice(0, 200) })
          if (!ok) { chapter.warnings.push(`check failed: ${st.raw} (actual ${JSON.stringify(s[a[0]])})`); console.log(`   ! FAIL ${st.raw} (actual ${JSON.stringify(s[a[0]])})`) }
          break
        }
        case 'until': {
          const limit = (await call('clock')) + Number(a[3] ?? 15)
          let ok = false, s
          const s0 = await snap(), n0 = s0.story_n, jl0 = s0.job_last
          // (the days: a count the scenario waits for one at a time, `job_items == 1`, may be
          // past it already: each walk to a bale picks one up)
          const op = opts.days && a[1] === '==' && /^job_(items|stage)$/.test(a[0]) ? '>=' : a[1]
          for (;;) {
            s = await snap(); ok = compare(s[a[0]], op, a[2])
            // (the days: the job failed under it, nothing more to wait for)
            if (!ok && opts.days && a[0].startsWith('job') && !s.job && s.job_last !== jl0 && /^(failed|cancelled)/.test(s.job_last || '')) break
            const over = String(s.story_done || '').split(',').includes(sc.id)
            if (!ok && a[0].startsWith('story_') && a[0] !== 'story_done' && (over || ((a[0] === 'story_control' || a[0] === 'story_mode') && s.story_n > n0))) ok = true
            if (ok || (await call('clock')) >= limit) break
            // waiting for a job to be done with it still on and its next target away from him (a
            // scenario writes as many `job goto` as its seed needed; a stall's sales are three
            // to five): go on with it, as a player would
            if (!noTravel && a[0] === 'job_last' && s.job && s.job !== 'story' && (s.job_dist ?? 0) > 3 && !(opts.days && !s.in_car && s.job_dist > 150)) {
              await travel('job', 'job', 'job goto')
              continue
            }
            if (Date.now() - wallStart > MAX_MIN * 60000) break
            if (Date.now() - pollAt > 1500) { pollAt = Date.now(); await drain() }
            await wait(1 / 15)
          }
          if (!ok && opts.days) {
            res = 'timeout'
            const pick = (s) => s && { x: Math.round(s.x), z: Math.round(s.z), in_car: !!s.in_car, job: s.job || '', job_last: s.job_last || '', job_stage: s.job_stage, job_items: s.job_items, job_dist: s.job_dist, at_board: s.at_board, offers: s.offers, story_scene: s.story_scene || '', story_offer: s.story_offer || '', story_offers: s.story_offers || '', story_day: s.story_day, hour: s.hour, search: s.search || '', heat: s.heat || 0, want: s.story_want || '', want_d: s.story_want_x !== undefined && s.story_want ? Math.round(Math.hypot(s.story_want_x - s.x, s.story_want_z - s.z) * 10) / 10 : null }
            const note = { step: st.raw, actual: s && s[a[0]] !== undefined ? String(s[a[0]]).slice(0, 200) : null, s: pick(s) }
            opts.notes && opts.notes.push(note)
            await ev('days_wait', note)
            console.log(`   . waited in vain: ${st.raw} (it was ${JSON.stringify(s && s[a[0]])})`)
          } else if (!ok) {
            res = 'timeout'
            await ev('timeout', { step: st.raw, actual: s && s[a[0]] !== undefined ? String(s[a[0]]).slice(0, 200) : null, stage: s && s.story_stage_id, mode: s && s.story_mode })
            chapter.warnings.push(`timed out: ${st.raw} (it was ${JSON.stringify(s && s[a[0]])}; stage ${s && s.story_stage_id}, mode ${s && s.story_mode})`)
            console.log(`   ! timed out: ${st.raw} (it was ${JSON.stringify(s && s[a[0]])}; stage ${s && s.story_stage_id}, mode ${s && s.story_mode})`)
          }
          break
        }
        default:
          if (commands.has(st.op)) {
            // (never while he is down: a `spawn` or a `mount` then lands at the wreck, and he
            // wakes somewhere else)
            if ((await snap()).dead) await awaitUp(`before "${st.raw}"`)
            await ev('cmd', st.raw); await call('cmd', st.raw); await wait(0.08)
          }
          else { chapter.warnings.push(`step not understood: ${st.raw}`); await ev('step_skipped', { step: st.raw, scene: sc.id }) }
      }
    } catch (e) {
      chapter.warnings.push(`step failed "${st.raw}": ${String(e).slice(0, 200)}`)
      return 'stop'
    }
    return res
  }

  // ---- the week before the fair, a block at a time (`daysBlocks`): each block played, its goal
  // checked, and when it is not met, why (`diagnose`: the game's fault or the tool's), and tried
  // again from where he is, after getting back on his feet, out of a car, and home to the varder
  // when he woke far from it; after DAYS_TRIES the block is given up: a night is slept where he
  // stands (`story sleep`, the day skipped), an errand is left (`story stop` if it is still on).
  // Each of these is a `tool_fallback`; why the block failed is a `days_finding`, the game's or
  // the tool's.
  const DAYS_TRIES = 3
  let daysRetries = 0
  const partOver = (s, sc) => s.story_scene === sc.until || String(s.story_done || '').split(',').includes(sc.until)
  const goalMet = (g, s, sc) => !g || partOver(s, sc) || compare(s[g[0]], g[1], g[2])
  const counters = async () => ({ downs: downs.length, travels: travelLog.length, hits: await page.evaluate(() => window.__pt.hits || 0), clock: await call('clock') })
  // Why a block did not reach its goal: the game's (a path the game's own way cannot find, the
  // F prompt never shown where he stands, an errand not offered when its day says it is, a bale
  // he stands on that is never picked up) or the tool's (it went down on the way, its journey
  // failed, its driver kept hitting things).
  const diagnose = async (b, s, c0, notes) => {
    const dn = downs.slice(c0.downs), tr = travelLog.slice(c0.travels), hits = (await page.evaluate(() => window.__pt.hits || 0)) - c0.hits
    const goal = b.goal ? b.goal.join(' ') : ''
    const where = `(${Math.round(s.x)}, ${Math.round(s.z)}) ${s.place || s.street || ''}`.trim()
    const base = { block: b.title, goal, day: s.story_day, hour: s.hour, at: [Math.round(s.x), Math.round(s.z)] }
    if (dn.length) {
      const what = dn.map((d) => `${d.dead ? 'flogged' : 'nicked or faded'} at (${d.at})${d.in_car ? ' at the wheel' : ' on foot'}${d.heat ? ', heat ' + d.heat : ''}`).join('; ')
      return { ...base, source: 'tool', title: `${b.title}: he went down on the way (${dn.length})`, detail: `${what}; the driver ${hits} knocks. A sensible player stays out of trouble: the tool's driving or walking, unless the frames show the game at fault` }
    }
    const failed = tr.find((t) => !['done', 'arrived', 'replan'].includes(t.outcome))
    if (failed) {
      if (failed.wayNone) return { ...base, source: 'game', title: `path blocked: the game's way finds no way to (${failed.to}) from (${failed.at})`, detail: `${b.title}: the ${failed.kind} journey ${failed.outcome}, ${failed.left} m short, and the game's own \`way\` round what is solid found none (${failed.wayNone} times). Look at the frames there` }
      return { ...base, source: 'tool', title: `${b.title}: its journey ${failed.outcome}`, detail: `at (${failed.at}), ${failed.left} m from (${failed.to}); the game's way found one each time: the driver` }
    }
    if (hits >= 3) return { ...base, source: 'tool', title: `${b.title}: the driver hit things ${hits} times`, detail: `goal ${goal} not met at ${where}` }
    const last = notes[notes.length - 1]
    // the bed or an errand: he stands on its mark, on foot, nothing on, and F is not offered
    if (b.kind !== 'job' && b.want && b.want !== 'board') {
      const d = s.story_want === b.want ? Math.hypot(s.story_want_x - s.x, s.story_want_z - s.z) : null
      const offers = String(s.story_offers || '').split(',').filter(Boolean)
      if (d !== null && d <= 2.4 && !s.in_car && !s.job && !s.story_scene && s.story_offer !== b.want) {
        if (b.want !== 'bed' && !offers.includes(b.want)) return { ...base, source: 'game', title: `errand ${b.want} is not offered on ${s.story_day} at ${Number(s.hour).toFixed(1)} h`, detail: `he stood ${d.toFixed(1)} m from its start on foot with nothing on; offered: ${offers.join(', ') || 'nothing'}` }
        return { ...base, source: 'game', title: `the F prompt for ${b.want} never showed on its mark`, detail: `he stood ${d.toFixed(1)} m from it (reach 2.4 m) on foot, no job, no scene; story_offer "${s.story_offer}", offered: ${offers.join(', ') || 'nothing'}; ${s.story_day}, ${Number(s.hour).toFixed(1)} h` }
      }
      if (s.story_scene === b.want) return { ...base, source: 'game', title: `errand ${b.want} began and did not finish`, detail: `stage ${s.story_stage_id} (${s.story_mode}), ${s.job_dist ?? '?'} m to its target at ${where}; last wait: ${last ? last.step : 'none'}` }
      if (d !== null && d > 2.4) return { ...base, source: 'tool', title: `${b.title}: did not reach ${b.want}`, detail: `${d.toFixed(1)} m from it at ${where}${s.in_car ? ', in a vehicle' : ''}` }
      if (s.in_car || s.job) return { ...base, source: 'tool', title: `${b.title}: ${s.in_car ? 'still in a vehicle' : 'a ' + s.job + ' job still on'} at ${b.want}`, detail: `F is not offered from a vehicle or with a job on (director/days.rs)` }
    }
    if (b.kind === 'job') {
      const n = notes.find((x) => /job_items/.test(x.step) && x.s && x.s.job && (x.s.job_dist ?? 99) <= 2.5)
      if (n) return { ...base, source: 'game', title: `${n.s.job} job: he stands on the item and it is not picked up`, detail: `${n.s.job_dist} m from the target, job_items ${n.s.job_items}, stage ${n.s.job_stage}, at (${n.s.x}, ${n.s.z})` }
      const nb = notes.find((x) => /at_board|job ==/.test(x.step))
      if (nb && nb.s && nb.s.at_board && !/hay/.test(nb.s.offers || '')) return { ...base, source: 'game', title: 'the hay job is not on the wagon\'s board', detail: `offers "${nb.s.offers}"` }
      if (nb && nb.s && !nb.s.at_board && nb.s.want_d !== null && nb.s.want_d <= 2) return { ...base, source: 'game', title: 'at the board and `at_board` is false', detail: `${nb.s.want_d} m from the nearest board` }
      if (/^failed/.test(s.job_last || '')) return { ...base, source: 'tool', title: `${b.title}: the job failed (${s.job_last})`, detail: `nothing the game did wrong was seen; ${hits} knocks; last wait: ${last ? last.step : 'none'}` }
    }
    return { ...base, source: 'tool', title: `${b.title}: its goal (${goal}) was not met`, detail: `at ${where}; last wait: ${last ? `${last.step} (it was ${last.actual})` : 'none'}` }
  }
  // before another try: on his feet, the search stood for, out of any vehicle, no job in the
  // way of the bed, and home to the varder when he is far from it and the block is there
  const daysRecover = async (b, attempt, diag) => {
    daysRetries++
    await ev('days_retry', { block: b.title, attempt: attempt + 1, why: diag && diag.title, source: diag && diag.source })
    console.log(`   days: ${b.title} again (${diag ? diag.source + ': ' + diag.title : ''})`)
    let s = await awaitUp('before trying again')
    for (let k = 0; k < 120 && (s.search === 'approach' || s.search === 'search'); k++) { await wait(0.25); s = await snap() }
    if (s.in_car) s = await getOut('the days are on foot')
    // (a job still on: in the way of the bed and the errands; and the job's block starts again
    // from the board)
    if (s.job && s.job !== 'story') { await toolFallback('cancel-job', b.kind === 'job' ? `the ${s.job} job is taken again from the board` : `a ${s.job} job still on keeps the bed and the errands from being offered`, 'job cancel'); s = await snap() }
    // the varder: where the bed is
    await call('cmd', 'story want bed'); await wait(0.3); s = await snap()
    const home = [s.story_want_x, s.story_want_z], far = Math.hypot(home[0] - s.x, home[1] - s.z)
    // (`story want board` is the board nearest him: from the General, a town board, so the
    // wagon's job is always tried again from home)
    const near = async (w) => { if (w === 'bed' || w === 'board') return true; await call('cmd', `story want ${w}`); await wait(0.3); const q = await snap(); return q.story_want === w && Math.hypot(q.story_want_x - home[0], q.story_want_z - home[1]) < 200 }
    if (far > 150 && (await near(b.want || 'bed'))) {
      await call('cmd', 'story want bed'); await wait(0.3)
      await toolFallback('home', `${b.title} did not reach its goal and he is ${Math.round(far)} m from the varder (${s.place || s.street || ''}): back there first`, '')
      await travel('story', 'go', 'story goto')
    }
    return 'ok'
  }
  // a block given up: a night slept where he stands, an errand left
  const daysGiveUp = async (b, diag, sc, chapter) => {
    await ev('days_finding', diag)
    chapter.warnings.push(`${b.title}: gave up after ${DAYS_TRIES} tries (${diag.source}: ${diag.title})`)
    let s = await awaitUp('before giving up a block')
    if (b.kind === 'bed') {
      const cmds = (s.story_scene ? 'story stop; ' : '') + (s.job && s.job !== 'story' ? 'job cancel; ' : '') + 'story sleep'
      await toolFallback('skip-day', diag.title, cmds)
      const lim = (await call('clock')) + 40
      while (!goalMet(b.goal, s, sc) && (await call('clock')) < lim) { await wait(0.5); s = await snap() }
      if (!goalMet(b.goal, s, sc)) chapter.warnings.push(`${b.title}: still not met after story sleep`)
    } else {
      const cmds = [s.story_scene && s.story_scene === b.want ? 'story stop' : '', s.job && s.job !== 'story' ? 'job cancel' : ''].filter(Boolean).join('; ')
      await toolFallback('skip-errand', diag.title, cmds)
    }
  }
  const runBlock = async (b, sc, chapter, followOn) => {
    const steps = playSteps(b.text, sc, { followOn, days: true, noTravel })
    let s = await snap()
    if (goalMet(b.goal, s, sc)) { await ev('days_block', { block: b.title, skip: 'its goal holds already' }); return 'ok' }
    let diag = null
    for (let attempt = 0; attempt < DAYS_TRIES; attempt++) {
      if (attempt > 0) await daysRecover(b, attempt, diag)
      const c0 = await counters(), notes = []
      await ev('days_block', { block: b.title, attempt: attempt + 1, goal: b.goal ? b.goal.join(' ') : '' })
      console.log(`   days: ${b.title}${attempt ? ` (try ${attempt + 1})` : ''}`)
      for (const st of steps) {
        // (a regular greets him once a day: not looked for again)
        const bark = st.op === 'until' && st.args[0] === 'story_bark'
        if (attempt > 0 && bark) continue
        const r = await runStep(st, sc, chapter, { days: true, notes })
        if (r === 'stop') return 'stop'
        if (r === 'timeout' && bark) {
          const n = notes[notes.length - 1]
          // (the greeting may have been said already, as he passed the board: its take was heard)
          const heard = await page.evaluate(() => window.__pt.barkAt ?? -1e9)
          if (n && n.s && n.s.at_board && !n.s.search && (await call('clock')) - heard > 300) await ev('days_finding', { block: b.title, source: 'game', severity: 'low', title: 'the board\'s regular does not greet him', detail: `at the board (offers "${n.s.offers}") on ${n.s.story_day}, no stop and search on: story_bark stayed "${n.actual}" (director/days.rs bark_tick)` })
          continue
        }
        if (r === 'timeout') break
      }
      s = await snap()
      if (goalMet(b.goal, s, sc)) { await ev('days_done', { block: b.title, attempt: attempt + 1 }); return 'ok' }
      diag = await diagnose(b, s, c0, notes)
      await ev('days_diag', diag)
    }
    await daysGiveUp(b, diag, sc, chapter)
    return 'ok'
  }
  const playDays = async (sc, chapter, followOn) => {
    for (const b of daysBlocks(sc.days)) if ((await runBlock(b, sc, chapter, followOn)) === 'stop') return 'stop'
    // the part ends when the scene after it begins, which it does once he sleeps (Wednesday's
    // night brings 05, the last night 06): if it has not, to bed
    const s = await snap()
    if (!partOver(s, sc)) {
      const b = { title: `to bed (${sc.until} had not begun)`, name: 'bed', kind: 'bed', want: 'bed', goal: ['story_scene', '==', sc.until], text: `story want bed\nstory goto\nuntil story_offer == bed 20\ntap f\nuntil story_scene == ${sc.until} 20` }
      if ((await runBlock(b, sc, chapter, followOn)) === 'stop') return 'stop'
    }
    return 'ok'
  }

  for (let si = 0; si < todo.length; si++) {
    const sc = todo[si]
    const followOn = continuous && si > 0
    curScene = sc
    const chapter = { scene: sc.id, title: sc.title, start: (await call('clock')) - clock0, warnings: [] }
    chapters.push(chapter)
    await ev('scene', { id: sc.id, title: sc.title, followOn })
    console.log(`== ${sc.id} "${sc.title}"${followOn ? ' (follows on)' : ''}`)
    let stopped = false
    if (sc.days) stopped = (await playDays(sc, chapter, followOn)) === 'stop'
    else {
      const steps = playSteps(fs.readFileSync(path.join(HARNESS, 'scenarios', `story-${sc.id}.hw`), 'utf8'), sc, { followOn, noTravel })
      for (const st of steps) if ((await runStep(st, sc, chapter)) === 'stop') { stopped = true; break }
    }
    const fin = await snap().catch(() => null)
    chapter.end = (fin ? fin.clock : lastClock) - clock0
    // (a part of the days is done once the scene after it has begun)
    chapter.finished = !!fin && (sc.days ? fin.story_scene === sc.until || String(fin.story_done || '').split(',').includes(sc.until) : String(fin.story_done || '').split(',').includes(sc.id))
    if (!chapter.finished) chapter.warnings.push(`the scene did not finish (story_done "${fin && fin.story_done}", stage "${fin && fin.story_stage_id}")`)
    for (const w of chapter.warnings) warnings.push(`${sc.id}: ${w}`)
    console.log(`   ${chapter.finished ? 'finished' : 'NOT finished'} in ${Math.round(chapter.end - chapter.start)} s of game time`)
    // (continuous: a scene that did not finish is the game's finding; the run carries on, the
    // next scene started by `story start` if it does not follow on, a tool fallback; `--stop-on-fail`
    // stops there instead)
    if (stopped || (continuous && !chapter.finished && stopOnFail)) break
  }
  const searchesStood = await page.evaluate(() => window.__pt.searchesStood || 0).catch(() => 0)
  const perf = perfOn ? await page.evaluate(() => window.hwTest.perfStats()).catch(() => null) : null
  await wait(1.0).catch(() => {})
  const endClock = await call('clock').catch(() => lastClock)
  await film.stop()
  await drain().catch(() => {})
  await page.close()
  await film.done()
  fs.closeSync(logFile)
  return { frames: film.frames, clk, clock0, endClock, warnings, chapters, loadSeconds, realSeconds: Math.round((Date.now() - t0) / 1000), toolFallbacks, toolFallbackKinds, daysRetries, searchesStood, perf }
}
