// One recorded movement to its measures and its checks (harness/docs/animq.md): which of
// measure.mjs's numbers apply to it (suite.mjs says), each judged against its band (norms.mjs).
import * as M from './measure.mjs'
import * as N from './norms.mjs'
import { mean, round, wrap, DEG } from './vec.mjs'

// a check: one measure of one movement judged against a band
const check = (cat, id, value, b, extra = {}) => ({ cat, id, value, score: N.score(value, b), good: b.good, bad: b.bad, from: b.from, src: b.src ?? null, why: b.why ?? null, ...extra })
const finite = (b) => b.map((x) => (Number.isFinite(x) ? x : null))

// a mark's frame as an index into the track ('go+1.5': a mark and seconds after it)
function at(rec, track, spec, dflt) {
  if (spec === undefined) return dflt
  let frame
  if (typeof spec === 'number') frame = spec
  else {
    const [name, plus] = String(spec).split('+')
    if (rec.marks[name] === undefined) return null
    frame = rec.marks[name] + Math.round(Number(plus || 0) * 60)
  }
  const k = track.frames.findIndex((f) => f.i >= frame)
  return k < 0 ? track.frames.length - 1 : k
}

function feetChecks(D, a, b, kind, checks, cat = 'feet', tag = '') {
  const fc = M.footContact(D, a, b)
  for (const [k, band] of Object.entries(N.FEET[kind])) checks.push(check(cat, tag + k, fc[k], band))
  return fc
}

// the checks of a steady gait
function gaitChecks(D, a, b, kind, checks, cat = 'gait', tag = '', was = null) {
  const g = M.gait(D, a, b), dyn = M.dynamics(D, a, b)
  g.knee_vel_peak_dps = dyn.knee_vel_peak_dps
  g.arm_vel_peak_dps = dyn.arm_vel_peak_dps
  if (!g.speed || g.speed < 0.3) return g
  for (const [k, band] of Object.entries(N.gaitBands(kind, g.speed))) checks.push(check(cat, tag + k, g[k], band))
  // do no harm: the limbs swing no less than nine tenths as far as in the reference build
  for (const k of ['knee_swing_max_deg', 'hip_range_deg', 'arm_swing_deg']) {
    if (was?.[k] && g[k] !== null) checks.push(check(cat, `${tag}${k} vs baseline`, g[k], { good: [was[k] * N.RESPONSE.baseline_range, Infinity], bad: [was[k] * 0.6, Infinity], from: 'baseline', src: '93a66e1', why: `no less than nine tenths of the build before (${was[k]})` }))
  }
  return g
}

