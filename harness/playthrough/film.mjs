// A run's video, on the game clock, with the voices and the score; its frames and contact sheets.
import fs from 'node:fs'
import path from 'node:path'
import { spawnSync } from 'node:child_process'
import { ROOT, WEB } from '../lib/serve.mjs'
import { manifest } from './script.mjs'
import { readLog, probeSecs, mmss, stateAt } from './analyse.mjs'

const FPS = 30

// ------------------------------------------------------------------ the video, on the game clock, with the voices and the score

function soundEvents(events, clock0, total) {
  const man = manifest()
  const voices = [], music = []
  for (const e of events) {
    if (e.type === 'voice') {
      const f = man.takes && man.takes[e.data]
      const file = f && path.join(ROOT, 'voice', 'takes', f)
      if (voices.length && voices[voices.length - 1].end == null) voices[voices.length - 1].end = e.vt
      if (file && fs.existsSync(file)) voices.push({ take: e.data, file, at: e.vt, end: null })
    }
    if (e.type === 'music') {
      if (music.length && music[music.length - 1].end == null) music[music.length - 1].end = e.vt
      if (e.data && (man.music || []).includes(e.data)) {
        const file = path.join(WEB, 'music', e.data)
        if (fs.existsSync(file)) music.push({ file, at: e.vt, end: null, name: e.data })
      }
    }
  }
  for (const v of voices) { const d = probeSecs(v.file); v.dur = d; v.end = Math.min(v.end ?? total, v.at + d, total) }
  for (const m of music) m.end = Math.min(m.end ?? total, total)
  return { voices: voices.filter((v) => v.end > v.at + 0.05), music: music.filter((m) => m.end > m.at + 0.2) }
}

