# HMP North Sands' gatehouse: everything on it that is not plain walling. Exported to
# game/assets/prop_prisongate.{hwm,png} (and the maps), placed by `core/src/town/gatehouse.rs`,
# which builds the masonry itself in the photographic prison stone (`T_PRISON_STONE`): the
# gatehouse block with its arch opening, soffit and reveals, the corner turrets, the lodge wings,
# the cornice, string course, plinth and castellation, and the window and door openings. This
# model fills them in. All our own design: a Victorian gaol gatehouse of no prison in particular,
# with 1990s additions, and no crown or crest anywhere.
#
# Parts (each about its own pivot, so a story cut can swing them later; the town leaves them shut):
#   body     the voussoirs and keystone of the arch, the imposts, the gate's pintles, the window
#            sills, bars and glass, the visitors' door with its surround, step, plaque and lamp, the
#            intercoms, two CCTV cameras, the floodlight over the gate, the sign board on its posts
#            and a litter bin
#   gate_l   the left leaf as seen from the road (hinged on its left), steel-faced, studded, three
#            strap hinges; the lock box on its meeting stile
#   gate_r   the right leaf; the wicket is cut in it
#   wicket   the wicket door in the right leaf (hinged on the side away from the meeting stile),
#            with its raised sill under it, so he steps over it on his way out
#
# Coordinates (Blender, z up): the origin is on the ground in the middle of the gatehouse's front
# face; the front looks to -y (the game's model +z; the town turns it to face the road). The
# numbers below are the town builder's (core/src/town/gatehouse.rs): x here is minus its local x,
# y here is its local z minus GF. Keep the two in step.
#
#   node harness/blender.mjs run assets/prison_gate.py --port 9879            bake and export
#   node harness/blender.mjs run assets/prison_gate.py --port 9879 quick=1    unbaked previews
import sys, os, importlib, math
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hwm
importlib.reload(hwm)
import person_kit as pk
importlib.reload(pk)
from person_kit import PI, paint, zband
import bpy, bmesh
from mathutils import Vector, Matrix
import numpy as np

ARGS = globals().get("ARGS", {})
QUICK = bool(ARGS.get("quick", 0))
NAME = "prop_prisongate"

# ---- the plan (core/src/town/gatehouse.rs)
AR = 2.2            # half the arch's span (the opening is 4.4 m)
YS = 3.6            # the springing line; the crown is at YS + AR
GD = 2.4            # the gates stand this far back in the arch
GT = 0.13           # their thickness
RING = 0.75         # depth of the voussoirs on the face
REVEAL = 0.25       # depth of a window or door opening
TURRET_Y = -0.35    # the turrets' fronts stand forward of the main front
TURRET_X = 8.25     # their outer faces
WING_Y = 1.2        # the lodge wings' fronts stand back
SIDE_X = 8.0        # the main block's sides
SIDE_Y = 5.6        # where the side windows are
G0 = 0.1            # the forecourt's paving over the walls' foot (world::PAVE_Y)
DOOR = (-11.0, 1.1, 2.3)        # the visitors' door: middle (x), width, height
SIGN = (11.5, -1.4)             # the sign board's middle on the ground
BIN = (-12.9, 0.62)
k = None

RUST = (0.20, 0.065, 0.018)
GRIME = (0.10, 0.085, 0.06)


def stone_colour():
    """The mean colour of the prison stone as the game draws it (the photographic set's colour,
    already graded by tools/maps), so dressed stones made here sit in the photographed walling."""
    path = os.path.join(hwm.GAME, "surf_prison_stone.png")
    try:
        im = bpy.data.images.load(path)
        a = np.array(im.pixels[:], dtype=np.float32).reshape(-1, 4)[:, :3]
        bpy.data.images.remove(im)
        c = a.mean(axis=0)
        # (an 8-bit image's pixels are as stored, sRGB: the shader's colours are linear)
        return tuple(float(((x + 0.055) / 1.055) ** 2.4) for x in c)
    except Exception:
        return (0.21, 0.17, 0.12)


def rust(c, r, a=0.8, scale=14.0, thresh=0.55):
    return {"c": c, "r": r, "col": RUST, "a": a, "soft": 0.7, "noise": scale, "thresh": thresh, "width": 0.07}


