// Chore-A-Gry - page side: input, HUD, minimap and synthesized audio.
// The game itself is a Rust WebAssembly module: the Bevy/WebGPU client in ./pkg-webgpu.
// The controller is gamepad.js (`gp`): what it gives is added to the keyboard's and the mouse's.
// the feedback form, first: its key listener must come before the page's others (all but
// mobile.js's Alt+Enter, which its imports bring in ahead of it), to keep the keys typed into
// the form from the game
import * as feedback from './feedback.js'
import { gp } from './gamepad.js'

// the public beta's pieces (the browser check and its page, the version, feedback, debug info,
// saves to a file, credits) and the controls the menu lists: their own files
import * as beta from './beta.js'
// the anonymous stats (off unless config.js STATS is on and the player has not opted out): right
// after beta.js, so that its error taps hear the early errors
import * as telemetry from './telemetry.js'
import './controls.js'
// the graphics preset (low, medium, high) and its button on the menu
import * as quality from './quality.js'
import * as route from './route.js'
// the developer's menu (`?dev=1`): nothing at all without it
import * as dev from './dev.js'
// how fast the day goes by (core/src/daytime.rs)
import { CLOCK_MINUTES } from './config.js'
// phones and tablets (landscape only, the render scale), and full screen on every platform
import * as mobile from './mobile.js'
// the Pavement Proficiency's clipboard and card (core/src/proficiency.rs)
import * as prof from './prof.js'

const $ = (id) => document.getElementById(id)
const params = new URLSearchParams(location.search)
const AUTO = params.get('auto') // test hook: drive | walk | rampage | test (the harness)
// the harness (?auto=test): the game steps 1/60 s a frame and its clock is what `wait` counts;
// it starts once the game is ready
const TEST = AUTO === 'test'
// `&step=real` (harness/gpu/drive.mjs): under the harness, but the game steps by the wall clock
// as in play, so a slow frame is followed by a longer step, as the player gets
const REAL_STEP = params.get('step') === 'real'
let gameClock = 0

