// Unit tests of the movement-quality harness's measuring maths (`node anim-quality.mjs
// --selftest`, or `node --test harness/animq`): each measure against a motion made by hand,
// whose answer is known.
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import * as V from './vec.mjs'
import * as M from './measure.mjs'
import * as N from './norms.mjs'
import { analyse, summary } from './analyse.mjs'
import { compareRuns } from './report.mjs'
import { ALL } from './suite.mjs'
import { regime } from './feel.mjs'

const HERE = path.dirname(fileURLToPath(import.meta.url))
// the probe's own layout, read from the core, so that the two cannot drift apart
const RUST = fs.readFileSync(path.join(HERE, '../../core/src/render/animq.rs'), 'utf8')
const LAYOUT_TEXT = /pub\(crate\) const LAYOUT: &str = "([^;]+)";/.exec(RUST)[1].replace(/\\\n/g, '')
const LAYOUT = M.parseLayout(LAYOUT_TEXT)
const near = (a, b, eps, what) => assert.ok(Math.abs(a - b) <= eps, `${what ?? ''} ${a} is not within ${eps} of ${b}`)

// ---- a figure made by hand: stood at `root` facing +z, 1.78 m, each leg and arm given by
// angles (radians): thigh forward, knee bent, upper arm forward, elbow bent. Feet flat unless
// `lift` raises one. Returns the probe's numbers for it.
const HIP = 0.82, THIGH = 0.42, SHIN = 0.33, ANKLE = 0.07
function figure({ root = [0, 0, 0], yaw = 0, thigh = [0, 0], knee = [0, 0], arm = [0, 0], elbow = [0.2, 0.2], pelvisY = null, feet = null, ground = 0, lean = 0 }) {
  const P = { pelvis: [0, HIP, 0], chest: [0, HIP + 0.56 * Math.cos(lean), 0.56 * Math.sin(lean)], neck: [0, HIP + 0.72 * Math.cos(lean), 0.72 * Math.sin(lean)] }
  ;['l', 'r'].forEach((s, k) => {
    const x = k === 0 ? 0.1 : -0.1, sx = k === 0 ? 0.2 : -0.2
    const hip = [x, HIP, 0]
    const kn = [x, HIP - THIGH * Math.cos(thigh[k]), THIGH * Math.sin(thigh[k])]
    const shinA = thigh[k] - knee[k]
    const an = [x, kn[1] - SHIN * Math.cos(shinA), kn[2] + SHIN * Math.sin(shinA)]
    Object.assign(P, { [`hip_${s}`]: hip, [`knee_${s}`]: kn, [`ankle_${s}`]: an, [`heel_${s}`]: [x, an[1] - ANKLE, an[2] - 0.08], [`ball_${s}`]: [x, an[1] - ANKLE, an[2] + 0.12], [`toe_${s}`]: [x, an[1] - ANKLE, an[2] + 0.19] })
    const sh = [sx, P.chest[1], P.chest[2]]
    const el = [sx, sh[1] - 0.31 * Math.cos(arm[k]), sh[2] + 0.31 * Math.sin(arm[k])]
    const fa = arm[k] + elbow[k]
    Object.assign(P, { [`shoulder_${s}`]: sh, [`elbow_${s}`]: el, [`wrist_${s}`]: [sx, el[1] - 0.28 * Math.cos(fa), el[2] + 0.28 * Math.sin(fa)] })
  })
  // stand him so that his lower sole is on the ground (as the game does), unless told
  const low = Math.min(P.heel_l[1], P.heel_r[1])
  const up = pelvisY === null ? -low : pelvisY - HIP
  // (a foot pinned in the world: its points given outright, in the root's space)
  if (feet) for (const [s, at] of Object.entries(feet)) { const heel = P[`heel_${s}`]; for (const n of ['ankle', 'ball', 'toe', 'heel']) P[`${n}_${s}`] = V.add(at, V.sub(P[`${n}_${s}`], heel)) }
  const nums = new Array(M.layoutLen(LAYOUT)).fill(0)
  const put = (name, v) => { const f = LAYOUT.find((f) => f.name === name); v.forEach((x, i) => { nums[f.at + i] = x }) }
  put('root', [root[0], root[1] + up + ground, root[2]])
  put('root_q', V.qyaw(yaw)); put('scale', [1])
  for (const q of ['pelvis_q', 'chest_q', 'head_q']) put(q, [0, 0, 0, 1])
  for (const [k, v] of Object.entries(P)) put(k, v)
  put('ground', [ground, ground, ground, ground]); put('shown', [1])
  return nums
}
// frames as the page records them, from a function of the frame number giving a figure and
// what the simulation says
function frames(n, f) {
  return [...Array(n).keys()].map((i) => { const { sim = {}, cam = [0, 2, -5, 0, 1, 0, 1.0], ...fig } = f(i); const s = { x: 0, y: 0, z: 0, heading: 0, speed: 0, phase: 0, vy: 0, ...sim }; return { i, keys: 0, s: {}, aq: { dt: 1 / 60, layout: LAYOUT_TEXT, cam, p: [s.x, s.y, s.z, s.heading, s.speed, s.phase, s.vy, ...figure(fig)], n: [], d: [], h: [] } } })
}
const track = (n, f) => M.derive(M.playerTrack(frames(n, f)))

