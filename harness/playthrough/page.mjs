// The playthrough's part in the page: an init script that logs the game every few frames and
// steers the player on a journey (the driver).

// ------------------------------------------------------------------ in the page: the logger and the driver
// (an init script: it runs before main.js, wraps window.hw when main.js sets it, and steers the
// player when a journey is under way)
export const LOG_KEYS = ['t', 'fps', 'x', 'y', 'z', 'heading', 'speed', 'hp', 'dead', 'ragdoll', 'in_car', 'car_kmh', 'car_hp', 'car_tilt', 'car_wet', 'car_upper', 'boarding', 'heat', 'cops', 'cars', 'humans', 'humans_in_walls', 'in_wall', 'props', 'cells', 'nodes', 'district', 'place', 'street', 'cam', 'cam_yaw', 'hour', 'move', 'on', 'air_h', 'ahead', 'stamina', 'prompt', 'time_scale',
  'job', 'job_stage', 'job_stages', 'job_text', 'job_tx', 'job_tz', 'job_dist', 'job_last', 'job_in_car', 'job_timer', 'box_lock', 'box_foes', 'box_kos', 'box_landed', 'box_taken', 'bout', 'bout_result', 'gang_cars', 'gang_threat', 'gang_lads', 'search', 'searches', 'traps', 'horses', 'trap_dist', 'horse_dist', 'horses_near', 'trap_pops', 'pops', 'pop_last', 'people_pops', 'on_trap', 'gait', 'swim', 'stealth', 'alarm', 'caught', 'indoor', 'room', 'fov',
  'story_scene', 'story_stage', 'story_stage_id', 'story_n', 'story_mode', 'story_cut', 'story_shot', 'story_line', 'story_control', 'story_errors']
const LONG_KEYS = ['story_flags', 'story_known', 'story_words', 'story_done', 'story_text']
const HUD_IDS = ['map', 'job', 'prompt', 'toast', 'big', 'sobj', 'choices', 'fight', 'search', 'banner', 'heat', 'cash', 'weapon', 'rep', 'gang', 'radio', 'work', 'hp', 'ar', 'st', 'spd', 'carhp', 'district', 'street', 'stitle', 'spaper']