export function encode(dir, shot, { width: W, height: H }) {
  const { frames, clk, clock0, endClock } = shot
  // the game clock of each picture, from its wall time and the page's frame log
  let j = 0
  for (const f of frames) {
    while (j + 1 < clk.length && clk[j + 1][0] <= f.wall) j++
    if (!clk.length) { f.g = 0; continue }
    const [w0, g0] = clk[j], [w1, g1] = clk[Math.min(j + 1, clk.length - 1)]
    f.g = w1 > w0 && f.wall > w0 ? g0 + ((Math.min(f.wall, w1) - w0) / (w1 - w0)) * (g1 - g0) : g0
  }
  const usable = frames.filter((f) => fs.existsSync(f.file) && f.g >= clock0 - 0.5)
  const total = Math.max(1, endClock - clock0)
  const work = path.join(dir, '.work')
  const list = []
  let k = 0, prev = null, run = 0
  const flush = () => { if (prev) list.push(`file '${prev.file}'`, `duration ${(run / FPS).toFixed(5)}`) }
  for (let n = 0; n < Math.round(total * FPS); n++) {
    const g = clock0 + n / FPS
    while (k + 1 < usable.length && usable[k + 1].g <= g) k++
    const f = usable[k]
    if (!f) continue
    if (f === prev) run++
    else { flush(); prev = f; run = 1 }
  }
  flush()
  if (prev) list.push(`file '${prev.file}'`)
  const listFile = path.join(work, 'list.txt')
  fs.writeFileSync(listFile, list.join('\n') + '\n')

  const { events } = readLog(dir)
  const snd = soundEvents(events, clock0, total)
  // the sound track, mixed here (an ffmpeg graph of dozens of delayed inputs crawls on a long run):
  // each take and cue decoded once to mono PCM and added in at its time; the score ducks under a
  // voice (0.5 -> 0.18) and fades out over 0.8 s when it stops, as the page does
  let wav = null
  const inputs = [...snd.voices.map((v) => ({ ...v, gain: 1.0 })), ...snd.music.map((m) => ({ ...m, music: true }))]
  if (inputs.length) {
    const RATE = total > 3600 ? 16000 : 24000
    const N = Math.ceil(total * RATE)
    const mix = new Float32Array(N)
    const voiced = new Uint8Array(Math.ceil(total * 10) + 1)
    for (const v of snd.voices) for (let i = Math.floor(v.at * 10); i <= Math.ceil(v.end * 10) && i < voiced.length; i++) voiced[i] = 1
    for (const a of inputs) {
      const dur = Math.max(0.1, a.end - a.at)
      const r = spawnSync('ffmpeg', ['-v', 'error', '-i', a.file, '-t', dur.toFixed(3), '-ac', '1', '-ar', String(RATE), '-f', 's16le', '-'], { maxBuffer: 1 << 30 })
      if (r.status !== 0 || !r.stdout) continue
      const pcm = new Int16Array(r.stdout.buffer, r.stdout.byteOffset, r.stdout.length >> 1)
      const o = Math.round(a.at * RATE), fadeN = Math.round(0.8 * RATE)
      for (let i = 0; i < pcm.length && o + i < N; i++) {
        let g = a.gain ?? 1
        if (a.music) { g = voiced[Math.floor((o + i) / RATE * 10)] ? 0.18 : 0.5; const left = pcm.length - i; if (left < fadeN) g *= left / fadeN }
        mix[o + i] += (pcm[i] / 32768) * g
      }
    }
    const out = Buffer.alloc(44 + N * 2)
    out.write('RIFF', 0); out.writeUInt32LE(36 + N * 2, 4); out.write('WAVE', 8); out.write('fmt ', 12); out.writeUInt32LE(16, 16); out.writeUInt16LE(1, 20); out.writeUInt16LE(1, 22)
    out.writeUInt32LE(RATE, 24); out.writeUInt32LE(RATE * 2, 28); out.writeUInt16LE(2, 32); out.writeUInt16LE(16, 34); out.write('data', 36); out.writeUInt32LE(N * 2, 40)
    for (let i = 0; i < N; i++) out.writeInt16LE(Math.max(-32768, Math.min(32767, Math.round(mix[i] * 32767))), 44 + i * 2)
    wav = path.join(work, 'sound.wav')
    fs.writeFileSync(wav, out)
  }
  const args = ['-y', '-hide_banner', '-loglevel', 'error', '-f', 'concat', '-safe', '0', '-i', listFile]
  if (wav) args.push('-i', wav)
  const mp4 = path.join(dir, 'video.mp4')
  args.push('-vf', `scale=${W}:${H}:flags=bicubic,setsar=1,fps=${FPS},format=yuv420p`, '-map', '0:v')
  if (wav) args.push('-map', '1:a', '-c:a', 'aac', '-b:a', '96k')
  args.push('-t', total.toFixed(3), '-c:v', 'libx264', '-preset', 'veryfast', '-crf', '23', '-pix_fmt', 'yuv420p', '-movflags', '+faststart', mp4)
  let r = spawnSync('ffmpeg', args, { encoding: 'utf8', maxBuffer: 1 << 26 })
  let audioNote = inputs.length ? `${snd.voices.length} voice takes, ${snd.music.length} music cues` : 'no sound (nothing recorded played)'
  if (r.status !== 0 && inputs.length) {
    // the sound track failed: the picture alone, so that the run is not lost
    audioNote = 'sound track failed: ' + (r.stderr || '').slice(-300)
    const a2 = ['-y', '-hide_banner', '-loglevel', 'error', '-f', 'concat', '-safe', '0', '-i', listFile, '-vf', `scale=${W}:${H}:flags=bicubic,setsar=1,fps=${FPS},format=yuv420p`, '-t', total.toFixed(3), '-c:v', 'libx264', '-preset', 'veryfast', '-crf', '23', '-movflags', '+faststart', mp4]
    r = spawnSync('ffmpeg', a2, { encoding: 'utf8', maxBuffer: 1 << 26 })
  }
  if (r.status !== 0) throw new Error('ffmpeg failed: ' + (r.stderr || '').slice(-800))
  // a small copy to keep (and to fetch back from the build machine)
  const small = path.join(dir, 'video-small.mp4')
  spawnSync('ffmpeg', ['-y', '-hide_banner', '-loglevel', 'error', '-i', mp4, '-vf', 'scale=854:480', '-c:v', 'libx264', '-preset', 'veryfast', '-crf', '31', '-c:a', 'aac', '-b:a', '64k', '-movflags', '+faststart', small])
  return { total, frames: usable.length, audioNote, voices: snd.voices.length, music: snd.music.length }
}

// ------------------------------------------------------------------ frames and contact sheets

export function extractFrames(dir) {
  const mp4 = path.join(dir, 'video.mp4')
  const src = fs.existsSync(mp4) ? mp4 : path.join(dir, 'video-small.mp4')
  if (!fs.existsSync(src)) return
  for (const d of ['frames', 'ev']) { fs.rmSync(path.join(dir, d), { recursive: true, force: true }); fs.mkdirSync(path.join(dir, d), { recursive: true }) }
  // one a second (t00000 = the first second)
  spawnSync('ffmpeg', ['-hide_banner', '-loglevel', 'error', '-i', src, '-vf', 'fps=1,scale=640:-2', '-q:v', '5', '-start_number', '0', path.join(dir, 'frames', 't%05d.jpg')])
  // a full-size frame a moment into every line and every cut-scene shot
  const { snaps, events } = readLog(dir)
  const at = new Set()
  for (const e of events) if (e.type === 'sub' && e.data) at.add(+(e.vt + 0.6).toFixed(1))
  let shot = null
  for (const s of snaps) { const k = `${s.story_cut}|${s.story_shot}`; if (s.story_cut && k !== shot) at.add(+(s.vt + 0.5).toFixed(1)); shot = s.story_cut ? k : null }
  for (const t of [...at].sort((a, b) => a - b)) {
    spawnSync('ffmpeg', ['-hide_banner', '-loglevel', 'error', '-ss', t.toFixed(2), '-i', src, '-frames:v', '1', '-q:v', '4', path.join(dir, 'ev', `e${String(Math.round(t * 10)).padStart(6, '0')}.jpg`)])
  }
}


