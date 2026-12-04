# Skelby Town Hall: the whole building as one baked model. Exported to
# game/assets/prop_townhall.{hwm,json,png} (and the maps), placed whole by
# `map/src/town/places/townhall.rs`, which adds only what must be lit or lettered (the four clock
# dials, the box office's sign and posters: the generated texture `townhall`), the solid boxes
# and the far stand-in. A late-Victorian French Gothic hall of no town in particular, as it stood
# in the late 1990s: soot-dark sandstone, steep green slate, a clock tower on the corner. All our
# own design to docs/townhall/MODEL_BRIEF.md: no name, arms, motto, date or inscription on it.
#
# How it is made. The building is put together from modules, each built and baked once and then
# set down as many times as it is needed (`put`), the copies sharing the module's place in the
# atlas: six hall bays share one bay's texels, the tower's four faces one face's. So one 2048
# atlas gives the fronts about twice the texels a whole unwrap would. The exported file is the
# whole building all the same (every copy written out), in three parts by how far off they are
# drawn:
#   body   the masses: walls, roofs, the tower, the porch, windows, buttresses, the fleche
#   mid    drawn to 200 m: the figures and their niches, cresting, pinnacle tops, lamps, pots
#   fine   drawn to 85 m: railings, crockets, gate bars, boards, brackets, the flagpole
#
# Coordinates (Blender, z up): the origin is on the ground at the middle of the site's line of
# the hall's front wall; the front looks to -y (the game's model +z; the town turns it to face the
# road); x is east. z = 0 is the lowest ground under the building (its east side: the tower's
# foot, the box office, the carriage arch); the ground climbs about 1.7 m to the west end and
# buries the foot of the walls there. In the site's frame (`places/townhall.rs`) x is minus this
# x and z is this y - 24. Keep the two in step.
#
#   harness/remote.sh blender run assets/town_hall.py            bake and export
#   harness/remote.sh blender run assets/town_hall.py quick=1    unbaked previews of the masses
import sys, os, importlib, math, struct, json
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hwm
importlib.reload(hwm)
import person_kit as pk
importlib.reload(pk)
from person_kit import PI, paint, hexc
import bpy, bmesh
from mathutils import Vector, Matrix
import numpy as np

ARGS = globals().get("ARGS", {})
QUICK = bool(ARGS.get("quick", 0))
NAME = "prop_townhall"
k = None

# ---- the plan (map/src/town/places/townhall.rs: keep the two in step)
HALL = (-17.0, 13.0, 0.0, 16.0)         # the hall: x0, x1, y0, y1
HC = -2.0                               # its middle: the porch, the gable, the fleche
EAVES, RIDGE = 13.0, 22.6
PAV_W, PAV_E = (-25.0, -17.0), (13.0, 21.0)     # the pavilions' x; their y is -0.6 to 16.6
PAV_Y = (-0.6, 16.6)
PAV_EAVES, PAV_TOP = 14.0, 21.5
TOWER = (24.75, 0.75)                   # the tower's middle; 8.5 m square
TH = 4.25
WING_Y = (16.6, 44.0)                   # the office wings and the rear range
REAR_Y = 32.0
OFF_EAVES, OFF_RIDGE = 9.5, 14.0
FOOT = -0.3                             # the walls go this far under z = 0
# the clock: each dial's middle is this high and stands this proud of the tower's face
DIAL_Z, DIAL_R, DIAL_PROUD = 32.6, 1.2, 0.07
# the box office on the east pavilion's east side: its middle along the wall (y), how far its
# front stands out; the sign's and the posters' middles (along, up) and sizes in its own frame
BOX_Y, BOX_OUT = 10.5, 1.0
BOX_SIGN = (0.0, 2.6, 3.0, 0.5)
BOX_POSTERS = ((-2.5, 1.62), (-1.7, 1.62), (1.25, 1.62))
POSTER = (0.6, 0.85)

STONE, CRUST, WASH, NEW = 0x4a4038, 0x2b2623, 0x7a6a55, 0xa08a66
# how much darker than the brief's swatches the stone is baked: the game's daylight lifts them,
# and at the swatches' own values the sunlit front came out the colour of milk chocolate
DARK = 0.5
SLATE, LEAD, IRON, RUST = 0x4f5853, 0x7d8286, 0x1f2420, 0x6a3a22
PALE, SASH, GLASS, LEADED, OAK, PIGEON = 0xd8d2bd, 0xd9d4c4, 0x1c2226, 0x3a4448, 0x3b2a1e, 0xcfcabb

INST = []       # (module, matrix): where each module is set down; the first is where it is baked
MODS = {}


def put(name, x, y, turn=0, mirror=False, sx=1.0, z=0.0):
    """Sets module `name` down with its origin at (x, y, z), turned `turn` quarter turns
    anticlockwise from above (a wall module's face looks to -y, its x runs to the right of whoever
    faces it: turn -1 looks west, 1 east, 2 north), mirrored in its own x or stretched along it."""
    m = Matrix.Translation(Vector((x, y, z))) @ Matrix.Rotation(turn * PI / 2, 4, "Z") @ Matrix.Diagonal((-sx if mirror else sx, 1.0, 1.0, 1.0))
    INST.append((name, m))


def newell(p):
    n = Vector((0.0, 0.0, 0.0))
    for i in range(len(p)):
        a, b = p[i], p[(i + 1) % len(p)]
        n += Vector(((a.y - b.y) * (a.z + b.z), (a.z - b.z) * (a.x + b.x), (a.x - b.x) * (a.y + b.y)))
    return n


def arch_pts(a, b, zs, rise, n=5):
    """A pointed arch from (a, zs) up to its apex and down to (b, zs), as (x, z) points: two arcs
    struck from the springing line (rise >= half the span; equal, a round arch)."""
    h = (b - a) / 2
    xm = (a + b) / 2
    r = (h * h + rise * rise) / (2 * h)
    th = math.asin(min(1.0, rise / r))
    left = [(a + r - r * math.cos(th * i / n), zs + r * math.sin(th * i / n)) for i in range(n + 1)]
    left[-1] = (xm, zs + rise)
    return left + [(2 * xm - x, z) for x, z in reversed(left[:-1])]


def octo(cx, cy, across, n=8):
    r = across / 2 / math.cos(PI / n)
    return [(cx + r * math.cos(PI / n + i * 2 * PI / n), cy + r * math.sin(PI / n + i * 2 * PI / n)) for i in range(n)]


class Mod:
    """A module being built, in its own frame. Everything goes through `face`, which turns each
    polygon to look the way it is told, so the pieces can be written without minding their winding
    and built in a turned or mirrored sub-frame (`sub`)."""

    def __init__(self, name, dens=1.0):
        self.name, self.dens = name, dens
        self.M0 = next(m for n, m in INST if n == name)
        self.bms = {}
        self.lod = "b"
        self.stack = [Matrix.Identity(4)]
        MODS[name] = self

    def sub(self, x=0.0, y=0.0, z=0.0, turn=0.0, mirror=False):
        self.stack.append(self.stack[-1] @ Matrix.Translation(Vector((x, y, z))) @ Matrix.Rotation(turn * PI / 2, 4, "Z") @ Matrix.Diagonal((-1.0 if mirror else 1.0, 1.0, 1.0, 1.0)))

    def pop(self):
        self.stack.pop()

    def face(self, pts, mat, toward=None, lod=None, lp=None):
        M = self.stack[-1]
        P = [M @ Vector(p) for p in pts]
        L = [Vector(q) for q in lp] if lp is not None else [p.copy() for p in P]
        if toward is not None:
            if newell(P).dot(M.to_3x3() @ Vector(toward)) < 0:
                P.reverse()
                L.reverse()
        key = (lod or self.lod, mat.name)
        if key not in self.bms:
            bm = bmesh.new()
            self.bms[key] = (bm, bm.verts.layers.float_vector.new("lp"), mat)
        bm, lay, _ = self.bms[key]
        vs = []
        for p, q in zip(P, L):
            v = bm.verts.new(p)
            v[lay] = q
            vs.append(v)
        try:
            bm.faces.new(vs)
        except ValueError:
            pass

    # ---- pieces
    def box(self, x0, x1, y0, y1, z0, z1, mat, skip="", lod=None):
        """A box; `skip` leaves faces out: f (front, -y) b l (-x) r u d."""
        x0, x1, y0, y1, z0, z1 = min(x0, x1), max(x0, x1), min(y0, y1), max(y0, y1), min(z0, z1), max(z0, z1)
        F = {"f": ([(x0, y0, z0), (x1, y0, z0), (x1, y0, z1), (x0, y0, z1)], (0, -1, 0)),
             "b": ([(x0, y1, z0), (x1, y1, z0), (x1, y1, z1), (x0, y1, z1)], (0, 1, 0)),
             "l": ([(x0, y0, z0), (x0, y1, z0), (x0, y1, z1), (x0, y0, z1)], (-1, 0, 0)),
             "r": ([(x1, y0, z0), (x1, y1, z0), (x1, y1, z1), (x1, y0, z1)], (1, 0, 0)),
             "u": ([(x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)], (0, 0, 1)),
             "d": ([(x0, y0, z0), (x1, y0, z0), (x1, y1, z0), (x0, y1, z0)], (0, 0, -1))}
        for c, (pts, n) in F.items():
            if c not in skip:
                self.face(pts, mat, n, lod)

    def wall(self, x0, x1, z0, z1, mat, y=0.0, holes=(), reveal=0.3, lod=None):
        """A wall face in the plane `y` looking to -y, with openings (a, b, c, d, zs): each from
        x a to b and z c to d, lined `reveal` deep; with zs, its head is a pointed arch sprung
        from zs to its top at d."""
        xs = sorted(set([x0, x1] + [h[0] for h in holes] + [h[1] for h in holes]))
        zs_ = sorted(set([z0, z1] + [h[2] for h in holes] + [h[3] for h in holes]))
        for i in range(len(xs) - 1):
            for j in range(len(zs_) - 1):
                cx, cz = (xs[i] + xs[i + 1]) / 2, (zs_[j] + zs_[j + 1]) / 2
                if any(h[0] < cx < h[1] and h[2] < cz < h[3] for h in holes):
                    continue
                self.face([(xs[i], y, zs_[j]), (xs[i + 1], y, zs_[j]), (xs[i + 1], y, zs_[j + 1]), (xs[i], y, zs_[j + 1])], mat, (0, -1, 0), lod)
        yb = y + reveal
        for h in holes:
            a, b, c, d = h[:4]
            zs = h[4] if len(h) > 4 else None
            top = d if zs is None else zs
            self.face([(a, y, c), (a, yb, c), (a, yb, top), (a, y, top)], mat, (1, 0, 0), lod)
            self.face([(b, y, c), (b, yb, c), (b, yb, top), (b, y, top)], mat, (-1, 0, 0), lod)
            self.face([(a, y, c), (b, y, c), (b, yb, c), (a, yb, c)], mat, (0, 0, 1), lod)
            if zs is None:
                self.face([(a, y, d), (b, y, d), (b, yb, d), (a, yb, d)], mat, (0, 0, -1), lod)
            else:
                pts = arch_pts(a, b, zs, d - zs)
                n = len(pts) // 2
                xm = (a + b) / 2
                self.face([(a, y, d)] + [(p[0], y, p[1]) for p in pts[:n + 1]], mat, (0, -1, 0), lod)
                self.face([(b, y, d)] + [(p[0], y, p[1]) for p in pts[n:]], mat, (0, -1, 0), lod)
                for p, q in zip(pts, pts[1:]):
                    mid = ((p[0] + q[0]) / 2, (p[1] + q[1]) / 2)
                    self.face([(p[0], y, p[1]), (p[0], yb, p[1]), (q[0], yb, q[1]), (q[0], y, q[1])], mat, (xm - mid[0], 0, zs - mid[1]), lod)

    def arch_band(self, a, b, zs, rise, w, y0, y1, mat, lod=None, k_out=1.25, n=5):
        """A moulding `w` wide round a pointed arch, its face at y0 and the wall at y1."""
        P = arch_pts(a, b, zs, rise, n)
        Q = arch_pts(a - w, b + w, zs, rise + w * k_out, n)
        xm = (a + b) / 2
        for i in range(len(P) - 1):
            p, p2, q, q2 = P[i], P[i + 1], Q[i], Q[i + 1]
            self.face([(p[0], y0, p[1]), (p2[0], y0, p2[1]), (q2[0], y0, q2[1]), (q[0], y0, q[1])], mat, (0, -1, 0), lod)
            mid = ((q[0] + q2[0]) / 2, (q[1] + q2[1]) / 2)
            self.face([(q[0], y0, q[1]), (q2[0], y0, q2[1]), (q2[0], y1, q2[1]), (q[0], y1, q[1])], mat, (mid[0] - xm, 0, mid[1] - zs + 0.3), lod)
            mid = ((p[0] + p2[0]) / 2, (p[1] + p2[1]) / 2)
            self.face([(p[0], y0, p[1]), (p2[0], y0, p2[1]), (p2[0], y1, p2[1]), (p[0], y1, p[1])], mat, (xm - mid[0], 0, zs - mid[1] - 0.3), lod)

    def prism_z(self, outline, z0, z1, mat, top=True, bottom=False, top_outline=None, skip=None, lod=None):
        """An upright prism on a convex outline [(x, y)]; `top_outline` tapers it; `skip(x, y)`
        leaves out the sides whose middle it is true of."""
        t = top_outline or outline
        cx, cy = sum(p[0] for p in outline) / len(outline), sum(p[1] for p in outline) / len(outline)
        n = len(outline)
        for i in range(n):
            p, q, p2, q2 = outline[i], outline[(i + 1) % n], t[i], t[(i + 1) % n]
            mx, my = (p[0] + q[0]) / 2, (p[1] + q[1]) / 2
            if skip and skip(mx, my):
                continue
            self.face([(p[0], p[1], z0), (q[0], q[1], z0), (q2[0], q2[1], z1), (p2[0], p2[1], z1)], mat, (mx - cx, my - cy, 0.0), lod)
        if top:
            self.face([(p[0], p[1], z1) for p in t], mat, (0, 0, 1), lod)
        if bottom:
            self.face([(p[0], p[1], z0) for p in outline], mat, (0, 0, -1), lod)

    def cone_z(self, outline, z0, apex, mat, skip=None, lod=None):
        cx, cy = sum(p[0] for p in outline) / len(outline), sum(p[1] for p in outline) / len(outline)
        n = len(outline)
        for i in range(n):
            p, q = outline[i], outline[(i + 1) % n]
            mx, my = (p[0] + q[0]) / 2, (p[1] + q[1]) / 2
            if skip and skip(mx, my):
                continue
            self.face([(p[0], p[1], z0), (q[0], q[1], z0), apex], mat, (mx - cx, my - cy, 0.3), lod)

    def prism_y(self, outline, y0, y1, mat, front=True, back=False, skip=None, lod=None):
        """A convex shape [(x, z)] in the x-z plane from y0 back to y1; `skip(x, z)` leaves out
        the sides whose middle it is true of."""
        cx, cz = sum(p[0] for p in outline) / len(outline), sum(p[1] for p in outline) / len(outline)
        n = len(outline)
        if front:
            self.face([(p[0], y0, p[1]) for p in outline], mat, (0, -1, 0), lod)
        if back:
            self.face([(p[0], y1, p[1]) for p in outline], mat, (0, 1, 0), lod)
        for i in range(n):
            p, q = outline[i], outline[(i + 1) % n]
            mx, mz = (p[0] + q[0]) / 2, (p[1] + q[1]) / 2
            if skip and skip(mx, mz):
                continue
            self.face([(p[0], y0, p[1]), (q[0], y0, q[1]), (q[0], y1, q[1]), (p[0], y1, p[1])], mat, (mx - cx, 0.0, mz - cz), lod)

    def lathe(self, profile, cx, cy, mat, segs=8, sy=1.0, lod=None):
        """A turned shape: (radius, z) spun round the upright through (cx, cy), `sy` its depth."""
        ring = lambda r, z: [(cx + r * math.cos(i * 2 * PI / segs), cy + sy * r * math.sin(i * 2 * PI / segs), z) for i in range(segs)]
        for (r0, z0), (r1, z1) in zip(profile, profile[1:]):
            a, b = ring(r0, z0), ring(r1, z1)
            for i in range(segs):
                j = (i + 1) % segs
                pts = [a[i], a[j], b[j], b[i]]
                if r1 < 1e-4:
                    pts = [a[i], a[j], b[i]]
                elif r0 < 1e-4:
                    pts = [a[i], b[j], b[i]]
                mx, my = (a[i][0] + a[j][0] + b[i][0] + b[j][0]) / 4 - cx, (a[i][1] + a[j][1] + b[i][1] + b[j][1]) / 4 - cy
                self.face(pts, mat, (mx, my, (r0 - r1) * 2.0 if z1 > z0 else (r1 - r0) * 2.0), lod)

    def panel(self, x0, x1, z0, z1, y, mat, lod=None, n=1.0):
        """A flat panel looking to -y whose material is drawn in its own (u, v): the sashes of a
        window, a run of `n` blind arches."""
        self.face([(x0, y, z0), (x1, y, z0), (x1, y, z1), (x0, y, z1)], mat, (0, -1, 0), lod, lp=[(0, 0, 0), (n, 0, 0), (n, 0, 1), (0, 0, 1)])

    def flush(self):
        for (lod, _), (bm, _, mat) in self.bms.items():
            me = bpy.data.meshes.new(self.name + "_" + lod)
            # the pieces of one surface joined at their corners, so that a wall unwraps as a
            # wall and not as its hundred rectangles
            bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-4)
            bm.normal_update()
            bm.to_mesh(me)
            bm.free()
            for p in me.polygons:
                p.use_smooth = True
            me.materials.append(mat)
            ob = bpy.data.objects.new(self.name + "_" + lod, me)
            ob.matrix_world = self.M0
            k.scene.collection.objects.link(ob)
            k.objs.append((ob, self.name + "." + lod))
        self.bms = {}


