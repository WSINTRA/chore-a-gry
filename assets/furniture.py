# Street furniture of a late-1990s North East English town, modelled here (no third-party files,
# so no licence to carry): exported like the props (assets/props.py) to
# game/assets/prop_<family>.{hwm,png,json}, origin on the ground under the middle, front = -y in
# Blender (+z in the game).
#
# A family with several kinds keeps each kind as its own part (built side by side, each with its
# pivot at its own foot, so the occlusion bake of one does not shade another); the game places one
# part at a time (`Gen::model0_part`). The numbers the game must agree with (where the lantern, the
# signal lenses and the wire insulators are) are listed at each model and in core/src/town.rs
# (`furniture` consts).
#
#   lamp     parts steel (8 m galvanised column, upswept bracket, 90s sodium lantern) and
#            concrete (7 m precast estate column, swan-neck bracket, older bowl lantern)
#   railing  parts panel (2 m of pedestrian guard railing, visibility gap) and post (the end post)
#   cabinet  parts bt (telecoms cross-connection cabinet) and signal (signal controller)
#   pole     the wooden telephone pole: crossarm with insulators, distribution point, steps
#   signal   3-aspect signal head on a grey pole, backboard, push-button unit
#   armco    4 m of double-sided corrugated beam barrier on two posts (central reservation)
#   signs    parts roundabout, school, limit30, mini, primary (green advance direction sign)
#
#   node harness/blender.mjs run assets/furniture.py --port 9877 only=lamp
#   node harness/blender.mjs run assets/furniture.py --port 9877 only=lamp quick=1    unbaked look
#   node harness/blender.mjs run assets/furniture.py --port 9877 lineup=1             render the set
import sys, os, importlib, math
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hwm
importlib.reload(hwm)
import person_kit as pk
importlib.reload(pk)
from person_kit import PI, zband, paint
import bpy, bmesh
from mathutils import Vector

ARGS = globals().get("ARGS", {})
ONLY = [s for s in str(ARGS.get("only", "")).split(",") if s]
QUICK = bool(ARGS.get("quick", 0))
GRIME = (0.10, 0.085, 0.06)
RUST = (0.20, 0.065, 0.018)
k = None


def grime(z1, a=0.5, col=GRIME):
    return [zband(-0.2, z1, col, a=a, soft=1.0), {"c": (0, 0, 0), "r": (99, 99, 99), "col": col, "a": a * 0.5, "soft": 0.1, "noise": 6.0, "thresh": 0.6, "width": 0.1}]


def spots(col, a, scale, thresh=0.6, width=0.06):
    """Blotches all over (rust, lichen, chips)."""
    return {"c": (0, 0, 0), "r": (99, 99, 99), "col": col, "a": a, "soft": 0.1, "noise": scale, "thresh": thresh, "width": width}


def part(name, x):
    """Builds what follows as part `name`, standing at x (its own pivot, so it exports centred)."""
    k.set_part(name, (x, 0, 0))
    k.origin = Vector((x, 0, 0))


def flat(name, pts, mat, y, back=False):
    """A flat polygon facing -y (or +y) in the plane y: a sign face or a decal on one. Convex
    outlines only (fanned from the first point)."""
    bm = bmesh.new()
    vs = [bm.verts.new((x, y, z)) for x, z in pts]
    for i in range(1, len(vs) - 1):
        q = (vs[0], vs[i], vs[i + 1])
        # wind it so its normal looks towards -y (or +y): the game lights a face by its winding
        n = (Vector(q[1].co) - Vector(q[0].co)).cross(Vector(q[2].co) - Vector(q[0].co))
        if (n.y > 0) != back:
            q = q[::-1]
        bm.faces.new(q)
    return k._add(name, bm, mat, smooth=False)


def strip(name, inner, outer, mat, y, back=False):
    """A band between two polylines in the plane y, facing -y: quads between matching points."""
    bm = bmesh.new()
    a = [bm.verts.new((x, y, z)) for x, z in inner]
    b = [bm.verts.new((x, y, z)) for x, z in outer]
    for i in range(len(a) - 1):
        q = (a[i], b[i], b[i + 1], a[i + 1])
        # wind so the face looks towards -y (or +y)
        n = (Vector(q[1].co) - Vector(q[0].co)).cross(Vector(q[2].co) - Vector(q[0].co))
        if (n.y > 0) != back:
            q = q[::-1]
        bm.faces.new(q)
    return k._add(name, bm, mat, smooth=False)


def plate(name, pts, mat, y0, y1, side_mat=None):
    """A flat plate: the outline `pts` (x, z) from y0 (front) to y1 (back)."""
    bm = bmesh.new()
    f = [bm.verts.new((x, y0, z)) for x, z in pts]
    b = [bm.verts.new((x, y1, z)) for x, z in pts]
    bm.faces.new(f)
    bm.faces.new(b[::-1])
    n = len(pts)
    for i in range(n):
        bm.faces.new((f[i], b[i], b[(i + 1) % n], f[(i + 1) % n]))
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    return k._add(name, bm, mat, smooth=False)


def ngon(r, n, rot=0.0, cx=0.0, cz=0.0):
    return [(cx + r * math.cos(rot + i / n * 2 * PI), cz + r * math.sin(rot + i / n * 2 * PI)) for i in range(n)]


def arc(r, a0, a1, n, cx=0.0, cz=0.0):
    return [(cx + r * math.cos(a0 + (a1 - a0) * i / n), cz + r * math.sin(a0 + (a1 - a0) * i / n)) for i in range(n + 1)]


def triangle(side, cz):
    """Equilateral triangle, point up, centred on its centroid at height cz."""
    h = side * math.sqrt(3) / 2
    return [(-side / 2, cz - h / 3), (side / 2, cz - h / 3), (0.0, cz + 2 * h / 3)]