// ---------------------------------------------------------------- audio
class Sfx {
  init() {
    if (this.ctx) { if (this.ctx.state === 'suspended') this.ctx.resume(); return }
    const AC = window.AudioContext || window.webkitAudioContext
    if (!AC) return
    const c = (this.ctx = new AC())
    // master chain with a gentle compressor so explosions do not clip
    const comp = c.createDynamicsCompressor(); comp.threshold.value = -14; comp.ratio.value = 5
    this.master = c.createGain(); this.master.gain.value = 0.55
    this.master.connect(comp); comp.connect(c.destination)
    const len = c.sampleRate * 2
    this.noise = c.createBuffer(1, len, c.sampleRate)
    const d = this.noise.getChannelData(0)
    for (let i = 0; i < len; i++) d[i] = Math.random() * 2 - 1
    const loopNoise = () => { const n = c.createBufferSource(); n.buffer = this.noise; n.loop = true; n.start(); return n }

    // --- engine: two detuned saws + sub + exhaust noise, pitch follows a gearbox model
    this.eng = c.createOscillator(); this.eng.type = 'sawtooth'
    this.eng2 = c.createOscillator(); this.eng2.type = 'sawtooth'
    this.engSub = c.createOscillator(); this.engSub.type = 'square'
    this.engFilter = c.createBiquadFilter(); this.engFilter.type = 'lowpass'; this.engFilter.frequency.value = 500; this.engFilter.Q.value = 2
    this.engGain = c.createGain(); this.engGain.gain.value = 0
    const subG = c.createGain(); subG.gain.value = 0.6
    this.eng.connect(this.engFilter); this.eng2.connect(this.engFilter); this.engSub.connect(subG); subG.connect(this.engFilter)
    const ex = loopNoise(); const exF = c.createBiquadFilter(); exF.type = 'bandpass'; exF.frequency.value = 160; exF.Q.value = 0.8
    this.exGain = c.createGain(); this.exGain.gain.value = 0.5
    ex.connect(exF); exF.connect(this.exGain); this.exGain.connect(this.engFilter)
    this.engFilter.connect(this.engGain); this.engGain.connect(this.master)
    this.eng.start(); this.eng2.start(); this.engSub.start()
    this.gear = 0; this.shiftT = 0

    // --- tyre squeal
    const sk = loopNoise(); const skF = c.createBiquadFilter(); skF.type = 'bandpass'; skF.frequency.value = 1900; skF.Q.value = 9
    const skF2 = c.createBiquadFilter(); skF2.type = 'bandpass'; skF2.frequency.value = 2600; skF2.Q.value = 12
    this.skidGain = c.createGain(); this.skidGain.gain.value = 0
    sk.connect(skF); sk.connect(skF2); skF.connect(this.skidGain); skF2.connect(this.skidGain); this.skidGain.connect(this.master)
    this.skF = skF

    // --- sirens: wail, yelp and a second out-of-phase unit
    const mkSiren = (detune) => {
      // British two-tone "nee-naw": a square LFO steps the pitch between two notes
      const o = c.createOscillator(); o.type = 'sawtooth'; o.frequency.value = 520; o.detune.value = detune
      const lfo = c.createOscillator(); lfo.type = 'square'; lfo.frequency.value = 0.95
      const lg = c.createGain(); lg.gain.value = 78
      lfo.connect(lg); lg.connect(o.frequency); lfo.start()
      const f = c.createBiquadFilter(); f.type = 'bandpass'; f.frequency.value = 1100; f.Q.value = 1.1
      const g = c.createGain(); g.gain.value = 0
      o.connect(f); f.connect(g); g.connect(this.master); o.start()
      return { o, lfo, lg, g }
    }
    this.sir = mkSiren(0); this.sir2 = mkSiren(-140)
    this.sir2.lfo.frequency.value = 0.82
    this.sirenMode = 0; this.sirenT = 0

    // --- helicopter
    const hn = loopNoise()
    const hf = c.createBiquadFilter(); hf.type = 'lowpass'; hf.frequency.value = 220
    const chop = c.createGain(); chop.gain.value = 0.5
    const cl = c.createOscillator(); cl.type = 'sawtooth'; cl.frequency.value = 12.5
    const clg = c.createGain(); clg.gain.value = 0.5
    cl.connect(clg); clg.connect(chop.gain); cl.start()
    const turbine = c.createOscillator(); turbine.type = 'sawtooth'; turbine.frequency.value = 410
    const tg = c.createGain(); tg.gain.value = 0.05
    this.heliGain = c.createGain(); this.heliGain.gain.value = 0
    hn.connect(hf); hf.connect(chop); chop.connect(this.heliGain)
    turbine.connect(tg); tg.connect(this.heliGain); turbine.start()
    this.heliGain.connect(this.master)

    // --- ambience: surf near the beach, city hum inland
    const sn = loopNoise(); const sf = c.createBiquadFilter(); sf.type = 'bandpass'; sf.frequency.value = 520; sf.Q.value = 0.4
    this.surfGain = c.createGain(); this.surfGain.gain.value = 0
    const swell = c.createGain(); swell.gain.value = 0.6
    const sl = c.createOscillator(); sl.frequency.value = 0.11
    const slg = c.createGain(); slg.gain.value = 0.4
    sl.connect(slg); slg.connect(swell.gain); sl.start()
    sn.connect(sf); sf.connect(swell); swell.connect(this.surfGain); this.surfGain.connect(this.master)
    const cn = loopNoise(); const cf = c.createBiquadFilter(); cf.type = 'lowpass'; cf.frequency.value = 140
    this.cityGain = c.createGain(); this.cityGain.gain.value = 0
    cn.connect(cf); cf.connect(this.cityGain); this.cityGain.connect(this.master)
    // --- horse and trap: iron tyres grinding on the road (the hoof beats are one-shots, see hooves())
    const tn = loopNoise(); this.tyreF = c.createBiquadFilter(); this.tyreF.type = 'bandpass'; this.tyreF.frequency.value = 700; this.tyreF.Q.value = 0.9
    const tn2 = c.createBiquadFilter(); tn2.type = 'highpass'; tn2.frequency.value = 300
    this.tyreGain = c.createGain(); this.tyreGain.gain.value = 0
    tn.connect(this.tyreF); this.tyreF.connect(tn2); tn2.connect(this.tyreGain); this.tyreGain.connect(this.master)
    this.hoofPh = 0; this.hoofLast = c.currentTime; this.hoofN = 0
    this.gullT = 4; this.radioT = 5; this.last = c.currentTime
  }
  // one shod hoof on tarmac: a hard click with a short hollow knock under it; alternate beats
  // are pitched apart, which is what makes it clip-clop
  clop(v) {
    const hi = this.hoofN++ % 2 === 0
    const f = (hi ? 1750 : 1250) * (0.92 + Math.random() * 0.16)
    this.burst(0.03, f * 1.9, 0.5 * v, 'bandpass', 2.5)
    this.tone(f, f * 0.55, 0.05, 0.26 * v, 'triangle')
    this.tone(f * 0.42, f * 0.3, 0.06, 0.16 * v, 'sine')
  }
  // A two-stroke single (the scramblers, core/src/scramblers.rs): a saw and a square an octave up at
  // the firing rate, through the expansion chamber's bandpass (higher as it revs), chopped at half
  // the firing rate for the "ring-ding" rasp; a little noise for the exhaust's crackle off the
  // throttle. Revs climb through five short gears and drop on each change.
  motoVoice() {
    const c = this.ctx
    const o = c.createOscillator(); o.type = 'sawtooth'
    const o2 = c.createOscillator(); o2.type = 'square'
    const g2 = c.createGain(); g2.gain.value = 0.45
    const bp = c.createBiquadFilter(); bp.type = 'bandpass'; bp.frequency.value = 1100; bp.Q.value = 2.2
    const am = c.createGain(); am.gain.value = 0.7
    const lfo = c.createOscillator(); lfo.type = 'square'; lfo.frequency.value = 30
    const lg = c.createGain(); lg.gain.value = 0.3
    lfo.connect(lg); lg.connect(am.gain)
    const n = c.createBufferSource(); n.buffer = this.noise; n.loop = true
    const nf = c.createBiquadFilter(); nf.type = 'highpass'; nf.frequency.value = 2400
    const ng = c.createGain(); ng.gain.value = 0
    const lp = c.createBiquadFilter(); lp.type = 'lowpass'; lp.frequency.value = 4200
    const out = c.createGain(); out.gain.value = 0
    o.connect(bp); o2.connect(g2); g2.connect(bp); bp.connect(am); am.connect(lp)
    n.connect(nf); nf.connect(ng); ng.connect(lp)
    lp.connect(out); out.connect(this.master)
    o.start(); o2.start(); lfo.start(); n.start()
    return { o, o2, bp, lfo, ng, out, gear: 0, shiftT: 0 }
  }
  // called every frame: the bike he is on (speed m/s, throttle 0..1, on 0/1) and the loudest of the
  // others (speed, throttle, how loud from here 0..1)
  motos(speed, throttle, on, ts, tt, tv) {
    if (!this.ctx) return
    const c = this.ctx, t = c.currentTime
    const dt = Math.min(0.1, Math.max(0, t - (this.motoLast || t))); this.motoLast = t
    if (!this.mv) { if (on <= 0 && tv <= 0) return; this.mv = [this.motoVoice(), this.motoVoice()] }
    const G = [0, 7, 12, 17, 23, 32]
    const run = (m, s, th, vol) => {
      const v = Math.abs(s)
      let gear = 0
      while (gear < 4 && v > G[gear + 1]) gear++
      if (gear > m.gear) m.shiftT = 0.09
      m.gear = gear
      m.shiftT = Math.max(0, m.shiftT - dt)
      const rpm = Math.min(1, 0.18 + 0.82 * (v - G[gear]) / (G[gear + 1] - G[gear]) * (0.75 + 0.25 * th) + (v < 1 ? th * 0.45 : 0))
      const f = 38 + rpm * 160
      m.o.frequency.setTargetAtTime(f, t, 0.03); m.o2.frequency.setTargetAtTime(f * 2.01, t, 0.03)
      m.lfo.frequency.setTargetAtTime(f / 2, t, 0.03)
      m.bp.frequency.setTargetAtTime(650 + rpm * 2300, t, 0.05)
      m.ng.gain.setTargetAtTime(vol * (th < 0.2 && v > 4 ? 0.05 : 0.012), t, 0.05)
      m.out.gain.setTargetAtTime(vol > 0 ? vol * (m.shiftT > 0 ? 0.03 : 0.05 + th * 0.07 + rpm * 0.04) : 0, t, 0.04)
    }
    run(this.mv[0], speed, throttle, on > 0 ? 1 : 0)
    run(this.mv[1], ts, tt, tv * 0.8)
  }
  // The farm's engines (core/src/farmyard.rs), synthesised as the two-stroke is, no recordings. The
  // tractor: a slow three-cylinder diesel, a low saw and a square an octave under it at the firing
  // rate through a lowpass, loping (the gain swung at a third of the firing rate: chug, chug, chug)
  // with the injectors' rattle chopped by the same lope; governed, so it hardly changes pitch, it
  // only works harder. The quad: a four-stroke single on a belt drive, a thumping saw and a square
  // an octave up whose revs follow the throttle first and the speed after.
  farmVoice() {
    const c = this.ctx
    const o = c.createOscillator(); o.type = 'sawtooth'
    const o2 = c.createOscillator(); o2.type = 'square'
    const g2 = c.createGain(); g2.gain.value = 0.6
    const lp = c.createBiquadFilter(); lp.type = 'lowpass'; lp.frequency.value = 300; lp.Q.value = 1.2
    const am = c.createGain(); am.gain.value = 0.6
    const lfo = c.createOscillator(); lfo.type = 'sawtooth'; lfo.frequency.value = 8
    const lg = c.createGain(); lg.gain.value = 0.4
    lfo.connect(lg); lg.connect(am.gain)
    const n = c.createBufferSource(); n.buffer = this.noise; n.loop = true
    const nf = c.createBiquadFilter(); nf.type = 'bandpass'; nf.frequency.value = 1400; nf.Q.value = 1.5
    const ng = c.createGain(); ng.gain.value = 0
    const out = c.createGain(); out.gain.value = 0
    o.connect(lp); o2.connect(g2); g2.connect(lp); lp.connect(am)
    n.connect(nf); nf.connect(ng); ng.connect(am)
    am.connect(out); out.connect(this.master)
    o.start(); o2.start(); lfo.start(); n.start()
    return { o, o2, lp, lfo, lg, ng, out, rpm: 0 }
  }
  // The mobility scooter's electric motor (core/src/sim/scooter.rs): no engine, a thin whine from
  // the motor and its gearbox, a sine and a triangle a fifth over it climbing with the speed, a
  // little louder on the throttle, and the controller's faint hiss.
  whineVoice() {
    const c = this.ctx
    const o = c.createOscillator(); o.type = 'sine'
    const o2 = c.createOscillator(); o2.type = 'triangle'
    const g2 = c.createGain(); g2.gain.value = 0.35
    const bp = c.createBiquadFilter(); bp.type = 'bandpass'; bp.frequency.value = 900; bp.Q.value = 0.8
    const n = c.createBufferSource(); n.buffer = this.noise; n.loop = true
    const nf = c.createBiquadFilter(); nf.type = 'highpass'; nf.frequency.value = 3500
    const ng = c.createGain(); ng.gain.value = 0
    const out = c.createGain(); out.gain.value = 0
    o.connect(bp); o2.connect(g2); g2.connect(bp); bp.connect(out)
    n.connect(nf); nf.connect(ng); ng.connect(out)
    out.connect(this.master)
    o.start(); o2.start(); n.start()
    return { o, o2, bp, ng, out }
  }
  // called every frame: which machine he is on (0 none, 1 the tractor, 2 the quad, 3 the mobility
  // scooter), its pace as a share of flat out, and the throttle 0..1
  farmEngine(which, pace, throttle) {
    if (!this.ctx) return
    const c = this.ctx, t = c.currentTime
    const dt = Math.min(0.1, Math.max(0, t - (this.farmLast || t))); this.farmLast = t
    if (which > 2.5) {
      if (!this.wv) this.wv = this.whineVoice()
      const w = this.wv, f = 260 + pace * 900
      w.o.frequency.setTargetAtTime(f, t, 0.06); w.o2.frequency.setTargetAtTime(f * 1.5, t, 0.06)
      w.bp.frequency.setTargetAtTime(f * 1.2, t, 0.08)
      w.ng.gain.setTargetAtTime(throttle * 0.02, t, 0.05)
      w.out.gain.setTargetAtTime(pace > 0.02 || throttle > 0.02 ? 0.025 + pace * 0.04 + throttle * 0.02 : 0, t, 0.08)
      which = 0
    } else if (this.wv) {
      this.wv.out.gain.setTargetAtTime(0, t, 0.08)
    }
    if (!this.fv) { if (which <= 0) return; this.fv = this.farmVoice() }
    const m = this.fv
    if (which <= 0) { m.rpm = 0; m.out.gain.setTargetAtTime(0, t, 0.08); return }
    const tractor = which < 1.5
    const want = tractor ? 0.22 + 0.5 * pace + 0.28 * throttle : Math.min(1, 0.15 + 0.55 * throttle + 0.45 * pace)
    m.rpm += (want - m.rpm) * Math.min(1, dt * (tractor ? 2.5 : 6))
    const f = tractor ? 19 + m.rpm * 30 : 34 + m.rpm * 105
    m.o.frequency.setTargetAtTime(f, t, 0.04); m.o2.frequency.setTargetAtTime(f * (tractor ? 0.5 : 2.0), t, 0.04)
    m.lfo.frequency.setTargetAtTime(tractor ? f / 3 : f / 2, t, 0.04)
    m.lg.gain.setTargetAtTime(tractor ? 0.45 : 0.25, t, 0.05)
    m.lp.frequency.setTargetAtTime(tractor ? 220 + m.rpm * 320 : 420 + m.rpm * 1500, t, 0.05)
    m.ng.gain.setTargetAtTime(tractor ? 0.10 + throttle * 0.10 : 0.03, t, 0.05)
    m.out.gain.setTargetAtTime(tractor ? 0.10 + throttle * 0.06 + m.rpm * 0.04 : 0.06 + throttle * 0.06 + m.rpm * 0.04, t, 0.05)
  }
  // called every frame: speed of the trap in m/s and how loud it is from here (0 = none about).
  // The beat follows the gait exactly as the legs do (sim::horse_stride): four even beats at the
  // walk, two at the trot (each a diagonal pair landing a hair apart), three and a silence at the canter.
  hooves(speed, vol) {
    if (!this.ctx) return
    const c = this.ctx, t = c.currentTime
    const dt = Math.min(0.1, Math.max(0, t - this.hoofLast)); this.hoofLast = t
    const v = Math.abs(speed)
    this.tyreGain.gain.setTargetAtTime(vol * Math.min(1, v / 6) * 0.075, t, 0.12)
    this.tyreF.frequency.setTargetAtTime(520 + v * 85, t, 0.15)
    if (v < 0.25 || vol < 0.02) return
    const stride = v <= 2 ? 1.7 : v <= 5.6 ? 1.7 + ((v - 2) / 3.6) * 1.2 : 2.9 + Math.min(1, (v - 5.6) / 4.1) * 1.3
    const prev = this.hoofPh, ph = prev + (v * dt) / stride
    const beats = v < 2.8 ? [0, 0.25, 0.5, 0.75] : v < 7 ? [0, 0.035, 0.5, 0.535] : [0, 0.22, 0.25, 0.45]
    const loud = vol * (v < 2.8 ? 0.7 : v < 7 ? 0.9 : 1.1)
    for (const b of beats) if (Math.floor(ph - b) > Math.floor(prev - b)) this.clop(loud)
    this.hoofPh = ph % 1
  }
  burst(dur, freq, vol, type = 'lowpass', q = 1, delay = 0) {
    if (!this.ctx) return
    const c = this.ctx, t = c.currentTime + delay
    const s = c.createBufferSource(); s.buffer = this.noise; s.playbackRate.value = 0.6 + Math.random() * 0.8
    const f = c.createBiquadFilter(); f.type = type; f.Q.value = q
    f.frequency.setValueAtTime(freq, t); f.frequency.exponentialRampToValueAtTime(Math.max(60, freq * 0.2), t + dur)
    const g = c.createGain(); g.gain.setValueAtTime(vol, t); g.gain.exponentialRampToValueAtTime(0.001, t + dur)
    s.connect(f); f.connect(g); g.connect(this.dest || this.master); s.start(t, Math.random() * 0.5, dur + 0.05)
  }
  tone(f0, f1, dur, vol, type = 'sine', delay = 0) {
    if (!this.ctx) return
    const c = this.ctx, t = c.currentTime + delay
    const o = c.createOscillator(); o.type = type
    o.frequency.setValueAtTime(f0, t); o.frequency.exponentialRampToValueAtTime(f1, t + dur)
    const g = c.createGain(); g.gain.setValueAtTime(vol, t); g.gain.exponentialRampToValueAtTime(0.001, t + dur)
    o.connect(g); g.connect(this.dest || this.master); o.start(t); o.stop(t + dur + 0.02)
  }
  // a sound from one side of the camera (pan -1 left .. 1 right): the strays' barks
  playAt(name, v, pan) {
    if (!this.ctx) return
    const p = this.ctx.createStereoPanner(); p.pan.value = Math.max(-1, Math.min(1, pan)); p.connect(this.master)
    this.dest = p
    try { this.play(name, v) } finally { this.dest = null }
  }
  // gunshot = sharp crack + body thump + a short slap-back off the buildings
  gun(v, crack, body, tail) {
    this.burst(0.05, 6500, 0.9 * v, 'highpass', 0.7)
    this.burst(crack, 3000, 0.7 * v)
    this.tone(body, body * 0.35, 0.12, 0.5 * v)
    this.burst(tail, 900, 0.16 * v, 'lowpass', 1, 0.09)
    this.burst(tail * 1.3, 500, 0.08 * v, 'lowpass', 1, 0.21)
  }
  scream(v) {
    if (!this.ctx) return
    const c = this.ctx, t = c.currentTime
    const base = 520 + Math.random() * 380
    const o = c.createOscillator(); o.type = 'sawtooth'
    o.frequency.setValueAtTime(base, t); o.frequency.linearRampToValueAtTime(base * 1.55, t + 0.14); o.frequency.linearRampToValueAtTime(base * 1.1, t + 0.75)
    const vib = c.createOscillator(); vib.frequency.value = 7; const vg = c.createGain(); vg.gain.value = 22
    vib.connect(vg); vg.connect(o.frequency); vib.start(t); vib.stop(t + 0.85)
    const f1 = c.createBiquadFilter(); f1.type = 'bandpass'; f1.frequency.value = 1150; f1.Q.value = 3.5
    const f2 = c.createBiquadFilter(); f2.type = 'bandpass'; f2.frequency.value = 2900; f2.Q.value = 5
    const g = c.createGain(); g.gain.setValueAtTime(0.001, t); g.gain.linearRampToValueAtTime(0.5 * v, t + 0.06); g.gain.exponentialRampToValueAtTime(0.001, t + 0.8)
    o.connect(f1); o.connect(f2); f1.connect(g); f2.connect(g); g.connect(this.master); o.start(t); o.stop(t + 0.85)
  }
  radio() {
    if (!this.ctx) return
    this.tone(1250, 1250, 0.07, 0.07, 'square')
    const n = 3 + Math.floor(Math.random() * 4)
    for (let i = 0; i < n; i++) {
      const d = 0.1 + i * 0.13
      this.tone(260 + Math.random() * 260, 200 + Math.random() * 260, 0.11, 0.05, 'sawtooth', d)
      this.burst(0.1, 1900, 0.05, 'bandpass', 3, d)
    }
    this.burst(0.12, 3000, 0.07, 'highpass', 1, 0.1 + n * 0.13)
  }
  gull() {
    for (let i = 0; i < 3; i++) this.tone(2300 - i * 120, 1500, 0.2, 0.035, 'triangle', i * 0.27 + Math.random() * 0.04)
  }
  play(name, v) {
    switch (name) {
      case 'pistol': this.gun(v, 0.12, 190, 0.3); break
      case 'smg': this.gun(v * 0.75, 0.07, 230, 0.18); break
      case 'shotgun': this.gun(v * 1.25, 0.24, 120, 0.5); break
      case 'launcher': this.burst(0.7, 1400, 0.6 * v, 'bandpass', 0.8); this.tone(240, 70, 0.5, 0.3 * v, 'sawtooth'); break
      case 'copshot': this.burst(0.04, 5000, 0.4 * v, 'highpass'); this.burst(0.1, 2400, 0.35 * v); this.burst(0.25, 700, 0.08 * v, 'lowpass', 1, 0.1); break
      case 'boom': this.burst(0.08, 7000, 1.2 * v, 'highpass'); this.burst(1.6, 800, 1.3 * v); this.tone(85, 24, 1.2, 1.0 * v); this.burst(2.2, 240, 0.5 * v, 'lowpass', 1, 0.15); break
      case 'crash': this.burst(0.3, 1700, 0.7 * v, 'bandpass', 0.7); this.tone(130, 45, 0.18, 0.4 * v, 'square'); for (const f of [830, 1310, 2140]) this.tone(f, f * 0.96, 0.22, 0.07 * v, 'square'); this.burst(0.5, 4500, 0.2 * v, 'highpass', 1, 0.05); break
      case 'clank': for (const f of [640, 1010, 1730, 2480]) this.tone(f * (0.9 + Math.random() * 0.2), f * 0.9, 0.2, 0.09 * v, 'square'); this.burst(0.08, 2500, 0.3 * v, 'bandpass', 2); this.burst(0.12, 1800, 0.12 * v, 'bandpass', 2, 0.35); break
      case 'thud': this.tone(105, 40, 0.18, 0.6 * v); this.burst(0.12, 500, 0.35 * v); break
      // the stinger (core/src/stinger.rs): the strip's links clattering out across the road, and
      // at full the hiss of air out of the tyres it holed
      case 'stinger': for (let i = 0; i < 5; i++) this.burst(0.05, 3200, 0.16 * v, 'bandpass', 2, i * 0.09); if (v >= 1) this.burst(1.4, 6000, 0.12, 'highpass', 1, 0.15); break
      // the fists (core/src/fight.rs): a punch that lands is a short smack of knuckles on a man,
      // over the thud; a blocked one only a dull knock on forearms, no crack
      case 'punch': this.burst(0.035, 2600, 0.42 * v, 'bandpass', 1.1); this.burst(0.06, 1100, 0.3 * v, 'bandpass', 1.4, 0.005); break
      case 'block': this.burst(0.07, 380, 0.42 * v, 'lowpass', 1.6); this.tone(150, 95, 0.07, 0.22 * v, 'sine'); break
      // a body shot: the breath knocked out of him, a short low exhale under the thud
      case 'oof': this.burst(0.16, 620, 0.16 * v, 'bandpass', 0.8, 0.03); this.tone(150, 92, 0.13, 0.07 * v, 'triangle', 0.03); break
      // what a punch on its way sounds like (the rule `tells`, core/src/boxing/tells.rs): a
      // short breath out through the nose as a heavy one is wound up (lower and louder the
      // bigger the man: `v` is his size), the air of a fist that met nothing, a sole dragged on
      // the ground as a man is knocked back a step
      case 'effort': this.burst(0.13, 900 - 260 * Math.min(1, v), 0.2 * v, 'bandpass', 1.1); this.tone(190 - 70 * Math.min(1, v), 120, 0.1, 0.05 * v, 'triangle'); break
      case 'swish': this.burst(0.11, 1700, 0.16 * v, 'bandpass', 0.9); this.burst(0.07, 3200, 0.07 * v, 'highpass', 1, 0.03); break
      case 'scuff': this.burst(0.09, 520 + Math.random() * 260, 0.18 * v, 'lowpass', 0.9); this.burst(0.05, 1500, 0.05 * v, 'bandpass', 1, 0.03); break
      case 'scream': this.scream(v); break
      case 'step': this.burst(0.045, 900 + Math.random() * 500, 0.16 * v, 'lowpass', 1.5); break
      // the moves: a push off the ground, boots coming down, a shoulder going over on the flags
      case 'jump': this.burst(0.06, 700, 0.3 * v, 'lowpass', 1.2); this.burst(0.22, 1800, 0.06 * v, 'bandpass', 0.6, 0.04); break
      case 'land': this.burst(0.07, 380, 0.5 * v, 'lowpass', 1.4); this.tone(90, 45, 0.1, 0.25 * v); break
      case 'roll': this.burst(0.32, 520, 0.22 * v, 'lowpass', 0.8); this.burst(0.05, 300, 0.25 * v, 'lowpass', 1.2, 0.18); break
      case 'pickup': this.tone(660, 1320, 0.14, 0.25, 'triangle'); break
      case 'discover': this.tone(523, 1046, 0.18, 0.22, 'triangle'); this.tone(784, 1568, 0.25, 0.2, 'triangle', 0.14); break
      case 'heat': this.tone(440, 880, 0.25, 0.22, 'triangle'); this.radio(); break
      case 'evade': this.tone(520, 260, 0.3, 0.25, 'triangle'); break
      case 'fail': this.tone(300, 60, 1.1, 0.4, 'sawtooth'); break
      case 'click': this.tone(1200, 900, 0.03, 0.2, 'square'); break
      case 'door': this.burst(0.07, 420, 0.5, 'lowpass', 2); this.tone(140, 80, 0.07, 0.3); break
      case 'latch': this.tone(1500, 900, 0.025, 0.18 * v, 'square'); this.burst(0.04, 1800, 0.25 * v, 'bandpass', 3); this.burst(0.05, 600, 0.2 * v, 'lowpass', 1, 0.05); break
      // a small dog's yap: higher, shorter, three to the bark's two
      case 'yap': for (let k = 0; k < 3; k++) { this.tone(780 + Math.random() * 140, 480, 0.055, 0.24 * v, 'sawtooth', k * 0.12); this.burst(0.05, 1700, 0.18 * v, 'bandpass', 2, k * 0.12) } break
      case 'bark': for (let k = 0; k < 2; k++) { this.tone(420 + Math.random() * 80, 230, 0.09, 0.32 * v, 'sawtooth', k * 0.16); this.burst(0.08, 900, 0.25 * v, 'bandpass', 1.5, k * 0.16) } break
      case 'splash': this.burst(0.6, 1400, 0.7 * v, 'lowpass', 0.7); this.burst(0.35, 3500, 0.25 * v, 'highpass', 1, 0.05); break
      // a match struck on its box and catching; a breath blown on kindling; a camp fire's
      // crackle (story `act kindle`, core/src/story/director/act.rs)
      case 'strike': this.burst(0.09, 3200, 0.35 * v, 'bandpass', 1.2); this.burst(0.35, 1500, 0.12 * v, 'bandpass', 0.7, 0.07); break
      case 'blow': this.burst(0.55, 700, 0.16 * v, 'lowpass', 0.6); this.burst(0.4, 1900, 0.05 * v, 'bandpass', 0.8, 0.05); break
      case 'crackle': for (let k = 0, n = 1 + Math.floor(Math.random() * 3); k < n; k++) this.burst(0.012 + Math.random() * 0.02, 2200 + Math.random() * 2600, (0.08 + Math.random() * 0.12) * v, 'bandpass', 2.5, Math.random() * 0.25); break
      case 'creak': this.tone(210, 150, 0.16, 0.12 * v, 'sawtooth'); this.tone(320, 260, 0.1, 0.07 * v, 'sawtooth', 0.09); this.burst(0.05, 500, 0.2 * v, 'lowpass', 2, 0.14); break
      // the cob's low nicker as he walks up to him (core/src/cob.rs, rule `kept`): a soft
      // fluttering grunt through the nose, five beats falling; and a snort, a horse's tell that
      // he is being asked too much (core/src/trotting/gait.rs)
      case 'nicker': for (let k = 0; k < 5; k++) { this.tone(150 - k * 9, 120 - k * 8, 0.07, (0.09 - k * 0.012) * v, 'sawtooth', k * 0.075); this.burst(0.06, 420, 0.05 * v, 'lowpass', 1.2, k * 0.075) } break
      case 'snort': this.burst(0.28, 900, 0.32 * v, 'bandpass', 0.7); this.burst(0.18, 2200, 0.1 * v, 'highpass', 1, 0.04); break
      // the arcade egg (core/src/eggs/arcade.rs): lightning's crack and the long roll after it; the
      // ball of light thrown; a blow of theirs, the arcade's slap; the knockout's sting; the count's beep
      case 'thunder': this.burst(0.06, 8000, 0.9 * v, 'highpass'); this.burst(0.5, 2600, 0.7 * v, 'bandpass', 0.6); this.burst(3.2, 320, 0.8 * v, 'lowpass', 0.8, 0.12); this.tone(70, 28, 2.6, 0.5 * v, 'sine', 0.1); break
      case 'blast': this.tone(240, 1400, 0.22, 0.25 * v, 'sawtooth'); this.burst(0.45, 3000, 0.35 * v, 'bandpass', 0.8); this.tone(900, 120, 0.4, 0.12 * v, 'square', 0.15); break
      case 'arcadehit': this.burst(0.05, 4200, 0.6 * v, 'bandpass', 0.9); this.tone(180, 60, 0.14, 0.45 * v, 'square'); this.burst(0.12, 900, 0.3 * v, 'lowpass', 1.2, 0.01); break
      case 'ko': this.tone(660, 330, 0.18, 0.3 * v, 'square'); this.tone(440, 220, 0.3, 0.3 * v, 'square', 0.2); this.tone(220, 55, 0.7, 0.35 * v, 'square', 0.45); break
      case 'coin': this.tone(988, 988, 0.08, 0.18 * v, 'square'); this.tone(1319, 1319, 0.16, 0.16 * v, 'square', 0.08); break
      // the derby on The Green (core/src/derby.rs): the PA's crackle and hum under a line (a click,
      // a hiss through a tinny horn, the mains hum); the count's pips; the start's air horn; the
      // crowd behind the rope going up
      case 'pa': this.burst(0.03, 3000, 0.5 * v, 'highpass'); this.burst(1.6, 2400, 0.09 * v, 'bandpass', 3); this.tone(100, 100, 1.4, 0.05 * v, 'square'); for (let k = 0; k < 6; k++) this.burst(0.02, 5000, (0.12 + Math.random() * 0.1) * v, 'highpass', 1, Math.random() * 1.6); break
      case 'beep': this.tone(880, 880, 0.2, 0.22 * v, 'square'); break
      case 'airhorn': this.tone(392, 380, 1.1, 0.2 * v, 'sawtooth'); this.tone(494, 480, 1.1, 0.16 * v, 'sawtooth'); this.burst(1.1, 1200, 0.08 * v, 'bandpass', 2); break
      case 'cheer': for (let k = 0; k < 7; k++) this.burst(1.2 + Math.random() * 0.8, 700 + Math.random() * 1100, (0.06 + Math.random() * 0.05) * v, 'bandpass', 1.6, Math.random() * 0.35); this.burst(1.8, 400, 0.08 * v, 'lowpass', 0.8, 0.1); break
      // a pair of wheels over a cattle grid's bars (core/src/cattle_grid.rs): `grid<n>`, n the
      // wheels' speed in m/s; fourteen bars 0.19 m apart, each a short steel knock over a low
      // thrum, closer together and harder the faster it goes
      default:
        if (name.startsWith('grid')) {
          const ms = Math.max(1, parseFloat(name.slice(4)) || 5), gap = 0.19 / ms
          const hard = Math.min(1, 0.35 + ms / 16)
          for (let k = 0; k < 14; k++) {
            const d = k * gap * (0.94 + Math.random() * 0.12)
            this.burst(0.022, 1150 + Math.random() * 500, 0.16 * v * hard, 'bandpass', 4, d)
            this.tone(95 + ms * 3, 70, 0.04, 0.06 * v * hard, 'square', d)
          }
          this.burst(Math.min(0.9, 14 * gap), 320, 0.12 * v * hard, 'lowpass', 1)
        }
    }
  }
  frame(engineOn, speed, siren, heli, surf, skid, level) {
    if (!this.ctx) return
    const c = this.ctx, t = c.currentTime
    const dt = Math.min(0.1, t - this.last); this.last = t
    // gearbox: rpm climbs through each gear, drops on the shift
    const v = Math.abs(speed)
    const G = [0, 9, 17, 26, 36, 60]
    let gear = 0
    while (gear < 4 && v > G[gear + 1]) gear++
    if (gear !== this.gear) { if (gear > this.gear) this.shiftT = 0.16; this.gear = gear }
    this.shiftT = Math.max(0, this.shiftT - dt)
    const rpm = speed < -0.5 ? 0.35 + v * 0.05 : 0.22 + 0.78 * (v - G[gear]) / (G[gear + 1] - G[gear])
    const f = 46 + rpm * 118
    this.eng.frequency.setTargetAtTime(f, t, 0.05); this.eng2.frequency.setTargetAtTime(f * 1.007, t, 0.05); this.engSub.frequency.setTargetAtTime(f / 2, t, 0.05)
    this.engFilter.frequency.setTargetAtTime(380 + rpm * 1500, t, 0.06)
    this.engGain.gain.setTargetAtTime(engineOn ? (this.shiftT > 0 ? 0.05 : 0.1 + rpm * 0.05) : 0, t, 0.04)
    this.skidGain.gain.setTargetAtTime(engineOn ? skid * 0.22 : 0, t, 0.05)
    this.skF.frequency.setTargetAtTime(1700 + v * 14, t, 0.1)
    // sirens: slow wail at low heat, wail/yelp alternation as it escalates
    this.sirenT -= dt
    if (this.sirenT <= 0) {
      this.sirenT = 3.5 + Math.random() * 2
      this.sirenMode = level >= 3 ? 1 - this.sirenMode : 0
      // two-tone normally; a fast yelp cuts in now and then once things escalate
      const y = this.sirenMode
      this.sir.lfo.type = y ? 'triangle' : 'square'
      this.sir.lfo.frequency.setTargetAtTime(y ? 3.6 : 0.95, t, 0.05)
      this.sir.lg.gain.setTargetAtTime(y ? 300 : 78, t, 0.05)
      this.sir.o.frequency.setTargetAtTime(y ? 900 : 520, t, 0.05)
    }
    this.sir.g.gain.setTargetAtTime(siren * 0.085, t, 0.2)
    this.sir2.g.gain.setTargetAtTime(level >= 2 ? Math.max(0, siren - 0.25) * 0.06 : 0, t, 0.3)
    this.heliGain.gain.setTargetAtTime(heli * 0.55, t, 0.3)
    this.surfGain.gain.setTargetAtTime(surf * 0.13, t, 0.5)
    // (in the soft clocks' clearing the world goes quiet: `clocks`)
    const hush = 1 - 0.9 * (this.hush || 0)
    this.cityGain.gain.setTargetAtTime(((1 - surf) * 0.1 + 0.03) * hush, t, 0.5)
    if (level > 0) { this.radioT -= dt; if (this.radioT <= 0) { this.radioT = 5 + Math.random() * 7; this.radio() } }
    if (surf > 0.35 && hush > 0.5) { this.gullT -= dt; if (this.gullT <= 0) { this.gullT = 5 + Math.random() * 9; this.gull() } }
  }
}
const sfx = new Sfx()