# ------------------------------------------------------------------------------------------------
# materials
# ------------------------------------------------------------------------------------------------
def _new(name, rough):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    nt.nodes["Principled BSDF"].inputs["Roughness"].default_value = rough
    return m, nt, nt.nodes["Principled BSDF"]


def _rgb(nt, c):
    n = nt.nodes.new("ShaderNodeRGB")
    n.outputs[0].default_value = (c[0], c[1], c[2], 1.0)
    return n.outputs[0]


def _lp(nt):
    """The module's own coordinates of a point (the attribute `Mod.face` writes): x, y, z."""
    at = nt.nodes.new("ShaderNodeAttribute")
    at.attribute_name = "lp"
    sep = nt.nodes.new("ShaderNodeSeparateXYZ")
    nt.links.new(at.outputs["Vector"], sep.inputs[0])
    return sep.outputs


def _courses(nt, along, up, length, height, joint=0.014):
    co = nt.nodes.new("ShaderNodeCombineXYZ")
    nt.links.new(along, co.inputs[0])
    nt.links.new(up, co.inputs[1])
    br = nt.nodes.new("ShaderNodeTexBrick")
    br.offset = 0.5
    for key, v in (("Scale", 1.0), ("Mortar Size", joint), ("Mortar Smooth", 0.3), ("Bias", 0.0), ("Brick Width", length), ("Row Height", height)):
        br.inputs[key].default_value = v
    br.inputs["Color1"].default_value = (0.0, 0.0, 0.0, 1.0)
    br.inputs["Color2"].default_value = (1.0, 1.0, 1.0, 1.0)
    br.inputs["Mortar"].default_value = (0.5, 0.5, 0.5, 1.0)
    nt.links.new(co.outputs[0], br.inputs["Vector"])
    bw = nt.nodes.new("ShaderNodeRGBToBW")
    nt.links.new(br.outputs["Color"], bw.inputs[0])
    return bw.outputs[0], br.outputs["Fac"]


def _grime(nt, out, soot=1.0, wash=1.0, algae=True, high=None):
    """The grime of the 1990s on a colour: soot crusted wherever the rain never reaches (under
    every projection, in every reveal: painted from how closed in a point is), pale streaks where
    it runs and on the tops of things, green at the foot; `high` = (z0, z1, amount) darkens it
    with height (the tower above the roofs is the darkest stone on the building)."""
    P = k._pos(nt)
    washed, crust = tuple(v * DARK * 1.15 for v in hexc(WASH)), tuple(v * 0.6 for v in hexc(CRUST))
    out = k._mix(nt, out, washed, k._range(nt, k._noise(nt, P, 2.4, 3.0, stretch=(1.0, 1.0, 0.035)), 0.57, 0.74, 0.0, 0.45 * wash))
    geo = nt.nodes["geo"]
    sn = nt.nodes.new("ShaderNodeSeparateXYZ")
    nt.links.new(geo.outputs["Normal"], sn.inputs[0])
    out = k._mix(nt, out, washed, k._range(nt, sn.outputs["Z"], 0.35, 0.9, 0.0, 0.6 * wash))
    ao = nt.nodes.new("ShaderNodeAmbientOcclusion")
    ao.samples = 12
    ao.inputs["Distance"].default_value = 1.5
    out = k._mix(nt, out, crust, k._range(nt, ao.outputs["AO"], 0.93, 0.5, 0.0, 0.92 * soot))
    sp = nt.nodes.new("ShaderNodeSeparateXYZ")
    nt.links.new(P, sp.inputs[0])
    if high:
        out = k._mix(nt, out, crust, k._range(nt, sp.outputs["Z"], high[0], high[1], 0.0, high[2]))
    if algae:
        a = k._m(nt, "MULTIPLY", k._range(nt, sp.outputs["Z"], 0.1, 1.5, 0.5, 0.0), k._range(nt, k._noise(nt, P, 2.5, 3.0), 0.42, 0.62, 0.0, 1.0))
        out = k._mix(nt, out, hexc(0x3e4a2e), a)
    return out


def stone_mat(name, base, soot=1.0, wash=1.0, course=True, high=None, tint=1.0):
    """Sooted sandstone ashlar: courses a foot high, each stone its own shade, fine joints."""
    m, nt, b = _new(name, 0.86)
    P = k._pos(nt)
    out = _rgb(nt, tuple(v * tint * DARK for v in hexc(base)))
    out = k._scale(nt, out, k._range(nt, k._noise(nt, P, 0.3, 4.0), 0.3, 0.7, 0.72, 1.2))
    out = k._scale(nt, out, k._range(nt, k._noise(nt, P, 7.0, 3.0), 0.3, 0.7, 0.9, 1.1))
    if course:
        lp = _lp(nt)
        shade, joint = _courses(nt, k._m(nt, "ADD", lp["X"], lp["Y"]), lp["Z"], 0.74, 0.345)
        out = k._scale(nt, out, k._range(nt, shade, 0.0, 1.0, 0.8, 1.16))
        # now and then a stone replaced
        out = k._mix(nt, out, tuple(v * DARK for v in hexc(NEW)), k._range(nt, shade, 0.988, 0.994, 0.0, 0.4))
        out = k._mix(nt, out, tuple(v * 0.6 for v in hexc(CRUST)), k._m(nt, "MULTIPLY", joint, 0.75))
        k._relief[nt.as_pointer()] = [(joint, -3.0)]
    out = _grime(nt, out, soot, wash, high=high)
    nt.links.new(out, b.inputs["Base Color"])
    k.mats[name] = m
    k.surface(m, "stone", bevel=0.012)
    return m


def slate_mat(name, along_y=False):
    """Green-grey slate in courses, lichen on it, soot in the laps."""
    m, nt, b = _new(name, 0.5)
    P = k._pos(nt)
    lp = _lp(nt)
    shade, joint = _courses(nt, lp["Y" if along_y else "X"], lp["Z"], 0.3, 0.2, joint=0.02)
    out = _rgb(nt, tuple(v * 0.7 for v in hexc(SLATE)))
    out = k._scale(nt, out, k._range(nt, shade, 0.0, 1.0, 0.74, 1.22))
    out = k._scale(nt, out, k._range(nt, k._noise(nt, P, 0.5, 3.0), 0.3, 0.7, 0.8, 1.15))
    out = k._mix(nt, out, (0.012, 0.012, 0.011), k._m(nt, "MULTIPLY", joint, 0.8))
    out = k._mix(nt, out, hexc(0x8d8f5e), k._range(nt, k._noise(nt, P, 5.0, 4.0), 0.62, 0.72, 0.0, 0.5))
    out = k._mix(nt, out, hexc(CRUST), k._range(nt, k._noise(nt, P, 1.6, 3.0, stretch=(1.0, 1.0, 0.1)), 0.5, 0.75, 0.0, 0.4))
    nt.links.new(out, b.inputs["Base Color"])
    k._relief[nt.as_pointer()] = [(joint, -2.5)]
    k.mats[name] = m
    k.surface(m, "stone", bevel=0.0)
    return m


