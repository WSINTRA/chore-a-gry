// The fixed movement suite of the movement-quality harness (harness/docs/animq.md): what the
// player is made to do, in batches (each on a fresh page), and what to measure of each.
//
// A movement: `id`, `title`, `steps` (page.mjs's script; `mark` names a frame), and what the
// measures look at:
//   steady: [from mark, to mark, 'walk'|'run'|'sprint'|'crouch']  a steady gait between two marks
//   transitions: [{ name, at: mark, to: mark | seconds, kind, via }]
//       kind 'pose' (the whole pose from one hold to another), 'speed' (the drawn root's speed),
//       'yaw' (the drawn root's heading); via 'cmd' when a game command starts it (a command
//       sent on one frame is run at the top of the next)
//   ground: false   his feet are not on the ground for it (a seat, a bike): no foot contact
//   camera: false   the follow camera is not what frames him (a story shot)
//   needs: 'main'   not in builds before the feature (reported as missing there, not failed)
//   jitter: true    played with uneven frame times: only the drawn root against the simulation
//                   and the camera's framing are measured (the rest assume an even step)
//   others: 'walkers' | 'fighters' | 'drivers'  the people near him are measured too
//   squared: [[from mark, to mark, name]]  squared up to a man: his feet over each part
//   punches: true   his punches are what it is of: each must count, with the fist on the man
//   follows: [{ name, move, press, end, free? }]  a punch pressed (at the mark `press`) while he
//             could not throw it: is it thrown by the mark `end`, and how long after he was free
//             (after his last punch, or at the mark `free`)

const GREEN = [['cmd', 'tp -40 -30 0'], ['cmd', 'look 0 0.28']]
// a clear run: the nearest open ground with nothing within 26 m, stood 22 m short of its middle
// facing across it (a sprint covers 31 m in the time it is given)
const OPEN = [['cmd', 'tp -40 -30 0'], ['wait', 0.3], ['cmd', 'goto open 26'], ['wait', 0.5], ['here', 0, -22, 0], ['cmd', 'look 0 0.28']]

// every movement starts from rest at a known spot, with the probe on from `begin`
const script = (steps, place = GREEN, settle = 1.2) => [
  ['release'], ['cmd', 'act off'], ['cmd', 'orbit off'], ['cmd', 'speed 1'], ...place, ['wait', settle],
  ['cmd', 'animq 1'], ['wait', 0.2], ['mark', 'begin'], ...steps, ['mark', 'end'], ['wait', 0.05], ['release'], ['cmd', 'animq 0'], ['wait', 0.1],
]
const press = (key, secs = 0.1) => [['down', key], ['wait', secs], ['up', key]]
const act = (g, secs) => [['mark', g], ['cmd', `act player gesture ${g}`], ['wait', secs], ['mark', `${g}-off`], ['cmd', 'act player gesture none'], ['wait', 1.5]]
const action = (g, secs, title, needs) => ({ id: g, title, steps: script([...act(g, secs), ['cmd', 'act off']]), transitions: [{ name: 'take up', at: g, to: 1.5, kind: 'pose', via: 'cmd' }, { name: 'let go', at: `${g}-off`, to: 1.5, kind: 'pose', via: 'cmd' }], needs })

// a fresh fight on The Green (after the sparring before it in the batch): on his feet, nobody
// after him, his wind back
const SPAR = [...GREEN, ['until', 'ragdoll', '==', 'false', 8], ['cmd', 'box clear'], ['cmd', 'box wind 1'], ['wait', 0.5]]
// The punches of `spar-range`: the keys of each, how far off it still counts (its reach, middle
// to middle: `boxing/tune.rs`) and how far his step in behind it has carried him by its moment
// (the knock of 1.3 m/s dying away at 3 a second, over its time to land at his pace).
const PUNCHES = { jab: [['fire'], 1.32, 0.15], cross: [['alt'], 1.38, 0.23], hook: [['shift', 'fire'], 1.14, 0.25], body: [['shift', 'alt'], 1.2, 0.24] }
/// The nearest a punch is thrown from in `spar-range`: toe to toe, metres middle to middle.
const TOE_TO_TOE = 0.8
// each punch at the near edge, the middle and the far edge of its reach: the man stood (and
// held: `box foe near <s> <d>`) so far off that he is that far away at its moment
const sparRange = () => Object.entries(PUNCHES).flatMap(([name, [keys, reach, step]]) =>
  [['near', TOE_TO_TOE], ['mid', (TOE_TO_TOE + reach) / 2], ['far', reach - 0.01]].flatMap(([where, d]) => [
    ['cmd', 'box foe daze 0'], ['cmd', 'box wind 1'], ['cmd', `box foe near 3 ${(d + step).toFixed(3)}`], ['wait', 0.25],
    ['mark', `${name}-${where}`], ...keys.map((k) => ['down', k]), ['wait', 0.1], ...keys.map((k) => ['up', k]), ['wait', 1.1],
  ]))

