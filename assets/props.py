# Job props and street furniture: each is exported to game/assets/prop_<name>.{hwm,png,json}, with its
# origin on the ground under the middle. One part `body` unless noted (wheelie: `body_paint` is the
# tintable neutral-grey bin and lid, `body` the wheels, axle and handle). See assets/PEOPLE.md.
#
#   node harness/blender.mjs run assets/props.py --port 9879 only=fridge
#   node harness/blender.mjs run assets/props.py --port 9879 only=fridge quick=1     unbaked look
#   node harness/blender.mjs run assets/props.py --port 9879 lineup=1                render the exported set
import sys, os, importlib, math, random
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hwm
importlib.reload(hwm)
import person_kit as pk
importlib.reload(pk)
from person_kit import PI, lerp, ss, bump, mixc, mulc, zband, paint
import bpy, bmesh
import numpy as np
import sdf
importlib.reload(sdf)
from mathutils import Vector, Matrix, Euler, noise

ARGS = globals().get("ARGS", {})
ONLY = [s for s in str(ARGS.get("only", "")).split(",") if s]
QUICK = bool(ARGS.get("quick", 0))

RUST = (0.20, 0.065, 0.018)
GRIME = (0.10, 0.085, 0.06)
k = None


def rust(c, r, a=0.9, scale=14.0, thresh=0.55, col=RUST):
    return {"c": c, "r": r, "col": col, "a": a, "soft": 0.7, "noise": scale, "thresh": thresh, "width": 0.07}


def grime(z1, a=0.5, col=GRIME):
    return [zband(-0.2, z1, col, a=a, soft=1.0), {"c": (0, 0, 0), "r": (9, 9, 9), "col": col, "a": a * 0.5, "soft": 0.1, "noise": 6.0, "thresh": 0.6, "width": 0.1}]


def loft(name, rings, mat, closed=True, caps=(True, True), smooth=True, centre=None):
    """Surface through rings of points (each ring a closed loop if `closed`)."""
    bm = bmesh.new()
    vs = [[bm.verts.new(p) for p in ring] for ring in rings]
    n = len(rings[0])
    for i in range(len(vs) - 1):
        for j in range(n if closed else n - 1):
            try:
                bm.faces.new((vs[i][j], vs[i][(j + 1) % n], vs[i + 1][(j + 1) % n], vs[i + 1][j]))
            except ValueError:
                pass
    if closed:
        for ring, on in ((vs[0], caps[0]), (vs[-1], caps[1])):
            if on:
                try:
                    bm.faces.new(ring)
                except ValueError:
                    pass
    bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=1e-6)
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    if centre is not None:
        pk.orient(bm, Vector(centre))
    ob = k._add(name, bm, mat, smooth=smooth)
    if smooth:
        k.sharp(ob, 45)
    return ob


def wire(name, pts, mat, r=0.004, side=(1, 0, 0), closed=False):
    """A thin three-sided bar along a path (trolley mesh)."""
    sec = [(r * math.cos(a), r * math.sin(a)) for a in (PI / 2, PI * 7 / 6, PI * 11 / 6)]
    return k.sweep(name, pts, sec, mat, side=side, closed=closed, cap=False, smooth=True)


def hinge_box(name, size, hinge, angle, mat, bevel=0.0):
    """A door `size` (w, t, h) hinged on the vertical line through `hinge` (its -x, +y corner at
    the bottom), swung open by `angle` towards -y."""
    w, t, h = size
    c = Vector(hinge) + Matrix.Rotation(-angle, 3, "Z") @ Vector((w / 2, -t / 2, 0)) + Vector((0, 0, h / 2))
    return k.box(name, size, c, mat, rot=(0, 0, -angle), bevel=bevel)


# ------------------------------------------------------------------------------------------------
def fridge():
    """Old white fridge-freezer, door slightly ajar, rust."""
    W, D, H = 0.56, 0.58, 1.56
    white = (0.62, 0.62, 0.58)
    marks = [rust((0, -D / 2, 0.0), (0.4, 0.2, 0.22), scale=16.0, thresh=0.5), rust((W / 2, 0, 0.05), (0.1, 0.4, 0.3), scale=18.0),
             rust((-0.2, -D / 2 - 0.05, 1.02), (0.12, 0.1, 0.05), a=0.8, scale=30.0), rust((-W / 2, 0.1, 1.5), (0.08, 0.3, 0.12), scale=22.0),
             {"c": (0.21, -D / 2 - 0.03, 0.75), "r": (0.08, 0.1, 0.25), "col": GRIME, "a": 0.35, "soft": 1.0}] + grime(0.25, 0.35)
    enamel = paint("enamel", white, marks, mottle=0.04, mottle_scale=12.0, wear=0.06, rough=0.35)
    k.box("carcass", (W, D - 0.05, H - 0.03), (0, 0.025, 0.03 + (H - 0.03) / 2), enamel, bevel=0.012)
    liner = paint("liner", (0.50, 0.50, 0.46), [zband(0.0, 2.0, (0.05, 0.05, 0.05), a=0.0)], mottle=0.05, rough=0.5)
    k.box("liner", (W - 0.05, 0.02, 0.92), (0, -D / 2 + 0.058, 0.52), paint("dark", (0.03, 0.03, 0.03), stripes=[dict(axis="z", period=0.22, duty=0.08, col=(0.35, 0.35, 0.33))], rough=0.6))
    k.box("gasket", (W - 0.012, 0.012, H - 0.06), (0, -D / 2 + 0.046, 0.03 + (H - 0.03) / 2), paint("gasket", (0.25, 0.25, 0.23), mottle=0.1))
    # freezer door on top (shut), fridge door below (ajar)
    k.box("door_top", (W, 0.045, 0.50), (0, -D / 2 + 0.0225 - 0.0, H - 0.25), enamel, bevel=0.012)
    hinge_box("door", (W, 0.045, 1.0), (-W / 2, -D / 2 + 0.045, 0.045), 0.30, enamel, bevel=0.012)
    hm = paint("handle", (0.30, 0.30, 0.28), [rust((0, -0.3, 1.0), (0.5, 0.3, 0.2), a=0.5, scale=40.0)], mottle=0.1, rough=0.4)
    k.box("handle_top", (0.03, 0.03, 0.20), (W / 2 - 0.05, -D / 2 - 0.012, H - 0.36), hm, bevel=0.006)
    c = Vector((-W / 2, -D / 2 + 0.045, 0)) + Matrix.Rotation(-0.30, 3, "Z") @ Vector((W - 0.05, -0.058, 0))
    k.box("handle", (0.03, 0.03, 0.22), (c.x, c.y, 0.90), hm, rot=(0, 0, -0.30), bevel=0.006)
    grille = paint("grille", (0.03, 0.03, 0.03), [rust((0, D / 2, 0.3), (0.3, 0.1, 0.3), a=0.6, scale=30.0)], stripes=[dict(axis="x", period=0.03, duty=0.35, col=(0.16, 0.16, 0.15))], rough=0.6)
    k.box("condenser", (W - 0.08, 0.02, 1.0), (0, D / 2 + 0.008, 0.80), grille)
    k.box("compressor", (0.22, 0.10, 0.16), (0.08, D / 2 - 0.02, 0.13), grille, bevel=0.03)
    for x in (-W / 2 + 0.05, W / 2 - 0.05):
        for y in (-D / 2 + 0.08, D / 2 - 0.08):
            k.cyl("foot", 0.02, 0.035, (x, y, 0.0175), hm, segs=6)
    return (W, D, H), 512


def washer():
    """Front-loading washing machine, scuffed."""
    W, D, H = 0.60, 0.56, 0.85
    white = (0.60, 0.60, 0.57)
    marks = [rust((W / 2, -D / 2, 0.0), (0.15, 0.15, 0.2), scale=18.0), rust((-0.1, -D / 2, 0.02), (0.3, 0.1, 0.08), scale=25.0), rust((0, D / 2, 0.4), (0.4, 0.1, 0.5), a=0.6, scale=12.0, thresh=0.6),
             {"c": (0, 0, 0.4), "r": (2, 2, 2), "col": (0.25, 0.25, 0.24), "a": 0.55, "soft": 0.1, "noise": 22.0, "thresh": 0.66, "width": 0.03},       # scuffs
             {"c": (0, -D / 2, 0.76), "r": (0.5, 0.06, 0.055), "col": (0.42, 0.42, 0.40), "a": 0.9, "soft": 0.06},                                      # fascia
             {"c": (-0.19, -D / 2, 0.76), "r": (0.085, 0.06, 0.04), "col": (0.30, 0.30, 0.29), "a": 0.9, "soft": 0.1},                                 # drawer
             {"c": (0, -D / 2, 0.095), "r": (0.5, 0.06, 0.004), "col": (0.2, 0.2, 0.2), "a": 0.8, "soft": 0.5}] + grime(0.2, 0.4)
    enamel = paint("enamel", white, marks, mottle=0.04, mottle_scale=12.0, wear=0.06, rough=0.35)
    k.box("body", (W, D, H - 0.04), (0, 0, 0.02 + (H - 0.04) / 2), enamel, bevel=0.012)
    k.box("top", (W + 0.004, D + 0.012, 0.03), (0, -0.004, H - 0.015), paint("top", (0.55, 0.55, 0.52), [rust((0.2, 0.1, H), (0.2, 0.2, 0.05), a=0.5, scale=20.0, col=GRIME)], mottle=0.06, rough=0.4), bevel=0.006)
    chrome = paint("chrome", (0.45, 0.46, 0.47), mottle=0.12, mottle_scale=90.0, rough=0.25)
    yc = -D / 2
    k.lathe("door_ring", [(0.125, 0.0), (0.185, 0.0), (0.19, 0.012), (0.175, 0.03), (0.135, 0.034), (0.125, 0.02)], (0, yc - 0.0, 0.43), chrome, rot=(PI / 2, 0, 0), segs=20)
    glass = paint("glass", (0.03, 0.04, 0.05), [{"c": (-0.05, yc - 0.05, 0.48), "r": (0.05, 0.1, 0.03), "rot": (0, 0.6, 0), "col": (0.35, 0.40, 0.45), "a": 0.5, "soft": 1.0},
                                                {"c": (0.02, yc, 0.38), "r": (0.09, 0.1, 0.06), "col": (0.12, 0.10, 0.09), "a": 0.5, "soft": 1.0}], rough=0.1)
    k.lathe("door_glass", [(0.0, 0.05), (0.07, 0.044), (0.125, 0.02)], (0, yc, 0.43), glass, rot=(PI / 2, 0, 0), segs=20)
    k.box("door_catch", (0.03, 0.03, 0.07), (0.185, yc - 0.02, 0.43), paint("catch", (0.35, 0.35, 0.34), rough=0.4), bevel=0.006)
    knob = paint("knob", (0.50, 0.50, 0.48), [zband(0.76, 0.80, (0.1, 0.1, 0.1), a=0.5, soft=1.0)], rough=0.4)
    k.cyl("dial", 0.035, 0.03, (0.18, yc - 0.012, 0.76), knob, rot=(PI / 2, 0, 0), segs=12)
    k.box("dial_mark", (0.006, 0.006, 0.03), (0.18, yc - 0.028, 0.772), paint("mark", (0.05, 0.05, 0.05)))
    for i in range(3):
        k.box("button", (0.03, 0.012, 0.02), (-0.02 + i * 0.045, yc - 0.004, 0.76), knob, bevel=0.003)
    hose = paint("hose", (0.20, 0.20, 0.21), mottle=0.1, rough=0.6)
    k.tube("hose", [(0.15, D / 2, 0.70), (0.15, D / 2 + 0.05, 0.62), (0.18, D / 2 + 0.05, 0.3), (0.26, D / 2 + 0.06, 0.05), (0.36, D / 2 + 0.02, 0.02)], 0.014, hose, segs=6)
    k.tube("hose2", [(-0.15, D / 2, 0.72), (-0.15, D / 2 + 0.04, 0.75), (-0.2, D / 2 + 0.05, 0.9), (-0.24, D / 2 + 0.03, 0.80)], 0.011, paint("hose_b", (0.12, 0.2, 0.4), rough=0.5), segs=6)
    for x in (-W / 2 + 0.05, W / 2 - 0.05):
        for y in (-D / 2 + 0.06, D / 2 - 0.06):
            k.cyl("foot", 0.02, 0.025, (x, y, 0.0125), hose, segs=6)
    return (W, D, H), 512