def panel_mat(name, frame, glass, bw=0.1, bh=0.045, rail=0.03, bar=0.0, lattice=False):
    """A window in one panel: a painted frame round dark glass, a meeting rail across it, a
    glazing bar up it; with `lattice`, leaded lights. Drawn in the panel's own (u, v)."""
    m, nt, b = _new(name, 0.12)
    lp = _lp(nt)
    du = k._m(nt, "ABSOLUTE", k._m(nt, "SUBTRACT", lp["X"], 0.5))
    dv = k._m(nt, "ABSOLUTE", k._m(nt, "SUBTRACT", lp["Z"], 0.5))
    f = k._m(nt, "MAXIMUM", k._m(nt, "GREATER_THAN", du, 0.5 - bw), k._m(nt, "GREATER_THAN", dv, 0.5 - bh))
    if rail > 0:
        f = k._m(nt, "MAXIMUM", f, k._m(nt, "LESS_THAN", dv, rail))
    if bar > 0:
        f = k._m(nt, "MAXIMUM", f, k._m(nt, "LESS_THAN", du, bar))
    P = k._pos(nt)
    g = k._scale(nt, _rgb(nt, hexc(glass)), k._range(nt, k._noise(nt, P, 3.0, 3.0), 0.3, 0.7, 0.7, 1.35))
    if lattice:
        sp = nt.nodes.new("ShaderNodeSeparateXYZ")
        nt.links.new(P, sp.inputs[0])
        s = k._m(nt, "ADD", sp.outputs["X"], sp.outputs["Y"])
        l1 = k._m(nt, "ABSOLUTE", k._m(nt, "SUBTRACT", k._m(nt, "FRACT", k._m(nt, "MULTIPLY", k._m(nt, "ADD", s, sp.outputs["Z"]), 4.0)), 0.5))
        l2 = k._m(nt, "ABSOLUTE", k._m(nt, "SUBTRACT", k._m(nt, "FRACT", k._m(nt, "MULTIPLY", k._m(nt, "SUBTRACT", s, sp.outputs["Z"]), 4.0)), 0.5))
        lead = k._m(nt, "GREATER_THAN", k._m(nt, "MAXIMUM", l1, l2), 0.44)
        g = k._mix(nt, g, hexc(0x15181a), k._m(nt, "MULTIPLY", lead, 0.8))
    fc = k._scale(nt, _rgb(nt, hexc(frame)), k._range(nt, k._noise(nt, P, 9.0, 3.0), 0.3, 0.7, 0.7, 1.05))
    nt.links.new(k._mix(nt, g, fc, f), b.inputs["Base Color"])
    k._relief[nt.as_pointer()] = [(f, 10.0)]
    k._gloss[nt.as_pointer()] = [(f, 0.45, "add")]
    k.mats[name] = m
    k.surface(m, "glass")
    return m


def arcade_mat(name, base, shape="arch", aspect=1.0, r=0.3, soot=1.0, high=None, tint=1.0):
    """Stone with a run of blind openings cut in it, dark: pointed arches, or round piercings
    (`aspect`: one opening's width over the band's height). Drawn in the panel's (u, v)."""
    m, nt, b = _new(name, 0.86)
    P = k._pos(nt)
    out = _rgb(nt, tuple(v * tint * DARK for v in hexc(base)))
    out = k._scale(nt, out, k._range(nt, k._noise(nt, P, 0.3, 4.0), 0.3, 0.7, 0.75, 1.18))
    out = _grime(nt, out, soot, 1.0, algae=False, high=high)
    lp = _lp(nt)
    du = k._m(nt, "ABSOLUTE", k._m(nt, "SUBTRACT", k._m(nt, "FRACT", lp["X"]), 0.5))
    v = lp["Z"]
    if shape == "arch":
        t = k._range(nt, v, 0.5, 0.94, 0.0, 1.0)
        half = k._m(nt, "MULTIPLY_ADD", k._m(nt, "MULTIPLY", t, t), -0.33, 0.33)
        inside = k._m(nt, "MULTIPLY", k._m(nt, "LESS_THAN", du, half), k._m(nt, "GREATER_THAN", v, 0.1))
    else:
        dx = k._m(nt, "MULTIPLY", du, aspect)
        dy = k._m(nt, "SUBTRACT", v, 0.5)
        inside = k._m(nt, "LESS_THAN", k._m(nt, "ADD", k._m(nt, "MULTIPLY", dx, dx), k._m(nt, "MULTIPLY", dy, dy)), r * r)
    out = k._mix(nt, out, (0.006, 0.006, 0.006), k._m(nt, "MULTIPLY", inside, 0.93))
    nt.links.new(out, b.inputs["Base Color"])
    k._relief[nt.as_pointer()] = [(inside, -25.0)]
    k.mats[name] = m
    k.surface(m, "stone", bevel=0.012)
    return m


class M:
    """The materials (filled by `materials`)."""


def materials():
    high = (16.0, 40.0, 0.55)
    M.stone = stone_mat("stone_wall", STONE)
    M.tower = stone_mat("stone_tower", STONE, high=high, tint=0.9)
    M.plain = stone_mat("stone_plain", STONE, course=False)
    M.tplain = stone_mat("stone_tplain", STONE, course=False, high=high, tint=0.9)
    M.figure = stone_mat("stone_figure", 0x6a5d4c, soot=0.8, wash=1.4, course=False)
    M.spire = stone_mat("stone_spire", 0x4c4a44, course=True, high=(30.0, 44.0, 0.35), tint=0.9)
    M.slate = slate_mat("slate_x")
    M.slate_y = slate_mat("slate_y", along_y=True)
    M.arch = arcade_mat("stone_arcade", STONE)
    M.tarch = arcade_mat("stone_tarcade", STONE, high=high, tint=0.9)
    M.round = arcade_mat("stone_round", STONE, "round", aspect=1.0, r=0.3)
    M.dentil = arcade_mat("stone_dentil", STONE, "round", aspect=0.7, r=0.34)
    grime = [{"c": (0, 0, 0), "r": (99, 99, 99), "col": hexc(CRUST), "a": 0.3, "soft": 0.3, "noise": 3.0, "thresh": 0.5, "width": 0.2}]
    M.dark = paint("gap_dark", (0.004, 0.004, 0.004), rough=0.95, surf="plain")
    M.louvre = paint("louvre_slat", hexc(0x2a2c2a), grime, mottle=0.2, mottle_scale=20.0, rough=0.8, surf="paint_wood")
    M.lead = paint("lead_sheet", hexc(LEAD), [{"c": (0, 0, 0), "r": (99, 99, 99), "col": hexc(0xd9d7cf), "a": 0.35, "soft": 0.3, "noise": 1.8, "thresh": 0.55, "width": 0.12, "stretch": (1.0, 1.0, 0.1)}], mottle=0.2, mottle_scale=6.0, rough=0.45, surf="plain")
    rust = [{"c": (0, 0, 0), "r": (99, 99, 99), "col": hexc(RUST), "a": 0.55, "soft": 0.3, "noise": 9.0, "thresh": 0.56, "width": 0.07}]
    M.iron = paint("iron_black", hexc(IRON), rust, rough=0.6, surf="iron")
    M.pale = paint("paint_pale", hexc(PALE), [{"c": (0, 0, 0), "r": (99, 99, 99), "col": hexc(LEAD), "a": 0.6, "soft": 0.3, "noise": 6.0, "thresh": 0.6, "width": 0.05}] + grime, mottle=0.1, rough=0.6, surf="paint")
    M.oak = k.mat("wood_oak", hexc(OAK), rough=0.6, grain=0.5, grain_scale=22.0, wear=0.2)
    M.sash = panel_mat("win_sash", SASH, GLASS)
    M.sash2 = panel_mat("win_pair", SASH, GLASS, bw=0.07, bar=0.035)
    M.leaded = panel_mat("win_leaded", LEADED, LEADED, bw=0.0, bh=0.0, rail=0.0, lattice=True)
    M.hatch = panel_mat("win_hatch", 0xcfc9b8, 0x2a3034, bw=0.05, bh=0.07, rail=0.0, bar=0.02)
    M.maroon = paint("paint_maroon", hexc(0x4a1418), grime, mottle=0.08, mottle_scale=30.0, wear=0.2, rough=0.45, surf="paint_wood", stripes=[{"axis": "y", "period": 0.6, "duty": 0.04, "col": (0.02, 0.005, 0.006), "a": 0.8}])
    M.cream = paint("paint_cream", hexc(0xc9c2aa), grime, mottle=0.08, wear=0.15, rough=0.5, surf="paint")
    M.board = paint("board_green", hexc(0x1f3a2c), grime, mottle=0.06, wear=0.15, rough=0.5, surf="paint")
    M.blue = paint("sign_blue", hexc(0x1a3c7a), grime, mottle=0.05, rough=0.35, surf="paint")
    M.globe = paint("lamp_globe", hexc(0xe6e0cc), grime, mottle=0.05, rough=0.3, surf="glass")
    M.pot = paint("pot_clay", hexc(0x6a3f2c), grime, mottle=0.2, rough=0.85, surf="stone")


# ------------------------------------------------------------------------------------------------
# the hall
# ------------------------------------------------------------------------------------------------
ROOF_K = (RIDGE - EAVES) / 7.75         # the hall roof's rise per metre back from y = 0.25


def hall_bay():
    """One 5 m bay of the hall's front: the tall traceried window, the panelled band under its
    sill, the basement light, the corbel table and the pierced parapet."""
    m = Mod("bay_hall", 1.5)
    a, b, sill, zs, top = -1.4, 1.4, 3.6, 8.6, 11.2
    m.wall(-2.5, 2.5, FOOT, EAVES + 0.05, M.stone, holes=[(a, b, sill, top, zs), (-0.8, 0.8, 1.5, 2.4)], reveal=0.4)
    m.panel(-0.8, 0.8, 1.5, 2.4, 0.38, M.sash2)
    m.panel(a, b, sill, top, 0.4, M.leaded)
    # tracery: a mullion, two pointed lights, a foiled circle over them
    m.box(-0.08, 0.08, 0.16, 0.34, sill, 8.5, M.plain, "bud")
    for x0, x1 in ((a, -0.08), (0.08, b)):
        m.arch_band(x0 + 0.1, x1 - 0.1, 7.5, 1.0, 0.1, 0.18, 0.34, M.plain, n=3)
    ring = lambda r: [(r * math.sin(i * PI / 6), 9.72 + r * math.cos(i * PI / 6)) for i in range(12)]
    ri, ro = ring(0.62), ring(0.8)
    for i in range(12):
        j = (i + 1) % 12
        m.face([(ri[i][0], 0.18, ri[i][1]), (ri[j][0], 0.18, ri[j][1]), (ro[j][0], 0.18, ro[j][1]), (ro[i][0], 0.18, ro[i][1])], M.plain, (0, -1, 0))
    # six plain spokes in the circle (a wheel, like the gable's)
    for i in range(6):
        c, s_, w = math.sin(i * PI / 3), math.cos(i * PI / 3), 0.045
        m.face([(-s_ * w, 0.22, 9.72 + c * w), (s_ * w, 0.22, 9.72 - c * w), (c * 0.62 + s_ * w, 0.22, 9.72 + s_ * 0.62 - c * w), (c * 0.62 - s_ * w, 0.22, 9.72 + s_ * 0.62 + c * w)], M.plain, (0, -1, 0))
    m.arch_band(a - 0.02, b + 0.02, zs, top - zs, 0.2, -0.1, 0.0, M.plain)
    m.box(-1.65, 1.65, -0.14, 0.0, sill - 0.16, sill, M.plain, "b")
    # the panelled band, the plinth, the corbel table, the cornice and the parapet
    m.box(-2.5, 2.5, -0.06, 0.0, 2.55, 3.4, M.plain, "bflr")
    m.panel(-2.5, 2.5, 2.55, 3.4, -0.06, M.arch, n=6)
    m.box(-2.5, 2.5, -0.16, 0.0, FOOT, 1.25, M.stone, "blrd")
    m.box(-2.5, 2.5, -0.2, 0.0, 12.25, 12.85, M.plain, "bflr")
    m.panel(-2.5, 2.5, 12.25, 12.85, -0.2, M.dentil, n=12)
    m.box(-2.5, 2.5, -0.32, 0.0, 12.85, 13.05, M.plain, "blr")
    m.box(-2.5, 2.5, -0.3, -0.06, 13.05, 14.0, M.plain, "flr")
    m.panel(-2.5, 2.5, 13.05, 14.0, -0.3, M.round, n=5)
    m.box(-2.5, 2.5, -0.34, -0.02, 14.0, 14.12, M.plain, "lr")
    m.flush()


def buttress():
    """An octagonal buttress between two bays, in three stages with two offsets, its pyramid cap
    standing over the parapet."""
    m = Mod("buttress", 1.2)
    inwall = lambda x, y: y > -0.03
    st = [(FOOT, 5.0, 1.2), (5.3, 10.2, 1.0), (10.5, 14.25, 0.86)]
    for i, (z0, z1, w) in enumerate(st):
        o = octo(0.0, -w / 2 + 0.08, w)
        m.prism_z(o, z0, z1, M.stone, top=False, skip=inwall)
        if i + 1 < len(st):
            w2 = st[i + 1][2]
            m.prism_z(o, z1, st[i + 1][0], M.plain, top=False, top_outline=octo(0.0, -w2 / 2 + 0.08, w2), skip=inwall)
    o = octo(0.0, -0.35, 1.0)
    m.prism_z(o, 14.25, 14.4, M.plain, top=False, bottom=True)
    m.cone_z(o, 14.4, (0.0, -0.35, 16.1), M.plain)
    m.flush()


