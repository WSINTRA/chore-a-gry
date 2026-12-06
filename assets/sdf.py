# Modelling with signed distance fields, for an animal built as rigid parts that must not show
# their joins (assets/horse.py).
#
# Each part is a smooth union of primitives (ellipsoids, round cones). The whole animal is the
# smooth union of its parts, F. A part's mesh is the surface of F where that part is the nearest
# (its territory), and, past the edge of its territory, the surface of the part on its own pulled
# a few millimetres in, so that it closes under its neighbour: at rest the joins are one smooth
# surface, and a part turned about its joint shows its own shape going into its neighbour's, never
# a hole. Where a parent meets a child, the parent's surface runs `BAND` past the line between
# them and the child's lies `DIP` under it, so the two never fight for the same pixels.
#
# x forward, y left, z up (Blender's frame, as the asset scripts use). Meshes are made by surface
# nets on a grid, each vertex then put on the surface by a few Newton steps.
import numpy as np

BIG = 1.0e3


def _f32(a):
    return np.asarray(a, dtype=np.float64)


def smin(a, b, k):
    """Polynomial smooth minimum: a union blended over `k` metres."""
    if k <= 0:
        return np.minimum(a, b)
    h = np.clip(k - np.abs(a - b), 0.0, None) / k
    return np.minimum(a, b) - h * h * k * 0.25


def smax(a, b, k):
    return -smin(-a, -b, k)


def smoothstep(e0, e1, x):
    t = np.clip((x - e0) / (e1 - e0), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)


def frame(axis, up=(0.0, 0.0, 1.0)):
    """Rows: a unit `axis`, and two unit vectors across it (the second as near `up` as it can)."""
    a = _f32(axis)
    a = a / np.linalg.norm(a)
    u = _f32(up)
    s = np.cross(u, a)
    if np.linalg.norm(s) < 1e-6:
        s = np.cross((0.0, 1.0, 0.0), a)
    s /= np.linalg.norm(s)
    t = np.cross(a, s)
    return np.stack([a, s, t])


class Ellipsoid:
    """Centre `c`, radii `r` along the rows of `rot` (default x, y, z)."""

    def __init__(self, c, r, rot=None):
        self.c, self.r = _f32(c), _f32(r)
        self.rot = np.eye(3) if rot is None else _f32(rot)
        e = np.abs(self.rot.T) @ self.r
        self.lo, self.hi = self.c - e, self.c + e

    def __call__(self, P):
        q = (P - self.c) @ self.rot.T
        k0 = np.linalg.norm(q / self.r, axis=-1)
        k1 = np.linalg.norm(q / (self.r * self.r), axis=-1)
        return np.where(k1 > 1e-9, k0 * (k0 - 1.0) / np.maximum(k1, 1e-9), -self.r.min())


class Cone:
    """A round cone from `a` (radius `ra`) to `b` (radius `rb`), squashed across by `sq` (y-ish
    width over depth: < 1 flatter side to side) about the axis, with `up` the deep direction."""

    def __init__(self, a, b, ra, rb, sq=1.0, side=(0.0, 1.0, 0.0)):
        self.a, self.b, self.ra, self.rb, self.sq = _f32(a), _f32(b), float(ra), float(rb), float(sq)
        ax = self.b - self.a
        self.L = float(np.linalg.norm(ax))
        ax = ax / self.L
        s = _f32(side) - ax * np.dot(side, ax)
        s /= np.linalg.norm(s)
        self.s = s
        r = max(self.ra, self.rb)
        self.lo = np.minimum(self.a, self.b) - r
        self.hi = np.maximum(self.a, self.b) + r

    def __call__(self, P):
        # squash space across the axis along `s`, measure, and scale the distance back
        q = P - self.a
        if self.sq != 1.0:
            q = q + np.outer(q @ self.s, self.s) * (1.0 / self.sq - 1.0)
        ba = self.b - self.a
        l2 = float(ba @ ba)
        rr = self.ra - self.rb
        a2 = l2 - rr * rr
        il2 = 1.0 / l2
        y = q @ ba
        z = y - l2
        xv = q * l2 - np.outer(y, ba)
        x2 = np.einsum("ij,ij->i", xv, xv)
        y2 = y * y * l2
        z2 = z * z * l2
        k = np.sign(rr) * rr * rr * x2
        d = (np.sqrt(np.maximum(x2 * a2 * il2, 0.0)) + y * rr) * il2 - self.ra
        d = np.where(np.sign(y) * a2 * y2 < k, np.sqrt(x2 + y2) * il2 - self.ra, d)
        d = np.where(np.sign(z) * a2 * z2 > k, np.sqrt(x2 + z2) * il2 - self.rb, d)
        return d * min(1.0, self.sq)


