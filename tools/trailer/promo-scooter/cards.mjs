// The scooter promo's titles, drawn by tools/trailer/extras.mjs (--set promo-scooter) at the
// film's size: a big film's trailer grammar. Small white capitals, widely spaced, centred, one
// short line at a time, on black or in the black round the picture (edit.txt's `band`); no boxes.
// One safety-orange touch: the thin rule on the end card. Open Sans (the build machine's).
//
//   card <name> title "<LINE>" [size px]                 a line on black (size at 1080 across the short side)
//   card <name> end "<line>" "<unused>" "<address>"       the end card: the line, the rule, the address
//   cap <at> <len> "<LINE>"                               a line over the picture, in the black under the band
const ORANGE = '#FF5A1F'

export function cardHtml(c, { W, H, band, font, esc }) {
  const u = Math.min(W, H) / 1080 // a pixel at 1080 across the short side
  const [, BH] = band
  const bar = (H - BH) / 2 // the black under the band
  const line = (cls, text, size, extra = '') => `<div class="${cls}" style="font-size:${size * u}px;${extra}">${esc(String(text).toUpperCase())}</div>`
  const css = `@font-face{font-family:X;font-weight:400;src:url(${font('OpenSans-Regular.ttf')})}
@font-face{font-family:X;font-weight:600;src:url(${font('OpenSans-Semibold.ttf')})}
*{margin:0;box-sizing:border-box}
html,body{width:${W}px;height:${H}px;background:${c.kind === 'caption' ? 'transparent' : '#000'};overflow:hidden}
body{font-family:X;color:#fff;position:relative;-webkit-font-smoothing:antialiased}
.mid{position:absolute;left:0;right:0;top:0;bottom:0;display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center}
.t{font-weight:400;letter-spacing:.32em;padding-left:.32em;line-height:1.7;max-width:${W - 120 * u}px}
.big{font-weight:600}
.rule{width:${64 * u}px;height:${Math.max(2, 3 * u)}px;background:${ORANGE};margin:${34 * u}px 0}
.cap{position:absolute;left:0;right:0;top:${H - bar}px;height:${bar}px;display:flex;align-items:center;justify-content:center}
.cap.up{top:${H - bar}px;height:${Math.min(bar, 300 * u)}px}`
  let body = ''
  if (c.kind === 'title') body = `<div class="mid">${line(c.size > 40 ? 't big' : 't', c.text, c.size || 30)}</div>`
  if (c.kind === 'end') body = `<div class="mid">${line('t', c.text, 28)}<div class="rule"></div>${line('t big', c.url, 40)}</div>`
  if (c.kind === 'caption') body = `<div class="cap${H > W ? ' up' : ''}">${line('t', c.text, H > W ? 30 : 26)}</div>`
  return `<!doctype html><html><head><meta charset="utf-8"><style>${css}</style></head><body>${body}</body></html>`
}