test('vectors, quaternions and distances', () => {
  const q = V.qyaw(Math.PI / 2)
  const f = V.rot(q, [0, 0, 1])
  near(f[0], 1, 1e-9); near(f[2], 0, 1e-9)
  near(V.qangle(V.qyaw(0.3), V.qyaw(1.0)), 0.7, 1e-9)
  near(V.rot(V.qmul(V.qyaw(0.4), V.qyaw(0.5)), [0, 0, 1])[0], Math.sin(0.9), 1e-9)
  near(V.segSeg([0, 0, 0], [1, 0, 0], [0.5, 1, -1], [0.5, 1, 1]), 1, 1e-9)
  near(V.ptSeg([2, 1, 0], [0, 0, 0], [1, 0, 0]), Math.SQRT2, 1e-9)
  const h = V.hull([[0, 0], [1, 0], [1, 1], [0, 1], [0.5, 0.5]])
  assert.equal(h.length, 4)
  assert.equal(V.outsideHull(h, [0.5, 0.5]), 0)
  near(V.outsideHull(h, [2, 0.5]), 1, 1e-9)
  assert.deepEqual(V.unwrap([3, -3, 3]).map((x) => Math.round(x * 100) / 100), [3, 3.28, 3])
  assert.equal(V.mean([]), null)
})

test('the layout the harness reads is the one the core writes', () => {
  for (const name of ['root', 'root_q', 'scale', 'pelvis_q', 'chest_q', 'head_q', 'pelvis', 'chest', 'neck', 'heel_l', 'ball_r', 'toe_r', 'wrist_l', 'ground', 'shown']) assert.ok(LAYOUT.find((f) => f.name === name), `the core's layout has no ${name}`)
  const F = M.decodeFigure(LAYOUT, figure({ root: [3, 0, 4], yaw: Math.PI / 2 }))
  // facing +x after a quarter turn to the left: his left hip is toward -z... (+x of the figure is his left)
  near(F.P.pelvis[0], 3, 1e-6); near(F.P.pelvis[1], HIP, 1e-6)
  near(F.yaw, Math.PI / 2, 1e-6)
  near(F.P.toe_l[0] - F.P.heel_l[0], 0.27, 1e-6, 'the foot points the way he faces')
})

test('joint angles: a knee bent a right angle, an elbow, a hip, and a hip past its limit', () => {
  const a = M.jointAngles(M.decodeFigure(LAYOUT, figure({ thigh: [0.5, 0], knee: [Math.PI / 2, -0.2], arm: [0.4, 0], elbow: [1.0, 0.2] })))
  near(a.knee_l, 90, 0.01); near(a.knee_r, 0.2 * V.DEG, 0.01)
  near(a.hip_flex_l, 0.5 * V.DEG, 0.01); near(a.elbow_l, 1.0 * V.DEG, 0.01); near(a.shoulder_flex_l, 0.4 * V.DEG, 0.01)
  const v = M.validity(track(5, () => ({ thigh: [0, 2.6], knee: [0, 0] })))
  assert.equal(v.limit_worst_joint, 'hip_flex_r')
  near(v.limit_worst_deg, 2.6 * V.DEG - 130, 0.1)
  assert.equal(v.limit_frames_pct, 100)
})