class Plane:
    """Inside below the plane through `p` with normal `n` (outward)."""

    def __init__(self, p, n):
        self.p = _f32(p)
        self.n = _f32(n) / np.linalg.norm(n)
        self.lo, self.hi = np.full(3, -BIG), np.full(3, BIG)

    def __call__(self, P):
        return (P - self.p) @ self.n


def chain(nodes, sq=1.0, side=(0.0, 1.0, 0.0)):
    """Round cones through [(x, y, z, r)...]."""
    return [Cone(a[:3], b[:3], a[3], b[3], sq, side) for a, b in zip(nodes[:-1], nodes[1:])]


class Part:
    """A smooth union of primitives, with smooth cuts. `add(prim, k)`, `cut(prim, k)`,
    `clip(prim, k)` (keep only inside `prim`)."""

    def __init__(self, name):
        self.name = name
        self.ops = []
        self.lo = np.full(3, BIG)
        self.hi = np.full(3, -BIG)

    def add(self, prims, k=0.03):
        for p in (prims if isinstance(prims, (list, tuple)) else [prims]):
            self.ops.append(("add", p, k))
            self.lo = np.minimum(self.lo, p.lo)
            self.hi = np.maximum(self.hi, p.hi)
        return self

    def cut(self, prims, k=0.01):
        for p in (prims if isinstance(prims, (list, tuple)) else [prims]):
            self.ops.append(("cut", p, k))
        return self

    def clip(self, prim, k=0.0):
        self.ops.append(("clip", prim, k))
        return self

    def __call__(self, P, margin=0.12):
        out = np.full(len(P), BIG)
        lo, hi = self.lo - margin, self.hi + margin
        near = np.all((P >= lo) & (P <= hi), axis=1)
        # (far from the part: the distance to its box, a lower bound, is near enough)
        far = ~near
        if far.any():
            q = np.maximum(np.maximum(lo - P[far], P[far] - hi), 0.0)
            out[far] = np.linalg.norm(q, axis=1) + margin
        if not near.any():
            return out
        Q = P[near]
        d = np.full(len(Q), BIG)
        for kind, p, k in self.ops:
            if kind == "add":
                m = np.all((Q >= p.lo - k - 0.02) & (Q <= p.hi + k + 0.02), axis=1)
                if m.any():
                    v = np.full(len(Q), BIG)
                    v[m] = p(Q[m])
                    d = smin(d, v, k)
            elif kind == "cut":
                m = np.all((Q >= p.lo - k - 0.02) & (Q <= p.hi + k + 0.02), axis=1)
                if m.any():
                    v = np.full(len(Q), BIG)
                    v[m] = p(Q[m])
                    d = smax(d, -v, k)
            else:
                d = smax(d, p(Q), k)
        out[near] = d
        return out


