#!/usr/bin/env node
// Cuts the trailer from the filmed shots, the cards and the sound, as edit.txt says, with ffmpeg:
// the picture first (shots and cards back to back, captions over them), then the sound (the
// music ducked under the voices, the game's effects), its loudness brought to -14 LUFS with the
// true peak under -1 dBTP (ffmpeg's loudnorm, measured and then applied in a second pass), and
// the two put together as H.264/AAC, 1280x720 at 30 fps.
//
//   node tools/trailer/assemble.mjs [out.mp4]     (default harness/out/trailer/chore-a-gry-trailer-720p.mp4)
//   node tools/trailer/assemble.mjs --set promo-scooter --size 1080x1920 [--clips 1920x1080] [out.mp4]
//                                                 another film (tools/trailer/<set>/edit.txt), cut
//                                                 from its clips and cards at that size (-> harness/out/<set>/<set>-<W>x<H>.mp4)
//
// A picture's in point may be a mark of its shot (`whistle-0.4`, `slalom+1`), read from the
// shot's .json; its `zoom`, `cx`, `cy` and `push` may be given again for an upright picture
// (`vzoom`, `vcx`, `vcy`, `vpush`). With a `band`, `bx` and `by` (0.5) place the band's crop in
// the shot (`vbx`, `vby` for the upright one).
import fs from 'node:fs'
import path from 'node:path'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { readEdit } from './edit.mjs'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const ROOT = path.resolve(HERE, '../..')
const flag = (name) => { const i = process.argv.indexOf(name); return i > 0 ? process.argv[i + 1] : undefined }
const SET = flag('--set')
const [W, H] = (flag('--size') || '1280x720').split('x').map(Number)
const OUT = path.join(ROOT, 'harness/out', SET || 'trailer')
// (`--clips 1920x1080`: cut from the clips filmed at another size, as the upright cut is)
const CLIPS = path.join(OUT, SET ? `clips-${flag('--clips') || `${W}x${H}`}` : 'clips'), CARDS = path.join(OUT, SET ? `cards-${W}x${H}` : 'cards')
const SFX = path.join(ROOT, 'harness/out/trailer/sfx')
const FPS = 30, RATE = 48000
const e = readEdit(SET ? path.join(HERE, SET, 'edit.txt') : undefined)
const LUFS = -14, TP = e.peak ?? -1.5
const total = e.length
const dest = process.argv.slice(2).find((a, i, all) => !a.startsWith('--') && !['--set', '--size', '--clips'].includes(all[i - 1])) ||
  path.join(OUT, SET ? `${SET}-${W}x${H}.mp4` : 'chore-a-gry-trailer-720p.mp4')
// an in point by a mark of the shot's (capture.mjs's .json): `whistle-0.4`
const inPoint = (p) => {
  if (typeof p.in === 'number') return p.in
  const m = /^([\w-]+?)([+-][\d.]+)?$/.exec(p.in)
  const marks = JSON.parse(fs.readFileSync(need(path.join(CLIPS, p.src + '.json')), 'utf8')).marks || {}
  if (!m || marks[m[1]] === undefined) { console.error(`${p.src}: no mark "${p.in}" (it has ${Object.keys(marks).join(', ') || 'none'})`); process.exit(1) }
  return Math.max(0, marks[m[1]] + Number(m[2] || 0))
}
// the upright picture's own framing, if it has one
const upright = H > W
const fr = (p, k) => (upright && p['v' + k] !== undefined ? p['v' + k] : p[k])
// the shots' band (edit.txt `band`, `vband`): cropped to its shape about cx, cy, black round it
const [BW, BH] = (upright ? e.vband : e.band) || [W, H]
const work = path.join(OUT, '.work')
fs.mkdirSync(work, { recursive: true })