def shrink(poly, d):
    """Insets a convex polygon (anticlockwise as seen from -y with x right, z up) by d."""
    n = len(poly)
    out = []
    lines = []
    for i in range(n):
        a, b = Vector(poly[i]), Vector(poly[(i + 1) % n])
        t = (b - a).normalized()
        nrm = Vector((-t.y, t.x))      # inward for an anticlockwise outline
        lines.append((a + nrm * d, t))
    for i in range(n):
        (p1, t1), (p2, t2) = lines[i - 1], lines[i]
        den = t1.x * t2.y - t1.y * t2.x
        s = ((p2.x - p1.x) * t2.y - (p2.y - p1.y) * t2.x) / den
        q = p1 + t1 * s
        out.append((q.x, q.y))
    return out


def arrows(name, mat, r, w, n_arrows, y, cx=0.0, cz=0.0, gap=0.55, head=1.0):
    """Curved arrows round a circle, clockwise as seen from the front (a roundabout): each an arc
    band of width w ending in a triangular head."""
    obs = []
    for i in range(n_arrows):
        a0 = PI / 2 - i * 2 * PI / n_arrows
        a1 = a0 - (2 * PI / n_arrows) + gap
        steps = 6
        inner = arc(r - w / 2, a0, a1, steps, cx, cz)
        outer = arc(r + w / 2, a0, a1, steps, cx, cz)
        obs.append(strip(name, inner, outer, mat, y))
        # the head: pointing on round the circle (clockwise)
        t = Vector((math.sin(a1), -math.cos(a1)))
        rad = Vector((math.cos(a1), math.sin(a1)))
        c = Vector((cx, cz)) + rad * r
        hw, hl = w * 1.25 * head, w * 1.5 * head
        pts = [tuple(c + rad * hw), tuple(c + t * hl), tuple(c - rad * hw)]
        obs.append(flat(name + "_head", pts, mat, y))
    return obs


def text(name, s, mat, x, y, z, h, align="CENTER"):
    """Lettering facing -y, its baseline at z. Blender's built-in font, in mixed case for the
    names, stands in for the road-sign alphabet (an approximation: no font file is copied)."""
    return pk.text_mesh(name, s, mat, (x, y, z), h, rot=(PI / 2, 0, 0), align=align)


# ------------------------------------------------------------------------------------------------
# lamps
LAMP_STEEL = dict(h=8.0, reach=0.95, lantern_z=7.95)       # game: town.rs LAMP_STEEL_*
LAMP_CONCRETE = dict(h=7.0, reach=1.0, lantern_z=6.95)     # game: town.rs LAMP_CONCRETE_*


def galv(name, rough=0.5):
    return paint(name, (0.43, 0.44, 0.43), [spots((0.30, 0.31, 0.30), 0.5, 9.0, 0.55, 0.1), spots((0.55, 0.56, 0.54), 0.4, 25.0, 0.6, 0.05),
                                            zband(-0.2, 0.55, (0.03, 0.03, 0.03), a=0.95, soft=0.05),       # bitumen on the planted root
                                            zband(0.5, 0.9, GRIME, a=0.4, soft=1.0)],
                 mottle=0.12, mottle_scale=6.0, rough=rough, surf="metal", metal=0.75)


def lantern_90s(mat, reach, z):
    """A side-entry low-pressure sodium lantern of the late 80s and 90s: a long shallow canopy
    with a rounded nose, its spigot end on the bracket; the bowl under it is the game's glowing
    block (town.rs), so the underside is left as a dark recess."""
    L, W, H = 0.80, 0.30, 0.15
    y0 = -reach + L / 2         # spigot end, the bracket goes in here
    rings = []
    n = 12
    for t in (0.0, 0.08, 0.3, 0.6, 0.85, 0.96, 1.0):
        y = y0 - t * L
        nose = 1.0 - max(0.0, (t - 0.75) / 0.25) ** 2 * 0.55
        w = W / 2 * (0.75 + 0.25 * math.sin(min(t, 0.5) * PI)) * nose
        hh = H * (0.65 + 0.35 * math.sin(min(t * 1.4, 1.0) * PI / 2)) * nose
        ring = []
        for i in range(n):
            a = i / n * 2 * PI
            c, s = math.cos(a), math.sin(a)
            ring.append((w * c, y, z + (hh * s if s > 0 else 0.012 * s)))
        rings.append(ring)
    bm = bmesh.new()
    vs = [[bm.verts.new(p) for p in r] for r in rings]
    for i in range(len(vs) - 1):
        for j in range(n):
            bm.faces.new((vs[i][j], vs[i][(j + 1) % n], vs[i + 1][(j + 1) % n], vs[i + 1][j]))
    bm.faces.new(vs[0])
    bm.faces.new(vs[-1][::-1])
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    ob = k._add("canopy", bm, mat)
    k.sharp(ob, 50)
    dark = paint("recess", (0.02, 0.02, 0.02), rough=0.6, surf="plastic")
    k.box("recess", (W * 0.66, L * 0.72, 0.01), (0, y0 - L * 0.52, z - 0.006), dark)
    k.box("photocell", (0.05, 0.05, 0.045), (0, y0 - L * 0.25, z + H + 0.015), paint("cell", (0.05, 0.05, 0.05), rough=0.4, surf="plastic"))
    k.cyl("cell_cap", 0.03, 0.03, (0, y0 - L * 0.25, z + H + 0.05), paint("cell_dome", (0.25, 0.28, 0.32), rough=0.2, surf="plastic"), segs=8)
    return y0