def niche():
    """A figure's place on a buttress: a corbelled plinth and a gabled canopy with crockets."""
    m = Mod("niche", 1.2)
    m.lod = "m"
    m.prism_z([(-0.42, -1.72), (0.42, -1.72), (0.42, -1.0), (-0.42, -1.0)], 5.0, 5.2, M.plain, bottom=True, top_outline=None)
    m.prism_z([(-0.25, -1.5), (0.25, -1.5), (0.25, -1.0), (-0.25, -1.0)], 4.6, 5.0, M.plain, top=False, top_outline=[(-0.42, -1.72), (0.42, -1.72), (0.42, -1.0), (-0.42, -1.0)])
    m.prism_y([(-0.5, 7.5), (0.5, 7.5), (0.5, 7.75), (0.0, 8.45), (-0.5, 7.75)], -1.7, -0.9, M.plain, back=False)
    m.lod = "f"
    for s in (-1, 1):
        for t in (0.3, 0.7):
            x, z = s * 0.5 * (1 - t), 7.75 + 0.7 * t
            m.box(x - 0.07, x + 0.07, -1.74, -1.6, z, z + 0.16, M.plain, "b")
    m.box(-0.05, 0.05, -1.7, -1.6, 8.45, 8.8, M.plain, "d")
    m.flush()


def figure(name, what):
    """One of the four figures, 2.1 m tall: a draped standing shape with a head and one thing to
    know it by. Nobody's likeness."""
    m = Mod(name, 2.0)
    m.lod = "m"
    cy, z = -1.36, 5.2
    robe = [(0.0, 0.0), (0.33, 0.0), (0.3, 0.45), (0.24, 1.0), (0.25, 1.32), (0.29, 1.52), (0.27, 1.62), (0.09, 1.7), (0.085, 1.76)]
    m.lathe([(r, z + h) for r, h in robe], 0.0, cy, M.figure, segs=8, sy=0.78)
    m.lathe([(0.085, z + 1.76), (0.125, z + 1.84), (0.13, z + 1.95), (0.09, z + 2.06), (0.0, z + 2.1)], 0.0, cy - 0.01, M.figure, segs=8)
    arm = lambda x0, z0, x1, z1, y=-0.12: m.prism_y([(x0 - 0.07, z + z0), (x0 + 0.07, z + z0), (x1 + 0.06, z + z1), (x1 - 0.06, z + z1)], cy + y - 0.07, cy + y + 0.07, M.figure, back=True)
    if what == "sea":
        # a net over the arm, hanging to the plinth
        arm(-0.3, 1.5, -0.42, 1.0)
        arm(0.3, 1.5, 0.2, 1.05, -0.22)
        m.prism_y([(0.1, z + 1.1), (0.5, z + 1.05), (0.46, z + 0.2), (0.22, z + 0.05)], cy - 0.34, cy - 0.2, M.figure, back=True)
    elif what == "iron":
        # a hammer, its head on the plinth
        arm(-0.3, 1.5, -0.4, 0.95)
        arm(0.3, 1.5, 0.42, 0.95, -0.2)
        m.box(0.38, 0.46, cy - 0.3, cy - 0.22, z + 0.2, z + 1.0, M.figure)
        m.box(0.26, 0.58, cy - 0.34, cy - 0.18, z + 0.0, z + 0.2, M.figure)
    elif what == "land":
        # a sheaf in the crook of the arm
        arm(-0.3, 1.5, -0.38, 0.95)
        arm(0.3, 1.5, 0.12, 1.2, -0.26)
        m.lathe([(0.0, z + 0.75), (0.17, z + 0.78), (0.09, z + 1.25), (0.2, z + 1.72), (0.0, z + 1.78)], 0.3, cy - 0.3, M.figure, segs=6)
    else:
        # a book held open at the breast
        arm(-0.3, 1.5, -0.1, 1.22, -0.26)
        arm(0.3, 1.5, 0.1, 1.22, -0.26)
        m.box(-0.2, 0.2, cy - 0.38, cy - 0.3, z + 1.08, z + 1.36, M.figure)
    m.flush()


def hall_back():
    """A bay of the hall's back wall, over the court: plain walling and a tall plain window."""
    m = Mod("bay_back", 0.4)
    m.wall(-2.5, 2.5, FOOT, EAVES + 0.3, M.stone)
    m.panel(-0.9, 0.9, 4.0, 10.0, -0.03, M.sash2)
    m.flush()


def hall_roof():
    """A 5 m strip of the hall's roof, eaves to ridge, with half the ridge's lead roll."""
    m = Mod("roof_hall", 0.75)
    m.face([(-2.5, 0.25, EAVES), (2.5, 0.25, EAVES), (2.5, 8.0, RIDGE), (-2.5, 8.0, RIDGE)], M.slate, (0, -1, 1))
    m.box(-2.5, 2.5, 7.85, 8.0, RIDGE - 0.12, RIDGE + 0.14, M.lead, "blrd")
    m.flush()


def hall_end():
    """The hall roof's stone gable end, where it stands over a pavilion's roof."""
    m = Mod("hall_end", 0.5)
    pts = [(-7.9, EAVES), (7.9, EAVES), (0.0, RIDGE + 0.1)]
    m.prism_y(pts, -0.3, 0.0, M.stone, skip=lambda x, z: z < EAVES + 0.1)
    m.flush()


def gable():
    """The centre gable over the two middle bays: a wheel window of eight plain spokes, a blind
    roundel either side, crockets up both rakes, a stone cross."""
    m = Mod("gable", 1.3)
    y, z0, top = -0.36, EAVES + 0.05, 21.5
    m.face([(-5.0, y, z0), (5.0, y, z0), (0.0, y, top)], M.stone, (0, -1, 0))
    for s in (-1, 1):
        # the coping up the rake, the gable's cheek, the slope of its roof back to the hall's
        m.prism_y([(s * 5.25, z0), (s * 4.85, z0), (0.0, top - 0.15), (0.0, top + 0.3)], y - 0.12, y + 0.3, M.plain, skip=lambda x, z: False)
        m.face([(s * 5.0, y, z0), (s * 5.0, 0.0, z0), (s * 5.0, 0.0, z0 - 1.0), (s * 5.0, y, z0 - 1.0)], M.plain, (s, 0, 0))
        yr = 0.25 + (top - EAVES) / ROOF_K
        m.face([(s * 5.0, y + 0.3, z0), (0.0, y + 0.3, top), (0.0, yr, top), (s * 5.0, 0.3, z0)], M.slate_y, (s, 0, 1))
    m.box(-5.0, 5.0, y, 0.0, z0 - 1.0, z0 - 0.9, M.plain, "bulr")
    m.face([(-5.0, y, z0 - 1.0), (5.0, y, z0 - 1.0), (5.0, y, z0), (-5.0, y, z0)], M.stone, (0, -1, 0))
    # the wheel
    cz, R = 16.3, 1.5
    circ = lambda r, n=16: [(r * math.sin(i * 2 * PI / n), cz + r * math.cos(i * 2 * PI / n)) for i in range(n)]
    m.face([(p[0], y - 0.02, p[1]) for p in circ(R)], M.leaded, (0, -1, 0), lp=[(0.5, 0, 0.5)] * 16)
    ri, ro = circ(R), circ(R + 0.32)
    for i in range(16):
        j = (i + 1) % 16
        m.face([(ri[i][0], y - 0.16, ri[i][1]), (ri[j][0], y - 0.16, ri[j][1]), (ro[j][0], y - 0.16, ro[j][1]), (ro[i][0], y - 0.16, ro[i][1])], M.plain, (0, -1, 0))
        mx, mz = (ro[i][0] + ro[j][0]) / 2, (ro[i][1] + ro[j][1]) / 2 - cz
        m.face([(ro[i][0], y - 0.16, ro[i][1]), (ro[j][0], y - 0.16, ro[j][1]), (ro[j][0], y, ro[j][1]), (ro[i][0], y, ro[i][1])], M.plain, (mx, 0, mz))
        m.face([(ri[i][0], y - 0.16, ri[i][1]), (ri[j][0], y - 0.16, ri[j][1]), (ri[j][0], y, ri[j][1]), (ri[i][0], y, ri[i][1])], M.plain, (-mx, 0, -mz))
    for i in range(8):
        a = i * PI / 4
        c, s_ = math.sin(a), math.cos(a)
        w = 0.07
        m.face([(c * 0.2 - s_ * w, y - 0.1, cz + s_ * 0.2 + c * w), (c * 0.2 + s_ * w, y - 0.1, cz + s_ * 0.2 - c * w), (c * R + s_ * w, y - 0.1, cz + s_ * R - c * w), (c * R - s_ * w, y - 0.1, cz + s_ * R + c * w)], M.plain, (0, -1, 0))
    m.face([(p[0], y - 0.12, p[1]) for p in circ(0.3, 8)], M.plain, (0, -1, 0))
    for s in (-1, 1):
        c8 = lambda r: [(s * 3.15 + r * math.sin(i * PI / 4), 14.35 + r * math.cos(i * PI / 4)) for i in range(8)]
        m.face([(p[0], y - 0.04, p[1]) for p in c8(0.52)], M.plain, (0, -1, 0))
        m.face([(p[0], y - 0.05, p[1]) for p in c8(0.36)], M.dark, (0, -1, 0))
    # the cross at the apex
    m.box(-0.09, 0.09, y - 0.1, y + 0.1, top + 0.2, top + 1.5, M.plain, "d")
    m.box(-0.42, 0.42, y - 0.1, y + 0.1, top + 0.9, top + 1.08, M.plain)
    m.lod = "f"
    for s in (-1, 1):
        for i in range(1, 9):
            t = i / 9.5
            x, z = s * 5.05 * (1 - t), z0 + (top + 0.2 - z0) * t
            m.box(x - 0.1, x + 0.1, y - 0.1, y + 0.12, z + 0.05, z + 0.34, M.plain, "d")
    m.flush()


def hall_dormer():
    """A gabled dormer on the hall roof with one trefoiled light."""
    m = Mod("dormer_hall", 1.0)
    y0 = 1.3
    zb = EAVES + (y0 - 0.25) * ROOF_K
    out = [(-1.0, zb), (1.0, zb), (1.0, zb + 1.9), (0.0, zb + 3.0), (-1.0, zb + 1.9)]
    yb = 0.25 + (zb + 3.0 - EAVES) / ROOF_K
    m.face([(p[0], y0, p[1]) for p in out], M.plain, (0, -1, 0))
    m.panel(-0.5, 0.5, zb + 0.35, zb + 1.9, y0 - 0.02, M.sash2)
    for s in (-1, 1):
        m.face([(s * 1.0, y0, zb), (s * 1.0, y0, zb + 1.9), (s * 1.0, 0.25 + (zb + 1.9 - EAVES) / ROOF_K, zb + 1.9)], M.lead, (s, 0, 0))
        m.face([(s * 1.1, y0 - 0.12, zb + 1.85), (0.0, y0 - 0.12, zb + 3.1), (0.0, yb, zb + 3.1), (s * 1.1, 0.25 + (zb + 1.85 - EAVES) / ROOF_K, zb + 1.85)], M.slate_y, (s, 0, 1))
    m.flush()


def vent():
    """A small half-hipped louvred vent high on the hall roof."""
    m = Mod("vent", 0.8)
    m.lod = "m"
    y0 = 5.2
    zb = EAVES + (y0 - 0.25) * ROOF_K
    m.prism_y([(-0.6, zb), (0.6, zb), (0.6, zb + 0.55), (0.0, zb + 0.95), (-0.6, zb + 0.55)], y0, y0 + 0.8, M.lead, skip=lambda x, z: z < zb + 0.1)
    m.panel(-0.42, 0.42, zb + 0.08, zb + 0.5, y0 - 0.02, M.sash)
    m.flush()


def fleche():
    """The fleche on the hall's ridge: an octagonal louvred lantern, pale, under a lead spirelet
    with an iron finial."""
    m = Mod("fleche", 1.4)
    z = RIDGE - 0.5
    m.prism_z(octo(0, 0, 1.9), z, z + 0.9, M.lead, top=False)
    m.prism_z(octo(0, 0, 1.9), z + 0.9, z + 1.2, M.lead, top=False, top_outline=octo(0, 0, 1.3))
    o = octo(0, 0, 1.2)
    m.prism_z(o, z + 1.2, z + 3.2, M.pale, top=False)
    for i in range(8):
        p, q = o[i], o[(i + 1) % 8]
        mx, my = (p[0] + q[0]) / 2, (p[1] + q[1]) / 2
        ex, ey = (q[0] - p[0]) * 0.3, (q[1] - p[1]) * 0.3
        m.face([(mx - ex + mx * 0.02, my - ey + my * 0.02, z + 1.5), (mx + ex + mx * 0.02, my + ey + my * 0.02, z + 1.5), (mx + ex + mx * 0.02, my + ey + my * 0.02, z + 2.95), (mx - ex + mx * 0.02, my - ey + my * 0.02, z + 2.95)], M.louvre, (mx, my, 0))
    m.prism_z(octo(0, 0, 1.5), z + 3.2, z + 3.36, M.pale, bottom=True, top=False)
    m.cone_z(octo(0, 0, 1.5), z + 3.36, (0, 0, RIDGE + 6.3), M.lead)
    m.prism_z(octo(0, 0, 0.07, 4), RIDGE + 6.2, RIDGE + 7.0, M.iron)
    m.box(-0.22, 0.22, -0.03, 0.03, RIDGE + 6.6, RIDGE + 6.66, M.iron)
    m.flush()