function ff(args, what) {
  const r = spawnSync('ffmpeg', ['-y', '-hide_banner', '-loglevel', 'error', ...args], { encoding: 'utf8', maxBuffer: 1 << 28 })
  if (r.status !== 0) { console.error(`${what} failed:\n${(r.stderr || '').slice(-2000)}`); process.exit(1) }
  return r.stderr
}
const need = (f) => { if (!fs.existsSync(f)) { console.error('missing: ' + f); process.exit(1) } return f }
const db = (g) => Math.pow(10, (Number(g) || 0) / 20).toFixed(4)

// ------------------------------------------------------------------ the picture
{
  const args = [], chains = [], labels = []
  e.pics.forEach((p, i) => {
    const speed = p.speed || 1 // under 1: slower than filmed
    if (p.src === 'black') args.push('-f', 'lavfi', '-t', String(p.dur), '-i', `color=black:s=${W}x${H}:r=${FPS}`)
    else if (p.src.startsWith('card:')) args.push('-loop', '1', '-framerate', String(FPS), '-t', String(p.dur), '-i', need(path.join(CARDS, p.src.slice(5) + '.png')))
    else args.push('-ss', String(inPoint(p)), '-t', String(p.dur * speed + 0.1), '-i', need(path.join(CLIPS, p.src + '.mp4')))
    const shot = p.src !== 'black' && !p.src.startsWith('card:')
    const [w, h] = shot ? [BW, BH] : [W, H]
    let c = `[${i}:v]setpts=(PTS-STARTPTS)/${speed},fps=${FPS}`
    if (shot && (BW !== W || BH !== H)) c += `,crop='min(iw,ih*${BW / BH})':'min(ih,iw*${BH / BW})':(iw-ow)*${fr(p, 'bx') ?? 0.5}:(ih-oh)*${fr(p, 'by') ?? 0.5}`
    c += `,scale=${w}:${h}:flags=lanczos:out_range=tv,setsar=1,format=yuv420p`
    // `zoom 1.3 [cx 0.4] [cy 0.5]`: a closer framing, cropped about that point of the picture
    const zoom = fr(p, 'zoom'), push = fr(p, 'push')
    if (zoom && zoom !== 1) c += `,crop=iw/${zoom}:ih/${zoom}:(iw-iw/${zoom})*${fr(p, 'cx') ?? 0.5}:(ih-ih/${zoom})*${fr(p, 'cy') ?? 0.5},scale=${w}:${h}:flags=lanczos,setsar=1`
    // a slow push in: from full frame to `push` (1.05) larger by the end
    if (push && push !== 1) c += `,scale=w='trunc(${w}*(1+${push - 1}*t/${p.dur})/2)*2':h=-2:eval=frame:flags=bicubic,crop=${w}:${h},setsar=1`
    if (shot && e.grade) c += `,${e.grade}`
    if (w !== W || h !== H) c += `,pad=${W}:${H}:(ow-iw)/2:(oh-ih)/2:black`
    c += `,trim=duration=${p.dur}`
    if (p.fadein) c += `,fade=t=in:st=0:d=${p.fadein}`
    if (p.fadeout) c += `,fade=t=out:st=${(p.dur - p.fadeout).toFixed(3)}:d=${p.fadeout}`
    chains.push(c + `,setpts=PTS-STARTPTS[p${i}]`)
    labels.push(`[p${i}]`)
  })
  chains.push(`${labels.join('')}concat=n=${labels.length}:v=1:a=0[v0]`)
  let last = 'v0'
  e.caps.forEach((c, k) => {
    const i = e.pics.length + k
    args.push('-loop', '1', '-framerate', String(FPS), '-t', String(total), '-i', need(path.join(CARDS, c.name + '.png')))
    chains.push(`[${i}:v]format=rgba,fade=t=in:st=${c.at}:d=0.12:alpha=1,fade=t=out:st=${(c.at + c.dur - 0.12).toFixed(3)}:d=0.12:alpha=1[c${k}]`)
    chains.push(`[${last}][c${k}]overlay=0:0:enable='between(t,${c.at},${c.at + c.dur})'[v${k + 1}]`)
    last = `v${k + 1}`
  })
  const pic = path.join(work, 'picture.mp4')
  ff([...args, '-filter_complex', chains.join(';'), '-map', `[${last}]`, '-t', String(total), '-r', String(FPS), '-c:v', 'libx264', '-preset', 'slow', '-crf', '8', '-pix_fmt', 'yuv420p', '-color_range', 'tv', pic], 'the picture')
  console.log(`picture: ${total.toFixed(2)} s, ${e.pics.length} pieces, ${e.caps.length} captions`)
}