// ---------------------------------------------------------------- input
// The game's keys by name, and their bits: the game's own table (`js::KEYS`, core/src/js.rs),
// handed over at start-up (`hw.keyTable`). The keyboard map below and `hwTest.bits` are built from it.
const BITS = {}
// which key on the keyboard is which of the game's keys
const KEYNAMES = {
  KeyW: 'w', ArrowUp: 'w', KeyS: 's', ArrowDown: 's', KeyA: 'a', ArrowLeft: 'a', KeyD: 'd', ArrowRight: 'd',
  ShiftLeft: 'shift', ShiftRight: 'shift', Space: 'space', KeyF: 'f', KeyE: 'f', Enter: 'f',
  Digit1: '1', Digit2: '2', Digit3: '3', Digit4: '4', KeyX: 'x',
  // the moves (core/src/sim/moves.rs): Z rolls, left with A held, right with D, else forward
  // (A or D tapped twice quickly rolls too, in the game). Q C V G are the boxing's, R N the radio's.
  KeyZ: 'z',
  // the fight (core/src/fight.rs): square up, slip, shove, put a gun away; the right button is the rear hand
  KeyQ: 'q', KeyC: 'c', KeyV: 'v', KeyG: 'g',
  // stealth (core/src/stealth.rs): T throws a bolt where you look (C, the slip, crouches when your hands are down);
  // up on a site dumper it is the tip lever (core/src/plant.rs)
  KeyT: 't',
}
// keyboard code -> bit, once the game's table is in
const KEYBITS = {}
const input = { keys: 0, pressed: 0, mdx: 0, mdy: 0, wheel: 0, locked: false, started: false }
let px = 0

addEventListener('keydown', (e) => {
  const b = KEYBITS[e.code]
  if (!b) return
  // (the feedback form's keys stop before here: one that did not is counted, for the harness)
  if (feedback.isOpen()) return feedback.leak()
  if (!(input.keys & b)) input.pressed |= b
  input.keys |= b
  if (input.locked) e.preventDefault()
}, true)
addEventListener('keyup', (e) => { const b = KEYBITS[e.code]; if (b) input.keys &= ~b }, true)
// M: the big map of the town, on and off
addEventListener('keydown', (e) => { if (e.code === 'KeyM' && !e.repeat && input.started) setMap(!mapView.big, mapView.big ? 1.15 : 0.115) }, true)
addEventListener('blur', () => { input.keys = 0 })
addEventListener('mousemove', (e) => { if (input.locked) { input.mdx += e.movementX; input.mdy += e.movementY } }, true)
addEventListener('mousedown', (e) => { if (input.locked && e.button === 0) input.keys |= BITS.fire; if (input.locked && e.button === 2) input.keys |= BITS.alt }, true)
addEventListener('mouseup', (e) => { if (e.button === 0) input.keys &= ~BITS.fire; if (e.button === 2) input.keys &= ~BITS.alt }, true)
addEventListener('wheel', (e) => { if (input.locked) input.wheel += Math.sign(e.deltaY) }, { capture: true, passive: true })
addEventListener('contextmenu', (e) => e.preventDefault())
// the pause menu, as letting the pointer go (Esc) brings it up
function showPause() {
  input.keys = 0
  $('menu').classList.add('pause'); $('menu').style.display = 'flex'
  $('go').textContent = 'CLICK TO RESUME'
}
// `body.menu-up` while the title screen or the pause menu is up, however it was put up (here, the
// pad, the harness): the HUD's panels that come and go are not drawn through it (styles.css)
;(function menuUp() {
  const m = $('menu')
  const set = () => document.body.classList.toggle('menu-up', m.style.display !== 'none')
  new MutationObserver(set).observe(m, { attributes: true, attributeFilter: ['style', 'class'] })
  set()
})()
document.addEventListener('pointerlockchange', () => {
  input.locked = !!document.pointerLockElement
  // (not when going full screen or back by its key dropped the lock: mobile.js asks for it again)
  if (!input.locked && input.started && !mobile.keepPlaying()) showPause()
  else if (input.locked) {
    $('menu').style.display = 'none'
  }
})