# ------------------------------------------------------------------------------------------------
# the pavilions
# ------------------------------------------------------------------------------------------------
def pav_bay():
    """A 4 m bay of a pavilion: a pair of sashes on each floor, the lower under a blind pointed
    arch, a carved band between the floors, a frieze of small round arches under the cornice."""
    m = Mod("bay_pav", 1.3)
    holes = []
    for z0, z1 in ((2.2, 5.6), (8.2, 11.5)):
        for x0 in (-1.45, 0.35):
            holes.append((x0, x0 + 1.1, z0, z1))
    m.wall(-2.0, 2.0, FOOT, PAV_EAVES, M.stone, holes=holes, reveal=0.26)
    for h in holes:
        m.panel(h[0], h[1], h[2], h[3], 0.26, M.sash)
        m.box(h[0] - 0.1, h[1] + 0.1, -0.1, 0.0, h[2] - 0.14, h[2], M.plain, "b")
    for zs in (5.6, 11.5):
        m.arch_band(-1.55, 1.55, zs, 1.6, 0.16, -0.1, 0.0, M.plain, k_out=1.1)
        m.box(-1.75, 1.75, -0.08, 0.0, zs - 0.06, zs + 0.12, M.plain, "b")
        r8 = [(0.33 * math.sin(i * PI / 4), zs + 0.75 + 0.33 * math.cos(i * PI / 4)) for i in range(8)]
        m.face([(p[0], -0.02, p[1]) for p in r8], M.dark, (0, -1, 0))
    m.box(-2.0, 2.0, -0.16, 0.0, FOOT, 1.4, M.stone, "blrd")
    m.box(-2.0, 2.0, -0.07, 0.0, 7.3, 7.8, M.plain, "bflr")
    m.panel(-2.0, 2.0, 7.3, 7.8, -0.07, M.dentil, n=8)
    m.box(-2.0, 2.0, -0.07, 0.0, 13.15, 13.75, M.plain, "bflr")
    m.panel(-2.0, 2.0, 13.15, 13.75, -0.07, M.arch, n=8)
    m.box(-2.0, 2.0, -0.28, 0.0, 13.75, 14.05, M.plain, "blr")
    m.flush()


def pav_corner():
    """A pavilion's corner: an octagonal clasping buttress and its pinnacle."""
    m = Mod("corner_pav", 1.0)
    m.prism_z(octo(0, 0, 1.05), FOOT, 14.2, M.stone, top=False)
    m.prism_z(octo(0, 0, 1.25), 14.2, 14.4, M.plain, bottom=True)
    m.prism_z(octo(0, 0, 0.72), 14.4, 15.7, M.plain, top=False)
    m.lod = "m"
    m.prism_z(octo(0, 0, 0.9), 15.7, 15.82, M.plain, bottom=True, top=False)
    m.cone_z(octo(0, 0, 0.9), 15.82, (0, 0, 17.2), M.plain)
    m.flush()


def pav_dormer():
    """The stone dormer that breaks a pavilion's eaves: gabled, a two-light window."""
    m = Mod("dormer_pav", 1.2)
    out = [(-1.2, PAV_EAVES), (1.2, PAV_EAVES), (1.2, 16.2), (0.0, 17.7), (-1.2, 16.2)]
    m.prism_y(out, -0.12, 1.0, M.plain, skip=lambda x, z: z < PAV_EAVES + 0.1)
    for x0 in (-0.85, 0.1):
        m.panel(x0, x0 + 0.75, 14.35, 16.0, -0.14, M.sash)
    m.box(-0.06, 0.06, -0.3, -0.12, 17.6, 18.3, M.plain, "bd")
    m.flush()


def pav_roof():
    """A pavilion's roof: a truncated pyramid of slate under a flat of lead, pierced iron cresting
    round the flat with a finial at each corner."""
    m = Mod("roof_pav", 0.7)
    a, b, c, d, z0, z1 = 4.15, 8.75, 2.4, 7.0, PAV_EAVES + 0.05, PAV_TOP
    for s in (-1, 1):
        m.face([(-a, s * b, z0), (a, s * b, z0), (c, s * d, z1), (-c, s * d, z1)], M.slate, (0, s, 1))
        m.face([(s * a, -b, z0), (s * a, b, z0), (s * c, d, z1), (s * c, -d, z1)], M.slate_y, (s, 0, 1))
    m.face([(-c, -d, z1), (c, -d, z1), (c, d, z1), (-c, d, z1)], M.lead, (0, 0, 1))
    m.lod = "m"
    # the cresting: a rail on short stems and a row of spikes, seen from both sides
    for s in (-1, 1):
        for along_x in (True, False):
            n = int((2 * (c if along_x else d)) / 0.45)
            L = c if along_x else d
            pt = (lambda t, h: (t, s * d, z1 + h)) if along_x else (lambda t, h: (s * c, t, z1 + h))
            for side in (-1, 1):
                tw = (0, side, 0) if along_x else (side, 0, 0)
                m.face([pt(-L, 0.22), pt(L, 0.22), pt(L, 0.3), pt(-L, 0.3)], M.iron, tw)
                for i in range(n):
                    t0 = -L + (i + 0.15) * 2 * L / n
                    t1 = -L + (i + 0.85) * 2 * L / n
                    m.face([pt(t0, 0.0), pt(t1, 0.0), pt((t0 + t1) / 2, 0.62)], M.iron, tw)
    for sx in (-1, 1):
        for sy in (-1, 1):
            m.cone_z(octo(sx * c, sy * d, 0.16, 4), z1, (sx * c, sy * d, z1 + 1.4), M.iron)
    m.flush()


# ------------------------------------------------------------------------------------------------
# the tower
# ------------------------------------------------------------------------------------------------
def tower_lo():
    """A quarter of the tower's foot (one face and the clasping buttress on its left corner), to
    the string course at 12 m: a two-light window over the door's height."""
    m = Mod("tower_lo", 1.25)
    y = -TH
    m.wall(-TH, TH, FOOT, 12.0, M.tower, y=y, holes=[(-0.95, 0.95, 7.0, 10.6, 9.5)], reveal=0.4)
    m.panel(-0.95, 0.95, 7.0, 10.6, y + 0.4, M.leaded)
    m.box(-0.08, 0.08, y + 0.14, y + 0.34, 7.0, 10.4, M.tplain, "bud")
    m.arch_band(-0.97, 0.97, 9.5, 1.1, 0.18, y - 0.1, y, M.tplain)
    m.box(-1.15, 1.15, y - 0.14, y, 6.84, 7.0, M.tplain, "b")
    m.box(-TH, TH, y - 0.2, y, FOOT, 1.5, M.tower, "blrd")
    m.box(-TH, TH, y - 0.25, y, 11.75, 12.05, M.tplain, "blr")
    inside = lambda x, yy: x > -TH + 0.02 and yy > -TH + 0.02
    m.prism_z(octo(-TH, -TH, 1.5), FOOT, 11.6, M.tower, top=False, skip=inside)
    m.prism_z(octo(-TH, -TH, 1.5), 11.6, 12.05, M.tplain, top=False, top_outline=octo(-TH, -TH, 1.38), skip=inside)
    m.flush()


def tower_hi():
    """A quarter of the tower from 12 m up: the shaft with its lancet, the belfry's two louvred
    lancets, the blind arcade, the clock's stage (the dial itself is the town's: lit), the
    pierced parapet with its spout, the corner turret and its spirelet, and two faces of the
    stone spire with a gablet."""
    m = Mod("tower_hi", 0.8)
    y = -TH
    belfry = [(-1.75, -0.45, 22.6, 28.5, 27.6), (0.45, 1.75, 22.6, 28.5, 27.6)]
    m.wall(-TH, TH, 12.0, 35.0, M.tower, y=y, holes=[(-0.36, 0.36, 15.0, 18.0, 17.3)] + belfry, reveal=0.45)
    m.panel(-0.36, 0.36, 15.0, 18.0, y + 0.45, M.leaded)
    m.arch_band(-0.38, 0.38, 17.3, 0.7, 0.14, y - 0.08, y, M.tplain, n=3)
    for a, b, z0, z1, zs in belfry:
        m.face([(a, y + 0.45, z0), (b, y + 0.45, z0), (b, y + 0.45, z1), (a, y + 0.45, z1)], M.dark, (0, -1, 0))
        for i in range(7):
            z = z0 + 0.25 + i * 0.72
            m.face([(a, y + 0.38, z + 0.4), (b, y + 0.38, z + 0.4), (b, y + 0.06, z), (a, y + 0.06, z)], M.louvre, (0, -1, 1))
        m.arch_band(a - 0.02, b + 0.02, zs, z1 - zs, 0.16, y - 0.1, y, M.tplain, n=4)
    m.box(-0.12, 0.12, y - 0.12, y, 22.2, 27.7, M.tplain, "bd")
    for z in (22.0, 29.2):
        m.box(-TH, TH, y - 0.22, y, z - 0.2, z + 0.08, M.tplain, "blr")
    m.box(-TH, TH, y - 0.2, y, 29.28, 30.4, M.tplain, "bflr")
    m.panel(-TH, TH, 29.28, 30.4, y - 0.2, M.tarch, n=9)
    # the clock's stage: a square frame, a moulded ring; the dial inside it is the town's
    f = 1.75
    for a, b, c, d in ((-f, f, DIAL_Z + f - 0.18, DIAL_Z + f), (-f, f, DIAL_Z - f, DIAL_Z - f + 0.18), (-f, -f + 0.18, DIAL_Z - f, DIAL_Z + f), (f - 0.18, f, DIAL_Z - f, DIAL_Z + f)):
        m.box(a, b, y - 0.14, y, c, d, M.tplain, "b")
    circ = lambda r, n=16: [(r * math.sin(i * 2 * PI / n), DIAL_Z + r * math.cos(i * 2 * PI / n)) for i in range(n)]
    ri, ro = circ(DIAL_R), circ(DIAL_R + 0.3)
    for i in range(16):
        j = (i + 1) % 16
        m.face([(ri[i][0], y - 0.2, ri[i][1]), (ri[j][0], y - 0.2, ri[j][1]), (ro[j][0], y - 0.2, ro[j][1]), (ro[i][0], y - 0.2, ro[i][1])], M.tplain, (0, -1, 0))
        mx, mz = (ro[i][0] + ro[j][0]) / 2, (ro[i][1] + ro[j][1]) / 2 - DIAL_Z
        m.face([(ro[i][0], y - 0.2, ro[i][1]), (ro[j][0], y - 0.2, ro[j][1]), (ro[j][0], y, ro[j][1]), (ro[i][0], y, ro[i][1])], M.tplain, (mx, 0, mz))
        m.face([(ri[i][0], y - 0.2, ri[i][1]), (ri[j][0], y - 0.2, ri[j][1]), (ri[j][0], y, ri[j][1]), (ri[i][0], y, ri[i][1])], M.tplain, (-mx, 0, -mz))
    # cornice, parapet, spout
    m.box(-TH, TH, y - 0.32, y, 34.7, 35.0, M.tplain, "blr")
    m.box(-TH, TH, y - 0.28, y - 0.02, 35.0, 36.0, M.tplain, "flr")
    m.panel(-TH, TH, 35.0, 36.0, y - 0.28, M.tarch, n=9)
    m.box(-TH, TH, y - 0.32, y + 0.02, 36.0, 36.12, M.tplain, "lr")
    m.box(-0.13, 0.13, y - 1.0, y - 0.28, 34.76, 34.96, M.tplain, "b")
    # the corner buttress on up, its turret and spirelet
    inside = lambda x, yy: x > -TH + 0.02 and yy > -TH + 0.02
    m.prism_z(octo(-TH, -TH, 1.38), 12.05, 21.8, M.tower, top=False, skip=inside)
    m.prism_z(octo(-TH, -TH, 1.38), 21.8, 22.1, M.tplain, top=False, top_outline=octo(-TH, -TH, 1.28), skip=inside)
    m.prism_z(octo(-TH, -TH, 1.28), 22.1, 35.0, M.tower, top=False, skip=inside)
    m.prism_z(octo(-TH, -TH, 1.5), 35.0, 35.2, M.tplain, bottom=True, top=False)
    m.prism_z(octo(-TH, -TH, 1.2), 35.2, 37.2, M.tplain, top=False)
    m.prism_z(octo(-TH, -TH, 1.4), 37.2, 37.35, M.tplain, bottom=True, top=False)
    m.cone_z(octo(-TH, -TH, 1.4), 37.35, (-TH, -TH, 39.7), M.spire)
    # the spire: its south face and its south-west face; the bands; the gablet
    ap, e, z0, top = 3.35, 3.35 * math.tan(PI / 8), 35.0, 43.6
    m.face([(-e, -ap, z0), (e, -ap, z0), (0, 0, top)], M.spire, (0, -1, 1))
    m.face([(-ap, -e, z0), (-e, -ap, z0), (0, 0, top)], M.spire, (-1, -1, 1))
    for zb in (39.5, 41.5):
        t0, t1 = (top - zb) / (top - z0), (top - zb - 0.22) / (top - z0)
        for (ax, ay), (bx, by), tw in (((-e, -ap), (e, -ap), (0, -1, 0.4)), ((-ap, -e), (-e, -ap), (-1, -1, 0.5))):
            g = 1.04
            m.face([(ax * t0 * g, ay * t0 * g, zb), (bx * t0 * g, by * t0 * g, zb), (bx * t1 * g, by * t1 * g, zb + 0.22), (ax * t1 * g, ay * t1 * g, zb + 0.22)], M.tplain, tw)
    yb = lambda z: -ap * (top - z) / (top - z0)
    out = [(-0.5, 36.1), (0.5, 36.1), (0.5, 37.6), (0.0, 38.6), (-0.5, 37.6)]
    m.prism_y(out, yb(36.1) - 0.1, yb(38.6), M.tplain, skip=lambda x, z: z < 36.2)
    m.face([(-0.28, yb(36.1) - 0.12, 36.3), (0.28, yb(36.1) - 0.12, 36.3), (0.28, yb(36.1) - 0.12, 37.5), (-0.28, yb(36.1) - 0.12, 37.5)], M.dark, (0, -1, 0))
    m.flush()


