// PNG in and out, with nothing but node's zlib: the screen layer of the animation audit reads the
// browser's screenshots (8-bit RGB or RGBA, not interlaced, as Chromium writes them) and writes
// its contact sheets (8-bit RGB). Pixels are { width, height, data: Uint8Array RGB }.
import zlib from 'node:zlib'

const SIG = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10])

export function decode(buf) {
  if (!buf.subarray(0, 8).equals(SIG)) throw new Error('not a PNG')
  let at = 8, width = 0, height = 0, depth = 0, type = 0, inter = 0
  const idat = []
  while (at < buf.length) {
    const len = buf.readUInt32BE(at), kind = buf.toString('latin1', at + 4, at + 8), body = buf.subarray(at + 8, at + 8 + len)
    if (kind === 'IHDR') { width = body.readUInt32BE(0); height = body.readUInt32BE(4); depth = body[8]; type = body[9]; inter = body[12] }
    else if (kind === 'IDAT') idat.push(body)
    else if (kind === 'IEND') break
    at += 12 + len
  }
  if (depth !== 8 || inter !== 0 || (type !== 2 && type !== 6)) throw new Error(`PNG kind not read here: depth ${depth} type ${type} interlace ${inter}`)
  const bpp = type === 6 ? 4 : 3, stride = width * bpp
  const raw = zlib.inflateSync(Buffer.concat(idat))
  const cur = new Uint8Array(stride), prev = new Uint8Array(stride)
  const data = new Uint8Array(width * height * 3)
  for (let y = 0; y < height; y++) {
    const f = raw[y * (stride + 1)], row = raw.subarray(y * (stride + 1) + 1, (y + 1) * (stride + 1))
    for (let i = 0; i < stride; i++) {
      const a = i >= bpp ? cur[i - bpp] : 0, b = prev[i], c = i >= bpp ? prev[i - bpp] : 0
      let v = row[i]
      if (f === 1) v += a
      else if (f === 2) v += b
      else if (f === 3) v += (a + b) >> 1
      else if (f === 4) { const p = a + b - c, pa = Math.abs(p - a), pb = Math.abs(p - b), pc = Math.abs(p - c); v += pa <= pb && pa <= pc ? a : pb <= pc ? b : c }
      cur[i] = v & 255
    }
    for (let x = 0; x < width; x++) for (let k = 0; k < 3; k++) data[(y * width + x) * 3 + k] = cur[x * bpp + k]
    prev.set(cur)
  }
  return { width, height, data }
}

const CRC = (() => { const t = new Int32Array(256); for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; t[n] = c } return t })()
const crc = (b) => { let c = -1; for (const x of b) c = CRC[(c ^ x) & 255] ^ (c >>> 8); return (c ^ -1) >>> 0 }
const chunk = (kind, body) => {
  const len = Buffer.alloc(4); len.writeUInt32BE(body.length)
  const kb = Buffer.from(kind, 'latin1'), c = Buffer.alloc(4); c.writeUInt32BE(crc(Buffer.concat([kb, body])))
  return Buffer.concat([len, kb, body, c])
}

export function encode({ width, height, data }) {
  const ihdr = Buffer.alloc(13)
  ihdr.writeUInt32BE(width, 0); ihdr.writeUInt32BE(height, 4); ihdr[8] = 8; ihdr[9] = 2
  const raw = Buffer.alloc(height * (width * 3 + 1))
  for (let y = 0; y < height; y++) Buffer.from(data.buffer, data.byteOffset + y * width * 3, width * 3).copy(raw, y * (width * 3 + 1) + 1)
  return Buffer.concat([SIG, chunk('IHDR', ihdr), chunk('IDAT', zlib.deflateSync(raw, { level: 6 })), chunk('IEND', Buffer.alloc(0))])
}

// a picture of `w` by `h` filled with `rgb`
export const blank = (w, h, rgb = [24, 24, 24]) => { const data = new Uint8Array(w * h * 3); for (let i = 0; i < w * h; i++) data.set(rgb, i * 3); return { width: w, height: h, data } }

// `src` scaled to `w` by `h` (box filter) and put at (x, y) in `dst`
export function paste(dst, src, x0, y0, w, h) {
  const sx = src.width / w, sy = src.height / h
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const ax = Math.floor(x * sx), ay = Math.floor(y * sy), bx = Math.max(ax + 1, Math.floor((x + 1) * sx)), by = Math.max(ay + 1, Math.floor((y + 1) * sy))
    let r = 0, g = 0, b = 0, n = 0
    for (let yy = ay; yy < by; yy++) for (let xx = ax; xx < bx; xx++) { const i = (yy * src.width + xx) * 3; r += src.data[i]; g += src.data[i + 1]; b += src.data[i + 2]; n++ }
    const o = ((y0 + y) * dst.width + x0 + x) * 3
    dst.data[o] = r / n; dst.data[o + 1] = g / n; dst.data[o + 2] = b / n
  }
}

// an outline of a box in `img`
export function rect(img, x0, y0, x1, y1, rgb) {
  const put = (x, y) => { if (x >= 0 && y >= 0 && x < img.width && y < img.height) img.data.set(rgb, (y * img.width + x) * 3) }
  for (let x = Math.round(x0); x <= x1; x++) { put(x, Math.round(y0)); put(x, Math.round(y1)) }
  for (let y = Math.round(y0); y <= y1; y++) { put(Math.round(x0), y); put(Math.round(x1), y) }
}

// grey levels (0..255) of a picture, as a Float32Array width*height
export const grey = (img) => { const g = new Float32Array(img.width * img.height); for (let i = 0; i < g.length; i++) g[i] = 0.299 * img.data[i * 3] + 0.587 * img.data[i * 3 + 1] + 0.114 * img.data[i * 3 + 2]; return g }
