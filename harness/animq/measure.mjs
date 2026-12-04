// The measuring maths of the movement-quality harness (harness/docs/animq.md): a recorded
// track of a figure (what the game's probe gives every frame, `core/src/render/animq.rs`) to
// numbers. Pure functions of their input, so that `measure.test.mjs` can check each against a
// motion made by hand. Nothing here knows what is good: the bands are in `norms.mjs`.
import { add, sub, mul, dot, cross, len, norm, angle, rot, qmul, qinv, qangle, wrap, unwrap, mean, max, min, range, rms, quantile, corr, diff, round, hdist, segSeg, ptSeg, hull, outsideHull, DEG } from './vec.mjs'

// ---------------------------------------------------------------- decoding

// "root:3 root_q:4 ..." to [{ name, at, n }]
export function parseLayout(text) {
  let at = 0
  return text.trim().split(/\s+/).map((f) => { const [name, n] = f.split(':'); const e = { name, at, n: Number(n) }; at += e.n; return e })
}
export const layoutLen = (layout) => layout.reduce((s, f) => s + f.n, 0)

const SIDES = ['l', 'r']
const POINTS = ['pelvis', 'chest', 'neck', ...SIDES.flatMap((s) => ['shoulder', 'elbow', 'wrist', 'hip', 'knee', 'ankle', 'heel', 'ball', 'toe'].map((p) => `${p}_${s}`))]

// One figure of one frame: `nums` from `at`, as `layout` names them. Gives the root, the joints
// in the root's space (`L`) and in the world (`P`), the turns in the root's space (`q`) and in
// the world (`Q`), and the walkable surface under the soles.
export function decodeFigure(layout, nums, at = 0) {
  const get = (name) => { const f = layout.find((f) => f.name === name); return f ? nums.slice(at + f.at, at + f.at + f.n) : null }
  const root = get('root'), rootQ = get('root_q'), scale = get('scale')[0]
  const L = {}, P = {}
  for (const name of POINTS) { const p = get(name); if (p) { L[name] = p; P[name] = add(root, rot(rootQ, mul(p, scale))) } }
  const q = { pelvis: get('pelvis_q'), chest: get('chest_q'), head: get('head_q') }
  const Q = { pelvis: qmul(rootQ, q.pelvis), chest: qmul(rootQ, q.chest), head: qmul(rootQ, q.head) }
  const fwd = rot(rootQ, [0, 0, 1])
  const g = get('ground')
  // the hands (a build before the probe gave them: none): where posing meant each to be and
  // how strongly, and where the thing each holds is drawn, in the root's space as `L` is
  const gw = get('goal_w'), hd = get('held')
  const hands = gw && hd ? { goal: { l: get('goal_l'), r: get('goal_r') }, w: { l: gw[0], r: gw[1] }, held: { l: hd[0] > 0.5 ? get('held_l') : null, r: hd[1] > 0.5 ? get('held_r') : null } } : null
  return { root, rootQ, scale, yaw: Math.atan2(fwd[0], fwd[2]), L, P, q, Q, ground: { heel_l: g[0], ball_l: g[1], heel_r: g[2], ball_r: g[3] }, shown: get('shown')[0] > 0.5, hands }
}

// The harness's frames (`page.mjs`: each `{ i, keys, aq, s }`) to a track of the player, of one
// of the people near him (`who`: an id) or of a driver: `{ dt, frames: [{ sim, ...figure }] }`.
export function playerTrack(frames) {
  const out = []
  let layout = null
  for (const f of frames) {
    if (!f.aq || !f.aq.p) continue
    layout ??= parseLayout(f.aq.layout)
    const p = f.aq.p
    const fig = decodeFigure(layout, p, 7)
    out.push({ i: f.i, sim: { x: p[0], y: p[1], z: p[2], heading: p[3], speed: p[4], phase: p[5], vy: p[6] }, ...fig })
  }
  return { dt: frames.find((f) => f.aq)?.aq.dt ?? 1 / 60, frames: out }
}
export function npcTracks(frames) {
  const by = new Map()
  let layout = null
  for (const f of frames) {
    if (!f.aq || !f.aq.n) continue
    layout ??= parseLayout(f.aq.layout)
    for (const n of f.aq.n) {
      const fig = decodeFigure(layout, n, 8)
      const rec = { i: f.i, sim: { x: n[1], y: n[2], z: n[3], heading: n[4], speed: n[5], phase: n[6], flags: n[7] }, ...fig }
      if (!by.has(n[0])) by.set(n[0], [])
      by.get(n[0]).push(rec)
    }
  }
  const dt = frames.find((f) => f.aq)?.aq.dt ?? 1 / 60
  return [...by.entries()].map(([id, fr]) => ({ id, dt, frames: fr }))
}
export function driverTracks(frames) {
  const by = new Map()
  let layout = null
  for (const f of frames) {
    if (!f.aq || !f.aq.d) continue
    layout ??= parseLayout(f.aq.layout)
    for (const d of f.aq.d) {
      const rec = { i: f.i, sim: { x: d[1], y: 0, z: d[2], heading: 0, speed: d[3], phase: 0 }, ...decodeFigure(layout, d, 4) }
      if (!by.has(d[0])) by.set(d[0], [])
      by.get(d[0]).push(rec)
    }
  }
  const dt = frames.find((f) => f.aq)?.aq.dt ?? 1 / 60
  return [...by.entries()].map(([id, fr]) => ({ id, dt, frames: fr }))
}
// horses in the shafts: by trap, each frame `{ speed, hooves: [{ p, ground }] }`
export function horseTracks(frames) {
  const by = new Map()
  for (const f of frames) {
    if (!f.aq || !f.aq.h) continue
    for (const h of f.aq.h) {
      const hooves = [0, 1, 2, 3].map((k) => ({ p: h.slice(4 + k * 4, 7 + k * 4), ground: h[7 + k * 4] }))
      if (!by.has(h[0])) by.set(h[0], [])
      by.get(h[0]).push({ i: f.i, x: h[1], z: h[2], speed: h[3], hooves })
    }
  }
  const dt = frames.find((f) => f.aq)?.aq.dt ?? 1 / 60
  return [...by.entries()].map(([id, fr]) => ({ id, dt, frames: fr }))
}