export async function sheets(browser, base, dir, rel) {
  const sd = path.join(dir, 'sheets')
  fs.rmSync(sd, { recursive: true, force: true }); fs.mkdirSync(sd, { recursive: true })
  const { snaps, events } = readLog(dir)
  const frames = fs.existsSync(path.join(dir, 'frames')) ? fs.readdirSync(path.join(dir, 'frames')).filter((f) => f.endsWith('.jpg')).sort() : []
  const subs = events.filter((e) => e.type === 'sub')
  const subAt = (vt) => { let s = null; for (const e of subs) { if (e.vt > vt) break; s = e } return s && s.data ? s.data : null }
  const esc = (s) => String(s ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c])
  const page = await browser.newPage({ viewport: { width: 1920, height: 1000 } })
  const shoot = async (cells, cols, file, cw) => {
    const html = `<!doctype html><style>body{margin:0;background:#111;display:grid;grid-template-columns:repeat(${cols},${cw}px);font:12px/1.25 Menlo,monospace;color:#eee}figure{margin:0;position:relative;border:1px solid #000}img{width:${cw}px;display:block}figcaption{position:absolute;left:0;right:0;top:0;padding:2px 4px;background:rgba(0,0,0,.55)}figcaption b{color:#ffd23f}.s{position:absolute;left:0;right:0;bottom:0;padding:2px 4px;background:rgba(0,0,0,.6);color:#bfe}</style>${cells.join('')}`
    await page.setContent(html, { waitUntil: 'load' })
    await page.screenshot({ path: file, fullPage: true, type: 'jpeg', quality: 80 })
  }
  // every 2 s of play, 60 s to a sheet
  const per = 30
  const picks = frames.filter((f, i) => i % 2 === 0)
  for (let p = 0; p * per < picks.length; p++) {
    const cells = picks.slice(p * per, (p + 1) * per).map((f) => {
      const t = Number(f.slice(1, 6)), s = stateAt(snaps, t), sub = subAt(t)
      return `<figure><img src="${base}/__pt/${rel}/frames/${f}"><figcaption><b>${mmss(t)}</b> ${esc(s.story_stage_id || '')} ${esc(s.story_mode || '')}${s.story_cut ? ' cut ' + esc(s.story_cut) + '#' + esc(s.story_shot) : ''} ${s.in_car ? Math.round(s.car_kmh || 0) + 'km/h' : ''} ${esc(s.place || s.street || '')}</figcaption>${sub ? `<div class="s">${esc(sub.who)}: ${esc(String(sub.text).slice(0, 60))}</div>` : ''}</figure>`
    })
    await shoot(cells, 6, path.join(sd, `play-${String(p + 1).padStart(3, '0')}.jpg`), 320)
  }
  // every line and cut-scene shot, larger
  const evf = fs.existsSync(path.join(dir, 'ev')) ? fs.readdirSync(path.join(dir, 'ev')).filter((f) => f.endsWith('.jpg')).sort() : []
  for (let p = 0; p * 12 < evf.length; p++) {
    const cells = evf.slice(p * 12, (p + 1) * 12).map((f) => {
      const t = Number(f.slice(1, 7)) / 10, s = stateAt(snaps, t), sub = subAt(t)
      return `<figure><img src="${base}/__pt/${rel}/ev/${f}"><figcaption><b>${mmss(t)}</b> ${esc(s.story_stage_id || '')} ${esc(s.story_mode || '')}${s.story_cut ? ' cut ' + esc(s.story_cut) + '#' + esc(s.story_shot) : ''}</figcaption>${sub ? `<div class="s">${esc(sub.who)}: ${esc(String(sub.text).slice(0, 110))}</div>` : ''}</figure>`
    })
    await shoot(cells, 4, path.join(sd, `lines-${String(p + 1).padStart(3, '0')}.jpg`), 480)
  }
  await page.close()
}