class Body:
    """The animal: parts by name, each with its parent (None for the root) and how widely it is
    blended into what it joins (`k`)."""

    BAND = 0.015    # a parent's surface runs this far past the line between it and a child
    DIVE = 0.006    # over this a surface goes from the whole's to its own, under the other
    INSET = 0.004   # its own surface, under its neighbour's, this far in
    DIP = 0.003     # a child's surface under its parent's band, at the line
    LIP = 0.0006    # ... and at the band's edge (the step there), rising to the whole's 4 cm on

    def __init__(self):
        self.parts = {}
        self.parent = {}
        self.k = {}
        self.order = []

    def part(self, name, parent=None, k=0.04):
        p = Part(name)
        self.parts[name] = p
        self.parent[name] = parent
        self.k[name] = k
        self.order.append(name)
        return p

    def children(self, name):
        return [c for c, p in self.parent.items() if p == name]

    def fields(self, P):
        f = {n: self.parts[n](P) for n in self.order}
        F = f[self.order[0]]
        for n in self.order[1:]:
            F = smin(F, f[n], self.k[n])
        return f, F

    def whole(self, P):
        return self.fields(P)[1]

    def _own(self, name, f):
        """0 where the part shows the whole's surface, 1 where its own, under a neighbour."""
        fp = f[name]
        kids = self.children(name)
        w = np.zeros(len(fp))
        for q in self.order:
            if q == name:
                continue
            d = fp - f[q]
            if q in kids:
                w = np.maximum(w, smoothstep(self.BAND, self.BAND + self.DIVE, d))
            else:
                w = np.maximum(w, smoothstep(0.0, self.DIVE, d))
        return w

    def hidden(self, name, P):
        """Where the part's surface is its own, under a neighbour's (0 to 1)."""
        return self._own(name, self.fields(P)[0])

    def field(self, name, P):
        """The surface a part's mesh follows (see the top of this file)."""
        f, F = self.fields(P)
        fp = f[name]
        w = self._own(name, f)
        dip = 0.0
        par = self.parent[name]
        if par is not None:
            x = f[par] - fp
            dip = (self.DIP - self.LIP) * (1.0 - smoothstep(0.0, self.BAND, x)) + self.LIP * (1.0 - smoothstep(self.BAND, self.BAND + 0.04, x))
        return (1.0 - w) * (F + dip) + w * (fp + self.INSET)

    def seam(self, name, P):
        """How near each point is to where the part meets a neighbour (metres of difference)."""
        f, _ = self.fields(P)
        near = np.full(len(P), 9.0)
        for q in self.order:
            if q != name and (self.parent[q] == name or self.parent[name] == q):
                near = np.minimum(near, np.abs(f[name] - f[q]))
        return near

    def mesh(self, name, step, pad=0.04, chunk=200000):
        """Vertices and quads of a part's surface, the vertices on it."""
        p = self.parts[name]
        lo = p.lo - pad
        hi = p.hi + pad
        n = np.ceil((hi - lo) / step).astype(int) + 1
        xs = [lo[i] + np.arange(n[i]) * step for i in range(3)]
        G = np.stack(np.meshgrid(*xs, indexing="ij"), -1).reshape(-1, 3)
        V = np.empty(len(G))
        for i in range(0, len(G), chunk):
            V[i:i + chunk] = self.field(name, G[i:i + chunk])
        V = V.reshape(n)
        verts, quads = surface_nets(V, lo, step)
        if len(verts) == 0:
            return verts, quads
        fn = lambda Q: self.field(name, Q)
        verts = project(fn, verts, step)
        return verts, quads


