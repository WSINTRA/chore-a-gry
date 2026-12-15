// Chore-A-Gry - the developer's menu: jump to any story scene, or to a stage of one, set up as a
// playthrough would reach it, and the tools to smoke-test it (harness/docs/dev.md).
//
// Only with `?dev=1` in the page's address, or with DEV on in config.js (a local edit, never
// committed on): otherwise this file does nothing at all, no key, no badge, no style, and the
// debug info says "Dev: off". On, F9 (or both sticks clicked together on a pad) opens it over
// the game; a "DEV" badge stays in the corner; the game plays on a save of its own
// (`<save key>-dev`, copied from the player's real save the first time), so a jump never touches
// the real one unless the menu is asked to ("Copy to my real save").
//
// The jumps themselves are the core's (`story jump`, core/src/story/director/jump.rs): it works
// out what a scene needs from the story files and replays the scenes before it. This page asks
// for the list of scenes (`story list`, the `dev` panel) and sends the commands, through the
// same queue as the harness's (main.js `test.cmds`). main.js has the hooks: the save key, `saved`,
// the panel, the snapshot's `dev_*` fields and `attach`; gamepad.js lends its menu focus.
import { DEV } from './config.js'

const $ = (id) => document.getElementById(id)
const params = new URLSearchParams(location.search)
export const ON = params.get('dev') === '1' || (DEV === true && params.get('dev') !== '0')
if (ON) window.__devOn = true

// The changes to how things move that can be turned off to compare in play (core/src/compare.rs):
// the name the command `rule`, the page's `?<name>=0` and the snapshot's `rules_off` use, and
// what the switch is called here.
export const RULES = [['plant', 'Hooves planted'], ['turn', 'Turn at a body\'s pace'], ['camera', 'Camera framing rules'], ['wind', 'The cob\'s longer canter'], ['buffer', 'Fists: a press remembered'], ['aim', 'Fists: the fist goes to the man'], ['react', 'Fists: opponents react like men'], ['tells', 'Fists: heavy punches read and heard'], ['weight', 'Fists: the weight of a blow'], ['ringcam', 'Fists: the ring-side camera'], ['wear', 'Fists: a fight that wears'], ['ring', 'Fists: the ring\'s edge'], ['lunge', 'Fists: a step that closes the distance'], ['glance', 'Fists: glancing blows'], ['neck', 'Fists: a blow turns the head no further than a neck goes'], ['bottle', 'Fists: Ladjo does not tire in a fight'], ['hurt', 'Fists: how hurt each man is'], ['winded', 'Fists: a winded man is easier to hurt'], ['doors', 'Round a vehicle to the nearer door'], ['haunch', 'A horse lets its end down to a hoof on a ramp'], ['keep', 'The cob goes as he is kept'], ['kept', 'The cob looks as he is kept'], ['trot', 'A match: the trot that can break'], ['facegoal', 'Story: the camera faces the next place to go'], ['cometo', 'Knocked down, he comes to where he fell'], ['onhome', 'Story: hold Space to skip a long walk'], ['match', 'Trotting matches offered on the lanes'], ['grid', 'The cob will not cross a cattle grid'], ['tend', 'The cob kept with bucket, brush, pick and mallet'], ['tended', 'The cob answers him at the tether'], ['drive', 'A trap driver sits by pace and effort'], ['scooters', 'Old lads on mobility scooters on the pavements'], ['scootlife', 'A scooter rider sits to what it does'], ['arms', 'Police: truncheons to four stars, guns at five, stingers'], ['motowheels', 'A bike stands on both its tyres'], ['jumparms', 'Jump: arms swung up at take-off, eased at landing'], ['punchroll', 'Fists: the forearm turns smoothly through a punch'], ['turnroll', 'Tractor, quad, scooter: roll out, rider leans in'], ['mantle', 'Climbing onto a wall or a car roof'], ['motolife', 'A bike rider sits to what it does'], ['motosteer', 'The bike quicker and tighter into a turn'], ['rollrise', 'Up out of a roll over a few frames'], ['truncheon', 'Police: the truncheon held clear of the head'], ['crowdcam', 'Camera: up over a crowd, not into his head'], ['cordon', 'Police: a few cars and officers, taking turns'], ['stagger', 'Fists: a body shot staggers, not a bow'], ['apart', 'Fists: hands and heads kept out of the other man'], ['planted', 'Fists: a knock walked off, not slid'], ['learnt', 'The "Enter vehicle" prompt goes once learnt'], ['frontmount', 'Over the bike\'s bars: the legs drawn as posed'], ['motohead', 'A bike\'s lean and front eased: his head not kicked'], ['drivelife', 'A driver sits to what his car does'], ['kerbspring', 'A car up and down a kerb on its springs'], ['boardease', 'Getting in and out of a car eased']]
const ruleOn = (s, rule) => !String(s.rules_off || '').split(' ').includes(rule)