test('a figure dragged along with its legs still slides all the way; feet pinned to the ground do not', () => {
  // dragged 1 m in a second, both feet "down" the whole time
  const drag = M.footContact(track(61, (i) => ({ root: [0, 0, i / 60], sim: { z: i / 60, speed: 1 } })))
  near(drag.slide_total_cm, 200, 0.5, 'both feet slid a metre')
  near(drag.slide_pct, 100, 1)
  near(drag.slide_cm_per_s, 100, 1)
  assert.equal(drag.flight_pct, 0)
  assert.equal(drag.double_support_pct, 100)
  // the same travel with the left foot pinned where it was (given in the root's space)
  const pin = M.footContact(track(31, (i) => ({ root: [0, 0, i / 60], pelvisY: HIP, feet: { l: [0.1, 0, -0.08 - i / 60] }, knee: [0, 2.0] })))
  near(pin.slide_total_cm, 0, 0.01, 'a pinned foot does not slide')
  // a sole 3 cm under the ground, and both soles 5 cm off it
  near(M.footContact(track(5, () => ({ pelvisY: HIP - 0.03 }))).penetration_cm, 3, 0.01)
  const up = M.footContact(track(5, () => ({ pelvisY: HIP + 0.05 })))
  near(up.float_cm, 5, 0.01); assert.equal(up.flight_pct, 100)
})

// a walker with locked feet: each foot down for `duty` of the stride, pinned while down, lifted
// 6 cm in swing; the body goes forward at `v`
function walker(v, cadence, duty, n = 360) {
  const stride = 120 / cadence
  return track(n, (i) => {
    const t = i / 60, z = v * t
    const feet = {}
    ;['l', 'r'].forEach((s, k) => {
      const ph = ((t / stride + k * 0.5) % 1 + 1) % 1
      const cycle = Math.floor(t / stride + k * 0.5)
      // where this stance is planted: under the body at the middle of the stance
      const plantT = (cycle - k * 0.5 + duty / 2) * stride
      const at = ph < duty ? [k ? -0.1 : 0.1, 0, v * plantT - 0.08 - z] : [k ? -0.1 : 0.1, 0.06, -0.08]
      feet[s] = at
    })
    return { root: [0, 0, z], pelvisY: HIP, feet, sim: { z, speed: v } }
  })
}

test('a walk with locked feet: cadence, step length, duty factor, no slide, no flight', () => {
  const D = walker(1.4, 112, 0.62)
  const g = M.gait(D, 30, 330), f = M.footContact(D, 30, 330)
  near(g.speed, 1.4, 0.01); near(g.cadence_spm, 112, 1.5); near(g.step_m, 0.75, 0.02); near(g.duty_pct, 62, 2.5)
  near(f.slide_cm_per_step, 0, 0.01); assert.equal(f.flight_pct, 0); near(f.double_support_pct, 24, 4)
  // and a run: each foot down 35% of the stride, both off between
  const R = walker(4.2, 176, 0.35)
  const gr = M.gait(R, 30, 330)
  near(gr.cadence_spm, 176, 3); near(gr.flight_pct, 30, 4); assert.equal(gr.double_support_pct, 0)
  // against the norms: the walk is a human's, a walking pattern at a run's speed is not
  const bands = N.gaitBands('walk', g.speed)
  assert.equal(N.score(g.cadence_spm, bands.cadence_spm), 100)
  assert.equal(N.score(g.flight_pct, bands.flight_pct), 100)
  assert.ok(N.score(gr.flight_pct, N.gaitBands('run', 4.2).flight_pct) === 100)
  assert.ok(N.score(0, N.gaitBands('run', 4.2).flight_pct) === 0, 'a run with no flight scores nothing for it')
})

test('arms against legs, and the pelvis bobbing', () => {
  const D = track(240, (i) => { const p = i / 60 * 2 * Math.PI; return { thigh: [0.4 * Math.sin(p), -0.4 * Math.sin(p)], arm: [-0.3 * Math.sin(p), 0.3 * Math.sin(p)], root: [0, 0.02 * Math.sin(2 * p), i / 60 * 1.4], sim: { z: i / 60 * 1.4, speed: 1.4 } } })
  const g = M.gait(D, 0, 240)
  near(g.arm_leg_corr, -1, 0.01); near(g.arm_swing_deg, 0.6 * V.DEG, 0.5); near(g.hip_range_deg, 0.8 * V.DEG, 0.5)
  assert.ok(g.pelvis_bob_cm > 3 && g.pelvis_bob_cm < 9, `bob ${g.pelvis_bob_cm}`)
})

