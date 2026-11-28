# Pieces shared by the farm's vehicles (tractor.py, quad.py, trailer.py): a lugged tyre on a
# dished steel wheel, a tube of varying radius, a plate cut to an outline, an arc of points.
# x is forward, y is left, z is up, as in every vehicle script (assets/CARS.md).
import math
import bmesh
from mathutils import Vector

PI = math.pi


def arc(c, r, a0, a1, n, y=None):
    """`n` + 1 points of a circle in the xz plane about `c`, from angle `a0` to `a1` (degrees from
    +x towards +z); `y` replaces the centre's y."""
    c = Vector(c)
    out = []
    for i in range(n + 1):
        a = math.radians(a0 + (a1 - a0) * i / n)
        out.append(Vector((c.x + r * math.cos(a), c.y if y is None else y, c.z + r * math.sin(a))))
    return out


def solid(k, name, verts, faces, mat, smooth=False, sharp=None):
    """A closed piece from its corners and faces, whichever way the faces were wound."""
    bm = bmesh.new()
    vs = [bm.verts.new(v) for v in verts]
    for f in faces:
        try:
            bm.faces.new([vs[i] for i in f])
        except ValueError:
            pass
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    ob = k._add(name, bm, mat, smooth=smooth)
    if sharp:
        k.sharp(ob, sharp)
    return ob


def pipe(k, name, pts, radii, mat, segs=10):
    """A tube through `pts` whose radius runs through `radii` (one per point), capped."""
    bm = bmesh.new()
    pts = [Vector(p) for p in pts]
    rings = []
    for i, p in enumerate(pts):
        t = (pts[min(i + 1, len(pts) - 1)] - pts[max(i - 1, 0)]).normalized()
        up = Vector((0, 0, 1)) if abs(t.z) < 0.9 else Vector((1, 0, 0))
        a = t.cross(up).normalized()
        b = t.cross(a).normalized()
        r = radii[i]
        rings.append([bm.verts.new(p + (a * math.cos(j / segs * 2 * PI) + b * math.sin(j / segs * 2 * PI)) * r) for j in range(segs)])
    for i in range(len(rings) - 1):
        for j in range(segs):
            bm.faces.new((rings[i][j], rings[i][(j + 1) % segs], rings[i + 1][(j + 1) % segs], rings[i + 1][j]))
    bm.faces.new(rings[0][::-1])
    bm.faces.new(rings[-1])
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    ob = k._add(name, bm, mat, smooth=True)
    k.sharp(ob, 50)
    return ob


def plate(k, name, outline, y0, y1, mat):
    """A flat plate in the xz plane: the convex `outline` [(x, z)...] from y0 to y1."""
    n = len(outline)
    verts = [(x, y0, z) for (x, z) in outline] + [(x, y1, z) for (x, z) in outline]
    faces = [tuple(range(n)), tuple(range(2 * n - 1, n - 1, -1))] + [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)]
    return solid(k, name, verts, faces, mat)


def lugs(k, name, c, R, h, n, y_in, y_out, skew, thick, mat, both=True):
    """Tread bars round a tyre turned about y through `c`: `n` a side, each from `y_in` off the
    middle out to the shoulder `y_out`, its inner end `skew` metres round the tyre ahead of its
    outer end (a chevron pointing the way it rolls), `thick` along the tread and `h` proud of the
    carcass at `R - h`. The two sides are staggered by half a pitch."""
    c = Vector(c)
    bm = bmesh.new()
    for side in ((1, -1) if both else (1,)):
        for i in range(n):
            a = (i + (0.5 if side < 0 else 0.0)) / n * 2 * PI
            vs = []
            for (y, off) in ((side * y_in, skew), (side * y_out, 0.0)):
                for dt in (-thick / 2, thick / 2):
                    for r in (R - h - 0.012, R):
                        aa = a + (off + dt) / R
                        vs.append(bm.verts.new(c + Vector((r * math.cos(aa), y, r * math.sin(aa)))))
            for f in ((1, 3, 7, 5), (0, 4, 6, 2), (0, 1, 5, 4), (2, 6, 7, 3), (0, 2, 3, 1), (4, 5, 7, 6)):
                bm.faces.new([vs[j] for j in f])
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    return k._add(name, bm, mat, smooth=False)


def wheel(k, part, c, side, R, width, rim_r, tyre_m, rim_m, hub_m, lug=None, ribs=0, segs=24, dish=0.05, nuts=6):
    """A wheel turned about y through `c` on the vehicle's `side` (+1 left, -1 right): a fat
    carcass from the rim `rim_r` out to `R`, with tread bars (`lug` = (n, height, skew, thick)) or
    `ribs` grooves round it, on a dished steel centre with its nuts."""
    c = Vector(c)
    k.set_part(part, c)
    hw = width / 2
    h = lug[1] if lug else 0.0
    Rc = R - h
    k.dens = 0.7
    prof = [(rim_r, -hw * 0.78), (rim_r + (Rc - rim_r) * 0.45, -hw), (Rc - 0.035, -hw * 0.97), (Rc - 0.006, -hw * 0.72)]
    if ribs:
        # grooves round the crown: rib, groove, rib ...
        m = 2 * ribs - 1
        for j in range(m + 1):
            y = -hw * 0.66 + j / m * hw * 1.32
            if j % 2 == 0:
                prof += [(Rc, y), (Rc, y + hw * 1.32 / m * 0.9)]
            else:
                prof += [(Rc - 0.014, y), (Rc - 0.014, y + hw * 1.32 / m * 0.9)]
    else:
        prof += [(Rc, -hw * 0.5), (Rc, hw * 0.5)]
    prof += [(Rc - 0.006, hw * 0.72), (Rc - 0.035, hw * 0.97), (rim_r + (Rc - rim_r) * 0.45, hw), (rim_r, hw * 0.78)]
    k.lathe_y("tyre", prof, c, 1, tyre_m, segs=segs)
    if lug:
        k.dens = 0.5
        lugs(k, "lugs", c, R, h, lug[0], hw * 0.06, hw * 0.98, lug[2] * side, lug[3], tyre_m)
    # the centre: a rim lip, a dish in to the hub, the hub and its nuts; a plain back
    k.dens = 1.0
    k.lathe_y("rim", [(rim_r, hw * 0.78), (rim_r - 0.02, hw * 0.80), (rim_r - 0.035, hw * 0.62), (rim_r * 0.42, hw * 0.62 - dish), (rim_r * 0.30, hw * 0.62 - dish + 0.02), (0, hw * 0.62 - dish + 0.02)],
              c, side, rim_m, segs=segs)
    k.dens = 0.3
    k.lathe_y("rim_back", [(0, -hw * 0.4), (rim_r, -hw * 0.78)], c, side, hub_m, segs=12)
    k.dens = 0.8
    for i in range(nuts):
        a = i / nuts * 2 * PI
        p = c + Vector((rim_r * 0.20 * math.cos(a), side * (hw * 0.62 - dish + 0.03), rim_r * 0.20 * math.sin(a)))
        k.cyl("nut", 0.014, 0.02, p, hub_m, rot=(PI / 2, 0, 0), segs=6)
    k.dens = 1.0