const SLOTS_KEY = 'chore-a-gry-devslots-v1'
// (a dev save loaded back: where to put him once the page is up again, in this tab only)
const RESUME_KEY = 'chore-a-gry-dev-resume'
const esc = (s) => String(s ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]))
const store = {
  get(k) { try { return localStorage.getItem(k) } catch (e) { return null } },
  set(k, v) { try { localStorage.setItem(k, v); return true } catch (e) { return false } },
  del(k) { try { localStorage.removeItem(k) } catch (e) { /* private mode */ } },
}

let ctx = null // main.js's (attach)
let list = null // the story's scenes and the scene under way (`story list`)
let isOpen = false
let realKey = '', devKey = ''
let lastSave = ''
const waiting = [] // `dev save` asked for: resolved by the next save
// the scenes whose stages are shown or hidden other than by default (the scene under way open)
const toggled = new Set()
let focusKey = '' // the item the pad (or the keyboard) is on, kept across a redraw

// ---------------------------------------------------------------- the save
// The key the game saves under: the dev save when on (first filled from the real one).
export function saveKey(real) {
  realKey = real
  if (!ON) return real
  devKey = real + '-dev'
  if (!store.get(devKey) && store.get(real)) store.set(devKey, store.get(real))
  return devKey
}
// every save the game writes (main.js `hw.save`)
export function saved(s) {
  lastSave = s
  while (waiting.length) waiting.shift()(s)
}
const freshSave = () => new Promise((res) => {
  waiting.push(res)
  ctx.cmd('dev save')
  setTimeout(() => res(lastSave || store.get(devKey) || ''), 3000)
})
const slots = () => { try { return JSON.parse(store.get(SLOTS_KEY) || '{}') } catch (e) { return {} } }

// ---------------------------------------------------------------- what the game says
// the `dev` panel: the answer to `story list`
export function panel(j) {
  if (!ON) return
  // (another scene under way: its stages shown, the rest hidden, whatever was toggled before)
  if (list && list.scene !== j.scene) toggled.clear()
  list = j
  if (isOpen) draw()
}
const snap = () => window.__hwSnap || {}
// the mark of the scene under way nearest him, and how far
function nearest() {
  const s = snap(), at = (list && list.scene === s.story_scene && list.at) || {}
  let best = ['', Infinity]
  for (const [k, p] of Object.entries(at)) { const d = Math.hypot(p[0] - s.x, p[1] - s.z); if (d < best[1]) best = [k, d] }
  return best
}
// the harness's snapshot fields (harness/docs/dev.md)
export function state() {
  if (!ON) return { dev_on: false }
  const [near, d] = nearest()
  const f = document.querySelector('#devmenu .pfocus')
  return {
    dev_on: true, dev_open: isOpen, dev_badge: !!$('devbadge'), dev_scenes: list ? list.scenes.length : 0, dev_list_scene: list ? list.scene : '',
    dev_near: near, dev_near_d: Number.isFinite(d) ? Math.round(d * 10) / 10 : -1, dev_focus: f ? (f.dataset.key || f.textContent.trim()) : '',
    dev_slots: Object.keys(slots()).join(','), dev_save: devKey,
  }
}

