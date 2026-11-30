# Car-building kit on top of hwm.Kit (see cars.py, CARS.md).
#
# A car body is one parametric surface: sections at constant x (x forward, y left, z up), each
# running from the centre of the roof (u = 0) over the roof rail (u ~ 1) down the glass to the
# waist (u = 2) and down the body side to the sill (u = 3). Panels, windows, door apertures and
# wheel arches are 2D regions in (x, u), triangulated with a constrained Delaunay triangulation
# (which also does the booleans: region minus holes) and mapped onto the surface. The flat nose
# and tail are "caps" with their own (y, z) regions. Boundaries of regions come back as chains so
# flanges, rubber seals, lamp bowls and arch liners can be swept along them.
#
# CarKit.finish() is hwm.Kit.finish() plus: per-object atlas density, wheels moved away for the
# occlusion bake, a "see-through" bake (glass and lamp lenses show what is behind them, painted on),
# decals placed by model-space position (number plates, wheel trims, lettering), posed previews
# with back-face culling and tinted paint.
import bpy, bmesh, math, os, struct, json
import numpy as np
from mathutils import Vector, Matrix, Euler
from mathutils.geometry import delaunay_2d_cdt
import hwm

PI = math.pi
DEBUG = False


def clamp(t, a=0.0, b=1.0):
    return a if t < a else b if t > b else t


def smooth(t):
    t = clamp(t)
    return t * t * (3 - 2 * t)


def srgb(hexv):
    """0xRRGGBB -> linear rgb."""
    out = []
    for sh in (16, 8, 0):
        c = ((hexv >> sh) & 255) / 255.0
        out.append(c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4)
    return tuple(out)


class Prof:
    """Piecewise-linear profile with its corners rounded over +-r."""

    def __init__(self, pts, r=0.06, lo=-4.0, hi=4.0, n=4001):
        pts = sorted(pts)
        xs = np.linspace(lo, hi, n)
        ys = np.interp(xs, [p[0] for p in pts], [p[1] for p in pts])
        w = int(round(r / ((hi - lo) / (n - 1))))
        if w >= 1:
            ker = np.ones(2 * w + 1) / (2 * w + 1)
            pad = np.pad(ys, (4 * w, 4 * w), mode="edge")
            ys = np.convolve(np.convolve(pad, ker, "same"), ker, "same")[4 * w:-4 * w]
        self.xs, self.ys = xs, ys

    def __call__(self, x):
        return float(np.interp(x, self.xs, self.ys))


def round_poly(pts, r=0.03, step=0.05, us=0.55):
    """Closed polygon through `pts` (a, b) with rounded corners and edges cut into short pieces.
    Distances are measured with b scaled by `us`. `r` may be a list, one radius per corner."""
    n = len(pts)
    rs = r if isinstance(r, (list, tuple)) else [r] * n
    P = [Vector((p[0], p[1] * us)) for p in pts]
    out = []
    for i in range(n):
        p, a, b = P[i], P[i - 1], P[(i + 1) % n]
        da, db = (a - p), (b - p)
        rr = min(rs[i], da.length * 0.45, db.length * 0.45)
        if rr < 1e-4:
            corner = [p]
        else:
            s, e = p + da.normalized() * rr, p + db.normalized() * rr
            corner = [(1 - t) ** 2 * s + 2 * t * (1 - t) * p + t * t * e for t in (0, 0.25, 0.5, 0.75, 1)]
        out.append(corner)
    res = []
    for i in range(n):
        res += out[i]
        a, b = out[i][-1], out[(i + 1) % n][0]
        k = int(math.ceil((b - a).length / step))
        for j in range(1, k):
            res.append(a + (b - a) * (j / k))
    return [(p.x, p.y / us) for p in res]


class Surf:
    sign = 1.0

    def P(self, a, b, off=0.0):
        p = self.pos(a, b)
        if off:
            p = p + self.N(a, b) * off
        return p

    def N(self, a, b):
        e = 2e-3
        n = (self.pos(a + e, b) - self.pos(a - e, b)).cross(self.pos(a, b + e) - self.pos(a, b - e))
        if n.length < 1e-12:
            return Vector((0, 0, 1))
        return n.normalized() * self.sign

    def cdt(self, a, b):
        return (a, b)

    def inv(self, c0, c1):
        return (c0, c1)

    def centre(self, a, b):
        return False