// loose horses and dogs (`aq.a`): by kind and id, each frame as a horse in the shafts' is
// (`{ x, z, speed, hooves: [{ p, ground }] }`, the speed from how far its root went)
export const ANIMALS = { 1: 'horse', 2: 'coursing dog', 3: 'stray', 4: 'guard dog' }
export function animalTracks(frames) {
  const by = new Map()
  const dt = frames.find((f) => f.aq)?.aq.dt ?? 1 / 60
  for (const f of frames) {
    if (!f.aq || !f.aq.a) continue
    for (const a of f.aq.a) {
      const key = `${a[0]}:${a[1]}`
      const hooves = [0, 1, 2, 3].map((k) => ({ p: a.slice(4 + k * 4, 7 + k * 4), ground: a[7 + k * 4] }))
      if (!by.has(key)) by.set(key, { kind: ANIMALS[a[0]] ?? String(a[0]), id: a[1], dt, frames: [] })
      const fr = by.get(key).frames, was = fr[fr.length - 1]
      fr.push({ i: f.i, x: a[2], z: a[3], speed: was && f.i > was.i ? Math.hypot(a[2] - was.x, a[3] - was.z) / ((f.i - was.i) * dt) : 0, hooves })
    }
  }
  return [...by.values()]
}

// ---------------------------------------------------------------- one frame's derived numbers

/// A sole point this near the surface is on it (metres).
export const CONTACT = 0.03

// Which feet are down, per frame. A foot is down when its sole is on the surface and it is not
// swinging through: travelling, a foot going forward against the hips (faster than a seventh
// of his speed) is in its swing however low it skims (a person's toe clears the ground by
// little more than a centimetre); one that is low and going back against the hips, or still
// against them (dragged), is carrying him, and whatever it moves over the ground is a slide.
function feetDown(D) {
  const down = { l: [], r: [] }
  for (let i = 0; i < D.n; i++) {
    const a = Math.max(0, i - 1), b = Math.min(D.n - 1, i + 1), span = Math.max(1, b - a) * D.dt
    const v = [(D.fr[b].root[0] - D.fr[a].root[0]) / span, 0, (D.fr[b].root[2] - D.fr[a].root[2]) / span], speed = Math.hypot(v[0], v[2])
    for (const s of SIDES) {
      let on = D.soles[i][s].low < CONTACT
      if (on && speed > 0.3) {
        // (by the frame before or the frame after, whichever has it going back: so that the
        // first and last frames of a stance, next to a swing, are still the stance's)
        const dir = mul(v, 1 / speed)
        const along = (k) => dot(sub(D.fr[k].P[`ankle_${s}`], D.fr[k].P.pelvis), dir)
        const rel = Math.min(i > a ? (along(i) - along(a)) / D.dt : Infinity, b > i ? (along(b) - along(i)) / D.dt : Infinity)
        on = rel < 0.15 * speed + 0.1
      }
      down[s].push(on)
    }
  }
  return down
}

// Heights of the sole points above what he stands on. The surface is the walkable ground under
// each point, or, where the simulation has him stood on something higher (a wall, a step, a
// vehicle), the height it has him at.
function soles(F) {
  const g = F.ground
  const on = F.sim.y > Math.max(g.heel_l, g.ball_l, g.heel_r, g.ball_r) + 0.06 ? F.sim.y : null
  const out = {}
  for (const s of SIDES) {
    const heel = F.P[`heel_${s}`][1] - (on ?? g[`heel_${s}`])
    const ball = F.P[`ball_${s}`][1] - (on ?? g[`ball_${s}`])
    const toe = F.P[`toe_${s}`][1] - (on ?? g[`ball_${s}`])
    out[s] = { heel, ball, toe, low: Math.min(heel, ball, toe) }
  }
  return out
}

// The sagittal angle of a direction given in a frame whose +z is ahead and -y down the limb at
// rest: forward of hanging straight down is positive (radians).
const sag = (d) => Math.atan2(d[2], -d[1])

// Joint angles of a frame, degrees. Knee and elbow: how far bent, 0 straight (which way is not
// known from the points alone: a knee bent the wrong way reads as bent). Hip and shoulder: the limb's direction in the pelvis's and the
// chest's frame, forward positive (`flex`) and out to its own side positive (`abd`). Trunk: the
// chest in the pelvis's frame; neck: the head in the chest's (`pitch` forward positive, `yaw`
// left positive, `roll`).
export function jointAngles(F) {
  const a = {}
  const inv = { pelvis: qinv(F.q.pelvis), chest: qinv(F.q.chest) }
  SIDES.forEach((s, k) => {
    const side = k === 0 ? 1 : -1
    const thigh = norm(sub(F.L[`knee_${s}`], F.L[`hip_${s}`])), shin = norm(sub(F.L[`ankle_${s}`], F.L[`knee_${s}`]))
    const upper = norm(sub(F.L[`elbow_${s}`], F.L[`shoulder_${s}`])), fore = norm(sub(F.L[`wrist_${s}`], F.L[`elbow_${s}`]))
    a[`knee_${s}`] = angle(thigh, shin) * DEG
    a[`elbow_${s}`] = angle(upper, fore) * DEG
    const th = rot(inv.pelvis, thigh), ua = rot(inv.chest, upper)
    a[`hip_flex_${s}`] = sag(th) * DEG
    a[`hip_abd_${s}`] = Math.asin(Math.max(-1, Math.min(1, th[0] * side))) * DEG
    a[`shoulder_flex_${s}`] = sag(ua) * DEG
    a[`shoulder_abd_${s}`] = Math.asin(Math.max(-1, Math.min(1, ua[0] * side))) * DEG
    a[`shoulder_elev_${s}`] = angle(ua, [0, -1, 0]) * DEG
    // the foot's pitch in the world: toes up positive
    const foot = sub(F.P[`toe_${s}`], F.P[`heel_${s}`])
    a[`foot_pitch_${s}`] = Math.atan2(foot[1], Math.hypot(foot[0], foot[2])) * DEG
  })
  const rel = (q) => { const up = rot(q, [0, 1, 0]), f = rot(q, [0, 0, 1]); return { pitch: Math.atan2(up[2], up[1]) * DEG, roll: Math.atan2(up[0], up[1]) * DEG, yaw: Math.atan2(f[0], f[2]) * DEG } }
  const trunk = rel(qmul(inv.pelvis, F.q.chest)), neck = rel(qmul(inv.chest, F.q.head)), pelvis = rel(F.q.pelvis)
  Object.assign(a, { trunk_pitch: trunk.pitch, trunk_roll: trunk.roll, trunk_yaw: trunk.yaw, neck_pitch: neck.pitch, neck_roll: neck.roll, neck_yaw: neck.yaw, pelvis_pitch: pelvis.pitch, pelvis_roll: pelvis.roll, pelvis_yaw: pelvis.yaw })
  return a
}

