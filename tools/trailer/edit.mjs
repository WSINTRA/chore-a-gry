// Reads tools/trailer/edit.txt, the edit decision list (its own header says the format).
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const HERE = path.dirname(fileURLToPath(import.meta.url))

// a line's words, "quoted text" kept whole
const words = (l) => [...l.matchAll(/"([^"]*)"|(\S+)/g)].map((m) => m[1] ?? m[2])
// `key value` options after the fixed words: `gain -3 fadein 0.2`
const opts = (w) => { const o = {}; for (let i = 0; i + 1 < w.length; i += 2) o[w[i]] = isNaN(Number(w[i + 1])) ? w[i + 1] : Number(w[i + 1]); return o }

export function readEdit(file = path.join(HERE, 'edit.txt')) {
  const e = { pics: [], caps: [], cards: [], music: [], voices: [], sfx: [] }
  for (const line of fs.readFileSync(file, 'utf8').split('\n')) {
    // a comment is a # outside quotes
    let q = false, end = line.length
    for (let i = 0; i < line.length; i++) { if (line[i] === '"') q = !q; else if (line[i] === '#' && !q) { end = i; break } }
    const l = line.slice(0, end).trim()
    if (!l) continue
    const [k, ...w] = words(l)
    if (k === 'card') e.cards.push(w[1] === 'end' ? { name: w[0], kind: w[1], text: w[2], sub: w[3], url: w[4] } : { name: w[0], kind: w[1], text: w[2], ...opts(w.slice(3)) })
    else if (k === 'pic') e.pics.push({ src: w[0], in: Number(w[1]) || 0, dur: Number(w[2]), ...opts(w.slice(3)) })
    else if (k === 'cap') { const name = `cap-${e.caps.length + 1}`; e.caps.push({ name, at: Number(w[0]), dur: Number(w[1]), text: w[2] }); e.cards.push({ name, kind: 'caption', text: w[2] }) }
    else if (k === 'music') e.music.push({ file: w[0], from: Number(w[1]), to: Number(w[2]), at: Number(w[3]), ...opts(w.slice(4)) })
    else if (k === 'voice') e.voices.push({ take: w[0], at: Number(w[1]), ...opts(w.slice(2)) })
    else if (k === 'sfx') e.sfx.push({ name: w[0], at: Number(w[1]), ...opts(w.slice(2)) })
    else throw new Error(`edit.txt: what is "${k}"? (${line})`)
  }
  // where each picture starts in the trailer
  let t = 0
  for (const p of e.pics) { p.at = t; t += p.dur }
  e.length = t
  return e
}
