# The piebald cob that grazes by the wagon, built as separate rigid parts so the game can animate
# it: body, neck, head, two ears, upper and lower pieces of each leg, and the tail.
#
#   node harness/blender.mjs run assets/horse.py --port 9877
#
# x is forward, y is left, z is up; the ground is z = 0. Stands about 14.2 hands (1.48 m) at the
# withers. Each part's pivot is the joint it turns about.
import sys, os, importlib, math
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hwm
importlib.reload(hwm)
from mathutils import Vector

scene = hwm.reset()
k = hwm.Kit(scene)
PI = math.pi

# surfaces: a short summer coat with a sheen, lying back along the body and down the legs; coarse
# dull mane, tail and feather; horn hooves; a soft bare muzzle; a wet eye
FLOW = (0.70, 1.00)
coat = k.mat_patches("coat", (0.035, 0.03, 0.028), (0.86, 0.83, 0.76), scale=1.35, threshold=0.5, seed=3.7, rough=0.5, surf="fur", flow_z=FLOW)
white = k.mat("white", (0.86, 0.83, 0.76), rough=0.55, wear=0.12, surf="fur", flow_z=FLOW)
black = k.mat("black", (0.03, 0.026, 0.024), rough=0.5, surf="fur", flow_z=FLOW)
hoof = k.mat("hoof", (0.16, 0.14, 0.12), rough=0.62, wear=0.2, surf="horn")
muzzle = k.mat("muzzle", (0.30, 0.23, 0.22), rough=0.6, wear=0.15, surf="skin")
eye = k.mat("eye", (0.02, 0.015, 0.012), rough=0.06, surf="gloss")
mane_m = k.mat_patches("mane", (0.04, 0.035, 0.03), (0.84, 0.80, 0.72), scale=2.2, threshold=0.52, seed=1.2, rough=0.85, surf="hair", strand=110.0, bump=1.6)
rope = k.mat("rope", (0.55, 0.45, 0.28), rough=0.9, surf="fibre")
# lower legs and feather are their own material so a coat variant can give the horse dark points
sock = k.mat("sock", (0.86, 0.83, 0.76), rough=0.8, wear=0.12, surf="hair", strand=110.0, bump=1.4)
ear_a = k.mat("ear_a", (0.03, 0.026, 0.024), rough=0.6, wear=0.05, surf="fur")
ear_b = k.mat("ear_b", (0.86, 0.83, 0.76), rough=0.6, wear=0.05, surf="fur")
dock_m = k.mat("dock", (0.03, 0.026, 0.024), rough=0.85, wear=0.05, surf="hair", strand=110.0, bump=1.4)


def _horn(m):
    """Hoof horn: growth lines from the coronet to the ground, paler streaks between darker ones,
    a dark band under the hair at the top and chalky, chipped wear round the bottom of the toe."""
    nt = m.node_tree
    bc = nt.nodes["Principled BSDF"].inputs["Base Color"]
    p = k._pos(nt)
    s = nt.nodes.new("ShaderNodeSeparateXYZ")
    nt.links.new(p, s.inputs[0])
    z = s.outputs[2]
    if bc.links:
        col = bc.links[0].from_socket
    else:
        rgb = nt.nodes.new("ShaderNodeRGB")
        rgb.outputs[0].default_value = tuple(bc.default_value)
        col = rgb.outputs[0]
    lines = k._noise(nt, p, 55.0, detail=3.0, stretch=(1.0, 1.0, 0.03))
    col = k._mix(nt, col, (0.30, 0.25, 0.19), k._range(nt, lines, 0.50, 0.64, 0.0, 0.6))
    col = k._mix(nt, col, (0.05, 0.04, 0.035), k._range(nt, lines, 0.40, 0.30, 0.0, 0.7))
    col = k._mix(nt, col, (0.045, 0.04, 0.035), k._range(nt, z, 0.07, 0.09, 0.0, 0.8))
    chip = k._noise(nt, p, 90.0, detail=2.0)
    worn = k._mul(nt, k._range(nt, z, 0.028, 0.004, 0.0, 1.0), k._range(nt, chip, 0.35, 0.6, 0.4, 1.0))
    col = k._mix(nt, col, (0.46, 0.41, 0.34), worn)
    nt.links.new(col, bc)


_horn(hoof)

# ---- the shape: muscle masses and bones as distance fields (assets/sdf.py), one smooth whole
# cut into the parts the game turns, each part closing under its neighbours
import bpy
import sdf
importlib.reload(sdf)
import numpy as np
from sdf import Ellipsoid as E, Cone as C, chain, frame

B = sdf.Body()
QUICK = bool(ARGS.get("quick", 0)) if "ARGS" in globals() else False

# -- body: ribs, a broad flat back, short loins, a round double-muscled croup, deep shoulders
body = B.part("body")
body.add(E((0.03, 0, 1.10), (0.58, 0.315, 0.365)), 0.0)                 # the ribs
body.add(E((0.48, 0, 1.09), (0.35, 0.255, 0.35)), 0.12)                 # the forehand, deep in the girth
body.add(E((-0.05, 0, 0.94), (0.46, 0.30, 0.215)), 0.10)                # the belly, let down a little
body.add(chain([(0.50, 0, 1.335, 0.12), (0.30, 0, 1.29, 0.15), (0.0, 0, 1.27, 0.165), (-0.28, 0, 1.295, 0.17), (-0.52, 0, 1.30, 0.175)], sq=1.35), 0.14)   # the topline
for sy in (-1, 1):
    body.add(E((-0.57, sy * 0.12, 1.18), (0.30, 0.19, 0.32)), 0.12)                        # the quarters
    body.add(E((-0.60, sy * 0.165, 0.98), (0.22, 0.13, 0.22)), 0.10)                       # the thigh
    body.add(E((-0.38, sy * 0.215, 1.34), (0.08, 0.06, 0.06)), 0.07)                       # point of the hip
    body.add(E((-0.81, sy * 0.085, 1.12), (0.06, 0.07, 0.08)), 0.08)                       # point of the buttock
    body.add(E((0.615, sy * 0.15, 1.24), (0.29, 0.085, 0.14), frame((0.36, 0, -0.38))), 0.08)   # the shoulder
    body.add(E((0.765, sy * 0.145, 1.04), (0.075, 0.075, 0.08)), 0.07)                     # point of the shoulder
    body.add(E((0.52, sy * 0.165, 0.97), (0.16, 0.10, 0.14)), 0.08)                        # triceps, behind the shoulder
    body.add(E((0.73, sy * 0.075, 0.90), (0.12, 0.095, 0.14)), 0.07)                       # the breast
    body.add(E((0.64, sy * 0.13, 0.87), (0.08, 0.07, 0.10)), 0.06)                         # the pectoral, onto the forearm
    body.add(E((-0.75, sy * 0.15, 0.92), (0.09, 0.10, 0.15)), 0.08)                        # the back of the thigh
# (the groove down the middle of the breast and over the croup)
body.cut(E((0.84, 0, 0.92), (0.06, 0.012, 0.12)), 0.04)
body.cut(E((-0.66, 0, 1.48), (0.20, 0.010, 0.04)), 0.05)

