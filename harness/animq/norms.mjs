// The bands the movement-quality harness judges by (harness/docs/animq.md). A band is
// `{ good: [lo, hi], bad: [lo, hi], from, src }`: a value inside `good` scores 100, outside
// `bad` 0, and in between in proportion. `from` says where the band comes from:
//   'human'    a norm of human movement (docs/animation/research/human.md, `src` its key there)
//   'games'    what shipped games do or their makers recommend (docs/animation/research/techniques.md)
//   'baseline' the build before the day's animation merges (93a66e1, `baselines/93a66e1.json`):
//              the band is that build's own value with a tolerance, a "do no harm" check
//   'chosen'   picked by us, with the reason in `why`
// Nothing in the measuring maths (measure.mjs) knows these.
const INF = Infinity
const band = (good, bad, from, src, why) => ({ good, bad, from, src, why })
const most = (good, bad, from, src, why) => band([-INF, good], [-INF, bad], from, src, why)
const least = (good, bad, from, src, why) => band([good, INF], [bad, INF], from, src, why)

// 0..100 for a value against a band (null for no value)
export function score(v, b) {
  if (v === null || v === undefined || Number.isNaN(v)) return null
  const [g0, g1] = b.good, [b0, b1] = b.bad
  if (v >= g0 && v <= g1) return 100
  if (v < g0) return b0 === -INF || v <= b0 ? 0 : Math.round(100 * (v - b0) / (g0 - b0))
  return b1 === INF || v >= b1 ? 0 : Math.round(100 * (b1 - v) / (b1 - g1))
}

// ---- gait: cadence a person of ordinary height uses at a speed (steps a minute)
// Walking: step length over cadence (the "walk ratio") stays near 0.0063 m per step/min above
// 1 m/s, so cadence = sqrt(60 v / 0.0063) (112 at 1.32 m/s, 136 at 1.95). Running: 162 steps/min
// at 2.5 m/s, 171 at 3.5, 183 at 4.5 (speed comes mostly from stride length up to about 7 m/s),
// then from frequency: 292 at a trained sprinter's 10 m/s.
export function cadenceNorm(v, kind) {
  if (kind === 'walk' || kind === 'crouch' || kind === 'strafe') return Math.sqrt(60 * v / 0.0063)
  return v <= 7 ? 162 + 10.5 * (v - 2.5) : 209.25 + 27.6 * (v - 7)
}

const GAIT = {
  walk: {
    duty_pct: band([56, 68], [45, 80], 'human', 'gait-cycle'),
    double_support_pct: band([14, 28], [0, 48], 'human', 'gait-cycle'),
    flight_pct: most(0.5, 6, 'human', 'gait-cycle', 'a walk always has a foot on the ground'),
    arm_swing_deg: band([25, 65], [8, 100], 'human', 'arm-swing'),
    arm_leg_corr: most(-0.6, 0.1, 'human', 'arm-swing', 'each arm swings against the leg on its side'),
    elbow_mean_deg: band([8, 45], [0, 90], 'human', 'arm-swing'),
    knee_swing_max_deg: band([52, 72], [30, 100], 'human', 'knee'),
    knee_stance_max_deg: band([8, 28], [0, 50], 'human', 'knee'),
    pelvis_bob_cm: band([2.5, 5.5], [0.5, 10], 'human', 'pelvis'),
    pelvis_rotation_deg: band([2, 7], [0.3, 14], 'human', 'pelvis'),
    pelvis_list_deg: band([2.5, 5.5], [0.3, 12], 'human', 'pelvis'),
    trunk_lean_deg: band([2, 9], [-5, 18], 'human', 'trunk'),
    knee_vel_peak_dps: band([250, 480], [120, 850], 'human', 'joint-velocity'),
  },
  run: {
    duty_pct: band([28, 45], [15, 58], 'human', 'running'),
    flight_pct: least(12, 0, 'human', 'running', 'a run has both feet off the ground between steps'),
    arm_swing_deg: band([35, 85], [10, 130], 'human', 'arm-swing'),
    arm_leg_corr: most(-0.6, 0.1, 'human', 'arm-swing'),
    elbow_mean_deg: band([70, 110], [30, 140], 'human', 'arm-swing', 'the elbows are held bent near a right angle'),
    knee_swing_max_deg: band([80, 120], [50, 145], 'human', 'knee'),
    knee_stance_max_deg: band([28, 50], [8, 70], 'human', 'knee'),
    pelvis_bob_cm: band([5.5, 10], [2, 16], 'human', 'pelvis'),
    trunk_lean_deg: band([6, 15], [-2, 26], 'human', 'trunk'),
    knee_vel_peak_dps: band([550, 1050], [280, 1600], 'human', 'joint-velocity'),
  },
  sprint: {
    duty_pct: band([18, 35], [8, 50], 'human', 'running'),
    flight_pct: least(25, 5, 'human', 'running'),
    arm_swing_deg: band([60, 130], [20, 170], 'human', 'arm-swing'),
    arm_leg_corr: most(-0.6, 0.1, 'human', 'arm-swing'),
    elbow_mean_deg: band([70, 110], [30, 140], 'human', 'arm-swing'),
    knee_swing_max_deg: band([100, 140], [60, 155], 'human', 'knee'),
    pelvis_bob_cm: band([4, 10], [1, 16], 'human', 'pelvis'),
    trunk_lean_deg: band([4, 16], [-4, 30], 'human', 'trunk'),
    knee_vel_peak_dps: band([800, 1400], [400, 2000], 'human', 'joint-velocity'),
  },
  crouch: {
    flight_pct: most(0.5, 6, 'human', 'gait-cycle'),
    arm_leg_corr: most(-0.4, 0.3, 'human', 'arm-swing'),
  },
  strafe: { flight_pct: most(0.5, 6, 'human', 'gait-cycle') },
}