// ---------------------------------------------------------------- opening and closing
function show(on, how) {
  if (!ON || on === isOpen) return
  isOpen = on
  const m = $('devmenu')
  if (on) {
    ctx.cmd('story list')
    draw()
    m.style.display = 'flex'
    // (the mouse is the menu's: the pointer let go, which brings the pause menu up under it)
    if (document.pointerLockElement) document.exitPointerLock()
    if (how !== 'pad') setTimeout(() => { const b = m.querySelector('.drow.cur .djump') || m.querySelector('.djump') || m.querySelector('button'); if (b && !m.contains(document.activeElement)) b.focus({ preventScroll: true }) }, 0)
  } else {
    m.style.display = 'none'
    // back into the game: from a click or a key, the pointer taken again (the pause menu goes)
    if (how === 'act' && ctx.started() && !document.pointerLockElement && !ctx.byPad() && !params.get('auto')) {
      try { const p = document.body.requestPointerLock(); if (p && p.catch) p.catch(() => {}) } catch (e) { /* the pause menu stays */ }
    }
  }
}
// what gamepad.js asks: whether it is on and up, its items in order, open and close
const forPad = {
  on: ON,
  isOpen: () => isOpen,
  toggle: (how) => show(!isOpen, how),
  close: () => show(false, 'pad'),
  items: () => [...document.querySelectorAll('#devmenu button:not([disabled]), #devmenu input')].filter((e) => e.getClientRects().length),
  focused: (el) => { focusKey = el ? el.dataset.key || '' : '' },
}
if (ON) window.__devMenu = forPad

// ---------------------------------------------------------------- the menu
const hh = (h) => { const m = Math.round((((h % 24) + 24) % 24) * 60); return String(Math.floor(m / 60)).padStart(2, '0') + ':' + String(m % 60).padStart(2, '0') }
const money = (n) => '£' + Math.round(n || 0).toLocaleString()
const btn = (key, label, attrs = '', cls = '') => `<button type="button" data-key="${esc(key)}" class="${cls}" ${attrs}>${label}</button>`

function sceneRow(sc, cur) {
  const playable = sc.kind !== 'barks'
  const open = toggled.has(sc.id) !== cur
  const tag = sc.kind === 'barks' ? '<i class="dno">lines in passing</i>' : `<i class="${sc.met ? 'dyes' : 'dno'}">${sc.met ? 'needs met' : 'needs not met'}</i>`
  const head = `<b>${sc.act}·${sc.beat}</b> ${esc(sc.title)} <em>${esc(sc.id)}</em>${sc.draft ? ' <i class="ddraft">draft</i>' : ''} ${tag}${sc.done ? ' <i class="ddone">done</i>' : ''}${sc.time !== null ? ` <i>${hh(sc.time)}</i>` : ''}`
  let o = `<div class="drow${cur ? ' cur' : ''}" title="needs: ${esc(sc.needs.join(', ') || 'nothing')}">`
  o += playable ? btn('jump:' + sc.id, head, `data-jump="${esc(sc.id)}"`, 'djump') : `<span class="djump off">${head}</span>`
  if (playable && sc.stages.length) o += btn('open:' + sc.id, open ? 'Stages ▾' : 'Stages ▸', `data-open="${esc(sc.id)}"`, 'dopen')
  o += '</div>'
  if (playable && open) {
    o += '<div class="dstages">' + sc.stages.map(([id, verb, text], i) =>
      btn(`jump:${sc.id}:${id}`, `<b>${i + 1}</b> ${esc(id)} <em>${esc(verb)}</em>${text ? ' · ' + esc(text) : ''}`, `data-jump="${esc(sc.id)}" data-stage="${esc(id)}"`, cur && list.stage === id ? 'cur' : '')).join('') + '</div>'
  }
  return o
}