# -- neck: a crested, thick neck from a root that turns about the joint like a ball
NECK = (0.70, 0, 1.30)
neck = B.part("neck", "body", k=0.09)
neck.add(E((0.70, 0, 1.31), (0.25, 0.19, 0.25)), 0.0)                   # the root, round the joint
neck.add(chain([(0.78, 0, 1.38, 0.215), (0.93, 0, 1.57, 0.175), (1.06, 0, 1.72, 0.14), (1.16, 0, 1.80, 0.12)], sq=0.74), 0.08)
neck.add(chain([(0.56, 0, 1.49, 0.075), (0.75, 0, 1.635, 0.09), (0.94, 0, 1.775, 0.08), (1.10, 0, 1.865, 0.06)], sq=0.95), 0.10)   # the crest
neck.add(chain([(0.84, 0, 1.12, 0.10), (1.00, 0, 1.40, 0.085), (1.11, 0, 1.60, 0.07)], sq=0.85), 0.09)   # the underside, to the throat

# -- head: a broad flat forehead, deep round jowls, a face tapering to a soft square muzzle
POLL = (1.18, 0, 1.84)
EYE = (1.30, 0.104, 1.772)
head = B.part("head", "neck", k=0.045)
head.add(E((1.215, 0, 1.835), (0.10, 0.104, 0.092)), 0.0)                # the cranium
head.add(C((1.27, 0, 1.80), (1.575, 0, 1.60), 0.085, 0.068, sq=1.05), 0.05)  # the face
head.add(E((1.612, 0, 1.565), (0.068, 0.066, 0.075)), 0.05)               # the muzzle
head.add(E((1.595, 0, 1.497), (0.052, 0.048, 0.034)), 0.03)               # the lower lip
for sy in (-1, 1):
    head.add(E((1.20, sy * 0.058, 1.705), (0.105, 0.062, 0.10)), 0.05)    # the jowl
    head.add(C((1.23, sy * 0.036, 1.635), (1.54, sy * 0.03, 1.50), 0.04, 0.03), 0.07)     # the jaw
    head.add(E((1.40, sy * 0.042, 1.625), (0.15, 0.045, 0.06), frame((0.84, 0, -0.54))), 0.06)   # the cheek, face to jaw
    head.add(E((1.285, sy * 0.086, 1.80), (0.045, 0.03, 0.026)), 0.025)   # the brow over the eye
    head.add(C((1.31, sy * 0.088, 1.735), (1.44, sy * 0.077, 1.645), 0.016, 0.012), 0.03)   # the cheek ridge
    head.add(E((1.64, sy * 0.05, 1.605), (0.032, 0.022, 0.034), frame((0.8, 0, -0.6))), 0.03)  # the nostril's wing
    head.cut(E((EYE[0], sy * (EYE[1] + 0.006), EYE[2]), (0.028, 0.02, 0.022)), 0.012)          # the eye's socket
    _na = np.array((0.35, 0.0, 1.0)) / np.linalg.norm((0.35, 0.0, 1.0))
    _nn = np.array((0.7, sy * 0.7, 0.0))
    _nn = _nn - _na * (_nn @ _na)
    _nn /= np.linalg.norm(_nn)
    head.cut(E((1.668, sy * 0.054, 1.585), (0.027, 0.014, 0.012), np.stack([_na, _nn, np.cross(_na, _nn)])), 0.008)  # the nostril
head.cut(C((1.54, 0, 1.522), (1.69, 0, 1.528), 0.004, 0.004, sq=12.0), 0.008)   # the line of the lips
head.cut(E((1.215, 0, 1.585), (0.07, 0.03, 0.04)), 0.04)                   # between the jaws

# -- legs: an upper piece and a lower piece each, turned at the elbow/stifle and the knee/hock
FORE, HIND = 0.18, 0.20


def fore(tag, y):
    sy = 1 if y > 0 else -1
    u = B.part(tag + "_u", "body", k=0.09)
    u.add(C((0.54, y * 0.92, 1.04), (0.55, y, 0.86), 0.095, 0.088, sq=0.82), 0.0)     # into the body
    u.add(C((0.55, y, 0.86), (0.567, y, 0.55), 0.082, 0.045, sq=0.8), 0.05)           # the forearm
    u.add(E((0.59, y + sy * 0.006, 0.76), (0.05, 0.05, 0.13)), 0.05)                 # its muscle, in front
    u.add(E((0.47, y, 0.85), (0.055, 0.045, 0.065)), 0.05)                           # the elbow
    l = B.part(tag + "_l", tag + "_u", k=0.02)
    l.add(E((0.567, y, 0.495), (0.05, 0.052, 0.07)), 0.0)                             # the knee
    l.add(E((0.522, y, 0.50), (0.028, 0.03, 0.04)), 0.03)
    l.add(C((0.576, y, 0.44), (0.579, y, 0.21), 0.036, 0.034, sq=0.95), 0.03)          # the cannon
    l.add(C((0.536, y, 0.44), (0.538, y, 0.205), 0.022, 0.026, sq=0.8), 0.03)         # its tendons
    l.add(E((0.565, y, 0.152), (0.058, 0.046, 0.052)), 0.03)                          # the fetlock
    l.add(E((0.515, y, 0.125), (0.025, 0.024, 0.026)), 0.03)                          # the ergot
    l.add(C((0.57, y, 0.14), (0.60, y, 0.075), 0.038, 0.045, sq=0.9), 0.03)            # the pastern
    l.add(C((0.601, y, 0.03), (0.588, y, 0.08), 0.079, 0.05, sq=0.93), 0.02)           # the hoof
    l.clip(sdf.Plane((0, 0, 0.0), (0, 0, -1)), 0.004)


def hind(tag, y):
    sy = 1 if y > 0 else -1
    u = B.part(tag + "_u", "body", k=0.09)
    u.add(C((-0.60, y * 0.88, 1.05), (-0.645, y, 0.85), 0.12, 0.10, sq=0.78), 0.0)     # into the body
    u.add(C((-0.66, y, 0.84), (-0.765, y, 0.60), 0.095, 0.05, sq=0.72), 0.05)          # the gaskin
    u.add(E((-0.725, y, 0.77), (0.07, 0.06, 0.12), frame((-0.25, 0, -1.0))), 0.05)   # the second thigh
    u.add(E((-0.565, y * 1.03, 0.85), (0.055, 0.06, 0.06)), 0.05)                      # the stifle
    u.add(C((-0.78, y, 0.73), (-0.835, y, 0.61), 0.022, 0.024), 0.04)                 # the hamstring
    l = B.part(tag + "_l", tag + "_u", k=0.02)
    l.add(E((-0.765, y, 0.525), (0.06, 0.054, 0.072)), 0.0)                           # the hock
    l.add(C((-0.845, y, 0.60), (-0.80, y, 0.50), 0.032, 0.03), 0.03)                  # the point of the hock
    l.add(C((-0.756, y, 0.46), (-0.722, y, 0.21), 0.038, 0.035, sq=0.95), 0.03)        # the cannon
    l.add(C((-0.80, y, 0.45), (-0.765, y, 0.205), 0.024, 0.026, sq=0.8), 0.03)        # its tendons
    l.add(E((-0.715, y, 0.152), (0.058, 0.046, 0.052)), 0.03)                          # the fetlock
    l.add(E((-0.763, y, 0.125), (0.025, 0.024, 0.026)), 0.03)                          # the ergot
    l.add(C((-0.715, y, 0.14), (-0.683, y, 0.075), 0.038, 0.044, sq=0.9), 0.03)         # the pastern
    l.add(C((-0.671, y, 0.03), (-0.685, y, 0.08), 0.076, 0.047, sq=0.9), 0.02)          # the hoof
    l.clip(sdf.Plane((0, 0, 0.0), (0, 0, -1)), 0.004)


