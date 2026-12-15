// The animation audit's advice (harness/docs/anim.md, "Recommendations"): the report's findings
// turned into what the player sees, the likely cause, where to look, a good pattern to copy, a
// rough size and a priority. It is all tables, read by `recommend`:
//
//   BAD       the value at which a `lower` measure starts to show (ranks "Worst today" too)
//   LOW       where a `near` measure starts to show: too little, or outside a band (lean, sway)
//   IGNORE    findings that are not faults (a jump's float is the jump)
//   RULES     measure -> what the player sees, the likely cause, the fix, the size
//   OWNERS    check prefix -> the code that poses it, how often a player sees it, and notes that
//             sharpen a rule for that code (a cause found by reading it, a pattern to copy)
//   EXPOSURE  how often a player sees an owner's actions, as a weight
//
// None of it changes a measure, a tolerance or the baseline: it only reads a run. A new check
// needs a line in OWNERS and a new measure with a BAD or LOW line needs a rule: `node --test
// harness/anim` fails until they have one, and the report names any it meets without.

// ---------------------------------------------------------------- where it starts to show
// How bad a measure is today (chosen, not measured): the value at which each starts to show, so
// that value / that ranks unlike measures together.
export const BAD = {
  pose_pop_cm: 4, root_pop_cm: 4, rot_pop_deg: 12, parts_pop_cm: 4, body_pop_cm: 4, jerk_peak: 3000,
  foot_slide_cm_s: 8, foot_slide_peak_cm_s: 60, hoof_slide_cm_s: 8, sink_cm: 2, float_cm: 4,
  knee_backward_deg: 5, bone_stretch_pct: 3, wrist_in_trunk_cm: 2, shins_cross_cm: 2,
  hand_goal_max_cm: 4, grip_l_max_cm: 4, grip_r_max_cm: 4, seat_max_cm: 8, peg_l_max_cm: 8, peg_r_max_cm: 8,
  wheel_sink_cm: 2, wheel_float_cm: 3, hoof_wheel_sink_cm: 3, feet_sink_cm: 3, feet_float_cm: 5,
  drawn_off_max_cm: 25, facing_lag_max_deg: 40, screen_off_pct: 5,
  fig_pop_ratio: 4, frame_pop_ratio: 4, timeouts: 0.5, frames_off_step: 0.5,
  clip_max_cm: 4, clip_frames_pct: 5, bow_max_deg: 35, bow_held_s: 0.4, hip_drop_cm: 15, carried_glide_s: 0.05, carried_glide_peak_cm_s: 100,
}
export const badOf = (x) => BAD[x.name] ?? (/\.(pose|root)_pop_cm$/.test(x.name) ? 4 : /\.rot_pop_deg$/.test(x.name) ? 12 : null)

// How the `near` measures are judged, and on which checks (the first line whose `measure` and
// `checks` match): under `lo` it starts to show as too little; with a `hi` too, outside the
// band from `lo` to `hi` (too little or too much). `also` keeps a lean to the checks that turn
// (a cruise's lean ratio over a few wobbles says nothing).
//
// A bike leans to balance its turn (a lean ratio of 1). A four-wheeler (the tractor, the quad,
// the mobility scooter; the dumper too, when it has checks) does not: it rolls a little out of
// the turn on its springs, and what reads is its rider leaning into it, a little.
const TURNS = /(\.turn\.|\.weave$|\.ride$|\.drive$|\.npc\.rider$|\.npc\.lad_riding$)/
export const FOUR_WHEELS = /^(scooter\.|farm\.|npc\.folk\.scooter_rider$)/
export const LOW = [
  // the machine's own roll: a four-wheeler's a little out of the turn
  { measure: 'lean_ratio', checks: FOUR_WHEELS, also: TURNS, lo: -0.12, hi: -0.05 },
  // the rider's lean into the turn on a four-wheeler: a little
  { measure: 'body_lean_ratio', checks: FOUR_WHEELS, also: TURNS, lo: 0.1, hi: 0.3 },
  // the bike's own lean, and its rider's
  { measure: 'lean_ratio', checks: /^moto\./, also: TURNS, lo: 0.5 },
  { measure: 'body_lean_ratio', checks: /^moto\./, also: TURNS, lo: 0.3 },
  // his own movement on it: anything ridden but sat still
  { measure: 'rider_sway_rms_deg', checks: /^(moto|scooter|farm|npc\.folk\.scooter_rider)/, not: /\.sat_still$/, lo: 0.3 },
]
export const lowOf = (x) => LOW.find((l) => l.measure === x.name && l.checks.test(x.check) && (!l.also || l.also.test(x.check)) && !(l.not && l.not.test(x.check))) || null
// how far outside its band a `near` measure is, as "times past its line": one-sided, the line
// over the value; with a band, 1 at its edge and one more each band's width past it
const lowRatio = (l, v) => (l.hi == null
  ? Math.min(LOW_CAP, l.lo / Math.max(v, l.lo / LOW_CAP))
  : v < l.lo ? Math.min(LOW_CAP, 1 + (l.lo - v) / (l.hi - l.lo)) : v > l.hi ? Math.min(LOW_CAP, 1 + (v - l.hi) / (l.hi - l.lo)) : 0)
// a `near` measure with none of it at all counts as this many times past its line
export const LOW_CAP = 4

// A contact off by the same amount all the time (its mean within 5% of its most) is an offset
// between the rig's point and the prop's: a number to correct, cheap even when it is under the
// line. From this many cm it is a finding at the line (severity 1).
export const STEADY = { min_cm: 1, measure: /^(grip_[lr]|seat|peg_[lr]|hand_goal)_max_cm$/ }

// Not faults: shown nowhere in the advice.
export const IGNORE = [
  { checks: /^foot\.(jump|roll)\./, measure: /^float_cm$/, why: 'a jump or a roll is off the ground by design' },
  { checks: /^foot\.(swim|ladder)\./, measure: /^(float_cm|sink_cm)$/, why: 'in the water there is no ground under him' },
  { checks: /^foot\.mantle\./, measure: /^float_cm$/, why: 'the jump at the wall' },
  { checks: /^fight\.slip$/, measure: /^hip_drop_cm$/, why: 'a slip with no side to it is a duck (`boxing.rs` `pose_aimed`, `f.slip` 3: `crouch` + 0.3): the hips come down by design' },
]

// ---------------------------------------------------------------- exposure
// How often a player sees it: everyday movement and riding most, a rare gesture least.
export const EXPOSURE = { core: 3, often: 2, sometimes: 1, rare: 0.5 }

// ---------------------------------------------------------------- measure -> cause
// `sees(x, c)`: the player's words for it (x: the finding; c.get(name) another measure of the
// same check). First match wins, so the specific rules come before the general ones. `rank(x, c)`,
// where given, is the value the finding is ranked by instead of its own (the measure is not
// changed): a contact off for a frame or two while a blend takes the hand to a new target is
// ranked by its mean.
const transient = (meanName) => (x, c) => {
  const mean = c.get(x.name.replace(/_max_cm$/, meanName))
  return mean != null && mean < 0.3 * x.value ? mean : x.value
}
const f = (v) => (Math.abs(v) >= 100 ? v.toFixed(0) : Math.abs(v) >= 10 ? v.toFixed(1) : v.toFixed(2))
const where = (x) => (x.at ? ` (${x.at})` : '')
const mark = (x) => x.name.split('.')[0]
// the point named in `at` ("f6 hand_l") in plain words ("his left hand")
const SIDE = { l: 'left', r: 'right' }
const part = (x, or) => {
  const m = /^f\d+ ([a-z]+?)(?:_(top|l|r))?$/.exec(x.at || '')
  if (!m) return or
  const name = { fore: 'forearm', upper: 'upper arm', sole: 'foot' }[m[1]] ?? m[1]
  return `his ${SIDE[m[2]] ? `${SIDE[m[2]]} ` : ''}${name}`
}