// The bands of a steady gait of `kind` at speed `v`: cadence and step length against the speed.
export function gaitBands(kind, v) {
  const c = cadenceNorm(v, kind), L = v * 60 / c
  const b = { ...GAIT[kind] }
  if (kind !== 'crouch' && kind !== 'strafe') {
    b.cadence_spm = band([c * 0.88, c * 1.12], [c * 0.62, c * 1.45], 'human', kind === 'walk' ? 'cadence-walk' : 'cadence-run')
    b.step_m = band([L * 0.88, L * 1.12], [L * 0.62, L * 1.45], 'human', kind === 'walk' ? 'cadence-walk' : 'cadence-run')
  }
  return b
}

export const FEET = {
  steady: {
    slide_cm_per_step: most(2, 15, 'human', 'foot-plant', 'a planted foot does not move; 2 cm is what the eye forgives'),
    slide_pct: most(5, 40, 'chosen', null, 'sliding as a share of the ground covered'),
    penetration_cm: most(1, 5, 'chosen', null, 'the sole through the ground'),
    reach_cm: most(1, 5, 'chosen', null, 'the lower foot never quite reaches the ground'),
    float_max_cm: most(12, 30, 'chosen', null, 'both feet this far off the ground between steps: a run rises a few centimetres, not a hand'),
  },
  still: {
    slide_total_cm: most(3, 25, 'human', 'foot-plant', 'feet stay where they are while the body changes pose'),
    penetration_cm: most(1, 5, 'chosen'),
    float_cm: most(1, 4, 'chosen'),
  },
}

export const BODY = {
  root_lag_cm: most(3, 25, 'chosen', null, 'the drawn figure is where the simulation has him'),
  root_lag_max_cm: most(8, 45, 'chosen', null, 'at its worst: the camera and what he touches go by the simulation'),
  com_out_cm: most(2, 12, 'human', 'balance', 'stood still, the centre of mass is over the feet'),
  heading_off_max_deg: most(25, 80, 'chosen', null, 'drawn facing one way while the simulation has him going another'),
  turn_lean_ratio: band([0.4, 1.3], [0, 2.5], 'human', 'turn-lean', 'a runner leans into a turn by about atan(v²/gr)'),
}

export const SNAP = {
  snaps: most(0, 3, 'chosen', null, 'frames in which a joint turns 25 degrees or more (the snap measure)'),
  ang_vel_peak_dps: most(1100, 1800, 'human', 'joint-velocity', 'faster than a sprinter\'s knee, in a movement that is not a strike'),
  ang_vel_peak_fast_dps: most(2000, 3200, 'human', 'joint-velocity', 'a punch or a throw: the elbow at its fastest'),
  root_turn_peak_dps: most(540, 1400, 'chosen', null, 'the whole body turning: a person peaks near 200 to 270 degrees a second; twice that is allowed a game, five times is a snap'),
  start_acc_dps2: most(25000, 70000, 'chosen', null, 'a pose that sets off with a kick'),
}