def surface_nets(V, origin, step):
    """Vertices (one a cell the surface crosses, at the mean of its crossings) and quads (one an
    edge the surface crosses), facing out (V < 0 inside)."""
    dims = np.array(V.shape) - 1
    ncell = int(np.prod(dims))
    acc = np.zeros((ncell, 3))
    cnt = np.zeros(ncell, np.int64)

    def cid(c):
        return (c[0] * dims[1] + c[1]) * dims[2] + c[2]

    edges = []
    for axis in range(3):
        s0 = [slice(None)] * 3
        s1 = [slice(None)] * 3
        s0[axis] = slice(0, -1)
        s1[axis] = slice(1, None)
        a = V[tuple(s0)]
        b = V[tuple(s1)]
        m = (a < 0) != (b < 0)
        idx = np.nonzero(m)
        av, bv = a[idx], b[idx]
        t = av / (av - bv)
        pos = np.stack(idx, -1).astype(np.float64)
        pos[:, axis] += t
        o1, o2 = [ax for ax in range(3) if ax != axis]
        for d1 in (0, 1):
            for d2 in (0, 1):
                c = [idx[0].copy(), idx[1].copy(), idx[2].copy()]
                c[o1] -= d1
                c[o2] -= d2
                ok = (c[o1] >= 0) & (c[o1] < dims[o1]) & (c[o2] >= 0) & (c[o2] < dims[o2]) & (c[axis] < dims[axis])
                ci = cid([cc[ok] for cc in c])
                np.add.at(acc, ci, pos[ok])
                np.add.at(cnt, ci, 1)
        edges.append((axis, idx, av < 0))
    active = cnt > 0
    vid = np.full(ncell, -1, np.int64)
    vid[active] = np.arange(int(active.sum()))
    verts = acc[active] / cnt[active, None] * step + origin
    quads = []
    for axis, idx, low_in in edges:
        o1, o2 = [ax for ax in range(3) if ax != axis]
        corners = []
        ok = np.ones(len(idx[0]), bool)
        for d1, d2 in ((0, 0), (1, 0), (1, 1), (0, 1)):
            c = [idx[0].copy(), idx[1].copy(), idx[2].copy()]
            c[o1] -= d1
            c[o2] -= d2
            good = (c[o1] >= 0) & (c[o1] < dims[o1]) & (c[o2] >= 0) & (c[o2] < dims[o2]) & (c[axis] < dims[axis])
            ok &= good
            cc = [np.clip(c[i], 0, dims[i] - 1) for i in range(3)]
            corners.append(vid[cid(cc)])
        q = np.stack(corners, -1)[ok]
        flip = low_in[ok] if axis == 1 else ~low_in[ok]
        q[flip] = q[flip][:, ::-1]
        quads.append(q)
    quads = np.concatenate(quads) if quads else np.zeros((0, 4), np.int64)
    quads = quads[np.all(quads >= 0, axis=1)]
    return verts, quads


def grad(fn, P, e=1e-3):
    g = np.zeros_like(P)
    for i in range(3):
        d = np.zeros(3)
        d[i] = e
        g[:, i] = (fn(P + d) - fn(P - d)) / (2 * e)
    return g


def project(fn, P, step, iters=4):
    """Each point moved onto fn's zero by Newton steps along its gradient, no further than a
    step a time."""
    P = P.copy()
    for _ in range(iters):
        v = fn(P)
        g = grad(fn, P, step * 0.25)
        gg = np.maximum(np.einsum("ij,ij->i", g, g), 1e-8)
        mv = -(v / gg)[:, None] * g
        ln = np.linalg.norm(mv, axis=1, keepdims=True)
        mv *= np.minimum(1.0, step / np.maximum(ln, 1e-9))
        P += mv
    return P


def onto(fn, P, off=0.0, iters=12, step=0.1):
    """Points put on the surface fn = off (a layer `off` outside it)."""
    g = lambda Q: fn(Q) - off
    return project(g, _f32(P).reshape(-1, 3), step, iters)


def split_iso(bm, g):
    """Cuts a triangulated bmesh along the zero line of `g` (positions (n, 3) -> values), so that
    a boundary drawn by it runs straight through the faces and not along their edges."""
    import bmesh
    vs = list(bm.verts)
    val = g(np.array([tuple(v.co) for v in vs]))
    vv = {v: float(x) for v, x in zip(vs, val)}
    on = set()
    for e in list(bm.edges):
        a, b = e.verts
        va, vb = vv[a], vv[b]
        if (va < 0) != (vb < 0) and abs(va) > 1e-9 and abs(vb) > 1e-9:
            t = va / (va - vb)
            if t < 0.02 or t > 0.98:
                (on.add(a), vv.__setitem__(a, 0.0)) if t < 0.5 else (on.add(b), vv.__setitem__(b, 0.0))
                continue
            _, nv = bmesh.utils.edge_split(e, a, t)
            vv[nv] = 0.0
            on.add(nv)
    for f in list(bm.faces):
        zs = [v for v in f.verts if v in on]
        if len(zs) == 2:
            a, b = zs
            if not any(a in e.verts and b in e.verts for e in f.edges):
                try:
                    bmesh.utils.face_split(f, a, b)
                except ValueError:
                    pass
    bmesh.ops.triangulate(bm, faces=list(bm.faces))


def normal(fn, P, e=1e-3):
    g = grad(fn, _f32(P).reshape(-1, 3), e)
    return g / np.maximum(np.linalg.norm(g, axis=1, keepdims=True), 1e-9)