def cooker():
    """Free-standing gas cooker: hob with four burners, oven door with a window, knobs, upstand."""
    W, D, H = 0.50, 0.56, 0.90
    white = (0.60, 0.59, 0.54)
    yc = -D / 2
    marks = [rust((W / 2, yc, 0.0), (0.2, 0.2, 0.15), scale=18.0), rust((-W / 2, 0.1, 0.1), (0.1, 0.3, 0.2), scale=20.0),
             {"c": (0, yc, 0.80), "r": (0.5, 0.06, 0.045), "col": (0.10, 0.10, 0.10), "a": 0.95, "soft": 0.05},              # fascia behind the knobs
             {"c": (0, yc, 0.13), "r": (0.5, 0.06, 0.004), "col": (0.2, 0.2, 0.2), "a": 0.8, "soft": 0.5},
             {"c": (0.1, yc, 0.6), "r": (0.3, 0.1, 0.3), "col": (0.30, 0.20, 0.08), "a": 0.45, "soft": 0.4, "noise": 25.0, "thresh": 0.6, "width": 0.06}] + grime(0.2, 0.4)   # grease
    enamel = paint("enamel", white, marks, mottle=0.04, mottle_scale=12.0, wear=0.06, rough=0.35)
    k.box("body", (W, D, H - 0.03), (0, 0, 0.03 + (H - 0.03) / 2 - 0.015), enamel, bevel=0.01)
    # oven door: a frame with a dark window, a bar handle
    k.box("door", (W - 0.03, 0.03, 0.52), (0, yc - 0.012, 0.44), enamel, bevel=0.008)
    glass = paint("glass", (0.02, 0.02, 0.022), [{"c": (-0.06, yc, 0.52), "r": (0.04, 0.1, 0.12), "rot": (0, 0.6, 0), "col": (0.25, 0.26, 0.28), "a": 0.5, "soft": 1.0},
                                                {"c": (0, yc, 0.36), "r": (0.2, 0.1, 0.06), "col": (0.20, 0.12, 0.05), "a": 0.5, "soft": 1.0}], rough=0.15)
    k.box("window", (W - 0.16, 0.012, 0.26), (0, yc - 0.024, 0.42), glass, bevel=0.004)
    chrome = paint("chrome", (0.45, 0.46, 0.47), mottle=0.12, mottle_scale=90.0, rough=0.25)
    k.tube("handle", [(-0.18, yc - 0.03, 0.655), (-0.18, yc - 0.06, 0.66), (0.18, yc - 0.06, 0.66), (0.18, yc - 0.03, 0.655)], 0.011, chrome, segs=6, side=(0, 0, 1))
    knob = paint("knob", (0.42, 0.42, 0.40), rough=0.4)
    for i in range(5):
        x = -0.18 + i * 0.09
        k.cyl("knob", 0.021, 0.028, (x, yc - 0.014, 0.80), knob, rot=(PI / 2, 0, 0), segs=8)
        k.box("knob_bar", (0.008, 0.012, 0.034), (x, yc - 0.03, 0.80), knob, rot=(0, 0.4 * (i - 2), 0))
    hob = paint("hob", (0.05, 0.05, 0.05), [{"c": (0, 0, H), "r": (0.3, 0.3, 0.1), "col": (0.20, 0.13, 0.06), "a": 0.5, "soft": 0.3, "noise": 30.0, "thresh": 0.55, "width": 0.08}], mottle=0.2, mottle_scale=40.0, rough=0.5)
    k.box("hob", (W - 0.02, D - 0.04, 0.018), (0, -0.01, H - 0.021), hob, bevel=0.004)
    iron = paint("iron", (0.025, 0.025, 0.025), [rust((0, 0, H), (0.4, 0.4, 0.1), a=0.4, scale=40.0)], mottle=0.2, rough=0.7)
    brass = paint("burner", (0.30, 0.27, 0.22), mottle=0.2, rough=0.4)
    for x in (-0.12, 0.12):
        for y in (-0.14, 0.11):
            k.cyl("burner", 0.045, 0.014, (x, y, H - 0.006), brass, segs=10)
            k.cyl("burner_cap", 0.03, 0.01, (x, y, H + 0.004), iron, segs=8)
            for a in (0, PI / 2):
                k.box("support", (0.19, 0.012, 0.012), (x, y, H + 0.016), iron, rot=(0, 0, a + PI / 4))
    k.box("upstand", (W, 0.035, 0.14), (0, D / 2 - 0.0175, H + 0.04), enamel, bevel=0.008)
    k.tube("gas_pipe", [(0.1, D / 2, 0.25), (0.1, D / 2 + 0.05, 0.22), (0.2, D / 2 + 0.07, 0.06), (0.34, D / 2 + 0.04, 0.03)], 0.012, paint("pipe", (0.45, 0.30, 0.10), mottle=0.15, rough=0.4), segs=6)
    for x in (-W / 2 + 0.05, W / 2 - 0.05):
        for y in (-D / 2 + 0.06, D / 2 - 0.06):
            k.cyl("foot", 0.02, 0.03, (x, y, 0.015), iron, segs=6)
    return (W, D, H + 0.11), 512


STRAW = (0.48, 0.36, 0.13)


def straw_mat(name, layers=(), axis_x=True):
    """Packed straw: pale stalks and dark gaps."""
    m = paint(name, STRAW, list(layers) + [{"c": (0, 0, 0), "r": (9, 9, 9), "col": (0.12, 0.08, 0.03), "a": 0.75, "soft": 0.1, "noise": 55.0, "thresh": 0.56, "width": 0.07, "h": -3.0,
                                              "stretch": (0.12, 1.0, 1.0) if axis_x else (1.0, 0.12, 1.0)},
                                             {"c": (0, 0, 0), "r": (9, 9, 9), "col": (0.70, 0.60, 0.30), "a": 0.6, "soft": 0.1, "noise": 70.0, "thresh": 0.6, "width": 0.06, "h": 1.5,
                                              "stretch": (0.1, 1.0, 1.0) if axis_x else (1.0, 0.1, 1.0)}],
              mottle=0.25, mottle_scale=30.0, wear=0.2, rough=0.95, surf="plain")        # the stalks and gaps above are the relief
    return m


def bale():
    """Small rectangular hay bale with two strings of twine."""
    L, W, H = 0.92, 0.46, 0.36
    tw = (-0.22, 0.22)
    rnd = random.Random(3)

    def sec(x, n=16):
        pinch = 0.014 * sum(bump(x, t, 0.035) for t in tw)
        e = ss((L / 2 - abs(x)) / 0.04)
        hw, hh = (W / 2 - pinch) * (0.94 + 0.06 * e), (H / 2 - pinch) * (0.94 + 0.06 * e)
        pts = []
        for i in range(n):
            a = i / n * 2 * PI
            ca, sa = math.cos(a), math.sin(a)
            p = 2.0 / 6.0
            j = 0.006 * noise.noise(Vector((x * 9, ca * 3, sa * 3)))
            pts.append((x, (hw + j) * pk.sgn(ca) * abs(ca) ** p, H / 2 + (hh + j) * pk.sgn(sa) * abs(sa) ** p))
        return pts
    xs = [-L / 2, -L / 2 + 0.02, -0.30, -0.25, -0.22, -0.19, -0.10, 0.0, 0.10, 0.19, 0.22, 0.25, 0.30, L / 2 - 0.02, L / 2]
    loft("bale", [sec(x) for x in xs], straw_mat("straw", [zband(-0.1, 0.06, (0.2, 0.15, 0.06), a=0.4, soft=1.0)]), centre=(0, 0, H / 2))
    twine = paint("twine", (0.10, 0.25, 0.55), mottle=0.2, rough=0.7)
    for t in tw:
        ring = [(t, y, z) for (_, y, z) in sec(t, 12)]
        ring = [(x, y * 1.012, H / 2 + (z - H / 2) * 1.012) for x, y, z in ring]
        k.tube("twine", ring, 0.0045, twine, segs=4, closed=True)
    # loose stalks sticking out
    stalk = paint("stalk", (0.60, 0.48, 0.20), rough=0.9)
    for i in range(14):
        x, y = rnd.uniform(-L / 2, L / 2), rnd.choice((-1, 1)) * W / 2 * rnd.uniform(0.4, 1.0)
        z = H * rnd.uniform(0.75, 1.0)
        d = Vector((rnd.uniform(-1, 1), rnd.uniform(-0.6, 0.6) + 0.4 * pk.sgn(y), rnd.uniform(0.2, 0.9))).normalized() * rnd.uniform(0.05, 0.11)
        k.box("stalk", (0.004, 0.004, d.length), (x + d.x / 2, y * 0.9 + d.y / 2, z + d.z / 2 - 0.01), stalk, rot=d.to_track_quat("Z", "Y").to_euler())
    return (L, W, H), 256


def round_bale(wrapped):
    R, L = 0.62, 1.20
    if wrapped:
        mat = paint("wrap", (0.012, 0.012, 0.013), [
            {"c": (0, 0, R), "r": (9, 9, 9), "col": (0.045, 0.045, 0.05), "a": 0.6, "soft": 0.1, "noise": 9.0, "thresh": 0.55, "width": 0.12, "stretch": (0.15, 1.0, 1.0)},
            {"c": (0, -0.3, R + 0.45), "r": (0.7, 0.3, 0.2), "col": (0.16, 0.17, 0.19), "a": 0.35, "soft": 1.0},
            zband(-0.1, 0.12, (0.12, 0.10, 0.07), a=0.6, soft=1.0)],
            stripes=[dict(axis="x", period=0.24, duty=0.04, col=(0.05, 0.05, 0.055), a=0.8), dict(axis="x", period=0.17, duty=0.03, col=(0.0, 0.0, 0.0), a=0.6, phase=0.3)], mottle=0.2, mottle_scale=25.0, rough=0.25)
        prof = [(0.0, -L / 2 + 0.03), (0.18, -L / 2 + 0.015), (0.40, -L / 2), (0.54, -L / 2 + 0.03), (R - 0.01, -L / 2 + 0.10), (R, -0.25), (R + 0.004, 0.0), (R, 0.25),
                (R - 0.01, L / 2 - 0.10), (0.54, L / 2 - 0.03), (0.40, L / 2), (0.18, L / 2 - 0.015), (0.0, L / 2 - 0.03)]
        segs = 22
    else:
        mat = straw_mat("straw", [zband(-0.1, 0.14, (0.2, 0.15, 0.06), a=0.5, soft=1.0), {"c": (0, 0, 1.3), "r": (2, 2, 0.5), "col": (0.38, 0.33, 0.24), "a": 0.5, "soft": 1.0}], axis_x=False)
        # the ends show the rolled layers as shallow rings; the face is held by net wrap
        prof = [(0.0, -L / 2 + 0.02)]
        for i in range(1, 7):
            r = R * i / 6.6
            prof += [(r - 0.02, -L / 2 + 0.012 + 0.004 * (i % 2)), (r, -L / 2 + 0.03)]
        prof += [(R - 0.015, -L / 2 + 0.035), (R, -L / 2 + 0.08), (R + 0.006, 0.0), (R, L / 2 - 0.08), (R - 0.015, L / 2 - 0.035)]
        for i in range(6, 0, -1):
            r = R * i / 6.6
            prof += [(r, L / 2 - 0.03), (r - 0.02, L / 2 - 0.012 - 0.004 * (i % 2))]
        prof += [(0.0, L / 2 - 0.02)]
        segs = 24
    k.lathe("bale", prof, (0, 0, R - 0.015), mat, rot=(0, PI / 2, 0), segs=segs)
    return (L, 2 * R, 2 * R), 512


def roundbale():
    """Big round bale in black wrap."""
    return round_bale(True)


def roundbale_hay():
    """Big round bale, unwrapped."""
    return round_bale(False)


def stall():
    """Car-boot pasting table with a blanket of bric-a-brac and a cardboard price sign."""
    L, W, H = 1.80, 0.60, 0.76
    rnd = random.Random(7)
    wood = k.mat("hardboard", (0.30, 0.20, 0.10), rough=0.8, grain=0.4, grain_scale=18.0, wear=0.2)
    pine = k.mat("pine", (0.48, 0.36, 0.20), rough=0.7, grain=0.5, grain_scale=30.0, wear=0.15)
    k.box("top", (L, W, 0.02), (0, 0, H - 0.01), wood)
    k.box("rail_f", (L, 0.02, 0.045), (0, -W / 2 + 0.01, H - 0.04), pine)
    k.box("rail_b", (L, 0.02, 0.045), (0, W / 2 - 0.01, H - 0.04), pine)
    for x in (-0.62, 0.62):
        for y in (-W / 2 + 0.04, W / 2 - 0.04):
            for s in (1, -1):
                k.box("leg", (0.03, 0.02, 0.80), (x, y, 0.372), pine, rot=(0, s * 0.42, 0))
        k.box("leg_bar", (0.36, W - 0.06, 0.02), (x, 0, 0.10), pine)
    # blanket: tartan, draped over the front and one end
    red, green = (0.42, 0.04, 0.04), (0.02, 0.10, 0.06)
    tartan = paint("tartan", red, grime(0.55, 0.25), stripes=[dict(axis="x", period=0.16, duty=0.35, col=green, a=0.75), dict(axis="y", period=0.16, duty=0.35, col=green, a=0.6),
                                                                 dict(axis="z", period=0.16, duty=0.35, col=green, a=0.5),
                                                                 dict(axis="x", period=0.16, duty=0.05, phase=0.6, col=(0.65, 0.55, 0.15), a=0.9), dict(axis="y", period=0.16, duty=0.06, phase=0.6, col=(0.65, 0.55, 0.15), a=0.9)],
                   weave=0.3, period=0.006, wear=0.15, rough=0.95)
    hx, hy = L / 2 - 0.18, W / 2 + 0.006
    rows = []
    ns, nt = 26, 12
    for j in range(nt + 1):
        t = lerp(-hy - 0.30, hy + 0.05, j / nt)
        row = []
        for i in range(ns + 1):
            s = lerp(-hx - 0.02, hx + 0.26, i / ns)
            dx = max(abs(s) - hx, 0.0)
            dy = max(abs(t) - hy, 0.0)
            drop = math.hypot(dx, dy)
            x = max(min(s, hx), -hx) + pk.sgn(s) * min(dx, 0.012) + 0.012 * math.sin(t * 22) * min(dx * 6, 1.0)
            y = max(min(t, hy), -hy) + pk.sgn(t) * min(dy, 0.012) + 0.014 * math.sin(s * 17) * min(dy * 6, 1.0)
            z = H + 0.006 + 0.003 * math.sin(s * 9 + t * 7) - drop
            row.append((x, y, z))
        rows.append(row)
    k.grid("blanket", rows, tartan, thickness=0.004)
    top = H + 0.01
    # bric-a-brac
    cols = [(0.35, 0.05, 0.05), (0.05, 0.12, 0.30), (0.08, 0.25, 0.10), (0.45, 0.35, 0.10), (0.25, 0.22, 0.20), (0.05, 0.05, 0.06)]
    z = top
    for i in range(5):       # a stack of books
        h = rnd.uniform(0.02, 0.04)
        m = paint("book%d" % i, cols[i], [zband(z + 0.004, z + h - 0.004, (0.6, 0.57, 0.48), a=0.0)], mottle=0.15, rough=0.7)
        k.box("book", (0.14 + rnd.uniform(-0.02, 0.02), 0.20 + rnd.uniform(-0.02, 0.02), h), (-0.66 + rnd.uniform(-0.01, 0.01), 0.05, z + h / 2), m, rot=(0, 0, rnd.uniform(-0.2, 0.2)))
        z += h
    tape = paint("tape", (0.02, 0.02, 0.022), [{"c": (-0.40, -0.13, top + 0.05), "r": (0.07, 0.02, 0.2), "col": (0.6, 0.6, 0.55), "a": 1.0, "soft": 0.05}], rough=0.5)
    for i in range(6):       # a row of video cassettes, spines out
        k.box("video", (0.19, 0.105, 0.027), (-0.40, -0.02, top + 0.0135 + i * 0.0275), tape, rot=(0, 0, rnd.uniform(-0.05, 0.05)))
    china = paint("china", (0.62, 0.60, 0.54), [zband(top + 0.10, top + 0.13, (0.10, 0.18, 0.40), a=0.9, soft=0.2), zband(top + 0.02, top + 0.035, (0.10, 0.18, 0.40), a=0.9, soft=0.2)], mottle=0.05, rough=0.25)
    k.lathe("teapot", [(0.0, 0.0), (0.05, 0.0), (0.075, 0.03), (0.08, 0.07), (0.065, 0.11), (0.035, 0.13), (0.03, 0.14), (0.012, 0.15), (0.014, 0.165), (0.0, 0.17)], (-0.12, 0.08, top), china, segs=12)
    k.tube("spout", [(-0.05, 0.08, top + 0.05), (0.0, 0.08, top + 0.08), (0.02, 0.08, top + 0.125)], 0.012, china, segs=5, side=(0, 1, 0))
    k.tube("pot_handle", [(-0.19, 0.08, top + 0.10), (-0.235, 0.08, top + 0.095), (-0.235, 0.08, top + 0.05), (-0.195, 0.08, top + 0.04)], 0.007, china, segs=4, side=(0, 1, 0))
    for i in range(4):       # a pile of plates, and two cups
        k.lathe("plate", [(0.0, 0.004), (0.05, 0.0), (0.11, 0.012), (0.11, 0.016), (0.05, 0.007), (0.0, 0.009)], (-0.13, -0.16, top + i * 0.011), china, segs=12)
    for x in (0.02, 0.11):
        k.lathe("cup", [(0.0, 0.0), (0.025, 0.0), (0.036, 0.06), (0.032, 0.06), (0.022, 0.008), (0.0, 0.008)], (x, -0.20, top), china, segs=8)
    lampm = paint("lamp", (0.42, 0.30, 0.08), mottle=0.15, rough=0.3, surf="metal")
    k.lathe("lamp", [(0.0, 0.0), (0.07, 0.0), (0.075, 0.015), (0.02, 0.03), (0.015, 0.16), (0.03, 0.19), (0.015, 0.22), (0.012, 0.27)], (0.20, 0.10, top), lampm, segs=10)
    k.lathe("shade", [(0.055, 0.25), (0.12, 0.25), (0.075, 0.42), (0.055, 0.42)], (0.20, 0.10, top), paint("shade", (0.60, 0.52, 0.36), [zband(top + 0.25, top + 0.27, (0.3, 0.1, 0.1), a=0.8), zband(top + 0.40, top + 0.42, (0.3, 0.1, 0.1), a=0.8)], mottle=0.1, rough=0.9), segs=12)
    radio = paint("wireless", (0.22, 0.12, 0.05), [{"c": (0.43, -0.13, top + 0.09), "r": (0.07, 0.03, 0.055), "col": (0.45, 0.38, 0.22), "a": 1.0, "soft": 0.1, },
                                                   {"c": (0.56, -0.13, top + 0.11), "r": (0.035, 0.03, 0.02), "col": (0.6, 0.58, 0.45), "a": 1.0, "soft": 0.1}], mottle=0.15, rough=0.5)
    k.box("wireless", (0.30, 0.13, 0.19), (0.48, -0.06, top + 0.095), radio, bevel=0.02)
    for x in (0.545, 0.585):
        k.cyl("wknob", 0.012, 0.014, (x, -0.13, top + 0.055), lampm, rot=(PI / 2, 0, 0), segs=6)
    box = paint("carton", (0.36, 0.26, 0.13), [zband(top + 0.07, top + 0.085, (0.26, 0.18, 0.09), a=0.7, soft=0.4)], mottle=0.12, mottle_scale=30.0, wear=0.15, rough=0.9)
    k.box("carton", (0.33, 0.34, 0.16), (0.52, 0.16, top + 0.08), box, rot=(0, 0, 0.08))
    for i in range(7):       # records standing in the box
        m = paint("sleeve%d" % i, cols[(i * 5 + 1) % 6], [{"c": (0.52, 0.16, top + 0.2), "r": (0.5, 0.5, 0.07), "col": cols[(i + 3) % 6], "a": 0.7, "soft": 0.2}], mottle=0.2, rough=0.6)
        k.box("record", (0.006, 0.30, 0.30), (0.41 + i * 0.033, 0.16, top + 0.165), m, rot=(0, rnd.uniform(-0.12, 0.12), 0.08))
    toy = paint("toy", (0.55, 0.42, 0.05), rough=0.5)
    k.box("toy_car", (0.11, 0.05, 0.03), (0.28, -0.20, top + 0.022), toy, bevel=0.008)
    k.box("toy_cab", (0.055, 0.045, 0.022), (0.275, -0.20, top + 0.046), paint("toyglass", (0.1, 0.15, 0.2), rough=0.2), bevel=0.006)
    k.lathe("vase", [(0.0, 0.0), (0.035, 0.0), (0.055, 0.06), (0.05, 0.13), (0.022, 0.19), (0.03, 0.22), (0.022, 0.22), (0.0, 0.18)], (-0.80, -0.17, top), paint("vase", (0.06, 0.25, 0.22), mottle=0.2, rough=0.2), segs=10)
    # the price sign: a torn bit of cardboard propped at the front, hand-lettered
    card = paint("card", (0.42, 0.31, 0.16), mottle=0.12, mottle_scale=30.0, wear=0.15, rough=0.95)
    ink = paint("ink", (0.02, 0.02, 0.05), rough=0.8)
    k.box("sign", (0.42, 0.006, 0.26), (-0.40, -W / 2 - 0.025, 0.50), card, rot=(-0.10, 0, 0.04))
    pk.text_mesh("sign_a", "ALL", ink, (-0.40, -W / 2 - 0.033, 0.535), 0.085, rot=(PI / 2 - 0.10, 0, 0.04))
    pk.text_mesh("sign_b", "50p", ink, (-0.40, -W / 2 - 0.041, 0.415), 0.11, rot=(PI / 2 - 0.10, 0, 0.04))
    return (L, W + 0.3, H + 0.45), 512