// ------------------------------------------------------------------ the sound
{
  const args = [], chains = []
  // a piece of the author's music (assets/music), or else a file of the film's own beside its
  // output (harness/out/<set>/: the promo's vocal and instrumental stems, not in the repository)
  const music = (f) => fs.existsSync(path.join(ROOT, 'assets/music', f)) ? path.join(ROOT, 'assets/music', f) : need(path.join(OUT, f))
  const take = (t) => { for (const x of ['wav', 'opus', 'ogg', 'flac', 'm4a', 'mp3']) { const f = path.join(ROOT, 'voice/takes', `${t}.${x}`); if (fs.existsSync(f)) return f } return need(path.join(ROOT, 'voice/takes', `${t}.opus`)) }
  let n = 0
  const bus = (items, mk) => items.map((s) => { const i = n++; mk(s); return i })
  const mus = bus(e.music, (m) => args.push('-ss', String(m.from), '-t', String(m.to - m.from), '-i', music(m.file)))
  const vox = bus(e.voices, (v) => args.push('-i', take(v.take)))
  const fx = bus(e.sfx, (s) => args.push('-i', need(path.join(SFX, s.name + '.wav'))))
  const ms = (t) => Math.round(t * 1000)
  const lab = { m: [], v: [], s: [] }
  e.music.forEach((m, k) => {
    const len = m.to - m.from
    let c = `[${mus[k]}:a]aformat=sample_rates=${RATE}:channel_layouts=stereo,asetpts=PTS-STARTPTS,volume=${db(m.gain)}`
    if (m.fadein) c += `,afade=t=in:st=0:d=${m.fadein}`
    // a hard stop gets 8 ms, so that it does not click
    c += `,afade=t=out:st=${(len - (m.fadeout || 0.008)).toFixed(3)}:d=${m.fadeout || 0.008}`
    chains.push(c + `,adelay=${ms(m.at)}|${ms(m.at)}[m${k}]`); lab.m.push(`[m${k}]`)
  })
  e.voices.forEach((v, k) => {
    let c = `[${vox[k]}:a]aformat=sample_rates=${RATE}:channel_layouts=stereo`
    if (v.from !== undefined || v.to !== undefined) c += `,atrim=start=${v.from || 0}${v.to !== undefined ? `:end=${v.to}` : ''},asetpts=PTS-STARTPTS,afade=t=in:d=0.01`
    chains.push(c + `,volume=${db(v.gain)},adelay=${ms(v.at)}|${ms(v.at)}[v${k}]`); lab.v.push(`[v${k}]`)
  })
  e.sfx.forEach((s, k) => {
    // `len`: only so much of it, faded out over its last 0.15 s
    const cut = s.len ? `,atrim=duration=${s.len},afade=t=out:st=${Math.max(0, s.len - 0.15).toFixed(3)}:d=0.15` : ''
    chains.push(`[${fx[k]}:a]aformat=sample_rates=${RATE}:channel_layouts=stereo${cut},volume=${db(s.gain)},adelay=${ms(s.at)}|${ms(s.at)}[s${k}]`); lab.s.push(`[s${k}]`)
  })
  // (none at all, as a film with no voices: silence)
  const mix = (ls, out) => chains.push(ls.length > 1 ? `${ls.join('')}amix=inputs=${ls.length}:normalize=0:dropout_transition=0,apad=whole_dur=${total}[${out}]`
    : ls.length ? `${ls[0]}apad=whole_dur=${total}[${out}]` : `anullsrc=r=${RATE}:cl=stereo,atrim=duration=${total}[${out}]`)
  mix(lab.m, 'mus'); mix(lab.v, 'vox'); mix(lab.s, 'fx')
  // the music steps back under a voice
  chains.push('[vox]asplit=2[vox1][key]', '[mus][key]sidechaincompress=threshold=0.02:ratio=5:attack=25:release=350:makeup=1[duck]')
  chains.push(`[duck][vox1][fx]amix=inputs=3:normalize=0:dropout_transition=0,atrim=duration=${total}[a]`)
  const raw = path.join(work, 'sound-raw.wav')
  ff([...args, '-filter_complex', chains.join(';'), '-map', '[a]', '-c:a', 'pcm_s24le', '-ar', String(RATE), raw], 'the sound')
  // loudness: measure, then apply (linear when it can be, so the dynamics are left alone)
  const meas = ff(['-loglevel', 'info', '-i', raw, '-af', `loudnorm=I=${LUFS}:TP=${TP}:LRA=11:print_format=json`, '-f', 'null', '-'], 'measuring')
  const j = JSON.parse(meas.slice(meas.lastIndexOf('{'), meas.lastIndexOf('}') + 1))
  const norm = path.join(work, 'sound.wav')
  // with a `peak` (edit.txt): the whole brought up by one gain to the loudness and only the peaks
  // over it held down by a limiter (loudnorm falls back to its dynamic mode when one gain would
  // break the peak, and that evens out the quiet and the loud a film is cut on)
  // (the limiter takes a little of the loudness: measured again and the gain made up, twice)
  if (e.peak !== undefined) {
    let gain = LUFS - Number(j.input_i)
    for (let k = 0; k < 3; k++) {
      ff(['-i', raw, '-af', `volume=${gain.toFixed(2)}dB,alimiter=limit=${Math.pow(10, (TP - 1) / 20).toFixed(4)}:attack=2:release=60:level=false,aresample=${RATE}`, '-c:a', 'pcm_s24le', '-ar', String(RATE), norm], 'normalising')
      const m = ff(['-loglevel', 'info', '-i', norm, '-af', 'ebur128', '-f', 'null', '-'], 'measuring')
      const got = Number(/I:\s+(-?[\d.]+) LUFS/.exec(m.slice(m.lastIndexOf('Summary:')))[1])
      if (Math.abs(got - LUFS) < 0.05) break
      gain += LUFS - got
    }
  } else {
    ff(['-i', raw, '-af', `loudnorm=I=${LUFS}:TP=${TP}:LRA=11:measured_I=${j.input_i}:measured_TP=${j.input_tp}:measured_LRA=${j.input_lra}:measured_thresh=${j.input_thresh}:offset=${j.target_offset}:linear=true,aresample=${RATE}`, '-c:a', 'pcm_s24le', '-ar', String(RATE), norm], 'normalising')
  }
  console.log(`sound: ${e.music.length} music pieces, ${e.voices.length} lines, ${e.sfx.length} effects; measured ${j.input_i} LUFS, ${j.input_tp} dBTP before`)
}

// ------------------------------------------------------------------ together
fs.mkdirSync(path.dirname(dest), { recursive: true })
ff(['-i', path.join(work, 'picture.mp4'), '-i', path.join(work, 'sound.wav'), '-map', '0:v', '-map', '1:a', '-c:v', 'libx264', '-profile:v', 'high', '-preset', 'slow', '-crf', String(e.crf ?? 14), '-pix_fmt', 'yuv420p', '-color_range', 'tv', '-r', String(FPS),
  '-c:a', 'aac', '-b:a', '192k', '-ar', String(RATE), '-ac', '2', '-movflags', '+faststart', '-t', String(total), dest], 'the trailer')
const check = spawnSync('ffmpeg', ['-hide_banner', '-nostats', '-i', dest, '-map', '0:a', '-af', 'ebur128=peak=true', '-f', 'null', '-'], { encoding: 'utf8' }).stderr
const sum = check.slice(check.lastIndexOf('Summary:'))
console.log(`${dest}\n${(fs.statSync(dest).size / 1048576).toFixed(1)} MB, ${total.toFixed(2)} s\n${sum.replace(/\n\s*\n/g, '\n')}`)