def lamp_steel():
    """Galvanised steel column, 8 m, planted, with a short upswept bracket and a 90s lantern."""
    P = LAMP_STEEL
    g = galv("galv")
    h = P["h"]
    k.lathe("column", [(0.090, -0.05), (0.090, 0.95), (0.084, 1.0), (0.070, h - 0.6), (0.066, h - 0.4), (0.0, h - 0.38)], (0, 0, 0), g, segs=12)
    # access door on the side away from the road, and its frame
    k.box("door", (0.10, 0.03, 0.42), (0, 0.085, 0.78), galv("door"), bevel=0.004)
    k.box("plate", (0.07, 0.006, 0.10), (0, -0.088, 2.5), paint("idplate", (0.75, 0.62, 0.05), [{"c": (0, -0.1, 2.5), "r": (0.02, 0.1, 0.02), "col": (0.02, 0.02, 0.02), "a": 1.0, "soft": 0.2}], rough=0.5, surf="paint"))
    # the bracket: up out of the column top and over the road, rising about 5 degrees
    z = P["lantern_z"]
    y0 = -P["reach"] + 0.40
    k.tube("bracket", [(0, 0, h - 0.6), (0, 0, h - 0.25), (0, -0.12, z + 0.06), (0, -0.4, z + 0.05), (0, y0 + 0.02, z + 0.035)], 0.03, g, segs=8)
    lantern_90s(paint("lantern", (0.52, 0.53, 0.52), [spots(GRIME, 0.5, 14.0), {"c": (0, -1, z + 0.2), "r": (1, 1, 0.1), "col": (0.2, 0.22, 0.2), "a": 0.4, "soft": 1.0}],
                      mottle=0.08, rough=0.45, surf="paint"), P["reach"], z)
    return (0.4, 1.4, h + 0.2)


def lamp_concrete():
    """A 1960s precast concrete column, 7 m, octagonal, tapering, its swan-neck bracket cast with
    it, an older bowl lantern on the end; stained and lichened."""
    P = LAMP_CONCRETE
    h = P["h"]
    conc = paint("concrete", (0.36, 0.355, 0.33), [zband(-0.2, 0.6, (0.22, 0.21, 0.18), a=0.6, soft=1.0),
                                                   spots((0.18, 0.20, 0.12), 0.55, 4.0, 0.62, 0.08),         # lichen and soot
                                                   {"c": (0, 0, 4), "r": (99, 99, 99), "col": (0.28, 0.27, 0.24), "a": 0.5, "soft": 0.1, "noise": 3.0, "thresh": 0.55, "width": 0.2, "stretch": (1.0, 1.0, 0.1)},
                                                   spots((0.62, 0.61, 0.57), 0.3, 30.0, 0.65, 0.04)],
                 mottle=0.2, mottle_scale=8.0, rough=0.9, surf="stone", bump=0.7)
    k.lathe("column", [(0.13, -0.05), (0.13, 1.4), (0.118, 1.5), (0.085, h - 0.3), (0.07, h - 0.05), (0.0, h)], (0, 0, 0), conc, segs=8)
    k.box("door", (0.14, 0.02, 0.36), (0, 0.118, 0.85), paint("door", (0.12, 0.14, 0.12), [spots(RUST, 0.7, 30.0, 0.5, 0.1)], rough=0.6, surf="iron"))
    # swan neck: out of the top, over and down to the lantern; a square section, thinning
    z = P["lantern_z"]
    reach = P["reach"]
    pts = []
    for i in range(9):
        t = i / 8
        a = t * PI * 0.62
        pts.append((0, -reach * 0.62 * math.sin(a) / math.sin(PI * 0.62) - reach * 0.38 * max(0.0, t - 0.75) / 0.25, h - 0.25 + 0.55 * math.sin(t * PI) * 0.9 + (z + 0.24 - h + 0.25) * t))
    k.sweep("neck", pts, [(-0.05, -0.05), (0.05, -0.05), (0.05, 0.05), (-0.05, 0.05)], conc, side=(1, 0, 0), smooth=True)
    # the lantern: a hood over a short drop (the glowing bowl is the game's)
    hood = paint("hood", (0.26, 0.27, 0.26), [spots(GRIME, 0.6, 12.0), spots((0.4, 0.4, 0.38), 0.4, 30.0)], mottle=0.1, rough=0.5, surf="paint")
    k.lathe("hood", [(0.0, 0.20), (0.06, 0.19), (0.17, 0.12), (0.24, 0.05), (0.25, 0.02), (0.24, 0.0), (0.0, 0.0)], (0, -reach, z), hood, segs=14)
    k.cyl("spigot", 0.04, 0.12, (0, -reach, z + 0.24), hood, segs=8)
    k.cyl("recess", 0.22, 0.01, (0, -reach, z - 0.004), paint("recess", (0.02, 0.02, 0.02), rough=0.6, surf="plastic"), segs=14)
    return (0.4, 1.5, h + 0.3)


# ------------------------------------------------------------------------------------------------
RAIL = dict(length=2.0, height=1.0)      # game: town.rs RAIL_PANEL


def rail_paint():
    return paint("rail_paint", (0.62, 0.63, 0.61), [spots((0.36, 0.37, 0.36), 0.7, 22.0, 0.66, 0.04),       # chips showing the galvanising
                                                    spots(RUST, 0.6, 40.0, 0.7, 0.03), zband(-0.2, 0.35, GRIME, a=0.6, soft=1.0),
                                                    {"c": (0, 0, 0.6), "r": (99, 99, 99), "col": (0.45, 0.45, 0.43), "a": 0.4, "soft": 0.1, "noise": 3.0, "thresh": 0.5, "width": 0.3}],
                 mottle=0.08, mottle_scale=10.0, wear=0.1, rough=0.55, surf="paint")


def railing_panel():
    """2 m of pedestrian guard railing, the common painted steel pattern: square posts, a top
    rail, a bottom rail and a mid rail, flat vertical bars between the bottom and mid rails and
    the band above the mid rail left open (the visibility gap drivers see children through).
    The post is at the panel's -x end; the panel runs to +x."""
    m = rail_paint()
    L, H = RAIL["length"], RAIL["height"]
    k.box("post", (0.05, 0.05, H + 0.08), (-L / 2, 0, (H + 0.08) / 2 - 0.05), m)
    k.box("post_cap", (0.065, 0.065, 0.02), (-L / 2, 0, H + 0.04), m)
    for z, hgt in ((H, 0.045), (0.66, 0.035), (0.16, 0.035)):
        k.box("rail", (L - 0.05, 0.03, hgt), (0.0, 0, z - hgt / 2), m)
    n = 15
    for i in range(n):
        x = -L / 2 + 0.025 + (L - 0.05) * (i + 0.5) / n
        k.box("bar", (0.012, 0.025, 0.66 - 0.16), (x, 0, (0.66 + 0.16) / 2 - 0.0175), m)
    return (L, 0.1, H)