def board():
    """Wooden work noticeboard on two posts, with cards pinned to it."""
    W, H = 1.50, 2.15
    rnd = random.Random(11)
    post = k.mat("post", (0.16, 0.10, 0.055), rough=0.85, grain=0.5, grain_scale=14.0, wear=0.3)
    plank = k.mat("plank", (0.20, 0.13, 0.07), rough=0.85, grain=0.5, grain_scale=20.0, wear=0.25)
    for x in (-0.66, 0.66):
        k.box("post", (0.09, 0.09, 2.0), (x, 0.0, 1.0), post, rot=(0, 0, PI / 2 * 0), bevel=0.008)
        k.box("post_cap", (0.11, 0.11, 0.03), (x, 0.0, 2.01), post, taper=(0.5, 0.5))
    backing = paint("cork", (0.30, 0.20, 0.11), [{"c": (0, 0, 1.5), "r": (9, 9, 9), "col": (0.16, 0.10, 0.05), "a": 0.6, "soft": 0.1, "noise": 80.0, "thresh": 0.55, "width": 0.1}], mottle=0.2, mottle_scale=50.0, rough=0.95)
    k.box("backing", (1.23, 0.03, 0.92), (0, -0.01, 1.42), backing)
    k.box("back", (1.25, 0.02, 0.94), (0, 0.012, 1.42), plank)
    for z in (0.95, 1.89):
        k.box("frame_h", (1.32, 0.07, 0.06), (0, -0.012, z), plank, bevel=0.006)
    for x in (-0.63, 0.63):
        k.box("frame_v", (0.06, 0.068, 0.94), (x, -0.012, 1.42), plank, rot=(0, 0, 0), bevel=0.006)
    # a little pitched roof to keep the rain off
    roofm = k.mat("roof", (0.11, 0.075, 0.045), rough=0.9, grain=0.5, grain_scale=16.0, wear=0.3)
    for s in (1, -1):
        k.box("roof", (0.80, 0.22, 0.025), (s * 0.37, -0.01, 2.065), roofm, rot=(0, s * 0.17, 0))
    # header
    k.box("header", (0.80, 0.02, 0.13), (0, -0.045, 1.80), paint("header", (0.52, 0.50, 0.42), grime(1.76, 0.2), mottle=0.08, rough=0.8), bevel=0.004)
    pk.text_mesh("header_text", "WORK GOING", paint("ink", (0.03, 0.03, 0.04), rough=0.8), (0, -0.057, 1.765), 0.085)
    # cards: index cards and scraps, each with scribbled lines, pinned at the top
    papers = [(0.62, 0.61, 0.56), (0.62, 0.56, 0.30), (0.56, 0.36, 0.40), (0.36, 0.50, 0.58), (0.44, 0.56, 0.40), (0.60, 0.58, 0.50)]
    pins = [paint("pin_r", (0.5, 0.03, 0.03), rough=0.3), paint("pin_b", (0.03, 0.1, 0.5), rough=0.3), paint("pin_y", (0.6, 0.5, 0.05), rough=0.3)]
    slots = [(-0.46, 1.60), (-0.20, 1.58), (0.36, 1.60), (-0.47, 1.33), (-0.22, 1.31), (0.05, 1.36), (0.31, 1.33), (0.50, 1.36), (-0.40, 1.10), (-0.10, 1.09), (0.20, 1.11), (0.47, 1.10)]
    for i, (x, z) in enumerate(slots):
        w, h = rnd.uniform(0.16, 0.22), rnd.uniform(0.11, 0.16)
        x += rnd.uniform(-0.02, 0.02)
        z += rnd.uniform(-0.02, 0.02)
        col = papers[i % len(papers)]
        lines = [dict(axis="z", period=0.022, duty=0.22, phase=rnd.random(), col=(0.05, 0.05, 0.14), a=0.75)]
        m = paint("card%d" % i, col, [{"c": (x, 0, z), "r": (w * 0.42, 1, h * 0.36), "col": col, "a": 0.0, "soft": 0.1},
                                      {"c": (x + w * 0.5, 0, z), "r": (w * 0.22 * rnd.uniform(0.3, 1.2), 1, h), "col": col, "a": 1.0, "soft": 0.5, "noise": 30.0, "thresh": 0.35, "width": 0.2},
                                      {"c": (x, 0, z + h * 0.5), "r": (w, 1, h * 0.2), "col": col, "a": 1.0, "soft": 0.2},
                                      {"c": (x, 0, z - h * 0.5), "r": (w, 1, h * 0.12), "col": col, "a": 1.0, "soft": 0.2},
                                      {"c": (x - w * 0.5, 0, z), "r": (w * 0.1, 1, h), "col": col, "a": 1.0, "soft": 0.2}], stripes=lines, mottle=0.06, wear=0.08, rough=0.9)
        tilt = rnd.uniform(-0.08, 0.08)
        k.box("card", (w, 0.003, h), (x, -0.028 - 0.002 * (i % 3), z), m, rot=(rnd.uniform(-0.03, 0.03), tilt, 0))
        k.lathe("pin", [(0.0, 0.006), (0.006, 0.004), (0.007, 0.0)], (x - 0.0 * w, -0.031 - 0.002 * (i % 3), z + h / 2 - 0.015), pins[i % 3], rot=(PI / 2, 0, 0), segs=6)
    return (W, 0.3, H), 512


