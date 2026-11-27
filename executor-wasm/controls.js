// The controls as the title screen and the pause menu show them, drawn from this one table: the
// keyboard's into #keys and the fold's `.k-only` list, the controller's into #padkeys and the
// fold's `.p-only` list (styles.css shows one set or the other: body.pad while the pad is the
// device last used, gamepad.js).
//
// A row is { keys, what, pad, more }: `keys` and `what` the keyboard and mouse and what they do,
// `pad` the same row on a controller ({ keys, what }, its `what` the keyboard's when left out),
// `more` true for the "More controls" fold rather than the first screen. A row with no `keys` is
// the controller's only, one with no `pad` the keyboard's only; each list keeps the table's order.
// Both are HTML, " &nbsp;·&nbsp; " between alternatives.
const SEP = ' &nbsp;·&nbsp; '
export const CONTROLS = [
  { keys: 'W A S D, mouse', what: 'Walk, and look round',
    pad: { keys: 'Left stick', what: `Walk (part way over, slower)${SEP}click it to run${SEP}in a motor, steer` } },
  { pad: { keys: 'Right stick', what: 'Look round' } },
  { pad: { keys: `A${SEP}B`, what: `Jump, skip a scene, choose${SEP}crouch, back${SEP}in a motor A is the handbrake` } },
  { keys: 'F', what: `Up on the horse and trap, or into a motor${SEP}F again gets down`,
    pad: { keys: `X${SEP}Y`, what: `Up on the trap, into a motor, out again${SEP}roll` } },
  { keys: 'On the trap', what: `W trots${SEP}Shift canters while his wind lasts${SEP}Space pulls him up` },
  { keys: 'Talking', what: `Walk up to someone${SEP}1 – 4 answers${SEP}Space skips a scene` },
  { pad: { keys: `RT${SEP}LT`, what: `Fire, aim (the fists: lead, rear)${SEP}in a motor, throttle and brake` } },
  { pad: { keys: `LB${SEP}RB`, what: `The guns, back and on${SEP}in a motor LB fires, RB canters the cob or pulls a wheelie` } },
  { pad: { keys: 'D-pad', what: `Up the map${SEP}at a board, up and down then A${SEP}in a motor, left and right the radio` } },
  { keys: `M${SEP}Esc`, what: `The map of Skelby${SEP}pause`, pad: { keys: `View${SEP}Menu` } },

  { more: true, keys: 'Shift', what: `Run while your breath lasts (the white bar)${SEP}in a car, Space is the handbrake`,
    pad: { keys: 'Click the left stick', what: 'Run while your breath lasts; it stops when you let the stick go' } },
  { more: true, keys: 'Space', what: 'Jump: over a garden wall or a bonnet, onto a wall, a car roof or a shed, and run along it' },
  { more: true, keys: 'Z', what: 'Roll: left with A, right with D, else forward (or tap A or D twice)',
    pad: { keys: 'Y', what: `Roll the way the stick points (or flick it twice to a side)${SEP}squared up, a shove` } },
  { more: true, keys: 'C', what: 'Crouch, when your hands are down (C, Shift or Space stands you up)' },
  { more: true, keys: '1 – 4 at a board', what: `Take work${SEP}boards are the blue squares on the map, the wagon is gold` },
  { more: true, keys: 'X twice', what: 'Jack the current job in' },
  { more: true, keys: `R${SEP}N`, what: `In a motor: the radio off and on${SEP}the next track` },
  { more: true, keys: 'T', what: 'Throw a bolt where you look, to draw someone off' },
  { more: true, keys: 'Fists', what: `Left click jab, Shift + left click hook${SEP}right click cross, Shift + right click body shot`,
    pad: { keys: `RB + RT${SEP}RB + LT`, what: `Squared up: a hook, a body shot${SEP}A holds a guard, B slips` } },
  { more: true, keys: 'Q / Space / C / V', what: `Square up to a man (Q again stands down)${SEP}hold Space for a guard${SEP}C slips (with A or D) or ducks${SEP}V shoves`,
    pad: { keys: 'Click the right stick', what: 'Square up to a man, and stand down again' } },
  { more: true, keys: 'F at a ring', what: 'Take a fair fight for the purse: the Fair Field and behind the pubs' },
  { more: true, keys: '1 – 4 / Wheel', what: `A gun, if you have found one (pistol, SMG, shotgun, launcher)${SEP}left click fires${SEP}G puts it away` },
  { more: true, pad: { keys: 'D-pad', what: `Down twice: jack the job in${SEP}left puts a gun away${SEP}right throws a bolt where you look${SEP}in a motor, left the radio off and on, right the next track` } },
  { more: true, pad: { keys: 'In a motor', what: `RT throttle, LT brake then reverse, the stick steers, A the handbrake${SEP}the bike: RB with RT all the way pulls a wheelie, A slides the back${SEP}the trap: RT trots, RB canters, A holds him to a walk` } },
]

const keyCell = (r) => `<b>${r.keys}</b><span>${r.what}</span>`
const padCell = (r) => `<b>${r.pad.keys}</b><span>${r.pad.what || r.what}</span>`
export function showControls() {
  const fill = (el, rows, cell) => { if (el) el.innerHTML = rows.map(cell).join('') }
  fill(document.getElementById('keys'), CONTROLS.filter((r) => !r.more && r.keys), keyCell)
  fill(document.getElementById('padkeys'), CONTROLS.filter((r) => !r.more && r.pad), padCell)
  fill(document.querySelector('#more .keys.k-only'), CONTROLS.filter((r) => r.more && r.keys), keyCell)
  fill(document.querySelector('#more .keys.p-only'), CONTROLS.filter((r) => r.more && r.pad), padCell)
}
showControls()