class Body(Surf):
    """The body surface. See the head of this file."""
    US = [0, 0.3, 0.6, 0.8, 0.9, 1.0, 1.1, 1.2, 1.47, 1.73, 2.0, 2.06, 2.3, 2.6, 2.86, 3.0]

    def __init__(self, xr, xf, W2, top, belt, wr, z0=0.2, crown=0.03, rf=0.05, sh=0.05, inset=0.03, shoulder=0.008, barrel=0.012, tuck=0.05,
                 front=None, rear=None, wheels=(), flare=0.012, flare_w=0.05, dx=0.115, glass_bow=0.0, keys=()):
        self.xr, self.xf, self.W2, self.top, self.belt, self.wr, self.z0 = xr, xf, W2, top, belt, wr, z0
        self.crown, self.rf, self.sh, self.inset, self.shoulder, self.barrel, self.tuck = crown, rf, sh, inset, shoulder, barrel, tuck
        d = dict(rc=0.3, pc=0.85, n=2.5, bulge=0.05, rake=0.0, df=0.45, zref=0.6)
        self.front = dict(d, **(front or {}))
        self.rear = dict(d, **(rear or {}))
        self.wheels, self.flare, self.flare_w = wheels, flare, flare_w
        self.glass_bow = glass_bow
        hmax = max(top(x) - crown - belt(x) for x in np.linspace(xr, xf, 200))
        self.hmax = hmax
        self.tumble = (W2 - shoulder - barrel - inset - wr) / max(hmax - sh, 0.05)
        self._sec = {}
        # stations
        n = int(round((xf - xr) / dx))
        xs = set(round(xr + (xf - xr) * i / n, 4) for i in range(n + 1))
        for e in (0.02, 0.045, 0.125, 0.21):
            xs.add(round(xf - e, 4))
            xs.add(round(xr + e, 4))
        for xk in keys:             # extra stations where the roof line bends sharply
            if xr + 0.03 < xk < xf - 0.03:
                xs.add(round(xk, 4))
        xs = sorted(xs)
        self.xs = [x for i, x in enumerate(xs) if i == 0 or x - xs[i - 1] > 0.018 or x in (xr, xf)]
        # arc-length table for the triangulation plane
        self.tx = np.linspace(xr - 0.1, xf + 0.1, int((xf - xr + 0.2) / 0.01) + 1)
        self.tu = np.linspace(-0.2, 3.3, 71)
        tab = np.zeros((len(self.tx), len(self.tu)))
        i0 = int(np.argmin(np.abs(self.tu)))
        for i, x in enumerate(self.tx):
            xx = clamp(x, xr, xf)
            pts = [self.F0(xx, u) for u in self.tu]
            acc = 0.0
            row = [0.0]
            for j in range(1, len(pts)):
                acc += (pts[j] - pts[j - 1]).length
                row.append(acc)
            tab[i] = np.array(row) - row[i0]
        self.tab = tab

    def centre(self, x, u):
        return abs(u) < 1e-4

    def N(self, x, u):
        e = 2e-3
        x0, x1 = max(x - e, self.xr), min(x + e, self.xf)       # one-sided at the ends of the body
        n = (self.pos(x1, u) - self.pos(x0, u)).cross(self.pos(x, u + e) - self.pos(x, u - e))
        if n.length < 1e-12:
            return Vector((0, 0, 1))
        return n.normalized()

    # ---- sections
    def plan(self, x):
        p = 1.0
        for e, sgn in ((self.front, 1.0), (self.rear, -1.0)):
            xe = self.xf if sgn > 0 else self.xr
            t = (sgn * (x - xe) + e["rc"]) / e["rc"]
            if t > 0:
                tc = (1 - e["pc"] ** e["n"]) ** (1 / e["n"])
                p = min(p, (1 - (min(t, 1.0) * tc) ** e["n"]) ** (1 / e["n"]))
        return p

    def sect(self, x):
        key = round(x, 5)
        s = self._sec.get(key)
        if s is None:
            zt = self.top(x)
            wbx = self.W2 * self.plan(x) - self.shoulder - self.barrel
            zr = zt - self.crown
            zb = min(self.belt(x), zr - self.sh)
            h = zr - zb
            yr = max(wbx - self.inset - self.tumble * (h - self.sh), 0.12)
            rfa = min(self.rf, yr * 0.5)
            A = (yr - rfa, zr)
            K = (yr, zr - 2 * self.crown * rfa / max(A[0], 0.05))
            dy, dz = wbx - K[0], zb - K[1]
            l = math.hypot(dy, dz)
            rfb = min(self.rf, 0.45 * l)
            B = (K[0] + dy / l * rfb, K[1] + dz / l * rfb)
            s = (zt, A, K, B, wbx, zb)
            if len(self._sec) < 200000:
                self._sec[key] = s
        return s

    def F0(self, x, u):
        zt, A, K, B, wbx, zb = self.sect(x)
        if u <= 0.8:
            t = u / 0.8
            return Vector((x, A[0] * t, zt - (zt - A[1]) * t * t))
        if u <= 1.2:
            t = (u - 0.8) / 0.4
            a, b, c = (1 - t) ** 2, 2 * t * (1 - t), t * t
            return Vector((x, a * A[0] + b * K[0] + c * B[0], a * A[1] + b * K[1] + c * B[1]))
        if u <= 2.0:
            t = (u - 1.2) / 0.8
            bow = self.glass_bow * math.sin(PI * t) * clamp((B[1] - zb) / 0.3)
            return Vector((x, B[0] + (wbx - B[0]) * t + bow, B[1] + (zb - B[1]) * t))
        s = u - 2.0
        z = zb + (self.z0 - zb) * s
        y = wbx + self.shoulder * smooth(s / 0.07) + self.barrel * math.sin(PI * min(s, 1.0)) - self.tuck * smooth((s - 0.78) / 0.22)
        return Vector((x, y, z))

    def D(self, p):
        x, y, z = p
        for e, sgn in ((self.front, 1.0), (self.rear, -1.0)):
            xe = self.xf if sgn > 0 else self.xr
            f = smooth((sgn * (x - xe) + e["df"]) / e["df"])
            if f > 0:
                yy = min(abs(y) / (self.W2 * e["pc"]), 1.0)
                x += sgn * f * (e["bulge"] * (1 - yy * yy) + e["rake"] * (e["zref"] - z))
        if self.flare and abs(y) > 0.45 * self.W2:
            for (xa, r, Ra) in self.wheels:
                d = math.hypot(x - xa, z - r)
                if d < Ra + 4 * self.flare_w:
                    g = 1.0 if d <= Ra else math.exp(-((d - Ra) / self.flare_w) ** 2)
                    y += math.copysign(self.flare * g, y)
        return Vector((x, y, z))

    def pos(self, x, u):
        return self.D(self.F0(x, u))

    # ---- side-view helpers
    def u_side(self, x, z):
        """u of the point at height z on the side of the body at x."""
        zt, A, K, B, wbx, zb = self.sect(x)
        if z <= zb:
            return min(2.0 + (zb - z) / (zb - self.z0), 4.0)
        if z < B[1]:
            return 1.2 + 0.8 * (B[1] - z) / (B[1] - zb)
        return 1.2

    def side(self, x, z, off=0.0):
        return self.P(x, self.u_side(x, z), off)

    def xz_poly(self, pts, step=0.03):
        out = []
        n = len(pts)
        for i in range(n):
            a, b = Vector(pts[i]), Vector(pts[(i + 1) % n])
            k = max(1, int(math.ceil((b - a).length / step)))
            for j in range(k):
                p = a + (b - a) * (j / k)
                out.append((p.x, self.u_side(p.x, p.y)))
        return out

    def xz_circle(self, xc, zc, R, n=36):
        return [(xc + R * math.cos(i / n * 2 * PI), self.u_side(xc + R * math.cos(i / n * 2 * PI), zc + R * math.sin(i / n * 2 * PI))) for i in range(n)]

    def rect(self, x0, x1, u0, u1, r=0.03, step=0.05):
        return round_poly([(x0, u0), (x1, u0), (x1, u1), (x0, u1)], r, step)

    # ---- triangulation plane: (x, arc length from the centre line)
    def _row(self, x):
        f = (clamp(x, self.tx[0], self.tx[-1]) - self.tx[0]) / (self.tx[1] - self.tx[0])
        i = min(int(f), len(self.tx) - 2)
        t = f - i
        return self.tab[i] * (1 - t) + self.tab[i + 1] * t

    def cdt(self, x, u):
        row = self._row(x)
        if u > self.tu[-1]:
            return (x, float(row[-1] + (u - self.tu[-1]) * 0.6))
        if u < self.tu[0]:
            return (x, float(row[0] + (u - self.tu[0]) * 0.6))
        return (x, float(np.interp(u, self.tu, row)))

    def inv(self, x, s):
        return (x, float(np.interp(s, self._row(x), self.tu)))

    def lattice(self, a0, a1, b0, b1, grid=1.0):
        xs = [x for x in self.xs if a0 - 1e-6 <= x <= a1 + 1e-6]
        us = [u for u in self.US if b0 - 1e-6 <= u <= b1 + 1e-6]
        if grid >= 2:
            xs = xs[::2]
            us = [u for u in us if u in (0, 0.6, 1.0, 1.2, 1.73, 2.0, 2.06, 2.6, 3.0)]
        out = []
        for x in xs:
            last = None
            for u in us:
                p = self.F0(x, u)
                if last is None or (p - last).length > (0.011 if u <= 1.2 else 0.03):
                    out.append((x, u))
                    last = p
        return out


class Cap(Surf):
    """The flat (slightly bowed, raked) nose or tail face: parameters are (y, z)."""

    def __init__(self, body, end):
        self.body, self.end = body, end
        self.x = body.xf if end > 0 else body.xr
        self.sign = float(end)

    def pos(self, y, z):
        return self.body.D(Vector((self.x, y, z)))

    def centre(self, y, z):
        return abs(y) < 1e-4

    def outline(self, n=48, zmin=None):
        """Half outline (y >= 0) of the section at the end, closed down the centre line."""
        pts = [self.body.F0(self.x, 3.0 * i / n) for i in range(n + 1)]
        out = [(p.y, p.z) for p in pts]
        out.append((0.0, self.body.z0))
        return out

    def lattice(self, a0, a1, b0, b1, grid=1.0):
        st = 0.09 * grid
        out = []
        for i in range(int((a1 - a0) / st) + 2):
            for j in range(int((b1 - b0) / st) + 2):
                out.append((a0 + i * st if i else max(a0, 0.0), b0 + j * st))
        return out


class Buf:
    def __init__(self):
        self.v, self.f = [], []
        self.n = {}             # vertex index -> exact surface normal, where it is known

    def vert(self, p, n=None):
        self.v.append(Vector(p))
        if n is not None:
            self.n[len(self.v) - 1] = Vector(n)
        return len(self.v) - 1

    def face(self, idx, mat=0):
        self.f.append((tuple(idx), mat))

    def face_facing(self, idx, want, mat=0):
        """Adds a face wound so that its normal has a positive dot product with `want`."""
        a, b, c = self.v[idx[0]], self.v[idx[1]], self.v[idx[-1]]
        n = (b - a).cross(c - a)
        if len(idx) == 4 and n.length < 1e-12:
            n = (self.v[idx[2]] - a).cross(c - a)
        if n.dot(want) < 0:
            idx = idx[::-1]
        self.f.append((tuple(idx), mat))