def phonebox():
    """A red telephone kiosk of our own design: glazed on three sides, panelled back, domed top."""
    S, H = 0.92, 2.42
    red = (0.50, 0.025, 0.02)
    marks = [rust((S / 2, -S / 2, 0.1), (0.2, 0.2, 0.25), a=0.7, scale=20.0), rust((-S / 2, S / 2, 0.1), (0.2, 0.2, 0.2), a=0.7, scale=20.0),
             {"c": (0, 0, 2.3), "r": (1, 1, 0.3), "col": (0.20, 0.22, 0.14), "a": 0.3, "soft": 1.0, "noise": 12.0, "thresh": 0.5, "width": 0.1}] + grime(0.3, 0.4)
    paintm = paint("red", red, marks, mottle=0.06, mottle_scale=20.0, wear=0.12, rough=0.4)
    k.box("plinth", (S + 0.04, S + 0.04, 0.12), (0, 0, 0.06), paint("plinth", (0.03, 0.03, 0.03), grime(0.1, 0.5), mottle=0.15, rough=0.7), bevel=0.01)
    hs = S / 2
    for sx in (-1, 1):
        for sy in (-1, 1):
            k.box("post", (0.07, 0.07, 1.95), (sx * (hs - 0.035), sy * (hs - 0.035), 0.12 + 0.975), paintm, bevel=0.008)
    # real glass: a thin pane in each opening, its own part `glass` (written last, so a client that
    # blends draws it after the rest of the kiosk), see-through in the atlas's alpha (`alpha=` in
    # build): a smoky grey-green, dirtier towards the foot
    glass = paint("glass", (0.05, 0.065, 0.065), [{"c": (0, 0, 0.45), "r": (9, 9, 0.35), "col": GRIME, "a": 0.35, "soft": 1.0}], mottle=0.05, rough=0.08, surf="glass")
    pull = paint("pull", (0.35, 0.36, 0.37), mottle=0.15, rough=0.3)
    # each glazed side: a kick panel, slim glazing bars (two columns of four panes, the bars where
    # the town lays the night-time glow of the panes: map/src/town/graph.rs phone_kiosk), the glass
    BARS = (0.53, 0.89, 1.25, 1.61, 1.99)
    for i, rz in enumerate((0.0, PI / 2, -PI / 2, PI)):
        R = Matrix.Rotation(rz, 3, "Z")

        def put(name, size, local, mat, bevel=0.0):
            p = R @ Vector(local)
            return k.box(name, size, p, mat, rot=(0, 0, rz), bevel=bevel)
        if rz == PI:        # the back: solid panels
            put("back", (S - 0.12, 0.03, 1.95), (0, -hs + 0.03, 1.095), paintm)
            for z in (0.60, 1.25, 1.85):
                put("back_rail", (S - 0.12, 0.045, 0.06), (0, -hs + 0.028, z), paintm, 0.006)
            continue
        put("kick", (S - 0.13, 0.035, 0.40), (0, -hs + 0.03, 0.32), paintm, 0.006)
        for z in BARS:
            put("bar_h", (S - 0.13, 0.030, 0.022 if 0.6 < z < 1.9 else 0.06), (0, -hs + 0.03, z), paintm, 0.003)
        put("bar_v", (0.022, 0.030, 1.46), (0, -hs + 0.03, 1.26), paintm, 0.003)
        # a pane in each opening, its edges hidden in the bars
        for z0, z1 in zip(BARS, BARS[1:]):
            for x0, x1 in ((-(S - 0.13) / 2, -0.011), (0.011, (S - 0.13) / 2)):
                k.set_part("glass", (0, 0, 0))
                put("pane", (x1 - x0, 0.005, z1 - z0), ((x0 + x1) / 2, -hs + 0.031, (z0 + z1) / 2), glass)
                k.set_part("body")
        if i == 0:          # the door: a pull handle outside and a grab bar inside
            put("pull", (0.03, 0.035, 0.26), (hs - 0.12, -hs - 0.005, 1.12), pull, 0.008)
            put("grab", (0.025, 0.03, 0.30), (hs - 0.12, -hs + 0.068, 1.12), pull, 0.008)
    # inside: the telephone on the back wall (a steel cabinet with a dial, a coin slot and the
    # handset on its cradle, the cord hanging in a loop), a shelf under it, a lamp in the ceiling
    steel = paint("steel_case", (0.16, 0.165, 0.17), [zband(1.10, 1.115, (0.05, 0.05, 0.05), a=0.6, soft=0.4)] + grime(1.1, 0.25), mottle=0.12, rough=0.35, surf="metal")
    black = paint("handset_plastic", (0.015, 0.015, 0.017), mottle=0.05, rough=0.3)
    yb = hs - 0.045 - 0.06
    k.box("phone_case", (0.21, 0.12, 0.34), (0.05, yb, 1.42), steel, bevel=0.012)
    k.box("phone_plate", (0.13, 0.008, 0.10), (0.05, yb - 0.064, 1.50), paint("dial_plate", (0.55, 0.55, 0.52), [{"c": (0.05, 0, 1.50), "r": (0.045, 1, 0.035), "col": (0.05, 0.05, 0.05), "a": 0.8, "soft": 0.2, "noise": 300.0, "thresh": 0.5, "width": 0.3}], rough=0.4), bevel=0.003)
    k.box("coin_slot", (0.05, 0.010, 0.012), (0.05, yb - 0.064, 1.36), black)
    k.box("cradle", (0.03, 0.05, 0.10), (-0.075, yb - 0.02, 1.45), steel, bevel=0.006)
    k.tube("handset", [(-0.085, yb - 0.035, 1.53), (-0.088, yb - 0.04, 1.47), (-0.088, yb - 0.04, 1.40), (-0.085, yb - 0.035, 1.34)], 0.016, black, segs=8)
    cord = [(-0.07, yb - 0.04, 1.33)] + [(-0.07 + 0.02 * math.sin(t * 3), yb - 0.05 - 0.01 * math.sin(t), 1.33 - 0.22 * math.sin(t * PI / 6)) for t in [j / 2 for j in range(1, 12)]] + [(0.0, yb - 0.03, 1.30)]
    k.tube("cord", cord, 0.004, black, segs=5)
    k.box("shelf", (0.50, 0.20, 0.025), (0, hs - 0.045 - 0.10, 1.02), paint("shelf_wood", (0.10, 0.06, 0.035), mottle=0.2, rough=0.6, surf="wood"), bevel=0.004)
    k.box("directory", (0.20, 0.14, 0.04), (0.10, hs - 0.045 - 0.10, 1.053), paint("directory_card", (0.55, 0.50, 0.30), [zband(1.06, 1.075, (0.20, 0.05, 0.04), a=0.9, soft=0.3)], mottle=0.2, rough=0.8), rot=(0, 0, 0.2), bevel=0.004)
    k.cyl("ceiling_lamp", 0.07, 0.03, (0, 0, 2.035), paint("lamp_glass", (0.75, 0.72, 0.62), rough=0.2), segs=12)
    # head: a deep fascia with a lettered panel on each side, then a shallow squared dome
    k.box("fascia", (S + 0.02, S + 0.02, 0.24), (0, 0, 2.17), paintm, bevel=0.012)
    signm = paint("sign", (0.62, 0.60, 0.52), [{"c": (0, 0, 2.17), "r": (9, 9, 9), "col": GRIME, "a": 0.3, "soft": 0.1, "noise": 20.0, "thresh": 0.55, "width": 0.1}], rough=0.5)
    ink = paint("ink", (0.03, 0.03, 0.035), rough=0.6)
    for rz in (0.0, PI / 2, -PI / 2, PI):
        R = Matrix.Rotation(rz, 3, "Z")
        p = R @ Vector((0, -hs - 0.012, 2.17))
        k.box("sign", (0.66, 0.008, 0.12), p, signm, rot=(0, 0, rz), bevel=0.002)
        q = R @ Vector((0, -hs - 0.017, 2.143))
        pk.text_mesh("sign_text", "TELEPHONE", ink, q, 0.062, rot=(PI / 2, 0, rz))
    k.box("cornice", (S + 0.07, S + 0.07, 0.035), (0, 0, 2.295), paintm, bevel=0.01)
    rings = []
    n = 16
    for t in (0.0, 0.25, 0.5, 0.75, 0.92, 1.0):
        a = (hs + 0.02) * math.cos(t * PI / 2) ** 0.75
        z = 2.31 + 0.12 * math.sin(t * PI / 2)
        ring = []
        for j in range(n):
            th = j / n * 2 * PI + PI / n
            c, s_ = math.cos(th), math.sin(th)
            e = 2.0 / 5.0
            ring.append((a * pk.sgn(c) * abs(c) ** e, a * pk.sgn(s_) * abs(s_) ** e, z))
        rings.append(ring)
    loft("dome", rings, paintm, centre=(0, 0, 2.3))
    k.lathe("finial", [(0.0, 0.05), (0.02, 0.04), (0.03, 0.015), (0.05, 0.0)], (0, 0, 2.425), paintm, segs=8)
    return (S, S, H + 0.05), 512


def postbox():
    """Red pillar box, plain (no cypher): black base, slot under a hood, collection plate, door."""
    red = (0.50, 0.025, 0.02)
    R = 0.225
    marks = [rust((0.1, -R, 0.3), (0.2, 0.2, 0.15), a=0.6, scale=25.0),
             # door outline, keyhole, collection plate
             {"c": (0, -R, 0.72), "r": (0.135, 0.2, 0.36), "col": mulc(red, 0.35), "a": 0.9, "soft": 0.035},
             {"c": (0, -R, 0.72), "r": (0.128, 0.2, 0.353), "col": red, "a": 1.0, "soft": 0.02},
             {"c": (0.10, -R, 0.74), "r": (0.008, 0.2, 0.014), "col": (0.02, 0.02, 0.02), "a": 1.0, "soft": 0.3},
             {"c": (0, -R, 0.93), "r": (0.065, 0.2, 0.05), "col": (0.62, 0.60, 0.52), "a": 1.0, "soft": 0.05},
             {"c": (0, -R, 0.945), "r": (0.045, 0.2, 0.004), "col": (0.05, 0.05, 0.05), "a": 0.9, "soft": 0.4},
             {"c": (0, -R, 0.925), "r": (0.05, 0.2, 0.003), "col": (0.05, 0.05, 0.05), "a": 0.8, "soft": 0.4},
             {"c": (0, -R, 0.908), "r": (0.04, 0.2, 0.003), "col": (0.05, 0.05, 0.05), "a": 0.8, "soft": 0.4},
             {"c": (0, 0, 1.55), "r": (1, 1, 0.2), "col": (0.20, 0.22, 0.14), "a": 0.3, "soft": 1.0, "noise": 14.0, "thresh": 0.5, "width": 0.1}]
    paintm = paint("red", red, marks, mottle=0.06, mottle_scale=20.0, wear=0.12, rough=0.4)
    black = paint("black", (0.02, 0.02, 0.02), grime(0.12, 0.5), mottle=0.15, rough=0.5)
    k.lathe("base", [(0.0, 0.0), (0.26, 0.0), (0.26, 0.16), (0.245, 0.20), (R, 0.215)], (0, 0, 0), black, segs=20)
    k.lathe("pillar", [(R, 0.21), (R, 1.20), (R + 0.012, 1.215), (R + 0.012, 1.245), (R, 1.26), (R, 1.36), (R + 0.03, 1.39), (R + 0.04, 1.415), (R + 0.03, 1.44),
                       (0.20, 1.50), (0.12, 1.545), (0.0, 1.56)], (0, 0, 0), paintm, segs=22)
    k.box("slot", (0.22, 0.03, 0.035), (0, -R + 0.006, 1.115), paint("slot", (0.01, 0.01, 0.01), rough=0.8))
    k.box("hood", (0.27, 0.05, 0.02), (0, -R - 0.012, 1.145), paintm, rot=(0.25, 0, 0), bevel=0.005)
    k.box("plate_frame", (0.15, 0.012, 0.12), (0, -R - 0.002, 0.93), paint("frame", (0.62, 0.60, 0.52), [
        {"c": (0, -R, 0.945), "r": (0.045, 0.2, 0.004), "col": (0.05, 0.05, 0.05), "a": 0.9, "soft": 0.4}, {"c": (0, -R, 0.925), "r": (0.05, 0.2, 0.003), "col": (0.05, 0.05, 0.05), "a": 0.8, "soft": 0.4},
        {"c": (0, -R, 0.908), "r": (0.04, 0.2, 0.003), "col": (0.05, 0.05, 0.05), "a": 0.8, "soft": 0.4}], rough=0.5), bevel=0.003)
    return (0.52, 0.52, 1.56), 256


def wheelie():
    """Wheelie bin: neutral grey body and lid (part body_paint, to be tinted); wheels, axle and
    handle (part body)."""
    W, D, H = 0.58, 0.72, 1.07
    grey = (0.50, 0.50, 0.50)
    marks = grime(0.3, 0.35, col=(0.22, 0.20, 0.17)) + [
        {"c": (0, 0, 0.5), "r": (2, 2, 2), "col": (0.30, 0.30, 0.30), "a": 0.5, "soft": 0.1, "noise": 18.0, "thresh": 0.64, "width": 0.03},
        {"c": (0, -D / 2, 0.80), "r": (0.14, 0.1, 0.09), "col": (0.42, 0.42, 0.42), "a": 0.8, "soft": 0.06}]          # blank moulded panel
    plastic = paint("plastic", grey, marks, mottle=0.05, mottle_scale=25.0, wear=0.08, rough=0.55)
    k.set_part("body_paint")
    # tub: tapered, open-looking rim; built as rings
    rings = []
    for z, f in ((0.06, 0.74), (0.10, 0.78), (0.55, 0.90), (0.93, 0.985), (0.955, 1.04), (0.985, 1.04), (0.985, 0.94)):
        hw, hd = W / 2 * f, D / 2 * f
        ring = []
        for j in range(16):
            th = j / 16 * 2 * PI + PI / 16
            c, s_ = math.cos(th), math.sin(th)
            e = 2.0 / 6.0
            ring.append((hw * pk.sgn(c) * abs(c) ** e, 0.03 * (1 - f) + hd * pk.sgn(s_) * abs(s_) ** e, z))
        rings.append(ring)
    loft("tub", rings, plastic, centre=(0, 0, 0.5))
    # ribs on the front, lid with a lip
    for x in (-0.2, 0.2):
        k.box("rib", (0.02, 0.03, 0.42), (x, -D / 2 * 0.86 + 0.02, 0.36), plastic, rot=(-0.085, 0, 0), bevel=0.006)
    lid = []
    for z, f in ((0.985, 1.07), (1.015, 1.07), (1.045, 0.98), (1.065, 0.70), (1.07, 0.0)):
        hw, hd = W / 2 * f, D / 2 * f
        ring = []
        for j in range(16):
            th = j / 16 * 2 * PI + PI / 16
            c, s_ = math.cos(th), math.sin(th)
            e = 2.0 / 6.0
            ring.append((hw * pk.sgn(c) * abs(c) ** e, -0.012 + hd * pk.sgn(s_) * abs(s_) ** e, z))
        lid.append(ring)
    loft("lid", lid, plastic, centre=(0, 0, 0.9))
    k.box("lid_grip", (0.26, 0.035, 0.03), (0, -D / 2 - 0.035, 1.0), plastic, bevel=0.008)
    k.box("axle_housing", (W * 0.80, 0.11, 0.13), (0, D / 2 * 0.74, 0.14), plastic, bevel=0.02)
    k.set_part("body")
    tyre = paint("tyre", (0.02, 0.02, 0.02), grime(0.1, 0.5), mottle=0.2, rough=0.8)
    dark = paint("darkp", (0.05, 0.05, 0.05), mottle=0.15, rough=0.5)
    for s in (1, -1):
        k.cyl("wheel", 0.10, 0.045, (s * (W / 2 - 0.01), D / 2 * 0.80, 0.10), tyre, rot=(0, PI / 2, 0), segs=14)
        k.cyl("hub", 0.045, 0.05, (s * (W / 2 - 0.01), D / 2 * 0.80, 0.10), dark, rot=(0, PI / 2, 0), segs=8)
    k.cyl("axle", 0.012, W, (0, D / 2 * 0.80, 0.10), dark, rot=(0, PI / 2, 0), segs=6)
    k.tube("handle", [(-W / 2 + 0.04, D / 2 + 0.03, 0.97), (-W / 2 + 0.04, D / 2 + 0.09, 0.99), (W / 2 - 0.04, D / 2 + 0.09, 0.99), (W / 2 - 0.04, D / 2 + 0.03, 0.97)], 0.014, dark, segs=6, side=(0, 0, 1))
    for s in (1, -1):
        k.box("hinge", (0.07, 0.05, 0.05), (s * 0.17, D / 2 + 0.02, 0.99), dark, bevel=0.01)
    return (W, D + 0.1, H), 256