// The body's segments as directions in the root's space, for how fast each turns and how far
// one pose is from another.
const SEGMENTS = [['thigh_l', 'hip_l', 'knee_l'], ['shin_l', 'knee_l', 'ankle_l'], ['thigh_r', 'hip_r', 'knee_r'], ['shin_r', 'knee_r', 'ankle_r'], ['upper_l', 'shoulder_l', 'elbow_l'], ['fore_l', 'elbow_l', 'wrist_l'], ['upper_r', 'shoulder_r', 'elbow_r'], ['fore_r', 'elbow_r', 'wrist_r'], ['trunk', 'pelvis', 'chest']]
export const SEGMENT_NAMES = [...SEGMENTS.map((s) => s[0]), 'head']
export function segmentDirs(F) {
  const d = {}
  for (const [name, a, b] of SEGMENTS) d[name] = norm(sub(F.L[b], F.L[a]))
  d.head = rot(F.q.head, [0, 0, 1])
  return d
}

// An estimate of the centre of mass from the segments' middles (Winter's segment masses,
// rounded: norms.mjs, `com_model`).
const MASS = [['pelvis', 'chest', 0.497], ['neck', 'neck', 0.081], ['shoulder_l', 'elbow_l', 0.028], ['shoulder_r', 'elbow_r', 0.028], ['elbow_l', 'wrist_l', 0.022], ['elbow_r', 'wrist_r', 0.022], ['hip_l', 'knee_l', 0.1], ['hip_r', 'knee_r', 0.1], ['knee_l', 'ankle_l', 0.0465], ['knee_r', 'ankle_r', 0.0465], ['heel_l', 'toe_l', 0.0145], ['heel_r', 'toe_r', 0.0145]]
export function centreOfMass(F) {
  let c = [0, 0, 0], m = 0
  for (const [a, b, w] of MASS) {
    let p = mul(add(F.P[a], F.P[b]), 0.5)
    if (a === 'neck') p = add(p, rot(F.Q.head, [0, 0.1 * F.scale, 0]))
    c = add(c, mul(p, w)); m += w
  }
  return mul(c, 1 / m)
}

// Everything the measures need of a track, worked out once: per frame the soles' heights, which
// feet are down, the joint angles, the segments' directions, the centre of mass.
export function derive(track) {
  const fr = track.frames
  const D = { dt: track.dt, n: fr.length, fr, soles: fr.map(soles), ang: fr.map(jointAngles), dirs: fr.map(segmentDirs), com: fr.map(centreOfMass) }
  D.down = feetDown(D)
  D.pelvisH = fr.map((F, i) => F.P.pelvis[1] - (F.sim.y > Math.max(...Object.values(F.ground)) + 0.06 ? F.sim.y : mean(Object.values(F.ground))))
  D.yaw = unwrap(fr.map((F) => F.yaw))
  D.simYaw = unwrap(fr.map((F) => F.sim.heading))
  return D
}

// ---------------------------------------------------------------- foot contact

// The stances of one foot in frames [a, b): runs of frames it is down, each `{ from, to }`
// (`to` exclusive), with those cut off by the window's ends marked `whole: false`.
export function stances(down, a, b) {
  const out = []
  let start = null
  for (let i = a; i < b; i++) {
    if (down[i] && start === null) start = i
    if ((!down[i] || i === b - 1) && start !== null) {
      const to = down[i] ? i + 1 : i
      out.push({ from: start, to, whole: start > a && to < b })
      start = null
    }
  }
  return out
}

// How far the foot's point of contact moves over the ground from one frame to the next while
// it is down in both: the heel's if the heel is the lower, else the ball's (metres).
function slideStep(D, s, i) {
  const pt = D.soles[i][s].heel <= D.soles[i][s].ball ? `heel_${s}` : `ball_${s}`
  return hdist(D.fr[i + 1].P[pt], D.fr[i].P[pt])
}

// Foot contact over frames [a, b): sliding while down, the soles through or off the ground,
// and how the time divides into stance, swing, both feet down and neither.
export function footContact(D, a = 0, b = D.n) {
  const slides = [], rates = []
  let slid = 0, downFrames = 0
  for (const s of SIDES) {
    for (const st of stances(D.down[s], a, b)) {
      let d = 0
      for (let i = st.from; i < st.to - 1; i++) d += slideStep(D, s, i)
      slid += d; downFrames += st.to - st.from
      if (st.whole) slides.push(d)
      if (st.to - st.from > 1) rates.push(d / ((st.to - st.from - 1) * D.dt))
    }
  }
  const travelled = pathLength(D.fr.slice(a, b).map((F) => F.root))
  const idx = [...Array(Math.max(0, b - a)).keys()].map((k) => a + k)
  const lows = idx.map((i) => Math.min(D.soles[i].l.low, D.soles[i].r.low))
  const deepest = idx.map((i) => Math.min(D.soles[i].l.heel, D.soles[i].l.ball, D.soles[i].l.toe, D.soles[i].r.heel, D.soles[i].r.ball, D.soles[i].r.toe))
  const both = idx.filter((i) => D.down.l[i] && D.down.r[i]).length, none = idx.filter((i) => !D.down.l[i] && !D.down.r[i]).length
  const whole = SIDES.flatMap((s) => stances(D.down[s], a, b).filter((st) => st.whole).map((st) => (st.to - st.from) * D.dt))
  return {
    // per stance that begins and ends inside the window, centimetres
    slide_cm_per_step: round(mean(slides) === null ? null : mean(slides) * 100),
    slide_cm_per_step_max: round(max(slides) === null ? null : max(slides) * 100),
    // the planted foot's speed over the ground, cm/s, and all the sliding in the window, cm
    slide_cm_per_s: round(mean(rates) === null ? null : mean(rates) * 100),
    slide_total_cm: round(slid * 100),
    // sliding as a share of the distance the body went (0: feet locked; 100: skating on the spot)
    slide_pct: travelled > 0.05 && downFrames ? round(100 * slid / (travelled * downFrames / Math.max(1, b - a))) : null,
    penetration_cm: round(Math.max(0, -min(deepest)) * 100),
    // the lower sole's height: its median (stood, 0), the nearest it comes to the ground (a
    // tenth of the frames are nearer: over 0, he never quite reaches it) and the furthest off
    float_cm: round(quantile(lows, 0.5) * 100),
    reach_cm: round(quantile(lows, 0.1) * 100),
    float_max_cm: round(max(lows) * 100),
    double_support_pct: round(100 * both / Math.max(1, idx.length), 1),
    flight_pct: round(100 * none / Math.max(1, idx.length), 1),
    stance_s: round(mean(whole), 3),
    steps: slides.length,
  }
}

export function pathLength(pts) {
  let d = 0
  for (let i = 1; i < pts.length; i++) d += hdist(pts[i], pts[i - 1])
  return d
}