test('the shape of a move: eased, a plain lerp, a soft exponential, anticipation and overshoot', () => {
  const dt = 1 / 60, n = 60
  const curve = (f) => [...Array(n + 30).keys()].map((i) => f(Math.min(1, i / n)))
  // minimum jerk: 10t^3 - 15t^4 + 6t^5
  const mj = M.shape(curve((t) => 10 * t ** 3 - 15 * t ** 4 + 6 * t ** 5), dt)
  assert.equal(mj.curve, 'eased'); near(mj.peak_at, 0.5, 0.08); assert.ok(mj.start_kick < 0.3); near(mj.t50_s, 0.5, 0.02)
  const lin = M.shape(curve((t) => t), dt)
  assert.equal(lin.curve, 'plain lerp'); near(lin.start_kick, 1, 0.05); near(lin.t90_s, 0.9, 0.02)
  // an exponential approach (a per-frame lerp toward the target): quick off the mark, a long tail
  const ex = M.shape([...Array(240).keys()].map((i) => 1 - Math.exp(-i / 20)), dt)
  assert.equal(ex.curve, 'plain lerp', 'it sets off at its full speed')
  assert.ok(ex.tail_s > 0.2, `a long tail: ${ex.tail_s}`)
  // a critically damped spring: starts from rest, peaks early, long tail
  const sp = M.shape([...Array(240).keys()].map((i) => { const x = i / 60 * 8; return 1 - Math.exp(-x) * (1 + x) }), dt)
  assert.equal(sp.curve, 'front-loaded (spring or exponential)')
  // back first (anticipation), then past the end and back (follow-through)
  const an = M.shape(curve((t) => (t < 0.2 ? -0.1 * Math.sin(t / 0.2 * Math.PI) : 1 - Math.exp(-5 * (t - 0.2) / 0.8) * Math.cos(8 * (t - 0.2) / 0.8))), dt)
  assert.equal(an.extra, 'anticipation and follow-through'); assert.ok(an.anticipation_pct > 5 && an.overshoot_pct > 2)
  // nothing for 6 frames, then a move: its latency
  const late = M.shape([...Array(60).keys()].map((i) => (i < 6 ? 0 : Math.min(1, (i - 6) / 20))), dt)
  near(late.latency_s, 7 / 60, 1e-3)
  // never finished
  assert.equal(M.shape([...Array(30).keys()].map((i) => i / 100), dt).t90_s, null)
  // the whole way in one frame (a strike out and back, its end pose next to its start): at once
  const jump = M.shape([...Array(30).keys()].map((i) => (i < 3 ? 0 : i < 8 ? 3 : 1)), dt)
  assert.equal(jump.curve, 'front-loaded (spring or exponential)'); near(jump.latency_s, 3 / 60, 1e-3); near(jump.t90_s, 3 / 60, 1e-3)
})

test('a transition from pose to pose, its latency, and a snap', () => {
  // stood; from frame 10 the knees bend to 1 rad over 30 frames along a minimum-jerk curve
  const ease = (t) => 10 * t ** 3 - 15 * t ** 4 + 6 * t ** 5
  const D = track(90, (i) => { const k = ease(Math.max(0, Math.min(1, (i - 10) / 30))); return { thigh: [0.5 * k, 0.5 * k], knee: [1.0 * k, 1.0 * k] } })
  const t = M.poseTransition(D, 8, 80)
  assert.equal(t.curve, 'eased'); near(t.t50_s, (17 + 0) / 60, 0.04); assert.ok(t.size_deg > 12)
  assert.ok(M.latency(D, 8) > 2 / 60 && M.latency(D, 8) < 12 / 60)
  assert.equal(M.dynamics(D).snaps, 0)
  // the same pose change in one frame: a snap, and no latency to speak of
  const S = track(40, (i) => ({ thigh: i < 10 ? [0, 0] : [0.5, 0.5], knee: i < 10 ? [0, 0] : [1, 1] }))
  assert.ok(M.dynamics(S).snaps >= 2)
  near(M.latency(S, 9), 1 / 60, 1e-3)
  near(M.poseDistance(D, 0, 0), 0, 1e-4)
})