# ---------------------------------------------------------------------------------------------
# lettering (number plates, POLICE)
# ---------------------------------------------------------------------------------------------
_O = [[(1, 0), (0, 1), (0, 5), (1, 6), (3, 6), (4, 5), (4, 1), (3, 0), (1, 0)]]
GLYPHS = {
    "A": [[(0, 0), (0, 4.5), (1.5, 6), (2.5, 6), (4, 4.5), (4, 0)], [(0, 2.2), (4, 2.2)]],
    "B": [[(0, 0), (0, 6), (3, 6), (4, 5), (4, 4), (3, 3.1), (0, 3.1)], [(3, 3.1), (4, 2.2), (4, 1), (3, 0), (0, 0)]],
    "C": [[(4, 5), (3, 6), (1, 6), (0, 5), (0, 1), (1, 0), (3, 0), (4, 1)]],
    "D": [[(0, 0), (0, 6), (3, 6), (4, 5), (4, 1), (3, 0), (0, 0)]],
    "E": [[(4, 6), (0, 6), (0, 0), (4, 0)], [(0, 3.1), (3, 3.1)]],
    "F": [[(4, 6), (0, 6), (0, 0)], [(0, 3.1), (3, 3.1)]],
    "G": [[(4, 5), (3, 6), (1, 6), (0, 5), (0, 1), (1, 0), (3, 0), (4, 1), (4, 2.8), (2.2, 2.8)]],
    "H": [[(0, 0), (0, 6)], [(4, 0), (4, 6)], [(0, 3.1), (4, 3.1)]],
    "I": [[(2, 0), (2, 6)]],
    "J": [[(4, 6), (4, 1), (3, 0), (1, 0), (0, 1)]],
    "K": [[(0, 0), (0, 6)], [(4, 6), (0, 2.4)], [(1.5, 3.5), (4, 0)]],
    "L": [[(0, 6), (0, 0), (4, 0)]],
    "M": [[(0, 0), (0, 6), (2, 3), (4, 6), (4, 0)]],
    "N": [[(0, 0), (0, 6), (4, 0), (4, 6)]],
    "O": _O,
    "P": [[(0, 0), (0, 6), (3, 6), (4, 5), (4, 3.8), (3, 2.8), (0, 2.8)]],
    "R": [[(0, 0), (0, 6), (3, 6), (4, 5), (4, 3.8), (3, 2.8), (0, 2.8)], [(2, 2.8), (4, 0)]],
    "S": [[(4, 5), (3, 6), (1, 6), (0, 5), (0, 4), (1, 3.1), (3, 3.1), (4, 2.2), (4, 1), (3, 0), (1, 0), (0, 1)]],
    "T": [[(0, 6), (4, 6)], [(2, 6), (2, 0)]],
    "U": [[(0, 6), (0, 1), (1, 0), (3, 0), (4, 1), (4, 6)]],
    "V": [[(0, 6), (2, 0), (4, 6)]],
    "W": [[(0, 6), (1, 0), (2, 4), (3, 0), (4, 6)]],
    "X": [[(0, 0), (4, 6)], [(0, 6), (4, 0)]],
    "Y": [[(0, 6), (2, 3), (4, 6)], [(2, 3), (2, 0)]],
    "Z": [[(0, 6), (4, 6), (0, 0), (4, 0)]],
    "0": _O,
    "1": [[(1, 4.8), (2.2, 6), (2.2, 0)]],
    "2": [[(0, 5), (1, 6), (3, 6), (4, 5), (4, 3.8), (0, 0), (4, 0)]],
    "3": [[(0, 5), (1, 6), (3, 6), (4, 5), (4, 4), (3, 3.1), (1.6, 3.1)], [(3, 3.1), (4, 2.2), (4, 1), (3, 0), (1, 0), (0, 1)]],
    "4": [[(3, 0), (3, 6), (0, 1.8), (4, 1.8)]],
    "5": [[(4, 6), (0, 6), (0, 3.4), (3, 3.4), (4, 2.5), (4, 1), (3, 0), (1, 0), (0, 1)]],
    "6": [[(4, 5), (3, 6), (1, 6), (0, 5), (0, 1), (1, 0), (3, 0), (4, 1), (4, 2.5), (3, 3.4), (0, 3.4)]],
    "7": [[(0, 6), (4, 6), (1.5, 0)]],
    "8": [[(1, 3.1), (0, 4), (0, 5), (1, 6), (3, 6), (4, 5), (4, 4), (3, 3.1), (1, 3.1), (0, 2.2), (0, 1), (1, 0), (3, 0), (4, 1), (4, 2.2), (3, 3.1)]],
    "9": [[(0, 1), (1, 0), (3, 0), (4, 1), (4, 5), (3, 6), (1, 6), (0, 5), (0, 3.5), (1, 2.6), (4, 2.6)]],
}