fore("fl", FORE)
fore("fr", -FORE)
hind("hl", HIND)
hind("hr", -HIND)

# -- tail: the dock, set on below the croup
DOCK = (-0.86, 0, 1.28)
tail = B.part("tail", "body", k=0.05)
tail.add(chain([(-0.79, 0, 1.36, 0.06), (-0.86, 0, 1.29, 0.062), (-0.92, 0, 1.17, 0.05), (-0.95, 0, 1.06, 0.038)]), 0.02)

# ---- the parts' surfaces, as meshes (each a grid step, and how many triangles it keeps)
STEP = {"body": 0.012, "neck": 0.010, "head": 0.006, "tail": 0.008}
TRIS = {"body": 7000, "neck": 4000, "head": 5200, "tail": 500}
for t in ("fl", "fr"):
    STEP[t + "_u"], TRIS[t + "_u"], STEP[t + "_l"], TRIS[t + "_l"] = 0.008, 1300, 0.005, 2000
for t in ("hl", "hr"):
    STEP[t + "_u"], TRIS[t + "_u"], STEP[t + "_l"], TRIS[t + "_l"] = 0.008, 1500, 0.005, 2000
if QUICK:
    STEP = {p: s * 1.5 for p, s in STEP.items()}

import bmesh as _bm


def solid(name, mats, regions=()):
    """The part's surface as an object of the part, decimated, in `mats[0]` but where one of
    `regions` [(index into mats, g(positions) < 0 inside)] says (the last that does), cut along
    each region's edge."""
    V, Q = B.mesh(name, STEP[name])
    me = bpy.data.meshes.new("tmp_" + name)
    me.from_pydata(V.tolist(), [], Q.tolist())
    me.validate()
    ob = bpy.data.objects.new("tmp_" + name, me)
    scene.collection.objects.link(ob)
    want = TRIS[name] / max(1, 2 * len(Q))
    if want < 1.0:
        md = ob.modifiers.new("dec", "DECIMATE")
        md.ratio = want
    dg = bpy.context.evaluated_depsgraph_get()
    em = bpy.data.meshes.new_from_object(ob.evaluated_get(dg), depsgraph=dg)
    bpy.data.objects.remove(ob)
    bpy.data.meshes.remove(me)
    bm = _bm.new()
    bm.from_mesh(em)
    bpy.data.meshes.remove(em)
    _bm.ops.triangulate(bm, faces=list(bm.faces))
    # (every vertex the decimation kept put back on the surface: the joins' two sides meet again)
    co = np.array([tuple(v.co) for v in bm.verts])
    co = sdf.project(lambda P: B.field(name, P), co, STEP[name], iters=3)
    for v, c in zip(bm.verts, co):
        v.co = c
    # (the faces that close the part under its neighbours are shaded on their own: their turn
    # down from the surface must not bend the normals at the edge of what shows)
    bm.faces.ensure_lookup_table()
    under = B.hidden(name, np.array([tuple(f.calc_center_median()) for f in bm.faces])) > 0.5
    for f, u in zip(bm.faces, under):
        f.tag = bool(u)
    edge = [e for e in bm.edges if len(e.link_faces) == 2 and e.link_faces[0].tag != e.link_faces[1].tag]
    _bm.ops.split_edges(bm, edges=edge)
    for _, g in regions:
        sdf.split_iso(bm, g)
    _bm.ops.recalc_face_normals(bm, faces=list(bm.faces))
    bm.faces.ensure_lookup_table()
    if regions:
        cen = np.array([tuple(f.calc_center_median()) for f in bm.faces])
        idx = np.zeros(len(cen), int)
        for i, g in regions:
            idx[g(cen) < 0] = i
        for f, i in zip(bm.faces, idx):
            f.material_index = int(i)
    k.set_part(name, PIVOT[name])
    ob = k._add(name, bm, mats[0])
    for m in mats[1:]:
        ob.data.materials.append(m)
    return ob


PIVOT = {"body": (0, 0, 0), "neck": NECK, "head": POLL, "tail": DOCK,
         "fl_u": (0.56, FORE, 0.90), "fr_u": (0.56, -FORE, 0.90), "fl_l": (0.56, FORE, 0.5), "fr_l": (0.56, -FORE, 0.5),
         "hl_u": (-0.64, HIND, 0.88), "hr_u": (-0.64, -HIND, 0.88), "hl_l": (-0.76, HIND, 0.55), "hr_l": (-0.76, -HIND, 0.55)}

# the line of the crest, poll to withers, on the top of the neck
CREST = sdf.onto(B.whole, [(x, 0.0, 2.3) for x in np.linspace(1.12, 0.50, 26)], 0.0)


def _polyline_dist(P, L):
    best = np.full(len(P), 9.0)
    for a, b in zip(L[:-1], L[1:]):
        d = b - a
        t = np.clip(((P - a) @ d) / (d @ d), 0.0, 1.0)
        best = np.minimum(best, np.linalg.norm(P - (a + t[:, None] * d), axis=1))
    return best


solid("body", (coat,))
solid("neck", (coat, mane_m), [(1, lambda P: _polyline_dist(P, CREST) - 0.045)])

# down the front of the face, poll to nose (x, z): where the markings lie (`marks_mask`)
_ax0, _ax1 = np.array((1.21, 0, 1.83)), np.array((1.62, 0, 1.57))
_ad = (_ax1 - _ax0) / np.linalg.norm(_ax1 - _ax0)
_up = np.array((-_ad[2], 0, _ad[0]))
FACE_PTS = sdf.onto(B.whole, [_ax0 + np.array((-0.02, 0, 0.3))] + [_ax0 + _ad * t + _up * 0.3 for t in (0.09, 0.22, 0.37, 0.50)], 0.0)
FACE = FACE_PTS[:, [0, 2]]


def _along_face(x, y, z):
    """Distance from the line down the front of the face, and how far down it (metres)."""
    best_d = np.full(x.shape, 9.0)
    best_s = np.zeros(x.shape)
    s0 = 0.0
    for a, b in zip(FACE[:-1], FACE[1:]):
        d = b - a
        ln = float(np.hypot(*d))
        t = np.clip(((x - a[0]) * d[0] + (z - a[1]) * d[1]) / (ln * ln), 0.0, 1.0)
        dist = np.sqrt((x - a[0] - t * d[0]) ** 2 + (z - a[1] - t * d[1]) ** 2 + y * y)
        closer = dist < best_d
        best_d = np.where(closer, dist, best_d)
        best_s = np.where(closer, s0 + t * ln, best_s)
        s0 += ln
    return best_d, best_s