// ---------------------------------------------------------------- HUD
const el = {
  hud: $('hud'), heat: $('heat'), cash: $('cash'), weapon: $('weapon'), hp: $('hp').firstElementChild, ar: $('ar').firstElementChild,
  br: $('br'), spd: $('spd'), st: $('st'), carhp: $('carhp').firstElementChild, prompt: $('prompt'), toast: $('toast'), big: $('big'), vig: $('vig'),
  district: $('district'), street: $('street'), clock: $('clock'), dayhint: $('dayhint'), cross: $('cross'), map: $('map'),
  rep: $('rep').firstElementChild, repBar: $('rep').lastElementChild.firstElementChild,
  job: $('job'), jobTitle: $('job').querySelector('h3'), jobText: $('jobtext'), jobSub: $('jobsub'), jobTimer: $('jobtimer'), jobCond: $('jobcond'),
  jobCondLabel: $('jobcond').firstElementChild, jobCondBar: $('jobcond').lastElementChild.firstElementChild, jobLoad: $('jobload'), jobDist: $('jobdist'),
  jobDwell: $('jobdwell'), work: $('work'), workTitle: $('work').querySelector('h3'), workNote: $('worknote'), workList: $('work').querySelector('ol'), workHint: $('workhint'),
  banner: $('banner'), mark: $('mark'),
}
let jobState = { boards: [] }
// the points of the way to a story's objective drawn on the map this frame (0: none; `map_route`)
let routeShown = 0
// (with `?dev=1` the game plays on a dev save of its own: dev.js)
const SAVE_KEY = dev.saveKey('chore-a-gry-save-v1')
let noSave = false
// a distance as a British road would give it: yards near, miles (to a tenth) from half a mile
const fmtDist = (d) => (d >= 800 ? (d / 1609.344).toFixed(1) + ' mi' : Math.max(10, Math.round(d * 1.0936 / 10) * 10) + ' yd')
const fmtTime = (t) => Math.floor(t / 60) + ':' + String(Math.floor(t % 60)).padStart(2, '0')
const escHtml = (s) => String(s).replace(/[&<>]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' }[c]))

// Job panel, board list, result banner and the on-screen destination marker (JSON from Sim::jobs_json).
function drawJobs(j) {
  jobState = j
  setText(el.rep, 'rep', j.tier)
  const span = j.next ? (j.rep - j.prev) / (j.next - j.prev) : 1
  el.repBar.style.width = Math.round(Math.max(0, Math.min(1, span)) * 100) + '%'
  const job = j.job
  if (last.jobOn !== !!job) { last.jobOn = !!job; el.job.style.display = job ? 'block' : 'none' }
  if (job) {
    setText(el.jobTitle, 'jt', job.title)
    setText(el.jobText, 'jx', job.text)
    setText(el.jobSub, 'js', job.sub)
    const hasT = job.timer !== undefined
    setText(el.jobTimer, 'jtm', hasT ? fmtTime(job.timer) : '')
    el.jobTimer.classList.toggle('low', hasT && job.timer < 10)
    const hasC = job.cond !== undefined
    if (last.jc !== hasC) { last.jc = hasC; el.jobCond.style.display = hasC ? 'flex' : 'none' }
    if (hasC) { setText(el.jobCondLabel, 'jcl', job.cl); el.jobCondBar.style.width = job.cond + '%'; el.jobCond.classList.toggle('low', job.cond < 45) }
    setText(el.jobLoad, 'jl', job.load || '')
    setText(el.jobDist, 'jd', job.dist !== undefined ? fmtDist(job.dist) : '')
    el.jobDwell.style.visibility = job.dw !== undefined ? 'visible' : 'hidden'
    if (job.dw !== undefined) el.jobDwell.firstElementChild.style.width = Math.round(job.dw * 100) + '%'
  }
  // destination marker: project the camera-space point; pin it to the screen edge when out of view
  const mk = job && job.mk
  if (last.mkOn !== !!mk) { last.mkOn = !!mk; el.mark.style.display = mk ? 'block' : 'none' }
  if (mk) {
    const W = innerWidth, H = innerHeight, tv = Math.tan((58 * Math.PI) / 360)
    let nx = mk[0] / (Math.abs(mk[2]) * tv * (W / H)), ny = mk[1] / (Math.abs(mk[2]) * tv)
    let edge = false
    if (mk[2] < 0.5) { const l = Math.hypot(mk[0], mk[1]) || 1; nx = (mk[0] / l) * 2; ny = (mk[1] / l) * 2 - 0.5; edge = true }
    const m = Math.max(Math.abs(nx) / 0.9, Math.abs(ny) / 0.8)
    if (m > 1) { nx /= m; ny /= m; edge = true }
    el.mark.style.left = ((nx + 1) / 2) * W + 'px'
    el.mark.style.top = ((1 - ny) / 2) * H + 'px'
    el.mark.classList.toggle('edge', edge)
    setText(el.mark.lastElementChild, 'mkd', fmtDist(job.dist))
  }
  const menu = j.menu
  if (last.menuOn !== !!menu) {
    last.menuOn = !!menu; el.work.style.display = menu ? 'block' : 'none'
    // sit the board above whatever the bottom-left block (map, place, street, bars) measures now
    if (menu) { const bl = document.getElementById('bl'); if (bl) { const b = 22 + bl.getBoundingClientRect().height + 14; el.work.style.bottom = b + 'px'; el.work.style.maxHeight = Math.max(160, innerHeight - b - 140) + 'px' } }
  }
  if (menu) {
    const key = JSON.stringify(menu)
    if (last.menuKey !== key) {
      last.menuKey = key
      el.workTitle.textContent = menu.title
      el.workNote.textContent = menu.note
      el.work.classList.toggle('yard', !!menu.yard)
      el.workList.innerHTML = menu.rows.map((r, i) => r[0]
        ? `<li class="${r[3] ? 'lock' : ''}"><kbd>${i + 1}</kbd><b>${escHtml(r[0])}</b><em>${escHtml(r[3] || r[2])}</em><small>${escHtml(r[1])}</small></li>`
        : '<li class="gap"></li>').join('')
      el.workHint.innerHTML = '<span class="k-only">Number keys to choose</span><span class="p-only"><kbd data-pad="\u2195">\u2191\u2193</kbd> pick \u00b7 <kbd data-pad="A">A</kbd> take it' + (menu.yard ? ' \u00b7 <kbd data-pad="B">B</kbd> back' : '') + '</span> \u00b7 walk away to leave it'
    }
  }
  const b = j.banner
  const bkey = b ? b[0] + b[1] : ''
  if (last.banner !== bkey) {
    last.banner = bkey
    el.banner.style.display = b ? 'block' : 'none'
    if (b) { el.banner.firstElementChild.textContent = b[0]; el.banner.lastElementChild.textContent = b[1]; el.banner.classList.toggle('bad', !b[2]) }
  }
}

const mapCtx = el.map.getContext('2d')
let last = {}
let toastTimer = 0, toastAt = -1e9
let cashShown = 0
// the town's named places and its roads (sent once by the game), and how the map is being shown
let places = { lm: [] }
const mapView = { scale: 1.15, big: false }
const LM_COLORS = { church: '#fff', market: '#ffd23f', busstation: '#4aa3ff', scrapyard: '#c8661e', football: '#fff', pub: '#ffb45a', postoffice: '#ff5a4a', chippy: '#ffd23f', shops: '#ffd23f',
  pier: '#f3b0c6', amusements: '#f3b0c6', viaduct: '#d79c80', mast: '#ff5a4a', trig: '#fff', enginehouse: '#c7b5a3', folly: '#e8d8b0', fair: '#ffd23f', coursing: '#cfe8a0', horses: '#cfe8a0', farm: '#e8cf9a' }

function setMap(big, scale) {
  mapView.big = big; mapView.scale = scale
  el.map.classList.toggle('big', big)
  const px = big ? 1440 : 360
  if (el.map.width !== px) { el.map.width = px; el.map.height = px }
}

function setText(node, key, value) { if (last[key] !== value) { last[key] = value; node.textContent = value } }

// The town's map: the game sends every road as a line with its class and name, the district and
// open-space outlines, water, rail and coast (`net`, `names`, ... in `places`).
const NET_W = [18, 10, 13, 12, 9, 7.2, 3.4, 5.6, 3.4, 2]
const NET_COL = ['#e8604a', '#5fb878', '#f2c14e', '#f4f1e6', '#f4f1e6', '#f4f1e6', '#b9b4a8', '#f4f1e6', '#c9b890', '#c9b890']
const NET_ORDER = [9, 8, 6, 7, 5, 4, 3, 2, 1, 0]
const DISTRICT_COL = ['#d79c80', '#c7b5a3', '#a9cf92', '#b5d4a0', '#9a9a9a', '#8fa6bd', '#b9c49a', '#f3b0c6', '#a9cf92']
const AREA_COL = { basin: '#1c9bb8', wood: '#3f6b3a', docks: '#8a8a8a', quay: '#9a958c', prison: '#7a7a80', pasture: '#86a862', fair: '#a3b566' }
function prepNet() {
  if (!places.net) return
  for (const r of places.net) {
    const p = r[2]; let x0 = 1e9, z0 = 1e9, x1 = -1e9, z1 = -1e9
    for (let i = 0; i < p.length; i += 2) { x0 = Math.min(x0, p[i]); x1 = Math.max(x1, p[i]); z0 = Math.min(z0, p[i + 1]); z1 = Math.max(z1, p[i + 1]) }
    r[3] = [x0, z0, x1, z1]
  }
  // where each name is written: the middle of its longest stretch
  const best = {}
  for (const r of places.net) {
    if (!r[1] || r[0] > 4) continue
    const p = r[2], b = r[3], len = Math.hypot(b[2] - b[0], b[3] - b[1])
    if (!best[r[1]] || len > best[r[1]].len) { const m = (p.length >> 2) << 1; best[r[1]] = { len, x: p[m], z: p[m + 1], a: Math.atan2(p[Math.min(m + 3, p.length - 1)] - p[Math.max(m - 1, 1)], p[Math.min(m + 2, p.length - 2)] - p[Math.max(m - 2, 0)]), c: r[0] } }
  }
  places.labels = Object.entries(best).map(([k, v]) => ({ ...v, text: places.names[k] }))
}
function tracePts(g, p) { g.beginPath(); g.moveTo(p[0], p[1]); for (let i = 2; i < p.length; i += 2) g.lineTo(p[i], p[i + 1]) }
function drawNet(g, x, z, span, S) {
  g.fillStyle = '#9dbb7c'; g.fillRect(x - span, z - span, 2 * span, 2 * span)
  const c = places.coast
  if (c && c.length) {
    for (const [dx, col] of [[-62, '#ecd9a6'], [0, '#1c9bb8']]) {
      g.beginPath(); g.moveTo(c[0] + dx, -99999)
      for (let i = 0; i < c.length; i += 2) g.lineTo(c[i] + dx, c[i + 1])
      g.lineTo(c[c.length - 2] + dx, 99999); g.lineTo(99999, 99999); g.lineTo(99999, -99999); g.closePath(); g.fillStyle = col; g.fill()
    }
  }
  for (const d of places.districts || []) { tracePts(g, d[2]); g.closePath(); g.fillStyle = DISTRICT_COL[d[0]] || '#a9cf92'; g.fill() }
  for (const a of places.areas || []) { tracePts(g, a[2]); g.closePath(); g.fillStyle = AREA_COL[a[0]] || '#57a84b'; g.fill() }
  g.lineCap = 'round'; g.lineJoin = 'round'
  for (const w of places.water || []) { tracePts(g, w[1]); g.strokeStyle = '#1c9bb8'; g.lineWidth = Math.max(w[0], 2 / S); g.stroke() }
  for (const r of places.rail || []) { tracePts(g, r); g.strokeStyle = '#2a2a2a'; g.lineWidth = Math.max(3, 1.6 / S); g.stroke() }
  const seen = (b) => b[2] > x - span && b[0] < x + span && b[3] > z - span && b[1] < z + span
  for (const pass of [0, 1]) for (const cls of NET_ORDER) {
    if (S < 0.3 && cls >= 4 && cls !== 7) continue
    g.strokeStyle = pass ? NET_COL[cls] : '#5d5a52'; g.lineWidth = Math.max(NET_W[cls], 1.4 / S) + (pass ? 0 : Math.max(2, 1.6 / S))
    for (const r of places.net) { if (r[0] !== cls || !seen(r[3])) continue; tracePts(g, r[2]); g.stroke() }
  }
  g.lineCap = 'butt'
  if (mapView.big || S > 0.9) for (const l of places.labels || []) {
    if (Math.abs(l.x - x) > span || Math.abs(l.z - z) > span || (!mapView.big && l.c > 2)) continue
    let a = l.a; if (a > Math.PI / 2 || a < -Math.PI / 2) a += Math.PI
    g.save(); g.translate(l.x, l.z); g.rotate(a)
    g.font = `${l.c <= 2 ? 'bold ' : ''}${(l.c <= 2 ? 12 : 9.5) / S}px sans-serif`; g.textAlign = 'center'; g.textBaseline = 'middle'
    g.lineWidth = 2.5 / S; g.strokeStyle = 'rgba(255,255,255,.8)'; g.strokeText(l.text, 0, 0); g.fillStyle = '#222'; g.fillText(l.text, 0, 0); g.restore()
  }
}

function drawMap(x, z, heading, blips) {
  const g = mapCtx, W = el.map.width, S = mapView.scale * W / 360 // px per metre
  const span = W / S / 2 + 60
  g.setTransform(1, 0, 0, 1, 0, 0)
  g.fillStyle = '#2f3238'; g.fillRect(0, 0, W, W)
  g.translate(W / 2 - x * S, W / 2 - z * S); g.scale(S, S)
  if (places.net) drawNet(g, x, z, span, S)
  // Mallone's ground, once he knows it is (core/src/gang.rs): a red wash and a dashed edge
  for (const [name, pts] of fightState.turfs) {
    g.beginPath()
    for (let i = 0; i < pts.length; i += 2) (i ? g.lineTo : g.moveTo).call(g, pts[i], pts[i + 1])
    g.closePath()
    g.fillStyle = 'rgba(200,35,26,.32)'; g.fill()
    g.setLineDash([6 / S, 4 / S]); g.strokeStyle = 'rgba(255,70,50,.95)'; g.lineWidth = 2.5 / S; g.stroke(); g.setLineDash([])
    if (mapView.big) { let cx = 0, cz = 0; for (let i = 0; i < pts.length; i += 2) { cx += pts[i]; cz += pts[i + 1] } cx /= pts.length / 2; cz /= pts.length / 2; g.font = `bold ${12 / S}px sans-serif`; g.textAlign = 'center'; g.fillStyle = '#ff9a8a'; g.fillText(name.toUpperCase(), cx, cz) }
  }
  for (const [fx0, fz0, name] of fightState.fronts) {
    g.fillStyle = '#c8231a'; g.strokeStyle = '#fff'; g.lineWidth = 1 / S
    g.fillRect(fx0 - 3.5 / S, fz0 - 3.5 / S, 7 / S, 7 / S); g.strokeRect(fx0 - 3.5 / S, fz0 - 3.5 / S, 7 / S, 7 / S)
    if (mapView.big || Math.hypot(fx0 - x, fz0 - z) < 140) { g.font = `bold ${11 / S}px sans-serif`; g.textAlign = 'center'; g.fillStyle = '#ffb0a0'; g.fillText(name, fx0, fz0 - 6 / S) }
  }
  // landmarks: a dot each, and the name of any that are near (all of them on the big map)
  const label = (lx, lz, text, size) => {
    g.font = `bold ${size / S}px sans-serif`; g.textAlign = 'center'; g.textBaseline = 'bottom'
    g.lineWidth = 3 / S; g.strokeStyle = 'rgba(17,17,17,.85)'; g.strokeText(text, lx, lz - 5 / S)
    g.fillStyle = '#fff'; g.fillText(text, lx, lz - 5 / S)
  }
  let nearest = null
  for (const l of places.lm) {
    const d = Math.hypot(l[0] - x, l[1] - z)
    if (d > span * 1.5) continue
    // a cattle grid (core/src/cattle_grid.rs): a small mark, bars on a dark ground, named only on the big map
    if (l[2] === 'grid') {
      const h = 2.6 / S
      g.fillStyle = '#222'; g.fillRect(l[0] - h, l[1] - h, 2 * h, 2 * h)
      g.strokeStyle = '#c9ccd0'; g.lineWidth = 0.8 / S; g.beginPath()
      for (const o of [-0.5, 0, 0.5]) { g.moveTo(l[0] - h, l[1] + o * h * 1.6); g.lineTo(l[0] + h, l[1] + o * h * 1.6) }
      g.stroke()
      if (mapView.big) label(l[0], l[1], l[3], 12)
      continue
    }
    g.fillStyle = LM_COLORS[l[2]] || '#e6d9b8'; g.strokeStyle = '#111'; g.lineWidth = 1.2 / S
    g.beginPath(); g.arc(l[0], l[1], 3.4 / S, 0, 7); g.fill(); g.stroke()
    if (mapView.big) label(l[0], l[1], l[3], 15)
    else if (d < 140 && (!nearest || d < nearest.d)) nearest = { l, d }
  }
  if (nearest) label(nearest.l[0], nearest.l[1], nearest.l[3], 17)
  // markers keep their size on the screen whatever the scale: k metres per marker unit
  const k = 1.15 * (W / 360) / S * (mapView.big ? 0.75 : 1), R = 146 * 1.15 * (W / 360) / S
  const t = performance.now() / 150
  for (const b of blips) {
    const [kind, bx, bz] = b
    if (kind === 'v') { g.fillStyle = 'rgba(255,255,255,.55)'; g.fillRect(bx - 2 * k, bz - 2 * k, 4 * k, 4 * k); continue }
    if (kind === 'p') { g.fillStyle = '#ffd23f'; g.beginPath(); g.arc(bx, bz, 3.2 * k, 0, 7); g.fill(); continue }
    // one of Mallone's motors: dark red, no lights
    if (kind === 'g') { g.fillStyle = '#7a0d0a'; g.strokeStyle = '#ff8a7a'; g.lineWidth = 1 * k; g.fillRect(bx - 3.2 * k, bz - 3.2 * k, 6.4 * k, 6.4 * k); g.strokeRect(bx - 3.2 * k, bz - 3.2 * k, 6.4 * k, 6.4 * k); continue }
    // a ring where a fair fight can be had
    if (kind === 'r') { g.strokeStyle = '#ffd23f'; g.lineWidth = 1.6 * k; g.beginPath(); g.arc(bx, bz, 4.5 * k, 0, 7); g.stroke(); continue }
    // police: clamp to the rim so far units still show
    let dx = bx - x, dz = bz - z
    const d = Math.hypot(dx, dz)
    if (d > R + 2) { dx *= (R + 2) / d; dz *= (R + 2) / d }
    g.fillStyle = Math.floor(t + bx) % 2 ? '#ff2a3d' : '#3d6bff'
    g.beginPath(); g.arc(x + dx, z + dz, (kind === 'h' ? 6.5 : kind === 'c' ? 5 : 3.2) * k, 0, 7); g.fill()
    if (kind === 'h') { g.strokeStyle = '#fff'; g.lineWidth = 1.2 * k; g.stroke() }
  }
  // work: boards (blue, the wagon gold), and the places the current job wants you
  const rim = (bx, bz) => { let dx = bx - x, dz = bz - z; const d = Math.hypot(dx, dz); if (d > R) { dx *= R / d; dz *= R / d } return [x + dx, z + dz, d > R] }
  const js = jobState
  routeShown = 0
  if (!js.job) {
    let near = null
    for (const b of js.boards || []) { const d = Math.hypot(b[0] - x, b[1] - z); if (!near || d < near.d) near = { b, d } }
    for (const b of js.boards || []) {
      const far = Math.hypot(b[0] - x, b[1] - z) > R + 4
      if (far && b !== (near && near.b) && !b[2]) continue
      const [mx, mz] = rim(b[0], b[1])
      g.fillStyle = b[2] ? '#ffd23f' : '#4aa3ff'; g.strokeStyle = '#111'; g.lineWidth = 1.6 * k
      g.fillRect(mx - 5.5 * k, mz - 5.5 * k, 11 * k, 11 * k); g.strokeRect(mx - 5.5 * k, mz - 5.5 * k, 11 * k, 11 * k)
      g.fillStyle = '#111'; g.font = `bold ${10 * k}px sans-serif`; g.textAlign = 'center'; g.textBaseline = 'middle'; g.fillText(b[2] ? 'H' : 'W', mx, mz + 0.5 * k)
    }
  } else {
    if (js.job.area) {
      const a = js.job.area
      g.fillStyle = 'rgba(255,210,63,.28)'; g.strokeStyle = '#ffd23f'; g.lineWidth = 2 * k
      g.beginPath(); g.arc(a[0], a[1], a[2], 0, 7); g.fill(); g.stroke()
      if (Math.hypot(a[0] - x, a[1] - z) > R + a[2]) { const [mx, mz] = rim(a[0], a[1]); g.fillStyle = '#ffd23f'; g.beginPath(); g.arc(mx, mz, 7 * k, 0, 7); g.fill(); g.stroke() }
    }
    // a story's objective more than 150 m off: the way to it on foot along the roads (route.js;
    // first-ten.md FT5), under the markers
    const tg0 = js.job.kind === 'story' && (js.job.tg || [])[0]
    const wayPts = tg0 && Math.hypot(tg0[0] - x, tg0[1] - z) > 150 ? route.way(places.net, x, z, tg0[0], tg0[1]) : null
    if (wayPts) {
      g.beginPath(); g.moveTo(wayPts[0][0], wayPts[0][1]); for (const p of wayPts) g.lineTo(p[0], p[1])
      g.lineCap = 'round'; g.lineJoin = 'round'
      // (violet: no road on the map is, and the objective's own marker is gold)
      g.strokeStyle = 'rgba(20,18,16,.8)'; g.lineWidth = 7 * k; g.stroke()
      g.strokeStyle = '#c070ff'; g.lineWidth = 4 * k; g.stroke()
      g.lineCap = 'butt'
    }
    routeShown = wayPts ? wayPts.length : 0
    const pulse = (9 + Math.sin(t * 0.6) * 2) * k
    for (const p of js.job.tg || []) {
      const [mx, mz] = rim(p[0], p[1])
      g.fillStyle = '#ffd23f'; g.strokeStyle = '#111'; g.lineWidth = 2 * k
      g.beginPath(); g.arc(mx, mz, pulse, 0, 7); g.fill(); g.stroke()
    }
  }
  // player arrow (north up; +z is south)
  g.translate(x, z); g.rotate(Math.PI - heading); g.scale(k, k)
  g.fillStyle = '#fff'; g.strokeStyle = '#111'; g.lineWidth = 1.5
  g.beginPath(); g.moveTo(0, -8); g.lineTo(5.5, 6); g.lineTo(0, 3); g.lineTo(-5.5, 6); g.closePath(); g.fill(); g.stroke()
}

// The words of the toast and the big message as shown, and the last toast told (harness/docs/firsts.md)
let toastLast = ''
const shownText = () => ({
  toast_text: el.toast.style.opacity === '1' ? el.toast.innerText.replace(/\s+/g, ' ').trim() : '', toast_last: toastLast,
  big_text: el.big.style.display === 'flex' ? [...el.big.children].map((e) => e.textContent).join(' \u00b7 ') : '',
})
// ---------------------------------------------------------------- harness hooks (see harness/README.md)
// Scripted input and commands that bypass pointer lock, so the game can be driven headlessly.
const test = { keys: 0, pressed: 0, mdx: 0, mdy: 0, wheel: 0, cmds: [] }
// every harness command the game knows (`App::commands`), from `hw.commands` at start-up
let COMMANDS = []
window.hwTest = {
  // the game's keys by name (`js::KEYS`); filled in at start-up by `hw.keyTable`
  bits: BITS,
  jobs() { return jobState },
  down(k) { const b = this.bits[k] || 0; if (!(test.keys & b)) test.pressed |= b; test.keys |= b },
  up(k) { test.keys &= ~(this.bits[k] || 0) },
  tap(k) { test.pressed |= this.bits[k] || 0 },
  releaseAll() { test.keys = 0 },
  mouse(dx, dy) { test.mdx += dx; test.mdy += dy },
  wheel(n) { test.wheel += n },
  cmd(s) { test.cmds.push(String(s)) },
  // the game's commands by name: a runner passes any scenario step named here to the game
  commands() { return COMMANDS },
  // the map: `scale` px per metre (1.15 is the game's own), or 'big' for the whole-town map in the middle of the screen
  map(scale) { setMap(scale === 'big' ? true : scale === 'small' ? false : mapView.big, Number(scale) || (scale === 'big' ? 0.115 : scale === 'small' ? 1.15 : mapView.scale)) },
  hud() { return window.__hwState || null },
  // the frame-time overlay (`?perf=1`): up (true) or down (false), or 'reset' its counts; off
  // unless a run asks
  perf(on) { if (on === 'reset') perf.reset(); else perf.show(!!on) },
  // its hitches since it went up: [{ ms, at (page ms), why }]
  perfLog() { return perf.log.map((h) => ({ ms: Math.round(h.ms * 10) / 10, at: Math.round(h.at), why: h.why })) },
  // its counts while it is up (null when down): for the debug info (beta.js)
  perfStats() { return perf.stats() },
  snapshot() { return window.__hwSnap ? { ...window.__hwSnap, ...radio.state(), ...media.state(), ...busker.state(), ...garden.state(), ...clocks.state(), ...gp.state(), ...quality.state(), ...dev.state(), ...mobile.state(), ...feedback.state(), ...telemetry.state(), hud_overlap: hudOverlap(), map_route: routeShown, ...shownText() } : null },
  // the HUD's layout: `fill` shows every panel at once with long text, `off` lets the game draw it again
  layout(what) {
    lay.fill = ['play', 'talk', 'cut'].includes(what) ? what : false
    if (!lay.fill) {
      last = {}; el.toast.style.opacity = 0; st.hint.textContent = '';
      st.root.classList.remove('lb'); el.hud.classList.remove('cine'); $('radio').classList.remove('on');
      for (const e of [st.sub, st.choices, st.title, el.prompt, el.banner, st.obj, el.job, el.br]) e.style.display = 'none'
    }
  },
  // the game clock (`App::clock`: seconds of frames run, not slowed by `speed`)
  clock() { return gameClock },
  // resolves once the game clock has gone on `secs` (true), or after `cap` real seconds if the
  // game has stopped running (false)
  after(secs, cap) {
    const end = gameClock + Number(secs), until = performance.now() + 1000 * (cap ?? Math.max(30, 20 * secs))
    return new Promise((res) => { const f = () => gameClock >= end - 1e-9 ? res(true) : performance.now() > until ? res(false) : setTimeout(f, 2); f() })
  },
  // the car radio: `tone [secs]` (stand-in tracks for a machine without the music), `next`, `off`, `on`,
  // `key KeyR|KeyN` (the real key), `duck 1|0` (as a line of dialogue would)
  radio(what, arg) {
    if (what === 'tone') radio.useTone(arg)
    else if (what === 'next') radio.next()
    else if (what === 'off' || what === 'on') { if (radio.on !== (what === 'on')) radio.toggle() }
    else if (what === 'key') dispatchEvent(new KeyboardEvent('keydown', { code: arg }))
    else if (what === 'duck') radio.duck = arg === '1'
  },
}

window.hw = {
  cmd: () => test.cmds.shift() || '',
  snapshot: (s) => { try { window.__hwSnap = JSON.parse(s) } catch (e) { window.__hwSnap = { error: String(e), raw: s } } },
  dbg: (i) => { if (i === 6) return !AUTO && params.get('story') !== '0' ? 1 : 0; const d = (params.get('tp') || '').split(',').map(Number); return d.length >= 3 ? [1, d[0], d[1], d[2] || 0, d[3] || 0][i] : 0 },
  keys: () => input.keys | autoKeys() | test.keys | gp.keys(),
  pressed: () => { const p = input.pressed | autoPressed() | test.pressed | gp.pressed(); input.pressed = 0; test.pressed = 0; return p },
  mdx: () => { const v = input.mdx + autoMouse() + test.mdx + gp.mdx(); input.mdx = 0; test.mdx = 0; return v },
  mdy: () => { const v = input.mdy + test.mdy + gp.mdy(); input.mdy = 0; test.mdy = 0; return v },
  wheel: () => { const v = input.wheel + test.wheel + gp.wheel(); input.wheel = 0; test.wheel = 0; return v },
  // the controller's analogue axes (0 forward, 1 across), added by the game to the keys'
  axis: (i) => gp.axis(i),
  // (under the harness the game starts once it is ready, so that every run starts alike; a game
  // started or resumed from the pad runs without the pointer locked)
  // (held while a phone in play is upright: the turn-sideways screen, mobile.js; and while the
  // feedback form is open, under the harness too)
  active: () => !mobile.holding() && !feedback.isOpen() && (input.locked || gp.playing() || (TEST ? !!window.__hwReady : !!AUTO)),
  fixedStep: () => TEST && !REAL_STEP,
  clock: (t) => { gameClock = t },
  commands: (json) => { COMMANDS = JSON.parse(json) },
  // the frame-time overlay: the game's frame while it is up (core/src/app/perf.rs)
  perf: (step, pose, tiles, far) => perf.told(step, pose, tiles, far),
  keyTable: (json) => { Object.assign(BITS, JSON.parse(json)); for (const [code, name] of Object.entries(KEYNAMES)) KEYBITS[code] = BITS[name] },
  ready: () => { el.hud.style.display = 'block'; window.__hwReady = true },
  // the HUD by name (`App::hud`, core/src/app.rs)
  hud: (s) => {
    const h = JSON.parse(s)
    const level = h.level, cool = h.cool
    if (last.level !== level) { last.level = level; [...el.heat.children].forEach((n, i) => n.classList.toggle('on', i < level)) }
    if (last.cool !== cool) { last.cool = cool; el.heat.classList.toggle('cool', cool) }
    const cash = h.cash
    cashShown += (cash - cashShown) * 0.25
    if (Math.abs(cash - cashShown) < 1) cashShown = cash
    setText(el.cash, 'cash', '£' + Math.round(cashShown).toLocaleString())
    const ammo = h.ammo === -1 ? '∞' : h.ammo
    const wtxt = h.weapon + ' ' + ammo
    if (last.w !== wtxt) { last.w = wtxt; el.weapon.innerHTML = h.weapon + ' <b>' + ammo + '</b>' }
    el.hp.style.width = Math.max(0, h.hp) + '%'
    el.ar.style.width = Math.max(0, h.armor) + '%'
    // the moves: breath for sprinting, shown only while it is not full; red while he is blown
    // (with the reins of a trap it is the cob's wind for the canter: core/src/compare.rs, `wind`)
    if (el.st) {
      const st = h.stamina, blown = h.blown
      el.st.style.opacity = st < 0.995 ? 1 : 0
      el.st.firstElementChild.style.width = Math.round(st * 100) + '%'
      if (last.blown !== blown) { last.blown = blown; el.st.classList.toggle('blown', blown) }
    }
    const inCar = h.in_car
    if (last.inCar !== inCar) { last.inCar = inCar; el.br.style.display = inCar ? 'block' : 'none' }
    if (inCar) {
      const sp = String(h.mph)
      if (last.sp !== sp) { last.sp = sp; el.spd.firstChild.nodeValue = sp }
      el.carhp.style.width = h.car_hp + '%'
    }
    if (last.prompt !== h.prompt) {
      last.prompt = h.prompt
      el.prompt.style.display = h.prompt ? 'block' : 'none'
      el.prompt.innerHTML = '<kbd data-pad="X">F</kbd>' + h.prompt
    }
    setText(el.district, 'district', h.district)
    // his watch, and what the evening or the small hours want of him (daytime.rs, days.rs)
    // (not while the harness's layout demo has them: `fillHud`)
    if (el.clock && !lay.fill) setText(el.clock, 'clock', h.clock)
    if (el.dayhint && !lay.fill) setText(el.dayhint, 'dayhint', h.dayhint)
    if (el.street) setText(el.street, 'street', h.street)
    px = h.x
    drawMap(px, h.z, h.heading, h.blips)
    window.__hwState = h
  },
  places: (s) => { try { places = JSON.parse(s); prepNet() } catch (e) { console.error('places json', e) } },
  // a feature's panel by name (core/src/feature.rs, `Page`): `PANELS` below draws it
  panel: (name, s) => {
    const draw = PANELS[name]
    if (!draw) return console.error('no panel ' + name)
    try { draw(JSON.parse(s)) } catch (e) { console.error(name + ' json', e, s) }
  },
  save: (s) => { dev.saved(s); if (!noSave) try { localStorage.setItem(SAVE_KEY, s) } catch (e) { /* private mode: play on without saving */ } },
  // (a save that is not one is put aside and the game starts fresh: beta.js `loadSave`)
  load: () => beta.loadSave(SAVE_KEY),
  // (two in the same moment, a new word and the job it starts in 02, are shown together: the
  // second no longer wipes the first before it is seen)
  toast: (s) => {
    const now = performance.now(), html = gp.words(s), lines = el.toast.innerHTML.split('<br>')
    const fresh = now - toastAt < 500 && el.toast.style.opacity === '1'
    toastAt = now; toastLast = s
    if (!(fresh && lines.includes(html))) el.toast.innerHTML = (fresh && lines.length < 2 ? el.toast.innerHTML + '<br>' : '') + html
    el.toast.style.opacity = 1
    clearTimeout(toastTimer); toastTimer = setTimeout(() => (el.toast.style.opacity = 0), 2600)
  },
  big: (a, b) => {
    el.big.style.display = a ? 'flex' : 'none'
    el.big.firstElementChild.textContent = a; el.big.lastElementChild.textContent = b
  },
  hurt: () => { el.vig.style.opacity = 0.75; setTimeout(() => (el.vig.style.opacity = 0), 160); gp.hurt() },
  sfx: (name, vol) => { gp.sound(name, vol); sfx.play(name, vol) },
  sfxAt: (name, vol, pan) => sfx.playAt(name, vol, pan),
  hooves: (speed, vol) => sfx.hooves(speed, vol),
  motos: (speed, throttle, on, ts, tt, tv) => sfx.motos(speed, throttle, on, ts, tt, tv),
  farmEngine: (which, pace, throttle) => sfx.farmEngine(which, pace, throttle),
  // the story (core/src/story): recorded takes, music
  voice: (take) => media.voice(take),
  voicePos: (take) => media.pos(take),
  music: (file) => media.music(file),
  audio: (engine, speed, siren, heli, skid, level) => sfx.frame(engine > 0, speed, siren, heli, Math.max(0, 1 - Math.abs(px - 250) / 110), skid, level),
}

// What draws each feature's panel (`hw.panel`): the job panel, the board's list and the map's
// markers (core/src/jobs.rs); the fight panel: the fists, Mallone's threat and ground, the stop
// and search, the warehouse (fight.rs, gang.rs, prejudice.rs, stealth.rs); the story's page
// (core/src/story); the car radio: the station's files once at start-up, then every frame
// whether he is in a motor and how near a pub door (core/src/radio.rs).
const PANELS = {
  job: (j) => drawJobs(j),
  fight: (j) => drawFight(j),
  story: (j) => drawStory(j),
  radioList: (files) => radio.setFiles(files),
  radio: (j) => radio.frame(j.motor, j.near),
  busker: (j) => busker.frame(j.vol, j.pan),
  garden: (j) => garden.frame(j.vol, j.pan, j.goals, j.since),
  clocks: (j) => clocks.frame(j.vol, j.pan, j.tick, j.hush),
  // "ride on": a journey made before, not driven again (core/src/ride_on.rs)
  rideon: (j) => drawHold('rideon', j),
  // "on home": a scene's long walk skipped (core/src/onhome.rs; first-ten.md FT5)
  onhome: (j) => drawHold('onhome', j),
  // the cob's condition card: three words for a few seconds at the tether (core/src/cob.rs)
  cob: (j) => drawCobCard(j),
  // the cattle grid: the cob will not cross it, the gate beside it is the way (core/src/cattle_grid.rs)
  grid: (j) => drawGridSay(j),
  // the dev menu's list of scenes (`story list`; dev.js)
  dev: (j) => dev.panel(j),
  // the arcade egg: the bars, the cards, the count, the flash (core/src/eggs/arcade.rs)
  arcade: (j) => drawArcade(j),
  // the derby on The Green: the count, the cards, the board (core/src/derby.rs)
  derby: (j) => drawDerby(j),
  // the Pavement Proficiency: the clock, the penalties, the whistle, the card (core/src/proficiency.rs)
  prof: (j) => prof.draw(j),
}

// The derby on The Green (core/src/derby/round.rs): a hand-painted board in the corner while a
// round is on (his number on a white roundel, a bar for what is left of his van, the vans left
// and the marshal's flag), the count of three and GO! chalked big in the middle, and the card at
// the end (WINNER!, KNOCKED OUT, who won). Nothing of it before the round: the count of vans he
// has brought is never shown. The rest of the HUD stays as it is.
const dby = { el: null, card: '', count: -2 }
function drawDerby(j) {
  if (!dby.el) {
    if (!j.on) return
    const el = document.createElement('div')
    el.id = 'derby'
    el.innerHTML = '<div class="board"><div class="num"></div><div class="rows"><div class="row"><b>VAN</b><div class="bar"><i></i></div></div>' +
      '<div class="row"><b>LEFT</b><span class="left"></span><span class="flag"></span></div></div></div>' +
      '<div class="count"></div><div class="card"><b></b><span></span></div>'
    document.body.appendChild(el)
    dby.el = el
  }
  const el = dby.el, q = (s) => el.querySelector(s)
  el.style.display = j.on ? 'block' : 'none'
  // (null: the next round's first card, even none, is put up, not the last round's left there)
  if (!j.on) { dby.card = null; dby.count = -2; return }
  q('.num').textContent = j.num
  const hp = Math.max(0, Math.min(1, j.hp))
  const bar = q('.bar i'); bar.style.width = `${Math.round(hp * 100)}%`; bar.className = hp < 0.25 ? 'low' : hp < 0.5 ? 'mid' : ''
  q('.board').classList.toggle('out', !j.in)
  q('.left').textContent = `${j.left} / ${j.field}`
  q('.flag').className = `flag ${j.flag}`
  if (j.count !== dby.count) {
    dby.count = j.count
    const c = q('.count'); c.textContent = j.count > 0 ? j.count : ''; c.classList.remove('go'); void c.offsetWidth; if (j.count > 0) c.classList.add('go')
  }
  if (j.card !== dby.card) {
    dby.card = j.card
    const c = q('.card'); c.querySelector('b').textContent = j.card; c.querySelector('span').textContent = j.sub
    c.classList.remove('go'); void c.offsetWidth; if (j.card) c.classList.add('go')
    c.classList.toggle('win', j.card === 'WINNER!')
  }
}

// The arcade egg (core/src/eggs/arcade.rs): a fighting game of the arcades over the picture while
// it lasts. The yard's light flickers (the picture dimmed and lit at random), each lightning strike
// is a white flash; two big bars slam in at the top with the names and a round timer between them
// (his on the left; Ben's over Why You?'s on the right); the calls ROUND 1, FIGHT!, K.O., PERFECT!
// slam in over the middle; CONTINUE? and its count. The rest of the HUD is put away meanwhile.
const arc = { el: null, strike: 0, card: '', bars: false, count: -2 }
function drawArcade(j) {
  if (!arc.el) {
    if (!j.on) return
    const el = document.createElement('div')
    el.id = 'arcade'
    el.innerHTML = '<div class="dim"></div><div class="flash"></div>' +
      '<div class="bars"><div class="side me"><b>LADJO</b><div class="hp"><i></i></div></div><div class="timer"></div>' +
      '<div class="side them"><b>BEN</b><div class="hp"><i></i></div><b class="two">WHY YOU?</b><div class="hp two"><i></i></div></div></div>' +
      '<div class="card"></div><div class="cont"><b>CONTINUE?</b><span></span></div>'
    document.body.appendChild(el)
    arc.el = el
  }
  const el = arc.el, q = (s) => el.querySelector(s)
  document.body.classList.toggle('arcade', !!j.on)
  el.style.display = j.on ? 'block' : 'none'
  if (!j.on) { arc.strike = 0; arc.card = ''; arc.bars = false; arc.count = -2; q('.bars').classList.remove('in'); return }
  q('.dim').style.opacity = j.ph === 'flicker' ? (Math.random() < 0.45 ? 0.75 : 0.15) : 0
  if (j.strike !== arc.strike) {
    arc.strike = j.strike
    const f = q('.flash'); f.classList.remove('go'); void f.offsetWidth; f.classList.add('go')
  }
  if (j.bars !== arc.bars) { arc.bars = j.bars; q('.bars').classList.toggle('in', j.bars) }
  q('.me .hp i').style.width = `${Math.round(j.me * 100)}%`
  q('.them .hp:not(.two) i').style.width = `${Math.round(j.ben * 100)}%`
  q('.them .hp.two i').style.width = `${Math.round(j.why * 100)}%`
  q('.timer').textContent = j.timer >= 0 ? j.timer : ''
  if (j.card !== arc.card) {
    arc.card = j.card
    const c = q('.card'); c.textContent = j.card; c.classList.remove('go'); void c.offsetWidth; if (j.card) c.classList.add('go')
  }
  if (j.count !== arc.count) {
    arc.count = j.count
    const c = q('.cont'); c.style.display = j.count >= 0 ? 'flex' : 'none'
    const n = c.querySelector('span'); n.textContent = j.count; n.classList.remove('go'); void n.offsetWidth; n.classList.add('go')
  }
}

// The cob's condition card (core/src/cob.rs, `cob/card.rs`): up while the game sends its words.
function drawCobCard(j) {
  const el = document.getElementById('cobcard')
  if (!el) return
  if (j.card && el.textContent !== j.card) el.textContent = j.card
  el.style.opacity = j.card ? 1 : 0
}

// "Ride on" (core/src/ride_on.rs) and "on home" (core/src/onhome.rs): the words that offer it,
// and the bar that fills while Space is held.
const holds = {}
function drawHold(id, j) {
  const el = document.getElementById(id)
  if (!el) return
  const st = (holds[id] ||= { say: '', hold: -1 })
  if (st.say !== j.say) {
    st.say = j.say
    el.firstElementChild.innerHTML = gp.words(j.say || '')
    el.style.display = j.say ? 'block' : 'none'
  }
  if (st.hold !== j.hold) { st.hold = j.hold; el.lastElementChild.firstElementChild.style.width = `${Math.round(j.hold * 100)}%` }
}

// The cattle grid (core/src/cattle_grid.rs): what the page says while the cob refuses it, and the
// bar that fills while Space is held to walk him through the gate.
const gridSay = { say: '', hold: -1 }
function drawGridSay(j) {
  const el = document.getElementById('gridsay')
  if (!el) return
  if (gridSay.say !== j.say) {
    gridSay.say = j.say
    el.firstElementChild.innerHTML = gp.words(j.say || '')
    el.style.display = j.say ? 'block' : 'none'
  }
  if (gridSay.hold !== j.hold) { gridSay.hold = j.hold; el.lastElementChild.firstElementChild.style.width = `${Math.round(j.hold * 100)}%` }
}

// ---------------------------------------------------------------- the fight, Mallone, the constable
// `Sim::fight_json` + `gang_json` + `prej_json`: his wind, guard and head and the man in front of
// him while his hands are up; a fair fight's stage and count; Mallone's threat (a level of its own,
// red, under the police heat), whose ground this is, a lookout on the phone; the ground he knows
// and Mallone's fronts for the map; the stop and search.
const fx = { root: $('fight'), bout: $('fbout'), me: $('fme'), foe: $('ffoe'), keys: $('fkeys'), gang: $('gang'), search: $('search') }
let fightState = { turfs: [], fronts: [], threat: 0 }
// One bar each, the wind (red and blinking when he is blown); the guard, the hurt and the
// breathing are on the bodies. With the rule `hurt` a thin red bar under each name shows how hurt
// he is (his daze: full, he goes down), and the other man's wind is left to his body. The key strip only when the game says (his first fight, or after a
// long gap). A story's fight leaves the map and the rest of the HUD out (`sfight`), its set piece
// the stage's line too (`fset`).
function drawFight(j) {
  const cine = el.hud.classList.contains('cine')
  fx.root.style.display = j.on && !cine ? 'block' : 'none'
  const sfight = !!(j.on && j.story)
  if (el.hud.classList.contains('sfight') !== sfight) el.hud.classList.toggle('sfight', sfight)
  document.body.classList.toggle('fset', !!(sfight && j.set))
  if (j.on) {
    // his bar beside the map block, or in the corner when there is none
    const bl = !sfight && visible($('bl')) ? rectOf($('bl')).r + 18 : 22
    fx.root.style.setProperty('--fl', Math.round(bl) + 'px')
    // (the bar as long as the top of his wind the fight has left him: core/src/boxing/wear.rs)
    fx.me.querySelector('.bar').style.width = j.top == null ? '' : (130 * j.top) + 'px'
    fx.me.querySelector('.bar div').style.width = (j.st / (j.top || 1) * 100) + '%'
    fx.me.classList.toggle('blown', j.st < 0.22)
    // (how hurt he is, his daze, a thin bar under his wind: the rule `hurt`)
    fx.me.querySelector('.hurt').style.display = j.hurt ? 'block' : 'none'
    if (j.hurt) fx.me.querySelector('.hurt div').style.width = (j.dz * 100) + '%'
    fx.foe.style.display = j.foe ? 'block' : 'none'
    if (j.foe) {
      fx.foe.firstElementChild.textContent = j.foe.down ? j.foe.name.toUpperCase() + ' (DOWN)' : j.foe.name.toUpperCase()
      // (no wind given: his body shows it, the rule `wear`)
      fx.foe.querySelector('.bar').style.display = j.foe.st == null ? 'none' : ''
      if (j.foe.st != null) fx.foe.querySelector('.bar div').style.width = (j.foe.st * 100) + '%'
      fx.foe.classList.toggle('blown', j.foe.st != null && j.foe.st < 0.22)
      // (how hurt he is, what puts him down, not his wind: the rule `hurt`)
      fx.foe.querySelector('.hurt').style.display = j.hurt ? 'block' : 'none'
      if (j.hurt) fx.foe.querySelector('.hurt div').style.width = (j.foe.dz * 100) + '%'
    }
    fx.keys.style.display = j.keys ? 'block' : 'none'
  }
  let bout = ''
  if (j.bout) {
    const b = j.bout
    bout = b.stage === 'gather' ? `${b.name.toUpperCase()} · ${b.place.toUpperCase()}` :
      b.stage === 'count' ? `${b.you ? 'YOU ARE DOWN' : b.name.toUpperCase() + ' IS DOWN'} · ${b.count}` :
      b.stage === 'won' ? (b.purse > 0 ? 'OUT. THE PURSE IS YOURS' : 'OUT. HE STAYS DOWN') :
      b.stage === 'lost' ? 'COUNTED OUT' :
      (b.purse > 0 ? `A FAIR FIGHT · PURSE £${b.purse}` : 'A FAIR FIGHT')
    if (!j.on) fx.root.style.display = 'block'
  }
  fx.bout.textContent = bout
  fx.bout.style.display = bout ? 'block' : 'none'
  // Mallone's threat
  fightState.threat = j.threat || 0
  fx.gang.style.display = j.threat > 0 || j.turf ? 'flex' : 'none'
  ;[...fx.gang.querySelectorAll('i')].forEach((n, i) => n.classList.toggle('on', i < j.threat))
  fx.gang.querySelector('em').textContent = j.seen ? 'A LOOKOUT IS ON THE PHONE' : j.backing ? 'THEY LET YOU GO' : j.turf ? j.turf.toUpperCase() + ': HIS GROUND' : ''
  fx.gang.classList.toggle('seen', !!j.seen)
  if (j.turfs) fightState.turfs = j.turfs
  if (j.fronts) fightState.fronts = j.fronts
  fightState.venue = j.venue || null
  // stop and search
  fx.search.style.display = j.search ? 'block' : 'none'
  if (j.search) { fx.search.firstElementChild.textContent = j.search[0]; fx.search.lastElementChild.firstElementChild.style.width = (j.search[1] * 100) + '%' }
  drawSneak(j.stealth)
  window.__hwFight = j
}

// ---------------------------------------------------------------- stealth (core/src/stealth.rs)
// A small mark round the middle of the screen for each guard near you, on the side he is on:
// faint while he has nothing, amber as he grows suspicious, red once he is on to you; and under
// it how much light you are standing in, and whether you are crouched.
const sneak = { root: null, marks: [], light: null }
function drawSneak(j) {
  if (!sneak.root) {
    sneak.root = document.createElement('div')
    sneak.root.id = 'sneak'
    sneak.root.style.cssText = 'position:absolute;left:50%;top:50%;width:0;height:0;pointer-events:none;display:none'
    sneak.light = document.createElement('div')
    sneak.light.style.cssText = 'position:absolute;left:-46px;top:96px;width:92px;font:800 10px/1.2 system-ui,sans-serif;letter-spacing:1px;color:rgba(255,255,255,.75);text-align:center;text-shadow:0 1px 2px #000'
    sneak.light.innerHTML = '<span></span><div style="height:4px;margin-top:3px;background:rgba(0,0,0,.45);border:1px solid rgba(255,255,255,.35)"><div style="height:100%;width:0;background:#f2d878"></div></div>'
    sneak.root.appendChild(sneak.light)
    el.hud.appendChild(sneak.root)
  }
  sneak.root.style.display = j && !el.hud.classList.contains('cine') ? 'block' : 'none'
  if (!j) return
  while (sneak.marks.length < j.g.length) {
    const m = document.createElement('div')
    m.style.cssText = 'position:absolute;width:0;height:0;border-left:7px solid transparent;border-right:7px solid transparent;border-bottom:11px solid #fff;margin:-6px 0 0 -7px;transition:opacity .15s'
    sneak.root.appendChild(m); sneak.marks.push(m)
  }
  sneak.marks.forEach((m, i) => {
    const g = j.g[i]
    if (!g) { m.style.display = 'none'; return }
    const [a, sus, state] = g
    const r = 74 + (1 - sus) * 10
    m.style.display = 'block'
    m.style.left = (Math.sin(a) * r) + 'px'
    m.style.top = (-Math.cos(a) * r) + 'px'
    m.style.transform = `rotate(${a}rad) scale(${0.75 + sus * 0.55})`
    const col = state === 'a' || state === 'f' ? '#ff3a2a' : sus >= 0.55 ? '#ff9a2a' : sus >= 0.3 ? '#f2d24a' : '#ffffff'
    m.style.borderBottomColor = col
    m.style.opacity = state === 'a' ? 1 : 0.18 + sus * 0.8
  })
  sneak.light.firstElementChild.textContent = (j.alarm ? 'ALARM · ' : '') + (j.crouch ? 'CROUCHED' : 'STANDING') + (j.open > 0 && j.open < 1 ? ' · OPENING' : '')
  const bar = sneak.light.lastElementChild.firstElementChild
  bar.style.width = Math.round((j.open > 0 && j.open < 1 ? j.open : j.light) * 100) + '%'
  bar.style.background = j.open > 0 && j.open < 1 ? '#9fd0ff' : '#f2d878'
}

// ---------------------------------------------------------------- the story
// What core/src/story/director.rs (`Director::ui`) says to show: letterbox, fade, titles,
// subtitles (Romanes words as [[word|gloss]], highlighted, glossed until known), choices, the
// objective of a stage that has no job panel, words floated over things, the wordbook.
const st = {
  root: $('story'), fade: $('sfade'), title: $('stitle'), paper: $('spaper'), pageNow: '', sub: $('sub'), choices: $('choices'), hint: $('shint'),
  obj: $('sobj'), labels: $('labels'), sbook: $('sbook'), book: $('book'), day: $('day'),
}
const romHtml = (t) => escHtml(t).replace(/\[\[([^|\]]*)\|([^\]]*)\]\]/g, (m, w, g) => `<span class="rom">${w}${g ? `<small>(${g})</small>` : ''}</span>`)
function bookHtml(words) {
  return words.map((w) => `<li class="${w[4] >= 3 ? '' : 'heard'}"><b>${escHtml(w[0])}</b>${escHtml(w[1])}${w[4] >= 3 ? '' : ' \u00b7 heard'}</li>`).join('')
}
function drawStory(j) {
  if (lay.fill) return
  st.root.style.display = j.on || j.book || j.fade > 0 || (j.lab && j.lab.length) ? 'block' : 'none'
  st.root.classList.toggle('lb', !!j.lb)
  el.hud.classList.toggle('cine', !!j.lb || !!j.hint)
  // no F prompt while the story has the floor (narration, talk on a ride: F still works), and no
  // work board under a fade (styles.css)
  el.hud.classList.toggle('told', !!j.staged)
  el.hud.classList.toggle('faded', (j.fade || 0) > 0.02)
  st.fade.style.opacity = j.fade || 0
  st.title.style.display = j.title && !j.paper ? 'block' : 'none'
  if (j.title && !j.paper) { st.title.firstElementChild.textContent = j.title[0]; st.title.lastElementChild.textContent = j.title[1] }
  // a front page: the headline and the standfirst on the Gazette's page, which comes in tipped
  const page = j.title && j.paper ? j.title.join('\n') : ''
  if (page !== st.pageNow) {
    st.pageNow = page
    st.paper.style.display = page ? 'block' : 'none'
    st.paper.classList.remove('in')
    if (page) {
      st.paper.querySelector('h1').textContent = j.title[0]
      st.paper.querySelector('.sf').textContent = j.title[1]
      void st.paper.offsetWidth
      st.paper.classList.add('in')
    }
  }
  st.sub.style.display = j.sub ? 'block' : 'none'
  radio.duck = !!j.sub && !j.sub.narr
  radio.staged = !!(j.staged || j.sub || j.ch || j.lb)
  if (j.sub) {
    st.sub.classList.toggle('narr', !!j.sub.narr)
    const b = st.sub.firstElementChild
    b.textContent = j.sub.who; b.style.color = j.sub.col; b.style.display = j.sub.who ? 'block' : 'none'
    st.sub.lastElementChild.innerHTML = romHtml(j.sub.text)
  }
  st.choices.style.display = j.ch ? 'block' : 'none'
  if (j.ch) st.choices.innerHTML = j.ch.map((c, i) => `<li><kbd>${i + 1}</kbd>${escHtml(c)}</li>`).join('')
  const hint = gp.words(j.hint || '')
  if (st.hint.innerHTML !== hint) st.hint.innerHTML = hint
  st.obj.style.display = j.obj ? 'block' : 'none'
  st.obj.textContent = j.obj || ''
  // the calendar of the week before the fair, under the money (days.rs)
  if (st.day && st.day.textContent !== (j.day || '')) { st.day.textContent = j.day || ''; st.day.classList.toggle('on', !!j.day) }
  // words over the things they name: camera-space points, projected as the job marker is
  const W = innerWidth, H = innerHeight, tv = Math.tan((j.fov || (58 * Math.PI) / 180) / 2)
  st.labels.innerHTML = (j.lab || []).filter((l) => l[4] > 0.5).map((l) => {
    const x = ((l[2] / (l[4] * tv * (W / H)) + 1) / 2) * W, y = ((1 - l[3] / (l[4] * tv)) / 2) * H
    return `<div style="left:${x}px;top:${y}px">${escHtml(l[0])}<small>${escHtml(l[1])}</small></div>`
  }).join('')
  st.sbook.style.display = j.book ? 'block' : 'none'
  const words = j.words || []
  const html = bookHtml(words)
  st.sbook.lastElementChild.innerHTML = html
  st.book.lastElementChild.innerHTML = html
  st.book.classList.toggle('some', words.length > 0)
  // a subtitle, the choices or the letterbox come or go, or the line changes: lay the HUD out now,
  // before the frame is drawn, not on the next one (the line came up for a frame at its last
  // width, over the map, when the letterbox had hidden the map block: P57)
  const shape = [j.sub ? j.sub.text + (j.sub.narr ? 1 : 0) + j.sub.who : '', j.ch ? j.ch.join() : '', !!j.lb, j.hint || '', j.obj || ''].join('|')
  if (shape !== st.shape) { st.shape = shape; try { layoutHud() } catch (e) { /* not drawn yet */ } }
}