def trolley():
    """Shopping trolley: wire basket (thin bars), tube chassis, four castors, a plastic handle."""
    steel = paint("steel", (0.42, 0.43, 0.44), [rust((0, 0, 0.2), (0.6, 0.6, 0.25), a=0.5, scale=30.0)], mottle=0.12, mottle_scale=60.0, rough=0.35)
    # basket corners: (x half width, y) at the bottom and top; front is -y and narrower
    zb, zt = 0.52, 1.00

    def corner(sx, back, t):
        yb, yt = (0.38, 0.48) if back else (-0.36, -0.46)
        wb, wt = (0.22, 0.27) if back else (0.17, 0.22)
        return Vector((sx * lerp(wb, wt, t), lerp(yb, yt, t), lerp(zb, zt, t)))

    def loop(t):
        return [corner(-1, False, t), corner(1, False, t), corner(1, True, t), corner(-1, True, t)]
    for t, r in ((0.0, 0.006), (0.34, 0.004), (0.67, 0.004), (1.0, 0.008)):
        L = loop(t)
        for i in range(4):
            a, b = L[i], L[(i + 1) % 4]
            wire("ring", [a, b], steel, r=r, side=(0, 0, 1))
    # uprights on the four faces
    for (c0, c1, n) in (((-1, False), (1, False), 7), ((1, False), (1, True), 13), ((1, True), (-1, True), 7), ((-1, True), (-1, False), 13)):
        for i in range(n + 1):
            f = i / n
            a = corner(c0[0], c0[1], 0).lerp(corner(c1[0], c1[1], 0), f)
            b = corner(c0[0], c0[1], 1).lerp(corner(c1[0], c1[1], 1), f)
            side = (1, 0, 0) if c0[0] == c1[0] else (0, 1, 0)
            wire("upright", [a, b], steel, r=0.0032, side=side)
    # floor of the basket
    for i in range(1, 8):
        f = i / 8
        a = corner(-1, False, 0).lerp(corner(-1, True, 0), f)
        b = corner(1, False, 0).lerp(corner(1, True, 0), f)
        wire("floor", [a, b], steel, r=0.0032, side=(0, 1, 0))
    for i in range(1, 5):
        f = i / 5
        a = corner(-1, False, 0).lerp(corner(1, False, 0), f)
        b = corner(-1, True, 0).lerp(corner(1, True, 0), f)
        wire("floor", [a, b], steel, r=0.0032, side=(1, 0, 0))
    # chassis: two side tubes from the handle down to the front castors, and a low tray frame
    for s in (1, -1):
        k.tube("side", [(s * 0.27, 0.56, 1.04), (s * 0.27, 0.46, 0.60), (s * 0.25, 0.40, 0.16), (s * 0.19, -0.40, 0.14)], 0.012, steel, segs=5, side=(1, 0, 0))
        k.tube("strut", [(s * 0.25, 0.40, 0.50), (s * 0.20, -0.20, 0.48), (s * 0.19, -0.40, 0.14)], 0.009, steel, segs=4, side=(1, 0, 0))
    k.tube("front_bar", [(-0.19, -0.40, 0.14), (0.19, -0.40, 0.14)], 0.012, steel, segs=5, side=(0, 1, 0))
    k.tube("rear_bar", [(-0.25, 0.40, 0.16), (0.25, 0.40, 0.16)], 0.012, steel, segs=5, side=(0, 1, 0))
    for i in range(1, 4):
        x = lerp(-0.19, 0.19, i / 4)
        wire("tray", [(x * 1.25, 0.40, 0.16), (x, -0.40, 0.14)], steel, r=0.004, side=(1, 0, 0))
    handle = paint("handle", (0.50, 0.04, 0.03), [rust((0, 0.56, 1.04), (0.1, 0.1, 0.1), a=0.4, scale=40.0, col=GRIME)], mottle=0.1, rough=0.5)
    k.tube("handle", [(-0.27, 0.56, 1.04), (0.27, 0.56, 1.04)], 0.017, handle, segs=6, side=(0, 1, 0))
    # child seat flap inside the back
    k.box("seat", (0.40, 0.012, 0.16), (0, 0.42, 0.90), paint("seat", (0.50, 0.04, 0.03), mottle=0.1, rough=0.5, surf="plastic"), rot=(0.25, 0, 0))
    rubber = paint("rubber", (0.03, 0.03, 0.03), grime(0.1, 0.5), mottle=0.2, rough=0.8)
    for x, y, turn in ((-0.19, -0.40, 0.3), (0.19, -0.40, -0.5), (-0.25, 0.40, 0.0), (0.25, 0.40, 0.15)):
        k.cyl("castor", 0.055, 0.028, (x + 0.02 * math.sin(turn), y + 0.03, 0.055), rubber, rot=(0, PI / 2, turn), segs=10)
        k.box("fork", (0.04, 0.05, 0.09), (x, y + 0.012, 0.10), steel, rot=(0.3, 0, turn), bevel=0.006)
    return (0.60, 1.10, 1.06), 256


def cone():
    """Traffic cone with a reflective sleeve."""
    orange = (0.75, 0.13, 0.02)
    m = paint("cone", orange, [zband(0.40, 0.58, (0.66, 0.66, 0.64), soft=0.04), zband(0.395, 0.40, (0.2, 0.2, 0.2), a=0.5, soft=0.5),
                               {"c": (0, 0, 0.3), "r": (1, 1, 1), "col": (0.06, 0.05, 0.04), "a": 0.5, "soft": 0.1, "noise": 16.0, "thresh": 0.62, "width": 0.05}] + grime(0.12, 0.5),
              mottle=0.08, mottle_scale=30.0, wear=0.1, rough=0.6)
    k.box("base", (0.40, 0.40, 0.035), (0, 0, 0.0175), m, bevel=0.012)
    k.lathe("cone", [(0.165, 0.03), (0.15, 0.05), (0.14, 0.06), (0.09, 0.40), (0.064, 0.58), (0.042, 0.72), (0.036, 0.745), (0.022, 0.755), (0.0, 0.757)], (0, 0, 0), m, segs=16)
    return (0.40, 0.40, 0.76), 256


def bench():
    """Park bench: cast-iron ends, timber slats."""
    L = 1.80
    slat = k.mat("slat", (0.20, 0.10, 0.045), rough=0.8, grain=0.55, grain_scale=22.0, wear=0.3)
    iron = paint("iron", (0.02, 0.022, 0.02), [rust((0, 0, 0.05), (2, 1, 0.15), a=0.6, scale=30.0)] + grime(0.1, 0.4), mottle=0.15, rough=0.6)
    for x in (-L / 2 + 0.10, L / 2 - 0.10):
        # each end: front leg, back leg rising into the back rest, seat rail, arm rest on a curl
        k.sweep("end_back", [(x, 0.30, 0.0), (x, 0.24, 0.42), (x, 0.26, 0.47), (x, 0.36, 0.88)], [(-0.025, -0.02), (0.025, -0.02), (0.025, 0.02), (-0.025, 0.02)], iron, side=(1, 0, 0))
        k.sweep("end_front", [(x, -0.26, 0.0), (x, -0.22, 0.40), (x, -0.24, 0.44), (x, -0.25, 0.62)], [(-0.025, -0.02), (0.025, -0.02), (0.025, 0.02), (-0.025, 0.02)], iron, side=(1, 0, 0))
        k.sweep("end_seat", [(x, -0.24, 0.41), (x, 0.0, 0.395), (x, 0.26, 0.42)], [(-0.025, -0.02), (0.025, -0.02), (0.025, 0.02), (-0.025, 0.02)], iron, side=(1, 0, 0))
        k.sweep("arm", [(x, -0.29, 0.60), (x, -0.25, 0.635), (x, 0.0, 0.64), (x, 0.30, 0.66)], [(-0.03, -0.014), (0.03, -0.014), (0.03, 0.014), (-0.03, 0.014)], iron, side=(1, 0, 0))
        k.box("stretcher", (0.035, 0.52, 0.035), (x, 0.02, 0.17), iron, rot=(0.04, 0, 0))
        for y in (-0.26, 0.30):
            k.box("foot", (0.07, 0.09, 0.02), (x, y, 0.01), iron, bevel=0.005)
    for i, y in enumerate((-0.21, -0.105, 0.0, 0.105, 0.21)):
        k.box("seat_slat", (L, 0.085, 0.032), (0, y, 0.443 + 0.012 * abs(y) / 0.21 - (0.004 if i == 2 else 0)), slat, rot=(0.03 * (y / 0.21), 0, 0), bevel=0.006)
    for i, z in enumerate((0.56, 0.68, 0.80)):
        y = 0.285 + (z - 0.47) * 0.244
        k.box("back_slat", (L, 0.032, 0.095), (0, y - 0.035, z), slat, rot=(-0.24, 0, 0), bevel=0.006)
    return (L, 0.70, 0.90), 256


def skip():
    """Builder's skip, yellow and battered, loaded with rubble."""
    rnd = random.Random(5)
    yellow = (0.66, 0.42, 0.02)
    marks = [rust((0, 0, 0.1), (3, 2, 0.4), a=0.85, scale=9.0, thresh=0.5), rust((0, 0, 1.25), (3, 2, 0.12), a=0.8, scale=14.0, thresh=0.5),
             {"c": (0, 0, 0.7), "r": (9, 9, 9), "col": (0.25, 0.22, 0.18), "a": 0.6, "soft": 0.1, "noise": 7.0, "thresh": 0.6, "width": 0.05},
             {"c": (0, 0, 0.7), "r": (9, 9, 9), "col": RUST, "a": 0.8, "soft": 0.1, "noise": 28.0, "thresh": 0.68, "width": 0.03}] + grime(0.35, 0.4)
    ym = paint("yellow", yellow, marks, mottle=0.08, mottle_scale=10.0, wear=0.15, rough=0.6)
    inner = paint("inner", (0.14, 0.10, 0.07), [rust((0, 0, 0.7), (3, 2, 1), a=0.7, scale=8.0, thresh=0.45)], mottle=0.2, rough=0.8)
    z0, z1 = 0.10, 1.25
    xb, xt, yb, yt = 1.00, 1.72, 0.74, 0.90

    def rect(z, grow=0.0):
        t = (z - z0) / (z1 - z0)
        hx, hy = lerp(xb, xt, t) + grow, lerp(yb, yt, t) + grow
        return [(-hx, -hy, z), (hx, -hy, z), (hx, hy, z), (-hx, hy, z)]
    # outside hull, the rim, and the inside
    loft("hull", [rect(z0), rect(0.55), rect(z1)], ym, caps=(True, False), smooth=False, centre=(0, 0, 0.6))
    loft("rim", [rect(z1), rect(z1, 0.035), [(x, y, z1 + 0.035) for x, y, z in rect(z1, 0.035)], [(x, y, z1 + 0.035) for x, y, z in rect(z1, -0.03)], rect(z1 - 0.02, -0.03)], ym, caps=(False, False), smooth=False, centre=(0, 0, 3))
    loft("inside", [rect(z1 - 0.02, -0.03), rect(0.75, -0.03)], inner, caps=(False, False), smooth=False, centre=(0, 0, 9))
    # ribs, lifting lugs, skids
    for x in (-0.80, 0.80):
        for s in (1, -1):
            k.box("rib", (0.06, 0.035, 1.12), (x, s * 0.835, 0.68), ym, rot=(-s * 0.139, 0, 0), bevel=0.006)
    lug = paint("lug", (0.05, 0.045, 0.04), [rust((0, 0, 1.0), (3, 2, 0.5), a=0.6, scale=30.0)], mottle=0.2, rough=0.6)
    for sx in (-1, 1):
        for sy in (-1, 1):
            k.cyl("lug", 0.035, 0.09, (sx * 1.25, sy * 0.92, 1.02), lug, rot=(PI / 2, 0, 0), segs=8)
            k.cyl("lug_head", 0.055, 0.02, (sx * 1.25, sy * 0.965, 1.02), lug, rot=(PI / 2, 0, 0), segs=8)
    for y in (-0.5, 0.5):
        k.box("skid", (1.9, 0.10, 0.10), (0, y, 0.05), lug, bevel=0.01)
    # the hire firm's name, stencilled
    ink = paint("stencil", (0.02, 0.02, 0.02), rough=0.8)
    for s in (1, -1):
        pk.text_mesh("name", "SKELBY SKIPS", ink, (0, -s * 0.842, 0.72), 0.17, rot=(PI / 2 - s * 0.139, 0, 0 if s > 0 else PI))
        pk.text_mesh("tel", "TEL 55 0139", ink, (0, -s * 0.818, 0.50), 0.10, rot=(PI / 2 - s * 0.139, 0, 0 if s > 0 else PI))
    # rubble: a heap filling the skip, then lumps on top
    rub = paint("rubble", (0.26, 0.23, 0.20), [{"c": (0, 0, 1.2), "r": (9, 9, 9), "col": (0.32, 0.10, 0.05), "a": 0.75, "soft": 0.1, "noise": 7.0, "thresh": 0.55, "width": 0.03},
                                               {"c": (0, 0, 1.2), "r": (9, 9, 9), "col": (0.50, 0.48, 0.44), "a": 0.7, "soft": 0.1, "noise": 11.0, "thresh": 0.6, "width": 0.03},
                                               {"c": (0, 0, 1.2), "r": (9, 9, 9), "col": (0.06, 0.05, 0.04), "a": 0.8, "soft": 0.1, "noise": 30.0, "thresh": 0.58, "width": 0.05}], mottle=0.3, mottle_scale=20.0, rough=0.95)
    zr = 1.02
    t = (zr - z0) / (z1 - z0)
    hx, hy = lerp(xb, xt, t) - 0.03, lerp(yb, yt, t) - 0.03
    rows = []
    nx, ny = 16, 8
    for j in range(ny + 1):
        row = []
        for i in range(nx + 1):
            u, v = i / nx * 2 - 1, j / ny * 2 - 1
            edge = (1 - u * u) ** 0.5 * (1 - v * v) ** 0.5
            h = edge * (0.18 + 0.20 * noise.noise(Vector((u * 2.2, v * 1.6, 0.3))) + 0.10 * noise.noise(Vector((u * 6, v * 5, 1.7))) + 0.12 * bump(u, -0.3, 0.5))
            row.append((u * hx, v * hy, zr + h))
        rows.append(row)
    k.grid("heap", rows, rub)
    brick = paint("brick", (0.30, 0.09, 0.05), [{"c": (0, 0, 1.2), "r": (9, 9, 9), "col": (0.45, 0.42, 0.38), "a": 0.6, "soft": 0.1, "noise": 25.0, "thresh": 0.55, "width": 0.05}], mottle=0.2, rough=0.9)
    conc = paint("concrete", (0.36, 0.35, 0.33), mottle=0.25, mottle_scale=25.0, rough=0.95)
    board = k.mat("timber", (0.30, 0.22, 0.12), rough=0.9, grain=0.5, grain_scale=14.0, wear=0.3)
    plaster = paint("plaster", (0.60, 0.58, 0.54), [{"c": (0, 0, 1.2), "r": (9, 9, 9), "col": (0.35, 0.30, 0.25), "a": 0.5, "soft": 0.1, "noise": 9.0, "thresh": 0.55, "width": 0.05}], mottle=0.1, rough=0.9)
    for i in range(26):
        u, v = rnd.uniform(-0.85, 0.85), rnd.uniform(-0.8, 0.8)
        z = zr + 0.20 * (1 - u * u) ** 0.5 * (1 - v * v) ** 0.5 + 0.03
        rot = (rnd.uniform(-0.6, 0.6), rnd.uniform(-0.6, 0.6), rnd.uniform(0, PI))
        if i % 3 == 0:
            k.box("brick", (0.215, 0.102, 0.065), (u * hx, v * hy, z + 0.02), brick, rot=rot)
        elif i % 3 == 1:
            k.box("lump", (rnd.uniform(0.15, 0.4), rnd.uniform(0.12, 0.3), rnd.uniform(0.06, 0.14)), (u * hx, v * hy, z), conc, rot=rot, bevel=0.02)
        else:
            k.box("sheet", (rnd.uniform(0.3, 0.7), rnd.uniform(0.2, 0.5), 0.014), (u * hx * 0.8, v * hy * 0.8, z + 0.03), plaster, rot=(rot[0] * 0.6, rot[1] * 0.6, rot[2]))
    for (x, y, a, b, ln) in ((-0.5, 0.2, 0.5, 0.3, 1.5), (0.6, -0.3, -0.4, 1.9, 1.2), (0.1, 0.4, 0.25, 2.8, 1.7), (-0.9, -0.3, 0.7, 1.2, 1.0)):
        k.box("plank", (ln, 0.10, 0.03), (x, y, zr + 0.30), board, rot=(rnd.uniform(-0.2, 0.2), a, b))
    k.cyl("pipe", 0.055, 1.3, (0.8, 0.25, zr + 0.34), paint("claypipe", (0.22, 0.10, 0.06), mottle=0.2, rough=0.8, surf="stone", bump=0.4), rot=(0.3, PI / 2 - 0.35, 0.5), segs=8)
    return (3.5, 1.9, 1.6), 512