def _blaze(P):
    d, s = _along_face(P[:, 0], P[:, 1], P[:, 2])
    return np.maximum.reduce([d - (0.032 + 0.03 * np.clip((s - 0.1) / 0.5, 0.0, 1.0)), 0.10 - s, s - 0.62])


def _muzzle(P):
    x, y, z = P[:, 0], P[:, 1], P[:, 2]
    e = np.sqrt(((x - 1.66) / 0.07) ** 2 + (y / 0.085) ** 2 + ((z - 1.54) / 0.085) ** 2) - 1.0
    return np.maximum(e * 0.07, 1.615 - x + 0.3 * (z - 1.55))


def _nostril(P):
    x, y, z = P[:, 0], P[:, 1], P[:, 2]
    return np.sqrt(((x - 1.668) / 0.016) ** 2 + ((np.abs(y) - 0.054) / 0.016) ** 2 + ((z - 1.585) / 0.026) ** 2) - 1.0


def _sock(P):
    x, y, z = P[:, 0], P[:, 1], P[:, 2]
    f = x > 0
    cx = np.where(f, 0.56, -0.76)
    cy = np.where(y > 0, 1.0, -1.0) * np.where(f, FORE, HIND)
    a = np.arctan2(y - cy, x - cx)
    line = np.where(f, 0.47, 0.57) + 0.028 * np.sin(3 * a + 1.3 + 2.1 * f) + 0.012 * np.sin(7 * a + 0.4)
    return z - line


def _hoof(P):
    x, z = P[:, 0], P[:, 2]
    xh = np.where(x > 0, 0.595, -0.676)
    return z - np.clip(0.064 + 0.32 * (x - xh), 0.035, 0.095)


solid("head", (coat, white, muzzle, black), [(1, _blaze), (2, _muzzle), (3, _nostril)])
for t in ("fl", "fr", "hl", "hr"):
    solid(t + "_u", (coat, sock), [(1, _sock)])
    solid(t + "_l", (sock, hoof, coat), [(2, lambda P: -_sock(P)), (1, _hoof)])
solid("tail", (dock_m,))

# ---- eyes, set in their sockets
k.set_part("head", POLL)
for sy in (-1, 1):
    k.lathe("eye", [(0.0, -0.016), (0.019, -0.011), (0.025, 0.0), (0.019, 0.011), (0.0, 0.016)], (EYE[0], sy * (EYE[1] + 0.004), EYE[2]), eye, rot=(PI / 2, 0, 0.35 * sy), segs=12)


# ---- ears: cupped, open to the front and a little out, the tips turned in
def ear(part, sy, mat):
    base = np.array((1.175, sy * 0.068, 1.905))
    ax = np.array((0.16, sy * 0.28, 1.0))
    ax /= np.linalg.norm(ax)
    fwd = np.array((1.0, sy * 0.45, 0.0))
    fwd -= ax * (fwd @ ax)
    fwd /= np.linalg.norm(fwd)
    side = np.cross(ax, fwd)
    L, n, A = 0.14, 11, math.radians(118)
    verts, rings = [], []
    for i in range(n):
        v = i / (n - 1)
        w = 0.047 * (1.0 - v ** 2.8) * (1.0 + 0.22 * math.sin(PI * v))
        dp = 0.031 * (1.0 - v ** 2.2) * (1.0 + 0.2 * math.sin(PI * v))
        th = 0.0035 + 0.004 * (1.0 - v)
        c = base + ax * L * v + np.array((0.0, -sy * 0.018, 0.0)) * v * v + fwd * 0.012 * v * v
        ring = []
        al = np.linspace(-A, A, 9)
        for a in al:
            ring.append(c - fwd * dp * math.cos(a) + side * w * math.sin(a))
        for a in al[::-1]:
            ring.append(c - fwd * max(dp - th, 0.0005) * math.cos(a) * 0.9 + side * max(w - th, 0.0005) * math.sin(a) + fwd * th * 0.3)
        rings.append(ring)
    m = len(rings[0])
    for r in rings:
        verts += [tuple(p) for p in r]
    tip = len(verts)
    verts.append(tuple(base + ax * (L + 0.012) + np.array((0.0, -sy * 0.02, 0.0)) + fwd * 0.014))
    faces = []
    for i in range(n - 1):
        for j in range(m):
            a, b = i * m + j, i * m + (j + 1) % m
            faces.append((a, b, b + m, a + m))
    last = (n - 1) * m
    for j in range(m):
        faces.append((last + j, last + (j + 1) % m, tip))
    faces.append(tuple(range(m))[::-1])
    # (the pivot as it has always been written down: the ear's root, moved with the old head)
    k.set_part(part, Vector((1.10, sy * 0.07, 1.85)) + Vector((0.08, 0, 0.09)))
    ob = k.mesh("ear", verts, faces, mat, smooth=True)
    k.sharp(ob, 70)


ear("ear_l", 1, ear_a)
ear("ear_r", -1, ear_b)


# ---- hair: locks of tapering, flattened strands that fall under their own weight and lie on what
# is under them (`fn`, a distance field, kept `off` from it)
def lock(name, pts, w0, mat, fn, segs=5, flat=0.38, tip=0.004):
    pts = np.asarray(pts)
    n = len(pts)
    nrm = sdf.normal(fn, pts)
    verts, faces = [], []
    for i, p in enumerate(pts):
        t = i / (n - 1)
        tg = pts[min(i + 1, n - 1)] - pts[max(i - 1, 0)]
        tg /= max(np.linalg.norm(tg), 1e-9)
        nn = nrm[i] - tg * (nrm[i] @ tg)
        if np.linalg.norm(nn) < 1e-6:
            nn = np.array((0.0, 0.0, 1.0))
        nn /= np.linalg.norm(nn)
        sd = np.cross(tg, nn)
        w = tip + (w0 - tip) * (1.0 - t) ** 0.8 * (0.75 + 0.25 * math.sin(PI * min(1.0, t * 3.0)))
        for j in range(segs):
            a = j / segs * 2 * PI
            verts.append(tuple(p + sd * w * math.cos(a) + nn * w * flat * math.sin(a)))
    for i in range(n - 1):
        for j in range(segs):
            a, b = i * segs + j, i * segs + (j + 1) % segs
            faces.append((a, b, b + segs, a + segs))
    faces.append(tuple(range(segs))[::-1])
    faces.append(tuple(range((n - 1) * segs, n * segs)))
    return k.mesh(name, verts, faces, mat, smooth=True)


def fall(fn, start, first, length, n=10, off=0.012, pull=0.15, spread=None, floor=0.012):
    """A strand's way: off along `first`, then down, lying on fn's surface `off` out."""
    seg = length / (n - 1)
    p = np.array(start, dtype=float)
    out = [p.copy()]
    d = np.array(first, dtype=float)
    d /= np.linalg.norm(d)
    for i in range(1, n):
        t = i / (n - 1)
        g = np.array((0.0, 0.0, -1.0))
        nr = sdf.normal(fn, p)[0]
        want = g - nr * pull
        if spread is not None:
            want = want + np.asarray(spread) * t
        keep = max(0.0, 0.75 - t)
        d = d * keep + want * (1.0 - keep)
        d /= np.linalg.norm(d)
        q = p + d * seg
        v = fn(q[None])[0]
        if v < off:
            q = sdf.onto(fn, q, off, iters=4)[0]
        q[2] = max(q[2], floor)
        out.append(q)
        p = q
    return np.array(out)


