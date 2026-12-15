// The animation audit's advice tables (anim/recs.mjs) against the game: every check has an owner,
// every measure that can be a finding has a rule, and every owner's files and functions are
// still where it says. `node --test harness/anim` (no build, no run needed).
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { BAD, LOW, STEADY, RULES, OWNERS, EXPOSURE, FOUR_WHEELS, ownerOf, ruleOf, lowOf, findings, recommend } from './recs.mjs'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const ROOT = path.join(HERE, '../..')
const read = (f) => fs.readFileSync(path.join(ROOT, f), 'utf8')

// the checks: the baseline's, the catalogue's names (`checks.rs`), the gestures' `act.*` and the
// screen layer's, so that a new check is caught before it is ever blessed
function checkNames() {
  const names = new Set()
  for (const l of read('harness/anim/baseline.txt').split('\n')) if (l && !l.startsWith('#')) names.add(l.split(/\s+/)[0])
  for (const m of read('core/src/render/animqa/checks.rs').matchAll(/"([a-z]+\.[a-z0-9_.]+)"/g)) names.add(m[1])
  const gestures = /GESTURES: \[&str; \d+\] = \[([^\]]+)\]/.exec(read('core/src/gesture.rs'))[1].match(/"(\w+)"/g).map((s) => s.slice(1, -1))
  for (const g of gestures) if (g !== 'none') names.add(`act.${g}`)
  for (const m of read('harness/anim/screen.mjs').matchAll(/'(screen\.[a-z0-9_.]+)'/g)) names.add(m[1])
  return [...names]
}

test('every check has an owner', () => {
  const names = checkNames()
  assert.ok(names.length > 150, `found only ${names.length} checks: has the catalogue moved?`)
  const none = names.filter((c) => !ownerOf(c))
  assert.deepEqual(none, [], `no owner in OWNERS (harness/anim/recs.mjs) for: ${none.join(', ')}`)
})

test('every measure that can be a finding has a rule', () => {
  const names = [...Object.keys(BAD), ...LOW.map((l) => l.measure), 'jump.pose_pop_cm', 'up.root_pop_cm', 'go.rot_pop_deg', 'peg_l_max_cm', 'hand_goal_max_cm']
  const none = names.filter((n) => !ruleOf(n))
  assert.deepEqual(none, [], `no rule in RULES for: ${none.join(', ')}`)
  for (const r of RULES) {
    assert.ok(r.id && r.family && r.cause && r.fix && ['small', 'medium', 'large'].includes(r.size) && typeof r.sees === 'function', `rule ${r.id} is missing a field`)
  }
  assert.ok(STEADY.measure.test('peg_l_max_cm'))
})

test('every owner points at code that is there', () => {
  const ids = new Set()
  for (const o of OWNERS) {
    assert.ok(!ids.has(o.id), `owner ${o.id} twice`)
    ids.add(o.id)
    assert.ok(o.exposure in EXPOSURE, `owner ${o.id}: exposure ${o.exposure} is not in EXPOSURE`)
    assert.ok(o.look.length > 0, `owner ${o.id} looks nowhere`)
    for (const [file, ...fns] of o.look) {
      assert.ok(fs.existsSync(path.join(ROOT, file)), `owner ${o.id}: ${file} is not there`)
      const src = read(file)
      for (const fn of fns) assert.match(src, new RegExp(`fn ${fn}\\b`), `owner ${o.id}: no fn ${fn} in ${file}`)
    }
    for (const r of Object.keys(o.notes || {})) assert.ok(RULES.some((x) => x.id === r), `owner ${o.id}: a note for rule ${r}, which does not exist`)
    for (const r of o.head || []) assert.ok(RULES.some((x) => x.id === r), `owner ${o.id}: head ${r} is not a rule`)
  }
})

test('the longest prefix owns a check, and a screen check is its pose check\'s', () => {
  assert.equal(ownerOf('moto.mount.front').id, 'bike-mount')
  assert.equal(ownerOf('moto.cruise').id, 'bike')
  assert.equal(ownerOf('foot.run.turn.right90').id, 'turning')
  assert.equal(ownerOf('foot.run').id, 'gait')
  assert.equal(ownerOf('car.hatch.sat').id, 'seated')
  assert.equal(ownerOf('car.hatch.get_in').id, 'board')
  assert.equal(ownerOf('screen.moto.turn.left').id, 'bike')
  assert.equal(ownerOf('police.truncheon.chase').id, 'police-chase')
  assert.equal(ownerOf('police.truncheon.arrive').id, 'police')
  assert.equal(ownerOf('fight.police.officer_down').id, 'police-down')
  assert.equal(ownerOf('fight.police.officer').id, 'police')
  assert.equal(ownerOf('nothing.like.it'), null)
})