def beacon():
    """Job destination marker: a ground ring 3 m across with four short posts, one flat bright
    colour, meant to be drawn glowing (unlit / additive) by the game."""
    col = bpy.data.materials.new("beacon")
    col.use_nodes = True
    col.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (1.0, 0.78, 0.10, 1.0)
    R = 1.5
    k.lathe("ring", [(R - 0.14, 0.0), (R, 0.0), (R, 0.05), (R - 0.03, 0.07), (R - 0.11, 0.07), (R - 0.14, 0.05)], (0, 0, 0), col, segs=48, closed=True)
    for i in range(4):
        a = i * PI / 2 + PI / 4
        x, y = (R - 0.07) * math.cos(a), (R - 0.07) * math.sin(a)
        k.lathe("post", [(0.0, 0.0), (0.075, 0.0), (0.06, 0.52), (0.085, 0.56), (0.085, 0.62), (0.0, 0.66)], (x, y, 0.04), col, segs=8)
    return (3.0, 3.0, 0.7), 256


def fig8(u):
    """Half the width of a guitar's body `u` metres along it (the lower bout at -0.10, the waist
    near 0.065, the upper bout at 0.17)."""
    c = lambda c0, r: math.sqrt(max(r * r - (u - c0) ** 2, 0.0))
    return max(c(-0.10, 0.20), c(0.17, 0.145), 0.004)


def fig8_slab(name, mat, frame, w0, w1, grow=0.0, n=26, scale=1.0, caps=(True, True), mat_cap=None):
    """A guitar-shaped slab: `frame` (origin, along, across, out) places the body's plane; it runs
    from `w0` to `w1` out of it. Built as strips across the outline (the shape is one bout after
    another along its length), so the faces of the caps are never concave."""
    o, L, V, N = (Vector(v) for v in frame)
    us = [lerp(-0.30, 0.315, (1 - math.cos(PI * i / n)) / 2) for i in range(n + 1)]
    at = lambda u, s, w: o + L * (u * scale) + V * (s * (fig8(u) * scale + grow)) + N * w
    bm = bmesh.new()
    rings = []
    for w in (w0, w1):
        rings.append([bm.verts.new(at(u, 1, w)) for u in us] + [bm.verts.new(at(u, -1, w)) for u in us[::-1]])
    m = len(rings[0])
    for j in range(m):
        bm.faces.new((rings[0][j], rings[0][(j + 1) % m], rings[1][(j + 1) % m], rings[1][j]))
    for k_, ring in enumerate(rings):
        if not caps[k_]:
            continue
        for i in range(n):
            a, b = ring[i], ring[i + 1]
            c, d = ring[m - 2 - i], ring[m - 1 - i]
            try:
                bm.faces.new((a, b, c, d) if k_ else (d, c, b, a))
            except ValueError:
                pass
    bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=1e-6)
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    pk.orient(bm, o + N * (w0 + w1) / 2)
    ob = k._add(name, bm, mat, smooth=True)
    k.sharp(ob, 50)
    return ob


def folk():
    """What the townsfolk of assets/people.py carry that the game holds for them, each a part
    about its own origin (`meshgen::folk_props`): `pram` (a navy pram pushed by its handle: the
    origin on the ground under the middle of the bar, the pram ahead of it, -y), `shoptrolley` (a
    tartan shopping trolley pulled along tilted back on its wheels: the origin on the ground under
    the grip, the wheels behind, +y), `guitar` (an acoustic guitar where a man of the skeleton
    holds it to play, in his own space: the origin is his feet) and `case` (its case lying open on
    the pavement, coins in it: the origin under its middle, the length along x)."""
    chrome = paint("chrome", (0.55, 0.56, 0.58), [rust((0, 0, 0.2), (0.6, 0.6, 0.25), a=0.3, scale=30.0)], mottle=0.1, rough=0.25, surf="metal")
    rubber = paint("rubber", (0.025, 0.025, 0.025), grime(0.1, 0.5), mottle=0.2, rough=0.8)
    # -- the pram
    k.set_part("pram", (0, 0, 0))
    navy = (0.02, 0.03, 0.09)
    hoodm = paint("pramhood", navy, [zband(0.80, 0.83, (0.45, 0.45, 0.48), soft=0.2)], weave=0.15, period=0.003, mottle=0.08, wear=0.1, rough=0.7)
    bodym = paint("prambody", navy, [zband(0.76, 0.79, (0.45, 0.45, 0.48), soft=0.2)] + grime(0.5, 0.25), weave=0.15, period=0.003, mottle=0.08, wear=0.1, rough=0.7)
    k.tube("pram_bar", [(-0.22, 0.0, 1.00), (0.22, 0.0, 1.00)], 0.014, paint("foam", (0.03, 0.03, 0.03), rough=0.9), segs=6, side=(0, 1, 0))
    for s in (1, -1):
        k.tube("pram_frame", [(s * 0.22, 0.0, 1.00), (s * 0.22, -0.16, 0.66), (s * 0.23, -0.30, 0.20)], 0.010, chrome, segs=5, side=(1, 0, 0))
        k.tube("pram_frame", [(s * 0.22, -0.16, 0.66), (s * 0.21, -0.55, 0.40), (s * 0.20, -0.86, 0.16)], 0.009, chrome, segs=5, side=(1, 0, 0))
        k.tube("pram_frame", [(s * 0.23, -0.30, 0.20), (s * 0.21, -0.55, 0.40)], 0.008, chrome, segs=4, side=(1, 0, 0))
        k.cyl("pram_wheel", 0.17, 0.035, (s * 0.255, -0.30, 0.17), rubber, rot=(0, PI / 2, 0), segs=18)
        k.cyl("pram_hub", 0.11, 0.038, (s * 0.255, -0.30, 0.17), chrome, rot=(0, PI / 2, 0), segs=10)
        k.cyl("pram_wheel", 0.12, 0.03, (s * 0.225, -0.86, 0.12), rubber, rot=(0, PI / 2, 0), segs=14)
        k.cyl("pram_hub", 0.075, 0.032, (s * 0.225, -0.86, 0.12), chrome, rot=(0, PI / 2, 0), segs=8)
    k.tube("pram_axle", [(-0.25, -0.30, 0.17), (0.25, -0.30, 0.17)], 0.008, chrome, segs=4, side=(0, 1, 0))
    k.tube("pram_axle", [(-0.22, -0.86, 0.12), (0.22, -0.86, 0.12)], 0.008, chrome, segs=4, side=(0, 1, 0))
    # the body: a deep boat of navy cloth on the frame, a blanket in it, the hood up at the back
    rings = []
    for y, hz, f in ((-0.22, 0.30, 0.82), (-0.30, 0.34, 0.97), (-0.50, 0.35, 1.0), (-0.72, 0.33, 0.97), (-0.84, 0.25, 0.80), (-0.88, 0.18, 0.55)):
        ring = []
        for j in range(12):
            th = j / 12 * 2 * PI
            c, s_ = math.cos(th), math.sin(th)
            ring.append((0.205 * f * pk.sgn(c) * abs(c) ** 0.6, y, 0.62 + hz * 0.5 * pk.sgn(s_) * abs(s_) ** 0.7))
        rings.append(ring)
    loft("pram_body", rings, bodym, centre=(0, -0.55, 0.62))
    k.box("pram_blanket", (0.30, 0.30, 0.025), (0, -0.66, 0.785), paint("blanket", (0.62, 0.58, 0.40), weave=0.3, period=0.004, rough=0.95), bevel=0.012)
    rows = []
    for i in range(6):
        y = lerp(-0.24, -0.56, i / 5)
        sc = lerp(1.0, 0.92, i / 5)
        rows.append([(0.205 * sc * math.cos(t), y, 0.78 + 0.30 * sc * math.sin(t)) for t in [PI * j / 10 for j in range(11)]])
    k.grid("pram_hood", rows, hoodm, thickness=0.008)
    # -- the shopping trolley, tilted back on its wheels as it is pulled
    k.set_part("shoptrolley", (0, 0, 0))
    axle = Vector((0.0, 0.67, 0.10))
    grip = Vector((0.0, 0.0, 0.77))
    along = (grip - axle).normalized()
    up = Vector((0.0, -along.z, along.y)) * -1      # out of the frame, upwards
    tilt = math.atan2(-along.y, along.z)
    tart = paint("tartan", (0.30, 0.02, 0.025), stripes=[dict(axis="x", period=0.08, duty=0.30, col=(0.02, 0.05, 0.03), a=0.85), dict(axis="z", period=0.08, duty=0.30, col=(0.02, 0.05, 0.03), a=0.85),
                                                        dict(axis="x", period=0.08, duty=0.06, phase=0.5, col=(0.55, 0.45, 0.10), a=0.7), dict(axis="z", period=0.08, duty=0.06, phase=0.5, col=(0.55, 0.45, 0.10), a=0.7),
                                                        dict(axis="z", period=0.08, duty=0.10, phase=0.25, col=(0.02, 0.03, 0.10), a=0.6)],
                 weave=0.25, period=0.003, wear=0.15, rough=0.85)
    bag_c = axle + along * 0.40 + up * 0.13
    k.box("trolley_bag", (0.32, 0.22, 0.54), tuple(bag_c), tart, rot=(tilt, 0, 0), bevel=0.03)
    k.box("trolley_lid", (0.30, 0.20, 0.04), tuple(axle + along * 0.68 + up * 0.13), paint("tlid", (0.02, 0.02, 0.02), rough=0.6), rot=(tilt, 0, 0), bevel=0.012)
    for s in (1, -1):
        k.tube("trolley_rail", [tuple(axle + Vector((s * 0.15, 0, 0))), tuple(grip + Vector((s * 0.12, 0, 0)) - along * 0.02)], 0.009, chrome, segs=5, side=(1, 0, 0))
        k.cyl("trolley_wheel", 0.10, 0.04, tuple(axle + Vector((s * 0.19, 0, 0))), rubber, rot=(0, PI / 2, 0), segs=14)
        k.cyl("trolley_hub", 0.05, 0.044, tuple(axle + Vector((s * 0.19, 0, 0))), paint("thub", (0.5, 0.5, 0.5), rough=0.4), rot=(0, PI / 2, 0), segs=8)
    k.tube("trolley_axle", [tuple(axle + Vector((-0.19, 0, 0))), tuple(axle + Vector((0.19, 0, 0)))], 0.008, chrome, segs=4, side=(0, 1, 0))
    k.tube("trolley_grip", [tuple(grip + Vector((-0.13, 0, 0))), tuple(grip + Vector((0.13, 0, 0)))], 0.015, paint("tgrip", (0.02, 0.02, 0.02), rough=0.7), segs=6, side=(0, 1, 0))
    k.box("trolley_foot", (0.26, 0.10, 0.012), tuple(axle + along * 0.05 + up * 0.03 - Vector((0, 0.05, 0))), chrome, rot=(tilt, 0, 0))
    # -- the guitar, where the busker holds it (his space: x his left, -y his front, up z)
    k.set_part("guitar", (0, 0, 0))
    a = math.radians(24.0)
    C = Vector((-0.05, -0.215, 1.03))
    L = Vector((math.cos(a), 0.0, math.sin(a)))
    V = Vector((-math.sin(a), 0.0, math.cos(a)))
    N = Vector((0.0, -1.0, 0.0))
    top = paint("gtop", (0.45, 0.28, 0.10), [{"c": tuple(C + L * 0.085), "r": (0.040, 0.06, 0.040), "col": (0.01, 0.008, 0.006), "a": 1.0, "soft": 0.08},     # the sound hole
                                              {"c": tuple(C + L * 0.085), "r": (0.049, 0.06, 0.056), "col": (0.06, 0.03, 0.01), "a": 0.9, "soft": 0.15},
                                              {"c": tuple(C + L * -0.11), "r": (0.02, 0.06, 0.045), "col": (0.04, 0.02, 0.01), "a": 0.95, "soft": 0.2},        # the bridge
                                              {"c": tuple(C + L * 0.02 + V * -0.10), "r": (0.07, 0.06, 0.05), "col": (0.20, 0.10, 0.03), "a": 0.5, "soft": 1.0}],  # worn by the strumming
               mottle=0.06, mottle_scale=40.0, rough=0.35, streak=0.25, streak_scale=60.0)
    sides = paint("gside", (0.12, 0.055, 0.02), mottle=0.1, rough=0.35)
    G = 0.82        # (a dreadnought's body is half a metre long)
    fig8_slab("guitar_body", sides, (C, L, V, N), -0.050, 0.050, caps=(True, False), scale=G)
    fig8_slab("guitar_top", top, (C, L, V, N), 0.050, 0.054, grow=-0.002, scale=G)
    neck_c = C + L * 0.47 + N * 0.035
    k.box("guitar_neck", (0.44, 0.026, 0.05), tuple(neck_c), paint("gneck", (0.05, 0.025, 0.012), stripes=[dict(axis="x", period=0.035, duty=0.06, col=(0.45, 0.45, 0.42), a=0.7)], rough=0.5), rot=(0, -a, 0))
    k.box("guitar_head", (0.17, 0.02, 0.085), tuple(C + L * 0.75 + N * 0.030), paint("ghead", (0.03, 0.015, 0.01), rough=0.4), rot=(0, -a, 0), bevel=0.006)
    for i in range(6):
        k.tube("guitar_string", [tuple(C + L * -0.11 + V * (i - 2.5) * 0.009 + N * 0.058), tuple(C + L * 0.68 + V * (i - 2.5) * 0.007 + N * 0.051)], 0.0010, chrome, segs=3)
    strap = [tuple(C + L * -0.26), (-0.24, 0.03, 0.98), (-0.08, 0.15, 1.18), (0.10, 0.11, 1.42), (0.12, 0.02, 1.505), (0.14, -0.10, 1.47), tuple(C + L * 0.27 + N * 0.02)]
    k.sweep("guitar_strap", strap, [(-0.022, -0.002), (0.022, -0.002), (0.022, 0.002), (-0.022, 0.002)], paint("gstrap", (0.04, 0.03, 0.025), weave=0.3, period=0.003, rough=0.8), side=(0, 1, 0))
    # -- the open case on the pavement, a few coins in it
    k.set_part("case", (0, 0, 0))
    shell = paint("case", (0.03, 0.03, 0.032), [{"c": (0, 0, 0.05), "r": (2, 2, 2), "col": (0.12, 0.11, 0.10), "a": 0.4, "soft": 0.1, "noise": 18.0, "thresh": 0.62, "width": 0.05}], mottle=0.12, rough=0.55)
    plush = paint("plush", (0.26, 0.03, 0.05), weave=0.5, period=0.0015, mottle=0.15, mottle_scale=50.0, rough=0.98)
    flat = (Vector((0, 0, 0)), Vector((1, 0, 0)), Vector((0, 1, 0)), Vector((0, 0, 1)))
    fig8_slab("case_base", shell, flat, 0.0, 0.10, scale=1.18, grow=0.015)
    fig8_slab("case_lining", plush, flat, 0.10, 0.103, scale=1.18, grow=0.0)
    # the lid, open and leant back on its hinge along the far edge
    hinge_y = fig8(-0.10) * 1.18 + 0.015
    la = math.radians(128.0)
    d = Vector((0, -math.cos(la), math.sin(la)))
    lidf = (Vector((0, hinge_y, 0.10)) + d * hinge_y, Vector((1, 0, 0)), d, Vector((0, -math.sin(la), -math.cos(la))))
    fig8_slab("case_lid", shell, lidf, -0.045, 0.0, scale=1.18, grow=0.015)
    fig8_slab("case_lidlining", plush, lidf, 0.0, 0.003, scale=1.18, grow=0.0)
    coins = [((0.55, 0.55, 0.56), 0.0122), ((0.55, 0.55, 0.56), 0.0142), ((0.38, 0.17, 0.08), 0.0102), ((0.38, 0.17, 0.08), 0.0128), ((0.62, 0.48, 0.16), 0.0112)]
    rnd = random.Random(11)
    for i in range(14):
        col, r = coins[i % len(coins)]
        x, y = rnd.uniform(-0.28, 0.22), rnd.uniform(-0.10, 0.10)
        k.cyl("coin", r, 0.0025, (x, y, 0.1045 + 0.001 * (i % 3)), paint("coin%d" % (i % len(coins)), col, mottle=0.1, rough=0.3, surf="metal"), rot=(rnd.uniform(-0.1, 0.1), rnd.uniform(-0.1, 0.1), 0), segs=10)
    return (1.0, 1.0, 1.2), 512