rng = np.random.default_rng(7)
whole = B.whole

# the mane: heavy, mostly to the near side, from the poll to the withers
k.set_part("neck", NECK)
def wavy(path, amp, phase, turns=1.3):
    """A strand's gentle wave, along the neck (x), growing from the root."""
    t = np.linspace(0.0, 1.0, len(path))
    out = path.copy()
    out[:, 0] += amp * t * np.sin(2 * PI * turns * t + phase)
    return out


# the mane: falls to the off side in clumps of strands, each clump lifted off the crest and
# parting from the next; a few hang on the near side
for i, c in enumerate(CREST[1:-1]):
    t = i / (len(CREST) - 3)
    side = 1.0 if rng.random() > 0.1 else -1.0
    base_ln = (0.22 + 0.22 * math.sin(PI * (0.15 + 0.8 * t))) * (0.75 + 0.45 * rng.random())
    lean = rng.normal(-0.15, 0.08)
    phase = rng.uniform(0, 2 * PI)
    for s in range(6):
        y0 = side * (0.002 + 0.006 * s) + rng.normal(0, 0.004)
        start = c + np.array((rng.normal(0, 0.007), y0, -0.004 - 0.002 * s))
        ln = base_ln * (0.65 + 0.45 * rng.random())
        first = (lean + rng.normal(0, 0.06), side * 1.0, 0.35 - 0.05 * s)
        path = fall(whole, start, first, ln, n=10, off=0.006 + 0.004 * s, pull=0.55)
        path = wavy(path, 0.008 + 0.006 * rng.random(), phase + rng.normal(0, 0.5))
        lock("mane_lock", path, 0.013 + 0.008 * rng.random(), mane_m, whole, segs=4, flat=0.6, tip=0.002)

# the forelock, from between the ears down over the forehead, a little to one side
FACE_DIR = np.array((0.84, 0.0, -0.55)) / np.linalg.norm((0.84, 0.0, -0.55))
k.set_part("head", POLL)
for i in range(14):
    y0 = rng.normal(0.0, 0.018)
    start = np.array((1.165 + rng.normal(0, 0.01), y0, 1.935 + rng.normal(0, 0.005)))
    # (laid down the face, which runs forward and down from the poll: falling straight down
    # from the top of the poll would only pile the hair up there)
    ln, n = 0.14 + 0.10 * rng.random(), 8
    lat = np.array((0.0, 1.0, 0.0)) * (y0 * 1.2 + rng.normal(0.01, 0.012))
    pts = [start + (FACE_DIR * (ln * i / (n - 1)) + lat * (i / (n - 1))) for i in range(n)]
    path = sdf.onto(whole, np.array(pts), 0.006 + 0.004 * rng.random())
    lock("forelock", path, 0.011 + 0.006 * rng.random(), mane_m, whole, segs=4, flat=0.6, tip=0.002)

# the tail: a full fall of hair from the dock to near the ground
k.set_part("tail", DOCK)
dock_pts = np.array([(-0.82, 0, 1.33), (-0.86, 0, 1.28), (-0.895, 0, 1.22), (-0.92, 0, 1.16), (-0.94, 0, 1.10), (-0.95, 0, 1.06)])
for i in range(56):
    t = rng.random() ** 0.8
    a = rng.uniform(-1.9, 1.9)
    c = dock_pts[min(int(t * (len(dock_pts) - 1)), len(dock_pts) - 1)]
    start = c + np.array((-0.03 * math.cos(a), 0.045 * math.sin(a), 0.0))
    ln = c[2] - 0.10 - 0.2 * rng.random() ** 2
    sp = np.array((-0.05, 0.16 * math.sin(a) + rng.normal(0, 0.04), 0.0))
    path = fall(whole, start, (-0.6, 0.3 * math.sin(a), -0.6), ln, n=14, off=0.02, pull=0.05, spread=sp)
    lock("tail_lock", path, 0.032 + 0.014 * rng.random(), mane_m, whole, segs=4, flat=0.5)

# feather: long hair from the back of the cannon and round the fetlock, falling over the hoof
for tag in ("fl", "fr", "hl", "hr"):
    lp = B.parts[tag + "_l"]
    pv = np.array(PIVOT[tag + "_l"])
    k.set_part(tag + "_l", tuple(pv))
    xh = 0.595 if tag[0] == "f" else -0.676
    for i in range(22):
        a = rng.uniform(-PI * 0.55, PI * 0.55)          # 0 is straight behind
        z0 = rng.uniform(0.17, 0.36 if tag[0] == "f" else 0.33)
        cx = xh - 0.035
        start = np.array((cx - 0.06 * math.cos(a), pv[1] + 0.05 * math.sin(a), z0))
        start = sdf.onto(lp, start, -0.004)[0]
        out = np.array((-math.cos(a) * 0.7, math.sin(a) * 0.8, 0.0))
        path = fall(lp, start, (-0.5, 0.0, -1.0), z0 + 0.03, n=8, off=0.01, pull=0.0, spread=out * 0.3)
        lock("feather", path, 0.026 + 0.014 * rng.random(), sock, lp, segs=4, flat=0.32)
    for i in range(14):
        a = rng.uniform(-PI * 0.75, PI * 0.75)          # round the fetlock, over the hoof
        a = a + PI if abs(a) < 0.5 else a
        start = np.array((xh - 0.03 + 0.05 * math.cos(a), pv[1] + 0.05 * math.sin(a), rng.uniform(0.13, 0.19)))
        start = sdf.onto(lp, start, -0.003)[0]
        out = np.array((math.cos(a) * 0.6, math.sin(a) * 0.7, 0.0))
        path = fall(lp, start, (0.2 * math.cos(a), 0.2 * math.sin(a), -1.0), start[2] + 0.01, n=6, off=0.007, pull=0.05, spread=out * 0.3)
        lock("feather", path, 0.024 + 0.01 * rng.random(), sock, lp, segs=4, flat=0.32)


# ---- head collar: rope lying on the head
def ring_on(centre, u, v, off, n=16):
    c = np.asarray(centre, dtype=float)
    pts = [c + 0.13 * (math.cos(a) * np.asarray(u) + math.sin(a) * np.asarray(v)) for a in np.linspace(0, 2 * PI, n, endpoint=False)]
    pts = sdf.onto(whole, pts, off)
    return [tuple(p) for p in pts] + [tuple(pts[0])]


k.set_part("head", POLL)
nose_v = np.array((-_ad[2], 0.0, _ad[0]))
NOSE = ring_on((1.49, 0, 1.652), (0, 1, 0), nose_v, 0.009)
k.tube("noseband", NOSE, 0.011, rope, segs=5)
hv = np.array((-0.42, 0.0, 1.0))
hv /= np.linalg.norm(hv)
HEADP = ring_on((1.15, 0, 1.77), (0, 1, 0), hv, 0.01)
k.tube("headpiece", HEADP, 0.011, rope, segs=5)
for sy in (-1, 1):
    a = max(HEADP[:-1], key=lambda p: sy * p[1] - 0.6 * abs(p[2] - 1.70))
    b = max(NOSE[:-1], key=lambda p: sy * p[1] - 0.3 * abs(p[2] - 1.64))
    mid = [tuple(np.asarray(a) * (1 - f) + np.asarray(b) * f) for f in (0.25, 0.5, 0.75)]
    mid = [tuple(p) for p in sdf.onto(whole, mid, 0.01)]
    k.tube("cheek", [a] + mid + [b], 0.011, rope, segs=5)