test('the drawn root against the simulation, balance and the lean into a turn', () => {
  const B = M.body(track(20, () => ({ root: [0, 0, 0], yaw: 0.2, sim: { z: 0.1, heading: 0 } })))
  near(B.root_lag_cm, 10, 0.01); near(B.heading_lag_deg, 0.2 * V.DEG, 0.05)
  assert.ok(B.com_out_cm < 1, `stood over his feet: ${B.com_out_cm}`)
  // bent far forward at the hips with his feet still: the weight is out in front of his toes
  const L = M.body(track(20, () => ({ lean: 1.45 })))
  assert.ok(L.com_out_cm > 2, `his weight is ahead of his toes: ${L.com_out_cm}`)
  // running a circle of 5 m at 4 m/s needs atan(16 / (9.81 * 5)) = 18 degrees of lean
  const T = M.turnLean(track(120, (i) => { const a = i / 60 * 0.8; return { root: [5 * Math.cos(a), 0, -5 * Math.sin(a)], yaw: -a - Math.PI, sim: { speed: 4 } } }))
  near(T.turn_lean_needed_deg, 18.1, 0.6); near(T.turn_lean_drawn_deg, 0, 0.5)
})

test('the camera: where he is on the screen', () => {
  const cam = [0, 1, -5, 0, 1, 0, 1.0]
  const mid = M.project(cam, [0, 1, 0])
  near(mid.x, 0, 1e-9); near(mid.y, 0, 1e-9); near(mid.z, 5, 1e-9)
  // (looking along +z, +x of the world is to the left of the picture)
  assert.ok(M.project(cam, [1, 1, 0]).x < 0)
  near(M.project(cam, [0, 1 + 5 * Math.tan(0.5), 0]).y, 1, 1e-9)
  assert.ok(M.project(cam, [0, 1, -9]).z < 0)
  const fr = frames(10, () => ({ cam: [0, 1.6, -4, 0, 1.0, 0, 1.0] }))
  const c = M.framing(fr, M.playerTrack(fr))
  assert.equal(c.off_screen_pct, 0); assert.equal(c.out_of_centre_pct, 0); assert.ok(c.height_on_screen > 0.3)
  const off = frames(10, () => ({ cam: [0, 1.6, -4, 20, 1.0, 0, 1.0] }))
  assert.equal(M.framing(off, M.playerTrack(off)).off_screen_pct, 100)
})

test('the camera: how much of the time something is between it and him', () => {
  // the probe's eighth number of the camera: hidden in a quarter of the frames
  const fr = frames(40, (i) => ({ cam: [0, 2, -5, 0, 1, 0, 1.0, i < 10 ? 1 : 0] }))
  near(M.framing(fr, M.playerTrack(fr)).occluded_pct, 25, 0.01)
  // a record of a build whose probe does not say: nothing, not 0
  const old = frames(40, () => ({}))
  assert.equal(M.framing(old, M.playerTrack(old)).occluded_pct, null)
})

test('scores: inside the good band 100, outside the bad band 0, in proportion between', () => {
  const b = { good: [10, 20], bad: [0, 40] }
  assert.equal(N.score(15, b), 100); assert.equal(N.score(5, b), 50); assert.equal(N.score(30, b), 50); assert.equal(N.score(50, b), 0); assert.equal(N.score(-3, b), 0)
  assert.equal(N.score(null, b), null)
  assert.equal(N.score(1, { good: [-Infinity, 2], bad: [-Infinity, 15] }), 100)
  near(N.cadenceNorm(1.32, 'walk'), 112, 1); near(N.cadenceNorm(3.5, 'run'), 172.5, 1); near(N.cadenceNorm(10, 'sprint'), 292, 1)
  assert.deepEqual(summary([{ cat: 'feet', score: 50 }, { cat: 'feet', score: 100 }, { cat: 'pose', score: 25 }]), { feet: 75, pose: 25, overall: 50 })
})