function draw() {
  const m = $('devmenu')
  if (!m) return
  const s = snap()
  const scenes = (list && list.scenes) || []
  const cur = scenes.find((x) => x.id === s.story_scene)
  const now = s.story_scene ? `${esc(s.story_scene)} · ${esc(s.story_stage_id || '-')} (${s.story_n || 0} done)` : 'no scene on'
  let o = `<div class="dbox"><div class="dhead"><h2>DEV</h2><p class="dnow">${now} · ${hh(s.hour ?? 12)} · ${money(s.cash)}</p>${btn('close', 'Close <kbd>F9</kbd>', 'data-do="close"', 'dclose')}</div>`
  // the tools (on the right; the scenes on the left)
  o += '<div class="dbody"><div class="dtools"><div class="dsec"><h3>This scene</h3><p>'
  o += btn('restart', 'Restart scene', `data-do="restart"${cur ? '' : ' disabled'}`) + btn('restage', 'Restart stage', `data-do="restage"${cur ? '' : ' disabled'}`) + btn('skip', 'Skip stage', `data-do="skip"${cur ? '' : ' disabled'}`)
  o += '</p><h3>Switches</h3><p>'
  o += btn('god', 'Invulnerable: ' + (s.dev_god ? 'on' : 'off'), 'data-do="god"', s.dev_god ? 'on' : '') +
    btn('noheat', 'No police: ' + (s.dev_noheat ? 'on' : 'off'), 'data-do="noheat"', s.dev_noheat ? 'on' : '') +
    btn('blend', 'Pose blending: ' + (s.blend_on !== false ? 'on' : 'off'), 'data-do="blend"', s.blend_on !== false ? 'on' : '') +
    RULES.map(([rule, name]) => btn('rule-' + rule, name + ': ' + (ruleOn(s, rule) ? 'on' : 'off'), `data-rule="${rule}"`, ruleOn(s, rule) ? 'on' : '')).join('') +
    btn('perf', 'Frame times: ' + (ctx.perfOn() ? 'on' : 'off'), 'data-do="perf"', ctx.perfOn() ? 'on' : '')
  o += '</p><h3>Money</h3><p>' + [100, 1000, 10000].map((n) => btn('cash+' + n, '+' + money(n), `data-cash="${n}"`)).join('') + btn('cash0', 'None', 'data-cash="0"') + '</p>'
  o += '<h3>Time of day</h3><p>' + [5, 7, 9, 12, 15, 17.5, 19.5, 21, 23, 2].map((h) => btn('time' + h, hh(h), `data-time="${h}"`)).join('') + '</p>'
  // the day's clock (core/src/daytime.rs): how fast it runs, or stopped
  const run = s.clock_run !== false, speed = s.clock_speed || 1
  o += `<h3>Clock <em class="dnote">${s.clock_text || ''}${run ? '' : ' stopped'}</em></h3><p>` +
    [1, 10, 60].map((x) => btn('clock' + x, '×' + x, `data-clock="${x}"`, run && speed === x ? 'on' : '')).join('') +
    btn('clockstop', run ? 'Stop' : 'Run', `data-clock="${run ? 'stop' : 'run'}"`, run ? '' : 'on') + '</p></div>'
  // teleport: the marks of the scene under way, and the places of every scene
  const at = list && list.scene ? Object.keys(list.at || {}) : []
  const places = [...new Set(scenes.flatMap((x) => x.places))].sort()
  o += '<div class="dsec"><h3>Teleport</h3>'
  o += at.length ? `<p><span class="dlab">Marks of ${esc(list.scene)}</span>${at.map((k) => btn('mark:' + k, esc(k), `data-mark="${esc(k)}"`)).join('')}</p>` : '<p class="dnote">No scene on: no marks.</p>'
  o += `<p><span class="dlab">Places</span>${places.map((p) => btn('place:' + p, esc(p), `data-place="${esc(p)}"`)).join('')}</p></div>`
  // dev saves
  const sl = slots()
  o += '<div class="dsec"><h3>Dev saves</h3><p>Played on a save of its own; the real one is left alone.</p>'
  o += `<p><input id="devslot" data-key="slotname" type="text" maxlength="40" placeholder="${esc(s.story_scene || 'free play')}${s.story_stage_id ? ' ' + esc(s.story_stage_id) : ''}" />${btn('slotsave', 'Save to slot', 'data-do="slotsave"')}</p>`
  o += Object.entries(sl).map(([k, v]) => `<p class="dslot"><span>${esc(k)} <em>${esc(v.scene || 'free play')}${v.stage ? ' · ' + esc(v.stage) : ''} · ${esc((v.at || '').slice(0, 16).replace('T', ' '))}</em></span>${btn('load:' + k, 'Load', `data-load="${esc(k)}"`)}${btn('del:' + k, 'Delete', `data-del="${esc(k)}"`)}</p>`).join('')
  o += `<p>${btn('toreal', 'Copy to my real save…', 'data-do="toreal"')}${btn('fresh', 'Fresh dev save…', 'data-do="fresh"')}</p></div></div>`
  // the scenes
  o += '<div class="dsec dlist">'
  if (!scenes.length) o += '<h3>Scenes</h3><p class="dnote">The scenes come once the game is running.</p>'
  const groups = [
    ['The story', scenes.filter((x) => x.kind === 'story')],
    ['The days before the fair', scenes.filter((x) => x.kind === 'errand' || (x.id.startsWith('days-')))],
    ['Lines in passing (never played)', scenes.filter((x) => x.kind === 'barks' && !x.id.startsWith('days-'))],
  ]
  for (const [name, rows] of groups) {
    if (!rows.length) continue
    o += `<h3>${name}</h3>`
    let act = null
    for (const sc of rows) {
      if (name === 'The story' && sc.act !== act) { act = sc.act; o += `<h4>Act ${act}</h4>` }
      o += sceneRow(sc, sc.id === s.story_scene)
    }
  }
  o += '</div></div></div>'
  const had = focusKey || (document.activeElement && m.contains(document.activeElement) && document.activeElement.dataset.key) || ''
  const typed = $('devslot') ? $('devslot').value : ''
  m.innerHTML = o
  if ($('devslot')) $('devslot').value = typed
  if (had) {
    const e = m.querySelector(`[data-key="${CSS.escape(had)}"]`)
    if (e) { if (!focusKey) e.focus({ preventScroll: true }); else e.classList.add('pfocus') }
  }
}