// ---------------------------------------------------------------- gait

// A steady walk or run over frames [a, b): cadence, stride and step length, the share of the
// stride each foot is down, the arms against the legs, the joints' ranges, the pelvis.
export function gait(D, a = 0, b = D.n) {
  const span = (b - a - 1) * D.dt
  const dist = pathLength(D.fr.slice(a, b).map((F) => F.root))
  const speed = span > 0 ? dist / span : 0
  // a step begins when a foot comes down
  const onsets = SIDES.flatMap((s) => stances(D.down[s], a, b).filter((st) => st.from > a).map((st) => ({ s, i: st.from }))).sort((x, y) => x.i - y.i)
  const gaps = onsets.slice(1).map((o, k) => (o.i - onsets[k].i) * D.dt).filter((g) => g > 0.08)
  const stepS = mean(gaps)
  const cadence = stepS ? 60 / stepS : null
  const duty = SIDES.map((s) => { const st = stances(D.down[s], a, b); const on = st.reduce((n, x) => n + x.to - x.from, 0); return on / Math.max(1, b - a) })
  const col = (k) => D.ang.slice(a, b).map((x) => x[k])
  const pel = D.pelvisH.slice(a, b)
  // the pelvis's sway: across the line of travel
  const dir = norm(sub(D.fr[b - 1].root, D.fr[a].root)), across = [dir[2], 0, -dir[0]]
  const sway = D.fr.slice(a, b).map((F) => dot(sub(F.P.pelvis, F.root), across))
  const fc = footContact(D, a, b)
  const armLeg = SIDES.map((s) => corr(col(`shoulder_flex_${s}`), col(`hip_flex_${s}`))).filter((x) => x !== null)
  const stanceKnee = SIDES.flatMap((s) => D.ang.slice(a, b).map((x, k) => (D.down[s][a + k] ? x[`knee_${s}`] : null)).filter((x) => x !== null))
  return {
    speed: round(speed),
    cadence_spm: round(cadence, 1),
    step_m: round(stepS ? speed * stepS : null),
    stride_m: round(stepS ? speed * stepS * 2 : null),
    duty_pct: round(100 * mean(duty), 1),
    double_support_pct: fc.double_support_pct,
    flight_pct: fc.flight_pct,
    arm_swing_deg: round(mean(SIDES.map((s) => range(col(`shoulder_flex_${s}`)))), 1),
    arm_leg_corr: round(mean(armLeg)),
    elbow_mean_deg: round(mean(SIDES.map((s) => mean(col(`elbow_${s}`)))), 1),
    elbow_range_deg: round(mean(SIDES.map((s) => range(col(`elbow_${s}`)))), 1),
    knee_swing_max_deg: round(mean(SIDES.map((s) => max(col(`knee_${s}`)))), 1),
    knee_stance_max_deg: round(quantile(stanceKnee, 0.95), 1),
    knee_min_deg: round(min(SIDES.map((s) => min(col(`knee_${s}`)))), 1),
    hip_range_deg: round(mean(SIDES.map((s) => range(col(`hip_flex_${s}`)))), 1),
    pelvis_bob_cm: round(range(pel) * 100),
    pelvis_sway_cm: round(range(sway) * 100),
    pelvis_rotation_deg: round(range(col('pelvis_yaw')) / 2, 1),
    pelvis_list_deg: round(range(col('pelvis_roll')) / 2, 1),
    trunk_lean_deg: round(mean(D.fr.slice(a, b).map((F) => lean(F).fwd)), 1),
    head_yaw_abs_deg: round(mean(col('neck_yaw').map(Math.abs)), 1),
    foot_strike_deg: round(mean(SIDES.flatMap((s) => stances(D.down[s], a, b).filter((st) => st.from > a).map((st) => D.ang[st.from][`foot_pitch_${s}`]))), 1),
  }
}

// The trunk's lean in the world, degrees: forward of upright (toward where the root faces)
// and to his left.
export function lean(F) {
  const v = sub(F.P.chest, F.P.pelvis)
  const f = [Math.sin(F.yaw), 0, Math.cos(F.yaw)], l = [Math.cos(F.yaw), 0, -Math.sin(F.yaw)]
  return { fwd: Math.atan2(dot(v, f), v[1]) * DEG, left: Math.atan2(dot(v, l), v[1]) * DEG }
}

// ---------------------------------------------------------------- root and body

// The drawn root against the simulation over [a, b): how far behind it is drawn (cm, along the
// ground) and how far its heading is off (degrees); and balance: how far the centre of mass is
// outside the feet that are down, while he is not travelling.
export function body(D, a = 0, b = D.n) {
  const idx = [...Array(Math.max(0, b - a)).keys()].map((k) => a + k)
  const lag = idx.map((i) => Math.hypot(D.fr[i].root[0] - D.fr[i].sim.x, D.fr[i].root[2] - D.fr[i].sim.z) * 100)
  const yawLag = idx.map((i) => Math.abs(wrap(D.fr[i].yaw - D.fr[i].sim.heading)) * DEG)
  const out = []
  for (const i of idx) {
    if (D.fr[i].sim.speed > 0.3) continue
    const pts = []
    for (const s of SIDES) {
      if (D.soles[i][s].low > 0.06) continue
      const heel = D.fr[i].P[`heel_${s}`], toe = D.fr[i].P[`toe_${s}`]
      const along = norm([toe[0] - heel[0], 0, toe[2] - heel[2]]), side = [along[2] * 0.045, 0, -along[0] * 0.045]
      for (const p of [heel, toe]) for (const k of [-1, 1]) pts.push([p[0] + k * side[0], p[2] + k * side[2]])
    }
    if (pts.length) out.push(outsideHull(hull(pts), [D.com[i][0], D.com[i][2]]) * 100)
  }
  const leans = idx.map((i) => lean(D.fr[i]))
  return {
    root_lag_cm: round(mean(lag)), root_lag_max_cm: round(max(lag)),
    heading_lag_deg: round(mean(yawLag), 1), heading_lag_max_deg: round(max(yawLag), 1),
    com_out_cm: round(mean(out)), com_out_max_cm: round(max(out)),
    lean_fwd_max_deg: round(max(leans.map((l) => l.fwd)), 1), lean_fwd_min_deg: round(min(leans.map((l) => l.fwd)), 1),
    lean_side_max_deg: round(max(leans.map((l) => Math.abs(l.left))), 1),
  }
}

