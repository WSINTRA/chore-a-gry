// The controls as the title screen and the pause menu show them (index.html #keys, and the
// "More controls" fold #more), drawn from this one table.
//
// A row is { keys, what, more, pad }: `keys` the keyboard and mouse, `what` what they do (both
// HTML; " &nbsp;·&nbsp; " between alternatives), `more` true for the fold rather than the first
// screen. `pad` is the same row for a game controller: null until the controller support gives
// it one (its own `keys`/`what`, or a string for `keys` alone). `showControls('pad')` draws the
// controller's rows where they have one and the keyboard's elsewhere; `showControls('keys')`
// (the default) the keyboard's.
const SEP = ' &nbsp;·&nbsp; '
export const CONTROLS = [
  { keys: 'W A S D, mouse', what: 'Walk, and look round', pad: null },
  { keys: 'F', what: `Up on the horse and trap, or into a motor${SEP}F again gets down`, pad: null },
  { keys: 'On the trap', what: `W trots${SEP}Shift canters while his wind lasts${SEP}Space pulls him up`, pad: null },
  { keys: 'Talking', what: `Walk up to someone${SEP}1 – 4 answers${SEP}Space skips a scene`, pad: null },
  { keys: `M${SEP}Esc`, what: `The map of Skelby${SEP}pause`, pad: null },
  { more: true, keys: 'Shift', what: `Run while your breath lasts (the white bar)${SEP}in a car, Space is the handbrake`, pad: null },
  { more: true, keys: 'Space', what: 'Jump: over a garden wall or a bonnet, onto a wall, a car roof or a shed, and run along it', pad: null },
  { more: true, keys: 'Z', what: 'Roll: left with A, right with D, else forward (or tap A or D twice)', pad: null },
  { more: true, keys: 'C', what: 'Crouch, when your hands are down (C, Shift or Space stands you up)', pad: null },
  { more: true, keys: '1 – 4 at a board', what: `Take work${SEP}boards are the blue squares on the map, the wagon is gold`, pad: null },
  { more: true, keys: 'X twice', what: 'Jack the current job in', pad: null },
  { more: true, keys: `R${SEP}N`, what: `In a motor: the radio off and on${SEP}the next track`, pad: null },
  { more: true, keys: 'T', what: 'Throw a bolt where you look, to draw someone off', pad: null },
  { more: true, keys: 'Fists', what: `Left click jab, Shift + left click hook${SEP}right click cross, Shift + right click body shot`, pad: null },
  { more: true, keys: 'Q / Space / C / V', what: `Square up to a man (Q again stands down)${SEP}hold Space for a guard${SEP}C slips (with A or D) or ducks${SEP}V shoves`, pad: null },
  { more: true, keys: 'F at a ring', what: 'Take a fair fight for the purse: the Fair Field and behind the pubs', pad: null },
  { more: true, keys: '1 – 4 / Wheel', what: `A gun, if you have found one (pistol, SMG, shotgun, launcher)${SEP}left click fires${SEP}G puts it away`, pad: null },
]

let device = 'keys'
const cell = (r) => {
  const p = device === 'pad' && r.pad ? (typeof r.pad === 'string' ? { keys: r.pad, what: r.what } : { what: r.what, ...r.pad }) : r
  return `<b>${p.keys}</b><span>${p.what}</span>`
}
export function showControls(dev = device) {
  device = dev
  const first = document.getElementById('keys'), more = document.querySelector('#more .keys')
  if (first) first.innerHTML = CONTROLS.filter((r) => !r.more).map(cell).join('')
  if (more) more.innerHTML = CONTROLS.filter((r) => r.more).map(cell).join('')
}
showControls()