# ---- a quick look, without the bake (`quick=1`): the parts as built, at rest and posed
def pose(turns):
    """Puts each part where the game's turns {part: [(axis, radians)]} put it (the game's z is
    Blender's -y; its y Blender's z)."""
    from mathutils import Matrix
    parent = {"head": "neck", "ear_l": "head", "ear_r": "head"}
    for t in ("fl", "fr", "hl", "hr"):
        parent[t + "_l"] = t + "_u"
    mats = {}

    def m_of(p):
        if p in mats:
            return mats[p]
        pv = Vector(k.pivots.get(p, Vector((0, 0, 0))))
        r = Matrix.Identity(4)
        for ax, ang in turns.get(p, []):
            r = r @ (Matrix.Rotation(-ang, 4, "Y") if ax == "z" else Matrix.Rotation(ang, 4, "Z"))
        local = Matrix.Translation(pv) @ r @ Matrix.Translation(-pv)
        par = parent.get(p, "body" if p != "body" else None)
        mats[p] = (m_of(par) if par else Matrix.Identity(4)) @ local
        return mats[p]
    bpy.context.view_layer.update()
    for ob, p in k.objs:
        rest = REST.setdefault(ob.name, ob.matrix_world.copy())
        ob.matrix_world = m_of(p) @ rest


REST = {}


POSES = {
    "rest": {},
    "graze": {"neck": [("z", -1.72)], "head": [("z", 0.82)]},
    "stride": {"fl_u": [("z", 0.45)], "fl_l": [("z", -1.35)], "fr_u": [("z", -0.4)], "hl_u": [("z", 0.5)], "hl_l": [("z", -1.1)], "hr_u": [("z", -0.45)], "tail": [("z", -0.3)],
               "neck": [("z", 0.12), ("y", 0.25)], "head": [("z", -0.2)]},
}


def quick_look():
    views = [("side", (0.3, -4.6, 1.3), (0.2, 0, 1.0), 40), ("front", (3.6, 1.9, 1.7), (0.5, 0, 1.2), 40),
             ("head", (2.3, -1.1, 1.95), (1.4, 0, 1.70), 55), ("legs", (0.9, -2.0, 0.55), (0.0, 0, 0.45), 40),
             ("back", (-3.4, 2.4, 1.6), (0.0, 0, 1.0), 40), ("mane", (0.9, 2.3, 1.7), (0.85, 0, 1.55), 45),
             ("headside", (1.4, -1.5, 1.75), (1.4, 0, 1.72), 60),
             ("forehead", (2.0, -0.35, 2.15), (1.3, 0, 1.82), 55), ("hoof", (1.0, -0.65, 0.16), (0.6, -0.18, 0.07), 45)]
    want = [w for w in str(ARGS.get("poses", "rest,graze,stride")).split(",") if w]
    only = [w for w in str(ARGS.get("views", "")).split(",") if w]
    views = [v for v in views if not only or v[0] in only]
    shots = []
    for i, name in enumerate(want):
        pose(POSES[name])
        vs = [(name + "_" + v[0],) + tuple(v[1:]) for v in views]
        if i == 0:
            shots += k.previews("horseq", None, vs, res=(900, 640), samples=24)
            continue
        cam = scene.camera
        for lab, pos, tgt, lens in vs:
            cam.location = pos
            d = Vector(tgt) - Vector(pos)
            cam.rotation_euler = d.to_track_quat("-Z", "Y").to_euler()
            cam.data.lens = lens
            scene.render.filepath = os.path.join(hwm.OUT, "horseq_%s.png" % lab)
            bpy.ops.render.render(write_still=True)
            shots.append(scene.render.filepath)
    dg = bpy.context.evaluated_depsgraph_get()
    per = {}
    for ob, p in k.objs:
        ev = ob.evaluated_get(dg)
        me = ev.to_mesh()
        me.calc_loop_triangles()
        per[p] = per.get(p, 0) + len(me.loop_triangles)
        ev.to_mesh_clear()
    return {"shots": shots, "tris": sum(per.values()), "parts": per, "face": FACE.tolist()}


# ---- coats: the same mesh and unwrap, baked again with other colours (horse_<coat>.png)
#
# The variants are baked one after another, and a variant changes the materials it is given, so
# every one starts from the piebald as built (`_reset`). The solid coats bake no white on the face
# or the legs (the blaze strip and the socks are the coat's colour): white comes from the
# markings (`marks_mask` below), which the game lays over any coat.
def _ramp(m):
    return [n for n in m.node_tree.nodes if n.bl_idname == "ShaderNodeValToRGB"][0].color_ramp

def _noise_at(m, scale=None, seed=None):
    nodes = m.node_tree.nodes
    if scale is not None:
        [n for n in nodes if n.bl_idname == "ShaderNodeTexNoise"][0].inputs["Scale"].default_value = scale
    if seed is not None:
        [n for n in nodes if n.bl_idname == "ShaderNodeMapping"][0].inputs["Location"].default_value = (seed, seed * 0.7, seed * 1.3)

def _patches(m, a, b, threshold=None, scale=None, seed=None):
    r = _ramp(m)
    r.elements[0].color = (a[0], a[1], a[2], 1)
    r.elements[1].color = (b[0], b[1], b[2], 1)
    if threshold is not None:
        r.elements[1].position = threshold
    _noise_at(m, scale, seed)

def _set_ramp(r, interp, stops):
    r.interpolation = interp
    while len(r.elements) > len(stops):
        r.elements.remove(r.elements[-1])
    while len(r.elements) < len(stops):
        r.elements.new(0.999)
    for e, (p, c) in zip(r.elements, stops):
        e.position = p
        e.color = (c[0], c[1], c[2], 1)

def _stops(m, stops, interp="CONSTANT", scale=None, seed=None):
    """The material's colour ramp as (position, colour) stops, the first at 0."""
    _set_ramp(_ramp(m), interp, stops)
    _noise_at(m, scale, seed)

def _plain(m, c):
    for n in m.node_tree.nodes:
        if n.bl_idname == "ShaderNodeRGB":
            n.outputs[0].default_value = (c[0], c[1], c[2], 1)

ALL = (coat, white, black, hoof, muzzle, eye, mane_m, rope, sock, ear_a, ear_b, dock_m)