def text_image(text, w, h, fg, bg, char_h=0.72, stroke=0.13, alpha_bg=1.0, border=0.0):
    """Lettering as an (h, w, 4) array, top row first. Sizes are fractions of the height."""
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    px = xx / h            # in units of the image height
    py = 1.0 - (yy + 0.5) / h
    px = (xx + 0.5) / h
    ch = char_h
    cw = ch * 4.0 / 6.0 * 1.04
    gap = ch * 0.14
    widths = [cw * (0.40 if c == " " else 0.36 if c in "I1" else 1.0) for c in text]
    total = sum(widths) + gap * (len(text) - 1)
    x = (w / h - total) / 2
    dist = np.full((h, w), 9.0, dtype=np.float32)
    for c, wd in zip(text, widths):
        if c != " ":
            sx = cw / 4.0
            ox = x - (cw - wd) / 2
            for stroke_pts in GLYPHS[c]:
                for (a, b) in zip(stroke_pts[:-1], stroke_pts[1:]):
                    ax, ay = ox + a[0] * sx, (1 - ch) / 2 + a[1] / 6.0 * ch
                    bx, by = ox + b[0] * sx, (1 - ch) / 2 + b[1] / 6.0 * ch
                    dx, dy = bx - ax, by - ay
                    t = np.clip(((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy + 1e-9), 0, 1)
                    dist = np.minimum(dist, np.hypot(px - ax - t * dx, py - ay - t * dy))
        x += wd + gap
    aa = 1.0 / h
    ink = np.clip((stroke * ch / 2 - dist) / aa + 0.5, 0, 1)
    img = np.zeros((h, w, 4), dtype=np.float32)
    for k in range(3):
        img[:, :, k] = bg[k] * (1 - ink) + fg[k] * ink
    img[:, :, 3] = np.maximum(ink, alpha_bg)
    if border > 0:
        e = np.minimum(np.minimum(px, w / h - px), np.minimum(py, 1 - py))
        m = (e < border)
        img[m, :3] = fg
    return img


def wheel_image(style, n=160):
    """Wheel face seen square-on, (n, n, 4); alpha is 0 outside the rim."""
    yy, xx = np.mgrid[0:n, 0:n].astype(np.float32)
    x = (xx + 0.5) / n * 2 - 1
    y = (yy + 0.5) / n * 2 - 1
    r = np.hypot(x, y)
    a = np.arctan2(y, x)
    img = np.zeros((n, n, 4), dtype=np.float32)

    def sm(v, lo, hi):
        t = np.clip((v - lo) / (hi - lo), 0, 1)
        return t * t * (3 - 2 * t)

    def put(col, m):
        for k in range(3):
            img[:, :, k] = img[:, :, k] * (1 - m) + col[k] * m
    aa = 2.5 / n
    shade = 0.80 + 0.20 * np.clip(1.2 - r, 0, 1)        # the same all the way round: the wheel spins
    if style == "trim":           # steel wheel with a silver plastic trim
        put((0.50, 0.51, 0.53), 1.0)
        img[:, :, :3] *= shade[:, :, None]
        k = 12
        ang = np.abs(((a / (2 * PI) * k) % 1.0) - 0.5)
        slot = (1 - sm(ang, 0.16, 0.16 + aa * 3)) * sm(r, 0.60, 0.60 + aa) * (1 - sm(r, 0.84, 0.84 + aa))
        put((0.025, 0.025, 0.028), slot)
        put((0.30, 0.31, 0.33), sm(r, 0.26, 0.26 + aa) * (1 - sm(r, 0.29, 0.29 + aa)))
        put((0.30, 0.31, 0.33), sm(r, 0.90, 0.90 + aa) * (1 - sm(r, 0.93, 0.93 + aa)))
    elif style == "steel":        # plain painted steel wheel with a small hub cap
        put((0.12, 0.12, 0.13), 1.0)
        img[:, :, :3] *= shade[:, :, None]
        k = 8
        for i in range(k):
            cx, cy = 0.62 * math.cos(i / k * 2 * PI), 0.62 * math.sin(i / k * 2 * PI)
            put((0.01, 0.01, 0.012), 1 - sm(np.hypot(x - cx, y - cy), 0.10, 0.10 + aa))
        put((0.07, 0.07, 0.075), sm(r, 0.86, 0.86 + aa))
        hub = 1 - sm(r, 0.34, 0.34 + aa)
        put((0.55, 0.56, 0.58), hub)
        put((0.75, 0.76, 0.78), hub * (1 - sm(np.hypot(x + 0.08, y + 0.1), 0.05, 0.22)))
    else:                         # alloy: `style` = ("alloy", spokes, spoke width)
        _, k, wd = style
        put((0.018, 0.018, 0.02), 1.0)
        ang = np.abs(((a / (2 * PI) * k) % 1.0) - 0.5) * (2 * PI / k) * r     # distance from the spoke centre line
        spoke = (1 - sm(ang, wd * (0.55 + 0.6 * r), wd * (0.55 + 0.6 * r) + aa))
        m = np.maximum(np.maximum(spoke, sm(r, 0.86, 0.86 + aa)), 1 - sm(r, 0.26, 0.26 + aa))
        put((0.62, 0.63, 0.65), m)
        img[:, :, :3] *= (shade * (0.9 + 0.1 * sm(r, 0.3, 0.9)))[:, :, None]
        for i in range(k):
            cx, cy = 0.15 * math.cos((i + 0.5) / k * 2 * PI), 0.15 * math.sin((i + 0.5) / k * 2 * PI)
            put((0.05, 0.05, 0.055), 1 - sm(np.hypot(x - cx, y - cy), 0.03, 0.03 + aa))
        put((0.2, 0.2, 0.21), 1 - sm(r, 0.07, 0.07 + aa))
    img[:, :, 3] = 1 - sm(r, 0.985, 0.985 + aa)
    return img


# ---------------------------------------------------------------------------------------------
class CarKit(hwm.Kit):
    def __init__(self, scene):
        super().__init__(scene)
        self.dens = 1.0
        self.see = {}       # material name -> (how much of what is behind shows 0-1, brightening)
        self.decals = []
        self.marks = {}     # name -> [points]: lamp positions and the like, written to the .json
        self.info = {}      # anything else for the .json
        # A script whose parts turn about other axes than the upright, or hang one off another
        # (assets/plant.py: a skip that tips, an excavator's arm), poses its previews itself:
        # pose_fn(part, the view's pose) -> a 4x4 matrix for that part, or None for the usual
        # turn about z through its pivot.
        self.pose_fn = None

    def _add(self, name, bm, mat, loc=(0, 0, 0), rot=(0, 0, 0), smooth=True):
        ob = super()._add(name, bm, mat, loc, rot, smooth)
        ob["dens"] = self.dens
        return ob

    def part_pivot(self, name, pivot):
        self.pivots[name] = Vector(pivot)
        self.pivots[name + "_paint"] = Vector(pivot)

    # ---- materials
    def mat_body(self, name, base, dirt=0.25, dirt_z=(0.18, 0.55), mottle=0.03, rough=0.4, stripe=None):
        """Paint: flat colour, fine mottle, road dirt fading up from the sills. `stripe` =
        (colour, z0, z1, min |y|) paints a band along the sides."""
        if name in self.mats:
            return self.mats[name]
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        nt = m.node_tree
        b = nt.nodes["Principled BSDF"]
        b.inputs["Roughness"].default_value = rough
        P = self._pos(nt)
        rgb = nt.nodes.new("ShaderNodeRGB")
        rgb.outputs[0].default_value = (base[0], base[1], base[2], 1.0)
        out = rgb.outputs[0]
        sep = nt.nodes.new("ShaderNodeSeparateXYZ")
        nt.links.new(P, sep.inputs[0])
        if stripe is not None:
            col, z0, z1, ymin = stripe
            a = self._mul(nt, self._range(nt, sep.outputs["Z"], z0 - 0.002, z0 + 0.002, 0.0, 1.0), self._range(nt, sep.outputs["Z"], z1 - 0.002, z1 + 0.002, 1.0, 0.0))
            ab = nt.nodes.new("ShaderNodeMath")
            ab.operation = "ABSOLUTE"
            nt.links.new(sep.outputs["Y"], ab.inputs[0])
            a = self._mul(nt, a, self._range(nt, ab.outputs[0], ymin, ymin + 0.004, 0.0, 1.0))
            g = nt.nodes.get("geo")
            sn = nt.nodes.new("ShaderNodeSeparateXYZ")
            nt.links.new(g.outputs["True Normal"], sn.inputs[0])
            an = nt.nodes.new("ShaderNodeMath")
            an.operation = "ABSOLUTE"
            nt.links.new(sn.outputs["Y"], an.inputs[0])
            a = self._mul(nt, a, self._range(nt, an.outputs[0], 0.60, 0.62, 0.0, 1.0))      # sides only
            out = self._mix(nt, out, col, a)
        if mottle > 0:
            out = self._scale(nt, out, self._range(nt, self._noise(nt, P, 60.0, 3.0), 0.3, 0.7, 1.0 - mottle, 1.0 + mottle))
        if dirt > 0:
            n = self._range(nt, self._noise(nt, P, 7.0, 4.0, (0.5, 1.0, 1.0)), 0.3, 0.7, 0.6, 1.3)
            d = self._mul(nt, self._range(nt, sep.outputs["Z"], dirt_z[0], dirt_z[1], dirt, 0.0), n)
            out = self._mix(nt, out, (0.16, 0.13, 0.10), d)
        nt.links.new(out, b.inputs["Base Color"])
        self.mats[name] = m
        return m

    def mat_grad(self, name, low, high, z0, z1, rough=0.5, axis="Z", noise=0.0, bands=None):
        """Colour running from `low` at z0 to `high` at z1. `bands` = (period, amount, axis) adds
        fine ribbing (lamp lenses)."""
        if name in self.mats:
            return self.mats[name]
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        nt = m.node_tree
        b = nt.nodes["Principled BSDF"]
        b.inputs["Roughness"].default_value = rough
        P = self._pos(nt)
        sep = nt.nodes.new("ShaderNodeSeparateXYZ")
        nt.links.new(P, sep.inputs[0])
        rgb = nt.nodes.new("ShaderNodeRGB")
        rgb.outputs[0].default_value = (low[0], low[1], low[2], 1.0)
        out = self._mix(nt, rgb.outputs[0], high, self._range(nt, sep.outputs[axis], z0, z1, 0.0, 1.0))
        if noise > 0:
            out = self._scale(nt, out, self._range(nt, self._noise(nt, P, 2.5, 2.0), 0.3, 0.7, 1.0 - noise, 1.0 + noise))
        if bands is not None:
            per, amt, ax = bands
            w = nt.nodes.new("ShaderNodeTexWave")
            w.wave_type = "BANDS"
            w.bands_direction = ax
            w.inputs["Scale"].default_value = 0.314 / per
            nt.links.new(P, w.inputs["Vector"])
            out = self._scale(nt, out, self._range(nt, w.outputs[0], 0.0, 1.0, 1.0 - amt, 1.0 + amt))
        nt.links.new(out, b.inputs["Base Color"])
        self.mats[name] = m
        return m

    # ---- emitting geometry
    def emit(self, name, buf, mats, part=None, side=0, smooth=True, weld=True, dens=None, sharp=40):
        """side: 0 = this and its mirror image in y, 1 = as built, -1 = the mirror image only."""
        bm = bmesh.new()
        if not isinstance(mats, (list, tuple)):
            mats = [mats]
        lay = bm.verts.layers.float_vector.new("an") if buf.n else None
        for sgn in ((1, -1) if side == 0 else (side,)):
            vs = [bm.verts.new((p.x, sgn * p.y, p.z)) for p in buf.v]
            for i, n in buf.n.items():
                vs[i][lay] = (n.x, sgn * n.y, n.z)
            for idx, mi in buf.f:
                if len(set(idx)) < 3:
                    continue
                try:
                    f = bm.faces.new([vs[i] for i in (idx if sgn > 0 else idx[::-1])])
                    f.material_index = mi
                except ValueError:
                    pass
        if weld:
            bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=1e-4)
        keep, self.part = self.part, part or self.part
        d0 = self.dens
        if dens is not None:
            self.dens = dens
        ob = self._add(name, bm, mats[0], smooth=smooth)
        for m in mats[1:]:
            ob.data.materials.append(m)
        if smooth:
            self.sharp(ob, sharp)
        if buf.n:
            self.exact_normals(ob.data)
        self.part, self.dens = keep, d0
        return ob

    def exact_normals(self, me):
        """Shades with the surface normals stored in the vertex attribute `an` (where set), so a
        panel looks as smooth as the surface it was cut from however it was triangulated."""
        an = me.attributes.get("an")
        if an is None:
            return
        cn = [c.vector.copy() for c in me.corner_normals]
        out = []
        for li, loop in enumerate(me.loops):
            v = an.data[loop.vertex_index].vector
            out.append(tuple(v.normalized()) if v.length_squared > 0.25 else tuple(cn[li]))
        me.normals_split_custom_set(out)

    def panel(self, name, surf, outer, holes=(), mat=None, part=None, off=0.0, flip=False, side=0, grid=1.0, dens=None, build=True, dmin=0.012):
        """Triangulates `outer` minus `holes` ([(polygon, kind)]) on `surf` and emits it. Returns
        {kind: [chain]}: the region's boundary, split by which polygon each edge lies on ('outer'
        or the hole's kind). A chain is a dict with pts (parameters), P, N, B (position, surface
        normal, in-surface direction pointing out of the region) and closed."""
        polys = [outer] + [h[0] for h in holes]
        kinds = ["outer"] + [h[1] for h in holes]
        pts, faces, segs, seg_poly = [], [], [], []
        params = []
        for pi, poly in enumerate(polys):
            c = [surf.cdt(a, b) for (a, b) in poly]
            poly = list(poly)
            if sum(c[i][0] * c[(i + 1) % len(c)][1] - c[(i + 1) % len(c)][0] * c[i][1] for i in range(len(c))) < 0:
                c.reverse()             # the triangulator only fills anticlockwise faces
                poly.reverse()
            base = len(pts)
            faces.append(list(range(base, base + len(c))))
            pts += c
            params += list(poly)
            for i in range(len(c)):
                segs.append((c[i], c[(i + 1) % len(c)]))
                seg_poly.append(pi)
        S = np.array(segs, dtype=np.float64)          # (M, 2, 2)
        A, Bv = S[:, 0, :], S[:, 1, :] - S[:, 0, :]
        BB = (Bv * Bv).sum(1) + 1e-12

        def seg_dist(Q):                              # (N, 2) -> (N, M)
            d = Q[:, None, :] - A[None, :, :]
            t = np.clip((d * Bv[None]).sum(2) / BB[None], 0, 1)
            e = d - t[:, :, None] * Bv[None]
            return np.sqrt((e * e).sum(2))
        oa = [p[0] for p in outer]
        ob_ = [p[1] for p in outer]
        lat = surf.lattice(min(oa), max(oa), min(ob_), max(ob_), grid)
        if lat:
            Q = np.array([surf.cdt(a, b) for (a, b) in lat])
            ok = seg_dist(Q).min(1) >= dmin
            for (q, p, o) in zip(Q, lat, ok):
                if o:
                    pts.append((float(q[0]), float(q[1])))
                    params.append(p)
        res = delaunay_2d_cdt([Vector(p) for p in pts], [], faces, 0, 1e-6, True)
        rv, _, rf, ov, _, of = res
        if DEBUG:
            print("panel", name, "pts", len(pts), "faces", len(rf), "kept", sum(1 for o in of if len(o) == 1 and o[0] == 0), "in0", sum(1 for o in of if 0 in o))
        par = []
        for i, v in enumerate(rv):
            par.append(params[ov[i][0]] if ov[i] else surf.inv(v.x, v.y))
        tris = [tuple(f) for f, o in zip(rf, of) if len(o) == 1 and o[0] == 0]
        offf = off if callable(off) else (lambda a, b: off)
        buf = Buf()
        vmap, Pc, Nc = {}, {}, {}

        def P3(i):
            if i not in Pc:
                a, b = par[i]
                Nc[i] = surf.N(a, b)
                o = offf(a, b)
                Pc[i] = surf.pos(a, b) + Nc[i] * o if o else surf.pos(a, b)
            return Pc[i]
        edge_n = {}
        kept = []
        for t in tris:
            p0, p1, p2 = P3(t[0]), P3(t[1]), P3(t[2])
            n = (p1 - p0).cross(p2 - p0)
            if n.length < 1e-9:
                continue
            kept.append(t)
            for e in ((t[0], t[1], t[2]), (t[1], t[2], t[0]), (t[2], t[0], t[1])):
                edge_n[(e[0], e[1])] = e[2]
            want = Nc[t[0]] * (-1.0 if flip else 1.0)
            idx = []
            for i in (t if n.dot(want) > 0 else t[::-1]):
                if i not in vmap:
                    vmap[i] = buf.vert(Pc[i], Nc[i] * (-1.0 if flip else 1.0))
                idx.append(vmap[i])
            buf.face(idx)
        if build and buf.f:
            self.emit(name, buf, mat, part, side, dens=dens)
        # boundary chains
        bnd = [(a, b, c) for (a, b), c in edge_n.items() if (b, a) not in edge_n and not (surf.centre(*par[a]) and surf.centre(*par[b]))]
        out = {}
        if not bnd:
            return out
        mid = np.array([[(rv[a].x + rv[b].x) / 2, (rv[a].y + rv[b].y) / 2] for a, b, _ in bnd])
        dm = seg_dist(mid)
        sp = np.array(seg_poly)
        near = sp[dm.argmin(1)]
        by_kind = {}
        for (a, b, c), pi in zip(bnd, near):
            by_kind.setdefault(kinds[pi], []).append((a, b, c))
        for kind, edges in by_kind.items():
            nxt = {a: (b, c) for a, b, c in edges}
            has_prev = set(b for a, b, c in edges)
            starts = [a for a in nxt if a not in has_prev]
            used = set()
            chains = []
            for s in starts + list(nxt.keys()):
                if s in used or s not in nxt:
                    continue
                seq, thirds = [s], []
                cur = s
                closed = False
                while cur in nxt and cur not in used:
                    used.add(cur)
                    b, c = nxt[cur]
                    thirds.append(c)
                    if b == s:
                        closed = True
                        break
                    seq.append(b)
                    cur = b
                if len(seq) < 2:
                    continue
                n = len(seq)
                Ps = [P3(i) for i in seq]
                Ns = [Nc[i] for i in seq]
                eb = []
                for j in range(n if closed else n - 1):
                    a, b = Ps[j], Ps[(j + 1) % n]
                    be = Ns[j].cross(b - a)
                    if be.length < 1e-9:
                        be = Vector((0, 0, 1))
                    be.normalize()
                    if be.dot(P3(thirds[j]) - a) > 0:
                        be = -be
                    eb.append(be)
                Bs = []
                for j in range(n):
                    if closed:
                        e0, e1 = eb[j - 1], eb[j]
                    else:
                        e0, e1 = eb[max(j - 1, 0)], eb[min(j, n - 2)]
                    v = (e0 + e1)
                    if v.length < 1e-6:
                        v = e1.copy()
                    v.normalize()
                    Bs.append(v / max(v.dot(e1), 0.5))
                chains.append({"pts": [par[i] for i in seq], "P": Ps, "N": Ns, "B": Bs, "closed": closed})
            out[kind] = chains
        return out

    def strip(self, name, chains, section, mat, part=None, side=0, flip=False, dens=None, fan=False):
        """Sweeps `section` [(b, n)] along boundary chains: b is distance into the opening, n is
        height along the surface normal. Faces look towards the opening / outwards."""
        if not chains:
            return None
        buf = Buf()
        for ch in chains:
            n = len(ch["P"])
            rings = []
            for j in range(n):
                rings.append([buf.vert(ch["P"][j] + ch["B"][j] * s[0] + ch["N"][j] * s[1]) for s in section])
            for j in range(n if ch["closed"] else n - 1):
                j2 = (j + 1) % n
                for q in range(len(section) - 1):
                    db, dn = section[q + 1][0] - section[q][0], section[q + 1][1] - section[q][1]
                    want = (ch["B"][j] * -dn + ch["N"][j] * db) * (-1.0 if flip else 1.0)
                    buf.face_facing([rings[j][q], rings[j2][q], rings[j2][q + 1], rings[j][q + 1]], want)
        return self.emit(name, buf, mat, part, side, dens=dens, weld=True)

    def rail(self, name, surf, pts, section, mat, part=None, side=0, dens=None, caps=True, across=None):
        """Sweeps a closed `section` [(across, up)] along a path of surface parameters: a rubbing
        strip, a gutter, a rib. `up` is along the surface normal."""
        buf = Buf()
        Ps = [surf.pos(a, b) for a, b in pts]
        Ns = [surf.N(a, b) for a, b in pts]
        n = len(pts)
        rings = []
        for j in range(n):
            t = (Ps[min(j + 1, n - 1)] - Ps[max(j - 1, 0)]).normalized()
            ac = Ns[j].cross(t).normalized()
            rings.append([buf.vert(Ps[j] + ac * s[0] + Ns[j] * s[1]) for s in section])
        m = len(section)
        cen = [sum((buf.v[i] for i in r), Vector()) / m for r in rings]
        for j in range(n - 1):
            for q in range(m):
                q2 = (q + 1) % m
                quad = [rings[j][q], rings[j + 1][q], rings[j + 1][q2], rings[j][q2]]
                c = (buf.v[quad[0]] + buf.v[quad[2]]) / 2
                buf.face_facing(quad, c - (cen[j] + cen[j + 1]) / 2)
        if caps:
            buf.face_facing(rings[0], Ps[0] - Ps[1])
            buf.face_facing(rings[-1], Ps[-1] - Ps[-2])
        return self.emit(name, buf, mat, part, side, dens=dens)

    def lathe_y(self, name, prof, c, side, mat, segs=20, part=None, dens=None, hint="radial"):
        """Turned about the y axis through `c`. prof = [(radius, out)], `out` measured towards the
        outside of the car (side = +1 left, -1 right). Faces look outwards / away from the axle."""
        buf = Buf()
        c = Vector(c)
        rings = []
        for (r, o) in prof:
            rings.append([buf.vert(c + Vector((r * math.cos(k / segs * 2 * PI), side * o, r * math.sin(k / segs * 2 * PI)))) for k in range(segs)] if r > 1e-5 else [buf.vert(c + Vector((0, side * o, 0)))] * segs)
        for i in range(len(prof) - 1):
            dr, do = prof[i + 1][0] - prof[i][0], prof[i + 1][1] - prof[i][1]
            for k in range(segs):
                k2 = (k + 1) % segs
                a = (k + 0.5) / segs * 2 * PI
                rad = Vector((math.cos(a), 0, math.sin(a)))
                axis = Vector((0, side, 0))
                # normal of the band: perpendicular to the profile direction, on its left
                want = rad * do - axis * dr
                if hint == "in":
                    want = -want
                buf.face_facing([rings[i][k], rings[i][k2], rings[i + 1][k2], rings[i + 1][k]], want)
        return self.emit(name, buf, mat, part, 1, dens=dens, sharp=35)

    def rbox(self, name, size, loc, mat, rot=(0, 0, 0), r=0.02, seg=2, taper=None):
        bm = bmesh.new()
        bmesh.ops.create_cube(bm, size=1.0)
        for v in bm.verts:
            v.co.x *= size[0]
            v.co.y *= size[1]
            v.co.z *= size[2]
            if taper and v.co.z > 0:
                v.co.x *= taper[0]
                v.co.y *= taper[1]
        rr = min(r, min(size) * 0.45)
        if rr > 0:
            bmesh.ops.bevel(bm, geom=list(bm.edges), offset=rr, segments=seg, affect="EDGES", profile=0.5)
        ob = self._add(name, bm, mat, loc, rot, smooth=True)
        self.sharp(ob, 50)
        return ob

    def quad(self, name, pts, mat, part=None, dens=None, side=1):
        buf = Buf()
        idx = [buf.vert(p) for p in pts]
        buf.face(idx)
        return self.emit(name, buf, mat, part, side, smooth=False, dens=dens)

    def decal(self, img, o, u, v, tol=0.02, rigid=None):
        """Paints `img` (rows from the top) onto whatever lies within `tol` of the rectangle with
        corner `o` (bottom-left as read) and edges `u` (reading direction) and `v` (up).
        `rigid` = a point the decal moves with when the car is rescaled (wheel centres)."""
        self.decals.append([img, Vector(o), Vector(u), Vector(v), tol, rigid])

    def glow(self, mat, strength):
        """Gives a material some light of its own, so it shows through glass in the see-through
        bake whatever the lighting (it does not affect the colour or occlusion bakes)."""
        b = mat.node_tree.nodes["Principled BSDF"]
        src = b.inputs["Base Color"]
        if src.links:
            mat.node_tree.links.new(src.links[0].from_socket, b.inputs["Emission Color"])
        else:
            b.inputs["Emission Color"].default_value = src.default_value
        b.inputs["Emission Strength"].default_value = strength
        return mat

    def rescale(self, sx, sy, rigid=("wheel_",)):
        """Stretches the finished car in x and y. Parts whose names start with `rigid` (wheels)
        move to their scaled places but keep their shape."""
        bpy.context.view_layer.update()
        sc = Matrix.Diagonal((sx, sy, 1.0, 1.0))
        for ob, part in self.objs:
            if any(part.startswith(r) for r in rigid):
                pv = self.pivots[part]
                ob.matrix_world = Matrix.Translation((pv.x * (sx - 1), pv.y * (sy - 1), 0)) @ ob.matrix_world
            else:
                ob.matrix_world = sc @ ob.matrix_world
        for d in self.decals:
            if d[5] is not None:
                c = Vector(d[5])
                d[1] = d[1] + Vector((c.x * (sx - 1), c.y * (sy - 1), 0))
            else:
                for i in (1, 2, 3):
                    d[i] = Vector((d[i].x * sx, d[i].y * sy, d[i].z))
        for name in list(self.pivots):
            pv = self.pivots[name]
            self.pivots[name] = Vector((pv.x * sx, pv.y * sy, pv.z))
        for name in self.marks:
            self.marks[name] = [Vector((p.x * sx, p.y * sy, p.z)) for p in self.marks[name]]
        bpy.context.view_layer.update()

    # ---- finishing
    def _swap(self, mats, fn):
        """Temporarily replaces each material's surface with fn(material, node tree) -> socket."""
        saved = []
        for m in mats:
            nt = m.node_tree
            out = next(n for n in nt.nodes if n.type == "OUTPUT_MATERIAL")
            old = out.inputs["Surface"].links[0].from_socket
            before = set(nt.nodes)
            new = fn(m, nt, old)
            nt.links.new(new, out.inputs["Surface"])
            saved.append((nt, out, old, before))

        def restore():
            for nt, out, old, before in saved:
                nt.links.new(old, out.inputs["Surface"])
                for n in list(nt.nodes):
                    if n not in before and n.name != "bake_target":
                        nt.nodes.remove(n)
        return restore

    def finish(self, name, tex=1024, ao_strength=0.7, ao_dist=0.45, margin=0.003, bake_margin=4, sharp=52, explode=("wheel_",), views=(), tint=(0.5, 0.02, 0.02),
               res=(1100, 700), see_gain=1.0, samples_see=64):
        scene = self.scene
        parts = sorted(set(p for _, p in self.objs), key=lambda p: (p != "body", p))
        joined = bmesh.new()
        layer = joined.faces.layers.int.new("part")
        dlayer = joined.faces.layers.float.new("dens")
        nlayer = joined.verts.layers.float_vector.new("an")
        mats = []
        for (ob0, part), (me, part2, slots) in zip(list(self.objs), self._evaluated()):
            tmp = bmesh.new()
            tmp.from_mesh(me)
            bmesh.ops.triangulate(tmp, faces=list(tmp.faces))
            tmp.to_mesh(me)
            tmp.free()
            base = len(joined.verts)
            an = me.attributes.get("an")
            nm = ob0.matrix_world.to_3x3().inverted().transposed()
            for v in me.vertices:
                nv = joined.verts.new(v.co)
                if an is not None and an.data[v.index].vector.length_squared > 0.25:
                    nv[nlayer] = (nm @ Vector(an.data[v.index].vector)).normalized()
            joined.verts.ensure_lookup_table()
            dens = float(ob0.get("dens", 1.0))
            for p in me.polygons:
                try:
                    f = joined.faces.new([joined.verts[base + i] for i in p.vertices])
                except ValueError:
                    continue
                f[layer] = parts.index(part)
                f[dlayer] = dens
                f.smooth = p.use_smooth
                m = slots[p.material_index] if slots else None
                if m not in mats:
                    mats.append(m)
                f.material_index = mats.index(m)
            bpy.data.meshes.remove(me)
        me = bpy.data.meshes.new(name)
        joined.to_mesh(me)
        joined.free()
        for m in mats:
            me.materials.append(m)
        for ob, _ in self.objs:
            bpy.data.objects.remove(ob)
        self.objs = []
        ob = bpy.data.objects.new(name, me)
        scene.collection.objects.link(ob)
        for o in scene.objects:
            o.select_set(False)
        ob.select_set(True)
        bpy.context.view_layer.objects.active = ob
        try:
            me.set_sharp_from_angle(angle=math.radians(sharp))
        except Exception:
            pass
        self.exact_normals(me)

        # unwrap
        me.uv_layers.new(name="UVMap")
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.uv.smart_project(angle_limit=math.radians(66), island_margin=margin)
        bpy.ops.object.mode_set(mode="OBJECT")
        uvd = me.uv_layers.active.data
        da = me.attributes["dens"].data
        for p in me.polygons:
            f = da[p.index].value
            if abs(f - 1.0) > 1e-3:
                for li in p.loop_indices:
                    uvd[li].uv = uvd[li].uv * f
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.uv.select_all(action="SELECT")
        try:
            bpy.ops.uv.pack_islands(rotate=True, margin=margin, shape_method="CONCAVE")
        except Exception:
            bpy.ops.uv.pack_islands(rotate=True, margin=margin)
        bpy.ops.object.mode_set(mode="OBJECT")

        self._lights()
        scene.world.light_settings.distance = ao_dist

        def bake(kind, label, samples, is_float=False):
            img = bpy.data.images.new(name + "_" + label, tex, tex, alpha=False, float_buffer=is_float)
            if is_float:
                img.colorspace_settings.name = "Non-Color"
            for m in me.materials:
                nt = m.node_tree
                node = nt.nodes.get("bake_target") or nt.nodes.new("ShaderNodeTexImage")
                node.name = "bake_target"
                node.image = img
                nt.nodes.active = node
            scene.cycles.samples = samples
            scene.render.bake.margin = bake_margin
            scene.render.bake.use_pass_direct = True
            scene.render.bake.use_pass_indirect = True
            bpy.ops.object.bake(type=kind)
            return img, np.array(img.pixels[:], dtype=np.float32).reshape(tex, tex, 4)
        def base_colour(m, nt, old):
            bs = nt.nodes.get("Principled BSDF")
            e = nt.nodes.new("ShaderNodeEmission")
            if bs is not None and bs.inputs["Base Color"].links:
                nt.links.new(bs.inputs["Base Color"].links[0].from_socket, e.inputs["Color"])
            elif bs is not None:
                e.inputs["Color"].default_value = bs.inputs["Base Color"].default_value[:]
            return e.outputs[0]
        restore = self._swap(me.materials, base_colour)     # emitted, not the diffuse pass: a metal's diffuse colour is black
        col_img, col = bake("EMIT", "col", 2)
        restore()

        # relief and roughness / metal, by hwm's conventions: <name>_n.png, <name>_r.png
        scene.render.bake.normal_space = "TANGENT"
        scene.render.bake.normal_r, scene.render.bake.normal_g, scene.render.bake.normal_b = "POS_X", "POS_Y", "POS_Z"
        _, nrm = bake("NORMAL", "n", 8, True)

        def rough_metal(m, nt, old):
            bs = nt.nodes.get("Principled BSDF")
            c = nt.nodes.new("ShaderNodeCombineXYZ")
            for i, key in ((1, "Roughness"), (2, "Metallic")):
                if bs is None:
                    c.inputs[i].default_value = 0.6 if i == 1 else 0.0
                elif bs.inputs[key].links:
                    nt.links.new(bs.inputs[key].links[0].from_socket, c.inputs[i])
                else:
                    c.inputs[i].default_value = bs.inputs[key].default_value
            e = nt.nodes.new("ShaderNodeEmission")
            nt.links.new(c.outputs[0], e.inputs["Color"])
            return e.outputs[0]
        restore = self._swap(me.materials, rough_metal)
        _, orm = bake("EMIT", "r", 2, True)
        restore()

        # position and see-through mask
        def emit_pos(m, nt, old):
            g = nt.nodes.new("ShaderNodeNewGeometry")
            ma = nt.nodes.new("ShaderNodeVectorMath")
            ma.operation = "MULTIPLY_ADD"
            nt.links.new(g.outputs["Position"], ma.inputs[0])
            ma.inputs[1].default_value = (0.1, 0.1, 0.1)
            ma.inputs[2].default_value = (0.5, 0.5, 0.5)
            e = nt.nodes.new("ShaderNodeEmission")
            nt.links.new(ma.outputs[0], e.inputs["Color"])
            return e.outputs[0]
        restore = self._swap(me.materials, emit_pos)
        _, pos = bake("EMIT", "pos", 1, True)
        restore()

        def emit_mask(m, nt, old):
            e = nt.nodes.new("ShaderNodeEmission")
            a, gain = self.see.get(m.name, (0.0, 0.0))
            e.inputs["Color"].default_value = (a, gain * 0.1, 0, 1)
            return e.outputs[0]
        restore = self._swap(me.materials, emit_mask)
        _, mask = bake("EMIT", "mask", 1, True)
        restore()

        # what shows through glass and lenses
        if self.see:
            def see_through(m, nt, old):
                tr = nt.nodes.new("ShaderNodeBsdfTransparent")
                if m.name in self.see:
                    # a Transparent BSDF bakes black; refraction with an index of 1 passes straight through
                    rf = nt.nodes.new("ShaderNodeBsdfRefraction")
                    rf.inputs["IOR"].default_value = 1.0
                    rf.inputs["Roughness"].default_value = 0.0
                    return rf.outputs[0]
                g = nt.nodes.new("ShaderNodeNewGeometry")
                mix = nt.nodes.new("ShaderNodeMixShader")
                nt.links.new(g.outputs["Backfacing"], mix.inputs[0])
                nt.links.new(old, mix.inputs[1])
                nt.links.new(tr.outputs[0], mix.inputs[2])
                return mix.outputs[0]
            restore = self._swap(me.materials, see_through)
            scene.cycles.max_bounces = 6
            scene.cycles.transparent_max_bounces = 12
            _, see = bake("COMBINED", "see", samples_see)
            restore()
            # soften the path-tracing noise
            k = np.array([1, 4, 6, 4, 1], dtype=np.float32)
            k /= k.sum()
            s3 = see[:, :, :3]
            for ax in (0, 1):
                s3 = sum(np.roll(s3, d - 2, axis=ax) * k[d] for d in range(5))
            see = s3
            if DEBUG:
                dbg = bpy.data.images.new(name + "_dbgsee", tex, tex, alpha=False)
                d4 = np.ones((tex, tex, 4), dtype=np.float32)
                d4[:, :, :3] = see
                dbg.pixels = d4.reshape(-1)
                dbg.filepath_raw = os.path.join(hwm.OUT, name + "_dbg_see.png")
                dbg.file_format = "PNG"
                dbg.save()

        # occlusion, with the spinning parts moved away from the body
        pa = me.attributes["part"].data
        shift = {}
        for p in me.polygons:
            pn = parts[pa[p.index].value]
            if any(pn.startswith(e) for e in explode):
                for vi in p.vertices:
                    shift[vi] = pa[p.index].value
        for vi, n in shift.items():
            me.vertices[vi].co.y += 6.0 * (n + 1)
        me.update()
        _, ao = bake("AO", "ao", 48)
        for vi, n in shift.items():
            me.vertices[vi].co.y -= 6.0 * (n + 1)
        me.update()

        shade = 1.0 - ao_strength * (1.0 - ao[:, :, :1])
        out = col[:, :, :3] * shade
        if self.see:
            a = np.clip(mask[:, :, :1], 0, 1)
            out = out * (1 - a) + np.clip(see * mask[:, :, 1:2] * 10.0, 0, 1.0) * a
        world = (pos[:, :, :3] - 0.5) * 10.0
        for img, o, u, v, tol, _ in self.decals:
            d = world - np.array(o, dtype=np.float32)
            n = np.array(u.cross(v).normalized(), dtype=np.float32)
            ua = (d * np.array(u, dtype=np.float32)).sum(2) / u.length_squared
            va = (d * np.array(v, dtype=np.float32)).sum(2) / v.length_squared
            m = (ua >= 0) & (ua <= 1) & (va >= 0) & (va <= 1) & (np.abs((d * n).sum(2)) < tol)
            if not m.any():
                continue
            h, w = img.shape[:2]
            ix = np.clip((ua[m] * w).astype(int), 0, w - 1)
            iy = np.clip(((1 - va[m]) * h).astype(int), 0, h - 1)
            s = img[iy, ix]
            # keep the baked shading under the decal
            sh = shade[m][:, 0] * 0.6 + 0.4
            out[m] = out[m] * (1 - s[:, 3:4]) + s[:, :3] * sh[:, None] * s[:, 3:4]
        col[:, :, :3] = out
        col[:, :, 3] = 1.0
        col_img.pixels = col.reshape(-1)
        col_img.filepath_raw = os.path.join(hwm.GAME, name + ".png")
        col_img.file_format = "PNG"
        col_img.save()
        # normal map: unit length, never pointing into the surface; occlusion / roughness / metal
        v = nrm[:, :, :3] * 2.0 - 1.0
        blank = np.abs(nrm[:, :, :3]).sum(2) < 1e-4
        v[blank] = (0.0, 0.0, 1.0)
        v[:, :, 2] = np.maximum(v[:, :, 2], 0.05)
        v /= np.linalg.norm(v, axis=2, keepdims=True)
        orm[:, :, 0] = ao[:, :, 0]
        seen = np.abs(pos[:, :, :3]).sum(2) > 1e-4
        if seen.any() and not seen.all():
            orm[~seen, 1:3] = orm[seen, 1:3].mean(axis=0)
        for label, arr in (("_n", v * 0.5 + 0.5), ("_r", orm[:, :, :3])):
            im = bpy.data.images.new(name + label + "_out", tex, tex, alpha=False)
            im.colorspace_settings.name = "Non-Color"
            a4 = np.ones((tex, tex, 4), dtype=np.float32)
            a4[:, :, :3] = arr
            im.pixels = a4.reshape(-1)
            im.filepath_raw = os.path.join(hwm.GAME, name + label + ".png")
            im.file_format = "PNG"
            im.save()

        # export
        me.calc_loop_triangles()
        uv = me.uv_layers.active.data
        normals = me.corner_normals
        buckets = {p: ({}, [], []) for p in parts}
        for tri in me.loop_triangles:
            p = parts[pa[tri.polygon_index].value]
            lookup, verts, tris = buckets[p]
            pivot = self.pivots.get(p, Vector((0, 0, 0)))
            idx = []
            for li in tri.loops:
                co = me.vertices[me.loops[li].vertex_index].co - pivot
                n = normals[li].vector
                t = uv[li].uv
                key = (round(co.x, 4), round(co.y, 4), round(co.z, 4), round(n.x, 2), round(n.y, 2), round(n.z, 2), round(t.x, 4), round(t.y, 4))
                i = lookup.get(key)
                if i is None:
                    i = len(verts)
                    lookup[key] = i
                    verts.append((co.x, co.z, -co.y, n.x, n.z, -n.y, t.x, 1.0 - t.y))
                idx.append(i)
            tris.append(idx)
        with open(os.path.join(hwm.GAME, name + ".hwm"), "wb") as f:
            f.write(b"HWM2")
            f.write(struct.pack("<I", len(parts)))
            for p in parts:
                _, verts, tris = buckets[p]
                pv = self.pivots.get(p, Vector((0, 0, 0)))
                f.write(p.encode("ascii")[:16].ljust(16, b"\0"))
                f.write(struct.pack("<II", len(verts), len(tris)))
                f.write(struct.pack("<3f", pv.x, pv.z, -pv.y))
                for v in verts:
                    f.write(struct.pack("<8f", *v))
                for t in tris:
                    f.write(struct.pack("<3I", *t))
        pivots = {}
        for p in parts:
            pv = self.pivots.get(p, Vector((0, 0, 0)))
            pivots[p] = [round(pv.x, 4), round(pv.z, 4), round(-pv.y, 4)]
        stats = {p: {"verts": len(buckets[p][1]), "tris": len(buckets[p][2])} for p in parts}
        total = sum(s["tris"] for s in stats.values())
        with open(os.path.join(hwm.GAME, name + ".json"), "w") as f:
            marks = {n: [[round(p.x, 3), round(p.z, 3), round(-p.y, 3)] for p in ps] for n, ps in self.marks.items()}
            json.dump(dict({"parts": parts, "pivots": pivots, "tris": {p: stats[p]["tris"] for p in parts}, "total_tris": total, "atlas": tex, "marks": marks}, **self.info), f, indent=1)

        # previews as the game will see it: baked texture, paint parts tinted, back faces culled
        def baked_mat(nm, mul, rough):
            m = bpy.data.materials.new(nm)
            m.use_nodes = True
            nt = m.node_tree
            t = nt.nodes.new("ShaderNodeTexImage")
            t.image = col_img
            bs = nt.nodes["Principled BSDF"]
            bs.inputs["Roughness"].default_value = rough
            if mul is None:
                nt.links.new(t.outputs["Color"], bs.inputs["Base Color"])
            else:
                mx = nt.nodes.new("ShaderNodeMixRGB")
                mx.blend_type = "MULTIPLY"
                mx.inputs["Fac"].default_value = 1.0
                nt.links.new(t.outputs["Color"], mx.inputs["Color1"])
                mx.inputs["Color2"].default_value = (mul[0] / 0.8, mul[1] / 0.8, mul[2] / 0.8, 1)
                nt.links.new(mx.outputs["Color"], bs.inputs["Base Color"])
            return m
        plain, tinted = baked_mat(name + "_baked", None, 0.7), baked_mat(name + "_tinted", tint, 0.35)
        me.materials.clear()
        me.materials.append(plain)
        me.materials.append(tinted)
        for p in me.polygons:
            p.material_index = 1 if parts[pa[p.index].value].endswith("_paint") else 0
        vert_part = {}
        for p in me.polygons:
            for vi in p.vertices:
                vert_part[vi] = parts[pa[p.index].value]
        rest = [v.co.copy() for v in me.vertices]

        def pose(ps):
            for vi, pn in vert_part.items():
                base = pn[:-6] if pn.endswith("_paint") else pn
                co = rest[vi]
                m4 = self.pose_fn(base, ps) if self.pose_fn else None
                if m4 is not None:
                    co = m4 @ co
                elif base in ps:
                    pv = self.pivots.get(pn, Vector((0, 0, 0)))
                    co = pv + Matrix.Rotation(math.radians(ps[base]), 3, "Z") @ (co - pv)
                me.vertices[vi].co = co
            me.update()
        shots = self.render(name, views, pose, res=res)
        return {"png": col_img.filepath_raw, "previews": shots, "parts": stats, "total_tris": total, "pivots": pivots}

    def _lights(self):
        scene = self.scene
        if scene.world is None or scene.world.name != "carworld":
            w = bpy.data.worlds.new("carworld")
            w.use_nodes = True
            w.node_tree.nodes["Background"].inputs["Color"].default_value = (0.62, 0.74, 0.95, 1)
            w.node_tree.nodes["Background"].inputs["Strength"].default_value = 1.1
            scene.world = w
            sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
            sun.data.energy = 4.0
            sun.data.angle = 0.05
            sun.rotation_euler = (math.radians(50), 0, math.radians(getattr(self, "sun_z", 45.0)))
            scene.collection.objects.link(sun)

    def cull_backfaces(self):
        """For previews of the unbaked model: hide back faces, as the game does."""
        for m in bpy.data.materials:
            if not m.use_nodes or m.name.startswith("ground"):
                continue
            nt = m.node_tree
            out = next((n for n in nt.nodes if n.type == "OUTPUT_MATERIAL"), None)
            if out is None or not out.inputs["Surface"].links or nt.nodes.get("cull"):
                continue
            old = out.inputs["Surface"].links[0].from_socket
            g = nt.nodes.new("ShaderNodeNewGeometry")
            lp = nt.nodes.new("ShaderNodeLightPath")
            both = nt.nodes.new("ShaderNodeMath")
            both.operation = "MULTIPLY"
            nt.links.new(g.outputs["Backfacing"], both.inputs[0])
            nt.links.new(lp.outputs["Is Camera Ray"], both.inputs[1])     # shadows stay solid
            tr = nt.nodes.new("ShaderNodeBsdfTransparent")
            mix = nt.nodes.new("ShaderNodeMixShader")
            mix.name = "cull"
            nt.links.new(both.outputs[0], mix.inputs[0])
            nt.links.new(old, mix.inputs[1])
            nt.links.new(tr.outputs[0], mix.inputs[2])
            nt.links.new(mix.outputs[0], out.inputs["Surface"])

    def quick(self, name, views, res=(1100, 700)):
        """Unbaked previews of the parts as built."""
        bpy.context.view_layer.update()
        rest = [(ob, part, ob.matrix_world.copy()) for ob, part in self.objs]

        def pose(ps):
            for ob, part, m0 in rest:
                base = part[:-6] if part.endswith("_paint") else part
                m4 = self.pose_fn(base, ps) if self.pose_fn else None
                if m4 is not None:
                    ob.matrix_world = m4 @ m0
                elif base in ps:
                    pv = self.pivots.get(part, Vector((0, 0, 0)))
                    ob.matrix_world = Matrix.Translation(pv) @ Matrix.Rotation(math.radians(ps[base]), 4, "Z") @ Matrix.Translation(-pv) @ m0
                else:
                    ob.matrix_world = m0
            bpy.context.view_layer.update()
        self._lights()
        tris = {}
        for ob, part in self.objs:
            tris[part] = tris.get(part, 0) + sum(len(p.vertices) - 2 for p in ob.data.polygons)
        return {"previews": self.render(name, views, pose, res=res, samples=16), "tris": tris, "total_tris": sum(tris.values())}

    def render(self, name, views, pose, res=(1100, 700), samples=40, ground=(0.2, 0.2, 0.21)):
        scene = self.scene
        self.cull_backfaces()
        self._lights()
        scene.render.film_transparent = False
        scene.cycles.transparent_max_bounces = 16
        gm = bpy.data.materials.new("ground")
        gm.use_nodes = True
        gm.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (ground[0], ground[1], ground[2], 1)
        g = bpy.data.meshes.new("ground")
        g.from_pydata([(-60, -60, 0), (60, -60, 0), (60, 60, 0), (-60, 60, 0)], [], [(0, 1, 2, 3)])
        go = bpy.data.objects.new("ground", g)
        g.materials.append(gm)
        scene.collection.objects.link(go)
        cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
        scene.collection.objects.link(cam)
        scene.camera = cam
        scene.cycles.samples = samples
        scene.cycles.use_denoising = True
        scene.render.resolution_x, scene.render.resolution_y, scene.render.resolution_percentage = res[0], res[1], 100
        scene.render.image_settings.file_format = "PNG"
        out = []
        for v in views:
            label, cpos, target, lens = v[:4]
            pose(v[4] if len(v) > 4 else {})
            sun = bpy.data.objects.get("sun")
            if sun is not None:
                # light from the camera's side: at grazing light Cycles shows shadow-terminator
                # blotches on coarse smooth-shaded meshes, which the game's renderer does not have
                az = (45 if cpos[0] >= 0 else -45) if cpos[1] <= 0 else (135 if cpos[0] >= 0 else -135)
                sun.rotation_euler = (math.radians(50), 0, math.radians(az))
            cam.location = cpos
            d = Vector(target) - Vector(cpos)
            cam.rotation_euler = d.to_track_quat("-Z", "Y").to_euler()
            cam.data.lens = lens
            path = os.path.join(hwm.OUT, "%s_%s.png" % (name, label))
            scene.render.filepath = path
            bpy.ops.render.render(write_still=True)
            out.append(path)
        pose({})
        return out
