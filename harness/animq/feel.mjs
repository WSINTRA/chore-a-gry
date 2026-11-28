// The feel tests' record (core/src/app/tests/feel.rs `feel_record`: every frame of a script of
// standing, walking, running, circles, sharp turns and a jump, at the fixed step, with ragged
// frame times and at a slow frame rate) read by the movement-quality harness's own measures: how
// far the figure is drawn from where the simulation has him, and how the camera frames him.
// The record is the feel tests'; nothing is recorded again here.
import fs from 'node:fs'
import path from 'node:path'
import { project, CENTRE } from './measure.mjs'
import { mean, max, round, rot, wrap, DEG } from './vec.mjs'

// one regime's rows (a CSV with a header) to its numbers
export function regime(text, name) {
  const [head, ...lines] = text.trim().split('\n')
  const col = Object.fromEntries(head.split(',').map((h, i) => [h, i]))
  const lag = [], yaw = [], by = {}
  let off = 0, out = 0, n = 0
  for (const l of lines) {
    const c = l.split(','), f = (k) => Number(c[col[k]]), v = (k) => [f(k + 'x'), f(k + 'y'), f(k + 'z')]
    const d = Math.hypot(f('rx') - f('sx'), f('rz') - f('sz')) * 100
    lag.push(d)
    by[c[col.seg]] = Math.max(by[c[col.seg]] ?? 0, d)
    const fwd = rot([f('root.i'), f('root.j'), f('root.k'), f('root.w')], [0, 0, 1])
    yaw.push(Math.abs(wrap(Math.atan2(fwd[0], fwd[2]) - f('sh'))) * DEG)
    const cam = [...v('c'), ...v('t'), f('fov')], head = project(cam, v('h')), hips = project(cam, [f('rx'), f('ry') + 0.9, f('rz')])
    const offNow = [head, hips].some((p) => p.z <= 0.05 || Math.abs(p.x) > 1 || Math.abs(p.y) > 1)
    n++
    if (offNow) off++
    if (offNow || Math.abs(hips.x) > CENTRE.x || hips.y < CENTRE.y0 || hips.y > CENTRE.y1) out++
  }
  const worst = Object.entries(by).sort((a, b) => b[1] - a[1])[0]
  return { regime: name, frames: n, root_lag_cm: round(mean(lag)), root_lag_max_cm: round(max(lag)), heading_off_max_deg: round(max(yaw), 1), off_screen_pct: round(100 * off / Math.max(1, n), 1), out_of_centre_pct: round(100 * out / Math.max(1, n), 1), worst_seg: worst ? worst[0] : null }
}

// the regimes of a folder `feel_record` wrote
export function regimes(dir) {
  return ['fixed', 'real', 'slow'].filter((m) => fs.existsSync(path.join(dir, `${m}.csv`))).map((m) => regime(fs.readFileSync(path.join(dir, `${m}.csv`), 'utf8'), m))
}