def tower_finial():
    """The ball on the spire, on a short neck, and the lightning rod."""
    m = Mod("tower_top", 1.0)
    m.lathe([(0.42, 43.2), (0.22, 43.55), (0.2, 43.7), (0.36, 43.82), (0.45, 44.05), (0.36, 44.3), (0.0, 44.5)], 0, 0, M.tplain, segs=8)
    m.lod = "m"
    m.prism_z(octo(0, 0, 0.05, 4), 44.45, 45.7, M.iron)
    m.flush()


def tower_door():
    """The tower's door in its south face: a pointed doorway under a gable, up three steps; a
    blank blue plate beside it."""
    m = Mod("tower_door", 1.6)
    y = -TH
    sill = 0.5
    for i in range(3):
        m.box(-2.0 - 0.0, 2.0, y - 1.5 + i * 0.4, y, FOOT, sill - (2 - i) * 0.17, M.plain, "bd")
    for s in (-1, 1):
        m.box(s * 1.1, s * 1.65, y - 0.5, y, sill, 3.1, M.tower, "bd")
    m.arch_band(-1.1, 1.1, 3.1, 1.6, 0.55, y - 0.5, y, M.tplain)
    out = [(-1.9, 3.1), (-1.65, 3.1), (1.65, 3.1), (1.9, 3.1), (1.9, 4.9), (0.0, 7.0), (-1.9, 4.9)]
    m.face([(-1.9, y - 0.42, 4.9), (1.9, y - 0.42, 4.9), (0.0, y - 0.42, 7.0)], M.tower, (0, -1, 0))
    for s in (-1, 1):
        m.face([(s * 2.0, y - 0.5, 4.75), (0.0, y - 0.5, 7.2), (0.0, y, 7.2), (s * 2.0, y, 4.75)], M.tplain, (s, 0, 1))
        m.face([(s * 2.0, y - 0.5, 4.75), (0.0, y - 0.5, 7.2), (0.0, y - 0.5, 6.95), (s * 1.75, y - 0.5, 4.75)], M.tplain, (0, -1, 0))
    pts = arch_pts(-1.1, 1.1, 3.1, 1.6)
    m.face([(-1.1, y - 0.05, sill), (1.1, y - 0.05, sill)] + [(p[0], y - 0.05, p[1]) for p in reversed(pts)], M.oak, (0, -1, 0))
    m.box(-0.03, 0.03, y - 0.09, y - 0.05, sill, 4.6, M.iron, "bd")
    for z in (1.1, 2.6):
        for s in (-1, 1):
            m.box(s * 0.12, s * 1.0, y - 0.075, y - 0.05, z - 0.05, z + 0.05, M.iron, "b")
    m.lod = "f"
    m.box(2.3, 3.9, y - 0.03, y, 1.5, 1.9, M.blue, "b")
    m.flush()


# ------------------------------------------------------------------------------------------------
# the offices
# ------------------------------------------------------------------------------------------------
def off_bay():
    """A 3.8 m bay of the offices' street side: two sashes on each floor, the lower pair under a
    pointed relieving arch."""
    m = Mod("bay_office", 1.0)
    holes = []
    for z0, z1 in ((2.4, 4.4), (6.7, 8.8)):
        for x0 in (-1.35, 0.25):
            holes.append((x0, x0 + 1.1, z0, z1))
    m.wall(-1.9, 1.9, FOOT, OFF_EAVES, M.stone, holes=holes, reveal=0.24)
    for h in holes:
        m.panel(h[0], h[1], h[2], h[3], 0.24, M.sash)
        m.box(h[0] - 0.08, h[1] + 0.08, -0.08, 0.0, h[2] - 0.12, h[2], M.plain, "b")
    m.arch_band(-1.48, 1.48, 4.4, 1.5, 0.15, -0.08, 0.0, M.plain, k_out=1.1)
    m.box(-1.9, 1.9, -0.14, 0.0, FOOT, 1.3, M.stone, "blrd")
    m.box(-1.9, 1.9, -0.1, 0.0, 6.15, 6.33, M.plain, "blr")
    m.box(-1.9, 1.9, -0.06, 0.0, 8.8, 9.0, M.plain, "blr")
    m.box(-1.9, 1.9, -0.22, 0.0, 9.22, 9.5, M.plain, "blr")
    m.flush()


def court_bay():
    """A 4 m bay of the offices' court side: plain walling, plain windows."""
    m = Mod("bay_court", 0.35)
    m.wall(-2.0, 2.0, FOOT, OFF_EAVES, M.stone)
    for z0, z1 in ((2.4, 4.4), (6.7, 8.8)):
        for x0 in (-1.45, 0.35):
            m.panel(x0, x0 + 1.1, z0, z1, -0.02, M.sash)
    m.flush()


OFF_K = (OFF_RIDGE - 9.45) / 6.2        # the office roofs' rise per metre in from 0.2 outside the wall
STRIP = 3.85


def off_roof():
    """A strip of an office roof, eaves to ridge."""
    m = Mod("roof_office", 0.6)
    h = STRIP / 2
    m.face([(-h, -0.2, 9.45), (h, -0.2, 9.45), (h, 6.0, OFF_RIDGE), (-h, 6.0, OFF_RIDGE)], M.slate, (0, -1, 1))
    m.box(-h, h, 5.9, 6.0, OFF_RIDGE - 0.1, OFF_RIDGE + 0.1, M.lead, "blrd")
    m.flush()


def off_corner():
    """The roof where a wing turns into the rear range: a hip outside, a valley inside. Built for
    the north-west corner (west and north are outside)."""
    m = Mod("roof_corner", 0.6)
    e, r, o = 9.45, OFF_RIDGE, 6.2
    m.face([(-o, -6, e), (0, -6, r), (0, 0, r), (-o, o, e)], M.slate_y, (-1, 0, 1))
    m.face([(-o, o, e), (0, 0, r), (6, 0, r), (6, o, e)], M.slate, (0, 1, 1))
    m.face([(0, -6, r), (6, -6, e), (0, 0, r)], M.slate_y, (1, 0, 1))
    m.face([(6, -6, e), (6, 0, r), (0, 0, r)], M.slate, (0, -1, 1))
    m.flush()


def off_dormer():
    """A small gabled timber dormer on an office roof, slate cheeks."""
    m = Mod("dormer_off", 0.9)
    y0 = 1.3
    zb = 9.45 + (y0 + 0.2) * OFF_K
    yb = lambda z: -0.2 + (z - 9.45) / OFF_K
    out = [(-0.8, zb), (0.8, zb), (0.8, zb + 1.3), (0.0, zb + 2.0), (-0.8, zb + 1.3)]
    m.face([(p[0], y0, p[1]) for p in out], M.pale, (0, -1, 0))
    m.panel(-0.55, 0.55, zb + 0.15, zb + 1.25, y0 - 0.02, M.sash2)
    for s in (-1, 1):
        m.face([(s * 0.8, y0, zb), (s * 0.8, y0, zb + 1.3), (s * 0.8, yb(zb + 1.3), zb + 1.3)], M.slate_y, (s, 0, 0))
        m.face([(s * 0.9, y0 - 0.1, zb + 1.25), (0.0, y0 - 0.1, zb + 2.08), (0.0, yb(zb + 2.08), zb + 2.08), (s * 0.9, yb(zb + 1.25), zb + 1.25)], M.slate_y, (s, 0, 1))
    m.flush()


def stack():
    """A stone chimney stack on an office ridge, four pots."""
    m = Mod("stack", 0.8)
    m.box(-0.6, 0.6, -0.4, 0.4, OFF_RIDGE - 1.2, 16.0, M.stone, "d")
    m.box(-0.7, 0.7, -0.5, 0.5, 16.0, 16.2, M.plain)
    m.lod = "m"
    for i in range(4):
        x = -0.42 + i * 0.28
        m.prism_z(octo(x, 0.0, 0.2, 6), 16.2, 16.7, M.pot, top_outline=octo(x, 0.0, 0.16, 6))
    m.flush()


def carriage_arch():
    """The carriage arch in the east wing: a pointed arch under a small gable with a blank
    shield, iron gates, shut; the upper floor's windows over it."""
    m = Mod("arch", 1.4)
    holes = [(-1.5, 1.5, FOOT, 4.6, 3.0)]
    for x0 in (-1.35, 0.25):
        holes.append((x0, x0 + 1.1, 6.9, 8.8))
    m.wall(-1.9, 1.9, FOOT, OFF_EAVES, M.stone, holes=holes, reveal=0.5)
    for h in holes[1:]:
        m.panel(h[0], h[1], h[2], h[3], 0.24, M.sash)
        m.face([(h[0], 0.24, h[2]), (h[1], 0.24, h[2]), (h[1], 0.5, h[2]), (h[0], 0.5, h[2])], M.dark, (0, 0, 1))
    m.arch_band(-1.52, 1.52, 3.0, 1.6, 0.4, -0.14, 0.0, M.plain, k_out=1.05)
    m.face([(-1.9, -0.1, 5.2), (1.9, -0.1, 5.2), (0.0, -0.1, 6.75)], M.stone, (0, -1, 0))
    for s in (-1, 1):
        m.face([(s * 2.0, -0.2, 5.1), (0.0, -0.2, 6.95), (0.0, 0.0, 6.95), (s * 2.0, 0.0, 5.1)], M.plain, (s, 0, 1))
        m.face([(s * 2.0, -0.2, 5.1), (0.0, -0.2, 6.95), (0.0, -0.2, 6.72), (s * 1.75, -0.2, 5.1)], M.plain, (0, -1, 0))
        m.box(s * 1.5, s * 1.9, -0.14, 0.0, FOOT, 1.3, M.stone, "bd")
    m.face([(-0.26, -0.13, 6.1), (0.26, -0.13, 6.1), (0.26, -0.13, 5.75), (0.0, -0.13, 5.45), (-0.26, -0.13, 5.75)], M.plain, (0, -1, 0))
    m.box(-1.9, 1.9, -0.22, 0.0, 9.22, 9.5, M.plain, "blr")
    # the gates: dark between the bars (the court is not seen), a frame and rails
    pts = arch_pts(-1.5, 1.5, 3.0, 1.6)
    m.face([(-1.5, 0.42, FOOT), (1.5, 0.42, FOOT)] + [(p[0], 0.42, p[1]) for p in reversed(pts)], M.dark, (0, -1, 0))
    for z in (0.25, 1.7, 3.0):
        m.box(-1.5, 1.5, 0.34, 0.4, z - 0.04, z + 0.04, M.iron, "blr")
    m.box(-0.05, 0.05, 0.33, 0.4, 0.0, 4.5, M.iron, "bd")
    m.lod = "f"
    for i in range(14):
        x = -1.4 + i * 0.2 + (0.1 if i >= 7 else 0.0)
        zt = 3.0 + math.sqrt(max(0.0, 1.0 - (x / 1.5) ** 2)) * 1.25
        m.box(x - 0.014, x + 0.014, 0.355, 0.385, 0.05, zt, M.iron, "bd")
    m.flush()