// ---------------------------------------------------------------- doing
function jump(id, stage) {
  ctx.cmd(`story jump ${id}${stage ? ' ' + stage : ''}`)
  ctx.cmd('story list')
}
async function act(e) {
  const b = e.target.closest('button')
  if (!b || !$('devmenu').contains(b)) return
  e.stopPropagation()
  const d = b.dataset, s = snap()
  if (d.jump) { jump(d.jump, d.stage); show(false, 'act'); return }
  if (d.open) { if (toggled.has(d.open)) toggled.delete(d.open); else toggled.add(d.open); draw(); return }
  if (d.mark) { ctx.cmd('story tp ' + d.mark); return }
  if (d.place) { ctx.cmd('place ' + d.place); return }
  if (d.time) { ctx.cmd('time ' + d.time); later(); return }
  if (d.clock) { ctx.cmd('clock ' + d.clock); later(); return }
  if (d.rule) { ctx.cmd(`rule ${d.rule} ${ruleOn(s, d.rule) ? 0 : 1}`); later(); return }
  if (d.cash) { ctx.cmd('cash ' + (Number(d.cash) === 0 ? 0 : (s.cash || 0) + Number(d.cash))); later(); return }
  if (d.load) return loadSlot(d.load)
  if (d.del) { const sl = slots(); delete sl[d.del]; store.set(SLOTS_KEY, JSON.stringify(sl)); draw(); return }
  switch (d.do) {
    case 'close': show(false, 'act'); break
    case 'restart': if (s.story_scene) { jump(s.story_scene); show(false, 'act') } break
    case 'restage': if (s.story_scene) { jump(s.story_scene, s.story_stage_id); show(false, 'act') } break
    case 'skip': ctx.cmd('story skip'); ctx.cmd('story list'); later(); break
    case 'god': ctx.cmd('dev god ' + (s.dev_god ? 0 : 1)); later(); break
    case 'noheat': ctx.cmd('dev noheat ' + (s.dev_noheat ? 0 : 1)); later(); break
    case 'blend': ctx.cmd('blend ' + (s.blend_on !== false ? 0 : 1)); later(); break
    case 'perf': ctx.perf(!ctx.perfOn()); draw(); break
    case 'slotsave': {
      const name = ($('devslot').value || '').trim() || `${s.story_scene || 'free play'}${s.story_stage_id ? ' ' + s.story_stage_id : ''}`
      const save = await freshSave()
      const sl = slots()
      sl[name] = { save, scene: snap().story_scene || '', stage: snap().story_stage_id || '', at: new Date().toISOString() }
      store.set(SLOTS_KEY, JSON.stringify(sl))
      ctx.toast('DEV: SAVED TO "' + name.toUpperCase() + '"')
      $('devslot').value = ''
      draw()
      break
    }
    case 'toreal': {
      const save = await freshSave()
      if (save && confirm('Put this dev game in place of your real saved game? The real one is kept aside as "' + realKey + '-before-dev".')) {
        const old = store.get(realKey)
        if (old) store.set(realKey + '-before-dev', old)
        store.set(realKey, save)
        ctx.toast('DEV: COPIED TO YOUR REAL SAVE')
      }
      break
    }
    case 'fresh':
      if (confirm('Throw the dev save away and start the dev game fresh? (Your real save is left alone.)')) {
        if (window.hw) window.hw.save = () => {}
        store.del(devKey)
        location.reload()
      }
      break
  }
}
// (a change the game makes on its next frame: drawn again once it has)
const later = () => setTimeout(() => { if (isOpen) draw() }, 120)