// The lean into a turn over [a, b): the sideways lean a body needs to balance the turn it is
// making (atan(v * yaw rate / g)) against the lean drawn, both signed to the left, as the mean
// of each over the frames where the turn needs more than 2 degrees.
export function turnLean(D, a = 0, b = D.n) {
  const need = [], have = []
  for (let i = Math.max(a, 1); i < b; i++) {
    const v = hdist(D.fr[i].root, D.fr[i - 1].root) / D.dt, w = (D.yaw[i] - D.yaw[i - 1]) / D.dt
    const want = Math.atan(v * w / 9.81) * DEG
    if (Math.abs(want) > 2) { need.push(Math.abs(want)); have.push(lean(D.fr[i]).left * Math.sign(want)) }
  }
  return { turn_lean_needed_deg: round(mean(need), 1), turn_lean_drawn_deg: round(mean(have), 1), turn_frames: need.length }
}

// ---------------------------------------------------------------- dynamics

/// A turn of this much in one frame at 60 a second is a snap (the project's snap measure).
export const SNAP_DEG = 25

// How fast each segment turns in the root's space over [a, b), degrees a second, and the root
// itself; the rate of change of that (acceleration) and of that again (jerk).
export function dynamics(D, a = 0, b = D.n) {
  const per = {}
  let snaps = 0
  const all = [], acc = [], jerk = []
  for (const name of SEGMENT_NAMES) {
    const w = []
    for (let i = a + 1; i < b; i++) w.push(angle(D.dirs[i][name], D.dirs[i - 1][name]) * DEG / D.dt)
    const al = diff(w, D.dt), j = diff(al, D.dt)
    per[name] = { peak: round(max(w), 0), p95: round(quantile(w, 0.95), 0), accel_peak: round(max(al.map(Math.abs)), 0) }
    snaps += w.filter((x) => x / 60 >= SNAP_DEG).length
    all.push(...w); acc.push(...al.map(Math.abs)); jerk.push(...j)
  }
  const rootW = []
  for (let i = a + 1; i < b; i++) rootW.push(Math.abs(D.yaw[i] - D.yaw[i - 1]) * DEG / D.dt)
  snaps += rootW.filter((x) => x / 60 >= SNAP_DEG).length
  const worst = Object.entries(per).sort((x, y) => (y[1].peak ?? 0) - (x[1].peak ?? 0))[0]
  return {
    ang_vel_peak_dps: round(max(all), 0), ang_vel_p95_dps: round(quantile(all, 0.95), 0), ang_vel_peak_joint: worst ? worst[0] : null,
    ang_acc_peak_dps2: round(max(acc), 0), ang_acc_p95_dps2: round(quantile(acc, 0.95), 0),
    jerk_rms_dps3: round(rms(jerk), 0),
    root_turn_peak_dps: round(max(rootW), 0),
    snaps, frames: Math.max(0, b - a - 1),
    knee_vel_peak_dps: round(Math.max(per.shin_l.peak ?? 0, per.shin_r.peak ?? 0), 0),
    arm_vel_peak_dps: round(Math.max(per.upper_l.peak ?? 0, per.upper_r.peak ?? 0, per.fore_l.peak ?? 0, per.fore_r.peak ?? 0), 0),
    per,
  }
}

// How far one frame's pose is from another's: the root-mean-square of the angles between the
// segments' directions (degrees), with the pelvis's height counted at a degree a centimetre.
export function poseDistance(D, i, j) {
  const a = SEGMENT_NAMES.map((n) => angle(D.dirs[i][n], D.dirs[j][n]) * DEG)
  a.push((D.pelvisH[i] - D.pelvisH[j]) * 100)
  return rms(a)
}

// A pose as one vector, for progress along the straight line from one pose to another.
function poseVector(D, i) {
  return [...SEGMENT_NAMES.flatMap((n) => D.dirs[i][n]), D.pelvisH[i] * 2]
}

// ---------------------------------------------------------------- transitions

// The shape of a change of one number over time: `s` the progress per frame (0 at the start,
// 1 at the end), from the frame of the input. Returns when it first moved, when it was half
// and nine tenths of the way, when it settled, how far it went the wrong way first
// (anticipation) and past the end (overshoot), where in the move its speed peaked (0 at once:
// a spring or an exponential approach; 0.5: an ease in and out) and how fast it set off and
// arrived against that peak (1: a plain straight-line lerp starts and stops at full speed).
export function shape(s, dt) {
  const n = s.length
  const first = (f) => { const i = s.findIndex(f); return i < 0 ? null : i }
  const moved = first((x) => Math.abs(x) > 0.02)
  const t10 = first((x) => x >= 0.1), t50 = first((x) => x >= 0.5), t90 = first((x) => x >= 0.9)
  let settle = null
  for (let i = n - 1; i >= 0; i--) if (Math.abs(s[i] - 1) > 0.05) { settle = i + 1 < n ? i + 1 : null; break }
  if (settle === null && n && Math.abs(s[n - 1] - 1) <= 0.05 && s.every((x) => Math.abs(x - 1) <= 0.05)) settle = 0
  const v = diff(s, dt)
  const lo = t10 ?? 0, hi = t90 ?? n - 1
  let peak = 0, peakAt = lo
  for (let i = Math.max(0, lo - 1); i < Math.min(v.length, hi + 1); i++) if (v[i] > peak) { peak = v[i]; peakAt = i }
  const before = t90 === null ? s : s.slice(0, t90 + 1)
  const anticipation = Math.max(0, -min(before))
  const overshoot = Math.max(0, max(s) - 1)
  const startV = moved !== null && moved > 0 ? v[moved - 1] : v[0]
  const endV = t90 !== null && settle !== null && settle > 0 && settle - 1 < v.length ? Math.abs(v[Math.max(0, settle - 1)]) : null
  const kind = t90 === null ? 'unfinished' : anticipation > 0.03 && overshoot > 0.02 ? 'anticipation and follow-through' : anticipation > 0.03 ? 'anticipation' : overshoot > 0.02 ? 'overshoot and settle' : null
  // (a move that goes from a tenth of the way to nine tenths in one frame, as a strike whose
  // end pose is next to where it started does, peaked at once: front-loaded, not 'none')
  const peakFrac = hi > lo ? (peakAt - lo) / (hi - lo) : t90 !== null && peak > 0 ? 0 : null
  const curve = peak <= 0 || peakFrac === null ? 'none' : (startV ?? 0) / peak > 0.8 && hi - lo > 3 ? 'plain lerp' : peakFrac < 0.2 ? 'front-loaded (spring or exponential)' : peakFrac > 0.8 ? 'back-loaded' : 'eased'
  const t = (i) => (i === null ? null : round(i * dt, 3))
  return {
    latency_s: t(moved), t50_s: t(t50), t90_s: t(t90), settle_s: t(settle),
    anticipation_pct: round(anticipation * 100, 1), overshoot_pct: round(overshoot * 100, 1),
    peak_at: round(peakFrac), start_kick: peak > 0 ? round(Math.max(0, startV ?? 0) / peak) : null, end_kick: peak > 0 && endV !== null ? round(endV / peak) : null,
    // the time from 10% to 90% against the time from the input to 90%: a soft, long-tailed
    // move spends long over its last tenth, a late one waits before it starts
    rise_s: t90 !== null && t10 !== null ? round((t90 - t10) * dt, 3) : null,
    tail_s: settle !== null && t90 !== null ? round(Math.max(0, settle - t90) * dt, 3) : null,
    curve, extra: kind,
  }
}

