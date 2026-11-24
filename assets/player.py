# The player: a Northern English Romanichal man in a tweed flat cap, a white shirt with a grandad (band) collar,
# sleeves rolled to the elbow, a brown herringbone tweed waistcoat with a watch chain and fob, a red
# neckerchief, dark trousers and tan boots. Exported as one skinned mesh
# (hwm.HumanSkeleton, "HWM3") whose bones are the parts of the game's skeleton
# (core/src/models.rs: HIP_Y, KNEE, FOOT, SHOULDER_X, SHOULDER_Y, ELBOW, HAND); a piece's part
# name says which limb it belongs to, and so how it is weighted:
#
#   body (torso, pelvis)   head (pivot at the top of the neck; cap, eyes, ears, and the neck itself)
#   thigh_l/r  shin_l/r (one trouser leg from seat to hem, with the boot)  upper_l/r (shirt sleeve)
#   fore_l/r (the bare arm from inside the sleeve to the wrist; left with the open hand)  hand_r (gun fist)
#
#   node harness/blender.mjs run assets/player.py --port 9877
#   node harness/blender.mjs run assets/player.py --port 9877 quick=1 only=head views=head_front,head_side
#
# He faces -y; +x is his left; z is up; the ground is z = 0. Organic pieces (head, hands, boots) are
# "blobs": overlapping ellipsoids and capsules fused by a voxel remesh, smoothed, then sculpted with
# small displacements. Cloth is lofted from cross-sections. Fine detail is painted into the baked
# texture with model-space colour layers (hwm.Kit.mat_paint / mat_cloth).
import sys, os, importlib, math
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hwm
importlib.reload(hwm)
import bpy, bmesh
import numpy as np
from mathutils import Vector, Matrix, Euler
from mathutils.bvhtree import BVHTree

ARGS = globals().get("ARGS", {})
ONLY = set(str(ARGS.get("only", "")).split(",")) - {""}
QUICK = bool(ARGS.get("quick", 0))
VIEWS = set(str(ARGS.get("views", "")).split(",")) - {""}


def want(s):
    return not ONLY or s in ONLY


scene = hwm.reset()
k = hwm.Kit(scene)
k.bevel_r = 0.0015       # small hard things: buttons, buckle, watch, boot welts
k.debug = bool(ARGS.get("debug", 0))
PI = math.pi

EYE_Y, EYE_Z, EYE_X, EYE_R = -0.063, 1.655, 0.032, 0.0125
# skeleton (must agree with models.rs)
HIP_X, HIP_Z, KNEE_Z = 0.1, 0.82, 0.40
SH_X, SH_Z, ELBOW_Z = 0.196, 1.385, 1.075
WRIST_Z, PALM_Z = 0.81, 0.74
NECK = (0.0, 0.012, 1.545)

# ------------------------------------------------------------------------------------------------
# materials (colours are linear)
# ------------------------------------------------------------------------------------------------
# (an olive, weathered tone; it was (0.39, 0.215, 0.13), which a low sun burnt out to pale yellow: S7d)
SKIN = (0.335, 0.19, 0.112)
HAIRC = (0.022, 0.017, 0.014)
STUB = (0.15, 0.115, 0.10)
RED = (0.56, 0.17, 0.12)


HEAD_S = 1.10
# the face and finger bones are placed for a head this much enlarged (hwm.HumanSkeleton.fit)
k.skeleton = hwm.HumanSkeleton(head=HEAD_S, hand=1.0)


def hs(p):
    """Head pieces are modelled at life size and then enlarged a little about the neck (he is
    mostly seen small and from above); this maps a point the same way."""
    n = Vector(NECK)
    return tuple(n + (Vector(p) - n) * HEAD_S)


def scaled(layers):
    out = []
    for L in layers:
        L = dict(L)
        L["c"] = hs(L["c"])
        L["r"] = tuple(v * HEAD_S for v in L["r"])
        out.append(L)
    return out


def sym(layer):
    """A layer mirrored to both sides of the face."""
    out = []
    for s in (1, -1):
        L = dict(layer)
        L["c"] = (layer["c"][0] * s, layer["c"][1], layer["c"][2])
        if "rot" in layer:
            L["rot"] = (layer["rot"][0], layer["rot"][1] * s, layer["rot"][2] * s)
        out.append(L)
    return out


skin_layers = (
    # warmth in the cheeks, nose and ears
    sym({"c": (0.046, -0.072, 1.622), "r": (0.034, 0.04, 0.03), "col": RED, "a": 0.22, "soft": 1.0})
    + [{"c": (0, -0.110, 1.622), "r": (0.022, 0.024, 0.022), "col": RED, "a": 0.25, "soft": 1.0}]
    # shadow round the eyes and under the brow
    + sym({"c": (0.032, -0.072, 1.657), "r": (0.026, 0.034, 0.016), "col": (0.27, 0.13, 0.09), "a": 0.45, "soft": 1.0})
    # stubble: a soft blue-grey shadow, then speckle
    + [{"c": (0, -0.035, 1.563), "r": (0.088, 0.098, 0.052), "col": STUB, "a": 0.42, "soft": 0.5},
       {"c": (0, -0.035, 1.563), "r": (0.088, 0.098, 0.052), "col": (0.06, 0.045, 0.04), "a": 0.5, "soft": 0.5, "noise": 1500.0, "thresh": 0.5, "width": 0.2},
       {"c": (0, -0.094, 1.602), "r": (0.033, 0.03, 0.0125), "col": STUB, "a": 0.42, "soft": 0.7}]
    # lips and the line between them
    + [{"c": (0, -0.096, 1.5905), "r": (0.0235, 0.02, 0.0056), "col": (0.36, 0.15, 0.125), "a": 0.75, "soft": 0.6},
       {"c": (0, -0.095, 1.5785), "r": (0.019, 0.02, 0.0062), "col": (0.40, 0.17, 0.14), "a": 0.7, "soft": 0.6},
       {"c": (0, -0.093, 1.5846), "r": (0.0240, 0.02, 0.0012), "col": (0.10, 0.04, 0.035), "a": 0.9, "soft": 0.7}]
    # the inside of the mouth (the cut made by `mouth`): dark, redder towards the lips
    + [{"c": (0, -0.066, 1.5836), "r": (0.0235, 0.0170, 0.0135), "col": (0.060, 0.012, 0.012), "a": 1.0, "soft": 0.25}]
    # nostrils
    + sym({"c": (0.0062, -0.1035, 1.6105), "r": (0.0040, 0.0055, 0.0032), "col": (0.06, 0.025, 0.02), "a": 0.9, "soft": 0.6})
    # brows: heavy, fairly straight
    + sym({"c": (0.031, -0.086, 1.678), "r": (0.022, 0.024, 0.0066), "rot": (0, -0.10, 0), "col": HAIRC, "a": 0.95, "soft": 0.4})
    # hair: short back and sides and sideburns, fading out at the nape; ears painted back in
    + [{"c": (0, 0.060, 1.720), "r": (0.105, 0.115, 0.115), "col": HAIRC, "a": 0.96, "soft": 0.10}]
    + sym({"c": (0.071, -0.003, 1.676), "r": (0.016, 0.017, 0.043), "col": HAIRC, "a": 0.95, "soft": 0.6})
    + sym({"c": (0.088, 0.024, 1.648), "r": (0.0095, 0.024, 0.038), "col": SKIN, "a": 1.0, "soft": 0.35})
    + sym({"c": (0.088, 0.024, 1.648), "r": (0.012, 0.024, 0.038), "col": RED, "a": 0.25, "soft": 0.8})
    + sym({"c": (0.089, 0.019, 1.652), "r": (0.006, 0.008, 0.015), "col": (0.20, 0.08, 0.06), "a": 0.55, "soft": 0.9})
)
skin = k.mat_paint("skin", SKIN, scaled(skin_layers), rough=0.55, mottle=0.06, mottle_scale=180.0, tint=((0.50, 0.24, 0.16), 0.2), tint_scale=25.0)


def eye_mat(name, x):
    c = (x, EYE_Y, 1.655)
    f = (x, EYE_Y - 0.0125, 1.6545)
    return k.mat_paint(name, (0.74, 0.70, 0.66), scaled([
        {"c": c, "r": (0.02, 0.02, 0.02), "col": (0.55, 0.30, 0.28), "a": 0.35, "soft": 0.5, "blend": "MULTIPLY"},
        {"c": f, "r": (0.0066, 0.006, 0.0066), "col": (0.02, 0.012, 0.008), "a": 1.0, "soft": 0.2},
        {"c": f, "r": (0.0058, 0.006, 0.0058), "col": (0.16, 0.075, 0.03), "a": 1.0, "soft": 0.5},
        {"c": f, "r": (0.0026, 0.006, 0.0026), "col": (0.004, 0.004, 0.004), "a": 1.0, "soft": 0.25},
        {"c": (x + 0.0022, f[1], 1.6568), "r": (0.0011, 0.004, 0.0011), "col": (1, 1, 1), "a": 0.95, "soft": 0.4},
    ]), rough=0.15, mottle=0.0)