# ------------------------------------------------------------------------------------------------
# the porch, the box office, the small things
# ------------------------------------------------------------------------------------------------
def arcade(m, x0, x1, n, y0, y1, zs, rise, ztop, mat):
    """`n` pointed arches in a wall from x0 to x1, y0 its face and y1 its back, open below the
    springing `zs`: both faces and the soffits."""
    w = (x1 - x0) / n
    for i in range(n):
        a, b = x0 + i * w + 0.14, x0 + (i + 1) * w - 0.14
        pts = arch_pts(a, b, zs, rise, 4)
        h = len(pts) // 2
        for y, tw in ((y0, -1), (y1, 1)):
            m.face([(a - 0.14, y, zs), (a, y, zs)] + [(p[0], y, p[1]) for p in pts[1:h + 1]] + [((a + b) / 2, y, ztop), (a - 0.14, y, ztop)], mat, (0, tw, 0))
            m.face([(b + 0.14, y, ztop), ((a + b) / 2, y, ztop)] + [(p[0], y, p[1]) for p in pts[h:-1]] + [(b, y, zs), (b + 0.14, y, zs)], mat, (0, tw, 0))
        for p, q in zip(pts, pts[1:]):
            mid = ((p[0] + q[0]) / 2, (p[1] + q[1]) / 2)
            m.face([(p[0], y0, p[1]), (p[0], y1, p[1]), (q[0], y1, q[1]), (q[0], y0, q[1])], mat, ((a + b) / 2 - mid[0], 0, zs - mid[1] - 0.2))


def column(m, x, y, z0, z1, mat):
    m.prism_z(octo(x, y, 0.5, 4), z0, z0 + 0.25, M.plain)
    m.prism_z(octo(x, y, 0.3, 6), z0 + 0.25, z1 - 0.22, mat, top=False)
    m.prism_z(octo(x, y, 0.3, 4), z1 - 0.22, z1, M.plain, top_outline=octo(x, y, 0.56, 4), bottom=False)


LAND = 3.0      # the porch's landing and the hall's floor


def porch():
    """The west half of the porch (the east is its mirror): the landing on its blind-arched
    base, the stair up the hall's front to it behind a raking parapet, the newel pier with its
    lamp at the stair's foot, and on the landing the arcade, its flat roof and balustrade."""
    m = Mod("porch", 1.7)
    # the landing's base and the stair
    m.box(-4.0, 0.0, -4.0, 0.0, FOOT, LAND, M.stone, "bdr")
    m.panel(-3.7, -0.1, 0.25, 2.5, -4.01, M.arch, n=2)
    n = 15
    for i in range(n):
        x0 = -8.5 + i * 0.3
        m.box(x0, x0 + 0.3, -2.0, -0.02, FOOT, (i + 1) * LAND / n, M.plain, "bdr" + ("l" if i else ""))
    flank = [(-8.5, FOOT), (-4.0, FOOT), (-4.0, LAND + 1.0), (-8.5, 1.1)]
    m.prism_y(flank, -2.3, -2.0, M.stone, back=True, skip=lambda x, z: z < 0.0)
    m.prism_y([(-8.6, 1.1), (-4.0, LAND + 1.0), (-4.0, LAND + 1.14), (-8.6, 1.24)], -2.36, -1.94, M.plain, back=True)
    rh = [(-6.9 + 0.55 * math.cos(PI - i * PI / 6), 1.05 + 0.55 * math.sin(i * PI / 6)) for i in range(7)]
    m.face([(-6.35, -2.31, FOOT + 0.5), (-7.45, -2.31, FOOT + 0.5)] + [(p[0], -2.31, p[1]) for p in rh], M.dark, (0, -1, 0))
    # the newel pier
    m.box(-9.1, -8.5, -2.5, -1.9, FOOT, 1.55, M.stone, "d")
    m.prism_z([(-9.18, -2.58), (-8.42, -2.58), (-8.42, -1.82), (-9.18, -1.82)], 1.55, 1.72, M.plain, bottom=True)
    # the arcade on the landing: two arches of the front, two of the return, the roof
    zs, top = LAND + 2.5, LAND + 4.0
    for x in (-3.8, -1.9):
        column(m, x, -3.8, LAND, zs, M.plain)
    column(m, -3.8, -1.95, LAND, zs, M.plain)
    column(m, -3.8, -0.22, LAND, zs, M.plain)
    arcade(m, -4.0, 0.0, 2, -4.0, -3.6, zs, 1.05, top, M.stone)
    m.sub(-4.0, 0.0, 0.0, turn=-1)
    arcade(m, 0.0, 4.0, 2, 0.0, 0.4, zs, 1.05, top, M.stone)
    m.pop()
    m.box(-4.14, 0.0, -4.14, 0.0, top, top + 0.3, M.plain, "br")
    m.box(-4.1, 0.0, -4.1, -3.88, top + 0.3, top + 1.15, M.plain, "fr")
    m.panel(-4.1, 0.0, top + 0.3, top + 1.15, -4.1, M.round, n=5)
    m.sub(-4.1, 0.0, 0.0, turn=-1)
    m.box(0.0, 3.88, 0.0, 0.22, top + 0.3, top + 1.15, M.plain, "fl")
    m.panel(0.0, 3.88, top + 0.3, top + 1.15, 0.0, M.round, n=5)
    m.pop()
    # the lamp standard on the newel
    m.lod = "m"
    m.prism_z(octo(-8.8, -2.2, 0.2, 6), 1.72, 1.95, M.iron, top_outline=octo(-8.8, -2.2, 0.11, 6))
    m.prism_z(octo(-8.8, -2.2, 0.11, 6), 1.95, 4.0, M.iron, top=False)
    m.lathe([(0.07, 4.0), (0.22, 4.12), (0.25, 4.3), (0.18, 4.5), (0.0, 4.58)], -8.8, -2.2, M.globe, segs=8)
    m.flush()


def doors():
    """The main doors behind the porch: oak, two leaves under a pointed head, and the porch's
    middle column."""
    m = Mod("door_main", 1.6)
    for s in (-1, 1):
        m.box(s * 1.1, s * 1.45, -0.22, 0.0, LAND, LAND + 2.5, M.plain, "bd")
    m.arch_band(-1.1, 1.1, LAND + 2.5, 1.2, 0.35, -0.22, 0.0, M.plain)
    pts = arch_pts(-1.1, 1.1, LAND + 2.5, 1.2)
    m.face([(-1.1, -0.04, LAND), (1.1, -0.04, LAND)] + [(p[0], -0.04, p[1]) for p in reversed(pts)], M.oak, (0, -1, 0))
    m.box(-0.03, 0.03, -0.08, -0.04, LAND, LAND + 3.6, M.iron, "bd")
    for z in (LAND + 0.5, LAND + 1.9):
        for s in (-1, 1):
            m.box(s * 0.12, s * 1.0, -0.065, -0.04, z - 0.05, z + 0.05, M.iron, "b")
    column(m, 0.0, -3.8, LAND, LAND + 2.5, M.plain)
    m.flush()


def box_office():
    """The box office against the east pavilion: a 1990s timber front under a flat canopy, a
    hatch with its counter, a door, three boards for the bills and a fascia for the sign (the
    bills and the sign are the town's: `townhall` in tex.rs)."""
    m = Mod("box_office", 2.2)
    y = -BOX_OUT
    m.box(-3.0, 3.0, y, 0.0, -0.1, 3.0, M.maroon, "bdu")
    m.box(-3.05, 3.05, y - 0.04, 0.0, -0.1, 0.25, M.plain, "bd")
    m.panel(-0.9, 0.9, 1.05, 2.2, y - 0.01, M.hatch)
    m.box(-1.0, 1.0, y - 0.28, y, 0.97, 1.05, M.cream, "b")
    m.box(-1.0, 1.0, y - 0.06, y, 2.2, 2.28, M.cream, "b")
    m.box(1.62, 2.52, y - 0.03, y, 0.0, 2.1, M.cream, "b")
    m.box(1.7, 2.44, y - 0.05, y - 0.03, 0.12, 2.0, M.maroon, "b")
    m.box(2.3, 2.36, y - 0.1, y - 0.05, 1.0, 1.1, M.iron, "b")
    pw, ph = POSTER[0] / 2 + 0.05, POSTER[1] / 2 + 0.05
    for px, pz in BOX_POSTERS:
        m.box(px - pw, px + pw, y - 0.03, y, pz - ph, pz + ph, M.board, "b")
    sx, sz, sw, sh = BOX_SIGN
    m.box(sx - sw / 2 - 0.06, sx + sw / 2 + 0.06, y - 0.08, y, sz - sh / 2 - 0.06, sz + sh / 2 + 0.06, M.cream, "b")
    # the canopy, lead on top, a painted edge
    m.box(-3.3, 3.3, y - 1.3, 0.0, 3.0, 3.16, M.cream, "bu")
    m.face([(-3.3, y - 1.3, 3.16), (3.3, y - 1.3, 3.16), (3.3, 0.0, 3.3), (-3.3, 0.0, 3.3)], M.lead, (0, -0.1, 1))
    for s in (-1, 1):
        m.face([(s * 3.3, y - 1.3, 3.16), (s * 3.3, 0.0, 3.16), (s * 3.3, 0.0, 3.3)], M.cream, (s, 0, 0))
    m.lod = "f"
    for x in (-2.9, 2.9):
        # a bracket under the canopy: a bar out along it and a strut back down to the wall
        m.box(x - 0.025, x + 0.025, y - 1.1, y, 2.94, 3.0, M.iron, "bu")
        for side in (-1, 1):
            m.face([(x + side * 0.025, y - 1.05, 2.94), (x + side * 0.025, y - 0.97, 2.94), (x + side * 0.025, y, 2.28), (x + side * 0.025, y, 2.2)], M.iron, (side, 0, 0))
        m.face([(x - 0.025, y - 1.05, 2.94), (x + 0.025, y - 1.05, 2.94), (x + 0.025, y, 2.2), (x - 0.025, y, 2.2)], M.iron, (0, -1, -1))
    m.flush()


def railing():
    """A panel of the area railings: iron spears between two rails on a stone kerb."""
    m = Mod("railing", 1.0)
    m.lod = "f"
    L = 2.167
    m.box(0.0, L, -0.15, 0.15, FOOT, 0.3, M.plain, "dlr")
    for z in (0.5, 1.25):
        m.box(0.0, L, -0.02, 0.02, z - 0.025, z + 0.025, M.iron, "lr")
    for i in range(11):
        x = 0.1 + i * (L - 0.2) / 10
        m.prism_z(octo(x, 0.0, 0.03, 4), 0.3, 1.36, M.iron, top=False)
        m.cone_z(octo(x, 0.0, 0.06, 4), 1.36, (x, 0.0, 1.52), M.iron)
    m.prism_z(octo(0.0, 0.0, 0.09, 4), 0.3, 1.6, M.iron)
    m.flush()


def board():
    """A council notice board on two legs, blank."""
    m = Mod("board", 1.0)
    m.lod = "f"
    for x in (-0.55, 0.55):
        m.box(x - 0.03, x + 0.03, -0.03, 0.03, FOOT, 1.9, M.iron, "d")
    m.box(-0.62, 0.62, -0.05, 0.05, 0.95, 1.9, M.board)
    m.box(-0.54, 0.54, -0.06, -0.05, 1.03, 1.82, M.cream, "b")
    m.flush()


def misc():
    """The plain pieces there is one of: the walls the wings and the hall hide, the fill of a
    roof, the piers at the back corners, the court's odd metre, the flagpole."""
    m = Mod("misc", 0.3)
    # the pavilions' sides to the hall (seen only over the hall's eaves) and their backs
    for (x0, x1), s in ((PAV_W, 1), (PAV_E, -1)):
        xi = x1 if s > 0 else x0
        m.face([(xi, PAV_Y[0], 12.0), (xi, PAV_Y[1], 12.0), (xi, PAV_Y[1], PAV_EAVES + 0.05), (xi, PAV_Y[0], PAV_EAVES + 0.05)], M.stone, (s, 0, 0))
        m.face([(x0, PAV_Y[1], 9.0), (x1, PAV_Y[1], 9.0), (x1, PAV_Y[1], PAV_EAVES + 0.05), (x0, PAV_Y[1], PAV_EAVES + 0.05)], M.stone, (0, 1, 0))
        # a wing's roof run on to the hall's back wall, beside the pavilion
        xa, xb = (x1, x1 + 4.0) if s > 0 else (x0 - 4.0, x0)
        zr = lambda x: OFF_RIDGE - abs(x - (x0 + x1 + s * 4.0) / 2) * OFF_K
        m.face([(xa, 16.0, zr(xa)), (xb, 16.0, zr(xb)), (xb, PAV_Y[1], zr(xb)), (xa, PAV_Y[1], zr(xa))], M.slate_y, (-s, 0, 1))
    # the piers at the back corners, and at the wings' ends against the court's back wall
    for x in (-25.0, 21.0):
        m.prism_z(octo(x, WING_Y[1], 1.0), FOOT, OFF_EAVES + 0.3, M.stone, top=True)
    for x0, x1 in ((-13.0, -12.0), (8.0, 9.0)):
        m.face([(x0, REAR_Y, FOOT), (x1, REAR_Y, FOOT), (x1, REAR_Y, OFF_EAVES), (x0, REAR_Y, OFF_EAVES)], M.stone, (0, -1, 0))
    # the flagpole on the east pavilion
    m.lod = "f"
    m.prism_z(octo(17.0, 8.0, 0.09, 6), PAV_TOP, PAV_TOP + 6.0, M.pale)
    m.flush()