def box(name, x0, x1, y0, y1, z0, z1, mat, bevel=0.0):
    x0, x1, y0, y1, z0, z1 = min(x0, x1), max(x0, x1), min(y0, y1), max(y0, y1), min(z0, z1), max(z0, z1)
    return k.box(name, (x1 - x0, y1 - y0, z1 - z0), ((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2), mat, bevel=bevel)


def prism(name, outline, y0, y1, mat):
    """A flat shape in the x-z plane (`outline`: a convex loop of (x, z)), from y0 back to y1."""
    bm = bmesh.new()
    f = [bm.verts.new((x, y0, z)) for x, z in outline]
    b = [bm.verts.new((x, y1, z)) for x, z in outline]
    n = len(outline)
    bm.faces.new(f)
    bm.faces.new(list(reversed(b)))
    for i in range(n):
        j = (i + 1) % n
        bm.faces.new((f[i], f[j], b[j], b[i]))
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    return k._add(name, bm, mat, smooth=False)


def stud(name, x, y, z, mat, s=0.045, h=0.022, face=-1):
    """A domed bolt head as a low pyramid on a face looking along y (`face` -1 front, +1 back)."""
    bm = bmesh.new()
    c = [bm.verts.new((x + dx * s / 2, y, z + dz * s / 2)) for dx, dz in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    t = bm.verts.new((x, y + face * h, z))
    for i in range(4):
        bm.faces.new((c[i], c[(i + 1) % 4], t))
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    bm.normal_update()
    # (the faces must look out of the leaf: flip them if they look in)
    bm.faces.ensure_lookup_table()
    if bm.faces[0].normal.y * face < 0:
        bmesh.ops.reverse_faces(bm, faces=list(bm.faces))
    return k._add(name, bm, mat, smooth=False)


def arc_z(x, r):
    return YS + math.sqrt(max(r * r - x * x, 0.0))


# ------------------------------------------------------------------------------------------------
def arch(stone, stone2, key):
    """The arch ring: thirteen voussoirs and a keystone, a little proud of the walling, their
    faces carried a hand's depth into the soffit; the imposts at the springing; the pintles."""
    r1, r2 = AR, AR + RING
    n = 13
    kw = 0.11      # half the keystone's angle
    span = (PI / 2 - kw)
    seg = 8
    for side in (-1, 1):
        for i in range(n // 2 + 1):
            a0, a1 = (i / 7) * span, ((i + 1) / 7) * span
            g = 0.006 / r1
            th = [a0 + g, a1 - g]
            pts = []
            for t in np.linspace(th[0], th[1], 3):
                pts.append((side * math.cos(t) * r1, YS + math.sin(t) * r1))
            for t in np.linspace(th[1], th[0], 3):
                pts.append((side * math.cos(t) * r2, YS + math.sin(t) * r2))
            m = stone if i % 2 == 0 else stone2
            prism("voussoir", pts, -0.035, 0.12, m)
    # the keystone: deeper, proud, a little splayed at the top
    pts = [(-math.sin(kw) * r1, YS + math.cos(kw) * r1), (math.sin(kw) * r1, YS + math.cos(kw) * r1),
           (math.sin(kw) * (r2 + 0.3) + 0.03, YS + r2 + 0.2), (-math.sin(kw) * (r2 + 0.3) - 0.03, YS + r2 + 0.2)]
    prism("keystone", pts, -0.075, 0.12, key)
    # imposts: a moulded band at the springing, on the face beside the arch and along each reveal
    for s in (-1, 1):
        box("impost", s * (AR - 0.06), s * (AR + 0.42), -0.06, 0.04, YS - 0.2, YS, stone)
        box("impost_rev", s * (AR - 0.06), s * AR, 0.04, GD - 0.02, YS - 0.2, YS, stone)
        box("impost_cap", s * (AR - 0.08), s * (AR + 0.45), -0.08, 0.02, YS - 0.03, YS + 0.02, stone)
    # the gate's pintles: iron blocks leaded into the reveals, two to a leaf
    iron = paint("iron_pintle", (0.03, 0.03, 0.028), [rust((0, GD, 1.0), (9, 0.4, 9), a=0.5)], rough=0.6, surf="iron")
    for s in (-1, 1):
        for z in (0.6, 2.6, 3.45):
            box("pintle", s * (AR - 0.07), s * AR, GD - 0.08, GD - 0.01, z - 0.09, z + 0.09, iron)


def leaf(part, side, paintm, strap, iron, wicket):
    """One leaf of the gates: `side` -1 the left (hinged at x = -AR), +1 the right. Steel sheet
    over timber, a flat-bar frame round its edge, three strap hinges, rows of bolt heads."""
    hx = side * AR
    k.set_part(part, (hx, GD + GT / 2, 0.0))
    r = AR - 0.03
    x_meet, x_hinge = side * 0.006, side * (AR - 0.03)
    # outline: bottom, meeting stile, the arch's curve over to the hinge stile, down
    pts = [(x_meet, 0.03), (x_hinge, 0.03)]
    for t in np.linspace(0.0, 1.0, 11):
        x = x_hinge + (x_meet - x_hinge) * (1 - math.cos(t * PI / 2))
        pts.append((x, arc_z(x, r)))
    if side > 0:
        pts = list(reversed(pts))
    prism("leaf", pts, GD, GD + GT, paintm)
    y = GD - 0.012
    # the frame: flat bars round the edge (the top as straight pieces along the curve)
    box("stile_hinge", min(x_hinge, x_hinge - side * 0.12), max(x_hinge, x_hinge - side * 0.12), y, GD, 0.03, YS - 0.02, strap)
    box("stile_meet", min(x_meet, x_meet + side * 0.13), max(x_meet, x_meet + side * 0.13), y - 0.004, GD, 0.03, arc_z(0.13, r) - 0.04, strap)
    box("bottom_rail", min(x_meet, x_hinge), max(x_meet, x_hinge), y, GD, 0.03, 0.25, strap)
    xs = [x_hinge + (x_meet - x_hinge) * (1 - math.cos(t * PI / 2)) for t in np.linspace(0.0, 1.0, 6)]
    for a, b in zip(xs, xs[1:]):
        za, zb = arc_z(a, r) - 0.075, arc_z(b, r) - 0.075
        c = Vector(((a + b) / 2, y + 0.006, (za + zb) / 2))
        ln = math.hypot(b - a, zb - za)
        ang = math.atan2(zb - za, b - a)
        k.box("top_rail", (ln + 0.01, 0.012, 0.09), c, strap, rot=(0, -ang, 0))
    # the strap hinges: long flat bars from the hinge across the leaf, ending in a spear point;
    # their knuckles round the pintles. On the right leaf the lowest is cut short by the wicket.
    for z in (0.6, 2.6, 3.45):
        x_end = side * (0.16 if not (wicket and z < 2.3) else 1.62)
        x0, x1 = min(hx, x_end), max(hx, x_end)
        box("strap", x0, x1, y - 0.006, GD - 0.006, z - 0.055, z + 0.055, strap)
        tip = [(x_end, z - 0.055), (x_end - side * 0.12, z), (x_end, z + 0.055)]
        prism("strap_tip", tip if side < 0 else list(reversed(tip)), y - 0.006, GD - 0.006, strap)
        k.cyl("knuckle", 0.034, 0.2, (side * (AR - 0.035), GD - 0.03, z), iron, segs=8)
        for xi in np.arange(0.25, abs(x_end - hx) - 0.1, 0.32):
            stud("bolt", hx - side * xi, y - 0.006, z, strap, s=0.04, h=0.018)
        if wicket and z < 2.3:
            # the rest of the strap on the far side of the wicket, to the meeting stile
            xm0, xm1 = side * 0.16, side * 0.52
            box("strap", min(xm0, xm1), max(xm0, xm1), y - 0.006, GD - 0.006, z - 0.055, z + 0.055, strap)
    # rows of bolt heads up the stiles
    for z in np.arange(0.45, YS - 0.1, 0.3):
        stud("bolt", x_hinge - side * 0.06, y, z, strap)
    for z in np.arange(0.45, arc_z(0.13, r) - 0.15, 0.3):
        stud("bolt", x_meet + side * 0.065, y - 0.004, z, strap)
    for xi in np.arange(0.3, AR - 0.25, 0.3):
        stud("bolt", hx - side * xi, y, 0.14, strap)
    if side < 0:
        # the lock: a heavy box lock on the meeting stile, with its keyhole and a drop bolt
        box("lock", side * 0.02, side * 0.36, y - 0.07, y, 1.05, 1.38, iron, bevel=0.006)
        box("keyhole", side * 0.16, side * 0.2, y - 0.075, y - 0.068, 1.12, 1.2, paint("keyhole", (0.005, 0.005, 0.005), rough=0.8))
        box("drop_bolt", side * 0.22, side * 0.26, y - 0.05, y - 0.01, 0.0, 0.9, iron)
        box("bolt_keep", side * 0.19, side * 0.29, y - 0.06, y, 0.62, 0.7, iron)


def wicket_door(paintm, strap, iron, dark):
    """The wicket in the right leaf, hinged on its side away from the meeting stile: a dark gap
    round it, its own small strap hinges, a lock with a handle, a spy hatch. Its raised sill is
    the leaf's own (the door starts 0.25 up)."""
    x0, x1, z0, z1 = 0.52, 1.44, 0.25, 2.22
    y = GD - 0.012
    # the gap round it, a little shadow line on the leaf's face (body: it belongs to the leaf's cut)
    k.set_part("gate_r")
    for a, b, c, d in ((x0 - 0.022, x0, z0, z1), (x1, x1 + 0.022, z0, z1), (x0 - 0.022, x1 + 0.022, z1, z1 + 0.022), (x0 - 0.022, x1 + 0.022, z0 - 0.022, z0)):
        box("wicket_gap", a, b, y - 0.003, y + 0.002, c, d, dark)
    k.set_part("wicket", (x1, GD, z0))
    box("wicket", x0, x1, y - 0.016, y + 0.001, z0, z1, paintm)
    for z in (0.5, 1.95):
        box("w_strap", x0 + 0.08, x1 + 0.02, y - 0.026, y - 0.016, z - 0.04, z + 0.04, strap)
        k.cyl("w_knuckle", 0.022, 0.12, (x1 + 0.03, y - 0.012, z), iron, segs=6)
    for z in np.arange(0.4, z1 - 0.1, 0.36):
        stud("bolt", x0 + 0.06, y - 0.016, z, strap, s=0.035, h=0.015)
    box("w_lock", x0 + 0.04, x0 + 0.2, y - 0.06, y - 0.016, 1.0, 1.22, iron, bevel=0.005)
    k.tube("w_handle", [(x0 + 0.12, y - 0.06, 1.05), (x0 + 0.12, y - 0.1, 1.05), (x0 + 0.28, y - 0.1, 1.05)], 0.013, iron, segs=6)
    box("w_hatch", 0.82, 1.14, y - 0.026, y - 0.016, 1.52, 1.66, strap, bevel=0.004)
    k.set_part("body")


def window(x, y, z0, w, h, stone, bars, glass, rot=0.0, slit=False):
    """A barred window in an opening of the town's walling: a dressed sill and lintel, dark glass at
    the back of the reveal, round bars set in it. `rot` turns it about z (pi/2: on a side wall
    facing +x)."""
    R = Matrix.Rotation(rot, 4, "Z")
    o = Vector((x, y, 0.0))

    def put(name, size, c, mat, bevel=0.0):
        p = o + (R @ Vector(c).to_4d()).to_3d()
        return k.box(name, size, p, mat, rot=(0, 0, rot), bevel=bevel)
    sw = 0.08 if slit else 0.12
    put("sill", (w + 2 * sw, 0.13, 0.11), (0, -0.03, z0 - 0.055), stone, 0.01)
    put("lintel", (w + 2 * sw + 0.06, 0.05, 0.24 if not slit else 0.14), (0, -0.02, z0 + h + (0.12 if not slit else 0.07)), stone)
    put("glass", (w + 0.02, 0.02, h + 0.02), (0, REVEAL - 0.012, z0 + h / 2), glass)
    nb = max(1, int(round(w / 0.14)))
    for i in range(nb):
        bx = -w / 2 + w * (i + 0.5) / nb
        p = o + (R @ Vector((bx, 0.08, z0 + h / 2)).to_4d()).to_3d()
        k.cyl("bar", 0.015, h + 0.06, p, bars, segs=6)
    if not slit and h > 0.8:
        put("bar_h", (w + 0.04, 0.03, 0.04), (0, 0.08, z0 + h * 0.5), bars)


def door(stone, step, doorm, steel, ink, blue, lampm, lensm):
    """The visitors' door in the left wing: a steel door set in the opening, a dressed surround
    with a flat hood, a stone step, a blue plaque over it and a bulkhead lamp."""
    x, w, h = DOOR
    y = WING_Y
    st = G0 + 0.17     # the step's top: the door's sill
    box("door", x - w / 2, x + w / 2, y + REVEAL - 0.06, y + REVEAL - 0.01, st, h, doorm, bevel=0.004)
    for z0, z1 in ((st + 0.2, 1.05), (1.2, 1.48)):
        box("door_panel", x - w / 2 + 0.12, x + w / 2 - 0.12, y + REVEAL - 0.07, y + REVEAL - 0.06, z0, z1, doorm, bevel=0.003)
    box("door_vision", x - 0.14, x + 0.14, y + REVEAL - 0.07, y + REVEAL - 0.055, 1.58, 1.9, paint("wired_glass", (0.06, 0.07, 0.07), rough=0.15, surf="glass"))
    box("door_handle_plate", x + w / 2 - 0.16, x + w / 2 - 0.1, y + REVEAL - 0.075, y + REVEAL - 0.06, 0.95, 1.2, steel)
    k.tube("door_handle", [(x + w / 2 - 0.13, y + REVEAL - 0.075, 1.12), (x + w / 2 - 0.13, y + REVEAL - 0.12, 1.12), (x + w / 2 - 0.27, y + REVEAL - 0.12, 1.12)], 0.012, steel, segs=6)
    box("kick_plate", x - w / 2 + 0.03, x + w / 2 - 0.03, y + REVEAL - 0.068, y + REVEAL - 0.06, st + 0.01, st + 0.2, steel)
    # the surround: jambs, a lintel with a small keystone, a hood on corbels
    for s in (-1, 1):
        box("jamb", x + s * w / 2, x + s * (w / 2 + 0.2), y - 0.05, y + 0.02, st, h, stone)
        box("corbel", x + s * (w / 2 + 0.1) - 0.07, x + s * (w / 2 + 0.1) + 0.07, y - 0.15, y, h + 0.12, h + 0.3, stone)
    box("door_lintel", x - w / 2 - 0.2, x + w / 2 + 0.2, y - 0.05, y + 0.02, h, h + 0.3, stone)
    box("door_key", x - 0.1, x + 0.1, y - 0.08, y, h - 0.02, h + 0.32, stone)
    box("hood", x - w / 2 - 0.3, x + w / 2 + 0.3, y - 0.24, y, h + 0.3, h + 0.4, stone, bevel=0.01)
    box("step", x - w / 2 - 0.3, x + w / 2 + 0.3, y - 0.42, y + REVEAL - 0.05, -0.3, st, step, bevel=0.012)
    # the plaque over the hood: white on blue
    box("plaque", x - 0.42, x + 0.42, y - 0.025, y, h + 0.52, h + 0.72, blue, bevel=0.004)
    pk.text_mesh("plaque_txt", "VISITORS", ink, (x, y - 0.027, h + 0.575), 0.11)
    # a bulkhead lamp over it all, its lens lit by the town after dark
    box("bulkhead", x - 0.15, x + 0.15, y - 0.1, y, h + 0.86, h + 1.06, lampm, bevel=0.02)
    box("bulkhead_lens", x - 0.12, x + 0.12, y - 0.104, y - 0.09, h + 0.88, h + 1.04, lensm)


def intercom(x, y, z, steel, black, rot=0.0, hood=True):
    """A stainless call panel: speaker grille, a button, a little label."""
    R = Matrix.Rotation(rot, 4, "Z")
    o = Vector((x, y, 0.0))

    def put(name, size, c, mat, bevel=0.0):
        p = o + (R @ Vector(c).to_4d()).to_3d()
        return k.box(name, size, p, mat, rot=(0, 0, rot), bevel=bevel)
    put("intercom", (0.2, 0.045, 0.32), (0, -0.0225, z + 0.16), steel, 0.006)
    put("grille", (0.12, 0.006, 0.1), (0, -0.046, z + 0.22), black)
    put("button", (0.05, 0.012, 0.05), (0, -0.05, z + 0.09), paint("button", (0.5, 0.42, 0.06), rough=0.3, surf="plastic"))
    if hood:
        put("intercom_hood", (0.24, 0.08, 0.02), (0, -0.04, z + 0.335), steel)


def cctv(x, y, z, yaw, tilt, white, black, steel):
    """A 1990s CCTV camera: a box housing under a sun shield on a wall bracket, looking along
    `yaw` (0 along -y, out of the front; positive turns it towards +x) and down by `tilt`."""
    s = 1 if x > 0 else -1
    # the plate on the turret's outer face, the arm out from it and forward
    box("cctv_plate", x, x + s * 0.025, y - 0.1, y + 0.1, z - 0.13, z + 0.13, steel)
    base = Vector((x + s * 0.02, y, z))
    out = Vector((s * 0.55, -0.83, 0.0))
    arm_end = base + out * 0.42 + Vector((0, 0, 0.08))
    k.tube("cctv_arm", [tuple(base), tuple(base + out * 0.2 + Vector((0, 0, 0.1))), tuple(arm_end)], 0.022, steel, segs=6)
    c = arm_end + Vector((0, 0, 0.1))
    # (a box along -y, turned: about x for the tilt down, then about z for the yaw)
    R = Matrix.Rotation(yaw, 3, "Z") @ Matrix.Rotation(tilt, 3, "X")
    k.box("cctv_body", (0.12, 0.36, 0.12), c, white, rot=(tilt, 0, yaw), bevel=0.008)
    k.box("cctv_shield", (0.17, 0.42, 0.012), c + R @ Vector((0, 0, 0.075)), white, rot=(tilt, 0, yaw))
    k.box("cctv_lens", (0.085, 0.01, 0.085), c + R @ Vector((0, -0.182, 0)), black, rot=(tilt, 0, yaw))


def flood(steel, lampm, lensm):
    """The floodlight over the gate: a lamp box on a bracket from the walling over the string
    course, aimed down at the gate's apron. The town lights its lens after dark."""
    c = Vector((0.0, -0.42, 7.05))
    tilt = math.radians(35)
    box("flood_plate", -0.14, 0.14, -0.03, 0.0, 7.1, 7.4, steel)
    k.tube("flood_arm", [(0.0, -0.02, 7.25), (0.0, -0.3, 7.2), (0.0, -0.42, 7.12)], 0.025, steel, segs=6)
    k.box("flood_body", (0.46, 0.2, 0.34), c, lampm, rot=(tilt, 0, 0), bevel=0.012)
    lens = c + Matrix.Rotation(tilt, 3, "X") @ Vector((0, -0.101, 0))
    k.box("flood_lens", (0.4, 0.008, 0.28), lens, lensm, rot=(tilt, 0, 0))


def sign(blue, white, grey):
    """The official board on two galvanised posts on the forecourt beside the gatehouse: white
    lettering on blue, a white border. Nothing on it but the name."""
    x, y = SIGN
    W, H, z0 = 2.5, 1.12, 1.15
    for s in (-1, 1):
        box("post", x + s * 0.95 - 0.04, x + s * 0.95 + 0.04, y + 0.03, y + 0.11, -0.4, z0 + H + 0.05, grey)
    box("board", x - W / 2, x + W / 2, y - 0.0, y + 0.03, z0, z0 + H, blue, bevel=0.006)
    box("board_back", x - W / 2 + 0.02, x + W / 2 - 0.02, y + 0.03, y + 0.045, z0 + 0.02, z0 + H - 0.02, grey)
    b, t = 0.045, 0.003
    for a, c, d, e in ((x - W / 2 + 0.06, x + W / 2 - 0.06, z0 + 0.06, z0 + 0.06 + b), (x - W / 2 + 0.06, x + W / 2 - 0.06, z0 + H - 0.06 - b, z0 + H - 0.06),
                       (x - W / 2 + 0.06, x - W / 2 + 0.06 + b, z0 + 0.06, z0 + H - 0.06), (x + W / 2 - 0.06 - b, x + W / 2 - 0.06, z0 + 0.06, z0 + H - 0.06)):
        box("border", a, c, y - t, y, d, e, white)
    pk.text_mesh("sign_l1", "HM Prison", white, (x, y - 0.004, z0 + 0.64), 0.30)
    pk.text_mesh("sign_l2", "North Sands", white, (x, y - 0.004, z0 + 0.22), 0.30)


def litter_bin(green, black, band):
    """A round steel litter bin on the forecourt by the visitors' door."""
    x, y = BIN
    k.lathe("bin", [(0.0, 0.0), (0.24, 0.0), (0.26, 0.05), (0.27, 0.78), (0.28, 0.8), (0.0, 0.8)], (x, y, G0), green, segs=12)
    k.lathe("bin_lid", [(0.0, 0.83), (0.29, 0.8), (0.29, 0.86), (0.18, 0.95), (0.0, 0.97)], (x, y, G0), green, segs=12)
    box("bin_mouth", x - 0.13, x + 0.13, y - 0.3, y - 0.2, G0 + 0.62, G0 + 0.74, black)
    k.lathe("bin_band", [(0.276, 0.5), (0.276, 0.58)], (x, y, G0), band, segs=12)


def build():
    global k
    k = pk.begin()
    k.skeleton = None       # rigid parts ("HWM2")
    k.bevel_r = 0.006
    pk.DEFAULT_SURF, pk.FOLD = "paint", 0.0
    sc = stone_colour()
    print("stone colour", sc)
    def tint(c, f):
        return tuple(min(1.0, v * f) for v in c)
    soot = [{"c": (0, 0, 9), "r": (30, 30, 4), "col": (0.05, 0.045, 0.04), "a": 0.35, "soft": 1.0, "noise": 3.0, "thresh": 0.45, "width": 0.3}]
    stone = paint("stone_dressed", tint(sc, 1.08), soot, mottle=0.25, mottle_scale=6.0, rough=0.85, surf="stone")
    stone2 = paint("stone_dressed2", tint(sc, 0.94), soot, mottle=0.25, mottle_scale=6.0, rough=0.85, surf="stone")
    key = paint("stone_key", tint(sc, 1.15), soot, mottle=0.2, mottle_scale=6.0, rough=0.85, surf="stone")
    step = paint("stone_step", tint(sc, 0.8), [zband(0.12, 0.2, (0.05, 0.05, 0.05), a=0.4, soft=0.5)], mottle=0.3, mottle_scale=8.0, rough=0.9, surf="stone")
    green = (0.008, 0.026, 0.016)
    gate_marks = [rust((0, GD, 0.0), (9, 1, 0.3), a=0.45, scale=12.0, thresh=0.62), {"c": (0, GD, 1.0), "r": (2, 1, 0.5), "col": (0.05, 0.05, 0.045), "a": 0.35, "soft": 1.0, "noise": 9.0, "thresh": 0.5, "width": 0.2},
                  rust((-AR, GD, 2.0), (0.2, 1, 2.5), a=0.3, scale=18.0, thresh=0.62)]
    paintm = paint("gate_paint", green, gate_marks, mottle=0.06, mottle_scale=12.0, wear=0.1, rough=0.45)
    strap = paint("gate_strap", tuple(v * 0.8 for v in green), gate_marks, mottle=0.08, mottle_scale=20.0, wear=0.2, rough=0.4)
    iron = paint("iron_black", (0.022, 0.022, 0.02), [rust((0, GD, 0.3), (9, 9, 0.6), a=0.5)], rough=0.55, surf="iron")
    dark = paint("gap_dark", (0.004, 0.004, 0.004), rough=0.9, surf="plain")
    bars = paint("bar_iron", (0.03, 0.03, 0.03), [rust((0, 0, 0), (40, 40, 40), a=0.45, scale=30.0, thresh=0.5)], rough=0.5, surf="iron")
    glass = paint("window_glass", (0.018, 0.022, 0.024), [{"c": (0, 0, 0), "r": (40, 40, 40), "col": GRIME, "a": 0.3, "soft": 0.3, "noise": 4.0, "thresh": 0.5, "width": 0.2}], mottle=0.1, rough=0.12, surf="glass")
    doorm = paint("door_steel_paint", (0.012, 0.02, 0.04), [rust((DOOR[0], WING_Y, 0.1), (0.7, 0.5, 0.25), a=0.5)], mottle=0.05, wear=0.1, rough=0.45)
    steel = paint("steel_brushed", (0.42, 0.43, 0.44), [{"c": (0, 0, 0), "r": (40, 40, 40), "col": GRIME, "a": 0.25, "soft": 0.3, "noise": 9.0, "thresh": 0.55, "width": 0.2}], mottle=0.12, rough=0.35, surf="metal")
    galv = paint("galv_post", (0.36, 0.37, 0.37), [zband(-0.4, 0.3, GRIME, a=0.5, soft=0.8)], mottle=0.25, mottle_scale=10.0, rough=0.55, surf="metal")
    black = paint("black_plastic", (0.012, 0.012, 0.013), rough=0.4, surf="plastic")
    white = paint("white_housing", (0.62, 0.62, 0.6), [{"c": (0, 0, 9), "r": (30, 30, 3), "col": GRIME, "a": 0.35, "soft": 1.0}], mottle=0.06, rough=0.4, surf="plastic")
    blue = paint("sign_blue", (0.012, 0.07, 0.3), [{"c": (0, 0, 2.0), "r": (30, 30, 0.6), "col": GRIME, "a": 0.15, "soft": 1.0}], mottle=0.04, rough=0.35)
    signw = paint("sign_white", (0.82, 0.83, 0.82), mottle=0.03, rough=0.35)
    lampm = paint("lamp_body", (0.06, 0.065, 0.07), mottle=0.1, rough=0.45, surf="metal")
    lensm = paint("lamp_lens", (0.7, 0.68, 0.6), rough=0.15, surf="glass")
    bin_green = paint("bin_green", (0.02, 0.06, 0.035), [zband(-0.1, 0.25, GRIME, a=0.5, soft=0.6)], mottle=0.08, wear=0.15, rough=0.5)
    bin_band = paint("bin_band", (0.5, 0.42, 0.08), mottle=0.1, rough=0.4)

    k.set_part("body")
    arch(stone, stone2, key)
    leaf("gate_l", -1, paintm, strap, iron, False)
    leaf("gate_r", 1, paintm, strap, iron, True)
    wicket_door(paintm, strap, iron, dark)
    k.set_part("body")
    # the windows: the main front (two low, four over the string course), the turrets' slits,
    # the wings, the main block's sides (these turned to look along +-x)
    for x in (-4.4, 4.4):
        window(x, 0.0, 1.5, 0.7, 1.1, stone, bars, glass)
    for x in (-4.4, -1.6, 1.6, 4.4):
        window(x, 0.0, 7.2, 0.8, 1.0, stone, bars, glass)
    for x in (-7.175, 7.175):
        for z0 in (4.0, 8.6):
            window(x, TURRET_Y, z0, 0.22, 1.0, stone, bars, glass, slit=True)
    window(11.1, WING_Y, 1.9, 0.9, 1.2, stone, bars, glass)
    window(-13.1, WING_Y, 1.9, 0.8, 1.2, stone, bars, glass)
    for s in (-1, 1):
        # the side walls: local +x of the window turned to run along +-y
        window(s * SIDE_X, SIDE_Y, 7.2, 0.8, 1.0, stone, bars, glass, rot=s * PI / 2)
    door(stone, step, doorm, steel, signw, blue, lampm, lensm)
    intercom(2.75, 0.0, 1.3, steel, black)
    intercom(DOOR[0] + 0.95 + 0.25, WING_Y, 1.25, steel, black, hood=False)
    cctv(-TURRET_X, TURRET_Y + 0.3, 6.3, math.radians(28), math.radians(20), white, black, steel)
    cctv(TURRET_X, TURRET_Y + 0.3, 6.3, math.radians(-24), math.radians(18), white, black, steel)
    flood(steel, lampm, lensm)
    sign(blue, signw, galv)
    litter_bin(bin_green, black, bin_band)

    views = (("front", (2.5, -26.0, 4.5), (0, 0, 3.8), 50), ("gate", (1.2, -7.5, 2.0), (0, 1.5, 2.6), 45), ("door", (-7.0, -6.0, 2.0), (-11.0, 1.0, 1.6), 45))
    res = (int(ARGS.get("w", 1100)), int(ARGS.get("h", 800)))
    grey = (0.3, 0.3, 0.3)
    if QUICK:
        return {"previews": k.previews(NAME + "_q", None, views, res=res, ground=grey, samples=16, sheet=2)[-1:]}
    tex = int(ARGS.get("tex", 2048))
    r = k.finish(NAME, tex=tex, ao_strength=0.8, margin=0.003, bake_margin=6, previews=views, sharp=40, res=res, ground=grey, sheet=2,
                 density={"gate_l": 1.5, "gate_r": 1.5, "wicket": 1.5}, maps=True, maps_view=False)
    return {"tris": r["total_tris"], "parts": {p: s["tris"] for p, s in r["parts"].items()}, "tex": tex, "sheet": r["previews"][-1], "bake_seconds": r["bake_seconds"]}


result = build()