// ---------------------------------------------------------------- where the HUD's boxes go
// The panels that come and go (the subtitle, the choices, the prompt, toasts, the result banner,
// the stage objective, the stop and search) are placed every frame round the ones that stay put
// (the map block bottom left, the speedometer and the radio bottom right, the money top right, the
// job panel top left, SPACE SKIPS), measured as they are drawn, so that none sits on another at
// any window size: the objective goes under the job panel; toasts, the banner and the search go
// down below whatever is at the top in their way; the subtitle narrows to fit between the corner
// blocks, or where there is no room for it there (a phone) goes up above them; the choices and
// the prompt stack on top of it. Scenario `hud-layout` checks it at several sizes (`layout play`,
// snapshot field `hud_overlap`).
const lay = { fill: false, gap: 10 }
const visible = (e) => !!e && e.checkVisibility({ opacityProperty: true, visibilityProperty: true }) && e.getBoundingClientRect().width > 1
const rectOf = (e) => { const r = e.getBoundingClientRect(); return { l: r.left, t: r.top, r: r.right, b: r.bottom } }
const meets = (a, b, m = 0) => a.l < b.r + m && b.l < a.r + m && a.t < b.b + m && b.t < a.b + m
// a box centred across the screen, `w` wide and `h` high, its top at `t`
const centred = (w, h, t) => ({ l: innerWidth / 2 - w / 2, r: innerWidth / 2 + w / 2, t, b: t + h })
const SQUEEZE = () => [el.job, st.obj, el.toast, el.banner, fx.search]
function layoutHud() {
  if (lay.fill) fillHud()
  const W = innerWidth, H = innerHeight, G = lay.gap
  for (const e of SQUEEZE()) e.style.visibility = ''
  const boxes = (ids) => ids.map($).filter(visible).map(rectOf)
  // top left: the job panel, and the stage objective under it, short of the money top right
  const tr = boxes(['tr'])[0]
  // (the job panel's left edge: 22 px, or more beside a notch, mobile.css)
  const leftW = Math.min(430, 0.44 * W, (tr ? tr.l : W) - (parseFloat(getComputedStyle(el.job).left) || 22) - G - 36)
  el.job.style.width = Math.round(leftW) + 'px'
  st.obj.style.maxWidth = Math.round(leftW + 8) + 'px'
  const job = boxes(['job'])[0]
  const objTop = job ? job.b + 8 : 18
  st.obj.style.top = objTop + 'px'
  // top middle: each one below whatever is in its way (the corners' blocks, then each other)
  // (and the phone's "Tap for full screen" prompt while it is up, mobile.js)
  const top = boxes(['tr', 'job', 'sbook', 'fsask'])
  if (visible(st.obj)) top.push(rectOf(st.obj))
  for (const [e, frac] of [[el.toast, 0.15], [el.banner, 0.23], [fx.search, 0.24]]) {
    if (!e) continue
    const w = e.offsetWidth, h = e.offsetHeight
    let t = frac * H
    for (let pass = 0; pass < 8; pass++) {
      const hit = top.find((o) => meets(centred(w, h, t), o, 6))
      if (!hit) break
      t = hit.b + 8
    }
    e.style.top = Math.round(t) + 'px'
    if (visible(e)) top.push(centred(w, h, t))
  }
  // bottom: the corner blocks stay where they are; the rest stacks up from the subtitle
  const corners = boxes(['bl', 'br', 'radio', 'shint', 'work'])
  const want = Math.min(900, W * 0.86), pref = 0.13 * H
  const subH = st.sub.offsetHeight || 60
  // as low as it can go and still be wide enough (300 px, or what it wants if less) between the
  // corner blocks beside it: where it wants to be, else just above one corner block, then the next
  const room = (b) => {
    let half = want / 2
    for (const o of corners) {
      if (o.t >= H - b || o.b <= H - b - subH) continue
      half = o.r <= W / 2 ? Math.min(half, W / 2 - o.r - G) : o.l >= W / 2 ? Math.min(half, o.l - W / 2 - G) : -1
    }
    return half * 2
  }
  let subB = pref, subW = room(pref)
  for (const b of [pref, ...corners.map((o) => H - o.t + G).filter((b) => b > pref).sort((x, y) => x - y)]) {
    subB = b; subW = room(b)
    if (subW >= Math.min(want, 300)) break
  }
  subW = Math.max(subW, Math.min(want, 300))
  st.sub.style.width = Math.round(subW) + 'px'
  st.sub.style.bottom = Math.round(subB) + 'px'
  // the choices, then the prompt, above it: narrowed to fit between the corner blocks, or above
  // a corner block when there is no room for them beside it
  let floor = visible(st.sub) ? subB + st.sub.offsetHeight + 8 : pref
  for (const [e, min, need] of [[st.choices, 0, Math.min(520, 0.8 * W)], [el.prompt, 0.22 * H, 0]]) {
    const h = e.offsetHeight
    let b = Math.max(floor, min), w = Math.max(need, e.offsetWidth)
    for (let pass = 0; pass < 6; pass++) {
      let half = w / 2
      for (const o of corners) {
        if (o.t >= H - b || o.b <= H - b - h) continue
        half = o.r <= W / 2 ? Math.min(half, W / 2 - o.r - G) : o.l >= W / 2 ? Math.min(half, o.l - W / 2 - G) : -1
      }
      if (half * 2 >= Math.min(w, need ? 260 : w)) { w = Math.min(w, half * 2); break }
      const hit = corners.find((o) => meets(centred(w, h, H - b - h), o, 4))
      if (!hit) break
      b = H - hit.t + G
    }
    if (need) e.style.minWidth = Math.round(w) + 'px'
    e.style.bottom = Math.round(b) + 'px'
    if (visible(e)) floor = b + h + 8
  }
  // on a screen too small for all of it, what matters least gives way: the job panel, the
  // objective, a toast, the banner are left out for as long as they would sit on the subtitle,
  // the choices, the prompt, the corner blocks or what is kept above them
  const kept = boxes(['sub', 'choices', 'prompt', 'bl', 'br', 'radio', 'shint', 'tr', 'work', 'fsask'])
  for (const e of SQUEEZE()) {
    if (!visible(e)) continue
    const r = rectOf(e)
    if (kept.some((o) => meets(r, o, 2))) e.style.visibility = 'hidden'
    else kept.push(r)
  }
}
// `layout play|talk|cut` (harness): every panel that can be up at once in that kind of moment shown
// at once, with long text, to check the layout. `play`: a narration over play, with the prompt, a
// toast, the result banner, the objective under the job panel, the speedometer and the radio;
// `talk`: a conversation's line and its choices over the HUD; `cut`: a cut scene's line under its
// title, letterboxed, with SPACE SKIPS
function fillHud() {
  const m = lay.fill, set = (e, html) => { if (e.innerHTML !== html) e.innerHTML = html }
  const show = (e, on, how = 'block') => { e.style.display = on ? how : 'none' }
  st.root.style.display = 'block'
  st.root.classList.toggle('lb', m === 'cut')
  el.hud.classList.toggle('cine', m === 'cut')
  el.hud.classList.remove('told', 'faded')
  show(st.sub, true)
  st.sub.classList.toggle('narr', m === 'play')
  set(st.sub, `<b>${m === 'play' ? '' : 'Skin and Bone Mallone'}</b><span>You could've been working for me, you know. Nice car. Nice house. Instead of a <span class="rom">varder<small>(wagon)</small></span> on a field.</span>`)
  st.sub.firstElementChild.style.display = m === 'play' ? 'none' : 'block'
  show(st.choices, m === 'talk')
  set(st.choices, "<li><kbd>1</kbd>Yes, all right. I'll do it</li><li><kbd>2</kbd>Not for you, Garbo</li><li><kbd>3</kbd>Say nothing</li>")
  show(el.prompt, m === 'play')
  set(el.prompt, '<kbd data-pad="X">F</kbd>Enter vehicle')
  el.toast.style.opacity = m === 'cut' ? 0 : 1
  set(el.toast, 'A NEW WORD: KÓRAMÉNGRO, FIGHTER, BOXER')
  show(el.banner, m === 'play')
  set(el.banner, '<h2>KUSHTI  +£140</h2><p>On time · not a scratch on it · the regulars noticed</p>')
  show(st.obj, m !== 'cut')
  set(st.obj, "Mallone's van, at the bays. Run for it: out over Beckfoot Bridge and up the moor road")
  // (the result banner comes up as a job ends: the job panel has gone)
  show(el.job, m === 'talk')
  show(el.br, m === 'play')
  // his watch and the days' hint under the money in play; neither in a conversation (as the game has it)
  for (const [e, k, t] of [[el.clock, 'clock', '01:40'], [el.dayhint, 'dayhint', 'Get some sleep at the varder']]) { if (e) { e.textContent = m === 'play' ? t : ''; last[k] = undefined } }
  $('radio').classList.toggle('on', m === 'play')
  set($('radio'), '<b>The Boot That Kicks In Your Face</b><span>96.4 SKEL FM</span>')
  st.hint.textContent = m === 'cut' ? 'SPACE SKIPS' : ''
  show(st.title, m === 'cut')
  set(st.title, '<h1>CHORE-A-GRY</h1><p>SKELBY, 1998</p>')
  setText(el.jobTitle, 'jt', 'SUPPERS')
  setText(el.jobText, 'jx', 'Suppers to the doors before they go cold')
  setText(el.district, 'district', 'Whinney Garth Estate')
}
// `hud_overlap` (harness snapshot): the pairs of HUD boxes that sit on each other now, or "none"
const LAYOUT_IDS = ['sub', 'choices', 'prompt', 'toast', 'banner', 'search', 'sobj', 'job', 'work', 'bl', 'br', 'radio', 'tr', 'shint', 'sbook', 'stitle']
function hudOverlap() {
  const b = LAYOUT_IDS.map((id) => [id, $(id)]).filter(([, e]) => visible(e)).map(([id, e]) => [id, rectOf(e)])
  const out = []
  for (let i = 0; i < b.length; i++) for (let k = i + 1; k < b.length; k++) if (meets(b[i][1], b[k][1], -2)) out.push(b[i][0] + '/' + b[k][0])
  return out.length ? out.join(',') : 'none'
}
;(function layoutLoop() { try { layoutHud() } catch (e) { /* not drawn yet */ } requestAnimationFrame(layoutLoop) })()