test('a movement analysed end to end, and two runs compared', () => {
  const m = ALL.find((x) => x.id === 'run')
  // a figure dragged at 4.2 m/s with its legs still: every foot check should fail, none throw
  const rec = { frames: frames(300, (i) => ({ root: [0, 0, 4.2 * i / 60], sim: { z: 4.2 * i / 60, speed: 4.2 } })), marks: { begin: 0, go: 0, stop: 250, end: 299 }, timeouts: [] }
  const r = analyse(m, rec)
  assert.ok(r.checks.find((c) => c.cat === 'feet' && c.id === 'slide_pct').score === 0)
  assert.ok(r.score.overall !== null)
  const run = (name, list) => ({ name, build: { hash: name }, headline: { feet: list[0].score.feet, overall: list[0].score.overall }, movements: list })
  const c = compareRuns(run('a', [r]), run('b', [r]))
  assert.ok(c.text.includes('Comparison: a'))
  assert.equal(c.worse.length, 0)
  // every movement of the suite names marks it sets
  for (const mv of ALL) {
    const marks = new Set(['begin', 'end', ...mv.steps.filter((s) => s[0] === 'mark').map((s) => s[1])])
    for (const t of mv.transitions ?? []) assert.ok(marks.has(t.at), `${mv.id}: no mark ${t.at}`)
    for (const k of (mv.steady ?? []).slice(0, 2)) assert.ok(marks.has(String(k).split('+')[0]), `${mv.id}: no mark ${k}`)
  }
})

test('the feel record by regime: drawn against simulated, and off the screen', () => {
  const head = 'seg,k,t,dt,sx,sy,sz,sh,speed,phase,rx,ry,rz,root.i,root.j,root.k,root.w,hx,hy,hz,cx,cy,cz,tx,ty,tz,fov'
  // the camera 5 m behind where the simulation has him; drawn where he is, then 2 m and 20 m behind
  const row = (seg, back) => [seg, 0, 0, 0.016, 0, 0, 10, 0, 4, 0, 0, 0, 10 - back, 0, 0, 0, 1, 0, 1.7, 10 - back, 0, 2, 5, 0, 1.6, 10, 1.0].join(',')
  const r = regime([head, row('run', 0), row('run', 2), row('sprint', 20)].join('\n'), 'real')
  assert.equal(r.frames, 3); near(r.root_lag_max_cm, 2000, 0.01); near(r.root_lag_cm, 2200 / 3, 0.01)
  assert.equal(r.worst_seg, 'sprint'); near(r.off_screen_pct, 33.3, 0.1, 'behind the camera is off the screen'); near(r.heading_off_max_deg, 0, 1e-6)
})

test('hands: on what posing meant them for, and on what they hold', () => {
  // the probe's numbers for a figure with its hands given: the left hand's goal 3 cm from its
  // wrist and meant altogether, the right's 20 cm off but only half meant; the left holds a
  // thing drawn 4 cm from the wrist
  const hand = (off, w, held) => (i) => {
    const nums = figure({})
    const put = (name, v) => { const f = LAYOUT.find((f) => f.name === name); v.forEach((x, k) => { nums[f.at + k] = x }) }
    const get = (name) => { const f = LAYOUT.find((f) => f.name === name); return nums.slice(f.at, f.at + f.n) }
    put('goal_l', V.add(get('wrist_l'), [off, 0, 0])); put('goal_r', V.add(get('wrist_r'), [0.2, 0, 0])); put('goal_w', [w, 0.5])
    if (held !== null) { put('held_l', V.add(get('wrist_l'), [0, held, 0])); put('held', [1, 0]) }
    return { i, keys: 0, s: {}, aq: { dt: 1 / 60, layout: LAYOUT_TEXT, cam: [0, 2, -5, 0, 1, 0, 1.0], p: [0, 0, 0, 0, 0, 0, 0, ...nums], n: [], d: [], h: [], a: [] } }
  }
  const D = (f) => M.derive(M.playerTrack([...Array(30).keys()].map(f)))
  const h = M.hands(D(hand(0.03, 1, 0.04)))
  near(h.hand_off_cm, 3, 0.01, 'the left hand off its goal'); near(h.prop_gap_cm, 4, 0.01, 'the left hand off what it holds')
  near(h.hands_meant_pct, 50, 0.01); near(h.hands_holding_pct, 50, 0.01)
  // a goal half meant is not held to; nothing held, no gap
  const none = M.hands(D(hand(0.03, 0.5, null)))
  assert.equal(none.hand_off_cm, null); assert.equal(none.prop_gap_cm, null); near(none.hands_meant_pct, 0, 0.01)
  // a record of a build before the probe gave hands: nothing
  const old = M.parseLayout(LAYOUT_TEXT.replace(/ goal_l.*$/, ''))
  const F = M.decodeFigure(old, figure({}).slice(0, M.layoutLen(old)))
  assert.equal(F.hands, null)
  // and the checks: in a movement's pose validity, against the bands
  const r = analyse({ id: 'x', title: 'x', batch: 'hands' }, { frames: [...Array(60).keys()].map(hand(0.03, 1, 0.04)), marks: { begin: 0, end: 59 }, timeouts: [] })
  const c = (id) => r.checks.find((c) => c.cat === 'pose' && c.id === id)
  near(c('hand_off_cm').value, 3, 0.01); assert.ok(c('hand_off_cm').score < 100 && c('hand_off_cm').score > 80)
  near(c('prop_gap_cm').value, 4, 0.01); assert.equal(N.score(1.5, N.POSE.prop_gap_cm), 100); assert.equal(N.score(12, N.POSE.hand_off_cm), 0)
})