// A dev save loaded back: the page is reloaded on it (the running game must not save over it
// first), and once it is up he is put back on the stage it was saved on.
function loadSlot(name) {
  const v = slots()[name]
  if (!v || !v.save) return
  if (window.hw) window.hw.save = () => {}
  store.set(devKey, v.save)
  try { sessionStorage.setItem(RESUME_KEY, JSON.stringify({ scene: v.scene, stage: v.stage })) } catch (e) { /* the scene starts from its beginning */ }
  location.reload()
}
function resume() {
  let r = null
  try { r = JSON.parse(sessionStorage.getItem(RESUME_KEY) || 'null'); sessionStorage.removeItem(RESUME_KEY) } catch (e) { return }
  if (!r || !r.scene || !r.stage) return
  // (the saved scene starts from its beginning as the game comes up: then on to the stage)
  const t = setInterval(() => {
    const s = window.__hwSnap
    if (!window.__hwReady || !s) return
    clearInterval(t)
    ctx.cmd(`story jump ${r.scene} ${r.stage} keep`)
  }, 200)
}

// ---------------------------------------------------------------- main.js
// `c`: cmd(line) (a game command), perf(on) and perfOn() (the frame-time overlay), started(),
// byPad() (gamepad.js: the pad runs the game), toast(text)
export function attach(c) {
  ctx = c
  if (!ON) return
  const style = document.createElement('style')
  style.textContent = CSS_TEXT
  document.head.append(style)
  const badge = document.createElement('div')
  badge.id = 'devbadge'
  badge.innerHTML = 'DEV <small></small>'
  badge.title = 'Developer mode (?dev=1): F9 opens the dev menu; this game is on the dev save'
  document.body.append(badge)
  const m = document.createElement('div')
  m.id = 'devmenu'
  m.setAttribute('role', 'dialog')
  m.setAttribute('aria-label', 'Developer menu')
  m.style.display = 'none'
  m.addEventListener('click', (e) => { if (e.target === m) show(false, 'act'); else act(e) })
  m.addEventListener('focusin', (e) => { if (e.target.dataset) { focusKey = ''; for (const p of m.querySelectorAll('.pfocus')) p.classList.remove('pfocus') } })
  document.body.append(m)
  addEventListener('keydown', (e) => {
    if (e.code === 'F9' && !e.repeat) { e.preventDefault(); e.stopPropagation(); show(!isOpen, 'act'); return }
    if (!isOpen) return
    if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); show(false, 'key'); return }
    if (e.key === 'Enter' && e.target && e.target.id === 'devslot') { e.preventDefault(); m.querySelector('[data-do=slotsave]').click() }
    // (the menu's keys are not the game's)
    if (m.contains(e.target)) e.stopPropagation()
  }, true)
  // the badge: what is switched on
  setInterval(() => {
    const s = snap()
    const what = [s.dev_god && 'invulnerable', s.dev_noheat && 'no police'].filter(Boolean).join(' · ')
    const sm = badge.querySelector('small')
    if (sm.textContent !== what) sm.textContent = what
  }, 300)
  resume()
}