// A transition from the pose at frame `from` (the frame of the input) to the pose he has
// settled in by `to`: its progress along the line between the two poses, its shape, and how
// continuous it is.
export function poseTransition(D, from, to) {
  to = Math.min(to, D.n - 1)
  const end = meanVec([...Array(Math.min(5, to - from)).keys()].map((k) => poseVector(D, to - k)))
  const p0 = poseVector(D, from)
  const line = end.map((x, k) => x - p0[k]), l2 = line.reduce((s, x) => s + x * x, 0)
  const size = poseDistance(D, from, to)
  if (l2 < 1e-6 || size < 0.5) return { size_deg: round(size), curve: 'none' }
  const s = []
  for (let i = from; i <= to; i++) { const p = poseVector(D, i); s.push(p.reduce((acc, x, k) => acc + (x - p0[k]) * line[k], 0) / l2) }
  // how far off the straight line between the two poses the move went at its furthest, as a
  // share of the line: an arc, a wind-up or a detour (a plain lerp is 0)
  let off = 0
  for (let i = from; i <= to; i++) { const p = poseVector(D, i); const k = s[i - from]; off = Math.max(off, Math.sqrt(p.reduce((acc, x, j) => acc + (x - p0[j] - k * line[j]) ** 2, 0) / l2)) }
  return { size_deg: round(size), ...shape(s, D.dt), arc_pct: round(off * 100, 1), ...dynEnds(D, from, to) }
}

// A transition of one number (the drawn root's speed over the ground, its heading, the
// pelvis's height): `series` per frame, from frame `from` to `to`.
export function scalarTransition(series, from, to, dt) {
  to = Math.min(to, series.length - 1)
  const end = mean(series.slice(Math.max(from, to - 4), to + 1)), start = series[from]
  if (Math.abs(end - start) < 1e-4) return { curve: 'none' }
  return { change: round(end - start, 3), ...shape(series.slice(from, to + 1).map((x) => (x - start) / (end - start)), dt) }
}

// How hard the pose's speed changes in the first and last frames of a move: the largest
// acceleration of any segment in the 3 frames after the input and the 3 before the end.
function dynEnds(D, from, to) {
  const accAt = (i) => max(SEGMENT_NAMES.map((n) => (i - 1 < 0 || i + 1 >= D.n ? 0 : Math.abs(angle(D.dirs[i + 1][n], D.dirs[i][n]) - angle(D.dirs[i][n], D.dirs[i - 1][n])) * DEG / D.dt / D.dt)))
  return { start_acc_dps2: round(max([from + 1, from + 2, from + 3].map(accAt)), 0), end_acc_dps2: round(max([to - 3, to - 2, to - 1].map(accAt)), 0) }
}

function meanVec(vs) {
  return vs[0].map((_, k) => mean(vs.map((v) => v[k])))
}

// The drawn root's speed over the ground per frame (m/s), smoothed over `win` frames.
export function rootSpeed(D, win = 5) {
  const v = D.fr.map((F, i) => (i ? hdist(F.root, D.fr[i - 1].root) / D.dt : 0))
  return v.map((_, i) => mean(v.slice(Math.max(0, i - win + 1), i + 1)))
}

// Frames from `from` until anything of him has visibly moved: a segment turned a degree from
// where it was, or the root gone a centimetre (seconds; null if nothing did).
export function latency(D, from, to = D.n) {
  for (let i = from + 1; i < Math.min(to, D.n); i++) {
    if (hdist(D.fr[i].root, D.fr[from].root) > 0.01 || Math.abs(D.fr[i].root[1] - D.fr[from].root[1]) > 0.01 || Math.abs(wrap(D.fr[i].yaw - D.fr[from].yaw)) * DEG > 1) return round((i - from) * D.dt, 3)
    if (SEGMENT_NAMES.some((n) => angle(D.dirs[i][n], D.dirs[from][n]) * DEG > 1)) return round((i - from) * D.dt, 3)
  }
  return null
}

// ---------------------------------------------------------------- pose validity

// What a joint may do, degrees (norms.mjs has the sources): [least, most].
export const LIMITS = {
  knee: [0, 155], elbow: [0, 155], hip_flex: [-30, 130], hip_abd: [-30, 60], shoulder_elev: [0, 180],
  trunk_pitch: [-30, 90], trunk_roll: [-40, 40], trunk_yaw: [-50, 50], neck_pitch: [-65, 65], neck_roll: [-45, 45], neck_yaw: [-85, 85],
}