lash = k.mat("lash", (0.02, 0.014, 0.012), rough=0.6)
shirt = k.mat_cloth("shirt", (0.40, 0.385, 0.345), weave=0.05, period=0.003, wear=0.05, rough=0.8, fold=0.8)        # cotton
# the waistcoat: dark brown tweed, flecked lighter and rust (its herringbone is laid over it by
# the WebGPU client; the WebGL client sees the colour)
wool = k.mat_cloth("wool", (0.050, 0.032, 0.020), weave=0.40, period=0.0045, fleck=(0.15, 0.10, 0.062), fleck_amt=0.40, wear=0.15)
satin = k.mat_cloth("satin", (0.060, 0.064, 0.085), weave=0.10, period=0.002, wear=0.10, rough=0.45)
trouser = k.mat_cloth("trouser", (0.030, 0.029, 0.031), weave=0.30, period=0.004, wear=0.22, fold=1.0)
tweed = k.mat_cloth("tweed", (0.090, 0.080, 0.066), weave=0.40, period=0.0045, fleck=(0.22, 0.16, 0.09), fleck_amt=0.45, check=(0.20, 0.085, 0.05), check_period=0.05, check_amt=0.22, wear=0.15)
kerchief = k.mat_paint("kerchief", (0.50, 0.022, 0.022), [
    {"c": (0, 0, 1.45), "r": (1, 1, 1), "col": (0.80, 0.72, 0.55), "a": 0.9, "soft": 1.0, "noise": 260.0, "thresh": 0.70, "width": 0.015},
], rough=0.5, mottle=0.12, mottle_scale=40.0, surf="cloth", weave=0.12, period=0.003)       # silk: a soft sheen


def boot_mat(cx):
    """Tan leather, scuffed pale on the toe, dark in the seams: toe cap, facing and heel counter."""
    dark = (0.13, 0.055, 0.02)
    return k.mat_paint("leather_%s" % ("l" if cx > 0 else "r"), (0.36, 0.17, 0.065), [
        {"c": (cx, -0.165, 0.06), "r": (0.05, 0.05, 0.05), "col": (0.50, 0.30, 0.15), "a": 0.5, "soft": 1.0},
        {"c": (cx, -0.06, 0.02), "r": (0.08, 0.17, 0.016), "col": dark, "a": 0.6, "soft": 0.8},
        # toe-cap seam, and the stitched edge of the facing either side of the laces
        {"c": (cx, -0.142, 0.05), "r": (0.06, 0.0022, 0.06), "col": dark, "a": 0.8, "soft": 0.6, "h": -0.5},
        {"c": (cx - 0.021, -0.07, 0.11), "r": (0.0022, 0.05, 0.06), "col": dark, "a": 0.6, "soft": 0.6, "h": -0.4},
        {"c": (cx + 0.021, -0.07, 0.11), "r": (0.0022, 0.05, 0.06), "col": dark, "a": 0.6, "soft": 0.6, "h": -0.4},
    ], rough=0.42, mottle=0.18, mottle_scale=45.0, tint=((0.52, 0.30, 0.14), 0.5), tint_scale=18.0, surf="leather")

sole_m = k.mat("sole", (0.045, 0.032, 0.024), rough=0.85, wear=0.2, surf="rubber")
lace_m = k.mat("lace", (0.12, 0.07, 0.035), rough=0.8)
belt_m = k.mat_paint("belt", (0.075, 0.04, 0.022), [], rough=0.45, mottle=0.2, mottle_scale=60.0, surf="leather")
brass = k.mat_paint("brass", (0.72, 0.50, 0.16), [], rough=0.3, metal=1.0, mottle=0.12, mottle_scale=120.0, surf="metal")
gold = k.mat_paint("gold", (0.85, 0.60, 0.16), [], rough=0.25, metal=1.0, mottle=0.1, mottle_scale=200.0, surf="metal")
button_m = k.mat("button", (0.02, 0.018, 0.016), rough=0.3, surf="plastic")        # horn buttons
pearl = k.mat("pearl", (0.70, 0.68, 0.62), rough=0.2, surf="gloss")
dial = k.mat("dial", (0.85, 0.82, 0.72), rough=0.1, surf="glass")              # the watch glass

# The ID pass (hwm.Kit.bake_ids, assets/MAPS.md): the woollens are tweed, with the repeat (metres)
# of the herringbone the WebGPU client lays over them; the rest go by their surface kind.
for m_, per in ((wool, 0.007), (tweed, 0.007), (satin, 0.007), (trouser, 0.0055)):
    m_["hwm_class"] = "tweed"
    m_["hwm_detail"] = per


def translucency(co):
    """Thin skin the low sun shows through from behind: the ears, the nostrils, the fingers."""
    co = np.asarray(co, dtype=np.float64)
    t = np.zeros(len(co))
    for s in (1, -1):
        t = np.maximum(t, G3(co, hs((s * 0.088, 0.024, 1.648)), (0.012 * HEAD_S, 0.026 * HEAD_S, 0.034 * HEAD_S)))
        t = np.maximum(t, 0.5 * G3(co, (s * SH_X, 0.0, 0.68), (0.03, 0.045, 0.06)))
    t = np.maximum(t, 0.45 * G3(co, hs((0.0, -0.104, 1.610)), (0.016, 0.012, 0.010)))
    return t


k.translucency = translucency

# ------------------------------------------------------------------------------------------------
# building blocks
# ------------------------------------------------------------------------------------------------


def ell(bm, c, r, rot=(0, 0, 0), sub=3):
    m = Matrix.Translation(Vector(c)) @ Euler(rot, "XYZ").to_matrix().to_4x4() @ Matrix.Diagonal((r[0], r[1], r[2], 1.0))
    bmesh.ops.create_icosphere(bm, subdivisions=sub, radius=1.0, matrix=m)


def capsule(bm, p0, p1, r0, r1=None, flat=None):
    """Tapered capsule from p0 to p1. `flat` = (sx, sy) squashes it in world x and y."""
    r1 = r0 if r1 is None else r1
    p0, p1 = Vector(p0), Vector(p1)
    d = p1 - p0
    q = d.to_track_quat("Z", "Y").to_matrix().to_4x4()
    sq = Matrix.Diagonal((flat[0], flat[1], 1.0, 1.0)) if flat else Matrix.Identity(4)
    for p, r in ((p0, r0), (p1, r1)):
        bmesh.ops.create_icosphere(bm, subdivisions=2, radius=r, matrix=Matrix.Translation(p) @ sq)
    mid = (p0 + p1) / 2
    bmesh.ops.create_cone(bm, cap_ends=True, segments=14, radius1=r0, radius2=r1, depth=d.length, matrix=Matrix.Translation(mid) @ sq @ q)


def blob(name, build, mat, voxel=0.003, smooth=5, tris=1500, post=None):
    """Fuses whatever `build(bm)` adds into one smooth skin (`build` may be a list of stages
    (fn, voxel, smooth): big masses melted together first, sharper features added after). `post(co, no)` may then move the
    vertices (numpy arrays, in place). Returns (object, BVH of the full-detail surface)."""
    stages = build if isinstance(build, (list, tuple)) else [(build, voxel, smooth)]
    out = None
    for fn, vx, sm_n in stages:
        bm = bmesh.new()
        if out is not None:
            bm.from_mesh(out)
            bpy.data.meshes.remove(out)
        fn(bm)
        me = bpy.data.meshes.new(name + "_src")
        bm.to_mesh(me)
        bm.free()
        ob = bpy.data.objects.new(name + "_src", me)
        scene.collection.objects.link(ob)
        md = ob.modifiers.new("remesh", "REMESH")
        md.mode = "VOXEL"
        md.voxel_size = vx
        md.adaptivity = 0.0
        if sm_n:
            sm = ob.modifiers.new("smooth", "SMOOTH")
            sm.factor = 0.5
            sm.iterations = sm_n
        dg = bpy.context.evaluated_depsgraph_get()
        dg.update()
        out = bpy.data.meshes.new_from_object(ob.evaluated_get(dg), depsgraph=dg)
        bpy.data.objects.remove(ob)
        bpy.data.meshes.remove(me)
    n = len(out.vertices)
    if post is not None:
        co = np.zeros(n * 3, dtype=np.float32)
        out.vertices.foreach_get("co", co)
        co = co.reshape(n, 3)
        no = np.zeros(n * 3, dtype=np.float32)
        out.vertices.foreach_get("normal", no)
        post(co, no.reshape(n, 3))
        out.vertices.foreach_set("co", co.reshape(-1))
        out.update()
    bvh = BVHTree.FromPolygons([v.co.copy() for v in out.vertices], [tuple(p.vertices) for p in out.polygons])
    out.materials.append(mat)
    for p in out.polygons:
        p.use_smooth = True
    res = bpy.data.objects.new(name, out)
    scene.collection.objects.link(res)
    have = sum(len(p.vertices) - 2 for p in out.polygons)
    if have > tris:
        dm = res.modifiers.new("dec", "DECIMATE")
        dm.ratio = tris / have
    k.objs.append((res, k.part))
    return res, bvh