// Everything of one movement. `m` the suite's entry, `rec` what the page recorded
// (`{ frames, marks, timeouts }`), `base` the same movement's measures in the reference build
// (for the "do no harm" checks), if there is one.
export function analyse(m, rec, base = null) {
  const track = M.playerTrack(rec.frames)
  if (track.frames.length < 10) return { id: m.id, title: m.title, batch: m.batch, missing: 'no frames recorded', checks: [], measures: {} }
  const D = M.derive(track)
  const n = D.n
  const checks = [], measures = {}
  const begin = at(rec, track, 'begin', 0) ?? 0, end = at(rec, track, 'end', n - 1) ?? n - 1
  // frames he is a ragdoll, in a seat or in the air are left out of what assumes he stands
  const state = track.frames.map((F) => rec.frames.find((f) => f.i === F.i)?.s ?? {})
  const onFeet = (i) => !state[i].ragdoll && !state[i].in_car && state[i].move !== 'air' && state[i].move !== 'roll' && state[i].move !== 'rollout' && D.fr[i].shown
  // the longest run of frames on his feet (most movements: all of them)
  const runs = []
  let s = null
  for (let i = begin; i <= end; i++) { if (onFeet(i) && s === null) s = i; if ((!onFeet(i) || i === end) && s !== null) { runs.push([s, onFeet(i) ? i + 1 : i]); s = null } }

  // ---- uneven frame times: only where he is drawn against where he is, and the camera
  if (m.jitter) {
    const b = M.body(D, begin, end + 1), c = M.framing(rec.frames, track, begin, end + 1)
    checks.push(check('body', 'root_lag_cm', b.root_lag_cm, N.BODY.root_lag_cm), check('body', 'root_lag_max_cm', b.root_lag_max_cm, N.BODY.root_lag_max_cm))
    for (const [k, band] of Object.entries(N.CAMERA)) checks.push(check('camera', k, c[k], band))
    for (const c of checks) { c.good = finite(c.good); c.bad = finite(c.bad) }
    return { id: m.id, title: m.title, batch: m.batch, frames: n, timeouts: rec.timeouts, measures: { body: b, camera: c }, checks, score: summary(checks) }
  }

  // ---- foot contact
  if (m.ground !== false) {
    if (m.squared) {
      // squared up to a man: each part of his footwork by the measures of a steady gait's feet
      measures.squared = {}
      for (const [from, to, name] of m.squared) {
        const [a, b] = [at(rec, track, from), at(rec, track, to)]
        if (a === null || b === null || b - a < 20) continue
        const fc = (measures.squared[name] = M.footContact(D, a, b))
        for (const k of ['slide_cm_per_step', 'slide_pct']) checks.push(check('feet', `${name}: ${k}`, fc[k], N.FEET.steady[k]))
      }
      const worst = (k) => { const x = Object.values(measures.squared).map((f) => f[k]).filter((x) => x !== null); return x.length ? Math.max(...x) : null }
      measures.feet = { slide_cm_per_step: worst('slide_cm_per_step'), slide_pct: worst('slide_pct'), penetration_cm: worst('penetration_cm') }
      checks.push(check('feet', 'penetration_cm', measures.feet.penetration_cm, N.FEET.steady.penetration_cm))
    } else if (m.steady) {
      const [a, b] = [at(rec, track, m.steady[0]), at(rec, track, m.steady[1])]
      if (a !== null && b !== null && b - a > 30) {
        measures.feet = feetChecks(D, a, b, 'steady', checks)
        measures.gait = gaitChecks(D, a, b, m.steady[2], checks, 'gait', '', base?.measures?.gait)
      }
    } else if (!m.air && !m.fast && !m.ragdoll && runs.length) {
      const [a, b] = runs.sort((x, y) => (y[1] - y[0]) - (x[1] - x[0]))[0]
      measures.feet = feetChecks(D, a, b, 'still', checks)
    } else if (runs.length) {
      // (a jump, a roll, a knock-down: only the soles through the ground while on his feet)
      const pen = Math.max(...runs.map(([a, b]) => M.footContact(D, a, b).penetration_cm ?? 0))
      measures.feet = { penetration_cm: pen }
      checks.push(check('feet', 'penetration_cm', pen, N.FEET.still.penetration_cm))
    }
  }

  // ---- root and body
  const shownRuns = runs.length ? runs : [[begin, end + 1]]
  const bodies = shownRuns.map(([a, b]) => M.body(D, a, b))
  measures.body = M.body(D, begin, end + 1)
  if (m.ground !== false && !m.ragdoll) {
    checks.push(check('body', 'root_lag_cm', round(mean(bodies.map((x) => x.root_lag_cm).filter((x) => x !== null))), N.BODY.root_lag_cm))
    checks.push(check('body', 'root_lag_max_cm', Math.max(...bodies.map((x) => x.root_lag_max_cm ?? 0)), N.BODY.root_lag_max_cm))
    const com = bodies.map((x) => x.com_out_cm).filter((x) => x !== null)
    if (com.length) checks.push(check('body', 'com_out_cm', round(mean(com)), N.BODY.com_out_cm))
  }
  if (m.turn) {
    const [a, b] = [at(rec, track, m.turn[0]), at(rec, track, m.turn[1])]
    const t = M.turnLean(D, a, b)
    measures.turn = t
    if (t.turn_frames > 10 && t.turn_lean_needed_deg > 4) checks.push(check('body', 'turn_lean_ratio', round(t.turn_lean_drawn_deg / t.turn_lean_needed_deg), N.BODY.turn_lean_ratio, { note: `drawn ${t.turn_lean_drawn_deg} of ${t.turn_lean_needed_deg} deg` }))
  }

  // ---- dynamics: over the frames he is not a ragdoll
  const live = []
  s = null
  // (nor in a roll: the whole figure turning over is fast on purpose, as the snap measure has it)
  const rolling = (i) => state[i].move === 'roll' || state[i].move === 'rollout'
  for (let i = begin; i <= end; i++) { const ok = !state[i].ragdoll && !rolling(i) && D.fr[i].shown; if (ok && s === null) s = i; if ((!ok || i === end) && s !== null) { live.push([s, ok ? i + 1 : i]); s = null } }
  const dyns = live.filter(([a, b]) => b - a > 4).map(([a, b]) => M.dynamics(D, a, b))
  if (dyns.length) {
    const peak = Math.max(...dyns.map((d) => d.ang_vel_peak_dps ?? 0)), snaps = dyns.reduce((t, d) => t + d.snaps, 0)
    const top = dyns.sort((x, y) => (y.ang_vel_peak_dps ?? 0) - (x.ang_vel_peak_dps ?? 0))[0]
    measures.dynamics = { ...top, snaps, per: undefined, per_joint_peak: Object.fromEntries(Object.entries(top.per).map(([k, v]) => [k, v.peak])) }
    delete measures.dynamics.per
    checks.push(check('snap', 'snaps', snaps, N.SNAP.snaps, { note: top.ang_vel_peak_joint }))
    checks.push(check('snap', 'ang_vel_peak_dps', peak, m.fast || m.ragdoll || m.air ? N.SNAP.ang_vel_peak_fast_dps : N.SNAP.ang_vel_peak_dps, { note: top.ang_vel_peak_joint }))
    checks.push(check('snap', 'root_turn_peak_dps', Math.max(...dyns.map((d) => d.root_turn_peak_dps ?? 0)), m.fast || m.ragdoll ? N.SNAP.ang_vel_peak_fast_dps : N.SNAP.root_turn_peak_dps))
  }

  // ---- transitions
  measures.transitions = {}
  const speed = M.rootSpeed(D, 4)
  for (const t of m.transitions ?? []) {
    const a = at(rec, track, t.at)
    if (a === null) continue
    // (a command sent on a frame is run at the top of the next)
    const from = Math.min(n - 1, a + (t.via === 'cmd' ? 1 : 0))
    const to = typeof t.to === 'number' ? Math.min(n - 1, from + Math.round(t.to * 60)) : at(rec, track, t.to, n - 1)
    let r
    if (t.kind === 'speed') r = M.scalarTransition(speed, from, to, D.dt)
    else if (t.kind === 'yaw') r = M.scalarTransition(D.yaw, from, to, D.dt)
    else if (t.kind === 'height') r = { ...M.scalarTransition(D.pelvisH.map((h, i) => (i < from ? h : Math.max(...D.pelvisH.slice(from, i + 1)))), from, to, D.dt), dip_cm: round((D.pelvisH[from] - Math.min(...D.pelvisH.slice(from, to + 1))) * 100) }
    else r = M.poseTransition(D, from, to)
    r.latency_s = M.latency(D, from, to + 1)
    if (t.kind === 'yaw') { r.turn_deg = round((D.yaw[to] - D.yaw[from]) * DEG, 0); r.sim_ahead_max_deg = round(Math.max(...D.fr.slice(from, to + 1).map((F) => Math.abs(wrap(F.yaw - F.sim.heading)) * DEG)), 1) }
    measures.transitions[t.name] = r
    if (t.kind === 'yaw') checks.push(check('body', `${t.name}: heading_off_max_deg`, r.sim_ahead_max_deg, N.BODY.heading_off_max_deg))
    if (r.curve === 'none' || r.curve === undefined) continue
    const tag = `${t.name}: `
    const kind = t.kind === 'pose' && (m.batch === 'story' || m.id === 'sit' || m.id === 'knockdown') ? 'slow' : t.kind
    checks.push(check('response', tag + 'latency_s', r.latency_s, N.RESPONSE.latency_s))
    if (r.t90_s === null) checks.push({ cat: 'response', id: tag + 't90_s', value: null, score: 0, good: finite(N.RESPONSE.t90[kind].good), bad: finite(N.RESPONSE.t90[kind].bad), from: N.RESPONSE.t90[kind].from, src: N.RESPONSE.t90[kind].src, why: 'never got nine tenths of the way in the time given' })
    else checks.push(check('response', tag + 't90_s', r.t90_s, N.RESPONSE.t90[kind]))
    if (r.tail_s !== null && kind !== 'strike') checks.push(check('response', tag + 'tail_s', r.tail_s, N.RESPONSE.tail_s))
    // do no harm: no slower to nine tenths than the reference build, by more than a fifth
    const was = base?.measures?.transitions?.[t.name]?.t90_s
    // (not against a move the reference made in a frame or two: that was a snap, not a pace to keep)
    if (was && was >= 0.08 && r.t90_s !== null && (kind === 'speed' || kind === 'yaw' || kind === 'pose')) {
      const lim = Math.max(was * N.RESPONSE.baseline_tolerance, was + 2 / 60)
      checks.push(check('response', tag + 't90_s vs baseline', r.t90_s, { good: [-Infinity, lim], bad: [-Infinity, lim * 2], from: 'baseline', src: '93a66e1', why: `no slower than the build before (${was} s) by more than a fifth` }))
    }
    if (t.kind === 'pose' || t.kind === 'height') {
      checks.push(check('transition', tag + 'start_kick', r.start_kick, N.TRANSITION.start_kick, { note: r.curve }))
      checks.push(check('transition', tag + 'peak_at', r.peak_at, N.TRANSITION.peak_at, { note: r.curve }))
      const shaped = (r.anticipation_pct > 3 || r.overshoot_pct > 2 || (r.dip_cm ?? 0) > 2 || (r.arc_pct ?? 0) > 12) ? 1 : 0
      checks.push(check('transition', tag + 'shaped', shaped, N.TRANSITION.shaped, { note: r.extra ?? (shaped ? 'an arc' : 'straight from pose to pose') }))
    }
    if (r.start_acc_dps2 !== undefined && t.kind === 'pose') checks.push(check('snap', tag + 'start_acc_dps2', r.start_acc_dps2, N.SNAP.start_acc_dps2))
  }
  // (a movement in parts: how long each took, for the record)
  for (const [a, b, name] of m.spans ?? []) {
    const [i, j] = [at(rec, track, a), at(rec, track, b)]
    if (i !== null && j !== null) measures.transitions[name] = { duration_s: round((j - i) * D.dt), curve: 'none' }
  }

  // ---- pose validity (not while a ragdoll: that is the physics')
  const vals = live.filter(([a, b]) => b - a > 1).map(([a, b]) => ({ w: b - a, v: M.validity(D, a, b) }))
  if (vals.length) {
    const tot = vals.reduce((t, x) => t + x.w, 0)
    const worst = vals.map((x) => x.v).sort((x, y) => y.limit_worst_deg - x.limit_worst_deg)[0], deep = vals.map((x) => x.v).sort((x, y) => y.intersect_max_cm - x.intersect_max_cm)[0]
    const v = {
      limit_frames_pct: round(vals.reduce((t, x) => t + x.w * x.v.limit_frames_pct, 0) / tot, 1), limit_worst_deg: worst.limit_worst_deg, limit_worst_joint: worst.limit_worst_joint,
      intersect_max_cm: deep.intersect_max_cm, intersect_what: deep.intersect_what, intersect_at: deep.intersect_at, intersect_frames_pct: round(vals.reduce((t, x) => t + x.w * x.v.intersect_frames_pct, 0) / tot, 1),
      arm_locked_pct: round(vals.reduce((t, x) => t + x.w * x.v.arm_locked_pct, 0) / tot, 1), head_yaw_max_deg: Math.max(...vals.map((x) => x.v.head_yaw_max_deg ?? 0)),
    }
    measures.pose = v
    checks.push(check('pose', 'limit_frames_pct', v.limit_frames_pct, N.POSE.limit_frames_pct, { note: v.limit_worst_joint }))
    checks.push(check('pose', 'limit_worst_deg', v.limit_worst_deg, N.POSE.limit_worst_deg, { note: v.limit_worst_joint }))
    checks.push(check('pose', 'intersect_max_cm', v.intersect_max_cm, N.POSE.intersect_max_cm, { note: v.intersect_what }))
    checks.push(check('pose', 'intersect_frames_pct', v.intersect_frames_pct, N.POSE.intersect_frames_pct, { note: v.intersect_what }))
    checks.push(check('pose', 'head_yaw_max_deg', v.head_yaw_max_deg, N.POSE.head_yaw_max_deg))
    // his hands: on what posing meant them for, and on what they hold (where the probe says)
    const hs = live.filter(([a, b]) => b - a > 1).map(([a, b]) => M.hands(D, a, b))
    const worstOf = (k) => { const x = hs.map((h) => h[k]).filter((x) => x !== null); return x.length ? Math.max(...x) : null }
    const hand = { hand_off_cm: worstOf('hand_off_cm'), prop_gap_cm: worstOf('prop_gap_cm'), hands_meant_pct: worstOf('hands_meant_pct'), hands_holding_pct: worstOf('hands_holding_pct') }
    Object.assign(v, hand)
    if (hand.hand_off_cm !== null) checks.push(check('pose', 'hand_off_cm', hand.hand_off_cm, N.POSE.hand_off_cm))
    if (hand.prop_gap_cm !== null) checks.push(check('pose', 'prop_gap_cm', hand.prop_gap_cm, N.POSE.prop_gap_cm))
  }

  // ---- punches: his and the men's near him, each under the mark it was thrown after; where
  // the movement is of his punches (`punches`), whether each counted and the fist was on the man
  const thrown = M.punches(rec.frames)
  if (thrown.length) {
    const marks = Object.entries(rec.marks).filter(([k]) => !/[=<>!]/.test(k)).sort((x, y) => x[1] - y[1])
    for (const p of thrown) p.mark = marks.filter(([, i]) => i <= p.from).pop()?.[0] ?? null
    measures.punches = thrown
    // a press made while he could not act on it (`follows`): was it thrown, and how long after
    // he was free (the frame after his last punch's last, or the mark `free`)
    for (const w of m.follows ?? []) {
      const [a, b] = [rec.marks[w.press], rec.marks[w.end]]  // (frames of the game, as a punch's `from`)
      const mine = thrown.filter((p) => p.who === 0)
      const p = mine.find((p) => p.move === w.move && p.from >= a && p.from <= b)
      const before = mine.filter((q) => p && q.from < p.from).pop()
      const free = w.free ? rec.marks[w.free] : before ? before.to + 1 : null
      const r = ((measures.follows ??= {})[w.name] = { thrown: p ? 1 : 0, pressed_before_free: free === null ? null : free - a, latency_s: p && free !== null ? round((Math.max(0, p.from - free) + 1) / 60, 3) : null })
      checks.push(check('response', `${w.name}: thrown`, r.thrown, N.POSE.counted))
      if (r.latency_s !== null) checks.push(check('response', `${w.name}: latency_s`, r.latency_s, N.RESPONSE.latency_s))
    }
    if (m.punches) {
      for (const p of thrown.filter((p) => p.who === 0)) {
        checks.push(check('pose', `${p.mark}: counted`, p.landed === 1 ? 1 : 0, N.POSE.counted, { note: p.d_m === null ? null : `${p.d_m} m apart` }))
        if (p.landed === 1) checks.push(check('pose', `${p.mark}: fist_gap_cm`, p.fist_gap_cm, N.POSE.fist_gap_cm, { note: `${p.d_m} m apart` }))
      }
    }
  }

  // ---- the follow camera
  if (m.camera !== false) {
    // (his height on the screen only while he is up: a ragdoll or a roll is seen end on)
    const c = M.framing(rec.frames, track, begin, end + 1)
    if (live.length) c.height_min = Math.min(...live.filter(([a, b]) => b - a > 1).map(([a, b]) => M.framing(rec.frames, track, a, b).height_min ?? 1))
    measures.camera = c
    for (const [k, band] of Object.entries(N.CAMERA)) checks.push(check('camera', k, c[k], band))
    // (F10) the two men of a fight together: the man he is squared up to, the one nearest him
    // over the movement (the onlookers and the referee stand off at the ring's edge)
    if (m.pair) {
      const at = new Map(track.frames.map((F) => [F.i, F.sim]))
      const apart = (t) => mean(t.frames.filter((F) => at.has(F.i)).map((F) => Math.hypot(F.sim.x - at.get(F.i).x, F.sim.z - at.get(F.i).z)))
      const other = M.npcTracks(rec.frames).filter((t) => t.frames.length > 30).sort((x, y) => apart(x) - apart(y))[0]
      if (other) {
        const p = (measures.pair = M.pairFraming(rec.frames, track, other, begin, end + 1))
        for (const [k, band] of Object.entries(N.PAIR)) checks.push(check('camera', k, p[k], band))
      }
    }
  }

  // ---- the others: people on foot, drivers, horses, by the same measures
  if (m.others || m.horses) {
    const o = (measures.others = {})
    if (m.others === 'walkers' || m.others === 'fighters') {
      o.people = []
      for (const t of M.npcTracks(rec.frames)) {
        if (t.frames.length < 90) continue
        const d = M.derive(t)
        const walking = t.frames.filter((F) => F.sim.speed > 0.5).length > 0.8 * t.frames.length
        const e = { id: t.id }
        if (m.others === 'walkers' && walking) {
          const sub = []
          e.feet = feetChecks(d, 0, d.n, 'steady', sub, 'others', `person ${t.id} `)
          e.gait = gaitChecks(d, 0, d.n, mean(t.frames.map((F) => F.sim.speed)) > 2.4 ? 'run' : 'walk', sub, 'others', `person ${t.id} `)
          checks.push(...sub)
        }
        const v = M.validity(d), dyn = M.dynamics(d)
        e.pose = { limit_worst_deg: v.limit_worst_deg, limit_worst_joint: v.limit_worst_joint, intersect_max_cm: v.intersect_max_cm, intersect_what: v.intersect_what, intersect_at: v.intersect_at }
        e.dynamics = { ang_vel_peak_dps: dyn.ang_vel_peak_dps, snaps: dyn.snaps, joint: dyn.ang_vel_peak_joint }
        const down = t.frames.some((F) => F.sim.flags & 3)
        if (!down) {
          checks.push(check('others', `person ${t.id} limit_worst_deg`, v.limit_worst_deg, N.POSE.limit_worst_deg, { note: v.limit_worst_joint }))
          checks.push(check('others', `person ${t.id} intersect_max_cm`, v.intersect_max_cm, N.POSE.intersect_max_cm, { note: v.intersect_what }))
        }
        if (m.others === 'walkers') checks.push(check('others', `person ${t.id} snaps`, dyn.snaps, N.SNAP.snaps, { note: dyn.ang_vel_peak_joint }))
        o.people.push(e)
      }
    }
    if (m.others === 'drivers') {
      o.drivers = []
      for (const t of M.driverTracks(rec.frames)) {
        if (t.frames.length < 60) continue
        const d = M.derive(t), v = M.validity(d), dyn = M.dynamics(d), hand = M.hands(d)
        o.drivers.push({ id: t.id, limit_worst_deg: v.limit_worst_deg, limit_worst_joint: v.limit_worst_joint, intersect_max_cm: v.intersect_max_cm, intersect_what: v.intersect_what, snaps: dyn.snaps, hand_off_cm: hand.hand_off_cm, prop_gap_cm: hand.prop_gap_cm })
        if (hand.hand_off_cm !== null) checks.push(check('others', `driver ${t.id} hand_off_cm`, hand.hand_off_cm, N.POSE.hand_off_cm))
        if (hand.prop_gap_cm !== null) checks.push(check('others', `driver ${t.id} prop_gap_cm`, hand.prop_gap_cm, N.POSE.prop_gap_cm))
        checks.push(check('others', `driver ${t.id} limit_worst_deg`, v.limit_worst_deg, N.POSE.limit_worst_deg, { note: v.limit_worst_joint }))
        checks.push(check('others', `driver ${t.id} intersect_max_cm`, v.intersect_max_cm, N.POSE.intersect_max_cm, { note: v.intersect_what }))
        checks.push(check('others', `driver ${t.id} snaps`, dyn.snaps, N.SNAP.snaps))
      }
    }
    if (m.horses || m.others === 'drivers') {
      o.horses = []
      for (const t of M.horseTracks(rec.frames)) {
        if (t.frames.length < 60) continue
        const h = M.hooves(t)
        o.horses.push({ id: t.id, ...h })
        if (h.steps > 2) checks.push(check('others', `horse ${t.id} hoof_slide_cm_per_step`, h.hoof_slide_cm_per_step, N.HORSE.hoof_slide_cm_per_step))
        checks.push(check('others', `horse ${t.id} hoof_sink_cm`, h.hoof_sink_cm, N.HORSE.hoof_sink_cm))
      }
    }
    // (loose horses and dogs near him: their feet by the same measure, for the record)
    const animals = M.animalTracks(rec.frames).filter((t) => t.frames.length >= 60)
    if (animals.length) o.animals = animals.map((t) => ({ kind: t.kind, id: t.id, ...M.hooves(t) }))
  }

  // what the game's own counters said, where the build has them
  const last = state[end] ?? {}
  measures.game = { blends: last.blends ?? null, blend_held: last.blend_held ?? null }
  for (const c of checks) { c.good = finite(c.good); c.bad = finite(c.bad) }
  return { id: m.id, title: m.title, batch: m.batch, frames: n, timeouts: rec.timeouts, measures, checks: checks.filter((c) => c.score !== null), score: summary(checks) }
}

// The mean score by category, and of the categories.
export function summary(checks) {
  const by = {}
  for (const [cat] of N.CATEGORIES) {
    const s = checks.filter((c) => c.cat === cat && c.score !== null).map((c) => c.score)
    if (s.length) by[cat] = Math.round(mean(s))
  }
  const v = Object.values(by)
  return { ...by, overall: v.length ? Math.round(mean(v)) : null }
}

// The headline scores of a run: each category's mean over the movements that have it, and the
// mean of those.
export function headline(results) {
  const by = {}
  for (const [cat] of N.CATEGORIES) {
    const s = results.map((r) => r.score?.[cat]).filter((x) => x !== undefined && x !== null)
    if (s.length) by[cat] = Math.round(mean(s))
  }
  const v = Object.values(by)
  return { ...by, overall: v.length ? Math.round(mean(v)) : null }
}