// Joints past their limits, limbs through the body, over [a, b).
export function validity(D, a = 0, b = D.n) {
  const over = {}
  let bad = 0, worst = 0, worstJoint = null
  let pen = 0, penFrames = 0, penWhat = null, penAt = null, locked = 0
  const frames = Math.max(0, b - a)
  for (let i = a; i < b; i++) {
    const A = D.ang[i], F = D.fr[i], sc = F.scale
    let any = false
    for (const [k, v] of Object.entries(A)) {
      const lim = LIMITS[k.replace(/_[lr]$/, '')] ?? LIMITS[k]
      if (!lim) continue
      const ex = Math.max(lim[0] - v, v - lim[1], 0)
      if (ex > 0.5) { any = true; over[k] = Math.max(over[k] ?? 0, ex); if (ex > worst) { worst = ex; worstJoint = k } }
    }
    if (any) bad++
    // limbs as capsules (radii in metres at full size): a forearm through the trunk or the
    // head, a shin or a foot through the other one
    const checks = []
    for (const s of SIDES) {
      checks.push([`fore_${s} in trunk`, segSeg(F.P[`elbow_${s}`], F.P[`wrist_${s}`], F.P.pelvis, F.P.chest), 0.11 + 0.035])
      checks.push([`wrist_${s} in head`, ptSeg(F.P[`wrist_${s}`], F.P.neck, add(F.P.neck, rot(F.Q.head, [0, 0.16 * sc, 0]))), 0.085 + 0.03])
      if (A[`elbow_${s}`] < 1) locked++
    }
    checks.push(['shins crossed', segSeg(F.P.knee_l, F.P.ankle_l, F.P.knee_r, F.P.ankle_r), 0.04 + 0.04])
    checks.push(['feet crossed', segSeg(F.P.heel_l, F.P.toe_l, F.P.heel_r, F.P.toe_r), 0.035 + 0.035])
    let framePen = 0
    for (const [what, d, r] of checks) { const p = r * sc - d; if (p > framePen) { framePen = p; if (p > pen) { pen = p; penWhat = what; penAt = i } } }
    if (framePen > 0.02) penFrames++
  }
  const head = D.ang.slice(a, b)
  return {
    limit_frames_pct: round(100 * bad / Math.max(1, frames), 1), limit_worst_deg: round(worst, 1), limit_worst_joint: worstJoint, limits_over: Object.fromEntries(Object.entries(over).map(([k, v]) => [k, round(v, 1)])),
    intersect_max_cm: round(pen * 100, 1), intersect_frames_pct: round(100 * penFrames / Math.max(1, frames), 1), intersect_what: penWhat, intersect_at: penAt === null ? null : (D.fr[penAt].i ?? penAt),
    arm_locked_pct: round(100 * locked / Math.max(1, frames * 2), 1),
    head_yaw_max_deg: round(max(head.map((x) => Math.abs(x.neck_yaw))), 1), head_pitch_max_deg: round(max(head.map((x) => Math.abs(x.neck_pitch))), 1),
  }
}

// Hands over [a, b): how far each wrist is from where posing meant it to be, while it meant
// it altogether (a goal's weight of 0.99 and over: on the reins, the bars, a handle, the gun at
// the aim), and from the thing it holds as that is drawn; centimetres at the figure's own size,
// the worst and the mean; and the share of the hands' frames that had a goal. Null where the
// build's probe gives no hands, or no hand had a goal.
export function hands(D, a = 0, b = D.n) {
  const off = [], gap = []
  let seen = 0
  for (let i = a; i < b; i++) {
    const F = D.fr[i], h = F.hands
    if (!h) continue
    seen++
    for (const s of SIDES) {
      const wrist = F.L[`wrist_${s}`]
      if (h.w[s] >= 0.99) off.push(len(sub(wrist, h.goal[s])) * F.scale * 100)
      if (h.held[s]) gap.push(len(sub(wrist, h.held[s])) * F.scale * 100)
    }
  }
  return {
    hand_off_cm: round(max(off)), hand_off_mean_cm: round(mean(off)), prop_gap_cm: round(max(gap)), prop_gap_mean_cm: round(mean(gap)),
    hands_meant_pct: seen ? round(100 * off.length / (2 * seen), 1) : null, hands_holding_pct: seen ? round(100 * gap.length / (2 * seen), 1) : null,
  }
}

// ---------------------------------------------------------------- punches

/// The probe's numbers for the moves (`aq.f`), and a fist's radius about the middle of the
/// palm (metres at full size): the wrist the probe gives is the palm's middle.
export const MOVES = [null, 'jab', 'cross', 'hook', 'body', 'shove']
export const FIST_R = 0.045

// The punches thrown in the harness's frames (`aq.f`, the probe's records of a punch in
// flight): each `{ who (0 the player, else a man's id), at, move, from (the frame it was first
// seen), land (the frame of its moment, null if it never came), landed (0 it reached nobody or
// was slipped, 1 it counted, 2 on a guard), d_m (the two men's middles apart at its moment),
// fist_gap_cm (at its moment, from the fist as drawn to the surface of the man it was thrown
// at: his head as a ball about the point the probe gives, his trunk as a rod from his hips to
// the top of his back; under 0 the fist is inside him), fist_gap_min_cm (the least over that
// frame and the six after: the picture held, the fist following through) }`. The lead hand
// throws the jab and the hook, the rear the cross and the body shot; a shove is the nearer.
export function punches(frames) {
  const out = [], open = new Map()
  let layout = null
  for (const f of frames) {
    const list = f.aq?.f
    if (!list) continue
    layout ??= parseLayout(f.aq.layout)
    const figure = (who) => {
      if (who === 0) return f.aq.p ? { sim: [f.aq.p[0], f.aq.p[2]], ...decodeFigure(layout, f.aq.p, 7) } : null
      const n = (f.aq.n ?? []).find((n) => n[0] === who)
      return n ? { sim: [n[1], n[3]], ...decodeFigure(layout, n, 8) } : null
    }
    const seen = new Set()
    for (const [who, at, mv, u, lands, landed, x, y, z, r] of list) {
      seen.add(who)
      let p = open.get(who)
      if (!p || p.mv !== mv || u < p.u) { p = { who, at, mv, move: MOVES[mv] ?? String(mv), from: f.i, to: f.i, land: null, landed: 0, d_m: null, fist_gap_cm: null, fist_gap_min_cm: null }; open.set(who, p); out.push(p) }
      p.u = u; p.to = f.i
      const A = figure(who), V = at >= 0 ? figure(at) : null
      if (!A || at < 0) continue
      const fist = (s) => A.P[`wrist_${s}`]
      // the surface: his head about the point given, or his trunk (a punch to the body)
      const gap = (s) => {
        const body = mv >= 4 && V ? ptSeg(fist(s), V.P.pelvis, V.P.chest) : len(sub(fist(s), [x, y, z]))
        return (body - r - FIST_R * A.scale) * 100
      }
      const now = mv === 5 ? Math.min(gap('l'), gap('r')) : gap(mv === 1 || mv === 3 ? 'l' : 'r')
      if (lands > 0.5 && p.land === null) {
        p.land = f.i; p.landed = landed; p.fist_gap_cm = round(now, 1)
        if (V) p.d_m = round(Math.hypot(A.sim[0] - V.sim[0], A.sim[1] - V.sim[1]), 3)
      }
      if (p.land !== null && f.i - p.land <= 6) p.fist_gap_min_cm = round(Math.min(p.fist_gap_min_cm ?? Infinity, now), 1)
    }
    for (const who of [...open.keys()]) if (!seen.has(who)) open.delete(who)
  }
  for (const p of out) { delete p.u; delete p.mv }
  return out
}

// ---------------------------------------------------------------- the camera