def G3(co, c, r):
    """Gaussian falloff round point c with radii r, per vertex."""
    d = (co - np.array(c, dtype=np.float32)) / np.array(r, dtype=np.float32)
    return np.exp(-np.sum(d * d, axis=1))


def push(co, c, r, vec):
    co += G3(co, c, r)[:, None] * np.array(vec, dtype=np.float32)[None, :]


class Curve:
    """Smooth interpolation of rows keyed by their first column."""

    def __init__(self, keys):
        self.k = np.array(sorted(keys), dtype=float)
        self.z = self.k[:, 0]
        v = self.k[:, 1:]
        d = (v[1:] - v[:-1]) / (self.z[1:] - self.z[:-1])[:, None]
        m = np.zeros_like(v)
        m[0], m[-1] = d[0], d[-1]
        for i in range(1, len(v) - 1):
            a, b = d[i - 1], d[i]
            ok = a * b > 0
            m[i] = np.where(ok, 2 * a * b / np.where(ok, a + b, 1.0), 0.0)   # no overshoot
        self.m = m

    def __call__(self, z):
        z = min(max(z, self.z[0]), self.z[-1])
        i = int(min(max(np.searchsorted(self.z, z, "right") - 1, 0), len(self.z) - 2))
        h = self.z[i + 1] - self.z[i]
        t = (z - self.z[i]) / h
        p0, p1 = self.k[i, 1:], self.k[i + 1, 1:]
        return (2 * t**3 - 3 * t**2 + 1) * p0 + (t**3 - 2 * t**2 + t) * h * self.m[i] + (-2 * t**3 + 3 * t**2) * p1 + (t**3 - t**2) * h * self.m[i + 1]


def sgn(v):
    return -1.0 if v < 0 else 1.0


def fpt(cur, z, a, off=0.0, p=2.0, cx=0.0, cy=0.0):
    """Point on a lofted form: rows of `cur` are (z, half width, front depth, back depth, y centre).
    Angle 0 is the front (-y), pi/2 his left (+x)."""
    w, f, b, yc = cur(z)[:4]
    sa, ca = math.sin(a), math.cos(a)
    e = 2.0 / p
    x = (w + off) * sgn(sa) * abs(sa) ** e
    d = ((f if ca > 0 else b) + off) * sgn(ca) * abs(ca) ** e
    return Vector((cx + x, cy + yc - d, z))


def form(name, cur, mat, z0, z1, nz=12, nseg=24, off=0.0, p=2.0, cx=0.0, wr=None, caps=(True, True), keep=None, zs=None):
    """Lofts a closed tube through the cross-sections of `cur` between z0 and z1. `wr(a, z)` adds
    wrinkles (an extra offset); `keep(a, z)` can leave faces out."""
    bm = bmesh.new()
    zs = zs or [z0 + (z1 - z0) * i / nz for i in range(nz + 1)]
    rings = []
    for z in zs:
        ring = []
        for j in range(nseg):
            a = j / nseg * 2 * PI
            ring.append(bm.verts.new(fpt(cur, z, a, off + (wr(a, z) if wr else 0.0), p, cx)))
        rings.append(ring)
    for i in range(len(zs) - 1):
        for j in range(nseg):
            if keep and not keep((j + 0.5) / nseg * 2 * PI, (zs[i] + zs[i + 1]) / 2):
                continue
            bm.faces.new((rings[i][j], rings[i][(j + 1) % nseg], rings[i + 1][(j + 1) % nseg], rings[i + 1][j]))
    for ring, on, flip in ((rings[0], caps[0], True), (rings[-1], caps[1], False)):
        if on:
            c = bm.verts.new(sum((v.co for v in ring), Vector()) / nseg)
            for j in range(nseg):
                a, b = ring[j], ring[(j + 1) % nseg]
                bm.faces.new((c, b, a) if flip else (c, a, b))
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    orient(bm, Vector((cx, 0, (zs[0] + zs[-1]) / 2)))
    ob = k._add(name, bm, mat)
    return ob


def orient(bm, centre):
    """Makes an open surface face away from `centre`."""
    s = 0.0
    for f in bm.faces:
        s += f.normal.dot(f.calc_center_median() - centre) * f.calc_area()
    if s < 0:
        bmesh.ops.reverse_faces(bm, faces=list(bm.faces))


def surface(name, fn, ns, nt, mat, centre, rim=None):
    """Grid surface from fn(s, t, inset) -> point, s and t in 0..1. With `rim`, the border is
    turned in by that much so the piece has a visible edge thickness."""
    bm = bmesh.new()
    si = list(range(ns + 1))
    ti = list(range(nt + 1))
    if rim:
        si = [-1] + si + [ns + 1]
        ti = [-1] + ti + [nt + 1]
    grid = []
    for i in ti:
        row = []
        for j in si:
            edge = i < 0 or i > nt or j < 0 or j > ns
            row.append(bm.verts.new(fn(min(max(j, 0), ns) / ns, min(max(i, 0), nt) / nt, rim if edge else 0.0)))
        grid.append(row)
    for i in range(len(ti) - 1):
        for j in range(len(si) - 1):
            try:
                bm.faces.new((grid[i][j], grid[i][j + 1], grid[i + 1][j + 1], grid[i + 1][j]))
            except ValueError:
                pass
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    orient(bm, Vector(centre))
    return k._add(name, bm, mat)


def lerp(a, b, t):
    return a + (b - a) * t


def ss(t):
    t = min(max(t, 0.0), 1.0)
    return t * t * (3 - 2 * t)


def bump(v, mid, w):
    return math.exp(-((v - mid) / w) ** 2)


def wrap(a):
    return (a + PI) % (2 * PI) - PI


# ------------------------------------------------------------------------------------------------
# head
# ------------------------------------------------------------------------------------------------


# The head is the townspeople's sculpt (person_kit.head_mass, head_detail, head_post) with Ladjo's
# own proportions (person_kit.HEADS["ladjo"]).
import person_kit as pk
importlib.reload(pk)
HEAD = dict(pk.HEAD_DEFAULT)
HEAD.update(pk.HEADS["ladjo"])


def head_mass(bm):
    pk.head_mass(bm, HEAD)


def head_detail(bm):
    pk.head_detail(bm, HEAD)


def head_post(co, no):
    pk.head_post(co, no, HEAD)


def eye(s):
    c = Vector((s * EYE_X, EYE_Y, EYE_Z))
    t = "l" if s > 0 else "r"
    # the ball turns on its own bone; each lid's edge follows a bone that turns about the middle
    # of the eye (hwm.HumanSkeleton)
    k.set_part("eye_" + t, c)
    k.lathe("eyeball", [(0.0, -EYE_R), (EYE_R * 0.5, -EYE_R * 0.866), (EYE_R * 0.866, -EYE_R * 0.5), (EYE_R, 0), (EYE_R * 0.866, EYE_R * 0.5), (EYE_R * 0.5, EYE_R * 0.866), (0.0, EYE_R)],
            c, eye_mat("eye_l" if s > 0 else "eye_r", s * EYE_X), rot=(PI / 2, 0, 0), segs=14)
    R = EYE_R + 0.0014
    LON = 1.22

    def sph(lon, lat, r):
        return c + Vector((r * math.sin(lon) * math.cos(lat), -r * math.cos(lon) * math.cos(lat), r * math.sin(lat)))

    def edge_up(u):
        # a relaxed, slightly hooded lid; the inner corner sits a touch lower
        return 0.35 * math.cos(u * PI / 2) ** 0.7 - 0.05 + 0.05 * u * s

    def edge_lo(u):
        return -0.335 * math.cos(u * PI / 2) ** 0.8 - 0.05 + 0.05 * u * s

    def upper(a, b, inset):
        u = a * 2 - 1
        e = edge_up(u)
        return sph(u * LON, lerp(e, 1.30, b), R - inset)

    def lower(a, b, inset):
        u = a * 2 - 1
        e = edge_lo(u)
        return sph(u * LON, lerp(e, -1.15, b), R - inset)

    def lashes(a, b, inset):
        u = a * 2 - 1
        e = edge_up(u)
        return sph(u * LON, e + 0.075 * b - 0.02, R + 0.0005 + 0.0006 * (1 - b))

    k.set_part("lidu_" + t, c)
    surface("lid_u", upper, 10, 5, skin, c, rim=0.0014)
    surface("lash", lashes, 10, 1, lash, c)
    k.set_part("lidd_" + t, c)
    surface("lid_l", lower, 10, 3, skin, c, rim=0.0014)
    k.set_part("head", NECK)