test('loose horses and dogs: their feet by the horse\'s measure', () => {
  const fr = [...Array(120).keys()].map((i) => ({ i, aq: { dt: 1 / 60, a: [[3, 9, 0, i / 60, ...[0, 1, 2, 3].flatMap((k) => { const down = ((i + k * 15) % 60) < 40; return [k, down ? -0.02 : 0.1, i / 60 * 0.5, 0] })]] } }))
  const [t] = M.animalTracks(fr)
  assert.equal(t.kind, 'stray'); assert.equal(t.id, 9); assert.equal(t.frames.length, 120); near(t.frames[60].speed, 1, 1e-6)
  const h = M.hooves(t)
  near(h.hoof_sink_cm, 2, 0.01); assert.ok(h.hoof_slide_cm_per_step > 20, `slid ${h.hoof_slide_cm_per_step}`)
})

test('a horse in the shafts: hooves that slide and sink', () => {
  const fr = [...Array(120).keys()].map((i) => ({ i, aq: { dt: 1 / 60, h: [[7, 0, i / 60, 1, ...[0, 1, 2, 3].flatMap((k) => { const down = ((i + k * 15) % 60) < 40; return [k, down ? -0.02 : 0.1, i / 60 * 0.5, 0] })]] } }))
  const h = M.hooves(M.horseTracks(fr)[0])
  near(h.hoof_sink_cm, 2, 0.01); assert.ok(h.hoof_slide_cm_per_step > 20, `slid ${h.hoof_slide_cm_per_step}`)
})

test('punches: the fist against the man it was thrown at, at its moment', () => {
  // he stands at the origin facing +z and throws a jab (the lead, left, hand) at a man 1 m off
  // who faces him: the arm out level in front of his shoulder, so the palm's middle is 0.59 m
  // ahead; the probe says the head is a ball of 10 cm about a point 0.75 m ahead at that height
  const out = { arm: [Math.PI / 2, 0], elbow: [0, 0.2] }
  const fist = M.decodeFigure(LAYOUT, figure(out)).P.wrist_l
  near(fist[2], 0.59, 1e-6)
  const head = [fist[0], fist[1], 0.75]
  const man = [5, 0, 0, 1, Math.PI, 0, 0, 0, ...figure({ root: [0, 0, 1], yaw: Math.PI })]
  const fr = frames(30, (i) => (i >= 5 && i < 25 ? out : {})).map((f, i) => {
    f.aq.n = [man]
    // in flight from frame 5, its moment on frame 10 and held there a frame (the hit pause)
    f.aq.f = i >= 5 && i < 25 ? [[0, 5, 1, Math.min(1, (i - 4) / 6), i === 10 || i === 11 ? 1 : 0, i >= 10 ? 1 : 0, ...head, 0.1]] : []
    return f
  })
  const [p, ...more] = M.punches(fr)
  assert.equal(more.length, 0, 'one punch, however many frames its moment is shown for')
  assert.deepEqual([p.who, p.at, p.move, p.from, p.land, p.landed], [0, 5, 'jab', 5, 10, 1])
  near(p.d_m, 1, 1e-6)
  near(p.fist_gap_cm, (0.75 - 0.59 - 0.1 - M.FIST_R) * 100, 0.06, 'short of his face by what is left of the gap')
  near(p.fist_gap_min_cm, p.fist_gap_cm, 1e-9)
  // a body shot is measured to his trunk: the rear hand out low, the trunk a rod of 12 cm
  const low = { arm: [0, 1.0], elbow: [0.2, 0.6] }
  const hand = M.decodeFigure(LAYOUT, figure(low)).P.wrist_r
  const body = frames(12, () => low).map((f, i) => { f.aq.n = [man]; f.aq.f = [[0, 5, 4, 1, i === 3 ? 1 : 0, 1, 0, 1.1, 1, 0.12]]; return f })
  const [b] = M.punches(body)
  near(b.fist_gap_cm, (V.ptSeg(hand, [0, HIP, 1], [0, HIP + 0.56, 1]) - 0.12 - M.FIST_R) * 100, 0.06)
  // one thrown at nobody has no gap; a second punch is a second record
  const two = frames(20, () => out).map((f, i) => { f.aq.f = [[0, -1, 1, i < 10 ? i / 10 : (i - 10) / 10, 0, 0, 0, 0, 0, 0]]; return f })
  const ps = M.punches(two)
  assert.equal(ps.length, 2); assert.equal(ps[0].fist_gap_cm, null); assert.equal(ps[1].from, 10)
  // in a movement of his punches each is a check under the mark it was thrown after
  const r = analyse({ id: 'x', title: 'x', batch: 'combat', punches: true, fast: true }, { frames: fr, marks: { begin: 0, 'jab-mid': 4, end: 29 }, timeouts: [] })
  const c = (id) => r.checks.find((c) => c.cat === 'pose' && c.id === id)
  assert.equal(c('jab-mid: counted').score, 100)
  near(c('jab-mid: fist_gap_cm').value, 1.5, 0.06); assert.equal(c('jab-mid: fist_gap_cm').score, 100)
  assert.equal(r.measures.punches[0].mark, 'jab-mid')
  assert.equal(N.score(25, N.POSE.fist_gap_cm), 0); assert.equal(N.score(-9, N.POSE.fist_gap_cm), 0)
})