// each of an opponent's punches taken, from a metre and from toe to toe: the man held there
// (`box foe near <s> <d>`) and told which to throw (`box foe throw <move>`), both men fresh for
// each, so the same punches are thrown whatever his dice or his head would have had him do
const sparTaken = () => [['mid', 1.0], ['near', TOE_TO_TOE]].flatMap(([where, d]) => ['jab', 'cross', 'hook', 'body'].flatMap((name) => [
  ['cmd', 'box daze 0'], ['cmd', 'box wind 1'], ['cmd', 'box foe daze 0'], ['cmd', 'box foe wind 1'], ['cmd', `box foe near 3 ${d}`], ['wait', 0.4],
  ['mark', `${name}-${where}`], ['cmd', `box foe throw ${name}`], ['wait', 1.3],
]))

export const SETUP = ['hud off', 'dev noheat 1', 'dev god 1', 'time 11']

export const BATCHES = {
  locomotion: [
    { id: 'stand', title: 'Stand still', steps: script([['wait', 4]]) },
    {
      id: 'walk', title: 'Walk (stick part way)',
      steps: script([['pad', 'connect'], ['wait', 0.3], ['mark', 'go'], ['pad', 'stick', 'left', 0, -0.42], ['wait', 5], ['mark', 'stop'], ['pad', 'stick', 'left', 0, 0], ['wait', 1.8], ['pad', 'disconnect']], OPEN),
      steady: ['go+1.5', 'stop', 'walk'], transitions: [{ name: 'start', at: 'go', to: 1.5, kind: 'speed' }, { name: 'stop', at: 'stop', to: 1.5, kind: 'speed' }],
    },
    {
      id: 'run', title: 'Run (W)',
      steps: script([['mark', 'go'], ['down', 'w'], ['wait', 4], ['mark', 'stop'], ['up', 'w'], ['wait', 1.8]], OPEN),
      steady: ['go+1.5', 'stop', 'run'], transitions: [{ name: 'start', at: 'go', to: 1.5, kind: 'speed' }, { name: 'stop', at: 'stop', to: 1.5, kind: 'speed' }],
    },
    {
      id: 'sprint', title: 'Sprint (W + Shift)',
      steps: script([['mark', 'go'], ['down', 'shift'], ['down', 'w'], ['wait', 3.6], ['mark', 'stop'], ['up', 'w'], ['up', 'shift'], ['wait', 2]], OPEN),
      steady: ['go+1.6', 'stop', 'sprint'], transitions: [{ name: 'start', at: 'go', to: 1.6, kind: 'speed' }, { name: 'stop', at: 'stop', to: 1.8, kind: 'speed' }],
    },
    {
      id: 'turn-spot', title: 'Turn on the spot',
      steps: script([['mark', 'left'], ...press('a', 0.25), ['wait', 1.2], ['mark', 'right'], ...press('d', 0.25), ['wait', 1.2], ['mark', 'back'], ...press('s', 0.25), ['wait', 1.4]]),
      transitions: [{ name: 'left 90', at: 'left', to: 1.2, kind: 'yaw' }, { name: 'about 180', at: 'right', to: 1.2, kind: 'yaw' }, { name: 'back 90', at: 'back', to: 1.4, kind: 'yaw' }],
    },
    {
      id: 'turn-run', title: 'Sharp turns at a run',
      steps: script([['down', 'w'], ['wait', 1.5], ['mark', 'right'], ['up', 'w'], ['down', 'd'], ['wait', 1.2], ['mark', 'about'], ['up', 'd'], ['down', 'a'], ['wait', 1.2], ['mark', 'stop'], ['up', 'a'], ['wait', 1.5]], OPEN),
      transitions: [{ name: 'right 90', at: 'right', to: 1.2, kind: 'yaw' }, { name: 'about 180', at: 'about', to: 1.2, kind: 'yaw' }, { name: 'stop', at: 'stop', to: 1.5, kind: 'speed' }],
      turn: ['right', 'stop'],
    },
    // Frame times as play has them and the harness's fixed step does not, by the game's step
    // changed under him (`speed 2`: 1/30 s a frame): `hitch` a dropped frame or five now and
    // then, `ragged` every other pair of frames (30 to 60 frames a second, never settled),
    // `slow` 30 frames a second throughout. With the ordinary run and sprint (the fixed step)
    // these are the regimes the feel tests play (core/src/app/tests/feel.rs).
    ...[['run', []], ['sprint', [['down', 'shift']]]].flatMap(([gait, extra]) => [
      ['hitch', 'dropped frames', Array(10).fill([['cmd', 'speed 2'], ['wait', 0.08], ['cmd', 'speed 1'], ['wait', 0.17]]).flat()],
      ['ragged', 'ragged frame times', Array(45).fill([['cmd', 'speed 2'], ['wait', 0.034], ['cmd', 'speed 1'], ['wait', 0.034]]).flat()],
      ['slow', '30 frames a second', [['cmd', 'speed 2'], ['wait', 1.5], ['cmd', 'speed 1']]],
    ].map(([kind, how, steps]) => ({
      id: `${gait}-${kind}`, title: `${gait === 'run' ? 'Run' : 'Sprint'} through ${how}`, jitter: true,
      steps: script([...extra, ['down', 'w'], ['wait', 1.2], ['mark', 'uneven'], ...steps, ['mark', 'stop'], ['up', 'w'], ['up', 'shift'], ['wait', 1.2]], OPEN),
    }))),
    {
      id: 'jump', title: 'Jump from a stand, and land',
      steps: script([['mark', 'jump'], ...press('space', 0.1), ['wait', 2.2]]),
      transitions: [{ name: 'take-off', at: 'jump', to: 0.5, kind: 'height' }], air: true,
    },
    {
      id: 'run-jump', title: 'Jump at a run, and land',
      steps: script([['down', 'w'], ['wait', 1.0], ['mark', 'jump'], ...press('space', 0.1), ['wait', 1.6], ['mark', 'stop'], ['up', 'w'], ['wait', 1.4]], OPEN),
      transitions: [{ name: 'take-off', at: 'jump', to: 0.5, kind: 'height' }, { name: 'stop', at: 'stop', to: 1.4, kind: 'speed' }], air: true,
    },
  ],
  stance: [
    {
      id: 'crouch', title: 'Crouch and stand',
      steps: script([['mark', 'down'], ['tap', 'c'], ['wait', 1.5], ['mark', 'up'], ['tap', 'c'], ['wait', 1.5]]),
      transitions: [{ name: 'down', at: 'down', to: 1.5, kind: 'pose' }, { name: 'up', at: 'up', to: 1.5, kind: 'pose' }],
    },
    {
      id: 'crouch-walk', title: 'Crouch-walk',
      steps: script([['tap', 'c'], ['wait', 1.3], ['mark', 'go'], ['down', 'w'], ['wait', 3.2], ['mark', 'stop'], ['up', 'w'], ['wait', 1.3], ['tap', 'c'], ['wait', 1.0]]),
      steady: ['go+1.2', 'stop', 'crouch'], transitions: [{ name: 'start', at: 'go', to: 1.2, kind: 'speed' }, { name: 'stop', at: 'stop', to: 1.3, kind: 'speed' }],
    },
    {
      id: 'crouch-run', title: 'Run off from a crouch',
      steps: script([['tap', 'c'], ['wait', 1.3], ['mark', 'go'], ['down', 'shift'], ['down', 'w'], ['wait', 1.6], ['mark', 'stop'], ['up', 'w'], ['up', 'shift'], ['wait', 1.6]]),
      transitions: [{ name: 'start', at: 'go', to: 1.6, kind: 'speed' }, { name: 'stop', at: 'stop', to: 1.6, kind: 'speed' }],
    },
    { id: 'roll', title: 'Roll from a stand', steps: script([['mark', 'roll'], ['tap', 'z'], ['wait', 1.8]]), fast: true },
    { id: 'run-roll', title: 'Roll at a run', steps: script([['down', 'w'], ['wait', 0.9], ['mark', 'roll'], ['tap', 'z'], ['wait', 1.4], ['up', 'w'], ['wait', 1.2]]), fast: true },
    {
      id: 'sit', title: 'Sit down and stand up',
      steps: script([['mark', 'sit'], ['cmd', 'act player pose sit'], ['wait', 2.2], ['mark', 'stand'], ['cmd', 'act player pose stand'], ['wait', 2.0], ['cmd', 'act off']]),
      transitions: [{ name: 'sit', at: 'sit', to: 2.2, kind: 'pose', via: 'cmd' }, { name: 'stand', at: 'stand', to: 2.0, kind: 'pose', via: 'cmd' }], ground: false,
    },
  ],
  hands: [
    {
      id: 'draw', title: 'Draw, aim, holster',
      steps: script([['cmd', 'box gun 1'], ['wait', 0.4], ['mark', 'draw'], ['cmd', 'weapon 0'], ['wait', 1.3], ['mark', 'aim'], ['down', 'fire'], ['wait', 0.5], ['up', 'fire'], ['wait', 2.2], ['mark', 'holster'], ['tap', 'g'], ['wait', 1.4]]),
      transitions: [{ name: 'draw', at: 'draw', to: 1.3, kind: 'pose', via: 'cmd' }, { name: 'aim', at: 'aim', to: 0.5, kind: 'pose' }, { name: 'holster', at: 'holster', to: 1.4, kind: 'pose' }],
    },
    {
      id: 'strafe', title: 'Strafe with a gun up',
      steps: script([['cmd', 'box gun 1'], ['cmd', 'weapon 0'], ['wait', 1.2], ['down', 'fire'], ['wait', 0.4], ['mark', 'go'], ['down', 'a'], ['wait', 2.0], ['mark', 'stop'], ['up', 'a'], ['up', 'fire'], ['wait', 1.2], ['tap', 'g'], ['wait', 1.2]]),
      steady: ['go+0.8', 'stop', 'strafe'], transitions: [{ name: 'start', at: 'go', to: 0.8, kind: 'speed' }],
    },
    { id: 'point', title: 'A gesture (point)', steps: script([...act('point', 2.0), ['cmd', 'act off']]), transitions: [{ name: 'take up', at: 'point', to: 1.5, kind: 'pose', via: 'cmd' }, { name: 'let go', at: 'point-off', to: 1.5, kind: 'pose', via: 'cmd' }] },
  ],
  story: [
    action('examine', 5.4, 'Story action: examine'),
    action('peer', 4.5, 'Story action: peer'),
    action('kindle', 6.5, 'Story action: kindle'),
    action('lift', 4.5, 'Story action: lift'),
    action('setdown', 4.5, 'Story action: set down'),
    action('bed', 6.0, 'Story action: bed (up the steps)', 'main'),
    action('rise', 6.0, 'Story action: rise (out and stretch)', 'main'),
  ],
  combat: [
    // (first, on the fresh page: after the sparring below its men are still after him, and the
    // get-up measured was the fight he got up into)
    {
      id: 'knockdown', title: 'Knocked down and getting up',
      steps: script([['mark', 'knock'], ['cmd', 'knock 3 0 2'], ['until', 'ragdoll', '==', 'true', 2], ['until', 'ragdoll', '==', 'false', 12], ['mark', 'up'], ['wait', 2.2]]),
      transitions: [{ name: 'get up', at: 'up', to: 2.2, kind: 'pose' }], ragdoll: true,
    },
    {
      id: 'guard-punch', title: 'Square up, jab, cross, slip, stand down',
      steps: script([['cmd', 'box spar brawler 1'], ['wait', 0.3], ['mark', 'guard'], ['cmd', 'box lock'], ['cmd', 'box foe near 9'], ['wait', 1.2], ['mark', 'jab'], ...press('fire', 0.1), ['wait', 0.9], ['mark', 'cross'], ...press('alt', 0.1), ['wait', 1.0], ['mark', 'slip'], ['tap', 'c'], ['wait', 0.9], ['cmd', 'box foe near 3'], ['mark', 'stand-down'], ['tap', 'q'], ['wait', 1.6]]),
      transitions: [{ name: 'guard up', at: 'guard', to: 1.2, kind: 'pose', via: 'cmd' }, { name: 'jab', at: 'jab', to: 0.9, kind: 'strike' }, { name: 'cross', at: 'cross', to: 1.0, kind: 'strike' }, { name: 'stand down', at: 'stand-down', to: 1.6, kind: 'pose' }],
      fast: true, others: 'fighters',
    },
    { id: 'be-hit', title: 'Hit by a boxer', steps: script([['cmd', 'box spar boxer 1'], ['wait', 0.3], ['cmd', 'box lock'], ['wait', 6]]), fast: true, others: 'fighters' },
    {
      id: 'npc-knockdown', title: 'A man put down, and getting up',
      steps: script([['cmd', 'box spar brawler 1'], ['wait', 0.3], ['cmd', 'box lock'], ['cmd', 'box foe near 6'], ['wait', 0.8], ['mark', 'ko'], ['cmd', 'box ko back'], ['wait', 0.6], ['cmd', 'box foe up 1.5'], ['wait', 3.4]]),
      fast: true, others: 'fighters',
    },
    // F1 (harness/tasks/fight.md): squared up to a man who is held where he is put
    {
      id: 'spar-footwork', title: 'Squared up: in, out, round him each way; the same behind a guard',
      steps: script([
        ['cmd', 'box spar brawler 1'], ['wait', 0.3], ['cmd', 'box lock'], ['cmd', 'box foe near 40 1.6'], ['wait', 1.0],
        ['mark', 'in-out'], ...press('w', 0.3), ['wait', 0.4], ...press('s', 0.3), ['wait', 0.5],
        ['mark', 'left'], ...press('a', 4.0), ['wait', 0.5], ['mark', 'right'], ...press('d', 4.0), ['wait', 0.5],
        ['mark', 'guard'], ['down', 'space'], ['wait', 0.4],
        ['mark', 'guard-in-out'], ...press('w', 0.5), ['wait', 0.4], ...press('s', 0.5), ['wait', 0.5],
        ['mark', 'guard-left'], ...press('a', 6.5), ['wait', 0.5], ['mark', 'guard-right'], ...press('d', 6.5), ['wait', 0.5],
        ['mark', 'done'], ['up', 'space'], ['wait', 0.6],
      ], SPAR),
      squared: [['in-out', 'left', 'in and out'], ['left', 'right', 'round to his left'], ['right', 'guard', 'round to his right'], ['guard-in-out', 'guard-left', 'guard: in and out'], ['guard-left', 'guard-right', 'guard: round to his left'], ['guard-right', 'done', 'guard: round to his right']],
      others: 'fighters',
    },
    {
      id: 'spar-range', title: 'A jab, a cross, a hook and a body shot from the near edge, the middle and the far edge of its reach',
      steps: script([['cmd', 'box spar brawler 1'], ['wait', 0.3], ['cmd', 'box lock'], ['cmd', 'box foe near 3 1.2'], ['wait', 1.0], ...sparRange()], SPAR),
      fast: true, others: 'fighters', punches: true,
    },
    {
      id: 'spar-taken', title: 'A jab, a cross, a hook and a body shot taken, from a metre and from toe to toe',
      steps: script([['cmd', 'box spar boxer 1'], ['wait', 0.3], ['cmd', 'box lock'], ['cmd', 'box foe near 3 1.0'], ['wait', 1.0], ...sparTaken()], SPAR),
      fast: true, others: 'fighters', punches: true,
    },
    // (F3) presses made while he cannot act on them: a cross 6 frames before a jab's hand is
    // back (22 frames after it is pressed), and a jab 6 frames before a slip is over (27 frames)
    {
      id: 'spar-follow', title: 'A cross pressed as a jab comes back, a jab pressed as a slip ends',
      steps: script([
        ['cmd', 'box spar brawler 1'], ['wait', 0.3], ['cmd', 'box lock'], ['cmd', 'box foe near 9 1.1'], ['wait', 1.0],
        ['mark', 'jab'], ['down', 'fire'], ['wait', 6 / 60], ['up', 'fire'], ['wait', 10 / 60],
        ['mark', 'press-cross'], ...press('alt', 0.1), ['wait', 1.2],
        ['mark', 'slip'], ['tap', 'c'], ['wait', 21 / 60],
        ['mark', 'press-jab'], ['down', 'fire'], ['wait', 6 / 60], ['mark', 'slip-over'], ['up', 'fire'], ['wait', 1.2], ['mark', 'done'],
      ], SPAR),
      follows: [{ name: 'cross after a jab', move: 'cross', press: 'press-cross', end: 'slip' }, { name: 'jab after a slip', move: 'jab', press: 'press-jab', end: 'done', free: 'slip-over' }],
      fast: true, others: 'fighters',
    },
    // (F10) the fight camera in a fair fight: in the Fair Field's ring, the man held 1.3 m off
    // and turning to face him, round him a full turn each way (last: the bout is left going)
    {
      id: 'bout-camera', title: 'A fair fight: round the other man a full turn each way, the camera holding the two',
      steps: script([['mark', 'left'], ...press('a', 3.4), ['wait', 0.5], ['mark', 'right'], ...press('d', 3.4), ['wait', 0.5]], [
        ['until', 'ragdoll', '==', 'false', 8], ['cmd', 'box clear'], ['cmd', 'box venue fair'], ['wait', 2.5], ['cmd', 'box bout brawler'],
        ['until', 'bout', '==', 'round', 10], ['cmd', 'box foe near 20 1.3'], ['wait', 2.0],
      ]),
      others: 'fighters', pair: true,
    },
  ],
  vehicles: [
    {
      id: 'car', title: 'Into a car and out',
      steps: script([['mark', 'in'], ['tap', 'f'], ['until', 'in_car', '==', 'true', 12], ['wait', 1.0], ['mark', 'out'], ['tap', 'f'], ['until', 'in_car', '==', 'false', 8], ['wait', 1.4]], [['cmd', 'tp -71.6 16 0']]),
      ground: false, boarding: true,
    },
    {
      id: 'trap', title: 'Up onto a trap and down',
      steps: script([['mark', 'up'], ['tap', 'f'], ['until', 'on_trap', '==', 'true', 10], ['wait', 1.2], ['mark', 'down'], ['tap', 'f'], ['until', 'on_trap', '==', 'false', 10], ['wait', 1.4]], [['cmd', 'tp -40 -30 0'], ['cmd', 'spawn trap'], ['wait', 0.5], ['cmd', 'tp -40 -26.5 0']]),
      ground: false, boarding: true, others: 'drivers',
    },
    {
      id: 'ride-along', title: 'Ride along beside a driver',
      steps: script([['mark', 'up'], ['tap', 'f'], ['until', 'riding', '==', 'true', 10], ['wait', 4], ['mark', 'down'], ['tap', 'f'], ['until', 'riding', '==', 'false', 12], ['until', 'in_car', '==', 'false', 5], ['wait', 1.4]], [['cmd', 'traffic trap 2'], ['until', 'traps', '>', '0', 5], ['cmd', 'ride meet']], 0.5),
      ground: false, boarding: true, others: 'drivers', camera: false,
    },
  ],
  bike: [
    ...[['front', '0.1 2.9', 'over the bars from in front'], ['left', '-1.4 0.2', 'a leg over from its left'], ['right', '1.4 -0.1', 'from its right']].map(([side, at, how]) => ({
      id: `bike-${side}`, title: `Bike: on ${how}, and off`,
      steps: script([['mark', 'on'], ['tap', 'f'], ['until', 'moto_on', '==', 'true', 5], ['wait', 0.8], ['mark', 'off'], ['tap', 'f'], ['wait', 2.2]], [['cmd', 'time 7.5'], ['cmd', 'moto put -695 -40 0 1'], ['cmd', `moto at ${at}`]]),
      ground: false, boarding: true,
    })),
    {
      id: 'bike-ride', title: 'Bike: ride off, lean, stop',
      steps: script([['mark', 'go'], ['down', 'w'], ['wait', 2.5], ['down', 'a'], ['wait', 1.0], ['up', 'a'], ['down', 'd'], ['wait', 1.0], ['up', 'd'], ['up', 'w'], ['down', 's'], ['wait', 2.0], ['up', 's'], ['wait', 1.5]], [['cmd', 'time 7.5'], ['cmd', 'tp -695 -40 0'], ['cmd', 'moto ride 1']]),
      ground: false,
    },
  ],
  bed: [
    {
      id: 'bedtime', title: 'Bedtime: to the varder, in, the night, out and a stretch', needs: 'main', camera: false,
      steps: script([['down', 'w'], ['until', 'story_offer', '==', 'bed', 8], ['up', 'w'], ['wait', 0.4], ['mark', 'bed'], ['tap', 'f'], ['until', 'story_bed', '==', 'up', 3], ['until', 'story_inside', '==', 'true', 12], ['mark', 'inside'], ['until', 'story_day', '==', 'tue', 10], ['until', 'story_bed', '==', 'wake', 3], ['mark', 'wake'], ['until', 'story_control', '==', 'false', 14], ['mark', 'free'], ['wait', 0.5], ...press('w', 1.0), ['wait', 1.0]], [['cmd', 'story reset'], ['cmd', 'story days mon'], ['cmd', 'time 19'], ['wait', 2], ['cmd', 'tp -48.6 -55.4 1.5708']]),
      spans: [['bed', 'inside', 'to bed'], ['wake', 'free', 'getting up']],
    },
  ],
  // The follow camera where something could come between it and him, or the ground falls away
  // (`goto alongside`, `goto slope`: harness/docs/moves.md): along a building's wall with the
  // camera behind him and then turned to look across at the wall, and down a slope.
  camera: [
    {
      id: 'wall-run', title: 'Run along a wall, the camera behind and then from the side',
      steps: script([['down', 'w'], ['wait', 1.6], ['mark', 'side'], ['lookby', 1.2, 0.28], ['wait', 1.4], ['mark', 'stop'], ['up', 'w'], ['wait', 1.2]], [['cmd', 'tp -40 -30 0'], ['wait', 0.3], ['cmd', 'goto alongside 1.2'], ['wait', 0.5]]),
      transitions: [{ name: 'stop', at: 'stop', to: 1.2, kind: 'speed' }],
    },
    {
      id: 'slope-run', title: 'Run down a slope, and stop',
      steps: script([['down', 'w'], ['wait', 2.6], ['mark', 'stop'], ['up', 'w'], ['wait', 1.2]], [['cmd', 'tp -40 -30 0'], ['wait', 0.3], ['cmd', 'goto slope 2.5'], ['wait', 0.5]]),
      transitions: [{ name: 'stop', at: 'stop', to: 1.2, kind: 'speed' }],
    },
  ],
  others: [
    {
      id: 'walkers', title: 'Townspeople walking by', others: 'walkers',
      steps: script([['wait', 9]], [...GREEN, ['cmd', 'ped 0'], ['cmd', 'ped 11'], ['cmd', 'ped 24'], ['cmd', 'ped 76']], 2.0),
    },
    {
      id: 'trap-traffic', title: 'A horse and trap going by, its driver', others: 'drivers', horses: true, camera: false,
      steps: script([['wait', 9]], [['cmd', 'traffic trap 2'], ['until', 'traps', '>', '0', 5], ['cmd', 'ride meet']], 0.5),
    },
  ],
}

export const ALL = Object.entries(BATCHES).flatMap(([batch, ms]) => ms.map((m) => ({ ...m, batch })))