// Recorded takes (voice/takes, listed in voice/manifest.json by the story pipeline) and the
// author's music (assets/music, served as music/). Only what the manifest lists is asked for.
const media = {
  manifest: { takes: {}, music: [] },
  cur: null, curTake: '', track: null, cue: '',
  async init() { try { const r = await fetch('voice/manifest.json'); if (r.ok) this.manifest = await r.json() } catch (e) { /* no manifest: subtitles only */ } },
  voice(take) {
    const f = this.manifest.takes && this.manifest.takes[take]
    if (this.cur) { this.cur.pause(); this.cur = null }
    if (!f) return
    const a = new Audio('voice/takes/' + encodeURIComponent(f))
    // the game holds the subtitle up as long as the take lasts
    a.addEventListener('loadedmetadata', () => { if (isFinite(a.duration)) test.cmds.push(`story linedur ${take} ${a.duration.toFixed(2)}`) })
    if (this.track) this.track.volume = 0.18
    a.addEventListener('ended', () => { if (this.track) this.track.volume = 0.5 })
    a.play().catch(() => {})
    this.cur = a
    this.curTake = take
  },
  // where the page is in take `take` (seconds), or -1 when that take is not playing: the
  // speaker's mouth follows the take's track (compiled into the game) by this clock
  pos(take) {
    const a = this.cur
    return a && this.curTake === take && !a.paused && !a.ended && a.readyState > 2 ? a.currentTime : -1
  },
  music(file) {
    this.cue = file || ''
    if (this.track) { const t = this.track; this.track = null; let v = t.volume; const iv = setInterval(() => { v -= 0.05; if (v <= 0) { t.pause(); clearInterval(iv) } else t.volume = v }, 80) }
    if (!file || !(this.manifest.music || []).includes(file)) return
    const a = new Audio('music/' + file.split('/').map(encodeURIComponent).join('/'))
    a.volume = 0.5
    a.play().catch(() => {})
    this.track = a
  },
  // a take is playing now (`cur` is the last one asked for, kept when it ends)
  speaking() { const a = this.cur; return !!a && !a.paused && !a.ended },
  // for the harness's snapshot: the score cue the game last asked for ('' once it is stopped,
  // whether or not this machine has the file) and whether a track is playing
  state() { return { score_cue: this.cue, score_on: !!this.cue, score_playing: !!this.track && !this.track.paused } },
}
media.init()

// ---------------------------------------------------------------- the car radio
// One station, Skel FM, playing the author's own tracks (assets/music, served as music/; the
// game names the files: story/music.txt). It is broadcast: what is on is decided by the clock,
// not by when you got in, so getting out of one motor and into another finds the same track
// further on. Heard in anything with an engine (never on the horse and trap) and, muffled and
// quiet, from the open door of a pub. R turns it off and on, N goes on to the next track (the
// whole broadcast moves on). The ident is words on the screen only. Files that are not there are
// left out; with none of them there is no radio and nothing is said about it.
const RADIO = { name: 'SKEL FM', freq: '96.4', line: 'the sound of the Skel coast', gap: 5, car: 0.5, pub: 0.2 }
const radio = {
  files: [], list: [], ready: false, probing: false, tone: false,
  on: true, skip: 0, motor: false, near: 0, duck: false, staged: false, quiet: false,
  a: null, node: null, cur: -1, vol: 0, last: 0, osc: null, seek: false,
  shownTrack: -1, hud: '', hudT: 0, was: 0,
  // the game's list of files (story/music.txt), in the order they are written there
  setFiles(files) { this.files = Array.isArray(files) ? files : [] },
  title(file) { return file.split('/').pop().replace(/\.[a-z0-9]+$/i, '').replace(/^\d+\s+/, '') },
  // Finds out which files are there and how long each is; the running order is shuffled by the
  // day. `music/index.json` (the harness's server makes one; a host may keep one) says which
  // files exist, so that nothing missing is asked for; without it each file is tried. Only the
  // tail of a file is fetched, where an Ogg stream says how long it is; a server that cannot
  // send a part sends the lot, which is then kept and played from memory (so it can be joined
  // part-way through).
  async probe() {
    if (this.probing || this.tone) return
    this.probing = true
    let files = this.files
    try { const r = await fetch('music/index.json'); if (r.ok) { const have = await r.json(); files = files.filter((f) => have.includes(f)) } } catch (e) { /* no index: try them all */ }
    const found = (await Promise.all(files.map(async (file, k) => {
      const url = 'music/' + file.split('/').map(encodeURIComponent).join('/')
      try {
        const r = await fetch(url, { headers: { Range: 'bytes=-65536' } })
        if (!r.ok) return null
        const buf = new Uint8Array(await r.arrayBuffer())
        const tr = { k, url, title: this.title(file), dur: this.oggSeconds(buf) || 210 }
        if (r.status === 200) tr.url = URL.createObjectURL(new Blob([buf], { type: 'audio/ogg' }))
        return tr
      } catch (e) { return null }
    }))).filter(Boolean)
    let h = (Math.floor(Date.now() / 86400000) * 2654435761) >>> 0
    for (let i = found.length - 1; i > 0; i--) { h = (Math.imul(h ^ (h >>> 15), 2246822519) + 3266489917) >>> 0; const j = h % (i + 1); [found[i], found[j]] = [found[j], found[i]] }
    if (this.tone) return
    this.list = found; this.ready = true
  },
  // the length of an Ogg Opus stream from its last page (48000 positions a second)
  oggSeconds(b) {
    for (let i = b.length - 27; i >= 0; i--) {
      if (b[i] === 79 && b[i + 1] === 103 && b[i + 2] === 103 && b[i + 3] === 83) {
        let g = 0
        for (let k = 7; k >= 0; k--) g = g * 256 + b[i + 6 + k]
        return g > 0 && g < 48000 * 7200 ? g / 48000 : 0
      }
    }
    return 0
  },
  // for tests on a machine without the music: three tones stand in for tracks
  useTone(secs) {
    this.tone = true; this.probing = true; this.ready = true; this.cur = -1; this.skip = -Date.now() / 1000
    this.list = ['Test Tone One', 'Test Tone Two', 'Test Tone Three'].map((title, k) => ({ k, url: '', title, dur: Number(secs) || 8, hz: 330 + k * 110 }))
  },
  // what the station is playing this second: the track and how far into it (pos < 0: between tracks)
  now() {
    const n = this.list.length
    if (!n) return null
    const total = this.list.reduce((s, t) => s + t.dur + RADIO.gap, 0)
    let t = (((Date.now() / 1000 + this.skip) % total) + total) % total
    for (let i = 0; i < n; i++) {
      const d = this.list[i].dur
      if (t < d + RADIO.gap) return { i, pos: t < d ? t : -1, left: d + RADIO.gap - t }
      t -= d + RADIO.gap
    }
    return null
  },
  next() { const w = this.now(); if (w) { this.skip += w.left; this.shownTrack = -1; this.hudT = Math.min(this.hudT, 0.01) } },
  toggle() { this.on = !this.on; this.show(this.on ? `${RADIO.freq} ${RADIO.name}` : 'RADIO OFF', this.on ? RADIO.line : '', 2.5); if (this.on) this.shownTrack = -1 },
  show(a, b, secs) {
    const e = $('radio'); if (!e || this.quiet) return
    e.firstElementChild.textContent = a; e.lastElementChild.textContent = b
    e.classList.add('on'); this.hud = b ? a + ' | ' + b : a; this.hudT = secs
  },
  hide() { const e = $('radio'); if (e) e.classList.remove('on'); this.hud = ''; this.hudT = 0 },
  out() {
    if (this.node || !sfx.ctx || !this.a) return this.node
    try {
      const c = sfx.ctx, src = c.createMediaElementSource(this.a)
      const lp = c.createBiquadFilter(); lp.type = 'lowpass'; lp.frequency.value = 9000
      const g = c.createGain(); g.gain.value = 0
      src.connect(lp); lp.connect(g); g.connect(c.destination)
      this.node = { lp, g }; this.a.volume = 1
    } catch (e) { this.node = null }
    return this.node
  },
  silence() {
    if (this.a && !this.a.paused) this.a.pause()
    if (this.osc) { try { this.osc.stop() } catch (e) { /* already stopped */ } this.osc = null }
  },
  // every frame, from the game: in a motor? how near an open pub door (0..1)?
  frame(motor, near) {
    const t = performance.now() / 1000, dt = Math.min(0.2, Math.max(0, t - this.last)); this.last = t
    this.motor = motor > 0; this.near = near
    if (!this.probing && input.started) this.probe()
    if (this.hudT > 0) { this.hudT -= dt; if (this.hudT <= 0) this.hide() }
    const w = this.ready ? this.now() : null
    // while the story has the floor (a cut, a conversation, narration: `staged`) or its score is
    // on, the radio is silent and its caption stays down; as play comes back it fades up again,
    // with the ident in a motor
    const storyMusic = media.track && !media.track.paused
    this.quiet = this.staged || !!storyMusic
    if (this.quiet && this.hud) this.hide()
    const heard = !w || this.quiet ? 0 : this.motor && this.on ? 1 : !this.motor && near > 0.02 ? 2 : 0
    // getting into a motor: the ident, then what is on
    if (heard === 1 && this.was !== 1) { this.show(`${RADIO.freq} ${RADIO.name}`, RADIO.line, 3.5); this.shownTrack = -1 }
    if (heard === 1 && w.pos >= 0 && this.shownTrack !== w.i && this.hudT <= 0) { this.shownTrack = w.i; this.show(this.list[w.i].title, `${RADIO.freq} ${RADIO.name}`, 6) }
    if (heard !== 1 && this.was === 1 && this.on) this.hide()
    this.was = heard
    // under a voice take or a line it drops (`duck`); under the story or its music it is off (`quiet`, above)
    const target = !heard || w.pos < 0 ? 0 : (heard === 1 ? RADIO.car : RADIO.pub * near) * (this.duck || media.speaking() ? 0.3 : 1)
    this.vol += (target - this.vol) * Math.min(1, dt * 5)
    if (Math.abs(target - this.vol) < 0.002) this.vol = target
    if (!heard || w.pos < 0) { if (this.vol <= 0.004) { this.silence(); this.cur = -1 } }
    else if (this.tone) {
      if (sfx.ctx && (!this.osc || this.cur !== w.i)) {
        this.silence()
        const c = sfx.ctx, o = c.createOscillator(), g = c.createGain()
        o.type = 'triangle'; o.frequency.value = this.list[w.i].hz; g.gain.value = 0
        o.connect(g); g.connect(c.destination); o.start(); this.osc = o; this.oscG = g
      }
      this.cur = w.i
      if (this.osc) this.oscG.gain.setTargetAtTime(this.vol * 0.2, sfx.ctx.currentTime, 0.05)
    } else {
      if (!this.a) { this.a = new Audio(); this.a.preload = 'auto' }
      const a = this.a, tr = this.list[w.i]
      if (this.cur !== w.i) { this.cur = w.i; a.src = tr.url; this.seek = true }
      if (a.readyState >= 1 && (this.seek || Math.abs(a.currentTime - w.pos) > 2.5)) { try { a.currentTime = Math.min(w.pos, Math.max(0, (isFinite(a.duration) ? a.duration : tr.dur) - 0.5)) } catch (e) { /* not seekable yet */ } this.seek = false }
      if (a.paused && a.readyState >= 1 && !this.seek) a.play().catch(() => {})
      const n = this.out()
      if (n) { n.g.gain.setTargetAtTime(this.vol, sfx.ctx.currentTime, 0.05); n.lp.frequency.setTargetAtTime(heard === 2 ? 650 : 9000, sfx.ctx.currentTime, 0.2) } else a.volume = Math.max(0, Math.min(1, this.vol))
    }
  },
  // for the harness's snapshot
  state() {
    const w = this.ready ? this.now() : null
    return {
      radio_ready: this.ready, radio_tracks: this.list.length, radio_on: this.on, radio_heard: this.was,
      radio_track: w && w.pos >= 0 ? this.list[w.i].title : '',
      radio_idx: w ? w.i : -1, radio_pos: w ? +w.pos.toFixed(1) : -1,
      radio_vol: +this.vol.toFixed(3), radio_hud: this.hud,
      radio_duck: this.duck || media.speaking(), radio_quiet: this.quiet,
      radio_caption: !!$('radio') && $('radio').classList.contains('on'),
      radio_playing: this.tone ? this.was > 0 && !!w && w.pos >= 0 : !!this.a && !this.a.paused
    }
  },
}
addEventListener('keydown', (e) => {
  if (e.repeat || !input.started || !radio.motor || !radio.ready || !radio.list.length) return
  if (e.code === 'KeyR') radio.toggle()
  else if (e.code === 'KeyN' && radio.on) radio.next()
}, true)