export function initScript(every) {
  return `(() => {
  const P = window.__pt = { ev: [], log: [], clk: [], clock: 0, places: null, ap: null, st: {}, every: ${every}, n: 0, sfx: {}, long: {} }
  const ev = (type, data) => P.ev.push([P.clock, type, data])
  P.evf = ev
  const LOG_KEYS = ${JSON.stringify(LOG_KEYS)}, LONG_KEYS = ${JSON.stringify(LONG_KEYS)}, HUD_IDS = ${JSON.stringify(HUD_IDS)}
  for (const k of ['error', 'warn']) { const o = console[k].bind(console); console[k] = (...a) => { try { ev('console.' + k, a.map((x) => (x && x.stack) ? String(x.stack).slice(0, 400) : String(x)).join(' ').slice(0, 600)) } catch (e) {} return o(...a) } }
  addEventListener('error', (e) => ev('pageerror', String(e.message || e).slice(0, 600)))
  addEventListener('unhandledrejection', (e) => ev('pageerror', 'unhandled rejection: ' + String(e.reason).slice(0, 500)))
  const story = (s) => {
    let j; try { j = JSON.parse(s) } catch (e) { return }
    const sub = j.sub ? (j.sub.who || '') + '|' + j.sub.text : ''
    if (sub !== P.st.sub) { P.st.sub = sub; ev('sub', j.sub ? { who: j.sub.who || '', text: String(j.sub.text).slice(0, 300), narr: !!j.sub.narr } : null) }
    P.st.subOn = !!j.sub
    const obj = j.obj || ''; if (obj !== P.st.obj) { P.st.obj = obj; ev('obj', obj) }
    const ch = j.ch ? j.ch.join(' | ') : ''; if (ch !== P.st.ch) { P.st.ch = ch; ev('choices', ch) }
    const ti = j.title ? j.title.join(' / ') : ''; if (ti !== P.st.ti) { P.st.ti = ti; if (ti) ev('title', ti) }
    const lb = !!j.lb; if (lb !== P.st.lb) { P.st.lb = lb; ev('letterbox', lb) }
    P.st.fadeV = j.fade || 0
    const fd = (j.fade || 0) > 0.5; if (fd !== P.st.fd) { P.st.fd = fd; ev('fade', fd) }
    const hint = j.hint || ''; if (hint !== P.st.hint) { P.st.hint = hint; if (hint) ev('hint', hint) }
  }
  const wrap = (h) => {
    const w = (k, f) => { if (typeof h[k] === 'function') h[k] = f(h[k]) }
    w('clock', (f) => (t) => { P.clock = t; return f(t) })
    w('places', (f) => (s) => { P.places = s; return f(s) })
    w('toast', (f) => (s) => { ev('toast', String(s)); return f(s) })
    w('big', (f) => (a, b) => { const k = (a || '') + '|' + (b || ''); if (k !== P.st.big) { P.st.big = k; if (a) ev('big', [String(a), String(b || '')]) } return f(a, b) })
    w('voice', (f) => (t) => { ev('voice', String(t)); if (/^days-neighbours\./.test(String(t))) P.barkAt = P.clock; return f(t) })
    w('music', (f) => (s) => { ev('music', s ? String(s) : ''); return f(s) })
    w('sfx', (f) => (n, v) => { const now = P.clock; if (!(P.sfx[n] > now - 1)) { P.sfx[n] = now; ev('sfx', String(n)) } return f(n, v) })
    w('panel', (f) => (name, s) => { if (name === 'story') story(s); return f(name, s) })
    return h
  }
  let hwObj
  Object.defineProperty(window, 'hw', { configurable: true, get() { return hwObj }, set(v) { hwObj = wrap(v) } })

  const overlap = () => {
    const sub = document.getElementById('sub')
    if (!sub || !sub.checkVisibility({ opacityProperty: true, visibilityProperty: true })) { if (P.st.ov) { P.st.ov = ''; ev('overlap', null) } return }
    const a = sub.lastElementChild ? sub.getBoundingClientRect() : null
    if (!a || a.width < 2) return
    const hits = []
    for (const id of HUD_IDS) {
      const e = document.getElementById(id)
      if (!e || !e.checkVisibility({ opacityProperty: true, visibilityProperty: true })) continue
      // (the WASTED / BUSTED message is a screen-wide tint: what is in the way is its words)
      const b = id === 'big' && e.firstElementChild ? [...e.children].map((c) => c.getBoundingClientRect()).filter((r) => r.width > 1).reduce((u, r) => ({ left: Math.min(u.left, r.left), top: Math.min(u.top, r.top), right: Math.max(u.right, r.right), bottom: Math.max(u.bottom, r.bottom), width: 9, height: 9 }), { left: 1e9, top: 1e9, right: -1e9, bottom: -1e9, width: 0, height: 0 }) : e.getBoundingClientRect()
      if (b.width < 2 || b.height < 2) continue
      const ix = Math.min(a.right, b.right) - Math.max(a.left, b.left), iy = Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top)
      if (ix > 4 && iy > 4) hits.push(id)
    }
    const k = hits.join(',')
    if (k !== (P.st.ov || '')) { P.st.ov = k; ev('overlap', hits.length ? { ids: hits, sub: [a.left, a.top, a.width, a.height].map(Math.round) } : null) }
  }

  // ---------------------------------------------------------------- the driver
  const wrapA = (a) => { while (a > Math.PI) a -= 2 * Math.PI; while (a < -Math.PI) a += 2 * Math.PI; return a }
  const KEYS = ['w', 'a', 's', 'd', 'shift']
  P.keys = {}
  const setKeys = (want) => { const T = window.hwTest; for (const k of KEYS) { const on = want.has(k); if (on !== !!P.keys[k]) { P.keys[k] = on; on ? T.down(k) : T.up(k) } } }
  P.stopDriving = () => { setKeys(new Set()); P.ap = null; P.wayQ = null }
  // the game's way round what is solid (\`way\`, core/src/sim/way.rs): asked, and answered in a
  // later snapshot's \`way\` (points \`x,z;x,z\`, or \`none\`)
  const parseWay = (w) => !w || w === 'none' ? null : w.split(';').map((q) => q.split(',').map(Number))
  const askWay = (s, a, b, r, cb) => {
    if (P.wayQ) return false
    P.wayQ = { prev: s.way, t: P.clock, cb }
    window.hwTest.cmd(\`way \${a[0].toFixed(1)} \${a[1].toFixed(1)} \${b[0].toFixed(1)} \${b[1].toFixed(1)} \${r}\`)
    return true
  }
  const wayAnswer = (s) => {
    const q = P.wayQ
    if (!q || (s.way === q.prev && P.clock - q.t < 0.6)) return
    P.wayQ = null
    try { q.cb(parseWay(s.way)) } catch (e) { ev('ap_error', String(e).slice(0, 200)) }
  }
  // a stretch of the route from point \`i\` to point \`j\` replaced by a way round (the vehicle
  // or the walker is \`r\` wide)
  const reroute = (ap, x, z, j, why) => {
    const s = window.__hwSnap, r = ap.mode === 'foot' ? 0.45 : ap.vehicle === 'horse' ? 1.0 : 1.2
    const to = ap.pts[j]
    return askWay(s, [x, z], to, r, (w) => {
      if (P.ap !== ap) return
      if (!w || w.length < 2) { P.wayNone = (P.wayNone || 0) + 1; ev('ap_way', { why, found: false, at: [Math.round(x), Math.round(z)], to: to.map(Math.round) }); return }
      ap.pts = [...w, ...ap.pts.slice(j + 1)]
      ap.slow = w.length
      ap.i = 0
      ap.trail = []
      // (the way round is better than a guess at a side; and following it is progress)
      ap.dodge = null
      ap.prog = P.clock
      ap.bestLeft = undefined
      ev('ap_way', { why, found: true, pts: w.length, to: to.map(Math.round) })
    })
  }
  const drive = (s) => {
    const ap = P.ap, T = window.hwTest
    if (!s || !T || ap.status !== 'go') return
    // down (knocked down, the car burnt out) or behind a fade (going down, a stage set up
    // again, a teleport): hands off; the journey is planned again from where he comes to
    if (s.dead || (P.st.fadeV || 0) > 0.3) { setKeys(new Set()); ap.rec = null; ap.trail = []; ap.held = P.clock; return }
    if (ap.held) { if (P.clock - ap.held < 0.6) return; ap.held = 0; ap.prog = P.clock }
    wayAnswer(s)
    const now = P.clock, x = s.x, z = s.z
    // a stop and search (core/src/prejudice.rs): he stands for it, as a sensible player does
    // (walking on 14 m is "failing to stop": heat, the police after him, nicked or flogged)
    if (!s.in_car && (s.search === 'approach' || s.search === 'search')) {
      setKeys(new Set()); ap.rec = null; ap.trail = []; ap.dodge = null; ap.prog = now; ap.crawl = 0
      if (!P.searchStood) { P.searchStood = true; P.searchesStood = (P.searchesStood || 0) + 1; ev('search_stood', { at: [Math.round(x), Math.round(z)] }) }
      return
    }
    P.searchStood = false
    // the car on fire (its health gone: it goes up 3 s later): out of it at once
    if (s.in_car && ap.vehicle === 'car' && (s.car_hp ?? 100) <= 2) { setKeys(new Set()); ap.status = 'bail'; ev('ap_bail', { at: [Math.round(x), Math.round(z)], hp: s.car_hp }); return }
    // the last stretch, off the road (a mark behind racking, a door): the way round, once the
    // ground there is built
    { const e = ap.pts[ap.pts.length - 1], n = ap.pts.length
      if (!ap.tailWay && n >= 2 && Math.hypot(e[0] - x, e[1] - z) < 70) { const k = Math.max(0, n - 2), from = k === 0 ? [x, z] : ap.pts[k]; ap.tailWay = true; if (k > 0) askWay(s, from, e, ap.mode === 'foot' ? 0.45 : ap.vehicle === 'horse' ? 1.0 : 1.2, (w) => { if (P.ap === ap && w && w.length > 2) { ap.pts = [...ap.pts.slice(0, k), ...w]; ev('ap_way', { why: 'last stretch', found: true, pts: w.length }) } }) } }
    const pts = ap.pts
    const want = new Set()
    const v = s.in_car ? (s.car_kmh || 0) / 3.6 : (s.speed || 0)
    // where along the route he is (the nearest segment a little way back or ahead)
    let best = 1e9, bi = ap.i, bt = 0
    for (let i = Math.max(0, ap.i - 1); i < Math.min(pts.length - 1, ap.i + 14); i++) {
      const [ax, az] = pts[i], [bx, bz] = pts[i + 1], dx = bx - ax, dz = bz - az, L2 = dx * dx + dz * dz || 1e-6
      let t = ((x - ax) * dx + (z - az) * dz) / L2; t = Math.max(0, Math.min(1, t))
      const d = Math.hypot(x - (ax + dx * t), z - (az + dz * t))
      if (d < best) { best = d; bi = i; bt = t }
    }
    if (bi > ap.i) ap.prog = now
    ap.i = bi
    const end = pts[pts.length - 1], left = Math.hypot(end[0] - x, end[1] - z)
    if (left < (ap.bestLeft ?? 1e9) - 3) { ap.bestLeft = left; ap.prog = now }
    // arrived: stop (a vehicle brakes to a stand)
    if (left < ap.r || ap.stopping) {
      ap.stopping = true
      if (s.in_car && v > 0.8) { want.add('s'); setKeys(want); return }
      setKeys(want); ap.status = 'arrived'; return
    }
    // the point to head for: a little way along the route
    const look = ap.mode === 'foot' ? 3.2 : Math.max(7, v * 1.1)
    let i = bi, rem = look, px = pts[bi][0] + (pts[bi + 1][0] - pts[bi][0]) * bt, pz = pts[bi][1] + (pts[bi + 1][1] - pts[bi][1]) * bt
    let lx = px, lz = pz
    while (true) {
      const nx = pts[i + 1][0], nz = pts[i + 1][1], d = Math.hypot(nx - lx, nz - lz)
      if (d >= rem) { lx += (nx - lx) * rem / d; lz += (nz - lz) * rem / d; break }
      rem -= d; lx = nx; lz = nz; i++
      if (i >= pts.length - 1) break
    }
    // off the route by a lot (knocked aside, a wrong turn): head back to it first
    if (best > 14) { lx = px; lz = pz }
    // steering round what stopped it (a stopped car, a post): the point to head for moved to one
    // side of the route for a few seconds (right first, the overtaking side, then left)
    if (ap.dodge && now < ap.dodge.until) {
      const fx = pts[bi + 1][0] - pts[bi][0], fz = pts[bi + 1][1] - pts[bi][1], L = Math.hypot(fx, fz) || 1
      // (left of the way along the route is (fz, -fx), as the lanes are offset)
      lx += (fz / L) * ap.dodge.side * 3.0; lz += (-fx / L) * ap.dodge.side * 3.0
    } else ap.dodge = null
    const bear = Math.atan2(lx - x, lz - z)
    // unstuck manoeuvres
    if (ap.rec && now < ap.rec.until) {
      const ks = ap.rec.then && now > ap.rec.switchAt ? ap.rec.then : ap.rec.keys
      // (backing up: at a crawl, a few metres, not back down the road)
      for (const k of ks) if (!(ap.rec.crawl && k === 's' && (s.car_kmh || 0) > 9)) want.add(k)
      if (ap.rec.jump && !ap.rec.jumped) { ap.rec.jumped = true; T.tap('space') }
      setKeys(want); return
    }
    ap.rec = null
    // stuck: keys on and going nowhere for a while; at the wheel a knock (the speed gone at
    // once, or the car hurt) counts at once, and so does a crawl against something for 1.5 s
    ap.trail = ap.trail || []
    if (!ap.trail.length || now - ap.trail[ap.trail.length - 1][0] >= 0.5) { ap.trail.push([now, x, z]); if (ap.trail.length > 8) ap.trail.shift() }
    const old = ap.trail[0]
    const moved = old ? Math.hypot(x - old[1], z - old[2]) : 99
    let why = null
    if (s.in_car) {
      const hp = s.car_hp ?? 100
      // (the speed and health of the last second: a knock spreads over a few snapshots)
      ap.vh = (ap.vh || []).filter((q) => now - q[0] < 1.0); ap.vh.push([now, v, hp])
      if (v < 1.6 && ap.vh.some((q) => q[1] > 5)) why = 'hit'
      if (v < 3 && ap.vh.some((q) => q[2] > hp + 4)) why = 'hit'
      if (P.keys.w && v < 1.0) { ap.crawl = ap.crawl || now; if (now - ap.crawl > 1.5) why = why || 'crawl' } else ap.crawl = 0
    }
    if (!why && old && now - old[0] >= 3 && moved < (s.in_car ? 1.5 : 0.9)) why = 'still'
    if (why && now - (ap.started || 0) > 3) {
      ap.tries = (ap.tries || 0) + 1
      ap.trail = []; ap.crawl = 0; ap.vh = []
      if (why === 'hit') P.hits = (P.hits || 0) + 1
      P.evf(why === 'hit' ? 'ap_hit' : 'ap_stuck', { x: Math.round(x), z: Math.round(z), tries: ap.tries, mode: ap.mode, why, hp: s.car_hp })
      if (ap.tries > (s.in_car ? 9 : 8)) { setKeys(new Set()); ap.status = 'stuck'; return }
      // a way round what is in the way, to a point of the route 25 m or more on (further each try)
      { let j = bi + 1, d = 0; const far = 25 + 10 * (ap.tries - 1)
        while (j < pts.length - 1 && d < far) { d += Math.hypot(pts[j + 1][0] - pts[j][0], pts[j + 1][1] - pts[j][1]); j++ }
        reroute(ap, x, z, Math.min(j, pts.length - 1), why) }
      if (s.in_car) {
        // back up straight (longer each try), then steer past on one side (right, the
        // overtaking side, then left, ...) at a crawl
        const side = (ap.tries % 2) ? -1 : 1, back = Math.min(2.6, 1.2 + 0.3 * ap.tries)
        ap.rec = { until: now + back, keys: ['s'], crawl: true }
        ap.dodge = { side, until: now + back + 4.5 }
      } else {
        const seq = [{ keys: ['w'], jump: true, t: 0.8 }, { keys: ['a', 'w'], t: 1.0 }, { keys: ['d', 'w'], t: 1.4 }, { keys: ['s', 'a'], t: 1.0 }, { keys: ['d'], t: 1.6 }, { keys: ['w'], jump: true, t: 0.8 }, { keys: ['a'], t: 2.0 }, { keys: ['s', 'd'], t: 1.2 }]
        const r = seq[(ap.tries - 1) % seq.length]
        ap.rec = { until: now + r.t, keys: r.keys, jump: r.jump }
      }
      setKeys(want); return
    }
    if (now - (ap.prog || now) > 40) { setKeys(new Set()); ap.status = 'stuck'; return }
    if (ap.mode === 'foot') {
      // the follow camera looks at him from behind: W walks the way it looks; the mouse turns it
      const cb = typeof s.cam_yaw === 'number' ? s.cam_yaw : Math.atan2(x - s.cam[0], z - s.cam[2])
      const err = wrapA(bear - cb)
      const k = P.radPerPx || 0.003
      const mdx = Math.max(-45, Math.min(45, err / k * 0.18))
      if (Math.abs(mdx) > 0.3) T.mouse(mdx, 0)
      if (Math.abs(err) < 1.1) want.add('w')
      if (left > 25 && Math.abs(err) < 0.35 && (s.stamina ?? 1) > 0.4 && !s.blown) want.add('shift')
    } else {
      // at the wheel (or the reins): steer for the point, keep to a speed the road ahead allows
      const err = wrapA(bear - s.heading)
      if (ap.sign === undefined) {
        // which of A and D turns this one which way: try D for a moment once it is rolling
        if (!ap.cal && v > 2.5) ap.cal = { t: now, h: s.heading }
        if (ap.cal && now - ap.cal.t < 0.45) { want.add('w'); want.add('d') }
        else if (ap.cal) { const dh = wrapA(s.heading - ap.cal.h); if (Math.abs(dh) > 0.02) { ap.sign = dh > 0 ? 1 : -1; P.evf('ap_cal', { sign: ap.sign, dh: Math.round(dh * 1000) / 1000 }) } else ap.cal = null; want.add('w') }
        else want.add('w')
        setKeys(want); return
      }
      // the sharpest turn in the stretch it could still brake for
      let turn = 0, d0 = 0, a0 = null, turnAt = 0
      const span = Math.max(25, v * 3.5)
      for (let j = bi; j < pts.length - 1 && d0 < span; j++) {
        const a = Math.atan2(pts[j + 1][0] - pts[j][0], pts[j + 1][1] - pts[j][1])
        if (a0 !== null) { const t = Math.abs(wrapA(a - a0)); if (t > turn) { turn = t; turnAt = d0 } }
        a0 = a; d0 += Math.hypot(pts[j + 1][0] - pts[j][0], pts[j + 1][1] - pts[j][1])
      }
      const horse = ap.vehicle === 'horse'
      // (careful: the days before the fair, errands about the estate with people on the
      // pavements, where a knock calls the police)
      const top = horse ? 9 : ap.fast ? 16 : ap.careful ? 10 : 12.5
      let vt = top
      if (turn > 1.0) vt = horse ? 4 : 5.5; else if (turn > 0.6) vt = horse ? 5.5 : 7.5; else if (turn > 0.3) vt = horse ? 7 : 10
      // (a bend further off allows a little more now: there is room to brake for it)
      if (turn > 0.3 && turnAt > 12) vt = Math.min(top, vt + (turnAt - 12) * 0.25)
      // slow for a junction ahead (traffic crossing, a car turning out)
      for (const jn of ap.junc || []) {
        const dx = jn[0] - x, dz = jn[1] - z, d = Math.hypot(dx, dz)
        if (d < 30 && (dx * Math.sin(s.heading) + dz * Math.cos(s.heading)) > -2) vt = Math.min(vt, horse ? 6 : (d < 12 ? 7 : 8.5))
      }
      if (Math.abs(err) > 1.2) vt = 4
      if (left < 30) vt = Math.min(vt, Math.max(3, left * 0.35))
      if (ap.dodge) vt = Math.min(vt, 4.5)
      // a way round off the road (out of a field's gate, over the pavement): at a walk
      if (bi < (ap.slow || 0) - 1) vt = Math.min(vt, horse ? 2.2 : 3)
      const steer = err * ap.sign
      if (Math.abs(steer) > 0.05) { if (Math.abs(steer) > 0.2 || (P.n % 2)) want.add(steer > 0 ? 'd' : 'a') }
      if (v < vt) want.add('w')
      else if (v > vt + 1.5) want.add('s')
    }
    setKeys(want)
  }

  const tick = () => {
    const now = performance.timeOrigin + performance.now()
    P.clk.push([now, P.clock])
    const s = window.__hwSnap
    if (s && !s.error) {
      if (P.n % P.every === 0) {
        const r = { w: Math.round(now), c: P.clock }
        for (const k of LOG_KEYS) if (k in s) r[k] = s[k]
        for (const k in s) if (/^park/.test(k)) r[k] = s[k]
        try { const rs = window.hwTest && window.hwTest.snapshot(); if (rs) { r.radio_on = rs.radio_on; r.radio_heard = rs.radio_heard; r.radio_playing = rs.radio_playing } } catch (e) {}
        r.sub = P.st.subOn ? 1 : 0
        r.ap = P.ap ? P.ap.status : ''
        r.keys = KEYS.filter((k) => P.keys[k]).join('')
        P.log.push(r)
        for (const k of LONG_KEYS) if (k in s && s[k] !== P.long[k]) { P.long[k] = s[k]; ev('field', [k, String(s[k]).slice(0, 2000)]) }
      }
      if (P.n % 15 === 0) overlap()
      if (P.ap) { try { drive(s) } catch (e) { ev('ap_error', String(e && e.stack || e).slice(0, 300)); P.stopDriving() } }
    }
    P.n++
    requestAnimationFrame(tick)
  }
  requestAnimationFrame(tick)
})()`
}