def _snap(m):
    nt = m.node_tree
    st = []
    for n in nt.nodes:
        if n.bl_idname == "ShaderNodeValToRGB":
            r = n.color_ramp
            st.append((n.name, "ramp", (r.interpolation, [(e.position, tuple(e.color)) for e in r.elements])))
        elif n.bl_idname == "ShaderNodeRGB":
            st.append((n.name, "rgb", tuple(n.outputs[0].default_value)))
        elif n.bl_idname == "ShaderNodeTexNoise":
            st.append((n.name, "noise", n.inputs["Scale"].default_value))
        elif n.bl_idname == "ShaderNodeMapping":
            st.append((n.name, "map", tuple(n.inputs["Location"].default_value)))
    bc = nt.nodes["Principled BSDF"].inputs["Base Color"]
    return st, (bc.links[0].from_socket if bc.links else None), set(n.name for n in nt.nodes)

SNAP = {m.name: _snap(m) for m in ALL}

def _reset():
    """Every material back as the piebald was built: overlays taken off, colours put back."""
    for m in ALL:
        st, src, names = SNAP[m.name]
        nt = m.node_tree
        for n in list(nt.nodes):
            if n.name not in names:
                nt.nodes.remove(n)
        if src is not None:
            nt.links.new(src, nt.nodes["Principled BSDF"].inputs["Base Color"])
        for name, kind, v in st:
            n = nt.nodes[name]
            if kind == "ramp":
                _set_ramp(n.color_ramp, v[0], [(p, c) for p, c in v[1]])
            elif kind == "rgb":
                n.outputs[0].default_value = v
            elif kind == "noise":
                n.inputs["Scale"].default_value = v
            else:
                n.inputs["Location"].default_value = v

def _over(m, colour, fac):
    """Paints `colour` over the material's colour where `fac` (a socket in its tree) says."""
    nt = m.node_tree
    bc = nt.nodes["Principled BSDF"].inputs["Base Color"]
    nt.links.new(k._mix(nt, bc.links[0].from_socket, colour, fac), bc)

def _xyz(m):
    s = m.node_tree.nodes.new("ShaderNodeSeparateXYZ")
    m.node_tree.links.new(k._pos(m.node_tree), s.inputs[0])
    return s.outputs

def _head(m, colour, a=1.0):
    """Darker towards the face: roans, duns and greys have darker heads."""
    _over(m, colour, k._range(m.node_tree, _xyz(m)[0], 1.02, 1.18, 0.0, a))

def _points(m, colour, a=1.0):
    """Darker down the legs, from the elbow and the stifle."""
    _over(m, colour, k._range(m.node_tree, _xyz(m)[2], 0.95, 0.62, 0.0, a))

BLACK, CREAM = (0.03, 0.026, 0.024), (0.86, 0.83, 0.76)

def coat_bay():
    _reset()
    _patches(coat, (0.20, 0.075, 0.03), (0.25, 0.10, 0.04), threshold=0.5, scale=3.0)
    _patches(mane_m, BLACK, (0.05, 0.04, 0.035))
    for m in (sock, ear_a, ear_b, dock_m):
        _plain(m, BLACK)
    # (the blaze is the markings' now: the game gives a bay one unless told otherwise)
    _plain(white, (0.225, 0.087, 0.035))

def coat_skewbald():
    _reset()
    _patches(coat, (0.33, 0.13, 0.045), CREAM, threshold=0.47, scale=1.2, seed=9.3)
    _patches(mane_m, (0.36, 0.17, 0.07), (0.84, 0.80, 0.72), threshold=0.5)
    for m in (sock, ear_b):
        _plain(m, CREAM)
    for m in (ear_a, dock_m):
        _plain(m, (0.33, 0.13, 0.045))

def coat_grey():
    # steel grey flecked paler, silver mane and tail, dark knees
    _reset()
    _patches(coat, (0.36, 0.37, 0.39), (0.62, 0.62, 0.63), threshold=0.5, scale=7.5, seed=2.2)
    _patches(mane_m, (0.55, 0.55, 0.56), (0.80, 0.79, 0.76), threshold=0.5)
    _plain(sock, (0.30, 0.30, 0.32))
    for m in (ear_a, ear_b, dock_m):
        _plain(m, (0.34, 0.35, 0.37))
    # (the blaze is the markings' now, as the bay's)
    _plain(white, (0.46, 0.46, 0.48))

def coat_chestnut(flaxen=False):
    # red-brown all over, a shade darker in the mane; or with a flaxen mane, tail and feather
    _reset()
    _patches(coat, (0.23, 0.066, 0.024), (0.28, 0.088, 0.032), threshold=0.5, scale=3.0, seed=4.1)
    if flaxen:
        _patches(mane_m, (0.50, 0.36, 0.18), (0.72, 0.58, 0.36), threshold=0.5)
        _plain(dock_m, (0.58, 0.44, 0.23))
        _plain(sock, (0.36, 0.17, 0.07))
    else:
        _patches(mane_m, (0.15, 0.042, 0.016), (0.24, 0.075, 0.028), threshold=0.5)
        _plain(dock_m, (0.17, 0.05, 0.019))
        _plain(sock, (0.21, 0.062, 0.024))
    for m in (ear_a, ear_b):
        _plain(m, (0.23, 0.066, 0.024))
    _plain(white, (0.255, 0.077, 0.028))

def coat_black():
    # black, with the faint brown cast of a summer coat
    _reset()
    _patches(coat, (0.016, 0.014, 0.014), (0.03, 0.025, 0.022), threshold=0.5, scale=3.0, seed=5.5)
    _patches(mane_m, (0.012, 0.011, 0.011), (0.035, 0.03, 0.028), threshold=0.5)
    for m in (sock, ear_a, ear_b, dock_m):
        _plain(m, (0.018, 0.016, 0.015))
    _plain(white, (0.022, 0.019, 0.018))

def coat_blueroan():
    # black hairs and white mixed into a blue-grey, the head and legs left black
    _reset()
    dark = (0.025, 0.027, 0.032)
    _stops(coat, [(0.0, dark), (0.36, dark), (0.62, (0.52, 0.54, 0.57))], "LINEAR", scale=60.0, seed=1.7)
    _head(coat, (0.03, 0.03, 0.035), 0.92)
    _points(coat, (0.03, 0.03, 0.035), 0.85)
    _patches(mane_m, (0.015, 0.015, 0.017), (0.05, 0.05, 0.055), threshold=0.5)
    for m in (sock, ear_a, ear_b, dock_m):
        _plain(m, (0.022, 0.022, 0.025))
    _plain(white, (0.04, 0.04, 0.045))

def coat_dun():
    # sandy yellow dun with dark points and a dark line down the spine
    _reset()
    _patches(coat, (0.34, 0.24, 0.12), (0.39, 0.28, 0.14), threshold=0.5, scale=3.0, seed=7.3)
    nt = coat.node_tree
    p = _xyz(coat)
    wob = k._range(nt, k._noise(nt, k._pos(nt), 14.0), 0.3, 0.7, -0.006, 0.006)
    across = k._range(nt, k._m(nt, "ADD", k._m(nt, "ABSOLUTE", p[1]), wob), 0.016, 0.03, 1.0, 0.0)
    along = k._mul(nt, k._range(nt, p[2], 1.30, 1.38, 0.0, 1.0), k._range(nt, p[0], 0.72, 0.6, 0.0, 1.0))
    _over(coat, (0.09, 0.055, 0.028), k._mul(nt, across, along))
    _head(coat, (0.24, 0.15, 0.07), 0.55)
    _points(coat, (0.10, 0.065, 0.035), 0.8)
    _patches(mane_m, (0.035, 0.025, 0.018), (0.10, 0.07, 0.04), threshold=0.5)
    _plain(sock, (0.07, 0.045, 0.025))
    for m in (ear_a, ear_b):
        _plain(m, (0.16, 0.10, 0.05))
    _plain(dock_m, (0.06, 0.04, 0.025))
    _plain(white, (0.36, 0.26, 0.13))