# ------------------------------------------------------------------------------------------------
# where everything goes
# ------------------------------------------------------------------------------------------------
def layout():
    bays = [HALL[0] + 2.5 + 5.0 * i for i in range(6)]
    for x in bays:
        put("bay_hall", x, 0.0)
        put("roof_hall", x, 0.0)
        put("roof_hall", x, 16.0, 2)
        put("bay_back", x, 16.0, 2)
    for x in (-12.0, -7.0, 3.0, 8.0):
        put("buttress", x, 0.0)
        put("niche", x, 0.0)
    for name, x in (("figure_a", -12.0), ("figure_b", -7.0), ("figure_c", 3.0), ("figure_d", 8.0)):
        put(name, x, 0.0)
    put("gable", HC, 0.0)
    put("fleche", HC, 8.0)
    for x in (bays[0], bays[5]):
        put("dormer_hall", x, 0.0)
        put("dormer_hall", x, 16.0, 2)
    for x in (bays[1], bays[4]):
        put("vent", x, 0.0)
        put("vent", x, 16.0, 2)
    put("hall_end", HALL[0], 8.0, -1)
    put("hall_end", HALL[1], 8.0, 1)
    # the pavilions
    for (x0, x1), west in ((PAV_W, True), (PAV_E, False)):
        for x in (x0 + 2.0, x0 + 6.0):
            put("bay_pav", x, PAV_Y[0])
        for y in (2.0, 6.0, 10.0, 14.0):
            if west:
                put("bay_pav", x0, y, -1)
            elif y > 4.0:
                put("bay_pav", x1, y, 1)
        cx = (x0 + x1) / 2
        put("roof_pav", cx, 8.0)
        put("dormer_pav", cx, PAV_Y[0])
        put("dormer_pav", x0 if west else x1, 8.0, -1 if west else 1)
        for x, y in ((x0, PAV_Y[0]), (x1, PAV_Y[0]), (x0 if west else x1, PAV_Y[1])):
            if not (not west and x == x1 and y == PAV_Y[0]):
                put("corner_pav", x, y)
    # the tower
    # (the east face first: a module is baked where it first stands, and the door's shadow on
    # the south face would be baked onto all four)
    for t in (1, 2, 3, 0):
        put("tower_lo", TOWER[0], TOWER[1], t)
        put("tower_hi", TOWER[0], TOWER[1], t)
    put("tower_top", TOWER[0], TOWER[1])
    put("tower_door", TOWER[0], TOWER[1])
    # the offices: the wings' street sides, the back, the court
    ys = [WING_Y[0] + 0.4 + 1.9 + 3.8 * i for i in range(7)]
    for i, y in enumerate(ys):
        put("bay_office", -25.0, y, -1)
        if i == 3:
            put("arch", 21.0, y, 1)
        else:
            put("bay_office", 21.0, y, 1)
    for i in range(12):
        put("bay_office", -25.0 + 0.2 + 1.9 + 3.8 * i, WING_Y[1], 2)
    for y in (18.0, 22.0, 26.0, 30.0):
        put("bay_court", -13.0, y, 1)
        put("bay_court", 9.0, y, -1)
    for x in (-10.0, -6.0, -2.0, 2.0, 6.0):
        put("bay_court", x, REAR_Y, 0)
    for i in range(4):
        y = WING_Y[0] + STRIP * (i + 0.5)
        put("roof_office", -25.0, y, -1)
        put("roof_office", -13.0, y, 1)
        put("roof_office", 21.0, y, 1)
        put("roof_office", 9.0, y, -1)
    for i in range(6):
        x = -13.0 + 22.0 * (i + 0.5) / 6
        put("roof_office", x, WING_Y[1], 2, sx=22.0 / 6 / STRIP)
        put("roof_office", x, REAR_Y, 0, sx=22.0 / 6 / STRIP)
    put("roof_corner", -19.0, 38.0)
    put("roof_corner", 15.0, 38.0, mirror=True)
    for y in (ys[1], ys[3]):
        put("dormer_off", -25.0, y, -1)
    for y in (ys[1], ys[5]):
        put("dormer_off", 21.0, y, 1)
    for x in (-11.5, -2.0, 7.5):
        put("dormer_off", x, WING_Y[1], 2)
    for x, y in ((-19.0, 21.0), (-19.0, 29.0), (15.0, 21.0), (15.0, 29.0), (-8.0, 38.0), (4.0, 38.0)):
        put("stack", x, y, 0 if y == 38.0 else 1)
    # the porch and what stands before the front
    put("porch", HC, 0.0)
    put("porch", HC, 0.0, mirror=True)
    put("door_main", HC, 0.0)
    for i in range(3):
        put("railing", -17.0 + 2.167 * i, -2.4)
        put("railing", 6.5 + 2.167 * i, -2.4)
    put("board", -12.6, -3.3)
    put("board", 8.6, -3.3)
    put("box_office", PAV_E[1], BOX_Y, 1)
    put("misc", 0.0, 0.0)


def build_modules():
    materials()
    hall_bay()
    buttress()
    niche()
    for name, what in (("figure_a", "sea"), ("figure_b", "iron"), ("figure_c", "land"), ("figure_d", "learning")):
        figure(name, what)
    hall_back()
    hall_roof()
    hall_end()
    gable()
    hall_dormer()
    vent()
    fleche()
    pav_bay()
    pav_corner()
    pav_dormer()
    pav_roof()
    tower_lo()
    tower_hi()
    tower_finial()
    tower_door()
    off_bay()
    court_bay()
    off_roof()
    off_corner()
    off_dormer()
    stack()
    carriage_arch()
    porch()
    doors()
    box_office()
    railing()
    board()
    misc()
    missing = set(n for n, _ in INST) - set(MODS)
    assert not missing, missing


# ------------------------------------------------------------------------------------------------
# the whole building from its modules
# ------------------------------------------------------------------------------------------------
LODS = (("b", "body"), ("m", "mid"), ("f", "fine"))


def compose():
    """Reads the modules as `finish` exported them and writes the file again as the whole
    building: every module set down wherever `put` put it, in the parts body, mid and fine.
    Returns the triangles in each part and each module's texels to the metre."""
    path = os.path.join(hwm.GAME, NAME + ".hwm")
    mods = {p: (v, t) for p, _, v, t in hwm.read_hwm(path)}
    out = {part: ([], [], 0) for _, part in LODS}
    dens = {}
    tex = int(ARGS.get("tex", 2048))
    for name, mat in INST:
        T = mat @ MODS[name].M0.inverted()
        R = np.array(T.to_3x3())
        Rn = np.linalg.inv(R).T
        flip = np.linalg.det(R) < 0
        t3 = np.array(T.translation)
        for lod, part in LODS:
            if name + "." + lod not in mods:
                continue
            v, t = mods[name + "." + lod]
            p = np.stack([v[:, 0], -v[:, 2], v[:, 1]], axis=1) @ R.T + t3
            n = np.stack([v[:, 3], -v[:, 5], v[:, 4]], axis=1) @ Rn.T
            n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9)
            w = np.concatenate([np.stack([p[:, 0], p[:, 2], -p[:, 1]], axis=1), np.stack([n[:, 0], n[:, 2], -n[:, 1]], axis=1), v[:, 6:8]], axis=1).astype("<f4")
            vs, ts, base = out[part]
            tt = t[:, ::-1] if flip else t
            vs.append(w)
            ts.append(tt.astype(np.int64) + base)
            out[part] = (vs, ts, base + len(w))
            if name not in dens or lod == "b":
                a3 = np.linalg.norm(np.cross(v[t[:, 1], 0:3] - v[t[:, 0], 0:3], v[t[:, 2], 0:3] - v[t[:, 0], 0:3]), axis=1).sum() / 2
                e1, e2 = v[t[:, 1], 6:8] - v[t[:, 0], 6:8], v[t[:, 2], 6:8] - v[t[:, 0], 6:8]
                a2 = np.abs(e1[:, 0] * e2[:, 1] - e1[:, 1] * e2[:, 0]).sum() / 2
                dens[name] = round(float(tex * math.sqrt(a2 / max(a3, 1e-9))), 1)
    names = [part for _, part in LODS if out[part][0]]
    tris = {}
    with open(path, "wb") as f:
        f.write(b"HWM2")
        f.write(struct.pack("<I", len(names)))
        for part in names:
            vs, ts, _ = out[part]
            v, t = np.concatenate(vs), np.concatenate(ts).astype("<u4")
            tris[part] = int(len(t))
            f.write(part.encode("ascii").ljust(16, b"\0"))
            f.write(struct.pack("<II", len(v), len(t)))
            f.write(struct.pack("<3f", 0.0, 0.0, 0.0))
            f.write(v.tobytes())
            f.write(t.tobytes())
    with open(os.path.join(hwm.GAME, NAME + ".json"), "w") as f:
        json.dump({"parts": names, "pivots": {p: [0.0, 0.0, 0.0] for p in names}, "modules": sorted(MODS)}, f, indent=1)
    return tris, dens


VIEWS = (
    ("south300", (-2.0, -300.0, 1.7), (2.0, 0.0, 19.0), 160),
    ("southwest300", (-215.0, -212.0, 1.7), (2.0, 4.0, 19.0), 160),
    ("front", (-8.0, -62.0, 1.7), (2.0, 0.0, 15.0), 30),
    ("tower", (40.0, -40.0, 1.7), (24.0, 0.0, 22.0), 24),
    ("porch", (-9.0, -19.0, 1.7), (-2.0, 0.0, 6.5), 30),
    ("boxoffice", (33.0, 6.0, 1.7), (21.5, 10.5, 2.2), 28),
    ("posters", (25.6, 9.3, 1.6), (22.0, 9.3, 1.7), 30),
    ("east", (62.0, 18.0, 1.7), (21.0, 16.0, 12.0), 30),
    ("air", (-55.0, -45.0, 75.0), (0.0, 20.0, 8.0), 35),
    ("back", (-40.0, 85.0, 20.0), (0.0, 30.0, 8.0), 35),
)


def build():
    global k
    k = pk.begin()
    k.skeleton = None       # rigid parts ("HWM2")
    k.bevel_r = 0.012
    pk.DEFAULT_SURF, pk.FOLD = "paint", 0.0
    layout()
    build_modules()
    res = (int(ARGS.get("w", 1100)), int(ARGS.get("h", 800)))
    grey = (0.2, 0.2, 0.2)
    views = [v for v in VIEWS if not ARGS.get("view") or v[0] in str(ARGS.get("view")).split(",")]
    if QUICK:
        # the masses as they will stand: every module's copies, unbaked
        for ob, part in list(k.objs):
            name = part.split(".")[0]
            for n, mat in INST:
                if n == name and mat != MODS[name].M0:
                    c = bpy.data.objects.new(ob.name + "_c", ob.data)
                    c.matrix_world = mat
                    k.scene.collection.objects.link(c)
        return {"previews": k.previews(NAME + "_q", None, views, res=res, ground=grey, samples=12, sheet=2)[-1:]}
    tex = int(ARGS.get("tex", 2048))
    density = {name + "." + lod: m.dens for name, m in MODS.items() for lod, _ in LODS}
    r = k.finish(NAME, tex=tex, ao_strength=0.85, margin=0.0025, bake_margin=6, previews=(), sharp=40, density=density, maps=True, maps_view=False)
    modules = r["total_tris"]
    tris, dens = compose()
    # the whole building as the game will have it, in its baked textures
    for o in list(k.scene.objects):
        bpy.data.objects.remove(o)
    load = lambda suffix, data: hwm.bpy.data.images.load(os.path.join(hwm.GAME, NAME + suffix + ".png"), check_existing=False)
    col, nrm, orm = load("", False), load("_n", True), load("_r", True)
    nrm.colorspace_settings.name = orm.colorspace_settings.name = "Non-Color"
    ob, _ = hwm.load_shipped(k.scene, NAME, hwm.baked_material(NAME + "_baked", col, nrm, orm))
    shots = k.previews(NAME, ob, views, res=res, ground=grey, samples=24, sheet=2)
    return {"tris": sum(tris.values()), "parts": tris, "module_tris": modules, "texels_per_metre": dens, "tex": tex, "sheet": shots[-1], "bake_seconds": r["bake_seconds"]}


result = build()