CUTTERS = []


def mouth(head):
    """Parts the lips (as person_kit.Head.mouth): a slit along the line of the mouth opening into a
    cavity behind the lips, with teeth in it; below the cut the face follows the jaw."""
    zm, cx = hwm.HumanSkeleton.MOUTH_Z, hwm.HumanSkeleton.CORNER[0]
    secs = [(-0.125, cx, 0.0007, 0.0007), (-0.0905, cx, 0.0007, 0.0007), (-0.0860, cx - 0.0010, 0.0035, 0.0040), (-0.0800, cx - 0.0020, 0.0080, 0.0095),
            (-0.0680, cx - 0.0035, 0.0090, 0.0110), (-0.0540, cx - 0.0080, 0.0060, 0.0075)]
    bm = bmesh.new()
    N = 9
    rings = []
    for y, a, up, dn in secs:
        ring = []
        for i in range(2 * N):
            if i < N:
                x = -a + 2 * a * i / N
                z = up * math.sqrt(max(0.0, 1 - (x / a) ** 2))
            else:
                x = a - 2 * a * (i - N) / N
                z = -dn * math.sqrt(max(0.0, 1 - (x / a) ** 2))
            ring.append(bm.verts.new((x, y, zm + z)))
        rings.append(ring)
    for r0, r1 in zip(rings, rings[1:]):
        for i in range(2 * N):
            bm.faces.new((r0[i], r0[(i + 1) % (2 * N)], r1[(i + 1) % (2 * N)], r1[i]))
    bm.faces.new(rings[0])
    bm.faces.new(list(reversed(rings[-1])))
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    me = bpy.data.meshes.new("mouth_cut")
    bm.to_mesh(me)
    bm.free()
    cut = bpy.data.objects.new("mouth_cut", me)
    scene.collection.objects.link(cut)
    cut.hide_render = True
    cut.display_type = "WIRE"
    CUTTERS.append(cut)
    md = head.modifiers.new("mouth", "BOOLEAN")
    md.operation = "DIFFERENCE"
    md.object = cut
    md.solver = "EXACT"
    tooth = k.mat_paint("teeth", (0.62, 0.58, 0.47), [], rough=0.3, mottle=0.03, mottle_scale=300.0, surf="gloss")
    ty = -0.0842

    def arch(z0, z1, r):
        def f(a, b, inset):
            th = (a * 2 - 1) * 1.15
            return Vector((r * math.sin(th), ty + 0.016 * (1 - math.cos(th)) + inset * 2.0, lerp(z0, z1, b)))
        return f
    k.set_part("head", NECK)
    surface("teeth_u", arch(zm + 0.0004, zm + 0.0085, 0.0195), 8, 1, tooth, (0, -0.05, zm), rim=0.0012)
    k.set_part("jaw", hwm.HumanSkeleton.JAW)
    surface("teeth_d", arch(zm - 0.0075, zm - 0.0012, 0.0180), 8, 1, tooth, (0, -0.05, zm), rim=0.0012)
    k.set_part("head", NECK)


def peak_at(top):
    """The peak, a surface over (a, b) in 0..1: across (a) and out from the band (b). Short,
    stiff, curved across; its back edge is sewn under the front of the crown."""
    def f(a, b, inset):
        u = a * 2 - 1
        x = 0.074 * u * (1 - 0.25 * b * b)
        y = -0.080 - b * 0.085 * math.sqrt(max(1 - 0.75 * u * u, 0.0)) - 0.020 * (1 - u * u)
        z = 1.7155 - 0.022 * b - 0.013 * u * u + (0.0 if top else -0.0045)
        return Vector((x, y, z))
    return f


def peak_top_z(x, y):
    """Height of the top of the peak over (x, y), or None off it (found by two steps of Newton
    on the peak's own parameters)."""
    f = peak_at(True)
    a, b = 0.5 + x / 0.15, 0.5
    for _ in range(6):
        p = f(a, b, 0)
        da, db = (f(a + 1e-3, b, 0) - p) / 1e-3, (f(a, b + 1e-3, 0) - p) / 1e-3
        det = da.x * db.y - da.y * db.x
        if abs(det) < 1e-9:
            return None
        ex, ey = x - p.x, y - p.y
        a += (ex * db.y - ey * db.x) / det
        b += (da.x * ey - da.y * ex) / det
    if not (-0.02 <= a <= 1.02 and -0.05 <= b <= 1.05):
        return None
    return f(min(max(a, 0.0), 1.0), min(max(b, 0.0), 1.0), 0).z


def cap():
    # crown: one flat piece of tweed. Its rim overhangs the head a little all round; the top is
    # nearly flat, fullest at the back, and runs forward and down to the peak, where the rim is
    # drawn down onto the peak's top (sewn to it: no daylight between them from the side); the
    # underside tucks in to a band line low on the back of the head.
    bm = bmesh.new()
    nth, nup, ndn = 32, 6, 3
    rings = []
    for i in range(-ndn, nup + 1):
        ring = []
        for j in range(nth):
            th = j / nth * 2 * PI
            sx, cy = math.sin(th), -math.cos(th)          # th = 0 is the front
            rim = Vector((0.095 * sx, -0.012 + 0.130 * cy, 1.721 + 0.050 * 0.130 * cy))
            sew = peak_top_z(rim.x, rim.y)
            if sew is not None:
                rim.z = min(rim.z, sew + 0.0012)
            if i >= 0:
                f = i / nup
                # flat on top: the side rises steeply off the rim, then the top is nearly level
                r = math.cos(f * PI / 2) ** 0.55
                h = 0.030 + 0.008 * ss((cy + 0.2) / 0.9)
                top = 1.768 - 0.004 * max(-cy, 0.0)
                p = Vector((rim.x * r, -0.012 + (rim.y + 0.012) * r + 0.008 * (1 - r), lerp(rim.z, max(rim.z + h, top - 0.010), math.sin(f * PI / 2)) * r + top * (1 - r)))
            else:
                f = -i / ndn
                band = Vector((0.0795 * sx, 0.014 + 0.101 * cy, 1.702 - 0.010 * max(cy, 0) + 0.010 * max(-cy, 0)))
                p = rim.lerp(band, f)
                sew_b = peak_top_z(p.x, p.y)
                if sew_b is not None:
                    p.z = min(p.z, sew_b + 0.0006)
                else:
                    p.z -= 0.006 * math.sin(f * PI)
            ring.append(bm.verts.new(p))
        rings.append(ring)
    for i in range(len(rings) - 1):
        for j in range(nth):
            bm.faces.new((rings[i][j], rings[i][(j + 1) % nth], rings[i + 1][(j + 1) % nth], rings[i + 1][j]))
    bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=1e-5)
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    orient(bm, Vector((0, 0, 1.72)))
    k._add("cap_crown", bm, tweed)

    for top in (True, False):
        bm = bmesh.new()
        ns, nt = 12, 5
        f = peak_at(top)
        g = [[bm.verts.new(f(j / ns, i / nt, 0)) for j in range(ns + 1)] for i in range(nt + 1)]
        for i in range(nt):
            for j in range(ns):
                q = (g[i][j], g[i][j + 1], g[i + 1][j + 1], g[i + 1][j])
                bm.faces.new(q[::-1] if top else q)
        k._add("cap_peak", bm, tweed)
    ft, fb = peak_at(True), peak_at(False)
    pts = [(0.0, i / 5) for i in range(5)] + [(j / 12, 1.0) for j in range(13)] + [(1.0, 1 - i / 5) for i in range(1, 6)]
    bm = bmesh.new()
    a = [bm.verts.new(ft(u, v, 0)) for u, v in pts]
    b = [bm.verts.new(fb(u, v, 0)) for u, v in pts]
    for i in range(len(pts) - 1):
        bm.faces.new((a[i], a[i + 1], b[i + 1], b[i]))
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    orient(bm, Vector((0, -0.08, 1.71)))
    k._add("cap_edge", bm, tweed)
    k.lathe("cap_button", [(0.0, 0.005), (0.006, 0.0035), (0.008, 0.0), (0.0, 0.0)], (0, -0.004, 1.7635), tweed, segs=10)


