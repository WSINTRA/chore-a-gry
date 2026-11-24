// Lays the shots of the `ladjo-ref` scenario out for side-by-side review with the concept art:
// one row per hour (11:00, 17:00: front, three-quarter, side, back, then the head from the front,
// three-quarter and side), then the noon checks of milestone 1. The concept image is never part
// of the repository or of what the game ships: give its path (anywhere on disk) and it is shown
// at the left of the sheet, read from where it is.
//
//   node ladjo-sheet.mjs                                   # out/webgpu/ladjo-ref -> sheet.png there
//   node ladjo-sheet.mjs --concept ~/Pictures/ladjo.png    # with the concept beside the rows
//   node ladjo-sheet.mjs --before <folder>                 # an earlier run's shots under each row
//   node ladjo-sheet.mjs --dir <folder> --out <file.png>
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { chromium } from 'playwright'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const args = process.argv.slice(2)
const opt = (name, dflt) => { const i = args.indexOf('--' + name); return i >= 0 ? args[i + 1] : dflt }
const dir = path.resolve(opt('dir', path.join(HERE, 'out', 'webgpu', 'ladjo-ref')))
const before = opt('before') && path.resolve(opt('before'))
const concept = opt('concept') && path.resolve(opt('concept').replace(/^~/, process.env.HOME))
const out = path.resolve(opt('out', path.join(dir, 'sheet.png')))

const VIEWS = ['front', '3q', 'side', 'back', 'head-front', 'head-3q', 'head-side']
const NOON = ['noon-head-front', 'noon-head-3q', 'noon-head-side', 'noon-torso', 'noon-torso-back', 'noon-face-neutral', 'noon-face-warm']
const find = (folder, label) => {
  if (!folder || !fs.existsSync(folder)) return null
  const f = fs.readdirSync(folder).find((n) => n.replace(/^\d+-/, '') === label + '.png')
  return f ? pathToFileURL(path.join(folder, f)).href : null
}
const rows = []
for (const [title, labels] of [['11:00', VIEWS.map((v) => '11-' + v)], ['17:00', VIEWS.map((v) => '17-' + v)], ['noon', NOON]]) {
  rows.push({ title, cells: labels.map((l) => ({ label: l, src: find(dir, l) })) })
  if (before) rows.push({ title: title + ' before', cells: labels.map((l) => ({ label: l, src: find(before, l) })) })
}
const cell = (c) => `<figure>${c.src ? `<img src="${c.src}">` : '<div class="none"></div>'}<figcaption>${c.label}</figcaption></figure>`
const html = `<!doctype html><meta charset="utf-8"><style>
body { margin: 0; background: #1c1c1e; color: #ddd; font: 13px system-ui, sans-serif; display: flex; gap: 10px; padding: 10px; }
.concept img { width: 420px; display: block; } .concept p { margin: 4px 0 0; color: #999; }
table { border-collapse: collapse; } th { writing-mode: vertical-rl; transform: rotate(180deg); padding: 4px; font-weight: 600; }
figure { margin: 2px; width: 240px; } figure img, .none { width: 240px; height: 135px; object-fit: cover; display: block; background: #333; }
figcaption { font-size: 11px; color: #aaa; }
</style>
${concept ? `<div class="concept"><img src="${pathToFileURL(concept).href}"><p>concept (reference only, not in the repository)</p></div>` : ''}
<table>${rows.map((r) => `<tr><th>${r.title}</th>${r.cells.map((c) => `<td>${cell(c)}</td>`).join('')}</tr>`).join('')}</table>`
const page = path.join(path.dirname(out), 'sheet.html')
fs.writeFileSync(page, html)
const browser = await chromium.launch()
const tab = await browser.newPage({ viewport: { width: (concept ? 450 : 0) + 7 * 248 + 60, height: 600 } })
await tab.goto(pathToFileURL(page).href, { waitUntil: 'load' })
await tab.screenshot({ path: out, fullPage: true })
await browser.close()
console.log(out)