// Response: how soon he answers the controls and how long he takes. Two-sided where being
// instant would be a snap. `t90` bands by kind of transition.
export const RESPONSE = {
  latency_s: most(0.067, 0.2, 'games', 'response-budget', 'first visible change within 4 frames; 200 ms reads as lag'),
  t90: {
    speed: band([0.1, 0.45], [0, 1.1], 'games', 'response-budget', 'up to pace, or stopped, in under half a second'),
    yaw: band([0.1, 0.4], [0.02, 1.0], 'human', 'turning', 'a quarter turn on the spot in a few tenths'),
    pose: band([0.15, 0.55], [0.03, 1.3], 'games', 'response-budget', 'a change of stance read in half a second'),
    slow: band([0.6, 1.8], [0.15, 3.2], 'human', 'sit-to-stand', 'sitting down, standing up, an action taken up'),
    strike: band([0.08, 0.3], [0.02, 0.6], 'human', 'punch'),
    height: band([0.08, 0.4], [0.0, 0.9], 'human', 'jump'),
  },
  tail_s: most(0.3, 0.9, 'chosen', null, 'the last tenth of a move: a long soft tail is over-damping'),
  // against the build before the merges: no slower by more than a fifth
  baseline_tolerance: 1.2,
  // and a steady gait's limbs swing no less than nine tenths as far as they did (softness)
  baseline_range: 0.9,
}

export const TRANSITION = {
  start_kick: most(0.4, 0.95, 'human', 'min-jerk', 'human movement starts from rest: a move that sets off at full speed is a plain lerp'),
  peak_at: band([0.25, 0.7], [0.0, 1.0], 'human', 'min-jerk', 'the speed of a natural move peaks near its middle (a bell)'),
  shaped: least(1, 0, 'human', 'principles', 'anticipation before, or overshoot and settle after: 1 with either, 0 with neither'),
}

export const POSE = {
  limit_frames_pct: most(0, 10, 'human', 'joint-limits'),
  limit_worst_deg: most(0, 30, 'human', 'joint-limits'),
  intersect_max_cm: most(1.5, 7, 'chosen', null, 'a forearm or shin inside the body or its pair'),
  intersect_frames_pct: most(0, 25, 'chosen'),
  head_yaw_max_deg: most(80, 110, 'human', 'joint-limits'),
  hand_off_cm: most(2, 10, 'chosen', null, 'a hand where posing meant it to be: on the reins, the bars, a handle, the gun'),
  prop_gap_cm: most(2, 10, 'chosen', null, 'a hand on the thing it holds, as that is drawn'),
  fist_gap_cm: band([-3, 4], [-8, 20], 'chosen', null, 'at its moment a punch that counted has the fist on the man: not short of him, not inside him'),
  counted: least(1, 0, 'chosen', null, 'a punch thrown from inside its reach counts'),
}

export const CAMERA = {
  off_screen_pct: most(0, 5, 'games', 'camera', 'his head or hips off the picture'),
  out_of_centre_pct: most(3, 35, 'games', 'camera', 'his hips outside the middle half of the picture'),
  height_min: least(0.16, 0.06, 'chosen', null, 'no smaller on the screen than a sixth of its height'),
}

/// A fight camera holding two men (F10 of harness/tasks/fight.md, `bout-camera`).
export const PAIR = {
  other_off_screen_pct: most(0, 5, 'chosen', 'camera', 'the other man\'s head or hips off the picture'),
  pair_span: least(0.18, 0.08, 'chosen', 'camera', 'the gap between the two men across a fifth of the picture at 1.2 m apart'),
  pair_span_min: least(0.1, 0.02, 'chosen', 'camera', 'never seen end on (one behind the other)'),
  cam_turn_max_dps: most(90, 180, 'chosen', 'camera', 'the camera turns no faster than a quarter turn a second'),
}

export const HORSE = {
  hoof_slide_cm_per_step: most(3, 20, 'human', 'foot-plant'),
  hoof_sink_cm: most(1.5, 8, 'chosen'),
}

/// The categories of the headline scores, in the order they are shown.
export const CATEGORIES = [
  ['feet', 'Foot contact'], ['gait', 'Gait realism'], ['body', 'Root and balance'], ['snap', 'Snappiness'], ['response', 'Responsiveness'],
  ['transition', 'Transition shape'], ['pose', 'Pose validity'], ['camera', 'Camera framing'], ['others', 'Others (people, horses)'],
]