// ---------------------------------------------------------------- the busker
// The busker in the market place (core/src/busker.rs tells us every frame how loud he is from where
// the player stands, 0..1, and his side in the camera's view, -1..1). What he plays is the author's
// own recording, "Acoustic In Kitchen" (Will R. Simpson; assets/music/busker, CREDITS.md): one
// continuous set of about 33 minutes, looped, and joined where the day has got to (a start of its
// own each day, then running on with the clock, so walking away and back finds him further on and
// it is not always the same song). It is not one of the radio's tracks (story/music.txt). Quiet,
// fading in as he starts and out as he packs up, down under dialogue as the radio is.
// If the file is not there, a stand-in is made here once: eight bars of a strummed guitar at 96 to
// the minute (G, E minor, C, D, twice), each string a plucked string (Karplus-Strong: a burst of
// noise round a delay line one period long, averaged as it goes round), through a soft body.
const BUSKER = { bpm: 96, gain: 0.32, file: 'music/busker/acoustic-in-kitchen.opus', fade: 1.2 }
const busker = {
  buf: null, src: null, out: null, pan: null, vol: 0, want: 0, idle: 0, last: 0, rec: null, missing: false,
  // where in the set he is now: a start of the day's own, then on with the clock
  at(dur) {
    const day = Math.floor(Date.now() / 86400000)
    const start = ((Math.imul(day, 2654435761) >>> 0) % 100000) / 100000 * dur
    return (start + Date.now() / 1000) % dur
  },
  // the loop, as a buffer: about 20 seconds
  make(c) {
    const sr = c.sampleRate, beat = 60 / BUSKER.bpm, bar = beat * 4, bars = 8
    const len = Math.ceil(bar * bars * sr), out = new Float32Array(len)
    const midi = (n) => 440 * Math.pow(2, (n - 69) / 12)
    const CH = { G: [43, 47, 50, 55, 59, 67], Em: [40, 47, 52, 55, 59, 64], C: [48, 52, 55, 60, 64], D: [50, 57, 62, 66] }
    const seq = ['G', 'Em', 'C', 'D', 'G', 'Em', 'C', 'D']
    // (eighths of the bar, down or up, how hard)
    const pattern = [[0, 1, 1.0], [2, 1, 0.75], [3, -1, 0.5], [5, -1, 0.55], [6, 1, 0.7], [7, -1, 0.45]]
    let seed = 12345
    const rnd = () => { seed = (Math.imul(seed, 1103515245) + 12345) >>> 0; return seed / 4294967296 * 2 - 1 }
    const pluck = (t0, f, amp, dur) => {
      const n = Math.max(2, Math.round(sr / f)), ring = new Float32Array(n)
      // a pick's noise, softened (a thumb, not a plectrum)
      let p = 0
      for (let i = 0; i < n; i++) { p = p * 0.55 + rnd() * 0.45; ring[i] = p }
      const s0 = Math.floor(t0 * sr), m = Math.min(len - s0, Math.floor(dur * sr))
      const loss = 0.4991 - Math.min(0.0012, f / 600000)
      let k = 0, prev = ring[n - 1]
      for (let i = 0; i < m; i++) {
        const y = ring[k]
        const next = loss * (y + prev)
        prev = y; ring[k] = next; k = (k + 1) % n
        // let go of at the end of its time, as the next strum stops it
        const env = i > m - 400 ? (m - i) / 400 : 1
        out[s0 + i] += y * amp * env
      }
    }
    for (let b = 0; b < bars; b++) {
      const notes = CH[seq[b]]
      for (let s = 0; s < pattern.length; s++) {
        const [e, dir, hard] = pattern[s]
        const t = b * bar + e * beat / 2
        const tNext = s + 1 < pattern.length ? b * bar + pattern[s + 1][0] * beat / 2 : (b + 1) * bar
        const dur = tNext - t + 0.05
        // a down strum from the bass up, an up strum on the top strings only, a hair apart
        const strings = dir > 0 ? notes : notes.slice(-3).reverse()
        strings.forEach((n, i) => pluck(t + i * 0.011 + Math.abs(rnd()) * 0.004, midi(n), hard * (dir > 0 && i === 0 && e === 0 ? 0.42 : 0.24), dur))
      }
    }
    // fade the ends into each other so the loop does not click
    const fade = Math.floor(0.02 * sr)
    for (let i = 0; i < fade; i++) { const k = i / fade; out[i] *= k; out[len - 1 - i] *= k }
    let peak = 0
    for (let i = 0; i < len; i++) peak = Math.max(peak, Math.abs(out[i]))
    const buf = c.createBuffer(1, len, sr), d = buf.getChannelData(0)
    for (let i = 0; i < len; i++) d[i] = out[i] / (peak || 1) * 0.9
    return buf
  },
  start() {
    // (the harness never clicks to play: its page makes the sound graph, silent, for the snapshot)
    if (!sfx.ctx && TEST) sfx.init()
    const c = sfx.ctx
    if (!c || this.src) return
    if (!this.out) {
      // panned to where he is; the stand-in through a soft lift round 110 Hz (the guitar's body)
      // with the top rolled off
      this.pan = c.createStereoPanner ? c.createStereoPanner() : null
      this.out = c.createGain(); this.out.gain.value = 0
      if (this.pan) this.pan.connect(this.out)
      this.out.connect(sfx.master)
      this.in = this.pan || this.out
      const body = c.createBiquadFilter(); body.type = 'peaking'; body.frequency.value = 110; body.Q.value = 1.2; body.gain.value = 4
      const lp = c.createBiquadFilter(); lp.type = 'lowpass'; lp.frequency.value = 4200
      body.connect(lp); lp.connect(this.in)
      this.body = body
    }
    if (BUSKER.file && !this.missing) {
      if (!this.rec) {
        const a = (this.rec = new Audio(BUSKER.file)); a.loop = true; a.preload = 'auto'
        a.addEventListener('error', () => { this.missing = true; if (this.src === a) this.src = null })
        a.addEventListener('loadedmetadata', () => { try { a.currentTime = this.at(a.duration) } catch (e) { /* not seekable yet */ } })
        try { c.createMediaElementSource(a).connect(this.in) } catch (e) { this.missing = true; return }
      } else if (isFinite(this.rec.duration) && this.rec.duration > 0) {
        // back after a while: where the set has got to
        try { this.rec.currentTime = this.at(this.rec.duration) } catch (e) { /* not seekable */ }
      }
      this.rec.play().catch(() => {}); this.src = this.rec; return
    }
    if (!this.buf) this.buf = this.make(c)
    const s = c.createBufferSource(); s.buffer = this.buf; s.loop = true
    s.connect(this.body)
    s.start(0, this.at(this.buf.duration))
    this.src = s
  },
  stop() {
    if (!this.src) return
    if (this.src === this.rec) this.rec.pause(); else try { this.src.stop() } catch (e) { /* stopped */ }
    this.src = null
  },
  // every frame, from the game
  frame(vol, pan) {
    const t = performance.now() / 1000, dt = Math.min(0.2, Math.max(0, t - this.last)); this.last = t
    // under a line of dialogue or the story's music, as the radio
    const talk = radio.duck || !!media.cur || (media.track && !media.track.paused)
    this.want = vol > 0 ? vol * BUSKER.gain * (talk ? 0.3 : 1) : 0
    // (a fade of BUSKER.fade seconds in as he starts, and out as he packs up or is left behind)
    const step = BUSKER.gain / BUSKER.fade * dt
    this.vol += Math.max(-step, Math.min(step, this.want - this.vol))
    if (this.want > 0) { this.idle = 0; this.start() } else if ((this.idle += dt) > 3 && this.vol < 0.001) this.stop()
    if (this.out && sfx.ctx) {
      this.out.gain.setTargetAtTime(this.vol, sfx.ctx.currentTime, 0.05)
      if (this.pan) this.pan.pan.setTargetAtTime(Math.max(-1, Math.min(1, pan * 0.8)), sfx.ctx.currentTime, 0.1)
    }
  },
  // for the harness's snapshot: the level the page plays him at (after the ducking), whether he is
  // playing, and whether it is the recording (not the stand-in)
  state() { return { busker_gain: +this.vol.toFixed(3), busker_playing: !!this.src, busker_rec: !!this.src && this.src === this.rec } },
}

// ---------------------------------------------------------------- the match in the beer garden
// The outdoor screen in a pub's beer garden (core/src/garden.rs tells us every frame how loud it is
// from where the player stands, 0..1, its side in the camera's view, -1..1, a number that goes up
// with every goal and the seconds since the last). Made here, no recording: the crowd at the ground,
// a wash of noise through a low band that swells and settles on its own; the commentary, a voice's
// worth of noise through two moving formants, in phrases with pauses, words not made out; and a
// cheer when a goal goes in, the crowd's noise up and bright for three seconds. Quiet, under the
// busker's level, and down under dialogue as the radio and the busker are.
const GARDEN = { gain: 0.16, fade: 1.0 }
const garden = {
  out: null, pan: null, crowd: null, voice: null, f1: null, f2: null, cheer: null, vol: 0, want: 0, last: 0, goals: -1, idle: 0, on: false,
  start() {
    if (!sfx.ctx && TEST) sfx.init()
    const c = sfx.ctx
    if (!c || this.on || !sfx.noise) return
    if (!this.out) {
      this.pan = c.createStereoPanner ? c.createStereoPanner() : null
      this.out = c.createGain(); this.out.gain.value = 0
      if (this.pan) { this.pan.connect(this.out) }
      this.out.connect(sfx.master)
      const into = this.pan || this.out
      const loop = () => { const n = c.createBufferSource(); n.buffer = sfx.noise; n.loop = true; n.start(); return n }
      // the crowd: low and wide, its level wandering
      const cb = c.createBiquadFilter(); cb.type = 'bandpass'; cb.frequency.value = 520; cb.Q.value = 0.5
      const lp = c.createBiquadFilter(); lp.type = 'lowpass'; lp.frequency.value = 1400
      this.crowd = c.createGain(); this.crowd.gain.value = 0.5
      loop().connect(cb); cb.connect(lp); lp.connect(this.crowd); this.crowd.connect(into)
      // the commentator: two formants that move, gated into phrases
      this.f1 = c.createBiquadFilter(); this.f1.type = 'bandpass'; this.f1.frequency.value = 600; this.f1.Q.value = 6
      this.f2 = c.createBiquadFilter(); this.f2.type = 'bandpass'; this.f2.frequency.value = 1500; this.f2.Q.value = 8
      this.voice = c.createGain(); this.voice.gain.value = 0
      const v = loop(); v.connect(this.f1); v.connect(this.f2); this.f1.connect(this.voice); this.f2.connect(this.voice)
      const tin = c.createBiquadFilter(); tin.type = 'highpass'; tin.frequency.value = 300
      this.voice.connect(tin); tin.connect(into)
      // the cheer: the crowd, brighter and much louder, for a moment
      const ch = c.createBiquadFilter(); ch.type = 'bandpass'; ch.frequency.value = 900; ch.Q.value = 0.4
      this.cheer = c.createGain(); this.cheer.gain.value = 0
      loop().connect(ch); ch.connect(this.cheer); this.cheer.connect(into)
    }
    this.on = true
  },
  // every frame, from the game
  frame(vol, pan, goals, since) {
    const t = performance.now() / 1000, dt = Math.min(0.2, Math.max(0, t - this.last)); this.last = t
    const talk = radio.duck || !!media.cur || (media.track && !media.track.paused)
    this.want = vol > 0 ? vol * GARDEN.gain * (talk ? 0.3 : 1) : 0
    const step = GARDEN.gain / GARDEN.fade * dt
    this.vol += Math.max(-step, Math.min(step, this.want - this.vol))
    if (this.want > 0) { this.idle = 0; this.start() } else this.idle += dt
    const c = sfx.ctx
    if (!this.out || !c) { this.goals = goals; return }
    const now = c.currentTime
    this.out.gain.setTargetAtTime(this.vol, now, 0.05)
    if (this.pan) this.pan.pan.setTargetAtTime(Math.max(-1, Math.min(1, pan * 0.8)), now, 0.1)
    // the crowd's own swell, the commentator's phrases (about three seconds of words, a pause)
    this.crowd.gain.setTargetAtTime(0.4 + 0.15 * Math.sin(t * 0.37) + 0.1 * Math.sin(t * 1.3), now, 0.3)
    const phrase = (t * 0.31) % 1 < 0.72
    const syl = 0.5 + 0.5 * Math.sin(t * 2 * Math.PI * 4.3 + Math.sin(t * 1.7) * 2)
    this.voice.gain.setTargetAtTime(phrase ? 0.9 * syl : 0, now, 0.03)
    this.f1.frequency.setTargetAtTime(500 + 250 * Math.sin(t * 5.1), now, 0.05)
    this.f2.frequency.setTargetAtTime(1300 + 500 * Math.sin(t * 3.7 + 1), now, 0.05)
    // a goal just gone in: the cheer, up fast and dying away
    if (this.goals >= 0 && goals > this.goals && since < 2) {
      this.cheer.gain.cancelScheduledValues(now)
      this.cheer.gain.setValueAtTime(0, now)
      this.cheer.gain.linearRampToValueAtTime(2.2, now + 0.4)
      this.cheer.gain.setTargetAtTime(0, now + 1.6, 0.8)
    }
    this.goals = goals
  },
  state() { return { garden_gain: +this.vol.toFixed(3), garden_playing: this.on && this.vol > 0.0005 } },
}

// ---------------------------------------------------------------- the soft clocks
// The dead oak in the pines with the watches gone soft over it (core/src/clocks.rs tells us every
// frame near it how loud the ticking is from here, 0..1, from which side of the camera, -1..1, how
// many ticks there have been, and how far the world's other sounds have gone down, 0..1). A tick
// each time the count goes up (the hands step with it; the core's tick limps, so this does), a
// tick and a tock pitched apart, small and dry: a short ring of noise through a tight band and a
// faint knock under it.
const clocks = {
  last: -1, vol: 0, hush: 0, tock: false, played: 0,
  frame(vol, pan, tick, hush) {
    this.vol = vol; this.hush = hush; sfx.hush = hush
    if (tick !== this.last) {
      if (this.last >= 0 && tick > this.last && vol > 0.01) this.tick(vol, pan)
      this.last = tick
    }
  },
  tick(v, pan) {
    if (!sfx.ctx && TEST) sfx.init()
    const c = sfx.ctx
    if (!c || !sfx.noise) return
    const p = c.createStereoPanner(); p.pan.value = Math.max(-1, Math.min(1, pan)); p.connect(sfx.master)
    sfx.dest = p
    try {
      const f = (this.tock = !this.tock) ? 2700 : 3500
      sfx.burst(0.016, f, 0.3 * v, 'bandpass', 7)
      sfx.tone(f * 0.31, f * 0.27, 0.025, 0.05 * v, 'triangle')
    } finally { sfx.dest = null }
    this.played++
  },
  state() { return { clocks_gain: +this.vol.toFixed(3), clocks_hush: +this.hush.toFixed(3), clocks_played: this.played } },
}