// A world point on the screen of a camera at `pos` looking at `target` with the vertical field
// of view `fov` (radians): x and y from -1 to 1 across the picture (y up), and how far ahead of
// the camera it is (behind it under 0).
export function project(cam, p, aspect = 16 / 9) {
  const pos = cam.slice(0, 3), f = norm(sub(cam.slice(3, 6), pos))
  const r = norm(cross(f, [0, 1, 0])), u = cross(r, f)
  const d = sub(p, pos), z = dot(d, f), k = Math.tan(cam[6] / 2)
  return { x: dot(d, r) / (z * k * aspect), y: dot(d, u) / (z * k), z }
}

/// The middle of the picture: where a third-person player is expected to stay (norms.mjs).
export const CENTRE = { x: 0.5, y0: -0.8, y1: 0.45 }

// How the follow camera frames him over frames [a, b) of the harness's frames (`track` the
// player's, the same frames): where his hips are on the screen, how much of the time his hips
// are outside the middle of the picture and his head or hips off it altogether, how tall he
// is on it, how far away the camera is.
export function framing(frames, track, a = 0, b = track.frames.length) {
  const by = new Map(frames.map((f) => [f.i, f]))
  const xs = [], ys = [], tall = [], dist = []
  let out = 0, off = 0, n = 0, hid = 0, told = 0
  for (let k = a; k < b; k++) {
    const F = track.frames[k], f = by.get(F.i)
    if (!f || !f.aq.cam) continue
    const cam = f.aq.cam
    const hips = project(cam, F.P.pelvis), head = project(cam, add(F.P.neck, [0, 0.2 * F.scale, 0])), feet = project(cam, mul(add(F.P.heel_l, F.P.heel_r), 0.5))
    n++
    xs.push(hips.x); ys.push(hips.y); tall.push(Math.hypot(head.y - feet.y, (head.x - feet.x) * 16 / 9) / 2); dist.push(len(sub(F.P.pelvis, cam.slice(0, 3))))
    // (the probe says whether anything solid is between the camera and his chest, where it does)
    if (cam.length > 7) { told++; if (cam[7] > 0.5) hid++ }
    const offNow = [hips, head].some((p) => p.z <= 0.05 || Math.abs(p.x) > 1 || Math.abs(p.y) > 1)
    if (offNow) off++
    if (offNow || Math.abs(hips.x) > CENTRE.x || hips.y < CENTRE.y0 || hips.y > CENTRE.y1) out++
  }
  return {
    screen_x: round(mean(xs)), screen_y: round(mean(ys)), screen_x_range: round(range(xs)), screen_y_range: round(range(ys)),
    out_of_centre_pct: round(100 * out / Math.max(1, n), 1), off_screen_pct: round(100 * off / Math.max(1, n), 1),
    occluded_pct: told ? round(100 * hid / told, 1) : null,
    height_on_screen: round(mean(tall)), height_min: round(min(tall)), cam_dist_m: round(mean(dist)), cam_dist_max_m: round(max(dist)), frames: n,
  }
}

// How the fight camera holds two men over frames [a, b) of the harness's frames (`track` the
// player's, `other` the man he is squared up to, by frame): how much of the time the other
// man's head or hips are off the picture, how far apart across the picture the two are (their
// hips, as a part of its width) for every 1.2 m between them on the ground, the mean and the
// least, and the fastest the camera's heading turns (degrees a second).
export function pairFraming(frames, track, other, a = 0, b = track.frames.length) {
  const by = new Map(frames.map((f) => [f.i, f]))
  const his = new Map(other.frames.map((F) => [F.i, F]))
  const spans = []
  let off = 0, n = 0, turn = 0, last = null
  for (let k = a; k < b; k++) {
    const F = track.frames[k], f = by.get(F.i), O = his.get(F.i)
    if (!f || !f.aq.cam || !O) continue
    const cam = f.aq.cam
    const hips = project(cam, O.P.pelvis), head = project(cam, add(O.P.neck, [0, 0.2 * O.scale, 0]))
    n++
    if ([hips, head].some((p) => p.z <= 0.05 || Math.abs(p.x) > 1 || Math.abs(p.y) > 1)) off++
    const mine = project(cam, F.P.pelvis)
    const apart = Math.hypot(O.P.pelvis[0] - F.P.pelvis[0], O.P.pelvis[2] - F.P.pelvis[2])
    if (apart > 0.3 && mine.z > 0.05 && hips.z > 0.05) spans.push((Math.abs(hips.x - mine.x) / 2) * (1.2 / apart))
    const yaw = Math.atan2(cam[3] - cam[0], cam[5] - cam[2])
    if (last !== null && f.i > last.i) {
      let d = yaw - last.yaw
      d -= 2 * Math.PI * Math.round(d / (2 * Math.PI))
      turn = Math.max(turn, Math.abs(d) * 180 / Math.PI / ((f.i - last.i) * track.dt))
    }
    last = { i: f.i, yaw }
  }
  return {
    other_off_screen_pct: round(100 * off / Math.max(1, n), 1), pair_span: spans.length ? round(mean(spans), 3) : null,
    pair_span_min: spans.length ? round(min(spans), 3) : null, cam_turn_max_dps: round(turn, 1), frames: n,
  }
}

// ---------------------------------------------------------------- horses

// A horse in the shafts over its frames [a, b): each hoof's slide while it is down (cm a
// stance), and how far the hooves go under the ground or the lowest of them stands off it.
export function hooves(track, a = 0, b = track.frames.length) {
  const fr = track.frames.slice(a, b)
  const slides = [], sink = [], lowest = []
  for (let k = 0; k < 4; k++) {
    // down: on the ground and not swinging through (going forward faster than the horse does)
    const down = fr.map((f, i) => {
      if (f.hooves[k].p[1] - f.hooves[k].ground >= CONTACT) return false
      const a = fr[Math.max(0, i - 1)], b = fr[Math.min(fr.length - 1, i + 1)]
      const body = Math.hypot(b.x - a.x, b.z - a.z), hoof = hdist(b.hooves[k].p, a.hooves[k].p)
      return body < 0.005 || hoof < 1.15 * body + 0.003
    })
    for (const st of stances(down, 0, fr.length)) {
      if (!st.whole) continue
      let d = 0
      for (let i = st.from; i < st.to - 1; i++) d += hdist(fr[i + 1].hooves[k].p, fr[i].hooves[k].p)
      slides.push(d * 100)
    }
  }
  for (const f of fr) { const h = f.hooves.map((x) => x.p[1] - x.ground); sink.push(Math.max(0, -Math.min(...h)) * 100); lowest.push(Math.min(...h) * 100) }
  return { speed: round(mean(fr.map((f) => f.speed))), hoof_slide_cm_per_step: round(mean(slides)), hoof_sink_cm: round(max(sink)), hoof_float_cm: round(quantile(lowest, 0.5)), steps: slides.length }
}