def coat_palomino():
    # gold, with a near-white mane and tail
    _reset()
    _patches(coat, (0.58, 0.38, 0.14), (0.65, 0.44, 0.17), threshold=0.5, scale=3.0, seed=3.3)
    _patches(mane_m, (0.74, 0.67, 0.50), (0.88, 0.84, 0.70), threshold=0.5)
    _plain(sock, (0.62, 0.45, 0.20))
    for m in (ear_a, ear_b):
        _plain(m, (0.55, 0.36, 0.13))
    _plain(dock_m, (0.80, 0.74, 0.58))
    _plain(white, (0.61, 0.41, 0.155))

def coat_dapple():
    # dapple grey: pale rings on iron grey, a darker head and legs, a mane of both
    _reset()
    _patches(coat, (0.54, 0.55, 0.57), (0.60, 0.605, 0.62), threshold=0.5, scale=3.0, seed=6.6)
    nt = coat.node_tree
    edge = k._voronoi(nt, k._pos(nt), 7.0, "DISTANCE_TO_EDGE")
    wob = k._range(nt, k._noise(nt, k._pos(nt), 18.0), 0.3, 0.7, -0.05, 0.05)
    _over(coat, (0.22, 0.23, 0.25), k._range(nt, k._m(nt, "ADD", edge, wob), 0.14, 0.32, 1.0, 0.0))
    _head(coat, (0.22, 0.23, 0.25), 0.6)
    _points(coat, (0.13, 0.135, 0.15), 0.85)
    _patches(mane_m, (0.18, 0.18, 0.20), (0.62, 0.62, 0.63), threshold=0.5)
    _plain(sock, (0.13, 0.13, 0.145))
    for m in (ear_a, ear_b):
        _plain(m, (0.20, 0.21, 0.23))
    _plain(dock_m, (0.30, 0.30, 0.32))
    _plain(white, (0.30, 0.31, 0.33))

def coat_spotted():
    # leopard-spotted: dark spots scattered over a white coat, a mane of both
    _reset()
    _patches(coat, (0.80, 0.77, 0.70), CREAM, threshold=0.5, scale=3.0, seed=8.8)
    nt = coat.node_tree
    f1 = k._voronoi(nt, k._pos(nt), 6.0, "F1")
    wob = k._range(nt, k._noise(nt, k._pos(nt), 5.0), 0.3, 0.7, -0.07, 0.07)
    _over(coat, (0.045, 0.035, 0.03), k._range(nt, k._m(nt, "ADD", f1, wob), 0.26, 0.30, 1.0, 0.0))
    _patches(mane_m, (0.05, 0.04, 0.035), (0.80, 0.76, 0.68), threshold=0.5)
    _plain(sock, CREAM)
    for m in (ear_a, ear_b):
        _plain(m, (0.06, 0.05, 0.04))
    _plain(dock_m, (0.07, 0.06, 0.05))

def coat_tricolour():
    # a piebald with tan where the black meets the white, and tan in an ear
    _reset()
    _stops(coat, [(0.0, BLACK), (0.475, (0.30, 0.12, 0.04)), (0.5, CREAM)], scale=1.35, seed=6.2)
    _patches(mane_m, BLACK, (0.84, 0.80, 0.72), threshold=0.5)
    _plain(sock, CREAM)
    _plain(ear_a, (0.30, 0.12, 0.04))
    _plain(ear_b, CREAM)
    _plain(dock_m, BLACK)


# ---- markings: where white may go, laid over any coat by the game (horse_mk.png)
#
# One number a texel, which the game compares with a level for each part (`tex::HorseMarks`):
# - down the legs (both pieces): the height above the ground in metres, a little uneven round the
#   leg, so a level of 0.21 is a white pastern and 0.6 a stocking;
# - on the face: 0.1 inside a star, 0.2 inside a stripe, 0.3 inside a blaze, 0.4 inside a bald
#   face, each (a little bigger) inside the next, so a level of 0.2 is a star and stripe;
# - 1 everywhere else, and on what is never white (eyes, nostrils, muzzle, hooves, hair, collar).
import numpy as np

# (the line down the front of the face, FACE, and `_along_face` are with the head, above)

def marks_mask(P, on):
    x, y, z = P[..., 0], P[..., 1], P[..., 2]
    m = np.ones(x.shape, np.float32)
    wob = 0.012 * np.sin(x * 57.0 + y * 43.0) + 0.008 * np.sin(y * 91.0 - x * 37.0 + z * 13.0)
    legs = on & (z < 0.8)
    m = np.where(legs, np.clip(z + wob, 0.0, 0.99), m)
    d, s = _along_face(x, y, z)
    rough = 0.10 * np.sin(x * 71.0 + z * 53.0) + 0.06 * np.sin(y * 97.0 + z * 31.0)

    def band(s0, s1, w, soft=0.02):
        return np.maximum.reduce([d / w, 1.0 + (s0 - s) / soft, 1.0 + (s - s1) / soft]) + rough
    star = np.sqrt(((s - 0.165) / 0.042) ** 2 + (d / 0.034) ** 2) + rough
    stripe = band(0.19, 0.50, 0.015)
    blaze = band(0.10, 0.63, 0.035 + 0.035 * np.clip((s - 0.1) / 0.5, 0.0, 1.0))
    bald = band(0.05, 0.66, 0.125)
    face = np.minimum.reduce([star - 0.9, stripe - 0.8, blaze - 0.7, bald - 0.6])
    on_face = on & (x > 1.0) & (z > 1.35)
    return np.where(on_face, np.clip(face, 0.0, 1.0), m)


result = quick_look() if QUICK else k.finish("horse", tex=2048, ao_strength=0.6, variants={
    "bay": coat_bay, "skewbald": coat_skewbald, "grey": coat_grey,
    # (2026-11-26: more cobs, after the first three so nothing renumbers)
    "chestnut": coat_chestnut, "chestnut_flaxen": lambda: coat_chestnut(True), "black": coat_black,
    "blueroan": coat_blueroan, "dun": coat_dun, "palomino": coat_palomino, "dapple": coat_dapple,
    "spotted": coat_spotted, "tricolour": coat_tricolour,
}, variant_tex=1024, mask=(marks_mask, {"coat", "white", "sock"}), previews=(
    ("side", (0.3, -4.6, 1.3), (0.2, 0, 1.0), 40),
    ("front", (3.6, 1.9, 1.7), (0.5, 0, 1.2), 40),
    ("back", (-3.4, 2.4, 1.6), (0.0, 0, 1.0), 40),
), maps_view=(
    ("side", (0.3, -4.6, 1.3), (0.2, 0, 1.0), 40),
    ("flank", (1.3, -2.3, 1.7), (0.2, 0, 1.2), 50),
), maps_res=(1000, 750))