def railing_post():
    m = rail_paint()
    H = RAIL["height"]
    k.box("post", (0.05, 0.05, H + 0.08), (0, 0, (H + 0.08) / 2 - 0.05), m)
    k.box("post_cap", (0.065, 0.065, 0.02), (0, 0, H + 0.04), m)
    return (0.1, 0.1, H)


# ------------------------------------------------------------------------------------------------
def cabinet_green(name, base):
    return paint(name, base, [spots((0.30, 0.30, 0.26), 0.25, 40.0, 0.68, 0.03),          # scuffs and chips
                              spots((0.02, 0.02, 0.02), 0.15, 5.0, 0.62, 0.08), zband(-0.2, 0.3, GRIME, a=0.6, soft=1.0),
                              {"c": (0, 0, 1.4), "r": (99, 99, 0.3), "col": (0.32, 0.36, 0.30), "a": 0.35, "soft": 1.0}],     # sun-faded top
                 mottle=0.08, mottle_scale=6.0, wear=0.1, rough=0.6, surf="paint")


def cabinet_bt():
    """A street cabinet of the telephone network (where the street's lines are cross-connected):
    dark green, a hipped lid overhanging a little, two doors with a lock each, louvres, a stencilled
    number and a fly-poster's scrap. No company badge."""
    W, D, H = 1.05, 0.42, 1.18
    g = cabinet_green("bt_green", (0.05, 0.14, 0.08))
    k.box("plinth", (W + 0.06, D + 0.06, 0.08), (0, 0, 0.04), paint("plinth", (0.40, 0.39, 0.36), grime(0.1, 0.5), mottle=0.2, rough=0.9, surf="stone"))
    k.box("body", (W, D, H - 0.12), (0, 0, 0.08 + (H - 0.12) / 2), g, bevel=0.01)
    k.box("lid", (W + 0.05, D + 0.05, 0.05), (0, 0, H - 0.015), g, taper=(0.93, 0.8), bevel=0.006)
    for s in (-1, 1):
        k.box("door_line", (0.006, 0.004, H - 0.3), (s * 0.0, -D / 2 - 0.002, 0.62), paint("seam", (0.01, 0.02, 0.01), rough=0.8))
        k.box("lock", (0.035, 0.012, 0.035), (s * 0.09, -D / 2 - 0.006, 0.80), paint("lock", (0.35, 0.36, 0.35), rough=0.35, surf="metal"))
        k.box("louvre", (0.30, 0.01, 0.12), (s * 0.27, -D / 2 - 0.004, 0.25), paint("louvre", (0.03, 0.08, 0.05), stripes=[dict(axis="z", period=0.025, duty=0.4, col=(0.0, 0.0, 0.0), a=0.9)], rough=0.6, surf="paint"))
    ink = paint("stencil", (0.85, 0.85, 0.80), rough=0.7, surf="paint")
    text("number", "PCP 14", ink, 0.27, -D / 2 - 0.003, 0.92, 0.07)
    poster = paint("poster", (0.70, 0.66, 0.52), [{"c": (-0.3, -0.3, 0.75), "r": (0.08, 0.3, 0.1), "col": (0.6, 0.1, 0.1), "a": 0.7, "soft": 0.3},
                                                 spots((0.2, 0.2, 0.2), 0.5, 60.0, 0.55, 0.05)], mottle=0.15, rough=0.9, surf="paper")
    k.box("poster", (0.24, 0.003, 0.32), (-0.30, -D / 2 - 0.003, 0.70), poster, rot=(0, 0.06, 0))
    return (W, D, H)


def cabinet_signal():
    """The traffic signals' controller: taller, narrower, olive green with louvred sides and a
    sloping top, on a concrete base."""
    W, D, H = 0.80, 0.50, 1.40
    g = cabinet_green("sig_green", (0.13, 0.17, 0.09))
    k.box("plinth", (W + 0.08, D + 0.08, 0.10), (0, 0, 0.05), paint("plinth", (0.40, 0.39, 0.36), grime(0.12, 0.5), mottle=0.2, rough=0.9, surf="stone"))
    k.box("body", (W, D, H - 0.18), (0, 0, 0.10 + (H - 0.18) / 2), g, bevel=0.012)
    k.box("roof", (W + 0.04, D + 0.06, 0.08), (0, 0, H - 0.04), g, taper=(1.0, 0.7), bevel=0.006)
    k.box("door_seam", (W - 0.1, 0.004, 0.006), (0, -D / 2 - 0.002, 0.18), paint("seam", (0.01, 0.02, 0.01), rough=0.8))
    k.box("lock", (0.03, 0.012, 0.05), (0.30, -D / 2 - 0.006, 0.9), paint("lock", (0.35, 0.36, 0.35), rough=0.35, surf="metal"))
    lv = paint("louvre_s", (0.06, 0.08, 0.04), stripes=[dict(axis="z", period=0.03, duty=0.4, col=(0.0, 0.0, 0.0), a=0.9)], rough=0.6, surf="paint")
    for s in (-1, 1):
        k.box("louvre", (0.01, 0.32, 0.30), (s * (W / 2 + 0.004), 0, 1.0), lv)
    ink = paint("stencil", (0.08, 0.08, 0.08), rough=0.7, surf="paint")
    k.box("label", (0.22, 0.004, 0.08), (-0.2, -D / 2 - 0.003, 1.1), paint("label", (0.82, 0.80, 0.70), rough=0.6, surf="paint"))
    text("label_t", "J 3", ink, -0.2, -D / 2 - 0.006, 1.08, 0.045)
    return (W, D, H)


# ------------------------------------------------------------------------------------------------
POLE = dict(h=8.8, arm_z=8.25, wires=(-0.55, 0.55), wire_z=8.33, dp_z=7.6)    # game: town.rs POLE_*