def tether():
    """A horse's tether stake on a green: an iron pin driven into the ground, its head burred by
    the hammer, a swivel eye on top with a ring through it, and a hemp rope knotted to the ring
    whose length goes off to the end the game draws (`core/src/act.rs`). Parts, each about its
    own origin: `stake` (the origin on the ground at the pin; the rope leaves the knot at -y
    0.035, 0.26 up, along -y), `rope` (a 0.2 m piece of the rope from its origin along -y: the
    game lays pieces end to end) and `rope_end` (its last 0.05 m along -y, cut clean and square:
    the pale fresh fibres of the cut face, no fraying, so it reads as cut, not worn through)."""
    iron = paint("iron", (0.05, 0.046, 0.044), [rust((0, 0, 0.08), (0.08, 0.08, 0.22), a=0.55, scale=60.0, thresh=0.55, col=(0.13, 0.055, 0.025)),
                                                 {"c": (0, 0, -0.02), "r": (0.08, 0.08, 0.06), "col": (0.12, 0.09, 0.06), "a": 0.8, "soft": 0.6}],
                 mottle=0.25, mottle_scale=90.0, rough=0.55, surf="metal")
    hemp_layers = [{"c": (0, 0, 0), "r": (9, 9, 9), "col": (0.20, 0.15, 0.08), "a": 0.35, "soft": 0.1, "noise": 140.0, "thresh": 0.55, "width": 0.08}]
    hemp = paint("hemp", (0.27, 0.205, 0.12), hemp_layers, weave=0.55, period=0.007, mottle=0.2, mottle_scale=80.0, wear=0.15, rough=0.92, surf="cloth")
    R = 0.0085
    # -- the stake
    k.set_part("stake", (0, 0, 0))
    k.cyl("pin", 0.011, 0.30, (0, 0, 0.10), iron, segs=8, r2=0.013)
    k.cyl("pin_point", 0.002, 0.08, (0, 0, -0.09), iron, segs=8, r2=0.011)
    k.lathe("pin_head", [(0.0, 0.0), (0.017, 0.0), (0.021, 0.008), (0.019, 0.016), (0.0, 0.018)], (0, 0, 0.245), iron, segs=10)
    # the swivel eye and the ring through it, stood in the plane the rope goes off in
    k.lathe("eye", [(0.010, -0.006), (0.016, -0.006), (0.016, 0.006), (0.010, 0.006)], (0, 0, 0.276), iron, rot=(0, PI / 2, 0), segs=12, closed=True)
    k.lathe("ring", [(0.026, -0.0045), (0.035, -0.0045), (0.035, 0.0045), (0.026, 0.0045)], (0, -0.018, 0.262), iron, rot=(PI / 2, 0, PI / 2), segs=18, closed=True)
    # the knot: a round turn and two half hitches on the ring's bottom, the standing part going
    # off along -y, the tail end tucked back
    loops = []
    for i, a0 in enumerate((0.0, 0.9, 1.8)):
        pts = [(0.004 * (i - 1) + 0.0, -0.018 - 0.035 * math.cos(a0) * 0.2 - 0.012 * math.cos(t), 0.262 - 0.03 + 0.013 * math.sin(t)) for t in [j / 10 * 2 * PI for j in range(11)]]
        loops.append(pts)
    for i, pts in enumerate(loops):
        k.tube("knot", [(x + (i - 1) * 0.008, y, z) for x, y, z in pts], R * 0.95, hemp, segs=7)
    k.tube("knot_lead", [(0.0, -0.022, 0.236), (0.0, -0.030, 0.252), (0.0, -0.035, 0.26)], R, hemp, segs=7)
    k.tube("knot_tail", [(0.012, -0.012, 0.236), (0.024, -0.006, 0.215), (0.028, 0.004, 0.198)], R * 0.9, hemp, segs=7)
    # -- a piece of the rope, and its cut end
    k.set_part("rope", (0, 0, 0))
    k.tube("rope", [(0, 0, 0), (0, -0.1, 0), (0, -0.2, 0)], R, hemp, segs=8, cap=False)
    k.set_part("rope_end", (0, 0, 0))
    cut = paint("ropecut", (0.27, 0.205, 0.12), hemp_layers + [{"c": (0, -0.05, 0), "r": (0.02, 0.0035, 0.02), "col": (0.78, 0.68, 0.47), "a": 1.0, "soft": 0.25},
                                                                   {"c": (0, -0.05, 0), "r": (0.004, 0.0008, 0.004), "col": (0.62, 0.52, 0.34), "a": 0.6, "soft": 0.4}],
                weave=0.55, period=0.007, mottle=0.2, mottle_scale=80.0, rough=0.92, surf="cloth")
    k.tube("rope_end", [(0, 0, 0), (0, -0.05, 0)], R, cut, segs=8)
    return (0.3, 0.3, 0.32), 256


def tack():
    """What he keeps the cob with (core/src/render/tack.rs, the chores of core/src/cob.rs). Parts,
    each about its own origin:
    `bucket`: a galvanised pail with a little water in it, the origin on the ground under its
    middle, its bail stood up over it, the grip at the top of the bail 0.40 up (`BAIL`), the bail
    across x;
    `brush`: a body brush, the origin at the middle of its back where the palm goes under the
    strap, the bristles down (-z), its length along y;
    `pick`: a hoof pick, the origin at the middle of its handle (the grip), the handle along y,
    the hook at its -y end curled down (-z);
    `mallet`: a wooden mallet, the origin where it is gripped, the shaft along y, the head at its
    -y end, 0.26 m off, its faces up and down (z)."""
    galv = paint("galv", (0.52, 0.53, 0.52), [{"c": (0, 0, 0.0), "r": (0.2, 0.2, 0.06), "col": (0.30, 0.29, 0.26), "a": 0.5, "soft": 0.6},
                                                {"c": (0, 0, 0), "r": (9, 9, 9), "col": (0.68, 0.69, 0.68), "a": 0.35, "soft": 0.1, "noise": 40.0, "thresh": 0.6, "width": 0.1}],
                 mottle=0.25, mottle_scale=60.0, rough=0.45, surf="metal")
    water = paint("water", (0.05, 0.065, 0.07), mottle=0.05, rough=0.05, surf="paint")
    wire_m = paint("bailwire", (0.30, 0.30, 0.29), mottle=0.1, rough=0.5, surf="metal")
    # -- the bucket
    k.set_part("bucket", (0, 0, 0))
    k.lathe("pail", [(0.0, 0.002), (0.108, 0.002), (0.113, 0.006), (0.137, 0.266), (0.143, 0.272), (0.144, 0.280), (0.136, 0.280), (0.131, 0.268), (0.106, 0.016), (0.0, 0.016)], (0, 0, 0), galv, segs=20)
    k.cyl("water", 0.122, 0.004, (0, 0, 0.20), water, segs=20)
    for sx in (-1, 1):
        k.box("ear", (0.012, 0.03, 0.035), (sx * 0.146, 0, 0.255), galv)
    k.tube("bail", [(0.150 * math.cos(a), 0.0, 0.255 + 0.145 * math.sin(a)) for a in [i / 12 * PI for i in range(13)]], 0.0035, wire_m, segs=6)
    k.cyl("grip", 0.011, 0.07, (0, 0, 0.400), paint("bailgrip", (0.10, 0.07, 0.05), mottle=0.2, rough=0.7, surf="wood"), rot=(0, PI / 2, 0), segs=8)
    # -- the body brush: an oval wooden back, dark bristles, a leather strap over it
    k.set_part("brush", (0, 0, 0))
    wood = paint("brushwood", (0.42, 0.25, 0.12), [{"c": (0, 0, 0), "r": (9, 9, 9), "col": (0.30, 0.17, 0.08), "a": 0.4, "soft": 0.1, "noise": 90.0, "thresh": 0.55, "width": 0.1}], mottle=0.2, mottle_scale=80.0, rough=0.6, surf="wood")
    bristle = paint("bristle", (0.07, 0.06, 0.05), weave=0.4, period=0.003, mottle=0.2, rough=0.95, surf="cloth")
    strap = paint("strap", (0.16, 0.10, 0.06), mottle=0.2, wear=0.2, rough=0.75, surf="leather")
    k.box("back", (0.075, 0.19, 0.026), (0, 0, -0.016), wood, bevel=0.011)
    k.box("bristles", (0.066, 0.178, 0.028), (0, 0, -0.042), bristle, bevel=0.006)
    k.box("strap", (0.088, 0.055, 0.005), (0, 0, 0.012), strap, bevel=0.002)
    for sx in (-1, 1):
        k.box("strap_side", (0.005, 0.055, 0.03), (sx * 0.0425, 0, -0.004), strap)
    # -- the hoof pick: a red handle, a steel hook
    k.set_part("pick", (0, 0, 0))
    steel = paint("pickiron", (0.40, 0.40, 0.41), mottle=0.15, rough=0.4, surf="metal")
    k.cyl("handle", 0.011, 0.10, (0, 0.0, 0), paint("pickhandle", (0.55, 0.06, 0.04), mottle=0.1, rough=0.45, surf="paint"), rot=(PI / 2, 0, 0), segs=10, r2=0.012)
    k.tube("hook", [(0, -0.048, 0), (0, -0.072, 0), (0, -0.088, -0.010), (0, -0.090, -0.026), (0, -0.082, -0.038)], 0.0038, steel, segs=6)
    # -- the mallet: an ash shaft, a beech head
    k.set_part("mallet", (0, 0, 0))
    ash = paint("ash", (0.58, 0.45, 0.30), mottle=0.15, mottle_scale=90.0, wear=0.2, rough=0.65, surf="wood")
    beech = paint("beech", (0.50, 0.33, 0.20), [{"c": (0, -0.26, 0.06), "r": (0.05, 0.05, 0.02), "col": (0.32, 0.22, 0.14), "a": 0.6, "soft": 0.5},
                                                {"c": (0, -0.26, -0.06), "r": (0.05, 0.05, 0.02), "col": (0.32, 0.22, 0.14), "a": 0.6, "soft": 0.5}],
                  mottle=0.2, mottle_scale=60.0, rough=0.7, surf="wood")
    k.cyl("shaft", 0.013, 0.31, (0, -0.10, 0), ash, rot=(PI / 2, 0, 0), segs=10)
    k.cyl("head", 0.042, 0.13, (0, -0.26, 0), beech, segs=14)
    return (0.30, 0.40, 0.42), 256


def sdf_mesh(name, f, lo, hi, step, mat, keep=1.0):
    """The surface f = 0 of a signed distance `f` (points (n, 3) -> distances, < 0 inside) over the
    box lo..hi, meshed by surface nets on a grid of `step` and each vertex put on the surface
    (assets/sdf.py); `keep` < 1 decimates it to that share of its faces."""
    ax = [np.arange(lo[i], hi[i] + step, step) for i in range(3)]
    G = np.stack(np.meshgrid(*ax, indexing="ij"), -1)
    V = f(G.reshape(-1, 3)).reshape(G.shape[:3])
    verts, quads = sdf.surface_nets(V, np.array(lo, dtype=np.float64), step)
    verts = sdf.project(f, verts, step)
    ob = k.mesh(name, [tuple(v) for v in verts], [tuple(int(i) for i in q) for q in quads], mat, smooth=True)
    if keep < 1.0:
        md = ob.modifiers.new("dec", "DECIMATE")
        md.ratio = keep
    return ob


def _taper(P, a, b, ra, rb):
    """Distance (near enough) to a capsule from a to b whose radius goes from ra to rb."""
    a, b = np.array(a, dtype=np.float64), np.array(b, dtype=np.float64)
    ab = b - a
    t = np.clip(((P - a) @ ab) / (ab @ ab), 0.0, 1.0)
    return np.linalg.norm(P - (a + t[:, None] * ab), axis=1) - (ra + (rb - ra) * t)


def _rbox(P, c, half, r):
    q = np.abs(P - np.array(c)) - (np.array(half) - r)
    return np.linalg.norm(np.maximum(q, 0.0), axis=1) + np.minimum(q.max(axis=1), 0.0) - r