if want("head"):
    k.set_part("head", NECK)
    n_before = len(k.objs)
    head_ob, _ = blob("head", [(head_mass, 0.003, HEAD["smooth"]), (head_detail, 0.002, 5)], skin, tris=4600, post=head_post)
    k.face(head_ob)
    mouth(head_ob)
    for s in (1, -1):
        eye(s)
    cap()
    # his hair under the cap: short back and sides and sideburns, as locks over a close layer
    # (person_kit.style, which works in the kit it is given)
    import person_kit as pk
    importlib.reload(pk)
    pk.k, pk.scene, pk.HEAD = k, scene, head_ob
    pk.style("under", pk.paint("hair", HAIRC, streak=0.3, mottle=0.12, mottle_scale=60.0, rough=0.5), hat="flat_cap", count=44, length=0.018)
    pk.HEAD = None
    # gold hoop in his left ear
    k.lathe("hoop", [(0.0062 + 0.0011 * math.cos(t), 0.0011 * math.sin(t)) for t in [i / 6 * 2 * PI for i in range(6)]], (0.0752, 0.020, 1.6150), gold, rot=(PI / 2, 0, 0.5), segs=14, closed=True)
    grow = Matrix.Translation(Vector(NECK)) @ Matrix.Scale(HEAD_S, 4) @ Matrix.Translation(-Vector(NECK))
    for ob, _ in k.objs[n_before:]:
        own = Matrix.Translation(ob.location) @ ob.rotation_euler.to_matrix().to_4x4()
        ob.data.transform(grow @ own)
        ob.data.update()
        ob.update_tag()
        ob.location = (0, 0, 0)
        ob.rotation_euler = (0, 0, 0)
    for ob in CUTTERS:
        ob.data.transform(grow)
        ob.data.update()
        ob.update_tag()

# ------------------------------------------------------------------------------------------------
# torso
# ------------------------------------------------------------------------------------------------
#               z      w      front  back   yc
TORSO = Curve([
    (0.765, 0.090, 0.060, 0.070, 0.000),
    (0.80, 0.166, 0.092, 0.112, 0.002),
    (0.86, 0.186, 0.103, 0.128, 0.004),
    (0.92, 0.184, 0.111, 0.126, 0.004),
    (0.99, 0.171, 0.122, 0.110, 0.000),
    (1.06, 0.169, 0.127, 0.106, -0.002),
    (1.14, 0.173, 0.126, 0.108, -0.004),
    (1.24, 0.187, 0.128, 0.116, -0.006),
    (1.33, 0.195, 0.123, 0.122, -0.004),
    (1.40, 0.187, 0.101, 0.114, 0.000),
    (1.44, 0.156, 0.083, 0.098, 0.004),
    (1.47, 0.112, 0.070, 0.080, 0.008),
    (1.50, 0.072, 0.062, 0.068, 0.011),
])
NECKC = Curve([(1.44, 0.062, 0.057, 0.063, 0.020), (1.50, 0.060, 0.056, 0.061, 0.016), (1.565, 0.058, 0.055, 0.059, 0.011)])
TP = 2.35   # squareness of the torso section
ZTOP = 1.462
ZHEM = 0.992


def T(z, a, off=0.0):
    return fpt(TORSO, z, a, off, TP)


def a_front(z):
    if z < 1.19:
        return 0.0
    return lerp(0.0, 1.02, ((z - 1.19) / (ZTOP - 1.19)) ** 1.12)


def a_arm(z, back=False):
    if z < 1.265 or z > 1.43:
        return PI / 2
    u = (z - 1.265) / (1.43 - 1.265)
    return PI / 2 + (0.50 if back else -0.60) * math.sin(PI * u) ** 0.8


def torso_wr(a, z):
    # soft folds where the shirt is tucked and the cloth pulls across the chest
    return 0.0018 * math.sin(z * 55 + 2.0 * math.sin(a * 3)) * bump(z, 1.02, 0.07) + 0.0012 * math.sin(a * 9 + z * 20) * bump(z, 1.38, 0.06)