def pole():
    """A wooden telephone pole: creosoted, weathered grey towards the top, a crossarm with white
    insulators for the wires along the road, a distribution point lower down where the drop
    wires to the houses are clamped, steps from 2.5 m, a number plate and the date nails."""
    P = POLE
    h = P["h"]
    wood = paint("creosote", (0.16, 0.11, 0.07), [zband(3.0, 9.5, (0.30, 0.28, 0.25), a=0.6, soft=1.0),        # weathered silver-grey higher up
                                                 zband(-0.3, 0.4, (0.05, 0.04, 0.03), a=0.8, soft=1.0),
                                                 {"c": (0, 0, 4), "r": (99, 99, 99), "col": (0.06, 0.04, 0.03), "a": 0.7, "soft": 0.1, "noise": 6.0, "thresh": 0.5, "width": 0.15, "stretch": (1.0, 1.0, 0.06)}],
                 mottle=0.15, mottle_scale=10.0, rough=0.85, surf="wood", grain=0.6)
    k.lathe("pole", [(0.135, -0.05), (0.125, 2.0), (0.095, h - 0.05), (0.06, h), (0.0, h + 0.01)], (0, 0, 0), wood, segs=10)
    arm = paint("arm", (0.24, 0.20, 0.14), [spots((0.12, 0.10, 0.07), 0.5, 12.0)], mottle=0.15, rough=0.85, surf="wood", grain=0.5)
    k.box("crossarm", (1.30, 0.08, 0.09), (0, -0.13, P["arm_z"]), arm)
    for s in (-1, 1):
        k.box("brace", (0.03, 0.02, 0.55), (s * 0.22, -0.12, P["arm_z"] - 0.24), paint("brace", (0.18, 0.18, 0.17), [spots(RUST, 0.6, 20.0)], rough=0.6, surf="iron"), rot=(0, s * 0.7, 0))
    china = paint("insulator", (0.78, 0.78, 0.74), [spots(GRIME, 0.4, 20.0)], mottle=0.04, rough=0.2, surf="gloss")
    for x in (-0.55, -0.25, 0.25, 0.55):
        k.cyl("spindle", 0.008, 0.06, (x, -0.13, P["arm_z"] + 0.07), paint("spindle", (0.2, 0.2, 0.2), rough=0.5, surf="iron"), segs=5)
        k.lathe("insulator", [(0.0, 0.0), (0.035, 0.0), (0.04, 0.03), (0.025, 0.04), (0.028, 0.065), (0.0, 0.075)], (x, -0.13, P["arm_z"] + 0.045), china, segs=8)
    # the distribution point: a small black box with the drop wires' clamps round a ring
    k.box("dp", (0.12, 0.08, 0.20), (0, -0.14, P["dp_z"]), paint("dp", (0.04, 0.04, 0.04), [spots(GRIME, 0.5, 15.0)], rough=0.5, surf="plastic"), bevel=0.01)
    k.lathe("ring", [(0.105, -0.02), (0.13, -0.02), (0.13, 0.02), (0.105, 0.02)], (0, 0, P["dp_z"] + 0.3), paint("ring", (0.25, 0.25, 0.24), rough=0.5, surf="iron"), segs=10, closed=True)
    # a cable down the pole into the ground (in a split duct up to 3 m)
    k.box("duct", (0.05, 0.03, 3.0), (0, 0.12, 1.45), paint("duct", (0.10, 0.10, 0.10), grime(0.3, 0.5), rough=0.6, surf="plastic"))
    k.tube("riser", [(0, 0.115, 2.9), (0, 0.11, 6.0), (0, 0.06, P["dp_z"] - 0.1), (0, -0.05, P["dp_z"] - 0.08)], 0.012, paint("cable", (0.03, 0.03, 0.03), rough=0.5, surf="rubber"), segs=5)
    steel = paint("steps", (0.30, 0.30, 0.29), [spots(RUST, 0.7, 25.0, 0.5, 0.1)], rough=0.5, surf="iron")
    for i in range(10):
        z = 2.6 + i * 0.45
        s = 1 if i % 2 == 0 else -1
        r = 0.125 - 0.03 * (z / h)
        k.box("step", (0.22, 0.02, 0.02), (s * (r + 0.09), 0, z), steel)
    k.box("plate", (0.08, 0.004, 0.11), (0, -0.128, 2.0), paint("plate", (0.75, 0.74, 0.70), [{"c": (0, -0.2, 2.0), "r": (0.03, 0.2, 0.004), "col": (0.05, 0.05, 0.05), "a": 0.9, "soft": 0.3}], rough=0.5, surf="metal"), rot=(0.02, 0, 0))
    return (1.3, 0.3, h)


# ------------------------------------------------------------------------------------------------
SIGNAL = dict(pole_h=3.6, lens=(3.25, 2.95, 2.65), lens_y=-0.17, button_z=1.1)       # game: town.rs SIGNAL_*