def pickups():
    """The town's pickups (core/src/render.rs `sync_pickups`), each a part about its own middle,
    its front to -y, drawn a little larger than life so it reads across a street:
    `heart` (health): a plump, glossy red heart, 0.46 wide, 0.42 high;
    `hoody` (armour): a black hooded sweatshirt hung on a wire hanger, the hood fallen down its
    back and showing over the shoulders, grey drawstrings, a pouch pocket, ribbed cuffs and hem;
    0.66 across the sleeves, 0.74 from the hem to the top of the hood (the hook 0.1 over that);
    `tin`: an ammunition tin, olive drab pressed steel with no markings: 0.44 long, 0.19 deep,
    0.27 high to the lid, a hinge along the back of the lid, a cam latch on one end and a
    folding carry handle lying on the lid."""
    sm = sdf.smin

    def at(name, o):
        """Builds the part `name` about its middle, stood at `o` for the previews."""
        k.origin = Vector(o)
        k.set_part(name, o)
        return lambda c: tuple(c[i] + o[i] for i in range(3))
    # -- the heart: two lobes running down to the point, a pillow in depth
    o = at("heart", (-0.72, 0, 0.55))
    red = paint("heartred", (0.62, 0.015, 0.03), [{"c": o((-0.08, -0.08, 0.10)), "r": (0.12, 0.06, 0.10), "col": (0.85, 0.10, 0.12), "a": 0.55, "soft": 0.8},
                                                  {"c": o((0, 0, -0.18)), "r": (0.10, 0.2, 0.08), "col": (0.40, 0.0, 0.02), "a": 0.5, "soft": 0.8}],
                mottle=0.03, rough=0.16, surf="gloss")

    def heart(P):
        Q = P * np.array([1.0, 1.0 / 0.58, 1.0])
        lobes = [_taper(Q, (sx * 0.102, 0, 0.075), (0.0, 0, -0.185), 0.128, 0.022) for sx in (-1, 1)]
        return sm(lobes[0], lobes[1], 0.06) * 0.58
    sdf_mesh("heart", heart, (-0.27, -0.12, -0.25), (0.27, 0.12, 0.24), 0.011, red, keep=0.4)
    # -- the hoody
    at("hoody", (0, 0, 0.75))
    cotton = [{"c": (0, 0, 0), "r": (9, 9, 9), "col": (0.06, 0.06, 0.065), "a": 0.25, "soft": 0.1, "noise": 40.0, "thresh": 0.55, "width": 0.1}]
    black = paint("hoodycotton", (0.032, 0.032, 0.036), cotton, weave=0.25, period=0.003, mottle=0.06, mottle_scale=30.0, rough=0.9, surf="cloth", fold=1.2)
    rib = paint("hoodyrib", (0.028, 0.028, 0.032), stripes=[{"axis": "x", "period": 0.006, "duty": 0.5, "col": (0.012, 0.012, 0.014), "a": 0.6}], mottle=0.1, rough=0.92, surf="cloth")
    cord = paint("hoodycord", (0.50, 0.50, 0.50), weave=0.4, period=0.002, mottle=0.1, rough=0.8, surf="cloth")
    tip = paint("cordtip", (0.62, 0.62, 0.62), mottle=0.05, rough=0.35, surf="plastic")
    wire_m = paint("hangersteel", (0.62, 0.62, 0.64), mottle=0.05, rough=0.3, surf="metal")

    def body(P):
        torso = _rbox(P, (0, 0, -0.04), (0.205, 0.052, 0.27), 0.045)
        # the shoulders falling from the neck to the sleeves' tops
        sh = np.minimum(_taper(P, (-0.07, 0, 0.20), (-0.22, 0, 0.155), 0.05, 0.06), _taper(P, (0.07, 0, 0.20), (0.22, 0, 0.155), 0.05, 0.06))
        # the sleeves hanging down the sides, a little away from the body
        sl = np.minimum(_taper(P, (-0.225, 0.0, 0.15), (-0.29, 0.005, -0.25), 0.072, 0.052), _taper(P, (0.225, 0.0, 0.15), (0.29, 0.005, -0.25), 0.072, 0.052))
        d = sm(torso, sh, 0.03)
        d = sm(d, sl, 0.018)
        # the hood, fallen down the back and over the top of it
        Q = P.copy()
        Q[:, 1] = 0.06 + (P[:, 1] - 0.06) / 0.55            # (flattened against the back)
        hood = _taper(Q, (0, 0.06, 0.24), (0, 0.06, 0.12), 0.115, 0.07) * 0.55
        hood = np.maximum(hood, -(P[:, 1] - 0.03))          # it lies on the back: nothing of it in front
        d = sm(d, hood, 0.025)
        # (a bulge for the pouch pocket)
        pocket = _rbox(P, (0, -0.046, -0.15), (0.13, 0.016, 0.075), 0.012)
        return sm(d, pocket, 0.006)
    sdf_mesh("hoody", body, (-0.38, -0.12, -0.36), (0.38, 0.22, 0.38), 0.013, black, keep=0.28)
    # the hood's opening round the neck: a roll of cloth crossing at the front
    k.tube("hoodrim", [(0.105 * math.sin(a), 0.01 - 0.07 * math.cos(a), 0.255 - 0.06 * math.cos(a) ** 2) for a in [i / 14 * PI - PI / 2 for i in range(15)]], 0.022, black, segs=8)
    k.tube("hoodrim_back", [(0.105 * math.sin(a), 0.035 + 0.02 * math.cos(a), 0.235 + 0.08 * math.cos(a)) for a in [i / 14 * PI - PI / 2 for i in range(15)]], 0.022, black, segs=8)
    # the drawstrings out of the rim and down the front
    for sx in (-1, 1):
        k.tube("cord", [(sx * 0.035, -0.052, 0.225), (sx * 0.040, -0.060, 0.17), (sx * 0.046, -0.060, 0.09)], 0.0055, cord, segs=6)
        k.cyl("cordtip", 0.0075, 0.03, (sx * 0.046, -0.060, 0.075), tip, segs=8)
    # ribbed cuffs and hem
    for sx in (-1, 1):
        k.cyl("cuff", 0.055, 0.06, (sx * 0.292, 0.005, -0.262), rib, rot=(0, -sx * 0.16, 0), segs=12)
    k.box("hem", (0.39, 0.098, 0.06), (0, 0, -0.318), rib, bevel=0.02)
    # the wire hanger's hook out of the neck
    hook = [(0, 0.02, 0.26), (0, 0.02, 0.33), (0, 0.02, 0.37)] + [(0.032 * math.sin(a) * -1, 0.02, 0.37 + 0.032 + 0.032 * -math.cos(a)) for a in [i / 8 * PI * 1.25 for i in range(1, 9)]]
    k.tube("hook", hook, 0.0035, wire_m, segs=6)
    # -- the ammunition tin
    o = at("tin", (0.70, 0, 0.30))
    olive = paint("tinolive", (0.105, 0.115, 0.058), [{"c": o((0, 0, -0.14)), "r": (0.3, 0.2, 0.05), "col": (0.09, 0.085, 0.05), "a": 0.5, "soft": 0.7},
                                                     {"c": (0, 0, 0), "r": (9, 9, 9), "col": (0.13, 0.14, 0.075), "a": 0.25, "soft": 0.1, "noise": 25.0, "thresh": 0.55, "width": 0.1}],
                  mottle=0.08, mottle_scale=40.0, wear=0.35, rough=0.62, surf="paint")
    steel = paint("tinsteel", (0.30, 0.30, 0.29), mottle=0.1, rough=0.45, surf="metal")
    seal = paint("tinseal", (0.03, 0.03, 0.03), mottle=0.05, rough=0.85, surf="rubber")
    L, D, H = 0.44, 0.19, 0.27
    z0 = -H / 2
    # the can, its lid a lip deeper and wider, a dark seal between
    k.box("can", (L, D, H - 0.045), (0, 0, z0 + (H - 0.045) / 2), olive, bevel=0.012)
    k.box("seal", (L - 0.006, D - 0.006, 0.006), (0, 0, z0 + H - 0.045 + 0.002), seal)
    k.box("lid", (L + 0.012, D + 0.012, 0.042), (0, 0, z0 + H - 0.021), olive, bevel=0.010)
    # pressed panels in the long sides and the ends, and the lid's
    for sy in (-1, 1):
        k.box("rib", (L - 0.09, 0.006, H - 0.12), (0, sy * (D / 2 + 0.001), z0 + (H - 0.045) / 2), olive, bevel=0.003)
    for sx in (-1, 1):
        k.box("rib", (0.006, D - 0.07, H - 0.12), (sx * (L / 2 + 0.001), 0, z0 + (H - 0.045) / 2), olive, bevel=0.003)
    k.box("lidpanel", (L - 0.07, D - 0.06, 0.006), (0, 0, z0 + H + 0.001), olive, bevel=0.003)
    # the hinge along the back of the lid
    k.cyl("hinge", 0.008, L - 0.04, (0, D / 2 + 0.010, z0 + H - 0.040), steel, rot=(0, PI / 2, 0), segs=8)
    for x in (-0.15, 0.0, 0.15):
        k.box("knuckle", (0.05, 0.010, 0.03), (x, D / 2 + 0.006, z0 + H - 0.034), olive, bevel=0.003)
    # the cam latch on the +x end: a lever folded down against the end, pinned at the lid
    k.box("latchplate", (0.006, 0.07, 0.05), (L / 2 + 0.009, 0, z0 + H - 0.03), steel, bevel=0.002)
    k.cyl("latchpin", 0.008, 0.08, (L / 2 + 0.016, 0, z0 + H - 0.02), steel, rot=(PI / 2, 0, 0), segs=8)
    k.box("latch", (0.012, 0.05, 0.13), (L / 2 + 0.018, 0, z0 + H - 0.085), olive, bevel=0.004, taper=(1.0, 1.25))
    k.box("latchlip", (0.020, 0.04, 0.012), (L / 2 + 0.024, 0, z0 + H - 0.145), olive, bevel=0.003)
    # the carry handle folded flat on the lid, on two brackets
    for sx in (-1, 1):
        k.box("bracket", (0.026, 0.022, 0.016), (sx * 0.09, 0.03, z0 + H + 0.008), steel, bevel=0.003)
    k.tube("handle", [(-0.09, 0.03, z0 + H + 0.012), (-0.085, -0.005, z0 + H + 0.012), (-0.065, -0.035, z0 + H + 0.012), (0.065, -0.035, z0 + H + 0.012), (0.085, -0.005, z0 + H + 0.012), (0.09, 0.03, z0 + H + 0.012)], 0.0065, steel, segs=8)
    k.cyl("grip", 0.012, 0.11, (0, -0.035, z0 + H + 0.013), olive, rot=(0, PI / 2, 0), segs=10)
    k.origin = Vector((0, 0, 0))
    return (1.0, 1.0, 1.2), 512


PROPS = {"fridge": fridge,"washer": washer, "cooker": cooker, "bale": bale, "roundbale": roundbale, "roundbale_hay": roundbale_hay, "stall": stall, "board": board,
         "phonebox": phonebox, "postbox": postbox, "wheelie": wheelie, "trolley": trolley, "cone": cone, "bench": bench, "skip": skip, "beacon": beacon,
         # what the townsfolk carry (assets/people.py FOLK): after the rest, its own file at the end of the game's list
         "folk": folk,
         # a story's: the tether stake on The Green with its cut rope (core/src/act.rs)
         "tether": tether,
         # the cob's keeping: his bucket, brush, hoof pick and mallet (core/src/render/tack.rs)
         "tack": tack,
         # the town's pickups: the heart, the hoody and the ammunition tin (core/src/render.rs `sync_pickups`)
         "pickups": pickups}
GREY = (0.22, 0.22, 0.23)
# see-through materials, by prop: the opacity written into the atlas's alpha (assets/MAPS.md,
# "Glass"). Under a half: the WebGL client cuts the pane out, the WebGPU client draws it as glass.
ALPHA = {"phonebox": {"glass": 0.34}}


def build(name):
    global k
    k = pk.begin()
    k.skeleton = None       # props are rigid parts ("HWM2"); person_kit.begin() is for people
    k.bevel_r = 0.004
    pk.DEFAULT_SURF, pk.FOLD = "paint", 0.0     # an unnamed surface on a prop is painted metal or plastic, not clothing
    size, tex = PROPS[name]()
    tex = int(ARGS.get("tex", tex))
    R = max(size)
    h = size[2]
    views = (("a", (1.5 * R, -2.3 * R, 0.55 * h + 1.0 * R), (0, 0, h * 0.48), 62), ("b", (-1.7 * R, 2.1 * R, 0.55 * h + 0.8 * R), (0, 0, h * 0.48), 62))
    res = (int(ARGS.get("w", 700)), int(ARGS.get("h", 700)))
    if QUICK:
        return {"previews": k.previews("prop_%s_q" % name, None, views, res=res, ground=GREY, samples=16, sheet=2)[-1:]}
    ss_ = int(ARGS.get("ss", 2))      # baked larger and box-filtered down to the shipped size
    r = k.finish("prop_" + name, tex=tex * ss_, ao_strength=0.0 if name == "beacon" else 0.8, margin=0.006, bake_margin=max(3, tex * ss_ // 128), previews=views, sharp=40, res=res, ground=GREY, sheet=2,
                 maps=name != "beacon", maps_view=False,       # the beacon is one flat colour, drawn unlit
                 alpha=ALPHA.get(name))
    pk.downsample_all(r, ss_, "prop_" + name, ("maps", (1.0 * R, -1.5 * R, 0.5 * h + 0.55 * R), (0, 0, h * 0.48), 62), res=(800, 800), ground=GREY)
    return {"tris": r["total_tris"], "parts": {p: s["tris"] for p, s in r["parts"].items()}, "tex": tex, "size": size, "sheet": r["previews"][-1], "maps": r.get("maps_preview"), "bake_seconds": r["bake_seconds"]}


if ARGS.get("lineup"):
    names = ["prop_" + n for n in (ONLY or PROPS) if os.path.exists(os.path.join(hwm.GAME, "prop_%s.hwm" % n))]
    pk.begin()
    x = 0.0
    stats = {}
    widths = {n: PROPS[n.replace("prop_", "")] for n in names}
    xs = []
    import struct
    for nm in names:
        parts = pk.read_hwm(os.path.join(hwm.GAME, nm + ".hwm"))
        w = max(float(abs(v[:, 0]).max()) for _, _, v, _ in parts) * 2
        xs.append((nm, x + w / 2, w))
        x += w + 0.35
    for nm, cx, w in xs:
        _, tris = pk.load_model(nm, at=(cx - x / 2, 0, 0))
        stats[nm] = tris
    if not ARGS.get("noperson") and os.path.exists(os.path.join(hwm.GAME, "player.hwm")):
        pk.load_model("player", at=(-x / 2 - 0.6, 0, 0))
    res = (int(ARGS.get("w", 3000)), int(ARGS.get("h", 800)))
    dist = (x / 2 + 1.0) / (18.0 / 85.0)
    path = pk.k.previews("prop_lineup_tmp", None, (("v", (dist * 0.25, -dist, 0.9 + dist * 0.22), (0, 0, 0.8), 85),), res=res, ground=GREY, samples=32)[0]
    final = os.path.join(hwm.OUT, str(ARGS.get("out", "prop_lineup")) + ".png")
    if os.path.exists(final):
        os.remove(final)
    os.rename(path, final)
    result = {"png": final, "tris": stats}
else:
    result = {}
    for nm in (ONLY or list(PROPS)):
        result[nm] = build(nm)