if want("torso"):
    k.set_part("body")
    # trousers over the hips, shirt above; the shirt is left out where the waistcoat hides it
    form("pelvis", TORSO, trouser, 0.765, 0.995, nz=8, nseg=28, off=0.002, p=TP,
         wr=lambda a, z: 0.003 * bump(wrap(a), 0, 0.05) * ss((0.95 - z) / 0.1) * 0)

    def shirt_keep(a, z):
        aa = abs(wrap(a))
        return not (1.03 < z < 1.25 and aa > max(0.14, a_front(z) + 0.10))
    form("shirt", TORSO, shirt, 0.975, 1.50, nz=26, nseg=32, p=TP, wr=torso_wr, caps=(False, True), keep=shirt_keep)

    # waistcoat: two fronts and a satin back, each with a turned edge
    def front(s):
        def f(a, b, inset):
            hem = ZHEM - 0.042 * bump(a, 0.17, 0.13) + 0.012 * bump(a, 0.0, 0.05)
            z = lerp(hem, ZTOP, b)
            af = a_front(z) - (0.02 if s > 0 else 0.0)
            ang = lerp(af, a_arm(z), a)
            return T(z, s * ang, 0.0075 + 0.003 * ss((1.05 - z) / 0.06) - inset * (1 - 0.4 * ss((1.05 - z) / 0.06)) + (0.0008 if s > 0 else 0.0) + 0.0015 * math.sin(z * 60 + a * 5) * bump(z, 1.05, 0.06))
        return f
    for s in (1, -1):
        surface("wc_front", front(s), 12, 22, wool, (0, 0, 1.2), rim=0.006)

    def back(a, b, inset):
        z = lerp(ZHEM + 0.004, ZTOP, b)
        a0 = a_arm(z, True)
        ang = lerp(a0, 2 * PI - a0, a)
        return T(z, ang, 0.0072 + 0.003 * ss((1.05 - z) / 0.06) - inset * (1 - 0.4 * ss((1.05 - z) / 0.06)) + 0.0015 * math.sin(z * 50 + a * 9) * bump(z, 1.08, 0.07))
    surface("wc_back", back, 18, 22, wool, (0, 0, 1.2), rim=0.006)       # a tweed back, as the fronts

    def strap(a, b, inset):
        return T(lerp(1.052, 1.076, b), lerp(PI - 0.62, PI + 0.62, a), 0.010 - inset)
    surface("wc_strap", strap, 8, 1, wool, (0, 0, 1.06), rim=0.003)
    p = T(1.064, PI, 0.012)
    k.box("wc_strap_buckle", (0.022, 0.004, 0.03), p, brass, bevel=0.001)

    # buttons, welt pockets, watch chain
    BUTTONS = [1.012, 1.057, 1.102, 1.147, 1.188]
    for z in BUTTONS:
        k.lathe("wc_button", [(0.0, 0.0032), (0.0055, 0.0028), (0.0075, 0.0008), (0.0075, 0.0)], T(z, -0.035, 0.0085), button_m, rot=(PI / 2, 0, 0), segs=10)

    def welt(z, a0, a1, tilt, s):
        def f(a, b, inset):
            ang = lerp(a0, a1, a)
            return T(z + tilt * a + lerp(-0.007, 0.007, b), s * ang, 0.0105 - inset)
        surface("wc_welt", f, 5, 1, wool, (0, 0, z), rim=0.003)
    for s in (1, -1):
        welt(1.082, 0.42, 1.05, 0.008, s)
    welt(1.285, 0.42, 0.86, 0.008, 1)
    # watch chain: from the bar through the third buttonhole, in a loop to the watch in his left
    # pocket, thick enough to hold together at a distance; a fob hangs from the bar on a short drop
    chain = []
    for i in range(19):
        t = i / 18
        chain.append(T(lerp(BUTTONS[2], 1.088, t) - 0.036 * math.sin(PI * t), lerp(-0.03, 0.60, t), 0.0135))
    k.tube("watch_chain", chain, 0.0026, gold, segs=6)
    k.box("chain_bar", (0.016, 0.004, 0.004), T(BUTTONS[2] + 0.004, -0.03, 0.0135), gold)
    drop = [T(BUTTONS[2] + 0.002 - 0.012 * t, -0.03 - 0.06 * t, 0.0135 + 0.001 * t) for t in (0.0, 0.25, 0.5, 0.75, 1.0)]
    k.tube("fob_chain", drop, 0.0020, gold, segs=5)
    fp = T(BUTTONS[2] - 0.024, -0.105, 0.0150)
    k.lathe("fob", [(0.0, 0.0022), (0.0085, 0.0018), (0.0105, 0.0), (0.0085, -0.0018), (0.0, -0.0022)], tuple(fp), gold, rot=(PI / 2, 0, 0.10), segs=16)

    # belt and buckle under the waistcoat points
    BELT = Curve([(0.95, 0.172, 0.121, 0.112, 0.001), (1.0, 0.171, 0.123, 0.110, 0.0)])
    form("belt", BELT, belt_m, 0.957, 0.990, nz=1, nseg=28, off=0.0052, p=TP, caps=(False, False))
    by = T(0.9735, 0, 0.0)
    k.box("buckle", (0.046, 0.006, 0.040), (0, by.y - 0.010, 0.9735), brass, bevel=0.002)
    k.box("buckle_in", (0.030, 0.006, 0.024), (0, by.y - 0.0115, 0.9735), belt_m)
    k.box("buckle_pin", (0.004, 0.004, 0.030), (0.002, by.y - 0.0135, 0.9735), brass, rot=(0, 1.2, 0))

    # shirt collar: a grandad band, standing round the neck and open a finger's width at the
    # front, with one button on the band; the neckerchief is tied over it
    def collar(a, b, inset):
        ang = lerp(0.17, 2 * PI - 0.17, a)
        z = lerp(1.452, 1.488 - 0.004 * (1 - abs(math.cos(ang))), b)
        pnt = fpt(NECKC, z, ang, 0.0042 + 0.0016 * (1 - b))
        if inset:
            pnt = pnt + (Vector((0, 0.012, pnt.z)) - pnt).normalized() * inset
        return pnt
    surface("collar", collar, 28, 3, shirt, (0, 0.012, 1.47), rim=0.0028)
    bp = fpt(NECKC, 1.466, -0.30, 0.0075)
    k.lathe("collar_button", [(0.0, 0.0022), (0.0040, 0.0018), (0.0052, 0.0005), (0.0052, 0.0)], tuple(bp), pearl, rot=(PI / 2 + 0.1, 0, -0.30), segs=10)

    # neckerchief: a band round the neck inside the collar, knotted at the throat, two tails
    KER = Curve([(1.47, 0.063, 0.060, 0.064, 0.018), (1.53, 0.061, 0.058, 0.062, 0.014)])
    form("kerchief_band", KER, kerchief, 1.488, 1.522, nz=4, nseg=20, off=0.0070, caps=(False, False),
         wr=lambda a, z: 0.004 * math.sin((z - 1.484) / 0.036 * PI) + 0.0018 * math.sin(a * 5 + z * 170) + 0.001 * math.sin(a * 11))

    def knot(bm):
        # a bulky square knot: the wrap, and the two loops either side of it
        ell(bm, (0, -0.064, 1.484), (0.025, 0.017, 0.019), (0.2, 0, 0.1))
        ell(bm, (0.006, -0.072, 1.479), (0.016, 0.013, 0.020), (0.3, 0.5, 0))
        ell(bm, (-0.012, -0.068, 1.487), (0.013, 0.012, 0.014), (0.1, -0.4, 0))
        for s, ln in ((1, 0.47), (-1, 0.39)):
            pts = [Vector((s * 0.004, -0.070, 1.474)), Vector((s * 0.026, -0.088, 1.445)), Vector((s * 0.050, -0.1045, 1.412)), Vector((s * 0.068, -0.1195, 1.370))]
            pts = [pts[0].lerp(q, ln) for q in pts]
            n = 14
            for j in range(n + 1):
                t = j / n
                f = t * (len(pts) - 1)
                i = min(int(f), len(pts) - 2)
                c = pts[i].lerp(pts[i + 1], f - i)
                d = pts[i + 1] - pts[i]
                # widens down its length, then cut to a point
                w = (0.011 + 0.026 * t) * (1.0 if t < 0.75 else max(0.15, (1 - t) / 0.25))
                ell(bm, c + Vector((0, -0.0015 * math.sin(t * 9 + s), 0)), (max(w, 0.004), 0.0042, 0.011), (-math.atan2(-d.y, -d.z), 0, s * -0.42), sub=2)
    blob("kerchief", knot, kerchief, voxel=0.0018, smooth=2, tris=1200)

# ------------------------------------------------------------------------------------------------
# legs
# ------------------------------------------------------------------------------------------------


def crease(a):
    return 0.0035 * (bump(wrap(a), 0, 0.09) + 0.7 * bump(wrap(a - PI), 0, 0.09))


def leg(s, tag):
    cx = s * HIP_X
    # one trouser leg: a domed top that turns inside the seat, down over the knee to a break over
    # the boot (named for the shin: it is weighted along its length, hip to knee to hem)
    LEG = Curve([(z + HIP_Z, w, f, b, 0.0) for z, w, f, b in [
        (0.095, 0.030, 0.035, 0.035), (0.07, 0.066, 0.074, 0.076), (0.03, 0.084, 0.096, 0.102), (-0.02, 0.087, 0.101, 0.106), (-0.12, 0.086, 0.097, 0.098),
        (-0.24, 0.079, 0.086, 0.084), (-0.34, 0.071, 0.076, 0.074)]] + [(z + KNEE_Z, w, f, b, yc) for z, w, f, b, yc in [
        (0.0, 0.0658, 0.0698, 0.0698, 0), (-0.06, 0.064, 0.066, 0.072, 0.002), (-0.16, 0.062, 0.063, 0.072, 0.004),
        (-0.25, 0.061, 0.063, 0.070, 0.004), (-0.30, 0.062, 0.068, 0.073, 0.004), (-0.322, 0.063, 0.074, 0.075, 0.004)]])
    SHN = LEG
    k.set_part("shin_" + tag, (cx, 0, KNEE_Z))

    def leg_wr(a, z):
        if z > KNEE_Z:
            return crease(a) * ss((HIP_Z - 0.06 - z) / 0.1) * ss((z - (KNEE_Z - 0.03)) / 0.04) \
                + 0.0028 * math.sin(z * 70 + 2.5 * math.sin(a + s)) * bump(z, KNEE_Z + 0.07, 0.06) * (0.4 + 0.6 * abs(math.sin(a))) \
                + 0.0025 * math.sin(z * 45 + a * 2) * bump(z, HIP_Z - 0.04, 0.05)
        return crease(a) * ss((KNEE_Z - 0.02 - z) / 0.05) \
            + 0.0045 * math.sin(z * 150 + 1.5 * math.sin(a * 2 + s)) * ss((0.20 - z) / 0.08) * (0.35 + 0.65 * max(math.cos(a), 0.0))
    form("leg", LEG, trouser, HIP_Z + 0.095, KNEE_Z - 0.322, nseg=22, cx=cx, caps=(True, False), wr=leg_wr,
         zs=[HIP_Z + z for z in (0.095, 0.07, 0.03, -0.02, -0.06, -0.10, -0.14, -0.19, -0.24, -0.29, -0.33)]
         + [KNEE_Z + z for z in (0.07, 0.045, 0.02, 0.0, -0.02, -0.045, -0.07, -0.10, -0.14, -0.19, -0.225, -0.25, -0.27, -0.285, -0.30, -0.312, -0.322)])
    # hem turn-in so the leg is not an open pipe from below
    form("hem", SHN, trouser, KNEE_Z - 0.322, KNEE_Z - 0.3221, nz=1, nseg=22, cx=cx, caps=(True, False), off=-0.001)

    # sole outline in plan: toe at th = 0, heel at pi
    def outline(grow, n=28):
        pts = []
        for i in range(n):
            th = i / n * 2 * PI
            y = -0.0575 - 0.1385 * math.cos(th)
            t = (y + 0.196) / 0.277                        # 0 toe .. 1 heel
            w = 0.035 + 0.013 * bump(t, 0.33, 0.24) + 0.002 * bump(t, 0.9, 0.15) - 0.003 * bump(t, 0.63, 0.12)
            sq = sgn(math.sin(th)) * abs(math.sin(th)) ** 0.8          # squarer toe and heel
            pts.append(Vector((cx + (w + grow) * sq - s * 0.006 * bump(t, 0.2, 0.25), -0.0575 - (0.1385 + grow) * math.cos(th), 0.0)))
        return pts

    # boot upper: each point of the outline rises, rounds over and runs up to the ankle
    NB, NH = 28, 9
    base = outline(-0.0015, NB)
    bm = bmesh.new()
    rings = []
    for j in range(NH + 1):
        f = j / NH
        ring = []
        for i in range(NB):
            th = i / NB * 2 * PI
            toe = max(math.cos(th), 0.0) ** 1.5
            heel = max(-math.cos(th), 0.0)
            p0 = base[i].copy()
            p0.z = 0.0235
            p2 = Vector((cx + 0.041 * math.sin(th), 0.010 - 0.043 * math.cos(th), 0.205))
            p1 = p0.lerp(p2, 0.10 + 0.10 * toe)
            p1.z = 0.105 - 0.030 * toe + 0.015 * heel
            p1 = p1.lerp(Vector((p2.x, p2.y, p1.z)), 0.35 * heel)   # the heel counter leans in to the ankle
            q = (1 - f) ** 2 * p0 + 2 * f * (1 - f) * p1 + f * f * p2
            ring.append(bm.verts.new(q))
        rings.append(ring)
    for j in range(NH):
        for i in range(NB):
            bm.faces.new((rings[j][i], rings[j][(i + 1) % NB], rings[j + 1][(i + 1) % NB], rings[j + 1][i]))
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    orient(bm, Vector((cx, -0.04, 0.08)))
    bvh = BVHTree.FromBMesh(bm)
    k._add("boot", bm, boot_mat(cx))

    def slab(name, pts, z0, z1, mat):
        n = len(pts)
        vs = [(p[0], p[1], z0) for p in pts] + [(p[0], p[1], z1) for p in pts]
        fs = [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)]
        fs.append(tuple(range(n))[::-1])
        fs.append(tuple(range(n, 2 * n)))
        return k.mesh(name, vs, fs, mat)
    slab("welt", outline(0.0035), 0.0105, 0.0235, sole_m)
    slab("heel", [q for q in outline(0.002, 40) if q.y > 0.012], 0.0, 0.011, sole_m)
    slab("forepart", [q for q in outline(0.002, 40) if q.y < -0.050], 0.0, 0.011, sole_m)

    # laces: crossed over the instep, found by dropping rays onto the boot
    d = Vector((0, 0.55, -0.835)).normalized()
    rows = []
    for i in range(5):
        y, z = lerp(-0.040, -0.108, i / 4), lerp(0.125, 0.078, i / 4)
        pair = []
        for side in (-1, 1):
            hit = bvh.ray_cast(Vector((cx + side * 0.0125, y, z)) - d * 0.2, d)
            pair.append((hit[0] if hit[0] is not None else Vector((cx + side * 0.0125, y, z))) - d * 0.002)
        rows.append(pair)
    for i in range(5):
        l, r = rows[i]
        k.tube("lace", [l, (l + r) / 2 - d * 0.0025, r], 0.0022, lace_m, segs=5)
        if i < 4:
            for a, b in ((rows[i][0], rows[i + 1][1]), (rows[i][1], rows[i + 1][0])):
                k.tube("lace", [a, (a + b) / 2 - d * 0.004, b], 0.0018, lace_m, segs=4)