def signal():
    """A UK 3-aspect signal head on a grey pole: a black polycarbonate head of three aspects
    with hoods, a black backboard with a white border, a pedestrian push-button unit on the pole
    facing the kerb. The lenses are dark; the game puts the lit aspects in front of them."""
    P = SIGNAL
    grey = paint("pole_grey", (0.40, 0.41, 0.40), [spots((0.28, 0.29, 0.28), 0.5, 10.0), zband(-0.2, 0.6, GRIME, a=0.6, soft=1.0), spots(RUST, 0.4, 40.0, 0.7, 0.03)],
                 mottle=0.1, mottle_scale=8.0, wear=0.1, rough=0.5, surf="paint")
    k.cyl("pole", 0.057, P["pole_h"] + 0.05, (0, 0, (P["pole_h"] - 0.05) / 2), grey, segs=10)
    k.cyl("cap", 0.065, 0.03, (0, 0, P["pole_h"] + 0.0), grey, segs=10)
    black = paint("head", (0.025, 0.025, 0.027), [spots((0.10, 0.10, 0.10), 0.35, 14.0)], mottle=0.06, rough=0.35, surf="plastic")
    zc = P["lens"][1]
    k.box("housing", (0.30, 0.22, 0.92), (0, -0.04, zc), black, bevel=0.02)
    for z in P["lens"]:
        # a hood (open below), the lens recessed in it
        k.box("hood_top", (0.28, 0.20, 0.012), (0, -0.25, z + 0.13), black, rot=(0.12, 0, 0))
        for s in (-1, 1):
            k.box("hood_side", (0.012, 0.20, 0.25), (s * 0.135, -0.25, z + 0.01), black)
        k.cyl("lens", 0.105, 0.02, (0, -0.155, z), paint("lens_off", (0.05, 0.05, 0.05), rough=0.15, surf="glass"), rot=(PI / 2, 0, 0), segs=12)
    board = paint("board", (0.02, 0.02, 0.022), [], rough=0.5, surf="paint")
    border = paint("board_border", (0.80, 0.80, 0.76), [spots(GRIME, 0.4, 10.0)], rough=0.5, surf="paint")
    bw, bh = 0.62, 1.20
    plate("board", [(-bw / 2, zc - bh / 2), (bw / 2, zc - bh / 2), (bw / 2, zc + bh / 2), (-bw / 2, zc + bh / 2)], board, 0.075, 0.085)
    inner = [(-bw / 2 + 0.05, zc - bh / 2 + 0.05), (bw / 2 - 0.05, zc - bh / 2 + 0.05), (bw / 2 - 0.05, zc + bh / 2 - 0.05), (-bw / 2 + 0.05, zc + bh / 2 - 0.05)]
    outer = [(-bw / 2, zc - bh / 2), (bw / 2, zc - bh / 2), (bw / 2, zc + bh / 2), (-bw / 2, zc + bh / 2)]
    strip("border", inner + inner[:1], outer + outer[:1], border, 0.0745)
    # the bracket that clamps the head to the pole
    k.box("clamp", (0.12, 0.14, 0.06), (0, 0.06, zc + 0.3), grey)
    k.box("clamp", (0.12, 0.14, 0.06), (0, 0.06, zc - 0.3), grey)
    # push-button unit, on the side of the pole facing -x (away from the road: the game turns the
    # head to face the traffic, which puts the road on +x)
    unit = paint("button_unit", (0.70, 0.70, 0.66), [zband(1.2, 1.35, (0.02, 0.02, 0.02), a=1.0, soft=0.05), spots(GRIME, 0.5, 15.0)], mottle=0.06, rough=0.45, surf="plastic")
    bz = P["button_z"]
    k.box("button_box", (0.10, 0.16, 0.34), (-0.11, 0, bz + 0.1), unit, bevel=0.01)
    k.box("wait", (0.006, 0.12, 0.06), (-0.163, 0, bz + 0.2), paint("wait", (0.05, 0.04, 0.03), [], rough=0.3, surf="glass"))
    k.cyl("button", 0.022, 0.012, (-0.163, 0, bz + 0.04), paint("button", (0.15, 0.15, 0.15), rough=0.4, surf="plastic"), rot=(0, PI / 2, 0), segs=8)
    ink = paint("btext", (0.85, 0.75, 0.25), rough=0.5, surf="paint")
    pk.text_mesh("wait_t", "WAIT", ink, (-0.167, 0, bz + 0.185), 0.03, rot=(PI / 2, 0, -PI / 2))
    return (0.7, 0.5, P["pole_h"])


# ------------------------------------------------------------------------------------------------
ARMCO = dict(length=4.0)      # game: town.rs ARMCO_LEN


def armco():
    """4 m of double-sided corrugated steel beam on the central reservation: galvanised, dulled,
    spray-dirtied. Posts at the -x end and the middle (the next length brings the next)."""
    L = ARMCO["length"]
    g = paint("armco_galv", (0.47, 0.48, 0.47), [zband(-0.2, 0.75, (0.22, 0.20, 0.17), a=0.45, soft=1.0),
                                                  spots((0.36, 0.37, 0.36), 0.5, 4.0, 0.55, 0.12), spots(RUST, 0.35, 30.0, 0.72, 0.03),
                                                  {"c": (0, 0, 0.6), "r": (99, 99, 99), "col": (0.6, 0.6, 0.58), "a": 0.4, "soft": 0.1, "noise": 1.5, "thresh": 0.5, "width": 0.3, "stretch": (0.1, 1.0, 1.0)}],
              mottle=0.12, mottle_scale=3.0, rough=0.55, surf="metal", metal=0.7)
    # the corrugated (W) section, 0.31 m deep, 0.08 m out
    W = [(0.155, 0.0), (0.12, 0.03), (0.075, 0.08), (0.04, 0.08), (0.0, 0.035), (-0.04, 0.08), (-0.075, 0.08), (-0.12, 0.03), (-0.155, 0.0)]
    zc = 0.61
    for s in (-1, 1):
        y0 = s * 0.10
        sec = [(z, s * o) for z, o in W]
        bm = bmesh.new()
        rings = [[bm.verts.new((x, y0 + o, zc + z)) for z, o in sec] for x in (-L / 2, L / 2)]
        back = [[bm.verts.new((x, y0 + o - s * 0.004, zc + z)) for z, o in sec] for x in (-L / 2, L / 2)]
        for i in range(len(sec) - 1):
            bm.faces.new((rings[0][i], rings[0][i + 1], rings[1][i + 1], rings[1][i]))
            bm.faces.new((back[0][i], back[1][i], back[1][i + 1], back[0][i + 1]))       # the back, seen from the post side
        bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
        ob = k._add("beam", bm, g, smooth=True)
        k.sharp(ob, 50)
        for x in (-L / 2, 0.0):
            k.box("spacer", (0.06, 0.08, 0.20), (x, s * 0.06, zc), g)
    for x in (-L / 2, 0.0):
        k.box("post", (0.10, 0.06, 0.78), (x, 0, 0.36), g)
        k.box("post_flange", (0.10, 0.10, 0.01), (x, 0, 0.75), g)
    return (L, 0.4, 0.9)


# ------------------------------------------------------------------------------------------------
# road signs: grey posts, aluminium backs, faces built up as flat layers just in front of the face
SIGN_FACE = 0.0          # the face plate's front (y)


def sign_back():
    return paint("sign_back", (0.44, 0.45, 0.45), [spots(GRIME, 0.5, 8.0), {"c": (0, 0, 2.5), "r": (99, 99, 0.6), "col": (0.30, 0.31, 0.30), "a": 0.4, "soft": 1.0}],
                 mottle=0.1, rough=0.5, surf="metal", metal=0.6)