// In the pause menu's colours (styles.css #menu): the dusk panel, the signwriter's gold, cream.
const CSS_TEXT = `
#devbadge { position:fixed; left:50%; top:6px; transform:translateX(-50%); z-index:30; pointer-events:none; font:900 15px/1 "Rockwell","Clarendon",Georgia,serif; letter-spacing:.08em; color:#f3c13a; background:#b3121a; padding:4px 8px 5px; border-radius:3px; box-shadow:0 2px 0 #3a0907, 0 2px 10px rgba(0,0,0,.5); }
#devbadge small { font:700 11px/1 Arial,sans-serif; letter-spacing:.04em; color:#f4ead2; margin-left:4px; }
#devbadge small:empty { display:none; }
#devmenu { --red:#b3121a; --sign:#f3c13a; --shade:#3a0907; --cream:#f4ead2; --dusk:14,10,16;
  position:fixed; inset:0; z-index:25; display:flex; align-items:flex-start; justify-content:center; background:rgba(var(--dusk),.72); color:var(--cream); padding:24px 16px; box-sizing:border-box; cursor:default; font:15px/1.35 Arial,"Helvetica Neue",sans-serif; }
#devmenu .dbox { background:rgba(var(--dusk),.96); border-left:4px solid var(--sign); width:min(1180px,100%); max-height:calc(100vh - 48px); overflow:auto; padding:14px 22px 18px; box-sizing:border-box; box-shadow:0 10px 40px rgba(0,0,0,.6); }
#devmenu .dhead { display:flex; align-items:center; gap:16px; position:sticky; top:-14px; background:rgb(var(--dusk)); margin:-14px -22px 6px; padding:12px 22px 8px; z-index:1; border-bottom:1px solid rgba(243,193,58,.3); }
#devmenu h2 { margin:0; font:900 28px/1 "Rockwell","Clarendon","Bookman Old Style",Georgia,serif; color:var(--sign); background:var(--red); padding:3px 10px 5px; text-shadow:2px 2px 0 var(--shade); }
#devmenu .dnow { margin:0; flex:1; font-size:14px; opacity:.9; }
#devmenu h3 { margin:12px 0 4px; font:800 13px/1.2 "Arial Narrow","Avenir Next Condensed",Arial,sans-serif; letter-spacing:.18em; text-transform:uppercase; color:var(--sign); }
#devmenu h4 { margin:10px 0 2px; font-size:13px; letter-spacing:.1em; opacity:.75; }
#devmenu p { margin:4px 0; }
#devmenu .dsec { border-top:1px solid rgba(244,234,210,.12); padding-top:2px; }
#devmenu .dbody { display:grid; grid-template-columns:minmax(0,1.3fr) minmax(0,1fr); gap:0 24px; align-items:start; }
#devmenu .dlist { order:-1; }
#devmenu .dtools .dlab { display:block; margin-top:4px; }
#devmenu .dlab { display:inline-block; min-width:120px; font-size:13px; opacity:.75; margin-right:6px; }
#devmenu .dnote { opacity:.7; font-style:italic; }
#devmenu button { font:inherit; font-size:14px; color:var(--cream); background:rgba(244,234,210,.08); border:1px solid rgba(244,234,210,.22); border-radius:4px; padding:4px 10px; margin:2px 6px 2px 0; cursor:pointer; text-align:left; }
#devmenu button:hover { background:rgba(243,193,58,.18); }
#devmenu button.on { background:var(--sign); color:#141210; border-color:var(--sign); font-weight:700; }
#devmenu button[disabled] { opacity:.35; cursor:default; }
#devmenu button.dclose { background:var(--sign); color:#141210; font-weight:800; border:0; box-shadow:0 3px 0 var(--shade); }
#devmenu kbd { font:inherit; font-size:12px; border:1px solid currentColor; border-radius:3px; padding:0 4px; margin-left:4px; }
#devmenu :focus-visible, #devmenu .pfocus { outline:3px solid var(--cream); outline-offset:2px; }
#devmenu .drow { display:flex; align-items:stretch; gap:0; margin:2px 0; }
#devmenu .djump { flex:1; margin-right:4px; }
#devmenu .djump b { color:var(--sign); display:inline-block; min-width:34px; }
#devmenu .djump em, #devmenu .dstages em, #devmenu .dslot em { font-style:normal; opacity:.6; font-size:13px; }
#devmenu span.djump.off { padding:4px 10px; opacity:.55; }
#devmenu .drow.cur .djump { border-color:var(--sign); background:rgba(243,193,58,.14); }
#devmenu i { font-style:normal; font-size:12px; padding:0 5px; border-radius:3px; margin-left:4px; background:rgba(244,234,210,.12); }
#devmenu i.dyes { background:#2f6b2f; }
#devmenu i.dno { background:#6b2f2f; }
#devmenu i.ddraft { background:#5a4a1a; }
#devmenu i.ddone { background:#24485e; }
#devmenu .dstages { margin:0 0 6px 34px; display:flex; flex-direction:column; align-items:stretch; }
#devmenu .dstages button { margin:1px 0; font-size:13px; }
#devmenu .dstages button b { color:var(--sign); display:inline-block; min-width:22px; }
#devmenu .dstages button.cur { border-color:var(--sign); }
#devmenu .dslot { display:flex; align-items:center; gap:8px; }
#devmenu .dslot span { flex:1; }
#devmenu input { font:inherit; font-size:14px; background:#000; color:var(--cream); border:1px solid rgba(244,234,210,.35); border-radius:4px; padding:4px 8px; margin-right:6px; width:min(320px,60%); }
@media (max-width:820px) { #devmenu .dbody { grid-template-columns:1fr; } #devmenu .dlist { order:0; } }
@media (max-width:600px) { #devmenu { padding:8px; } #devmenu .dbox { padding:10px 12px; max-height:calc(100vh - 16px); } #devmenu .dlab { display:block; } }
`