// ---------------------------------------------------------------- the frame-time overlay
// Off by default; `?perf=1` puts it up from the start, the key left of 1 (` or §) puts it up and
// takes it down, with Shift it starts the counts again (harness/tasks/performance/, PF5). It
// shows the frame rate now (the last half second), the mean and the 1% low since the counts
// started, the worst frame of the last 10 s, the last 300 frame times (lines at 33 and 50 ms),
// how many frames took over 50 and over 100 ms, and what the last of those was doing where the
// game can say: while it is up the core tells it of each frame (`hw.perf`, `perf 1`:
// core/src/app/perf.rs) its own time, the map tiles built and whether the far map was rebuilt,
// and it counts what is written to the GPU and the buffers made there. Frames are timed from
// requestAnimationFrame, as the player sees them. Down, it has no loop, no element and no wrappers.
const perf = {
  on: false, el: null, g: null, txt: null, raf: 0, prev: 0, shownAt: 0,
  // the last 300 frame times (a ring); every frame since the counts started, in 1 ms bins (the
  // last for a second and over); the frames of the last 10 s as [when, ms]
  ring: new Float32Array(300), ri: 0, hist: new Uint32Array(1001), frames: 0, total: 0, over50: 0, over100: 0, recent: [],
  // what the game said of each frame (`hw.perf`), with the GPU work that followed it
  // and the hitches since the counts started (the last 500), for a runner (`hwTest.perfLog`)
  said: [], hitch: null, log: [], origGpu: null,
  stats() {
    if (!this.on || !this.frames) return null
    let want = Math.max(1, Math.floor(this.frames / 100)), n = 0, sum = 0
    for (let i = 1000; i >= 0 && n < want; i--) { const k = Math.min(this.hist[i], want - n); n += k; sum += k * (i + 0.5) }
    return {
      frames: this.frames, mean: Math.round((1000 * this.frames) / this.total),
      low: n ? Math.round((1000 * n) / sum) : 0,
      worst10: Math.round(this.recent.reduce((a, [, ms]) => Math.max(a, ms), 0)),
      over50: this.over50, over100: this.over100,
      hitches: this.log.slice(-3).map((h) => `${Math.round(h.ms)} ms ${h.why}`)
    }
  },
  reset() { this.ring.fill(0); this.hist.fill(0); this.frames = 0; this.total = 0; this.over50 = 0; this.over100 = 0; this.recent = []; this.hitch = null; this.log = []; this.prev = 0 },
  show(on) {
    if (on === this.on) return
    this.on = on
    test.cmds.push(on ? 'perf 1' : 'perf 0')
    if (on) {
      if (!this.el) {
        this.el = document.createElement('div'); this.el.id = 'perf'
        const c = document.createElement('canvas'); c.id = 'perfg'; this.txt = document.createElement('pre')
        this.el.append(this.txt, c); document.body.append(this.el)
        const k = Math.min(2, devicePixelRatio || 1); c.width = 300 * k; c.height = 64 * k
        this.g = c.getContext('2d'); this.g.scale(k, k)
      }
      this.el.style.display = 'block'
      this.gpu(true)
      this.reset()
      this.raf = requestAnimationFrame((t) => this.tick(t))
    } else {
      cancelAnimationFrame(this.raf)
      this.gpu(false)
      this.said = []
      if (this.el) this.el.style.display = 'none'
    }
  },
  // counts bytes written to the GPU and buffers made there into the frame the game last told of
  // (Bevy uploads after the game's frame, in the same callback); put back as they were when down
  gpu(on) {
    if (!('gpu' in navigator) || !window.GPUQueue) return
    const Q = GPUQueue.prototype, D = GPUDevice.prototype
    if (!on) { if (this.origGpu) { [Q.writeBuffer, Q.writeTexture, D.createBuffer] = this.origGpu; this.origGpu = null } return }
    if (this.origGpu) return
    const [wb, wt, cb] = (this.origGpu = [Q.writeBuffer, Q.writeTexture, D.createBuffer])
    const add = (k, n) => { const s = this.said[this.said.length - 1]; if (s) s[k] += n }
    const len = (x) => (x && (x.byteLength ?? x.length)) || 0
    Q.writeBuffer = function (b, off, data, dOff, size) { add('up', size !== undefined ? size * (data.BYTES_PER_ELEMENT || 1) : len(data) - (dOff || 0) * (data.BYTES_PER_ELEMENT || 1)); return wb.apply(this, arguments) }
    Q.writeTexture = function (dst, data) { add('up', len(data)); return wt.apply(this, arguments) }
    D.createBuffer = function (d) { add('made', (d && d.size) || 0); return cb.apply(this, arguments) }
  },
  // the game's frame (`hw.perf`)
  told(step, pose, tiles, far) { if (this.on) { this.said.push({ at: performance.now(), step, pose, tiles, far, up: 0, made: 0 }); if (this.said.length > 120) this.said.shift() } },
  // what the frame from `t0` to `t1` was doing, from what the game said in it
  cause(ms, t0, t1) {
    const s = { step: 0, pose: 0, tiles: 0, far: false, up: 0, made: 0, n: 0 }
    for (const e of this.said) if (e.at >= t0 && e.at < t1) { s.n++; s.step += e.step; s.pose += e.pose; s.tiles += e.tiles; s.far ||= e.far; s.up += e.up; s.made += e.made }
    const MB = (b) => (b / 1048576).toFixed(b < 10485760 ? 1 : 0)
    const why = []
    if (s.far) why.push(`far-map chunks (posing ${Math.round(s.pose)} ms)`)
    if (s.tiles) why.push(`${s.tiles} tile${s.tiles > 1 ? 's' : ''} built (${Math.round(s.step)} ms)`)
    if (s.made >= 32 << 20) why.push(`new GPU buffers ${MB(s.made)} MB`)
    if (s.up >= 4 << 20) why.push(`GPU upload ${MB(s.up)} MB`)
    const core = s.step + s.pose
    if (!why.length) why.push(!s.n ? 'no game frame in it' : core > ms / 2 ? `the game's frame ${Math.round(core)} ms` : `outside the game (its frame ${Math.round(core)} ms): Bevy, the browser or the GPU`)
    return why.join(' + ')
  },
  tick(t) {
    this.raf = requestAnimationFrame((u) => this.tick(u))
    // a frame runs from one animation frame in which the game drew to the next: a browser that
    // calls these faster than it shows frames (the harness's uncapped one) has many between two
    // of the game's (while the game says nothing, as before it has started, every one counts)
    const last = this.said[this.said.length - 1]
    if (last && this.prev && last.at < this.prev && t - last.at < 1000) return
    const prev = this.prev
    this.prev = t
    // (not the first frame, nor a gap while the tab was hidden)
    if (!prev || t - prev > 5000) return
    const ms = t - prev
    this.ring[this.ri] = ms; this.ri = (this.ri + 1) % this.ring.length
    this.hist[Math.min(1000, Math.floor(ms))]++
    this.frames++; this.total += ms
    this.recent.push([t, ms])
    while (this.recent.length && this.recent[0][0] < t - 10000) this.recent.shift()
    if (ms > 50) {
      this.over50++
      if (ms > 100) this.over100++
      this.hitch = { ms, at: t, why: this.cause(ms, prev, t) }
      this.log.push(this.hitch); if (this.log.length > 500) this.log.shift()
    }
    while (this.said.length && this.said[0].at < t - 1000) this.said.shift()
    this.draw(t)
  },
  draw(t) {
    const g = this.g, W = 300, H = 64, top = 100
    const y = (ms) => H - (Math.min(ms, top) / top) * H
    g.clearRect(0, 0, W, H)
    g.fillStyle = 'rgba(0,0,0,.55)'; g.fillRect(0, 0, W, H)
    for (let i = 0; i < this.ring.length; i++) {
      const ms = this.ring[(this.ri + i) % this.ring.length]
      if (!ms) continue
      g.fillStyle = ms > 50 ? '#ff4d4d' : ms > 33.4 ? '#ffc94d' : '#7de08d'
      g.fillRect(i, y(ms), 1, H - y(ms))
    }
    for (const [ms, c] of [[33.3, 'rgba(255,201,77,.9)'], [50, 'rgba(255,77,77,.9)']]) { g.fillStyle = c; g.fillRect(0, Math.round(y(ms)), W, 1) }
    g.fillStyle = '#fff'; g.font = '9px ui-monospace,Menlo,monospace'; g.fillText('50', W - 13, y(50) - 2); g.fillText('33', W - 13, y(33.3) - 2)
    // the words four times a second
    if (t - this.shownAt < 250) return
    this.shownAt = t
    const now = this.recent.filter(([at]) => at > t - 500)
    const fpsNow = now.length ? (1000 * now.length) / now.reduce((a, [, ms]) => a + ms, 0) : 0
    const worst10 = this.recent.reduce((a, [, ms]) => Math.max(a, ms), 0)
    // the 1% low: the mean of the slowest 1% of frames since the counts started, as a frame rate
    let want = Math.max(1, Math.floor(this.frames / 100)), n = 0, sum = 0
    for (let i = 1000; i >= 0 && n < want; i--) { const k = Math.min(this.hist[i], want - n); n += k; sum += k * (i + 0.5) }
    const f = (x) => (x ? x.toFixed(0) : '-')
    const h = this.hitch
    this.txt.textContent = `fps ${f(fpsNow)}  mean ${f(this.frames ? (1000 * this.frames) / this.total : 0)}  1% low ${f(n ? (1000 * n) / sum : 0)}\n` +
      `worst in 10 s ${worst10.toFixed(0)} ms   >50 ms ${this.over50}  >100 ms ${this.over100}\n` +
      (h ? `last hitch ${h.ms.toFixed(0)} ms, ${((t - h.at) / 1000).toFixed(0)} s ago:\n${h.why}` : 'no hitch yet')
  },
}
addEventListener('keydown', (e) => {
  if ((e.code !== 'Backquote' && e.code !== 'IntlBackslash') || e.repeat) return
  e.preventDefault()
  if (e.shiftKey && perf.on) perf.reset()
  else perf.show(!perf.on)
}, true)
if (params.get('perf') === '1') perf.show(true)
// the dev menu (dev.js): its commands go through the harness's queue
// The "Hints" switch (first-ten.md FT2): the first-time hints of the controls on or off
// (core/src/firsts.rs), kept in the browser; `?hints=0` turns them off for the visit only.
const HINTS_KEY = 'chore-a-gry-hints'
const hints = (() => {
  let on = true
  try { on = localStorage.getItem(HINTS_KEY) !== 'off' } catch (e) { /* private mode: on */ }
  if (params.get('hints') === '0') on = false
  const b = $('hints'), draw = () => { if (b) b.textContent = 'Hints: ' + (on ? 'on' : 'off') }
  const tell = () => test.cmds.push(`firsts hints ${on ? 'on' : 'off'}`)
  if (b) b.addEventListener('click', (e) => {
    e.stopPropagation()
    on = !on
    try { localStorage.setItem(HINTS_KEY, on ? 'on' : 'off') } catch (e) { /* for this visit only */ }
    draw(); tell()
    telemetry.setting('hints', on ? 'off' : 'on', on ? 'on' : 'off')
  })
  draw()
  if (!on) tell()
  return { on: () => on }
})()
dev.attach({ cmd: (c) => test.cmds.push(c), perf: (on) => perf.show(on), perfOn: () => !!perf.on, started: () => input.started, byPad: () => gp.byPad(), toast: (t) => window.hw.toast(t) })

// ---------------------------------------------------------------- scripted input for automated checks
const t0 = performance.now()
let autoUsed = false
function autoKeys() {
  if (!AUTO) return 0
  const t = (performance.now() - t0) / 1000
  if (AUTO === 'drive') return t > 3 ? BITS.w | (Math.floor(t / 7) % 3 === 2 ? BITS.a : 0) : 0
  if (AUTO === 'walk') return BITS.w
  if (AUTO === 'rampage') return (Math.floor(t * 6) % 2 ? BITS.fire : 0) | (t > 12 ? BITS.w : 0)
  return 0
}
function autoPressed() {
  if (AUTO === 'drive' && !autoUsed && performance.now() - t0 > 2500 && window.__hwReady) { autoUsed = true; return BITS.f }
  if (AUTO === 'rampage') { const t = (performance.now() - t0) / 1000; const w = t > 12 ? BITS['4'] : BITS['2']; if (autoUsed !== w) { autoUsed = w; return w } }
  return 0
}
function autoMouse() { return AUTO === 'rampage' ? 1.2 : 0 }

// ---------------------------------------------------------------- the controller (gamepad.js)
gp.attach({ BITS, TEST, fixed: () => TEST && !REAL_STEP, started: () => input.started, sfxInit: () => sfx.init(), audio: () => sfx.ctx, hwTest: window.hwTest })
mobile.attach({ started: () => input.started, menuOpen: () => $('menu').style.display !== 'none', pause: showPause, clock: () => gameClock })

// ---------------------------------------------------------------- boot
// The game is the Bevy/WebGPU build in ./pkg-webgpu (the WebGL client is retired; ?client= is
// ignored). It downloads its models and textures before play can start and reports how far it
// has got through hw.loading(0..1). A browser without WebGPU cannot run it and is told so.
const CLIENT = 'webgpu'
window.__hwClient = CLIENT
let loaded
const whenLoaded = new Promise((resolve) => { loaded = resolve })
window.hw.loading = (p) => {
  telemetry.progress(p)
  if (p < 0) { $('go').classList.remove('loading'); $('go').textContent = 'FAILED TO LOAD'; return }
  $('go').textContent = 'LOADING\u2026 ' + Math.round(Math.min(1, p) * 100) + '%'
  $('go').style.setProperty('--load', Math.round(Math.min(1, p) * 100) + '%')
  if (p >= 1) loaded()
}
// winit leaves the wasm entry point by throwing; that is not a failure
const notAnError = (e) => String(e && e.message || e).includes('Using exceptions for control flow')
const NO_WEBGPU = 'THIS BROWSER HAS NO WEBGPU'
// first whether this browser can run it at all (beta.js: WebGPU, an adapter, what the game
// needs of it); if not, a page that says so in place of the big download
// (the stats, if on, count the visit now and time each step: telemetry.js)
telemetry.begin({ hasSave: () => beta.hasSave(SAVE_KEY), menuOpen: () => $('menu').style.display !== 'none', input: () => inputNow() })
const moduleGame = beta.preflight()
  .then((no) => { telemetry.mark('pre'); telemetry.gpuChecked(no); if (no) { beta.unsupported(no); throw new Error(NO_WEBGPU) } return import('./pkg-webgpu/chore_client.js') })
  .then(async ({ default: init, boot, main, set_quality }) => {
      telemetry.mark('mod')
      const wasm = await init()
      telemetry.mark('wasm', wasm)
      // (before boot: the preset the game starts on)
      quality.attach(set_quality)
      $('go').classList.add('loading')
      window.hw.loading(0)
      try { boot() } catch (e) { if (!notAnError(e)) throw e }
      await whenLoaded
      telemetry.mark('assets')
      $('go').classList.remove('loading')
      return main
    })
// (with a save the title says CONTINUE, and what the save is, with "New game" beside it: beta.js)
moduleGame.then(() => { $('go').textContent = !input.started && beta.hasSave(SAVE_KEY) ? 'CONTINUE' : 'CLICK TO PLAY'; if (!input.started) $('go').focus() }, (e) => {
  const no = e && e.message === NO_WEBGPU
  $('go').textContent = no ? NO_WEBGPU : 'FAILED TO LOAD'
  if (no) console.warn(NO_WEBGPU, window.__hwUnsupported)
  else { telemetry.loadFailed('load'); console.error(e); beta.unsupported({ why: 'load', detail: String(e && e.message || e) }) }
})

async function start() {
  sfx.init()
  if (!input.started) {
    input.started = true
    const main = await moduleGame
    $('menu').style.display = 'none'
    // (the title's line about the save is for the title only, not the pause menu)
    if ($('saveline')) $('saveline').style.display = 'none'
    // (Enter or Space on PLAY are the game's keys too: they are not carried into it)
    input.keys = 0; input.pressed = 0
    played()
    main()
    // a new game: one line of the keys once he is in play (beta.js)
    beta.freshGame()
  }
  // (a phone or tablet has no pointer to lock: PLAY tapped plays as from the pad, mobile.js)
  if (!AUTO && !gp.byPad()) { if (mobile.handheld) gp.play(); else lockPointer() }
}
// the first PLAY for the stats: a new game or a saved one, and what he plays with
function played() { telemetry.play(beta.hasSave(SAVE_KEY) ? 'continue' : 'new', inputNow()) }
// what he plays with now (for the stats)
function inputNow() { return gp.byPad() ? 'pad' : mobile.handheld ? 'touch' : 'mouse' }
// The pointer lock refused (Chrome refuses it for about a second after Esc let it go, so a quick
// CLICK TO RESUME; or the browser will not give it): the menu is put back up, not left hidden
// over a game that does not run without the lock
function lockPointer() {
  const refused = () => { if (input.started && !input.locked) showPause() }
  try { const p = document.body.requestPointerLock(); if (p && p.catch) p.catch(refused) } catch (e) { refused() }
}
// (a browser whose request returns no promise says so by this event)
document.addEventListener('pointerlockerror', () => { if (!mobile.handheld && !gp.byPad() && input.started && !input.locked) showPause() })
// (a real tap on a phone goes full screen by this same gesture, before anything is awaited: mobile.js)
$('menu').addEventListener('click', (e) => { mobile.playTap(e); start().catch(() => { /* cannot run: beta.js's page says why */ }) })
// The title screen: a click anywhere on it plays (PLAY is the button the keyboard reaches first),
// but not one on "More controls", the credits or source links or the reset
;(function titleScreen() {
  for (const e of [$('more'), ...document.querySelectorAll('#menu .credits a, #menu .source a')]) if (e) e.addEventListener('click', (ev) => ev.stopPropagation())
})()
// "Reset saved progress", and the title's "New game" beside the save's line (beta.js `saveLine`)
function wipeSave() {
  if (!confirm('Wipe your money, name and motors and start again?')) return
  noSave = true
  try { localStorage.removeItem(SAVE_KEY) } catch (err) { /* nothing saved */ }
  location.reload()
}
$('reset').addEventListener('click', (e) => { e.stopPropagation(); wipeSave() })
if (!AUTO) beta.saveLine(SAVE_KEY, wipeSave)
// the day's clock at the rate config.js sets (the harness's starts stopped at the core's rate)
if (!TEST) test.cmds.push('clock rate ' + CLOCK_MINUTES)
// ?blend=0 turns the pose blending off (core/src/render/blend.rs), to compare in play
if (params.get('blend') === '0') test.cmds.push('blend 0')
// ?plant=0 (and the like) turns one change to how something moves off, to compare in play
// (core/src/compare.rs; the dev menu has a switch for each)
for (const [rule] of dev.RULES) if (params.get(rule) === '0') test.cmds.push(`rule ${rule} 0`)
// ?story=<scene id> starts that scene once the game is running (for writers)
if (params.get('story') && params.get('story') !== '0') test.cmds.push('story start ' + params.get('story'))
// ?prof=1 lays the Pavement Proficiency's cone course on the paved square on The Front, with a
// scooter lent at its start, and stands him by it (core/src/proficiency.rs)
if (params.get('prof') === '1') test.cmds.push('prof camp')
if (AUTO) moduleGame.then(() => { input.started = true; $('menu').style.display = 'none'; return moduleGame }).then((main) => { played(); main() }).catch(() => { /* told above */ })