export const RULES = [
  {
    id: 'harness', family: 'harness', measure: /^(timeouts|frames_off_step)$/, size: 'small',
    sees: (x) => `nothing yet: the check itself did not play as written (${x.name} ${f(x.value)}${where(x)})`,
    cause: 'a wait in the play never came, or the screen layer stepped the game unevenly, so the numbers may be of something else',
    fix: 'fix the play first (`core/src/render/animqa/checks.rs`, `harness/anim/screen.mjs`), then read the rest of the check',
  },
  {
    id: 'edge-pop', family: 'pops', measure: /^[a-z_]+\.(pose_pop_cm|root_pop_cm|rot_pop_deg)$/, size: 'medium',
    sees: (x) => `at the "${mark(x)}" change ${/root/.test(x.name) ? 'his whole body jumps' : /rot/.test(x.name) ? 'a joint whips round' : 'part of him snaps'} ${f(x.value)} ${x.unit} in one frame${where(x)}`,
    cause: 'a state boundary with no blend or transition: the pose (or where he is) switches from one state\'s to the next\'s in a frame',
    fix: 'blend across the change (`blend::Tween`, `Crossfade`), or let `blend::Inertia` take it out: is the joint in the `fast` mask, or is the root placed by `Settle::at`, which is never blended?',
  },
  {
    id: 'root-pop', family: 'pops', measure: /^root_pop_cm$/, size: 'medium',
    sees: (x) => `his whole body jumps ${f(x.value)} cm in one frame${where(x)}`,
    cause: 'the root is placed from something that steps: the simulation\'s position or the ground under him (a teleport, a step, a height taken at one point)',
    fix: 'find what moved the root that frame (`ANIMQA_DUMP=<check>`), then ease that height or move the simulation over several frames',
  },
  {
    id: 'pose-pop', family: 'pops', measure: /^(pose_pop_cm|fig_pop_ratio|frame_pop_ratio)$/, size: 'medium',
    sees: (x) => (x.name === 'pose_pop_cm' ? `${part(x, 'part of his body')} snaps ${f(x.value)} cm in one frame${where(x)}` : `the picture pops: one frame changes ${f(x.value)}x the usual${where(x)}`),
    cause: 'a pose switched in a frame: a key or a weight that steps, or an IK target that jumps',
    fix: 'ease the weight (`blend::Tween`, `blend::ease`) or let `blend::Inertia` catch it (keep the joint out of the `fast` mask)',
  },
  {
    id: 'turn-pop', family: 'pops', measure: /^rot_pop_deg$/, size: 'medium',
    sees: (x) => `${part(x, 'a joint')} whips round ${f(x.value)} degrees a frame faster in one frame${where(x)}`,
    cause: 'a joint-turn pop: an unblended keyframe, an angle that wraps at 180 degrees, or a two-bone solve whose twist flips',
    fix: 'look for a wrap (slerp the shortest way) and, in `people::reach`/`limb_frame`, a limb pointing along its `front` (its twist is then undefined)',
  },
  {
    id: 'jerk', family: 'pops', measure: /^jerk_(peak|rms)$/, size: 'small',
    sees: (x) => `${part(x, 'a hand or the head')} is kicked rather than moved (${f(x.value)} m/s3)${where(x)}`,
    cause: 'a curve with a kink: a ramp switched on or off at full rate, a key whose speed steps, a state\'s pose taken over in one frame on a joint left sharp (`fast`)',
    fix: 'ease the ends of the ramp (`blend::ease`, `smoother`) or spring the value (`blend::spring`) instead of setting it',
  },
  {
    id: 'slide', family: 'feet', measure: /^foot_slide(_peak)?_cm_s$/, size: 'medium',
    sees: (x) => `his feet skate while they are planted, ${f(x.value)} cm/s${x.name.includes('peak') ? ' at worst' : ' on average'}`,
    cause: 'the stride or the cycle rate does not match the ground speed: a planted foot is carried back slower or faster than he goes',
    fix: 'make the leg\'s swing follow speed over cycle rate so a planted foot stands still, or pin a planted foot (foot IK to where it came down, as the hooves are)',
  },
  {
    id: 'hoof-slide', family: 'feet', measure: /^hoof_slide(_peak)?_cm_s$/, size: 'medium',
    sees: (x) => `its feet skate on the ground, ${f(x.value)} cm/s`,
    cause: 'the gait cycle does not match the ground speed and nothing pins a planted foot',
    fix: 'pin a planted foot where it came down until it lifts',
    copy: '`beasts/hooves.rs` (`Rule::Plant`): a hoof that is down stays where it came down',
  },
  {
    id: 'sink', family: 'feet', measure: /^(sink_cm|float_cm)$/, size: 'medium',
    sees: (x) => (x.name === 'sink_cm' ? `his foot goes ${f(x.value)} cm into the ground${where(x)}` : `he hovers ${f(x.value)} cm over the ground${where(x)}`),
    cause: 'the soles are not set on `footing::at` under them (the figure stands at one height, so a slope, a step or a kerb goes through or under a foot), or the wrong surface is asked',
    fix: 'ask `footing::at` under each sole and put the foot there (leg IK for the difference, `feet_up` for the floor)',
  },
  {
    id: 'wheel', family: 'wheels', measure: /^(wheel_sink_cm|wheel_float_cm|hoof_wheel_sink_cm|hoof_wheel_float_cm)$/, size: 'medium',
    sees: (x) => (/sink/.test(x.name) ? `a wheel goes ${f(x.value)} cm into the road${where(x)}` : `its wheels hover ${f(x.value)} cm over the road${where(x)}`),
    cause: 'the machine stands on the ground under one point (its middle) and is tilted by the slope there, not by what is under each wheel: a rise under one wheel goes through it',
    fix: 'sample `footing::at` under each wheel\'s contact and set the height and pitch (and roll) from those',
    copy: '`render/cars.rs` `car_frame`: a car is lifted and tipped by what is under its tyres (`Car::lift`)',
  },
  {
    id: 'feet-ground', family: 'feet', measure: /^(feet_sink_cm|feet_float_cm)$/, size: 'medium',
    sees: (x) => `its feet ${/sink/.test(x.name) ? 'go into' : 'hover over'} the ground by ${f(x.value)} cm`,
    cause: 'the animal stands at one height, its legs not reaching for `footing::at` under each foot, or the wrong surface is asked',
    fix: 'set the body by what is under its fore and hind feet and reach each leg to the ground under it',
    copy: '`beasts::stance` (body from the ground under the fore and hind feet) and `beasts/hooves.rs`',
  },
  {
    id: 'knee', family: 'joints', measure: /^knee_backward_deg$/, size: 'small',
    sees: (x) => `a knee folds past what a knee does (${f(x.value)} degrees)${where(x)}`,
    cause: 'knee past its range: an IK target out of reach or a degenerate solve (the knee flips through straight), or a keyed knee bend past ~150 degrees',
    fix: 'clamp the knee bend and keep the foot\'s target within the leg\'s reach; look at the keyed leg tracks',
  },
  {
    id: 'stretch', family: 'joints', measure: /^bone_stretch_pct$/, size: 'small',
    sees: (x) => `a limb stretches or squashes ${f(x.value)}%${where(x)}`,
    cause: 'a bone node is scaled, or an IK places a joint off the bone\'s length',
    fix: 'keep scale off the limb nodes; solve with the bone\'s own lengths',
  },
  {
    id: 'wrist-in', family: 'joints', measure: /^wrist_in_trunk_cm$/, size: 'small',
    sees: (x) => `a hand goes ${f(x.value)} cm into his own body${where(x)}`,
    cause: 'a hand target inside the trunk, or an elbow pole pointing in',
    fix: 'move the target out of the body or turn the elbow\'s pole outward',
  },
  {
    id: 'shins', family: 'joints', measure: /^shins_cross_cm$/, size: 'small',
    sees: (x) => `his shins pass through each other${where(x)}`,
    cause: 'the legs\' splay or stance crosses the feet',
    fix: 'keep the feet apart: the splay and the stance\'s foot offsets',
  },
  {
    id: 'hand-goal', family: 'contact', measure: /^hand_goal_max_cm$/, size: 'small', rank: (x, c) => transient('_mean_cm')({ ...x, name: 'hand_goal_max_cm' }, c),
    sees: (x, c) => `his hands miss what they hold by ${f(x.value)} cm${where(x)}${c.get('hand_goal_mean_cm') != null ? ` (${f(c.get('hand_goal_mean_cm'))} cm on average)` : ''}`,
    cause: 'the target is out of reach (`reach` stops at the arm\'s length), the IK weight is under 1, or the target is a frame behind the thing as drawn',
    fix: 'keep targets within `ELBOW + HAND` of the shoulder; pose the hands after what they hold is placed',
  },
  {
    id: 'contact', family: 'contact', measure: /^(grip_[lr]|seat|peg_[lr])_max_cm$/, size: 'small', rank: transient('_mean_cm'),
    sees: (x, c) => {
      const part = { grip_l: 'left hand', grip_r: 'right hand', seat: 'backside', peg_l: 'left foot', peg_r: 'right foot' }[x.name.replace(/_max_cm$/, '')]
      const mean = c.get(x.name.replace(/_max_cm$/, '_mean_cm'))
      return `his ${part} is ${f(x.value)} cm off its ${/grip/.test(x.name) ? 'grip' : /seat/.test(x.name) ? 'seat' : 'peg'}${mean != null ? ` (${f(mean)} cm on average: ${mean >= 0.7 * x.value ? 'all the time' : 'now and then'})` : ''}`
    },
    cause: 'contact gap: the rig\'s contact point and the prop\'s are offset (the `Astride` seat, pegs and bars against the model), or, when only now and then, a moment where the contact is let go or lags',
    fix: 'line up the rider\'s points with the model\'s (assets/*.py); if it comes and goes, see when (`ANIMQA_DUMP=<check>`): a foot put down at a stop counts, a lag does not',
  },
  {
    id: 'animal-pop', family: 'pops', measure: /^(parts_pop_cm|body_pop_cm)$/, size: 'medium',
    sees: (x) => `the animal ${x.name === 'body_pop_cm' ? 'jumps as a whole' : 'snaps a part'} ${f(x.value)} cm in one frame${where(x)}`,
    cause: 'an act or a gait switched without a blend, or the body set at a height that steps',
    fix: 'cross-fade between acts; ease the body\'s height',
    copy: '`beasts::animate_horse`: its gaits are blended',
  },
  {
    id: 'drawn-off', family: 'facing', measure: /^drawn_off_max_cm$/, size: 'small',
    sees: (x) => `he is drawn ${f(x.value)} cm from where he really is${where(x)}`,
    cause: 'a blend or a pose moves the root away from the simulation\'s position',
    fix: 'take the root on foot from `Settle::at`; keep a blend off the root\'s travel',
  },
  {
    id: 'facing', family: 'facing', measure: /^facing_lag_max_deg$/, size: 'small',
    sees: (x) => `he faces ${f(x.value)} degrees off the way he is going${where(x)}`,
    cause: 'the body turns slower than he changes direction (`sim/moves.rs` `turn_to`, `Rule::Turn`)',
    fix: 'turn the body at a rate fit for the move, or move the way he faces',
  },
  {
    id: 'screen-off', family: 'camera', measure: /^screen_off_pct$/, size: 'small',
    sees: (x) => `he is off the picture ${f(x.value)}% of the time`,
    cause: 'the camera does not keep him in frame for this action (`sim/camera.rs`)',
    fix: 'frame the action (`Rule::Camera`)',
  },
  {
    // the rider's lean: the lean finding on every machine (a four-wheeler's headline)
    id: 'lean', family: 'lean', measure: /^body_lean_ratio$/, size: 'medium',
    sees: (x, c) => `${x.low?.hi != null && x.value > x.low.hi ? 'he throws himself into the turn like a bike rider' : 'he sits bolt upright through the turn'}: his lean is ${f(x.value)}x what the turn needs${x.low?.hi != null ? ` (a rider on four wheels leans in by ${x.low.lo} to ${x.low.hi})` : ''}; the machine's ${f(c.get('lean_ratio') ?? 0)}x`,
    cause: 'the posing does not read the turn rate: nothing leans the rider by v x turn rate',
    fix: 'lean him into the turn by a share of atan(v w / g), on a spring so he goes over and comes back without a kink',
  },
  {
    // the machine's own lean (or roll): a bike's to balance, a four-wheeler's a little out
    id: 'machine-lean', family: 'lean', measure: /^lean_ratio$/, size: 'medium',
    sees: (x) => (x.low?.hi == null
      ? `the machine leans ${f(x.value)}x what the turn needs: it goes round bolt upright`
      : x.value > 0 ? `the machine leans into the turn like a bike (${f(x.value)}x), where four wheels roll a little out of it (${x.low.lo} to ${x.low.hi})`
        : x.value > x.low.hi ? `the machine stays bolt upright through the turn (${f(x.value)}x), where four wheels roll a little out of it (${x.low.lo} to ${x.low.hi})`
          : `the machine rolls out of the turn too far (${f(x.value)}x, ${x.low.lo} to ${x.low.hi} expected)`),
    cause: 'the machine\'s lean does not follow the turn: nothing leans it by v x turn rate',
    fix: 'lean it into the turn by atan(v w / g) on a spring (a bike), or roll it a little out by the same pull (four wheels)',
  },
  {
    id: 'sway', family: 'sway', measure: /^rider_sway_rms_deg$/, size: 'medium',
    sees: (x) => `he rides like a statue: ${f(x.value)} degrees of movement on it`,
    cause: 'no secondary motion: the rider is posed rigidly in the machine\'s frame',
    fix: 'add a layer that sways him with the machine\'s lean, pull, brake and bumps, on springs (and a glance about now and then)',
  },
  {
    // two men of a fight through each other (`measure::clip`): a head or a fist in the other's
    // trunk or head; 2 cm is a fist on him, at his surface, so from 4 it is in him
    id: 'apart', family: 'apart', measure: /^clip_(max_cm|frames_pct)$/, size: 'medium',
    sees: (x, c) => {
      const max = x.name === 'clip_max_cm' ? x.value : c.get('clip_max_cm')
      const m = /^f\d+ (his|other's) (head|fist_l|fist_r) in (trunk|head)$/.exec(x.at || '')
      const what = m ? `${m[1] === 'his' ? 'his' : 'the other man\'s'} ${{ head: 'head', fist_l: 'left fist', fist_r: 'right fist' }[m[2]]} goes into the ${m[1] === 'his' ? 'other man\'s' : 'his'} ${m[3]}` : 'the two men go through each other'
      return x.name === 'clip_max_cm'
        ? `${what}, ${f(x.value)} cm deep${x.at ? ` (${/^f\d+/.exec(x.at)[0]})` : ''}`
        : `the two men are through each other ${f(x.value)}% of the time they are together${max != null ? ` (${f(max)} cm at the deepest)` : ''}`
    },
    cause: 'the heads and fists are kept out of the other man only by `boxing.rs` `apart` (the rule `apart`) against `aim::Body`, the man the blow is aimed at as he stood when it was taken (`fight.rs` `aim_of_him`, `aim_of_man`): between blows there is no aim and nothing keeps them apart, a man beside the one aimed at is not looked at, and a body moved after the aim (a lunge, a knock, the other man walking in) goes into a pose that was clear of where he was',
    fix: 'see who goes into whom at the frame given (`ANIMQA_DUMP=<check>`); keep the men apart where they are moved (the fight\'s footwork, `fight.rs` `fighter_update`: no nearer than their trunks allow), and apply `apart` against the man in front whether or not a blow is thrown',
  },
  {
    // bowed over on his feet (`measure::bow`): the trunk's lean off upright, how long it stays
    // past 25 degrees, and how far the hips come down from where he started
    id: 'bow', family: 'bow', measure: /^(bow_max_deg|bow_held_s|hip_drop_cm)$/, size: 'medium',
    sees: (x) => (x.name === 'bow_max_deg' ? `he bends over at the waist ${f(x.value)} degrees${where(x)}`
      : x.name === 'bow_held_s' ? `he stays bowed over for ${f(x.value)} s${x.at ? ` (${x.at})` : ''}`
        : `his hips sink ${f(x.value)} cm from where he stood${where(x)}: his knees give`),
    cause: 'the fight\'s trunk and knees are sums held as long as what asked for them (`boxing.rs` `pose_aimed`: the guard\'s `lean` and `crouch`, and on top the block\'s, a daze\'s, a stagger\'s, a blow\'s and a punch\'s lean in behind it, `swing`), drawn by `people::pose_figure` (`crouch` as a knee bend, the hips straight down): where several come at once, or a stagger or a daze lasts, he is left bent over or sunk on his knees',
    fix: 'cap the sum of the lean and the crouch at a fighting stance\'s and bring each back as its cause ends (a stagger\'s and a blow\'s ease out); a man hit low stays on his feet and comes back up to his guard',
  },
  {
    // carried on stiff legs (`measure::carried`): both feet on the ground going along with him
    // at 0.7 of his speed or more while he goes over 1 m/s; 100 cm/s is a skate anybody sees
    id: 'glide', family: 'glide', measure: /^carried_glide(_s|_peak_cm_s)$/, size: 'medium',
    sees: (x, c) => (x.name === 'carried_glide_s'
      ? `he is carried along on both feet, sliding with him like a board, for ${f(x.value)} s${c.get('carried_glide_peak_cm_s') != null ? ` (at up to ${f(c.get('carried_glide_peak_cm_s'))} cm/s)` : ''}`
      : `he is carried along on both feet, sliding with him like a board, at ${f(x.value)} cm/s${where(x)}`),
    cause: 'the body is moved by something that does not step: a knock (the simulation\'s `kx`, `kz`: a blow\'s push, the lunge behind a punch, `Rule::Lunge`) or the fight\'s footwork (`fight.rs` `fighter_turn`: in and out, and a strafe at 0.7 of his speed to the side) carry him while the legs keep the stance (`boxing::BoxPose::feet` steps only for a knock it was told of, `Fighter::shuffle`), so both feet go with him',
    fix: 'step: whatever carries him over about 1 m/s starts a shuffle (`Fighter::shuffle`) or the gait\'s stride, so one foot is planted and the other goes out ahead; or pin the planted feet and let the legs reach to them',
    copy: '`boxing.rs` `Fighter::shuffle` and `feet` (the rule `planted`): a man knocked back steps as far as the knock takes him, a foot at a time',
  },
]

// ---------------------------------------------------------------- check prefix -> code
// The longest prefix wins. `look` is [file, ...functions] (the test checks they are there);
// `notes[rule]` sharpens a rule for this code: a cause found by reading it, the fix, a size, a
// good pattern elsewhere to copy. Its findings are grouped by the rules' family; `families` folds
// one family into another, `merge` puts them all in one group, `head` says which rules tell the
// group first (one cause behind several measures).
const SCOOT_LIFE = '`render/scooters.rs` `Life` and `sway` (`Rule::Scootlife`): a scooter rider sits into the turn, against the pull and the brake, jogged by the flags, his head looking about'
const BIKE_LEAN = 'the bike\'s lean: `sim/moto.rs` (`LEAN_W`, `LEAN_Z`: a spring to atan(v w / g)), drawn by `render/motos.rs` `moto_frame`'
const GAIT = {
  slide: { cause: 'the swing (`amp`, `knee_swing` in `people::pose_figure`, the sprint\'s `moves::sprint`) and the cycle rate (`sim/people.rs` `gait_rate`) are separate curves of speed; where they do not match, a planted foot is carried back at a speed other than his' },
}
export const OWNERS = [
  {
    id: 'gait', prefixes: ['foot.idle', 'foot.run', 'foot.sprint', 'foot.side_step'], exposure: 'core', what: 'standing, the run and the sprint',
    look: [['core/src/render/people.rs', 'pose_figure', 'leg_angles'], ['core/src/sim/people.rs', 'gait_rate'], ['core/src/render/moves.rs', 'sprint']],
    notes: { slide: GAIT.slide },
  },
  {
    id: 'turning', prefixes: ['foot.turn_spot', 'foot.run.turn', 'foot.run.circle', 'foot.sprint.circle'], exposure: 'core', what: 'turning on the spot and on the move',
    look: [['core/src/sim/moves.rs', 'turn_to'], ['core/src/render/people.rs', 'pose_figure', 'leg_angles']],
    notes: {
      slide: { cause: 'the figure is turned as a whole about his middle (its heading, `turn_to`), so a foot that is down is swept round with him; on the move the gait\'s swing and `gait_rate` do not follow the slower speed of a turn either', fix: 'step round: pin a planted foot while the heading turns and move it in steps (a turn-in-place step), and on the move scale the stride to the speed round the curve', size: 'large' },
    },
  },
  {
    id: 'jump', prefixes: ['foot.jump'], exposure: 'often', what: 'the jumps',
    look: [['core/src/render/moves.rs', 'pose', 'air', 'land', 'crouch']],
    notes: Object.fromEntries(['pose-pop', 'edge-pop', 'turn-pop', 'jerk'].map((r) => [r, {
      cause: '`render/moves.rs` `pose` goes to each state\'s shape (`crouch`, `air`, `land`) by a first-order lag, `st.pose.mix(&target, dt * 22)`: it starts at full speed, so at the take-off the arms, flung to 2.6 rad overhead by `air`\'s rise, cover over a third of the way in the first frame, and the joints are left sharp (`player_fast`)',
      fix: 'move the shape on a critically damped spring (`blend::spring`, per channel) so it starts from rest, or ease each new target in (`blend::Tween`)',
    }])),
  },
  {
    id: 'roll', prefixes: ['foot.roll'], exposure: 'often', what: 'the rolls',
    look: [['core/src/render/moves.rs', 'pose', 'tuck'], ['core/src/render/people.rs', 'player_fast']],
    notes: Object.fromEntries(['pose-pop', 'edge-pop', 'root-pop', 'turn-pop', 'jerk'].map((r) => [r, {
      cause: 'the roll turns the whole figure once round its ball (`render/moves.rs` `pose`: `spin` over 0.05 to 0.86 of it, `ball` let go from 0.8) and its shape is taken at no less than 0.6 a frame (`k.max(0.6)`) with the joints left sharp (`player_fast`), so where the spin stops and the ball opens the head\'s path turns a corner, and at the roll\'s end the shape\'s rate drops in a frame from 0.6 to about 0.37 (`k.max(0.6)` holds only while rolling)',
      fix: 'overlap the end of the spin with the opening of the ball and ease both out (`smoother`), and let the shape follow at the usual rate once the ball is open',
    }])),
  },
  {
    id: 'crouch', prefixes: ['foot.crouch'], exposure: 'often', what: 'the crouch and the crouch-walk',
    look: [['core/src/render/people.rs', 'pose_figure', 'player_on_foot']],
  },
  {
    id: 'mantle', prefixes: ['foot.mantle'], exposure: 'often', merge: true, head: ['root-pop', 'pose-pop'], what: 'climbing onto a wall or a car',
    look: [['core/src/sim/moves.rs', 'foot_vertical'], ['core/src/render/moves.rs', 'pose']],
    notes: Object.fromEntries(['edge-pop', 'root-pop', 'pose-pop', 'turn-pop', 'jerk', 'slide', 'sink', 'facing', 'drawn-off', 'hand-goal'].map((r) => [r, {
      cause: 'nothing poses the climb: `sim/moves.rs` `foot_vertical` puts him on the top in the frame he meets the face (`MANTLE`: x, z and y set to the top at once), and on foot the root is drawn where the simulation has him (`blend::Settle::at`), which is never blended',
      fix: 'a climb: in the simulation take him up over 0.4 to 0.6 s, and pose it in `render/moves.rs` (hands to the top, a knee up, the hips over)',
      size: 'large',
    }])),
  },
  {
    id: 'ground', prefixes: ['foot.slope', 'foot.steps'], exposure: 'sometimes', what: 'slopes and steps',
    look: [['core/src/render/people.rs', 'pose_figure', 'feet_up'], ['core/src/sim/moves.rs', 'foot_vertical']],
  },
  {
    id: 'water', prefixes: ['foot.swim', 'foot.ladder'], exposure: 'rare', what: 'swimming and out by a ladder',
    look: [['core/src/render/people.rs', 'player_on_foot'], ['core/src/sim/moves.rs', 'foot_vertical']],
  },
  {
    id: 'sit', prefixes: ['foot.sit'], exposure: 'sometimes', what: 'sitting down and getting up',
    look: [['core/src/render/people.rs', 'seat_fade', 'seat_pose_w', 'stay_pose']],
  },
  {
    id: 'carry', prefixes: ['foot.carry_bale'], exposure: 'sometimes', what: 'carrying a bale',
    look: [['core/src/render/people.rs', 'hang_bale', 'player_on_foot']],
  },
  {
    id: 'gesture', prefixes: ['act.', 'talk.'], exposure: 'rare', what: 'the gestures and story actions',
    look: [['core/src/gesture.rs', 'body'], ['core/src/render/people.rs', 'pose_figure', 'pose_limbs']],
  },
  {
    id: 'punch', prefixes: ['fight.punch', 'fight.guard_up', 'fight.block', 'fight.shove', 'fight.slip', 'fight.stand_down', 'fight.footwork'], exposure: 'often', what: 'his punches, guard and footwork',
    look: [['core/src/boxing.rs', 'pose_aimed', 'swing'], ['core/src/render/people.rs', 'pose_limbs', 'reach', 'limb_frame', 'fight_fast']],
    notes: {
      'pose-pop': { cause: 'the punch\'s hand runs to the end of its path at full speed and stops there in a frame (`boxing.rs` `swing`; the jab\'s elbow moves 7 cm a frame, then none), and the arms are left sharp (`fight_fast`)', fix: 'let the hand slow over its last frame or two at full stretch (an ease-out on the swing\'s last part), keeping the snap of the start' },
      'turn-pop': { cause: 'the punching arm is solved by `people::reach` with `front` = (0, 0.3, 1) (`pose_limbs`); thrown straight out, the forearm points almost along `front`, `limb_frame` loses the axis it twists by and falls back to another, so the forearm rolls round in a frame, the same frame the hand reaches full stretch and stops dead (`boxing.rs` `swing`: the jab\'s elbow moves 7 cm a frame, then none); the arms are in the `fast` mask (`fight_fast`), so `blend::Inertia` leaves it sharp', fix: 'give `reach` a twist reference that is never along the forearm (the elbow\'s pole, or the hand\'s up), or carry the last twist forward when it degenerates' },
    },
  },
  {
    id: 'hit', prefixes: ['fight.hit_by', 'fight.npc.throws'], exposure: 'sometimes', what: 'taking a punch, a man throwing one',
    look: [['core/src/boxing.rs', 'pose_aimed', 'blow', 'swing'], ['core/src/render/people.rs', 'pose_limbs', 'reach']],
  },
  {
    // (him, fighting officers: `fight.police.crowd` four of them by himself, `box auto`; the two
    // close ones his shove and body shot into one; the other man recorded is the officer)
    id: 'police-fight', prefixes: ['fight.police.crowd', 'fight.police.shove_close', 'fight.police.body_close'], exposure: 'often', what: 'his fight with the police',
    look: [['core/src/boxing.rs', 'pose_aimed', 'swing', 'apart', 'shove_to'], ['core/src/fight.rs', 'box_auto', 'aim_of_him'], ['core/src/render/people.rs', 'player_on_foot', 'pose_limbs', 'fight_fast']],
    notes: {
      // (read from `ANIMQA_DUMP=fight.police.crowd`, 2026-12-15: his root is at the world's
      // origin from f695 to the end)
      ...Object.fromEntries(['hand-goal', 'slide'].map((r) => [r, {
        cause: 'in `fight.police.crowd` not a fault of his: the officers\' truncheons put him on the floor and he is nicked (`Sim::floored_by_the_police`; `step_heat` ends the run 1.3 s on, `end_run(true)`), and at f695 the run is over, his root is put at the world\'s origin and his figure left where he fell, 57 m from it; the play goes on recording to the end, so the hands\' goal (`measure::hand_goals`, read against that root: 5749 cm) and the heel\'s jump in that frame (1670 cm/s) are of the ended run',
        fix: 'fix the play first (`core/src/render/animqa/checks.rs`, `police-crowd`): end its window where he is nicked, or keep him from being nicked there (`dev nonick 1`); then read what is left',
        size: 'small',
      }])),
      apart: { cause: 'his fists and head, and an officer\'s, are kept out of the other man only while a blow is thrown and only against the man it is aimed at (`fight.rs` `aim_of_him`, `man_in_front`; `aim_of_man` for an officer\'s; `boxing.rs` `apart`), and a shove\'s hands go flat on the man\'s chest a fist short of it (`shove_to`) as he stood when the aim was taken: an officer walking in on him (`fight.rs` `fighter_turn`, at up to 3.7 m/s), a blow\'s knock or one beside the one aimed at is not kept out' },
    },
  },
  {
    // (an officer: squared up to him with his truncheon out, `police.truncheon.*` the last one
    // put down, `fight.police.officer` the one he fights)
    id: 'police', prefixes: ['fight.police.officer', 'police.truncheon'], exposure: 'often', what: 'the police officers with their truncheons',
    look: [['core/src/truncheons.rs', 'up_to_him', 'guard', 'stick'], ['core/src/boxing.rs', 'pose_aimed', 'swing'], ['core/src/fight.rs', 'fighter_update', 'fighter_turn'], ['core/src/render/people.rs', 'sync_humans', 'hold_truncheon', 'pose_limbs', 'leg_angles']],
    notes: {
      slide: { cause: 'squared up, an officer is moved by the fight (`fight.rs` `fighter_update`: round to his place in the circle at up to 3.7 m/s; `fighter_turn`: in and out, and a strafe at 0.7 to the side) through `Sim::move_human`, whose phase runs the forward stride (`gait_rate`), while `fighter_update` keeps him turned to the man: a strafe or a circle swings the legs fore and aft while he goes sideways, and the fight\'s crouch (`BoxPose::crouch`) shortens them', fix: 'square up on a side-step: while the fight moves him, step the feet along the way he goes in his own frame (a shuffle, `Fighter::shuffle`), not the gait\'s stride' },
      glide: { cause: 'the knock behind a blow and the lunge behind his swing (`Rule::Lunge`, `h.kx`, `h.kz`) move an officer in `Sim::move_human` without counting in his speed, so his legs neither stride nor step and both feet go with him' },
    },
  },
  {
    id: 'police-chase', prefixes: ['police.truncheon.chase'], exposure: 'often', what: 'an officer running after him',
    look: [['core/src/sim/police.rs', 'cop_update'], ['core/src/render/people.rs', 'sync_humans', 'pose_figure', 'leg_angles', 'hold_truncheon'], ['core/src/sim/people.rs', 'gait_rate']],
    notes: { slide: GAIT.slide },
  },
  {
    // (an officer put down by fists, drawn as the fall's pose, not a ragdoll's physics)
    id: 'police-down', prefixes: ['fight.police.officer_down'], exposure: 'sometimes', what: 'an officer put down by his fists',
    look: [['core/src/render/people.rs', 'floor_gait', 'sync_humans', 'fall_fast'], ['core/src/truncheons.rs', 'floored_from'], ['core/src/ragdoll/fall.rs', 'body_from', 'stand_with']],
  },
  {
    id: 'floor', prefixes: ['fight.knocked_down', 'fight.get_up', 'fight.npc.knocked_down', 'fight.npc.get_up'], exposure: 'sometimes', what: 'knocked down and getting up',
    look: [['core/src/render/people.rs', 'floor_gait', 'pose_ragdoll'], ['core/src/render/blend.rs', 'scaled']],
  },
  {
    id: 'gun', prefixes: ['gun.'], exposure: 'sometimes', what: 'the gun',
    look: [['core/src/render/people.rs', 'pose_figure', 'pose_limbs']],
  },
  {
    id: 'board', prefixes: ['car.'], exposure: 'core', what: 'getting in and out of a car',
    look: [['core/src/render/people.rs', 'board_pose', 'sync_player'], ['core/src/sim/people.rs', 'update_board'], ['core/src/render/doors.rs']],
    notes: Object.fromEntries(['pose-pop', 'edge-pop', 'root-pop', 'knee'].map((r) => [r, {
      cause: '`board_pose` shapes him by the stage and its `k` (the hand to the handle, the fold, the duck, `SEAT_SINK`, drawn `SEAT_SCALE` smaller as he settles), but where he is comes from the simulation (`Sim::update_board`), so a pop at a stage\'s start (`in.root_pop_cm`) is his root moved there; the inside leg is folded by its own curve (`g.sit[near]`) ahead of the other',
      fix: 'see which part jumps at the frame given (`ANIMQA_DUMP=<check>`): a root moved by `update_board` wants easing there; a leg past its range wants the fold\'s thigh and knee kept together',
    }])),
  },
  {
    id: 'board-other', prefixes: ['scooter.get_on', 'scooter.get_off', 'farm.quad.get_on', 'farm.quad.get_off', 'farm.tractor.get_on', 'farm.tractor.get_off', 'trap.get_up', 'trap.get_down', 'trap.ride_along.get_up', 'trap.ride_along.get_down'], exposure: 'sometimes', what: 'getting on and off the scooter, the farm machines and the trap',
    look: [['core/src/render/people.rs', 'board_pose', 'sync_player']],
  },
  {
    id: 'seated', prefixes: ['car.hatch.sat', 'car.sedan.sat', 'car.van.sat', 'car.sports.sat', 'car.mini.sat', 'car.jeep.sat', 'car.pickup.sat', 'car.police.sat', 'car.horsebox.sat', 'car.bus.sat', 'car.drive'], exposure: 'core', what: 'sat at the wheel',
    look: [['core/src/render/people.rs', 'seated_gait', 'sync_player'], ['core/src/render/cars.rs', 'car_frame'], ['core/src/render/kerbspring.rs', 'frame'], ['core/src/render/drivelife.rs', 'drive_his']],
    notes: Object.fromEntries(['root-pop', 'jerk'].map((r) => [r, {
      cause: 'his root goes exactly as the car does (`seated_gait` in the car\'s frame), so a pop here is the car\'s own movement: a knock (the drive used to run into the walls at a street\'s end), or its lift by the kerbs under its tyres (on springs with the rule `kerbspring`: `render/kerbspring.rs`); his head and trunk sit to its pull, brake and turn (`render/drivelife.rs`, the rule `drivelife`)',
      fix: 'first see whether the play runs into something (`core/src/render/animqa/checks.rs`); if a knock should read, give his body a spring against the car\'s acceleration (the head and trunk thrown and coming back)',
      copy: '`render/scooters.rs` `Life`: braced against the pull, pitched by the brake (`BRACE`, `PITCH`)',
    }])),
  },
  {
    id: 'bike', prefixes: ['moto.'], exposure: 'core', what: 'riding the bike',
    // (the wheel in the rise and the bike's jump over it are one thing)
    families: { wheels: 'pops' }, head: ['wheel'],
    look: [['core/src/render/motos.rs', 'rider_gait', 'moto_frame', 'sync_motos'], ['core/src/sim/moto.rs']],
    notes: {
      wheel: { cause: '`render/motos.rs` `moto_frame` stands the bike on `c.footing()` under its middle and tilts it by the normal there; neither wheel asks what is under it, so a rise under the back wheel goes through the tyre' },
      'root-pop': { cause: 'the bike\'s frame (`moto_frame`) follows the ground under its middle, so a step in it (a kerb, a rise) lifts bike and rider in one frame; it goes with the wheel sinking into the same rise' },
      sway: { cause: '`render/motos.rs` `rider_gait` sets the rider\'s legs, hands and lean forward from the bars and the pitch only: nothing moves him with the lean, the throttle, the brake or the bumps (`g.tilt` is never set)', copy: SCOOT_LIFE },
      contact: { cause: 'the feet are folded to `Astride::pegs` from the hip by a two-bone solve with the figure\'s `KNEE` and `FOOT` lengths (`rider_gait`, `sit_legs`); the same 2.2 cm on every ride says one of those (or the peg point, `moto_surf`) is off by that much against the model, measured to the shin\'s end under the ankle; a foot put down at a stop (`dab`) also counts as off the peg', fix: 'see which way the sole misses the peg (`ANIMQA_DUMP=moto.cruise`) and correct the peg point or the fold\'s lengths' },
    },
  },
  {
    id: 'bike-mount', prefixes: ['moto.mount', 'moto.dismount', 'moto.hop_off'], exposure: 'often', what: 'getting on and off the bike',
    look: [['core/src/render/motos.rs', 'mount_gait', 'leg_ik', 'mount_dip'], ['core/src/sim/moto/mount.rs']],
    notes: {
      knee: { cause: 'over the bars from in front (`mount_gait`, `Way::Front`) the keys bend the knee 2.4 rad at most; a fold past that is the blending (`blend.rs` `Inertia`): a quick keyed move is a jump every frame, each restarting the blend from the last drawn and carried on the way it went (the rule `frontmount` draws it as posed instead)', fix: 'draw a quick keyed move as posed (`Gait::fast`) and keep its targets reachable', size: 'small' },
    },
  },
  {
    id: 'scooter', prefixes: ['scooter.', 'npc.folk.scooter_rider'], exposure: 'often', what: 'riding a mobility scooter',
    // (on four wheels the rider's lean and his sway are one finding, told by his lean)
    families: { sway: 'lean' }, head: ['lean', 'sway', 'machine-lean'],
    look: [['core/src/render/scooters.rs', 'scooter_gait', 'sway', 'sync_scooters', 'rider_frame'], ['core/src/render/motos.rs', 'rider_gait']],
    notes: {
      lean: { cause: 'a four-wheeler should not lean like a bike; what reads is the rider leaning in a little, and `Life` leans him less than that (`LEAN`, `LEAN_MOST`), and an old lad on his own scooter hardly at all', fix: 'lean him further into the turn (`LEAN`) with his head into it, to 0.1 to 0.3 of what a bike rider would', size: 'small', copy: BIKE_LEAN },
      'machine-lean': { cause: 'the scooter he rides is a car: `sim/cars.rs` rolls it by its sideways slip (`c.roll` toward `vl * 0.02`, at most 0.12 rad), not by the turn\'s pull (v x turn rate), so one that grips hardly rolls (`car_frame` draws it); an old lad\'s own scooter is drawn by `sync_scooters` turned by his heading alone (`rider_frame`), with no roll at all', fix: 'roll it out of the turn by the pull, about 0.05 to 0.12 of atan(v w / g), on a spring, in both', size: 'small' },
      contact: { cause: 'the rider is posed to the scooter\'s `Astride` by `motos::rider_gait`; `Life`\'s lean and pitch (`sway`) move the hips and chest but not the hands\' and feet\'s targets with them' },
    },
  },
  {
    id: 'farm', prefixes: ['farm.'], exposure: 'sometimes', what: 'the tractor and the quad',
    families: { sway: 'lean' }, head: ['lean', 'sway', 'machine-lean'],
    look: [['core/src/render/farmgfx.rs', 'quad_gait', 'tractor_gait', 'farm_rider'], ['core/src/render/motos.rs', 'rider_gait'], ['core/src/render/cars.rs', 'car_frame']],
    notes: {
      lean: { cause: 'a four-wheeler should not lean like a bike, but its rider should lean in a little; he is posed by `motos::rider_gait` (`quad_gait`, `tractor_gait`) with no lean of his own, so he rolls out with the machine', fix: 'lean the rider into the turn (`g.tilt`) by 0.1 to 0.3 of atan(v w / g), on a spring', copy: `${SCOOT_LIFE}; ${BIKE_LEAN}` },
      'machine-lean': { cause: '`sim/cars.rs` rolls a four-wheeler by its sideways slip (`c.roll` toward `vl * 0.02`, at most 0.12 rad), not by the turn\'s pull (v x turn rate): a slow machine that grips hardly slips, so it hardly rolls, and `car_frame` draws that roll', fix: 'roll it out of the turn by the pull, about 0.05 to 0.12 of atan(v w / g), on a spring', size: 'small' },
      sway: { cause: '`quad_gait` and `tractor_gait` are `motos::rider_gait` with a different duck and splay: nothing moves him with the machine', copy: SCOOT_LIFE },
      contact: { cause: 'the feet go to `Astride::pegs` (the footplates, the foot rests) through `motos::rider_gait`\'s fold, which is worked out for the bike\'s seat-to-peg reach; the same all the time, it is an offset between the `Astride` numbers (`farmgfx::astride`) and the model' },
    },
  },
  {
    id: 'trap', prefixes: ['trap.'], exposure: 'sometimes', what: 'the horse and trap',
    look: [['core/src/render/traps.rs', 'sync_trap', 'sync_animals'], ['core/src/render/drive.rs', 'on_box'], ['core/src/beasts.rs', 'animate_horse']],
  },
  {
    id: 'walker', prefixes: ['npc.walker'], exposure: 'often', what: 'the townspeople walking',
    look: [['core/src/render/people.rs', 'pose_figure', 'leg_angles'], ['core/src/sim/people.rs', 'gait_rate']],
    notes: { slide: GAIT.slide },
  },
  {
    id: 'folk', prefixes: ['npc.folk'], exposure: 'sometimes', what: 'the townsfolk with their things',
    look: [['core/src/render/folk.rs', 'hold_folk'], ['core/src/render/people.rs', 'pose_figure']],
    notes: { slide: GAIT.slide },
  },
  {
    id: 'horse', prefixes: ['animal.horse'], exposure: 'sometimes', what: 'a loose horse',
    look: [['core/src/beasts.rs', 'animate_horse'], ['core/src/beasts/hooves.rs'], ['core/src/render/traps.rs', 'sync_animals']],
  },
  {
    id: 'dog', prefixes: ['animal.dog'], exposure: 'rare', what: 'the coursing dog',
    look: [['core/src/beasts.rs', 'animate_dog'], ['core/src/render/traps.rs', 'sync_animals']],
  },
  {
    id: 'stray', prefixes: ['animal.stray'], exposure: 'sometimes', what: 'the stray dogs',
    look: [['core/src/beasts.rs', 'animate_stray'], ['core/src/render/strays.rs', 'sync']],
  },
  {
    id: 'sheep', prefixes: ['animal.sheep'], exposure: 'sometimes', what: 'the sheep',
    look: [['core/src/beasts.rs', 'animate_sheep'], ['core/src/render/traps.rs', 'sync_animals']],
  },
]

// a check's owner: the longest prefix; a screen check (`screen.<check>`) is its pose check's
export function ownerOf(check) {
  const c = check.startsWith('screen.') ? check.slice(7) : check
  let best = null, len = -1
  for (const o of OWNERS) for (const p of o.prefixes) if ((c === p || c.startsWith(p.endsWith('.') ? p : p + '.')) && p.length > len) { best = o; len = p.length }
  return best
}

export const ruleOf = (name) => RULES.find((r) => r.measure.test(name)) || null

// ---------------------------------------------------------------- findings
// severity: 1 at the line where it starts to show, one more each time it doubles past it (so a
// 30x pop does not drown everything else); priority = severity x exposure
const severity = (ratio) => 1 + Math.log2(ratio)

export function findings(run) {
  const byCheck = new Map()
  for (const x of run.values()) {
    if (!byCheck.has(x.check)) byCheck.set(x.check, new Map())
    byCheck.get(x.check).set(x.name, x.value)
  }
  const out = []
  for (const x of run.values()) {
    if (IGNORE.some((i) => i.checks.test(x.check) && i.measure.test(x.name))) continue
    let ratio = null
    const bad = x.better === 'lower' ? badOf(x) : null
    const rule = ruleOf(x.name)
    const ctx = { get: (n) => byCheck.get(x.check)?.get(n) }
    if (bad) ratio = (rule?.rank ? rule.rank(x, ctx) : x.value) / bad
    const low = x.better === 'near' ? lowOf(x) : null
    if (low) ratio = lowRatio(low, x.value)
    let steady = false
    if (!(ratio > 1) && STEADY.measure.test(x.name)) {
      const mean = ctx.get(x.name.replace(/_max_cm$/, '_mean_cm'))
      if (mean != null && mean >= STEADY.min_cm && mean >= 0.95 * x.value) { ratio = 1; steady = true }
    }
    if (ratio == null || !(ratio > 1 || steady)) continue
    const owner = ownerOf(x.check)
    const weight = owner ? EXPOSURE[owner.exposure] : EXPOSURE.sometimes
    out.push({ ...x, ratio, steady, low, sev: severity(ratio), priority: severity(ratio) * weight, owner, rule, ctx })
  }
  return out.sort((a, b) => b.priority - a.priority)
}

// ---------------------------------------------------------------- the section
// Grouped by owner and the rule's family (one cause in one piece of code: a pop, its jerk and
// its settle are one thing), or all of an owner's findings in one group where it says so
// (`merge`: the mantle's every number comes from one missing climb). A group is told by its
// headline: its worst finding, a jerk only where nothing else in it shows (a jerk is a pop's
// third derivative: it is the pop that says where to look).
export function recommend(run, { top = 10, rest = Infinity } = {}) {
  const all = findings(run)
  const unowned = [...new Set([...run.values()].map((x) => x.check).filter((c) => !ownerOf(c)))]
  const noRule = [...new Set(all.filter((x) => !x.rule).map((x) => x.name))]
  const groups = new Map()
  for (const x of all) {
    if (!x.rule) continue
    const k = `${x.owner?.id ?? x.check} ${x.owner?.merge ? '*' : x.steady ? 'offset' : x.owner?.families?.[x.rule.family] ?? x.rule.family}`
    if (!groups.has(k)) groups.set(k, { owner: x.owner, items: [] })
    groups.get(k).items.push(x)
  }
  const list = [...groups.values()].map((g) => {
    const head = (g.owner?.head || []).map((r) => g.items.find((x) => x.rule.id === r)).find(Boolean) || g.items.find((x) => x.rule.id !== 'jerk') || g.items[0]
    return { ...g, head, rule: head.rule, cause: head.steady ? 'steady offset' : head.rule.id.replace(/-/g, ' '), priority: g.items[0].priority }
  }).sort((a, b) => b.priority - a.priority || b.items.length - a.items.length)
  const noteOf = (g) => g.owner?.notes?.[g.rule.id] || {}
  const lookAt = (o) => o.look.map(([file, ...fns]) => `\`${file}\`${fns.length ? ` (${fns.map((n) => `\`${n}\``).join(', ')})` : ''}`).join('; ')
  const line = (x) => `\`${x.check}\` ${x.name} ${f(x.value)}${x.at ? ` ${x.at}` : ''}`
  const full = (g, i) => {
    const w = g.head, note = noteOf(g)
    const checks = [...new Set(g.items.map((x) => x.check))]
    const others = g.items.filter((x) => x !== w)
    const copy = note.copy || g.rule.copy
    return [
      `### ${i + 1}. ${g.owner?.what ?? w.check}: ${g.cause} (priority ${g.priority.toFixed(1)}, ${note.size || g.rule.size})`,
      '',
      `- **The player sees:** ${g.rule.sees(w, w.ctx)}, in \`${w.check}\`${checks.length > 1 ? ` and ${checks.length - 1} more check${checks.length > 2 ? 's' : ''}` : ''}.`,
      `- **Measured:** ${line(w)} ${w.unit}, ${w.steady ? `the same all the time (an offset; under where it starts to show, ${badOf(w)})` : `${f(w.ratio)}x ${w.low ? (w.low.hi == null ? `too little (starts to show under ${w.low.lo})` : `outside the expected ${w.low.lo} to ${w.low.hi} (${w.value < w.low.lo ? 'too little' : 'too much'})`) : `where it starts to show (${badOf(w)})`}`}${others.length ? `; also ${others.slice(0, 5).map(line).join('; ')}${others.length > 5 ? `; and ${others.length - 5} more` : ''}` : ''}.`,
      `- **Likely cause:** ${note.cause || g.rule.cause}.`,
      `- **Where to look:** ${g.owner ? lookAt(g.owner) : 'no owner: add one to `OWNERS` in harness/anim/recs.mjs'}.`,
      `- **Fix:** ${note.fix || g.rule.fix}.`,
      copy ? `- **Copy:** ${copy}.` : null,
      // (a lean group told by the rider's lean: the machine's own roll, where it is off too)
      g.rule.id === 'lean' && g.items.some((x) => x.rule.id === 'machine-lean') ? (() => {
        const m = g.items.find((x) => x.rule.id === 'machine-lean'), n = g.owner?.notes?.['machine-lean'] || {}
        return `- **The machine:** ${m.rule.sees(m, m.ctx)} (\`${m.check}\`). ${n.cause || m.rule.cause}. Fix: ${n.fix || m.rule.fix}.`
      })() : null,
      `- **Size:** ${note.size || g.rule.size}. **Exposure:** ${g.owner?.exposure ?? 'sometimes'} (${g.owner?.what ?? '?'}).`,
      '',
    ].filter((l) => l != null).join('\n')
  }
  const brief = (g, i) => `| ${top + i + 1} | ${g.priority.toFixed(1)} | ${g.owner?.what ?? '?'} | ${g.cause} | ${line(g.head)}${g.items.length > 1 ? ` (+${g.items.length - 1})` : ''} | ${noteOf(g).size || g.rule.size} | ${g.owner ? `\`${g.owner.look[0][0].replace(/^core\/src\//, '')}\`${g.owner.look[0][1] ? ` \`${g.owner.look[0][1]}\`` : ''}` : '?'} |`
  const after = list.slice(top, top + rest), left = list.slice(top + rest)
  return [
    '## Recommendations',
    '',
    `${all.length} findings past where they start to show, in ${list.length} groups (one cause in one piece of code). Priority is severity (1 at the line, +1 each doubling past it) x exposure (${Object.entries(EXPOSURE).map(([k, v]) => `${k} ${v}`).join(', ')}). The causes are the likely ones for the measure and the code it points at, not proven: read the code before changing it. Tables and how to add to them: harness/anim/recs.mjs, harness/docs/anim.md.`,
    unowned.length ? `\n**Checks with no owner** (add them to \`OWNERS\` in harness/anim/recs.mjs): ${unowned.join(', ')}` : '',
    noRule.length ? `\n**Measures with no rule** (add them to \`RULES\`): ${noRule.join(', ')}` : '',
    '',
    ...list.slice(0, top).map(full),
    after.length ? `### The rest\n\n| # | priority | what | cause | worst | size | look at |\n|---|---|---|---|---|---|---|\n${after.map(brief).join('\n')}` : '',
    left.length ? `\nAnd ${left.length} groups under priority ${after.at(-1).priority.toFixed(1)}: ${Object.entries(left.reduce((m, g) => ({ ...m, [g.owner?.what ?? '?']: (m[g.owner?.what ?? '?'] || 0) + 1 }), {})).map(([k, n]) => `${k} ${n}`).join(', ')}.` : '',
  ].join('\n')
}