if want("legs"):
    leg(1, "l")
    leg(-1, "r")

# ------------------------------------------------------------------------------------------------
# arms and hands
# ------------------------------------------------------------------------------------------------


def hand_open(bm, W, s):
    """Relaxed open hand hanging from wrist W, palm to the thigh, thumb forward. Local x points
    out of the back of the hand."""
    def tf(c):
        return Vector((W[0] + s * c[0], W[1] + c[1], W[2] + c[2]))
    ell(bm, tf((0, 0, 0.012)), (0.021, 0.030, 0.035))
    ell(bm, tf((0.001, 0.0, -0.048)), (0.0135, 0.041, 0.048))
    ell(bm, tf((-0.008, -0.024, -0.036)), (0.012, 0.017, 0.028))
    ell(bm, tf((-0.006, 0.026, -0.042)), (0.010, 0.012, 0.030))
    for ly, L, r, curl in ((-0.0290, 0.074, 0.0083, 0.85), (-0.0100, 0.084, 0.0085, 1.0), (0.0090, 0.078, 0.0080, 1.15), (0.0265, 0.061, 0.0071, 1.3)):
        p = Vector((0.002, ly, -0.086))
        ang = 0.0
        lean = ly * 3.2 + 0.02
        for seg, (frac, bend) in enumerate(((0.46, 0.20), (0.30, 0.42), (0.24, 0.34))):
            ang += bend * curl
            d = Vector((-math.sin(ang), lean, -math.cos(ang))).normalized()
            q = p + d * L * frac
            capsule(bm, tf(p), tf(q), r * (1 - 0.06 * seg), r * (1 - 0.06 * (seg + 1)))
            p = q
    p = Vector((-0.006, -0.031, -0.024))
    for d, L, r0, r1 in (((-0.30, -0.42, -0.86), 0.034, 0.0120, 0.0100), ((-0.34, -0.22, -0.91), 0.028, 0.0098, 0.0088), ((-0.40, -0.10, -0.91), 0.023, 0.0088, 0.0074)):
        q = p + Vector(d).normalized() * L
        capsule(bm, tf(p), tf(q), r0, r1)
        p = q


def hand_fist(bm, Gp):
    """Right hand closed round a pistol grip that runs back from the palm centre Gp (the barrel
    points down the forearm). +x is towards the body."""
    def tf(c):
        return Vector((Gp[0] + c[0], Gp[1] + c[1], Gp[2] + c[2]))
    capsule(bm, tf((0.0, 0.0, 0.092)), tf((-0.010, 0.012, 0.055)), 0.0325, 0.030, flat=(0.86, 1.08))
    ell(bm, tf((-0.023, 0.020, 0.022)), (0.0135, 0.043, 0.046))
    ell(bm, tf((-0.012, -0.012, 0.036)), (0.016, 0.018, 0.024))
    for i, (y, r) in enumerate(((-0.012, 0.0095), (0.0075, 0.0097), (0.027, 0.0092), (0.0455, 0.0082))):
        sh = 0.002 * i
        pts = [(-0.027, y, -0.004 + sh), (-0.006, y, -0.026 + sh), (0.0195, y, -0.019 + sh), (0.0235, y, 0.002 + sh)]
        for a, b in zip(pts, pts[1:]):
            capsule(bm, tf(a), tf(b), r, r * 0.95)
    for a, b, r in (((-0.016, -0.014, 0.040), (0.008, -0.020, 0.033), 0.0115), ((0.008, -0.020, 0.033), (0.020, -0.026, 0.014), 0.0098)):
        capsule(bm, tf(a), tf(b), r, r * 0.9)


def hand_parts(s, mat, tris=1500):
    """A hand hanging from the wrist, palm to the thigh, thumb forward, loosely open, as separate
    pieces on their own bones (as person_kit.hand_parts): palm (hand_*), index (idx*_*), the other
    three fingers (fng*_*), thumb (thumb_*). The game curls them into a fist round the pistol."""
    t = "l" if s > 0 else "r"
    cx = s * SH_X
    W = (cx, 0, WRIST_Z)
    K = hwm.HumanSkeleton

    def tf(c):
        return Vector((W[0] + s * c[0], W[1] + c[1], W[2] + c[2]))

    def palm(bm):
        ell(bm, tf((0, 0, 0.012)), (0.021, 0.030, 0.035))
        ell(bm, tf((0.001, 0.0, -0.048)), (0.0135, 0.041, 0.048))
        ell(bm, tf((-0.008, -0.024, -0.036)), (0.012, 0.017, 0.028))
        ell(bm, tf((-0.006, 0.026, -0.042)), (0.010, 0.012, 0.030))

    def finger(ly, L, r, curl):
        def f(bm):
            p = Vector((0.002, ly, K.KNUCKLE + 0.016))
            q = Vector((0.002, ly, K.KNUCKLE))
            capsule(bm, tf(p), tf(q), r * 1.02, r)
            p = q
            ang = 0.0
            lean = ly * 2.2 + 0.015
            for seg, (frac, bend) in enumerate(((0.46, 0.14), (0.30, 0.30), (0.24, 0.26))):
                ang += bend * curl
                d = Vector((-math.sin(ang), lean, -math.cos(ang))).normalized()
                q = p + d * L * frac
                capsule(bm, tf(p), tf(q), r * (1 - 0.06 * seg), r * (1 - 0.06 * (seg + 1)))
                p = q
        return f

    def thumb(bm):
        p = Vector(K.THUMB) + Vector((0.004, 0.006, 0.010))
        for d, L, r0, r1 in (((-0.30, -0.42, -0.86), 0.046, 0.0125, 0.0100), ((-0.34, -0.22, -0.91), 0.028, 0.0098, 0.0088), ((-0.40, -0.10, -0.91), 0.023, 0.0088, 0.0074)):
            q = p + Vector(d).normalized() * L
            capsule(bm, tf(p), tf(q), r0, r1)
            p = q
    k.set_part("hand_" + t, (cx, 0, PALM_Z))
    blob("palm_" + t, palm, mat, voxel=0.0014, smooth=2, tris=int(tris * 0.36))
    fingers = ((-0.0290, 0.074, 0.0083, 0.85), (-0.0100, 0.084, 0.0085, 1.0), (0.0090, 0.078, 0.0080, 1.15), (0.0265, 0.061, 0.0071, 1.3))
    for i, (ly, L, r, curl) in enumerate(fingers):
        k.set_part(("idx_" if i == 0 else "fng_") + t, tf((0.002, ly, K.KNUCKLE)))
        blob("finger%d_%s" % (i, t), finger(ly, L, r, curl), mat, voxel=0.0012, smooth=2, tris=int(tris * 0.13))
    k.set_part("thumb_" + t, tf(K.THUMB))
    blob("thumb_" + t, thumb, mat, voxel=0.0012, smooth=2, tris=int(tris * 0.14))
    k.set_part("fore_" + t, (cx, 0, ELBOW_Z))


