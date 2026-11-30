// Scenario steps (harness/README.md): read from a .hw file or the command line, the checks of
// `expect` and `until`, and the steps every runner plays the same way.
import fs from 'node:fs'
import path from 'node:path'
import { HARNESS } from './serve.mjs'

// a scenario's text as its steps: `#` comments out, `;` and new lines between steps
export const stepLines = (text) => text.split('\n').flatMap((l) => l.replace(/#.*/, '').split(';')).map((l) => l.trim()).filter(Boolean)
export const toStep = (l) => { const [op, ...args] = l.split(/\s+/); return { op, args, raw: l } }
export const parseSteps = (text) => stepLines(text).map(toStep)

// a scenario by path, or by name in harness/scenarios
export function findScenario(name) {
  const dir = path.join(HARNESS, 'scenarios')
  for (const c of [name, path.join(dir, name), path.join(dir, name + '.hw')]) if (fs.existsSync(c) && fs.statSync(c).isFile()) return c
  throw new Error(`no scenario "${name}" (looked in ${dir})`)
}

// `expect` and `until`: a field the snapshot does not carry (a misspelt or renamed one, or one
// only there at times) never passes, whatever the operator
export function compare(actual, op, wanted) {
  if (actual === undefined) return false
  const w = wanted === 'true' ? true : wanted === 'false' ? false : isNaN(Number(wanted)) ? wanted : Number(wanted)
  switch (op) {
    case '==': case '=': return actual === w
    case '!=': return actual !== w
    case '>': return actual > w
    case '<': return actual < w
    case '>=': return actual >= w
    case '<=': return actual <= w
    case '~': return String(actual).toLowerCase().includes(String(w).toLowerCase())
  }
  throw new Error(`bad operator ${op}`)
}

// Plays a step that is input or time (wait, key, hold, tap, fire, click, mouse, release) on the
// game `g` (snap.mjs); false for any other step, which is the runner's to play.
export async function inputStep(g, st) {
  const a = st.args
  switch (st.op) {
    case 'wait': await g.wait(Number(a[0])); return true
    case 'key': await g.call(a[1] === 'up' ? 'up' : 'down', a[0]); return true
    case 'hold': {
      const keys = a[0].split('+')
      for (const k of keys) await g.call('down', k)
      await g.wait(Number(a[1] ?? 1))
      for (const k of keys) await g.call('up', k)
      return true
    }
    case 'tap': await g.call('tap', a[0]); await g.wait(0.12); return true
    case 'fire': await g.call('down', 'fire'); await g.wait(Number(a[0] ?? 0.15)); await g.call('up', 'fire'); return true
    case 'click': await g.call('down', 'fire'); await g.wait(0.12); await g.call('up', 'fire'); return true
    case 'mouse': {
      // spread the movement over time like a hand would
      const [dx, dy, secs] = [Number(a[0]), Number(a[1] ?? 0), Number(a[2] ?? 0.4)]
      const k = Math.max(1, Math.round(secs * 30))
      for (let i = 0; i < k; i++) { await g.call('mouse', dx / k, dy / k); await g.wait(1 / 30) }
      return true
    }
    case 'release': await g.call('releaseAll'); return true
    case 'pad': {
      // the stand-in controller (executor-wasm/gamepad.js `hwTest.pad`, harness/docs/pad.md):
      // connect | disconnect | release | <button> down|up | tap <button> | hold <b+b> <s> |
      // stick left|right <x> <y> [s] | trigger lt|rt <0..1> [s] (with [s]: held that long, then let go)
      const [op, ...r] = a
      if (op === 'tap') { await g.call('pad', 'tap', r[0]); await g.wait(0.12) }
      else if (op === 'hold') {
        const bs = r[0].split('+')
        for (const b of bs) await g.call('pad', 'down', b)
        await g.wait(Number(r[1] ?? 1))
        for (const b of bs) await g.call('pad', 'up', b)
      } else if (op === 'stick' || op === 'trigger') {
        const n = op === 'stick' ? 3 : 2
        await g.call('pad', op, ...r.slice(0, n))
        if (r[n] !== undefined) { await g.wait(Number(r[n])); await g.call('pad', op, r[0], 0, 0) }
      } else if (r[0] === 'down' || r[0] === 'up') await g.call('pad', r[0], op)
      else await g.call('pad', op, ...r)
      return true
    }
  }
  return false
}