test('findings: ranked by severity and exposure; near measures by too little; not-faults left out', () => {
  const run = new Map()
  const put = (check, name, value, better = 'lower', at = '') => run.set(`${check} ${name}`, { check, name, value, unit: 'cm', better, at })
  put('foot.run', 'foot_slide_cm_s', 32) // 4x, core
  put('act.wave', 'pose_pop_cm', 16) // 4x, rare
  put('moto.turn.left', 'rider_sway_rms_deg', 0, 'near') // none at all: capped
  put('moto.cruise', 'lean_ratio', 0.01, 'near') // not a turning check: not judged
  put('foot.jump.stand', 'float_cm', 170) // a jump's float is the jump
  put('moto.cruise', 'peg_l_max_cm', 2.21)
  put('moto.cruise', 'peg_l_mean_cm', 2.2) // steady: an offset
  put('car.hatch.sat', 'hand_goal_max_cm', 50, 'lower', 'f0 hand_l')
  put('car.hatch.sat', 'hand_goal_mean_cm', 2) // off for a frame: ranked by its mean, under the line
  const fs = findings(run)
  const keys = fs.map((x) => `${x.check} ${x.name}`)
  assert.deepEqual(keys, ['foot.run foot_slide_cm_s', 'moto.turn.left rider_sway_rms_deg', 'moto.cruise peg_l_max_cm', 'act.wave pose_pop_cm'])
  assert.equal(fs[0].sev, 3)
  assert.ok(fs.find((x) => x.name === 'peg_l_max_cm').steady)
  const md = recommend(run)
  assert.match(md, /## Recommendations/)
  assert.match(md, /### 1\. standing, the run and the sprint: slide/)
  assert.match(md, /steady offset/)
  assert.doesNotMatch(md, /no owner/i)
})

test('a check without an owner is named in the report', () => {
  const run = new Map([['zip.new pose_pop_cm', { check: 'zip.new', name: 'pose_pop_cm', value: 40, unit: 'cm', better: 'lower', at: '' }]])
  assert.match(recommend(run), /Checks with no owner.*zip\.new/)
})

test('four wheels: the rider leans in a little and the machine rolls a little out; the bike as it was', () => {
  const run = new Map()
  const put = (check, name, value) => run.set(`${check} ${name}`, { check, name, value, unit: 'x', better: 'near', at: '' })
  // inside the bands: no finding
  put('farm.quad.ride', 'lean_ratio', -0.08)
  put('farm.quad.ride', 'body_lean_ratio', 0.2)
  put('farm.quad.ride', 'rider_sway_rms_deg', 1.0)
  // the tractor upright, its rider rolling out with it, stiff on it
  put('farm.tractor.drive', 'lean_ratio', -0.02)
  put('farm.tractor.drive', 'body_lean_ratio', -0.02)
  put('farm.tractor.drive', 'rider_sway_rms_deg', 0)
  // a scooter rider thrown in like a bike's
  put('scooter.turn.left', 'body_lean_ratio', 0.5)
  // the bike: balanced is 1, its line 0.5; a four-wheeler's band would call 0.86 too much
  put('moto.turn.left', 'lean_ratio', 0.86)
  put('moto.turn.right', 'lean_ratio', 0.25)
  const keys = findings(run).map((x) => `${x.check} ${x.name} ${x.ratio.toFixed(2)}`).sort()
  assert.deepEqual(keys, [
    'farm.tractor.drive body_lean_ratio 1.60', // 0.12 under 0.1, the band 0.2 wide
    'farm.tractor.drive lean_ratio 1.43', // 0.03 over -0.05, the band 0.07 wide
    'farm.tractor.drive rider_sway_rms_deg 4.00',
    'moto.turn.right lean_ratio 2.00', // 0.5 / 0.25, as before
    'scooter.turn.left body_lean_ratio 2.00', // 0.2 over 0.3
  ])
  assert.equal(lowOf({ check: 'farm.quad.ride', name: 'lean_ratio' }).hi, -0.05)
  assert.equal(lowOf({ check: 'moto.turn.left', name: 'lean_ratio' }).lo, 0.5)
  assert.ok(FOUR_WHEELS.test('npc.folk.scooter_rider') && !FOUR_WHEELS.test('moto.cruise'))
  // one group for the tractor, told by the rider's lean
  const md = recommend(run)
  assert.match(md, /### \d\. the tractor and the quad: lean .*\n\n- \*\*The player sees:\*\* he sits bolt upright through the turn: his lean is -0.02x/)
  assert.match(md, /a rider on four wheels leans in by 0.1 to 0.3/)
  assert.match(md, /he throws himself into the turn like a bike rider/)
})