test('squared up: the feet of each part of his footwork', () => {
  // dragged sideways a metre a second for a second with his feet still under him: all slide
  const fr = frames(90, (i) => { const x = Math.min(60, Math.max(0, i - 10)) / 60; return { root: [x, 0, 0], sim: { x, speed: i > 10 && i <= 70 ? 1 : 0 } } })
  const r = analyse({ id: 'x', title: 'x', batch: 'combat', squared: [['go', 'stop', 'round']] }, { frames: fr, marks: { begin: 0, go: 10, stop: 70, end: 89 }, timeouts: [] })
  near(r.measures.squared.round.slide_pct, 100, 2)
  const c = r.checks.find((c) => c.id === 'round: slide_pct')
  assert.equal(c.cat, 'feet'); assert.equal(c.score, 0)
  near(r.measures.feet.slide_pct, r.measures.squared.round.slide_pct, 1e-9)
})

test('follows: a punch pressed before he was free, thrown or not, and how long after', () => {
  const out = { arm: [Math.PI / 2, 0], elbow: [0, 0.2] }
  // a jab over frames 5 to 24, a cross from frame 25 (pressed at 20); nothing after a slip
  const fr = frames(80, () => out).map((f, i) => {
    f.aq.f = i >= 5 && i < 25 ? [[0, -1, 1, (i - 4) / 20, 0, 0, 0, 0, 0, 0]] : i >= 25 && i < 50 ? [[0, -1, 2, (i - 24) / 25, 0, 0, 0, 0, 0, 0]] : []
    return f
  })
  const m = { id: 'x', title: 'x', batch: 'combat', fast: true, follows: [{ name: 'a', move: 'cross', press: 'pc', end: 'slip' }, { name: 'b', move: 'jab', press: 'pj', end: 'end', free: 'over' }] }
  const r = analyse(m, { frames: fr, marks: { begin: 0, pc: 20, slip: 55, pj: 60, over: 66, end: 79 }, timeouts: [] })
  assert.deepEqual(r.measures.follows.a, { thrown: 1, pressed_before_free: 5, latency_s: 0.017 })
  assert.deepEqual(r.measures.follows.b, { thrown: 0, pressed_before_free: 6, latency_s: null })
  const c = (id) => r.checks.find((c) => c.cat === 'response' && c.id === id)
  assert.equal(c('a: thrown').score, 100); assert.equal(c('a: latency_s').score, 100)
  assert.equal(c('b: thrown').score, 0); assert.equal(c('b: latency_s'), undefined)
})