def arm(s, tag):
    cx = s * SH_X
    # upper arm: shirt sleeve from a rounded shoulder, rolled up to the elbow: a thick roll of two
    # or three turns (its folds a little uneven), the bare forearm below it
    UP = Curve([(z + SH_Z, w, f, b, 0.0) for z, w, f, b in [
        (0.064, 0.022, 0.026, 0.026), (0.050, 0.040, 0.047, 0.047), (0.02, 0.054, 0.062, 0.062), (-0.03, 0.058, 0.067, 0.066), (-0.10, 0.057, 0.064, 0.062),
        (-0.18, 0.054, 0.061, 0.059), (-0.255, 0.053, 0.058, 0.057), (-0.262, 0.059, 0.064, 0.063), (-0.292, 0.0615, 0.0665, 0.0655), (-0.322, 0.060, 0.065, 0.064), (-0.332, 0.051, 0.056, 0.055)]])
    k.set_part("upper_" + tag, (cx, 0, SH_Z))
    form("sleeve", UP, shirt, SH_Z + 0.064, SH_Z - 0.332, nseg=20, cx=cx, caps=(True, True),
         zs=[SH_Z + z for z in (0.064, 0.050, 0.02, -0.03, -0.07, -0.11, -0.15, -0.185, -0.215, -0.240, -0.255, -0.262, -0.272, -0.282, -0.292, -0.302, -0.312, -0.322, -0.332)],
         wr=lambda a, z: 0.0035 * math.sin(z * 95 + 2.2 * math.sin(a * 2 + s)) * bump(z, SH_Z - 0.17, 0.07)
         + 0.002 * math.sin(a * 5 + z * 30) * bump(z, SH_Z - 0.03, 0.06)
         + (0.0026 * math.sin((z - SH_Z) * 230 + 0.8 * math.sin(a * 2 + s)) + 0.0012 * math.sin(a * 3 + s)) * ss((SH_Z - 0.259 - z) / 0.004) * ss((z - (SH_Z - 0.328)) / 0.004))
    # the bare arm: from inside the sleeve, over the elbow, to the wrist
    ARM = Curve([(z + SH_Z, w - 0.005, f - 0.005, b - 0.005, 0.0) for z, w, f, b in [(-0.10, 0.057, 0.064, 0.062), (-0.18, 0.054, 0.061, 0.059), (-0.228, 0.053, 0.058, 0.057)]]
                + [(z + ELBOW_Z, w, f, b, yc) for z, w, f, b, yc in [
                    (0.0, 0.049, 0.053, 0.054, 0), (-0.05, 0.050, 0.057, 0.054, -0.002), (-0.11, 0.047, 0.053, 0.050, -0.002),
                    (-0.18, 0.038, 0.043, 0.042, 0), (-0.235, 0.028, 0.034, 0.033, 0), (-0.272, 0.0245, 0.031, 0.030, 0)]])
    k.set_part("fore_" + tag, (cx, 0, ELBOW_Z))
    form("forearm", ARM, skin, SH_Z - 0.12, ELBOW_Z - 0.272, nseg=16, cx=cx, caps=(False, True),
         zs=[SH_Z - 0.12, SH_Z - 0.18, SH_Z - 0.23] + [ELBOW_Z + z for z in (0.055, 0.03, 0.01, -0.01, -0.03, -0.055, -0.08, -0.11, -0.145, -0.18, -0.21, -0.235, -0.255, -0.272)])
    hand_parts(s, skin)
    if s > 0:
        # wristwatch on a leather strap
        WR = Curve([(0.80, 0.0245, 0.031, 0.030, 0), (0.85, 0.027, 0.033, 0.032, 0)])
        form("watch_strap", WR, belt_m, 0.812, 0.830, nz=1, nseg=14, cx=cx, off=0.0022, caps=(False, False))
        k.cyl("watch", 0.0135, 0.006, (cx + 0.029, 0, 0.821), gold, rot=(0, PI / 2, 0), segs=14)
        k.cyl("watch_face", 0.0108, 0.0066, (cx + 0.029, 0, 0.821), dial, rot=(0, PI / 2, 0), segs=12)


if want("arms"):
    arm(1, "l")
    arm(-1, "r")

# ------------------------------------------------------------------------------------------------
# bake, export, previews
# ------------------------------------------------------------------------------------------------
ALL = (
    ("front", (0.0, -5.2, 1.05), (0, 0, 0.9), 85),
    ("side", (-5.2, 0.0, 1.05), (0, 0, 0.9), 85),
    ("back", (0.0, 5.2, 1.05), (0, 0, 0.9), 85),
    ("3q", (3.2, -4.1, 1.3), (0, 0, 0.9), 85),
    ("head_front", (0.0, -0.95, 1.66), (0, 0, 1.652), 85),
    ("head_3q", (0.58, -0.75, 1.68), (0, 0, 1.652), 85),
    ("head_side", (-0.95, 0.0, 1.66), (0, 0, 1.652), 85),
    ("head_back", (0.35, 0.9, 1.70), (0, 0, 1.64), 85),
    ("torso", (0.35, -2.0, 1.3), (0, 0, 1.2), 85),
    ("torso_back", (-0.35, 2.0, 1.3), (0, 0, 1.2), 85),
    ("hand", (1.0, -0.55, 0.85), (0.196, 0, 0.75), 135),
    ("fist", (-1.0, -0.55, 0.85), (-0.196, 0, 0.76), 135),
    ("boots", (0.55, -0.95, 0.42), (0, -0.03, 0.09), 85),
)
views = tuple(v for v in ALL if not VIEWS or v[0] in VIEWS)
GREY = (0.22, 0.22, 0.23)
if QUICK:
    result = {"previews": k.previews("player_q", None, views, res=(int(ARGS.get("w", 600)), int(ARGS.get("h", 800))), ground=GREY, samples=24, sheet=int(ARGS.get("sheet", 3)))}
else:
    result = k.finish("player", tex=2048, ao_strength=0.8, margin=0.004, bake_margin=16, previews=views, explode_ao=True,
                      density={"head": 2.6, **{p + t: 2.6 for p in ("eye_", "lidu_", "lidd_") for t in "lr"}, "jaw": 1.0, **{p + t: 1.3 for p in ("hand_", "idx_", "fng_", "thumb_") for t in "lr"}, "fore_l": 1.3, "thigh_l": 0.6, "thigh_r": 0.6, "shin_l": 0.75, "shin_r": 0.75, "upper_l": 0.8, "upper_r": 0.8}, sharp=65, res=(int(ARGS.get("w", 600)), int(ARGS.get("h", 800))), ground=GREY, sheet=int(ARGS.get("sheet", 5)),
                      maps_view=[v for v in (("torso", (0.35, -1.5, 1.3), (0, 0, 1.2), 85), ("back", (-0.45, 1.5, 1.3), (0, 0, 1.2), 85), ("boots", (0.55, -0.95, 0.42), (0, -0.03, 0.09), 85),
                                             ("head", (0.58, -0.75, 1.68), (0, 0, 1.652), 85), ("full", (1.6, -4.6, 1.3), (0, 0, 0.92), 85)) if not ARGS.get("maps") or v[0] in str(ARGS.get("maps")).split(",")],
                      maps_res=(640, 800), ids=True)
    if not ARGS.get("noskin"):
        result["face_previews"] = hwm.face_preview("player")
        result["skin_previews"] = hwm.skin_preview("player", res=(2000, 800))