def sign_post(h, x=0.0, r=0.038):
    g = paint("post", (0.40, 0.41, 0.40), [spots((0.28, 0.29, 0.28), 0.5, 10.0), zband(-0.2, 0.5, GRIME, a=0.6, soft=1.0)], mottle=0.1, rough=0.5, surf="paint")
    k.cyl("post", r, h + 0.05, (x, 0.04, (h - 0.05) / 2), g, segs=8)
    k.cyl("post_cap", r + 0.006, 0.02, (x, 0.04, h), g, segs=8)


def face_mats():
    m = {}
    m["red"] = paint("sign_red", (0.55, 0.03, 0.03), [spots((0.45, 0.10, 0.08), 0.4, 6.0)], mottle=0.05, rough=0.35, surf="paint")
    m["white"] = paint("sign_white", (0.82, 0.82, 0.79), [spots((0.62, 0.62, 0.58), 0.5, 5.0), spots(GRIME, 0.3, 15.0, 0.64)], mottle=0.04, rough=0.35, surf="paint")
    m["black"] = paint("sign_black", (0.02, 0.02, 0.022), mottle=0.04, rough=0.4, surf="paint")
    m["blue"] = paint("sign_blue", (0.02, 0.12, 0.42), [spots((0.08, 0.18, 0.45), 0.4, 6.0)], mottle=0.05, rough=0.35, surf="paint")
    m["green"] = paint("sign_green", (0.0, 0.17, 0.09), [spots((0.05, 0.22, 0.13), 0.4, 6.0), spots(GRIME, 0.25, 12.0, 0.64)], mottle=0.05, rough=0.35, surf="paint")
    m["yellow"] = paint("sign_yellow", (0.80, 0.62, 0.02), mottle=0.04, rough=0.35, surf="paint")
    return m


SIGN_WARN = dict(side=0.75, bottom=1.6)


def warning_triangle(m, cz):
    """A red-bordered triangle with a white field: returns the field's outline."""
    T = triangle(SIGN_WARN["side"], cz)
    plate("tri", T, sign_back(), -0.004, 0.006)
    flat("tri_red", T, m["red"], -0.0045)
    field = shrink(T, 0.075)
    flat("tri_white", field, m["white"], -0.0055)
    return field


def sign_roundabout():
    """Warning: roundabout ahead (three arrows chasing round, black on white in a red triangle)."""
    m = face_mats()
    S = SIGN_WARN
    h = S["side"] * math.sqrt(3) / 2
    cz = S["bottom"] + h / 3
    sign_post(S["bottom"] + h - 0.05)
    warning_triangle(m, cz)
    arrows("ring", m["black"], 0.115, 0.035, 3, -0.0065, 0, cz - 0.01, gap=0.75)
    return (0.8, 0.2, S["bottom"] + h)


def sign_school():
    """Warning: school (two children walking, black on white) with the plate under it."""
    m = face_mats()
    S = SIGN_WARN
    h = S["side"] * math.sqrt(3) / 2
    cz = S["bottom"] + h / 3
    sign_post(S["bottom"] + h - 0.05)
    warning_triangle(m, cz)
    # the children: the bigger leading the smaller by the hand, walking to the left
    for (x, s) in ((-0.05, 1.0), (0.07, 0.8)):
        z0 = cz - 0.16
        hd = ngon(0.028 * s, 8, cx=x, cz=z0 + 0.25 * s)
        flat("child_head", hd, m["black"], -0.0065)
        body = [(x - 0.03 * s, z0 + 0.10 * s), (x + 0.03 * s, z0 + 0.10 * s), (x + 0.026 * s, z0 + 0.215 * s), (x - 0.026 * s, z0 + 0.215 * s)]
        flat("child_body", body, m["black"], -0.0065)
        for lx, ang in ((-1, -0.35), (1, 0.3)):
            a = Vector((x + lx * 0.012 * s, z0 + 0.105 * s))
            b = a + Vector((math.sin(ang), -math.cos(ang))) * 0.105 * s
            d = Vector((0.011 * s, 0))
            flat("child_leg", [tuple(a - d), tuple(b - d), tuple(b + d), tuple(a + d)], m["black"], -0.0065)
    flat("child_hands", [(-0.03, cz - 0.005), (0.06, cz - 0.02), (0.06, cz - 0.005), (-0.03, cz + 0.01)], m["black"], -0.0065)
    # the plate below
    pw, ph = 0.50, 0.17
    pz = S["bottom"] - 0.06 - ph / 2
    plate("plate", [(-pw / 2, pz - ph / 2), (pw / 2, pz - ph / 2), (pw / 2, pz + ph / 2), (-pw / 2, pz + ph / 2)], sign_back(), -0.004, 0.006)
    flat("plate_face", [(-pw / 2, pz - ph / 2), (pw / 2, pz - ph / 2), (pw / 2, pz + ph / 2), (-pw / 2, pz + ph / 2)], m["white"], -0.0045)
    text("plate_t", "School", m["black"], 0.0, -0.0055, pz - 0.035, 0.10)
    return (0.8, 0.2, S["bottom"] + h)


def roundel(m, cz, r, ring_mat, field_mat, ring_w):
    plate("disc", ngon(r, 24, cx=0, cz=cz), sign_back(), -0.004, 0.006)
    flat("disc_face", ngon(r, 24, cx=0, cz=cz), ring_mat, -0.0045)
    if field_mat is not None:
        flat("disc_field", ngon(r - ring_w, 24, cx=0, cz=cz), field_mat, -0.0055)


def sign_limit30():
    """Speed limit 30: a red ring, white field, black figures."""
    m = face_mats()
    r, cz = 0.30, 2.0
    sign_post(cz + r - 0.05)
    roundel(m, cz, r, m["red"], m["white"], 0.06)
    text("limit_t", "30", m["black"], 0.0, -0.0065, cz - 0.11, 0.30)
    return (0.6, 0.2, cz + r)


