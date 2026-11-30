#!/usr/bin/env node
// Cuts the trailer from the filmed shots, the cards and the sound, as edit.txt says, with ffmpeg:
// the picture first (shots and cards back to back, captions over them), then the sound (the
// music ducked under the voices, the game's effects), its loudness brought to -14 LUFS with the
// true peak under -1 dBTP (ffmpeg's loudnorm, measured and then applied in a second pass), and
// the two put together as H.264/AAC, 1280x720 at 30 fps.
//
//   node tools/trailer/assemble.mjs [out.mp4]     (default harness/out/trailer/chore-a-gry-trailer-720p.mp4)
import fs from 'node:fs'
import path from 'node:path'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { readEdit } from './edit.mjs'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const ROOT = path.resolve(HERE, '../..')
const OUT = path.join(ROOT, 'harness/out/trailer')
const W = 1280, H = 720, FPS = 30, RATE = 48000
const LUFS = -14, TP = -1.5

const e = readEdit()
const total = e.length
const dest = process.argv[2] || path.join(OUT, 'chore-a-gry-trailer-720p.mp4')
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
    else if (p.src.startsWith('card:')) args.push('-loop', '1', '-framerate', String(FPS), '-t', String(p.dur), '-i', need(path.join(OUT, 'cards', p.src.slice(5) + '.png')))
    else args.push('-ss', String(p.in), '-t', String(p.dur * speed + 0.1), '-i', need(path.join(OUT, 'clips', p.src + '.mp4')))
    let c = `[${i}:v]setpts=(PTS-STARTPTS)/${speed},fps=${FPS},scale=${W}:${H}:flags=lanczos:out_range=tv,setsar=1,format=yuv420p`
    // `zoom 1.3 [cx 0.4] [cy 0.5]`: a closer framing, cropped about that point of the picture
    if (p.zoom) c += `,crop=iw/${p.zoom}:ih/${p.zoom}:(iw-iw/${p.zoom})*${p.cx ?? 0.5}:(ih-ih/${p.zoom})*${p.cy ?? 0.5},scale=${W}:${H}:flags=lanczos,setsar=1`
    // a slow push in: from full frame to `push` (1.05) larger by the end
    if (p.push) c += `,scale=w='trunc(${W}*(1+${p.push - 1}*t/${p.dur})/2)*2':h=-2:eval=frame:flags=bicubic,crop=${W}:${H},setsar=1`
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
    args.push('-loop', '1', '-framerate', String(FPS), '-t', String(total), '-i', need(path.join(OUT, 'cards', c.name + '.png')))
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
  const take = (t) => { for (const x of ['wav', 'opus', 'ogg', 'flac', 'm4a', 'mp3']) { const f = path.join(ROOT, 'voice/takes', `${t}.${x}`); if (fs.existsSync(f)) return f } return need(path.join(ROOT, 'voice/takes', `${t}.opus`)) }
  let n = 0
  const bus = (items, mk) => items.map((s) => { const i = n++; mk(s); return i })
  const mus = bus(e.music, (m) => args.push('-ss', String(m.from), '-t', String(m.to - m.from), '-i', need(path.join(ROOT, 'assets/music', m.file))))
  const vox = bus(e.voices, (v) => args.push('-i', take(v.take)))
  const fx = bus(e.sfx, (s) => args.push('-i', need(path.join(OUT, 'sfx', s.name + '.wav'))))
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
  const mix = (ls, out) => chains.push(ls.length > 1 ? `${ls.join('')}amix=inputs=${ls.length}:normalize=0:dropout_transition=0,apad=whole_dur=${total}[${out}]` : `${ls[0]}apad=whole_dur=${total}[${out}]`)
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
  ff(['-i', raw, '-af', `loudnorm=I=${LUFS}:TP=${TP}:LRA=11:measured_I=${j.input_i}:measured_TP=${j.input_tp}:measured_LRA=${j.input_lra}:measured_thresh=${j.input_thresh}:offset=${j.target_offset}:linear=true,aresample=${RATE}`, '-c:a', 'pcm_s24le', '-ar', String(RATE), norm], 'normalising')
  console.log(`sound: ${e.music.length} music pieces, ${e.voices.length} lines, ${e.sfx.length} effects; measured ${j.input_i} LUFS, ${j.input_tp} dBTP before`)
}

// ------------------------------------------------------------------ together
fs.mkdirSync(path.dirname(dest), { recursive: true })
ff(['-i', path.join(work, 'picture.mp4'), '-i', path.join(work, 'sound.wav'), '-map', '0:v', '-map', '1:a', '-c:v', 'libx264', '-profile:v', 'high', '-preset', 'slow', '-crf', '14', '-pix_fmt', 'yuv420p', '-color_range', 'tv', '-r', String(FPS),
  '-c:a', 'aac', '-b:a', '192k', '-ar', String(RATE), '-ac', '2', '-movflags', '+faststart', '-t', String(total), dest], 'the trailer')
const check = spawnSync('ffmpeg', ['-hide_banner', '-nostats', '-i', dest, '-map', '0:a', '-af', 'ebur128=peak=true', '-f', 'null', '-'], { encoding: 'utf8' }).stderr
const sum = check.slice(check.lastIndexOf('Summary:'))
console.log(`${dest}\n${(fs.statSync(dest).size / 1048576).toFixed(1)} MB, ${total.toFixed(2)} s\n${sum.replace(/\n\s*\n/g, '\n')}`)