def sign_mini():
    """Mini-roundabout: three white arrows chasing round on a blue disc."""
    m = face_mats()
    r, cz = 0.30, 2.0
    sign_post(cz + r - 0.05)
    roundel(m, cz, r, m["blue"], None, 0.0)
    arrows("mini", m["white"], 0.15, 0.05, 3, -0.0055, 0, cz, gap=0.7)
    return (0.6, 0.2, cz + r)


def sign_primary():
    """A primary-route advance direction sign of the map type: green, a white border, white
    names in mixed case and a yellow route number, the roundabout ahead as a ring with its arms.
    The lettering is Blender's built-in font, an approximation of the road-sign alphabet."""
    m = face_mats()
    W, H, z0 = 2.6, 1.7, 1.1
    for x in (-0.85, 0.85):
        sign_post(z0 + H - 0.1, x=x, r=0.05)
    box = [(-W / 2, z0), (W / 2, z0), (W / 2, z0 + H), (-W / 2, z0 + H)]
    plate("panel", box, sign_back(), -0.004, 0.008)
    flat("panel_white", box, m["white"], -0.0045)
    flat("panel_green", shrink(box, 0.05), m["green"], -0.0055)
    y = -0.0065
    cx, rz = 0.0, z0 + 1.0
    # the stem up from the foot, the ring, and three arms with heads
    flat("stem", [(-0.05, z0 + 0.12), (0.05, z0 + 0.12), (0.05, rz - 0.2), (-0.05, rz - 0.2)], m["white"], y)
    inner, outer = ngon(0.13, 20, cx=cx, cz=rz), ngon(0.2, 20, cx=cx, cz=rz)
    strip("ring", inner + inner[:1], outer + outer[:1], m["white"], y)
    for d in ((-1, 0), (1, 0), (0, 1)):
        a = Vector((cx, rz)) + Vector(d) * 0.2
        b = Vector((cx, rz)) + Vector(d) * (0.62 if d[1] == 0 else 0.42)
        n = Vector((-d[1], d[0])) * 0.045
        flat("arm", [tuple(a - n), tuple(b - n), tuple(b + n), tuple(a + n)], m["white"], y)
        t = Vector(d)
        hn = Vector((-d[1], d[0])) * 0.11
        flat("arm_head", [tuple(b - hn), tuple(b + t * 0.16), tuple(b + hn)], m["white"], y)
    text("dest_ahead", "Howe Bank", m["white"], 0.0, y - 0.001, rz + 0.45 + 0.13, 0.15)
    text("dest_left", "Skelby", m["white"], -0.78, y - 0.001, rz + 0.16, 0.15, align="CENTER")
    text("dest_left2", "Town Centre", m["white"], -0.78, y - 0.001, rz - 0.34, 0.11, align="CENTER")
    text("dest_right", "Langrigg", m["white"], 0.78, y - 0.001, rz + 0.16, 0.15, align="CENTER")
    # the route number in a yellow-figure bracket, as a primary route carries it
    text("route", "(A1099)", m["yellow"], 0.78, y - 0.001, rz - 0.34, 0.13, align="CENTER")
    return (W, 0.3, z0 + H)


# ------------------------------------------------------------------------------------------------
# families: [(part, builder)], atlas size
FAMILIES = {
    "lamp": ([("steel", lamp_steel), ("concrete", lamp_concrete)], 512),
    "railing": ([("panel", railing_panel), ("post", railing_post)], 256),
    "cabinet": ([("bt", cabinet_bt), ("signal", cabinet_signal)], 512),
    "pole": ([("body", pole)], 256),
    "signal": ([("body", signal)], 256),
    "armco": ([("body", armco)], 256),
    "signs": ([("roundabout", sign_roundabout), ("school", sign_school), ("limit30", sign_limit30), ("mini", sign_mini), ("primary", sign_primary)], 512),
}
GREY = (0.22, 0.22, 0.23)


def build(fam):
    global k
    k = pk.begin()
    k.skeleton = None
    k.bevel_r = 0.004
    pk.DEFAULT_SURF, pk.FOLD = "paint", 0.0
    parts, tex = FAMILIES[fam]
    x = 0.0
    sizes = []
    for i, (name, fn) in enumerate(parts):
        # leave room: each part's own width, plus a gap so nothing shades a neighbour
        part(name, x)
        size = fn()
        sizes.append(size)
        x += max(size[0], 1.0) + 2.5
    k.origin = Vector((0, 0, 0))
    span = x - 2.5
    h = max(s[2] for s in sizes)
    R = max(span, h)
    tex = int(ARGS.get("tex", tex))
    cx = (span - max(sizes[-1][0], 1.0)) / 2
    # a whole view, and a close one of the working end (the top of a tall thing)
    zt = h * 0.82 if h > 3.0 else h * 0.5
    rc = max(span * 0.7, 2.2)
    views = (("a", (cx + 0.8 * R, -1.9 * R, 0.5 * h + 0.25 * R), (cx, 0, h * 0.5), 40), ("b", (cx + 0.5 * rc, -1.3 * rc, zt + 0.25 * rc), (cx, 0, zt), 40))
    res = (int(ARGS.get("w", 900)), int(ARGS.get("h", 700)))
    if QUICK:
        return {"previews": k.previews("prop_%s_q" % fam, None, views, res=res, ground=GREY, samples=16, sheet=2)[-1:]}
    ss_ = int(ARGS.get("ss", 2))
    r = k.finish("prop_" + fam, tex=tex * ss_, ao_strength=0.8, margin=0.006, bake_margin=max(3, tex * ss_ // 128), previews=views, sharp=40, res=res, ground=GREY, sheet=2, maps_view=False)
    pk.downsample_all(r, ss_, "prop_" + fam, ("maps", (cx + 0.6 * R, -1.1 * R, 0.5 * h + 0.3 * R), (cx, 0, h * 0.45), 50), res=(900, 700), ground=GREY)
    return {"tris": r["total_tris"], "parts": {p: s["tris"] for p, s in r["parts"].items()}, "tex": tex, "sheet": r["previews"][-1], "bake_seconds": r["bake_seconds"]}


result = {}
for nm in (ONLY or list(FAMILIES)):
    result[nm] = build(nm)
