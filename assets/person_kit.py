# Shared builders for townspeople and police (assets/people.py). The part scheme, pivots and
# building blocks are those of assets/player.py (which is a script, not a module, so its helpers
# are repeated here in parametrised, lighter form):
#
#   body (torso, pelvis)   head (pivot at the top of the neck; hat, hair, eyes, and the neck itself)
#   thigh_l/r  shin_l/r (with shoe)  upper_l/r  fore_l (with open hand)  fore_r  hand_r
#
# The characters are exported skinned (hwm.HumanSkeleton, "HWM3"): one mesh, weighted to those
# parts as bones. A piece's part name now says which limb it belongs to. Each leg is one tube from
# inside the seat to the hem and each arm one from inside the shoulder to the cuff (named for the
# shin and the forearm), and the neck is part of the head's skin, running down inside the collar.
#
# People face -y; +x is their left; z is up; the ground is z = 0. Organic pieces (head, hands, hair)
# are "blobs": overlapping ellipsoids fused by a voxel remesh and decimated. Cloth is lofted from
# cross-sections. Detail (faces, stripes, zips, seams, reflective bands) is painted into the baked
# texture with model-space colour layers.
import sys, os, math, struct
HERE = os.path.dirname(os.path.abspath(__file__))
if HERE not in sys.path:
    sys.path.insert(0, HERE)
import hwm
import bpy, bmesh
import numpy as np
from mathutils import Vector, Matrix, Euler
from mathutils.bvhtree import BVHTree

PI = math.pi
scene = None
k = None

# skeleton (must agree with game/src/models.rs and assets/player.py)
HIP_X, HIP_Z, KNEE_Z = 0.1, 0.82, 0.40
SH_X, SH_Z, ELBOW_Z = 0.196, 1.385, 1.075
WRIST_Z, PALM_Z = 0.81, 0.74
NECK = (0.0, 0.012, 1.545)
EYE_Y, EYE_Z, EYE_X, EYE_R = -0.063, 1.655, 0.032, 0.0125
TP = 2.35   # squareness of the torso section


def begin():
    """A fresh scene and kit (one per exported model)."""
    global scene, k
    scene = hwm.reset()
    k = hwm.Kit(scene)
    k.skeleton = hwm.HumanSkeleton()
    k.bevel_r = 0.0015      # small things: buttons, buckles, shoe welts
    return k


# ------------------------------------------------------------------------------------------------
# small maths
# ------------------------------------------------------------------------------------------------
def lerp(a, b, t):
    return a + (b - a) * t


def ss(t):
    t = min(max(t, 0.0), 1.0)
    return t * t * (3 - 2 * t)


def bump(v, mid, w):
    return math.exp(-((v - mid) / w) ** 2)


def wrap(a):
    return (a + PI) % (2 * PI) - PI


def sgn(v):
    return -1.0 if v < 0 else 1.0


def mixc(a, b, t):
    return tuple(a[i] + (b[i] - a[i]) * t for i in range(3))


def mulc(a, f):
    return tuple(v * f for v in a)


def hexc(h):
    """0xRRGGBB (sRGB) to linear."""
    def ch(v):
        v /= 255.0
        return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4
    return (ch((h >> 16) & 255), ch((h >> 8) & 255), ch(h & 255))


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
            m[i] = np.where(ok, 2 * a * b / np.where(ok, a + b, 1.0), 0.0)
        self.m = m

    def __call__(self, z):
        z = min(max(z, self.z[0]), self.z[-1])
        i = int(min(max(np.searchsorted(self.z, z, "right") - 1, 0), len(self.z) - 2))
        h = self.z[i + 1] - self.z[i]
        t = (z - self.z[i]) / h
        p0, p1 = self.k[i, 1:], self.k[i + 1, 1:]
        return (2 * t**3 - 3 * t**2 + 1) * p0 + (t**3 - 2 * t**2 + t) * h * self.m[i] + (-2 * t**3 + 3 * t**2) * p1 + (t**3 - t**2) * h * self.m[i + 1]


# ------------------------------------------------------------------------------------------------
# materials
# ------------------------------------------------------------------------------------------------
def zband(z0, z1, col, a=1.0, soft=0.15, blend="MIX", **more):
    """Layer: a horizontal band between two heights (`more`: h, dr, see hwm.Kit._layers)."""
    return dict({"c": (0, 0, (z0 + z1) / 2), "r": (30, 30, abs(z1 - z0) / 2), "col": col, "a": a, "soft": soft, "blend": blend}, **more)


# what a material is made of, from its name (people and props name materials after the piece)
SURF_WORDS = (
    ("skin", "skin"), ("thigh", "skin"), ("shin", "skin"), ("hair", "hair"),
    ("gold", "metal"), ("brass", "metal"), ("silver", "metal"), ("chrome", "metal"), ("steel", "metal"), ("burner", "metal"),
    ("pull", "metal"), ("catch", "metal"), ("pipe", "metal"), ("top", None),
    ("iron", "iron"), ("lug", "iron"), ("inner", "iron"), ("grille", "iron"), ("hob", "iron"),
    ("sole", "rubber"), ("tyre", "rubber"), ("rubber", "rubber"), ("hose", "rubber"), ("gasket", "rubber"),
    ("trainer", "leather"), ("boot", "leather"), ("court", "leather"), ("bag", "leather"), ("kit", "leather"),
    ("holster", "leather"), ("glove", "leather"), ("wireless", "plastic"),
    ("radio", "plastic"), ("bhel", "plastic"), ("btrim", "plastic"), ("hband", "plastic"), ("plastic", "plastic"), ("darkp", "plastic"),
    ("wrap", "nylon"), ("handle", "plastic"), ("seat", None), ("cone", "plastic"), ("knob", "plastic"), ("toy", "plastic"),
    ("tape", "plastic"), ("pin", "plastic"), ("dark", "plastic"), ("liner", "plastic"),
    ("glass", "glass"), ("china", "gloss"), ("vase", "gloss"),
    ("enamel", "paint"), ("red", "paint"), ("yellow", "paint"), ("black", "paint"), ("plinth", "paint"), ("frame", "paint"),
    ("slot", "paint"), ("sign", "paint"), ("lamp", "paint"), ("mark", "paint"),
    ("letter", "plain"), ("patch", "plain"), ("ink", "plain"), ("stencil", "plain"),
    ("rubble", "stone"), ("brick", "stone"), ("concrete", "stone"), ("plaster", "stone"), ("cork", "stone"),
    ("straw", "fibre"), ("hay", "fibre"), ("stalk", "fibre"), ("twine", "fibre"), ("bale", "fibre"), ("cord", "fibre"),
    ("tartan", "cloth"), ("blanket", "cloth"), ("card", "paper"), ("carton", "paper"), ("book", "paper"), ("sleeve", None), ("header", "paper"), ("shade", "paper"),
)
# what `paint` makes of a name it does not know: cloth for people, paint for props
DEFAULT_SURF = "cloth"
FOLD = 1.2      # millimetres of soft creasing baked into people's clothes


def guess(name, rough, weave, streak):
    if streak > 0:
        return "hair"
    n = name.lower()
    for word, kind in SURF_WORDS:
        if word in n and kind is not None:
            return kind
    if DEFAULT_SURF == "cloth":
        return "nylon" if rough <= 0.5 and weave <= 0.06 else "cloth"
    return DEFAULT_SURF


def paint(name, base, layers=(), weave=0.0, period=0.004, mottle=0.05, mottle_scale=70.0, wear=0.0, stripes=(), fleck=None, fleck_amt=0.4,
          streak=0.0, streak_scale=120.0, rough=0.8, surf=None, bump=1.0, **surf_kw):
    """General painted material. `stripes` = dicts(axis 'x'|'y'|'z', period, duty, col, a, phase,
    blend) are periodic bands in model space; `layers` are hwm's soft ellipsoids; `streak` adds
    vertical strands (hair). `surf` is the kind of surface for the normal and roughness maps
    (hwm.Kit.surface); left out, it is guessed from the name, then cloth (or nylon if smooth)."""
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    b = nt.nodes["Principled BSDF"]
    b.inputs["Roughness"].default_value = rough
    P = k._pos(nt)
    rgb = nt.nodes.new("ShaderNodeRGB")
    rgb.outputs[0].default_value = (base[0], base[1], base[2], 1.0)
    out = rgb.outputs[0]
    if weave > 0:
        w = nt.nodes.new("ShaderNodeTexWave")
        w.wave_type = "BANDS"
        w.bands_direction = "DIAGONAL"
        w.inputs["Scale"].default_value = 0.363 / period
        w.inputs["Distortion"].default_value = 1.5
        nt.links.new(P, w.inputs["Vector"])
        thread = k._noise(nt, P, 2.0 / period, 1.0)
        add = nt.nodes.new("ShaderNodeMath")
        add.operation = "MULTIPLY_ADD"
        nt.links.new(w.outputs[0], add.inputs[0])
        add.inputs[1].default_value = 0.45
        nt.links.new(thread, add.inputs[2])
        out = k._scale(nt, out, k._range(nt, add.outputs[0], 0.35, 1.1, 1.0 - weave, 1.0 + weave))
    if fleck is not None:
        out = k._mix(nt, out, fleck, k._range(nt, k._noise(nt, P, 1.3 / period, 0.0), 0.60, 0.68, 0.0, fleck_amt))
    if streak > 0:
        out = k._scale(nt, out, k._range(nt, k._noise(nt, P, streak_scale, 3.0, stretch=(1.0, 1.0, 0.06)), 0.3, 0.7, 1.0 - streak, 1.0 + streak))
    if stripes:
        sep = nt.nodes.new("ShaderNodeSeparateXYZ")
        nt.links.new(P, sep.inputs[0])
        for st in stripes:
            ma = nt.nodes.new("ShaderNodeMath")
            ma.operation = "MULTIPLY_ADD"
            nt.links.new(sep.outputs["xyz".index(st["axis"])], ma.inputs[0])
            ma.inputs[1].default_value = 1.0 / st["period"]
            ma.inputs[2].default_value = st.get("phase", 0.0) + 100.0
            fr = nt.nodes.new("ShaderNodeMath")
            fr.operation = "FRACT"
            nt.links.new(ma.outputs[0], fr.inputs[0])
            lt = nt.nodes.new("ShaderNodeMath")
            lt.operation = "LESS_THAN"
            nt.links.new(fr.outputs[0], lt.inputs[0])
            lt.inputs[1].default_value = st.get("duty", 0.5)
            fac = nt.nodes.new("ShaderNodeMath")
            fac.operation = "MULTIPLY"
            nt.links.new(lt.outputs[0], fac.inputs[0])
            fac.inputs[1].default_value = st.get("a", 1.0)
            out = k._mix(nt, out, st["col"], fac.outputs[0], st.get("blend", "MIX"))
    if mottle > 0:
        out = k._scale(nt, out, k._range(nt, k._noise(nt, P, mottle_scale, 4.0), 0.3, 0.7, 1.0 - mottle, 1.0 + mottle))
    if wear > 0:
        out = k._scale(nt, out, k._range(nt, k._noise(nt, P, 5.0, 4.0), 0.3, 0.75, 1.0 - wear, 1.0 + wear * 0.6))
    out = k._layers(nt, out, layers)
    nt.links.new(out, b.inputs["Base Color"])
    kind = surf or guess(name, rough, weave, streak)
    kw = dict(wear=wear)
    if kind in ("cloth", "nylon"):
        kw.update(weave=max(weave, 0.08), period=max(period, 0.006), fold=FOLD)
    if kind == "hair":
        kw.update(strand=streak_scale)
    kw.update(surf_kw)
    k.surface(m, kind, bump=bump, **kw)
    return m


# ------------------------------------------------------------------------------------------------
# building blocks (after player.py)
# ------------------------------------------------------------------------------------------------
def ell(bm, c, r, rot=(0, 0, 0), sub=3):
    m = Matrix.Translation(Vector(c)) @ Euler(rot, "XYZ").to_matrix().to_4x4() @ Matrix.Diagonal((r[0], r[1], r[2], 1.0))
    bmesh.ops.create_icosphere(bm, subdivisions=sub, radius=1.0, matrix=m)


def capsule(bm, p0, p1, r0, r1=None, flat=None):
    r1 = r0 if r1 is None else r1
    p0, p1 = Vector(p0), Vector(p1)
    d = p1 - p0
    q = d.to_track_quat("Z", "Y").to_matrix().to_4x4()
    sq = Matrix.Diagonal((flat[0], flat[1], 1.0, 1.0)) if flat else Matrix.Identity(4)
    for p, r in ((p0, r0), (p1, r1)):
        bmesh.ops.create_icosphere(bm, subdivisions=2, radius=r, matrix=Matrix.Translation(p) @ sq)
    mid = (p0 + p1) / 2
    bmesh.ops.create_cone(bm, cap_ends=True, segments=12, radius1=r0, radius2=r1, depth=d.length, matrix=Matrix.Translation(mid) @ sq @ q)


def blob(name, build, mat, voxel=0.003, smooth=5, tris=1500, post=None, keep=None, keep_factor=6.0):
    """Fuses whatever `build(bm)` adds into one smooth skin; `build` may be a list of stages
    (fn, voxel, smooth). `post(co, no)` may then move the vertices. Decimated to `tris`."""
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
    out.materials.append(mat)
    for p in out.polygons:
        p.use_smooth = True
    res = bpy.data.objects.new(name, out)
    scene.collection.objects.link(res)
    have = sum(len(p.vertices) - 2 for p in out.polygons)
    if have > tris:
        dm = res.modifiers.new("dec", "DECIMATE")
        dm.ratio = tris / have
        if keep is not None:
            # spend the triangles where they are seen: keep(co) -> weights 0..1 per vertex
            co = np.zeros(n * 3, dtype=np.float32)
            out.vertices.foreach_get("co", co)
            w = keep(co.reshape(n, 3))
            vg = res.vertex_groups.new(name="keep")
            for lo in range(0, 10):
                idx = [int(i) for i in np.nonzero((w >= lo / 10.0) & (w < (lo + 1) / 10.0 + (1e-6 if lo == 9 else 0)))[0]]
                if idx:
                    vg.add(idx, (lo + 0.5) / 10.0, "REPLACE")
            dm.vertex_group = "keep"
            dm.vertex_group_factor = keep_factor
            dm.invert_vertex_group = KEEP_INVERT
    k.objs.append((res, k.part))
    return res


KEEP_INVERT = True      # Blender's decimate removes MORE where the weight is high, so the group is inverted


def G3(co, c, r):
    d = (co - np.array(c, dtype=np.float32)) / np.array(r, dtype=np.float32)
    return np.exp(-np.sum(d * d, axis=1))


def push(co, c, r, vec):
    co += G3(co, c, r)[:, None] * np.array(vec, dtype=np.float32)[None, :]


def fpt(cur, z, a, off=0.0, p=2.0, cx=0.0, cy=0.0):
    """Point on a lofted form: rows of `cur` are (z, half width, front depth, back depth, y centre).
    Angle 0 is the front (-y), pi/2 the left (+x)."""
    w, f, b, yc = cur(z)[:4]
    sa, ca = math.sin(a), math.cos(a)
    e = 2.0 / p
    x = (w + off) * sgn(sa) * abs(sa) ** e
    d = ((f if ca > 0 else b) + off) * sgn(ca) * abs(ca) ** e
    return Vector((cx + x, cy + yc - d, z))


def orient(bm, centre):
    s = 0.0
    for f in bm.faces:
        s += f.normal.dot(f.calc_center_median() - centre) * f.calc_area()
    if s < 0:
        bmesh.ops.reverse_faces(bm, faces=list(bm.faces))


def form(name, cur, mat, zs, nseg=14, off=0.0, p=2.0, cx=0.0, wr=None, caps=(True, True), keep=None, lip=(0.0, 0.0), mat2=None):
    """Lofts a closed tube through the cross-sections of `cur` at the heights `zs`. `wr(a, z)` adds
    wrinkles; `keep(a, z)` can leave faces out; `lip` = (first, last) turns an open end inwards by
    that much so it is not a see-through pipe. `mat2` = (material, z): faces below z wear it."""
    bm = bmesh.new()
    zs = list(zs)
    rows = [(z, 0.0) for z in zs]
    if lip[0]:
        rows = [(zs[0], -lip[0])] + rows
    if lip[1]:
        rows = rows + [(zs[-1], -lip[1])]
    rings = []
    for z, extra in rows:
        ring = []
        for j in range(nseg):
            a = j / nseg * 2 * PI
            ring.append(bm.verts.new(fpt(cur, z, a, off + extra + (wr(a, z) if wr else 0.0), p, cx)))
        rings.append(ring)
    for i in range(len(rows) - 1):
        for j in range(nseg):
            if keep and not keep((j + 0.5) / nseg * 2 * PI, (rows[i][0] + rows[i + 1][0]) / 2):
                continue
            bm.faces.new((rings[i][j], rings[i][(j + 1) % nseg], rings[i + 1][(j + 1) % nseg], rings[i + 1][j]))
    for ring, on, flip in ((rings[0], caps[0], True), (rings[-1], caps[1], False)):
        if on:
            c = bm.verts.new(sum((v.co for v in ring), Vector()) / nseg)
            for j in range(nseg):
                a, b = ring[j], ring[(j + 1) % nseg]
                bm.faces.new((c, b, a) if flip else (c, a, b))
    bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=1e-6)
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    orient(bm, Vector((cx, cur(zs[len(zs) // 2])[3], (zs[0] + zs[-1]) / 2)))
    if mat2 is not None:
        for f in bm.faces:
            if f.calc_center_median().z < mat2[1]:
                f.material_index = 1
    ob = k._add(name, bm, mat)
    if mat2 is not None:
        ob.data.materials.append(mat2[0])
    return ob


def surface(name, fn, ns, nt, mat, centre, rim=None, lining=None):
    """Grid surface from fn(s, t, inset) -> point, s and t in 0..1. With `rim`, the border is
    turned in by that much so the piece has a visible edge thickness. `lining` = [(s0, s1)]
    lines those spans on the inside (`_lining`)."""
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
    ob = k._add(name, bm, mat)
    if lining:
        _lining(name, fn, ns, nt, mat, centre, rim or 0.0, lining)
    return ob


def _lining(name, fn, ns, nt, mat, centre, inset, spans):
    """The inside of a surface over the spans of s in `spans` [(s0, s1)]: the same grid at the
    rim's depth (`inset`), facing in. The game draws only the front of a face, so past the edge
    of an open jacket or a collar its inside was not there at all, and what was behind the figure
    showed through; the lining (a jacket's facing) is seen there instead, and from outside it
    faces away and is not drawn."""
    bm = bmesh.new()
    for s0, s1 in spans:
        n = max(1, int(math.ceil((s1 - s0) * ns - 1e-6)))
        grid = [[bm.verts.new(fn(s0 + (s1 - s0) * j / n, i / nt, inset)) for j in range(n + 1)] for i in range(nt + 1)]
        for i in range(nt):
            for j in range(n):
                try:
                    bm.faces.new((grid[i][j], grid[i][j + 1], grid[i + 1][j + 1], grid[i + 1][j]))
                except ValueError:
                    pass
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    orient(bm, Vector(centre))
    bmesh.ops.reverse_faces(bm, faces=list(bm.faces))
    return k._add(name + "_in", bm, mat)


def slab(name, pts, z0, z1, mat):
    n = len(pts)
    vs = [(p[0], p[1], z0) for p in pts] + [(p[0], p[1], z1) for p in pts]
    fs = [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)]
    fs.append(tuple(range(n))[::-1])
    fs.append(tuple(range(n, 2 * n)))
    return k.mesh(name, vs, fs, mat)


def text_mesh(name, text, mat, loc, height, rot=(PI / 2, 0, 0), depth=0.0, align="CENTER"):
    """Flat lettering in Blender's built-in font, as a thin mesh (invented words only)."""
    cu = bpy.data.curves.new(name, "FONT")
    cu.body = text
    cu.size = height
    cu.align_x = align
    cu.extrude = depth
    cu.resolution_u = 1
    ob = bpy.data.objects.new(name + "_txt", cu)
    scene.collection.objects.link(ob)
    dg = bpy.context.evaluated_depsgraph_get()
    dg.update()
    me = bpy.data.meshes.new_from_object(ob.evaluated_get(dg), depsgraph=dg)
    bpy.data.objects.remove(ob)
    bm = bmesh.new()
    bm.from_mesh(me)
    bpy.data.meshes.remove(me)
    bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=1e-5)
    bmesh.ops.dissolve_limit(bm, angle_limit=0.02, verts=list(bm.verts), edges=list(bm.edges))
    return k._add(name, bm, mat, loc, rot, smooth=False)


# ------------------------------------------------------------------------------------------------
# heads
# ------------------------------------------------------------------------------------------------
# Sculpt parameters (1 = the player's proportions). All heads keep the eyes and mouth at the same
# place so the painted face layers register.
HEAD_DEFAULT = dict(scale=1.09, cw=1.0, fw=1.0, jaw=1.0, chin=1.0, chin_w=1.0, cheek=0.5, jowl=0.0, chin2=0.0, brow=1.0, nose=1.0, nose_w=1.0,
                    nose_len=0.0, lips=1.0, ear=1.0, neck=1.0, crease=1.0, bags=0.0, cheekbone=1.0, temple=1.0, socket=1.0, muzzle=1.0, jaw_z=0.0, nostril=1.0,
                    fore=1.0, nose_tip=0.0, nose_bridge=1.0, nose_hump=0.0, malar=1.0, sulcus=1.0, jawline=1.0, smooth=2)
HEADS = {
    # lean young man: a light brow, a short straight nose turned up a little, cheeks still young
    "lad": dict(jaw=0.97, chin=0.95, cheek=0.5, brow=0.75, nose=0.9, nose_w=0.98, nose_tip=0.0015, neck=0.94, crease=0.4, cheekbone=0.92, ear=0.97, temple=0.5, socket=0.8,
                malar=1.1),
    # solid man in his thirties or forties: broad jaw, full cheeks, a broad nose, thick neck
    "bloke": dict(fw=1.06, jaw=1.12, chin=1.05, chin_w=1.15, cheek=0.95, jowl=0.25, brow=1.1, nose=1.04, nose_w=1.14, nose_bridge=1.15, neck=1.14, crease=1.0, cheekbone=0.9,
                  temple=0.4, socket=0.85, malar=1.2, jawline=0.8),
    # old man: jowls and a soft double chin, a bigger nose and ears, thin lips, bags under the eyes
    "old": dict(fw=1.03, jaw=1.06, chin=0.98, cheek=0.75, jowl=1.0, chin2=0.8, brow=1.05, nose=1.14, nose_w=1.18, nose_tip=-0.0015, nose_len=0.002, lips=0.72, ear=1.18, neck=1.05,
                crease=1.8, bags=1.0, cheekbone=0.85, temple=0.8, jawline=0.3),
    # young woman: small jaw and chin, smooth brow, small nose, fuller lips, slim neck
    "lass": dict(scale=1.06, fw=1.0, jaw=0.86, chin=0.84, chin_w=0.86, cheek=0.85, brow=0.15, nose=0.80, nose_w=0.98, nose_len=-0.005, nose_tip=0.0025, lips=1.12, ear=0.85,
                 neck=0.80, crease=0.0, cheekbone=0.95, jaw_z=0.006, nostril=0.25, temple=0.1, socket=0.45, muzzle=0.97, malar=1.3, jawline=0.7),
    # woman in middle age: rounder, softer face
    "woman": dict(scale=1.06, fw=1.04, jaw=0.92, chin=0.88, chin_w=0.94, cheek=1.0, jowl=0.2, chin2=0.25, brow=0.15, nose=0.86, nose_w=1.02, nose_len=-0.004, jaw_z=0.005,
                  nostril=0.35, lips=1.05, ear=0.9, neck=0.86, crease=0.6, bags=0.25, cheekbone=0.92, temple=0.1, socket=0.5, muzzle=0.98, malar=1.2, jawline=0.5),
    # wiry man: lean cheeks, a strong nose with a bump, prominent cheekbones
    "wiry": dict(fw=0.98, jaw=1.0, chin=1.05, cheek=0.3, brow=1.0, nose=1.06, nose_hump=0.6, nose_len=0.002, neck=0.96, crease=1.2, cheekbone=1.12, lips=0.9, socket=0.95,
                 jawline=1.2),
    # the named cast (docs/STORY.md): each its own face
    # Ladjo (assets/player.py): thirties, a horseman and a fighter: a strong jaw and cheekbones, a
    # straight nose with a knock in the bridge, a level brow; lean, not gaunt
    "ladjo": dict(scale=1.10, fw=1.01, jaw=1.04, chin=1.04, chin_w=1.03, cheek=0.35, brow=1.05, nose=1.0, nose_w=1.05, nose_bridge=1.1, nose_hump=0.45, lips=1.05,
                  neck=1.02, crease=0.8, cheekbone=1.08, temple=0.6, socket=0.85, malar=1.0, jawline=1.0),
    # Abraham: an old man with a long, strong face: high cheekbones, a big straight nose, deep
    # lines from nose to mouth, a little loose under the jaw; weathered, not wasted
    "abraham": dict(fw=1.0, cw=1.0, jaw=1.02, chin=1.04, chin_w=0.98, cheek=0.45, jowl=0.55, chin2=0.3, brow=1.12, nose=1.12, nose_w=1.08, nose_len=0.003, nose_bridge=1.05,
                    nose_hump=0.3, nose_tip=-0.001, lips=0.8, ear=1.15, neck=0.98, crease=1.9, bags=0.75, cheekbone=1.18, temple=0.9, socket=0.95, malar=0.9, jawline=0.5),
    # Sophi: his daughter, late twenties: her father's cheekbones and straight nose on a young
    # woman's face
    "sophi": dict(scale=1.06, fw=0.99, cw=0.99, jaw=0.86, chin=0.86, chin_w=0.84, cheek=0.7, brow=0.2, nose=0.86, nose_w=0.98, nose_len=-0.004, nose_tip=0.001, lips=1.2,
                  ear=0.85, neck=0.80, crease=0.0, cheekbone=1.08, jaw_z=0.006, nostril=0.35, temple=0.15, socket=0.5, muzzle=0.97, malar=1.25, jawline=0.9),
    # Maureen: a woman in her sixties: round, soft, jowls, smile lines
    "maureen": dict(scale=1.06, fw=1.07, cw=1.02, jaw=0.98, chin=0.9, chin_w=1.0, cheek=1.2, jowl=0.6, chin2=0.55, brow=0.2, nose=0.92, nose_w=1.08, nose_len=-0.002,
                    nose_tip=-0.001, jaw_z=0.004, nostril=0.4, lips=0.85, ear=0.95, neck=0.9, crease=1.2, bags=0.6, cheekbone=0.85, temple=0.2, socket=0.6, muzzle=0.98, malar=1.3,
                    jawline=0.2),
    # Mallone's man: square and hard-set, a heavy brow, a broad nose that has been broken
    "lieutenant": dict(fw=1.05, jaw=1.15, chin=1.1, chin_w=1.15, cheek=0.6, brow=1.15, nose=1.05, nose_w=1.2, nose_bridge=1.25, nose_hump=0.7, nose_tip=-0.001, lips=0.9,
                       neck=1.15, crease=0.8, cheekbone=1.0, socket=1.0, temple=0.7, malar=1.0, jawline=1.0),
    # Skin and Bone Mallone (heavy-set, decided 2026-11-23: the nickname is ironic): a big, full,
    # fleshy face in his fifties, broad through the cheeks and jaw, jowls and a soft double
    # chin over a thick neck; the menace is in what is small in it: small eyes under a heavy brow
    # (his lids are painted low: Head(eye_open=)), a thin, level mouth
    "mallone": dict(scale=1.08, fw=1.13, cw=1.08, jaw=1.20, chin=1.0, chin_w=1.14, cheek=1.40, jowl=1.38, chin2=1.30, chin2_w=1.40, brow=1.12, nose=1.05, nose_w=1.16,
                    nose_tip=-0.0005, lips=0.66, ear=1.04, neck=1.26, neck_r=1.42, crease=1.25, bags=0.75, cheekbone=0.9, temple=0.3, socket=0.75, muzzle=1.0, fore=1.02,
                    malar=1.4, jawline=0.0),
    # the constable: an open, ordinary, middle-aged face; a fleshy nose
    "constable": dict(fw=1.03, jaw=1.06, chin=1.08, chin_w=1.05, cheek=0.9, jowl=0.35, brow=1.0, nose=1.02, nose_w=1.12, nose_tip=0.001, lips=0.95, ear=1.05, neck=1.06,
                      crease=0.9, cheekbone=0.9, bags=0.3, temple=0.4, socket=0.8, malar=1.15, jawline=0.6),
    # Mallone's lad (lad-one): early twenties, a round, open face, a snub nose, big ears
    "lad_one": dict(scale=1.08, fw=1.02, jaw=1.0, chin=0.96, cheek=0.75, brow=0.85, nose=0.92, nose_w=1.04, nose_tip=0.002, neck=1.02, crease=0.3, cheekbone=0.95, ear=1.08,
                    temple=0.5, socket=0.8, malar=1.15, jawline=0.9),
    # Mallone's other lad (lad-two): a long, narrow face, a long thin nose, a heavy brow
    "lad_two": dict(fw=0.96, cw=0.97, jaw=1.03, chin=1.08, chin_w=0.95, cheek=0.35, brow=1.08, nose=1.08, nose_w=0.96, nose_len=0.003, nose_bridge=1.1, lips=0.85, neck=1.0,
                    crease=1.0, cheekbone=1.1, temple=0.7, socket=1.05, malar=0.95, jawline=1.15),
    # the horse-dealer at the fair: fifties, broad and weathered, a big nose, loose at the jaw
    "dealer": dict(fw=1.05, jaw=1.08, chin=1.02, chin_w=1.06, cheek=0.85, jowl=0.6, chin2=0.4, brow=1.1, nose=1.12, nose_w=1.15, nose_tip=-0.001, nose_bridge=1.1, lips=0.85,
                   ear=1.12, neck=1.08, crease=1.5, bags=0.7, cheekbone=1.0, temple=0.7, socket=0.9, malar=1.1, jawline=0.6),
    # Brenda, the stallholder: a woman in her fifties, round and firm, smile lines
    "brenda": dict(scale=1.06, fw=1.05, cw=1.02, jaw=0.96, chin=0.94, chin_w=0.98, cheek=1.05, jowl=0.45, chin2=0.4, brow=0.25, nose=0.92, nose_w=1.04, nose_len=-0.002,
                   jaw_z=0.004, nostril=0.4, lips=0.9, ear=0.92, neck=0.88, crease=1.1, bags=0.5, cheekbone=0.95, temple=0.2, socket=0.6, muzzle=0.98, malar=1.25, jawline=0.4),
    # the lads on the scramblers: Dazza, seventeen, a lean face with a square jaw coming
    # (a firmer `jawline` than the default, or less `crease`, split his throat and spiked his scalp)
    "dazza": dict(fw=0.99, jaw=1.02, chin=1.02, chin_w=1.0, cheek=0.45, brow=0.8, nose=0.95, nose_w=0.98, nose_tip=0.001, neck=0.95, crease=0.4, cheekbone=1.02, ear=1.02,
                  temple=0.5, socket=0.85, malar=1.05),
    # Little Kev, fourteen: still a boy's face, round and soft, a small turned-up nose, big ears
    "kev": dict(scale=1.12, fw=1.0, cw=0.98, jaw=0.88, chin=0.86, chin_w=0.92, cheek=0.9, brow=0.5, nose=0.84, nose_w=0.96, nose_len=-0.004, nose_tip=0.003, lips=1.0, ear=1.10,
                neck=0.86, crease=0.05, cheekbone=0.88, temple=0.3, socket=0.7, malar=1.2, jawline=0.5),
    # Shaun, sixteen: a longer face, a straight nose, a level brow
    "shaun": dict(fw=0.98, cw=0.99, jaw=1.0, chin=1.05, chin_w=0.96, cheek=0.4, brow=0.9, nose=1.0, nose_w=0.98, nose_len=0.002, neck=0.96, crease=0.4, cheekbone=1.04,
                  temple=0.5, socket=0.9, malar=1.0),
    # the pair behind the pub (the arcade egg, core/src/eggs/arcade.rs): Ben, the showboat, a
    # wide, pleased-with-itself face, full cheeks, a short broad nose that has been flattened, a
    # thick neck
    "ben": dict(fw=1.08, cw=1.04, jaw=1.14, chin=1.02, chin_w=1.12, cheek=1.0, jowl=0.2, brow=1.05, nose=0.98, nose_w=1.22, nose_bridge=0.8, nose_tip=0.001, lips=1.08,
                ear=1.06, neck=1.22, crease=0.9, cheekbone=0.95, temple=0.5, socket=0.85, malar=1.25, jawline=0.8),
    # Why You?, the serious one: a long, hard, hollow-cheeked face, a hawk's nose, a heavy level
    # brow over deep sockets, a narrow mouth
    "whyyou": dict(fw=0.97, cw=0.97, jaw=1.06, chin=1.10, chin_w=0.98, cheek=0.2, brow=1.2, nose=1.10, nose_w=0.98, nose_len=0.003, nose_bridge=1.2, nose_hump=0.8,
                   lips=0.78, neck=1.04, crease=1.1, cheekbone=1.16, temple=0.8, socket=1.12, malar=0.9, jawline=1.2),
}


def bulge(co, no, c, r, amt):
    """Moves the skin along its normal (out for amt > 0) under a soft gaussian patch."""
    co += (G3(co, c, r) * amt)[:, None] * no


# The head is built in three stages (Head.build, and assets/player.py for Ladjo):
#   head_mass   the big forms (skull, forehead, cheekbones, cheeks, jaw, chin, neck), fused by a
#               voxel remesh and smoothed;
#   head_detail the nose, lips and ears, fused onto that at a finer voxel;
#   head_post   moves the finished skin: sockets, creases, nostrils, lip volume, the under-jaw.
# Measurements are life size (x his left, y back, z up), for an average man: a face 0.14 across
# the cheekbones, 0.13 across the cheeks at the line of the mouth and about 0.12 at the angles of
# the jaw; the eyes, brows, mouth and jaw hinge stay where hwm.HumanSkeleton puts the face bones.
class Implicit:
    """The big forms of a head as a smooth union of ellipsoids and round cones (polynomial smooth
    minimum of their distance functions, each with its own blend radius `k`). The voxel union of the
    same shapes is projected onto it, so forms meet in clean fillets rather than creases, and
    nothing is eroded by smoothing."""

    def __init__(self, bm):
        self.bm, self.items = bm, []

    def ell(self, c, r, rot=(0, 0, 0), k=0.010):
        ell(self.bm, c, r, rot)
        M = np.array(Euler(rot, "XYZ").to_matrix(), dtype=np.float64)
        self.items.append(("e", np.array(c, dtype=np.float64), np.array(r, dtype=np.float64), M, k))

    def cap(self, a, b, ra, rb, k=0.010):
        capsule(self.bm, a, b, ra, rb)
        self.items.append(("c", np.array(a, dtype=np.float64), np.array(b, dtype=np.float64), ra, rb, k))

    def sdf(self, p):
        d = None
        for it in self.items:
            if it[0] == "e":
                _, c, r, M, k = it
                q = (p - c) @ M          # into the ellipsoid's own axes
                k0 = np.linalg.norm(q / r, axis=1)
                k1 = np.maximum(np.linalg.norm(q / (r * r), axis=1), 1e-9)
                f = k0 * (k0 - 1.0) / k1
            else:
                _, a, b, ra, rb, k = it
                ba = b - a
                t = np.clip(((p - a) @ ba) / (ba @ ba), 0.0, 1.0)
                f = np.linalg.norm(p - a - t[:, None] * ba, axis=1) - (ra + (rb - ra) * t)
            if d is None:
                d = f
            else:
                hh = np.maximum(k - np.abs(d - f), 0.0) / k
                d = np.minimum(d, f) - hh * hh * k * 0.25
        return d

    def project(self, co, steps=8):
        e = 0.0004
        for _ in range(steps):
            f = self.sdf(co)
            g = np.stack([(self.sdf(co + np.array(dv)) - self.sdf(co - np.array(dv))) / (2 * e) for dv in ((e, 0, 0), (0, e, 0), (0, 0, e))], axis=1)
            step = (f / np.maximum(np.sum(g * g, axis=1), 1e-6))[:, None] * g
            n = np.linalg.norm(step, axis=1)
            step *= (np.minimum(n, 0.003) / np.maximum(n, 1e-12))[:, None]
            co -= step
        return co

    def snap(self):
        """Moves the vertices of the voxel union now in the bmesh onto the smooth surface."""
        vs = list(self.bm.verts)
        co = np.array([v.co for v in vs], dtype=np.float64)
        co = self.project(co)
        for v, c in zip(vs, co):
            v.co = c


def head_mass(bm, h):
    imp = Implicit(bm)
    h["_implicit"] = imp
    E = imp.ell
    capsule = imp.cap
    cw, fw, jw, jz = h["cw"], h["fw"], h["jaw"], h["jaw_z"]
    ch, cwid = h["chin"], h["chin_w"]
    E((0, 0.014, 1.676), (0.0745 * cw, 0.0955, 0.088), k=0.02)                                 # skull
    E((0, -0.026, 1.692), (0.058 * cw, 0.050, 0.036 * h["fore"]), k=0.012)                    # forehead
    E((0, -0.030, 1.628), (0.067 * fw, 0.058, 0.054), k=0.015)                                # midface
    E((0, -0.022, 1.588 + jz), (0.054 * jw, 0.062, 0.038), k=0.02)                           # jaw, angle to angle
    E((0, -0.066 - 0.006 * (ch - 1), 1.565 + jz - 0.004 * (ch - 1)), (0.027 * cwid, 0.028, 0.021 * ch), k=0.014)   # chin
    mz = h["muzzle"]
    E((0, -0.074 + 0.012 * (1 - mz), 1.593), (0.031 * mz, 0.025 * mz, 0.024 * mz), k=0.014)   # the barrel of the mouth
    # the neck: one skin with the jaw, running down inside the collar (it bends with the head at
    # the top and stays with the shoulders at the foot: hwm.HumanSkeleton); it meets the jaw well
    # behind the chin so there is a floor under the jaw
    nr = h.get("neck_r", h["neck"])
    capsule((0, 0.022, 1.452), (0, 0.016, 1.585), 0.0565 * nr, 0.0500 * h["neck"], k=0.008)
    cb, b, c = h["cheekbone"], h["brow"], h["cheek"]
    for s in (-1, 1):
        E((s * 0.045 * jw, -0.002, 1.592 + jz), (0.016, 0.030, 0.031), k=0.016)               # angle of the jaw
        E((s * 0.052 * fw, -0.044, 1.636), (0.020 * cb, 0.030, 0.015 * cb), k=0.018)           # cheekbone
        E((s * 0.027, -0.079 + 0.006 * (1 - b), 1.679), (0.031, 0.016 * (0.5 + 0.5 * b), 0.0115 * (0.5 + 0.5 * b)), (0, s * 0.10, 0), k=0.016)   # brow ridge
        E((s * 0.055, -0.058, 1.662), (0.008, 0.013, 0.016), k=0.016)                           # outer rim of the socket
        if c > 0:                                                                        # the cheek, nose to jaw
            E((s * 0.040 * (fw + jw) / 2, -0.052, 1.607), (0.016 + 0.012 * c, 0.022 + 0.010 * c, 0.018 + 0.010 * c), k=0.014)
        if h["jowl"] > 0:
            j = h["jowl"]
            E((s * 0.039 * jw, -0.044, 1.572 + jz), (0.012 + 0.009 * j, 0.016 + 0.009 * j, 0.012 + 0.009 * j), k=0.014)
    if h["chin2"] > 0:
        # the soft fullness under the chin; `chin2_w` widens it back towards the angles of the jaw
        E((0, -0.040, 1.552 + jz), (0.040 * h.get("chin2_w", 1.0), 0.036, 0.010 + 0.012 * h["chin2"]), k=0.016)


def head_detail(bm, h):
    imp = h.pop("_implicit", None)
    if imp is not None:
        imp.bm = bm
        imp.snap()
    E = lambda c, r, rot=(0, 0, 0): ell(bm, c, r, rot)
    n, nw, nl, lz = h["nose"], h["nose_w"], h["nose_len"], h["lips"]
    ly = 0.014 * (1 - h["muzzle"])
    # lips: the upper a little shorter and more forward, the lower fuller
    E((0, -0.0925 + ly, 1.5905), (0.0215, 0.0080, 0.0058 * lz))
    E((0, -0.0912 + ly, 1.5782), (0.0180, 0.0086, 0.0066 * lz))
    # the nose: root (between the eyes, set back), bridge, tip and wings. `bridge` widens the bone,
    # `hump` raises its middle, `tip` lifts (+) or drops (-) the end
    tip, nb = h["nose_tip"], h["nose_bridge"]
    capsule(bm, (0, -0.0815, 1.665), (0, -0.1005 - nl, 1.628 + 0.4 * tip), 0.0092 * n * nb, 0.0094 * n)
    if h["nose_hump"]:
        E((0, -0.0950 - 0.5 * nl, 1.646), (0.0068 * n * nb, 0.0070 + 0.002 * h["nose_hump"], 0.0080), (0.55, 0, 0))
    E((0, -0.1028 - nl, 1.6215 + tip), (0.0122 * n * nw, 0.0102 * n, 0.0094 * n))
    e = h["ear"]
    for s in (-1, 1):
        soft = 1.0 - h["nostril"]      # softer noses: the wings sit closer in and blend into the tip
        E((s * 0.0106 * nw * n ** 0.6 * (1 - 0.12 * soft), -0.0950 - 0.5 * nl, 1.6150 + 0.001 * soft + 0.3 * tip), (0.0068 * n * (1 + 0.25 * soft), 0.0092, 0.0068 * n * (1 + 0.15 * soft)))
        E((s * 0.0745 * h["cw"], 0.024, 1.648), (0.0080, 0.0170 * e, 0.0290 * e), (-0.12, 0, -s * 0.22))   # ear
        E((s * 0.0735 * h["cw"], 0.020, 1.648 - 0.024 * e), (0.0075, 0.0095 * e, 0.0100 * e))              # lobe


def head_post(co, no, h):
    cr = h["crease"]
    for s in (-1, 1):
        # eye sockets (shallower than they were: they read as dark holes close up) and temples
        push(co, (s * EYE_X, -0.078, EYE_Z), (0.0175, 0.022, 0.0115), (0, 0.0105 * h["socket"], 0))
        push(co, (s * 0.058, -0.060, 1.660), (0.012, 0.02, 0.016), (-s * 0.003 * h["temple"], 0.004 * h["temple"], 0))
        push(co, (s * 0.0062 * h["nose_w"], -0.103, 1.6095 + 0.3 * h["nose_tip"]), (0.0038, 0.005, 0.004), (0, 0, 0.003 * h["nostril"]))
        # the crease from the nose to the corner of the mouth, and the corner itself
        push(co, (s * 0.029, -0.084, 1.601), (0.0045, 0.02, 0.012), (0, 0.0022 * cr, 0))
        push(co, (s * 0.0245, -0.090, 1.5845), (0.004, 0.012, 0.004), (0, 0.003, 0))
        push(co, (s * 0.084, 0.018, 1.650), (0.006, 0.009, 0.016), (-s * 0.004, 0.002, 0))    # hollow of the ear
        hollow = max(0.0, 0.35 - h["cheek"]) / 0.35
        if hollow > 0:
            push(co, (s * 0.050, -0.045, 1.600), (0.014, 0.022, 0.016), (-s * 0.0035 * hollow, 0.002 * hollow, 0))
        if h["bags"] > 0:
            push(co, (s * 0.032, -0.082, 1.641), (0.014, 0.012, 0.005), (0, -0.0018 * h["bags"], 0))
        # the front of the cheek under the eye, so the face is not flat beside the nose
        bulge(co, no, (s * 0.037, -0.075, 1.623), (0.015, 0.014, 0.012), 0.0018 * h["malar"])
    # the line of the mouth, the dip above the chin, the philtrum
    m = np.exp(-((co[:, 2] - 1.5846) / 0.0016) ** 2) * (np.abs(co[:, 0]) < 0.0235) * (co[:, 1] < -0.07)
    co[:, 1] += 0.0032 * m
    push(co, (0, -0.092, 1.5690), (0.02, 0.014, 0.0045), (0, 0.003 * h["sulcus"], 0))
    push(co, (0, -0.099, 1.6025), (0.0035, 0.01, 0.007), (0, 0.0014, 0))
    # volume in the lips
    bulge(co, no, (0, -0.098, 1.5915), (0.016, 0.008, 0.004), 0.0010 * h["lips"])
    bulge(co, no, (0, -0.097, 1.5775), (0.014, 0.008, 0.005), 0.0014 * h["lips"])
    # the floor under the jaw: lifted towards the jaw's edge so the jawline casts a shadow
    jz = h["jaw_z"]
    up = G3(co, (0, -0.036, 1.546 + jz), (0.042, 0.028, 0.011)) * np.clip((co[:, 1] + 0.088) / 0.03, 0.0, 1.0)
    co[:, 2] += 0.004 * h["jawline"] * up
    co[:, 1] += 0.003 * h["jawline"] * up


def mouth(head, ly, scaled, stripes=0.0):
    """Parts the lips of `head` (a life-size head of the kit `k`): cuts a slit along the line of
    the mouth that opens into a cavity behind the lips, and puts teeth and a tongue in it. The
    lips are weighted to the corners `lip_l`/`lip_r` and the middles `lip_u`/`lip_d`, everything
    below the cut follows the jaw (hwm.HumanSkeleton, "face"), so the mouth opens when the jaw
    drops; the game closes the slit at rest (core/src/face.rs). The inside of the cut is its own
    material, `mouth`: wet and pink at the lips, dark red over the gums, near black down the
    throat, and lit as if the bake's occlusion were mostly not there (`hwm_ao`: the sun never
    reaches it, and the bake would make it a black hole). `ly` moves the front of the cut forward
    for a fuller muzzle, `scaled` maps painted layers onto the enlarged head, `stripes` the gaps
    between the teeth (metres; 0 none). Returns the cutter (scale it with the head)."""
    zm, cx = hwm.HumanSkeleton.MOUTH_Z, hwm.HumanSkeleton.CORNER[0]
    # sections from in front of the lips to the back of the mouth: (y, half width, up, down); the
    # lips are parted by 0.8 mm, which the game closes
    secs = [(-0.125, cx, 0.0004, 0.0004), (-0.0905 + ly, cx, 0.0004, 0.0004), (-0.0860 + ly, cx - 0.0010, 0.0035, 0.0040), (-0.0800 + ly, cx - 0.0020, 0.0080, 0.0095),
            (-0.0680, cx - 0.0035, 0.0090, 0.0110), (-0.0540, cx - 0.0080, 0.0060, 0.0075)]
    bm = bmesh.new()
    N = 9
    rings = []
    for y, a, up, dn in secs:
        ring = []
        for i in range(2 * N):
            # round the section: along the top from his right to his left, back along the bottom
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
    # the cut's own faces become the head's second material (the boolean keeps their index)
    for f in bm.faces:
        f.material_index = 1
    me = bpy.data.meshes.new("mouth_cut")
    bm.to_mesh(me)
    bm.free()
    inside = paint("mouth", (0.20, 0.040, 0.034), scaled([
        # the wet inside of the lips, then the gums, then the throat
        {"c": (0, -0.100, zm), "r": (0.034, 0.017, 0.018), "col": (0.46, 0.16, 0.13), "a": 1.0, "soft": 0.8},
        {"c": (0, -0.050, zm - 0.002), "r": (0.030, 0.016, 0.030), "col": (0.035, 0.007, 0.007), "a": 1.0, "soft": 1.0},
    ]), mottle=0.04, mottle_scale=300.0, rough=0.6, surf="gloss")
    inside["hwm_ao"] = 0.15
    head.data.materials.append(inside)
    me.materials.append(head.data.materials[0])
    me.materials.append(inside)
    cut = bpy.data.objects.new("mouth_cut", me)
    scene.collection.objects.link(cut)
    cut.hide_render = True
    cut.display_type = "WIRE"
    md = head.modifiers.new("mouth", "BOOLEAN")
    md.operation = "DIFFERENCE"
    md.object = cut
    md.solver = "EXACT"
    md.material_mode = "INDEX"
    # teeth: an arch above, a little in front of the one below, which is the jaw's; the upper
    # edge shows under the lip when the mouth opens
    tooth = paint("teeth", (0.62, 0.58, 0.47), stripes=[dict(axis="x", period=stripes, duty=0.10, col=(0.20, 0.13, 0.10), a=0.8, phase=0.45)] if stripes else [],
                  mottle=0.03, rough=0.3, surf="gloss")
    tooth["hwm_ao"] = 0.45
    ty = -0.0842 + ly

    def arch(z0, z1, r, y0):
        def f(a, b, inset):
            th = (a * 2 - 1) * 1.15
            return Vector((r * math.sin(th), y0 + 0.016 * (1 - math.cos(th)) + inset * 2.0, lerp(z0, z1, b)))
        return f
    k.set_part("head", NECK)
    surface("teeth_u", arch(zm - 0.0006, zm + 0.0085, 0.0195, ty - 0.0015), 8, 1, tooth, (0, -0.05, zm), rim=0.0012)
    k.set_part("jaw", hwm.HumanSkeleton.JAW)
    surface("teeth_d", arch(zm - 0.0075, zm - 0.0012, 0.0180, ty), 8, 1, tooth, (0, -0.05, zm), rim=0.0012)
    # the tongue: flat, lying on the floor of the mouth behind the lower teeth, on its own bone
    # (the game lifts its tip for an l or a th)
    k.set_part("tongue", hwm.HumanSkeleton.TONGUE)
    tb = bmesh.new()
    bmesh.ops.create_uvsphere(tb, u_segments=12, v_segments=7, radius=1.0,
                              matrix=Matrix.Translation(Vector((0, -0.0655 + ly * 0.5, zm - 0.0058))) @ Matrix.Diagonal((0.0125, 0.0150, 0.0040, 1.0)))
    # a little fuller at the back, the tip thinner and drawn down
    for v in tb.verts:
        t = (v.co.y + 0.0655 - ly * 0.5) / 0.0150          # -1 tip .. 1 root
        v.co.z -= 0.0012 * max(0.0, -t) ** 2
        v.co.x *= 0.85 + 0.15 * (t + 1) / 2
    tongue = paint("tongue", (0.30, 0.075, 0.065), mottle=0.10, mottle_scale=900.0, rough=0.4, surf="gloss")
    tongue["hwm_ao"] = 0.35
    k._add("tongue", tb, tongue)
    k.set_part("head", NECK)
    return cut


class Head:
    """One head: `sculpt` is a key of HEADS; `tone` the skin colour (linear); `hair` the hair
    colour; `face` options for the painted layers (see skin_layers)."""

    def __init__(self, sculpt, tone, hair, **face):
        self.h = dict(HEAD_DEFAULT)
        self.h.update(HEADS[sculpt])
        self.tone, self.hair, self.face = tone, hair, face
        self.S = self.h["scale"]
        k.skeleton.fit(head=self.S)
        self.cutters = []
        self.skin = paint("skin", tone, self.scaled(self.skin_layers()), rough=0.55, mottle=0.08, mottle_scale=170.0,
                          wear=0.04)
        self.lash = k.mat("lash", (0.02, 0.014, 0.012), rough=0.6)

    # -- scaling about the neck (heads are modelled at life size, then enlarged a little: people
    #    are mostly seen small and from above)
    def hs(self, p):
        n = Vector(NECK)
        return tuple(n + (Vector(p) - n) * self.S)

    def scaled(self, layers):
        out = []
        for L in layers:
            L = dict(L)
            L["c"] = self.hs(L["c"])
            L["r"] = tuple(v * self.S for v in L["r"])
            out.append(L)
        return out

    def skin_layers(self):
        f = self.face
        tone = self.tone
        red = mixc(tone, (0.56, 0.12, 0.09), 0.75)
        shadow = mulc(tone, 0.66)
        dark = mulc(tone, 0.22)
        hair = self.hair
        brow = f.get("brow", mixc(hair, dark, 0.3))
        lip = f.get("lip", mixc(tone, (0.42, 0.10, 0.09), 0.55))
        lip_a = f.get("lip_a", 0.7)

        def sym(layer):
            out = []
            for s in (1, -1):
                L = dict(layer)
                L["c"] = (layer["c"][0] * s, layer["c"][1], layer["c"][2])
                if "rot" in layer:
                    L["rot"] = (layer["rot"][0], layer["rot"][1] * s, layer["rot"][2] * s)
                out.append(L)
            return out
        Ls = []
        # uneven colour: blotches of warmer and cooler skin over the face, finer than the blush
        Ls += [{"c": (0, -0.04, 1.63), "r": (0.10, 0.10, 0.11), "col": mixc(tone, red, 0.35), "a": f.get("blotch", 0.25), "soft": 0.9, "noise": 380.0, "thresh": 0.55, "width": 0.3},
               {"c": (0, -0.04, 1.63), "r": (0.10, 0.10, 0.11), "col": mixc(tone, (0.62, 0.52, 0.40), 0.25), "a": 0.15, "soft": 0.9, "noise": 140.0, "thresh": 0.6, "width": 0.3}]
        # weather: sun and wind on the forehead, nose and tops of the cheeks
        wx = f.get("weather", 0.0)
        if wx > 0:
            sun = mulc(mixc(tone, (0.36, 0.17, 0.09), 0.35), 0.88)
            Ls += [{"c": (0, -0.075, 1.700), "r": (0.060, 0.03, 0.030), "col": sun, "a": 0.45 * wx, "soft": 1.0},
                   {"c": (0, -0.105, 1.630), "r": (0.016, 0.03, 0.035), "col": mixc(sun, red, 0.4), "a": 0.5 * wx, "soft": 1.0}]
            Ls += sym({"c": (0.045, -0.072, 1.632), "r": (0.022, 0.03, 0.016), "col": mixc(sun, red, 0.3), "a": 0.4 * wx, "soft": 1.0})
        blush = f.get("blush", 0.22)
        Ls += sym({"c": (0.046, -0.072, 1.622), "r": (0.034, 0.04, 0.03), "col": red, "a": blush, "soft": 1.0})
        Ls += [{"c": (0, -0.110, 1.622), "r": (0.022, 0.024, 0.022), "col": red, "a": blush + 0.03, "soft": 1.0}]
        es = f.get("eye_shadow", 0.42)
        if es >= 0:
            Ls += sym({"c": (0.032, -0.072, 1.657), "r": (0.026, 0.034, 0.016), "col": shadow, "a": es, "soft": 1.0})
        else:       # lighten instead: counters the baked occlusion round the eyes and nose on softer faces
            light = mixc(tone, (0.95, 0.80, 0.72), 0.5)
            Ls += sym({"c": (0.032, -0.074, 1.655), "r": (0.030, 0.034, 0.022), "col": light, "a": -es, "soft": 1.0})
            Ls += [{"c": (0, -0.094, 1.622), "r": (0.030, 0.030, 0.026), "col": light, "a": -es, "soft": 1.0}]
        if f.get("freckles"):
            Ls += [{"c": (0, -0.08, 1.63), "r": (0.06, 0.05, 0.028), "col": mulc(tone, 0.6), "a": f["freckles"], "soft": 0.6, "noise": 900.0, "thresh": 0.58, "width": 0.05}]
        st = f.get("stubble", 0.0)
        if st > 0:
            stub = f.get("stubble_col", mixc(mulc(tone, 0.45), (0.12, 0.12, 0.14), 0.5))
            Ls += [{"c": (0, -0.035, 1.563), "r": (0.088, 0.098, 0.052), "col": stub, "a": 0.42 * st, "soft": 0.5},
                   {"c": (0, -0.035, 1.563), "r": (0.088, 0.098, 0.052), "col": mulc(stub, 0.4), "a": 0.5 * st, "soft": 0.5, "noise": 1500.0, "thresh": 0.5, "width": 0.2},
                   {"c": (0, -0.094, 1.602), "r": (0.033, 0.03, 0.0125), "col": stub, "a": 0.42 * st, "soft": 0.7}]
        if f.get("tash"):
            Ls += [{"c": (0, -0.094, 1.6005), "r": (0.030, 0.03, 0.0085), "col": f["tash"], "a": 0.95, "soft": 0.35}]
        if f.get("wrinkles"):
            a = f["wrinkles"]
            for z in (1.700, 1.709, 1.718):
                Ls += [{"c": (0, -0.08, z), "r": (0.042, 0.04, 0.0011), "col": shadow, "a": 0.55 * a, "soft": 0.8}]
            for dz, r in ((0.004, 0.25), (-0.002, 0.0), (-0.008, -0.25)):
                Ls += sym({"c": (0.060, -0.052, 1.656 + dz), "r": (0.010, 0.02, 0.0011), "rot": (0, r, 0), "col": shadow, "a": 0.5 * a, "soft": 0.8})
            Ls += sym({"c": (0.029, -0.086, 1.598), "r": (0.0022, 0.02, 0.016), "rot": (0, -0.35, 0), "col": shadow, "a": 0.5 * a, "soft": 0.8})
        # lips and the line between them
        lz = self.h["lips"]
        Ls += [{"c": (0, -0.096, 1.5905), "r": (0.0235, 0.02, 0.0056 * lz), "col": lip, "a": lip_a, "soft": 0.6},
               {"c": (0, -0.095, 1.5785), "r": (0.019, 0.02, 0.0062 * lz), "col": mixc(lip, tone, 0.15), "a": lip_a * 0.93, "soft": 0.6},
               {"c": (0, -0.093, 1.5846), "r": (0.0240, 0.02, 0.0012), "col": mulc(lip, 0.3), "a": 0.9, "soft": 0.7}]
        # the inside of the mouth (the cut made by `mouth`): dark, redder towards the lips
        Ls += [{"c": (0, -0.066, 1.5836), "r": (0.0235, 0.0170, 0.0135), "col": (0.060, 0.012, 0.012), "a": 1.0, "soft": 0.25}]
        Ls += sym({"c": (0.0062 * self.h["nose_w"], -0.1035, 1.6105), "r": (0.0040, 0.0055, 0.0032), "col": dark, "a": 0.9 * (0.4 + 0.6 * self.h["nostril"]), "soft": 0.6})
        bw = f.get("brow_w", 1.0)
        Ls += sym({"c": (0.031, -0.086, 1.678 + f.get("brow_z", 0.0)), "r": (0.022, 0.024, 0.0066 * bw), "rot": (0, -0.10 - f.get("brow_arch", 0.0), 0), "col": brow, "a": 0.95, "soft": 0.4})
        if f.get("liner"):
            Ls += sym({"c": (0.032, -0.075, 1.6585), "r": (0.0165, 0.02, 0.0042), "col": (0.03, 0.02, 0.02), "a": f["liner"], "soft": 0.5})
        # hair painted on the scalp: short back and sides, fading at the nape; ears painted back in
        crop = f.get("crop", "short")
        if crop:
            hy, hr = {"short": (0.060, (0.105, 0.115, 0.115)), "receding": (0.085, (0.105, 0.105, 0.110)), "bald": (0.105, (0.100, 0.085, 0.085)),
                      "full": (0.035, (0.110, 0.122, 0.110))}[crop]
            Ls += [{"c": (0, hy, 1.745 if crop == "full" else 1.720), "r": hr, "col": hair, "a": f.get("crop_a", 0.96), "soft": 0.10}]
            if crop != "bald":
                Ls += sym({"c": (0.071, -0.003, 1.676), "r": (0.016, 0.017, 0.043 if crop != "receding" else 0.03), "col": hair, "a": 0.95 * f.get("crop_a", 0.96), "soft": 0.6})
            Ls += sym({"c": (0.086, 0.026, 1.648), "r": (0.0105, 0.024, 0.038), "col": tone, "a": 1.0, "soft": 0.35})
            Ls += sym({"c": (0.086, 0.026, 1.648), "r": (0.012, 0.024, 0.038), "col": red, "a": 0.25, "soft": 0.8})
            Ls += sym({"c": (0.085, 0.021, 1.652), "r": (0.006, 0.008, 0.015), "col": mulc(tone, 0.5), "a": 0.55, "soft": 0.9})
        return Ls

    def eye_mat(self, name, x):
        iris = self.face.get("iris", (0.16, 0.075, 0.03))
        c = (x, EYE_Y, 1.655)
        f = (x, EYE_Y - 0.0125, 1.6545)
        return paint(name, (0.74, 0.70, 0.66), self.scaled([
            {"c": c, "r": (0.02, 0.02, 0.02), "col": (0.55, 0.30, 0.28), "a": 0.35, "soft": 0.5, "blend": "MULTIPLY"},
            {"c": f, "r": (0.0068, 0.006, 0.0068), "col": mulc(iris, 0.15), "a": 1.0, "soft": 0.2},
            {"c": f, "r": (0.0060, 0.006, 0.0060), "col": iris, "a": 1.0, "soft": 0.5},
            {"c": f, "r": (0.0028, 0.006, 0.0028), "col": (0.004, 0.004, 0.004), "a": 1.0, "soft": 0.25},
            {"c": (x + 0.0022, f[1], 1.6568), "r": (0.0012, 0.004, 0.0012), "col": (1, 1, 1), "a": 0.95, "soft": 0.4},
        ]), rough=0.15, mottle=0.0)

    # -- sculpt (shared with the player: head_mass, head_detail, head_post)
    def mass(self, bm):
        head_mass(bm, self.h)

    def detail(self, bm):
        head_detail(bm, self.h)

    def post(self, co, no):
        head_post(co, no, self.h)

    def eye(self, s):
        c = Vector((s * EYE_X, EYE_Y, EYE_Z))
        t = "l" if s > 0 else "r"
        # the ball turns on its own bone; each lid's edge follows a bone that turns about the
        # middle of the eye (hwm.HumanSkeleton)
        k.set_part("eye_" + t, c)
        k.lathe("eyeball", [(EYE_R * math.sin(a), -EYE_R * math.cos(a)) for a in (0.0, 0.3, 0.6, 0.9, 1.25, 1.6, 2.1, 2.6, PI)],
                c, self.eye_mat("eye_l" if s > 0 else "eye_r", s * EYE_X), rot=(PI / 2, 0, 0), segs=14)
        R = EYE_R + 0.0014
        LON = 1.22
        open_ = self.face.get("eye_open", 1.0)

        def sph(lon, lat, r):
            return c + Vector((r * math.sin(lon) * math.cos(lat), -r * math.cos(lon) * math.cos(lat), r * math.sin(lat)))

        def edge_up(u):
            return (0.35 * math.cos(u * PI / 2) ** 0.7) * open_ - 0.05 + 0.05 * u * s

        def edge_lo(u):
            return -0.335 * math.cos(u * PI / 2) ** 0.8 - 0.05 + 0.05 * u * s

        def upper(a, b, inset):
            u = a * 2 - 1
            return sph(u * LON, lerp(edge_up(u), 1.30, b), R - inset)

        def lower(a, b, inset):
            u = a * 2 - 1
            return sph(u * LON, lerp(edge_lo(u), -1.15, b), R - inset)

        def lashes(a, b, inset):
            u = a * 2 - 1
            return sph(u * LON, edge_up(u) + 0.075 * b - 0.02, R + 0.0005 + 0.0006 * (1 - b))
        k.set_part("lidu_" + t, c)
        surface("lid_u", upper, 10, 5, self.skin, c, rim=0.0014)
        surface("lash", lashes, 10, 1, self.lash, c)
        k.set_part("lidd_" + t, c)
        surface("lid_l", lower, 10, 3, self.skin, c, rim=0.0014)
        k.set_part("head", NECK)

    def mouth(self, head):
        """The lips, teeth, tongue and the inside of the mouth (`mouth`)."""
        self.cutters.append(mouth(head, 0.014 * (1 - self.h["muzzle"]), self.scaled, stripes=0.0072 * self.S))

    def build(self, extras=None, tris=2000):
        """Builds the head part; `extras()` adds hats and hair in life-size coordinates, which are
        then enlarged with the head."""
        k.set_part("head", NECK)
        n0 = len(k.objs)
        def face(co):
            # the face and ears keep their detail; the crown, nape and neck (hidden or plain) give it up
            f = np.clip((-0.020 - co[:, 1]) / 0.03, 0.0, 1.0) * np.clip((co[:, 2] - 1.545) / 0.02, 0.0, 1.0) * np.clip((1.70 - co[:, 2]) / 0.02, 0.0, 1.0)
            ear = np.clip((np.abs(co[:, 0]) - 0.060) / 0.008, 0.0, 1.0) * np.clip((1.695 - co[:, 2]) / 0.01, 0.0, 1.0) * np.clip((co[:, 2] - 1.60) / 0.01, 0.0, 1.0) \
                * np.clip((co[:, 1] + 0.01) / 0.01, 0.0, 1.0) * np.clip((0.065 - co[:, 1]) / 0.01, 0.0, 1.0)
            return np.clip(np.maximum(f, ear), 0.0, 1.0)
        head = blob("head", [(self.mass, 0.003, self.h["smooth"]), (self.detail, 0.002, 5)], self.skin, tris=tris, post=self.post, keep=face)
        k.face(head)
        self.mouth(head)
        for s in (1, -1):
            self.eye(s)
        global HEAD
        HEAD = head
        if extras:
            extras()
        HEAD = None
        grow = Matrix.Translation(Vector(NECK)) @ Matrix.Scale(self.S, 4) @ Matrix.Translation(-Vector(NECK))
        for ob, _ in k.objs[n0:]:
            own = Matrix.Translation(ob.location) @ ob.rotation_euler.to_matrix().to_4x4()
            ob.data.transform(grow @ own)
            ob.data.update()
            ob.update_tag()
            ob.location = (0, 0, 0)
            ob.rotation_euler = (0, 0, 0)
        for ob in self.cutters:
            ob.data.transform(grow)
            ob.data.update()
            ob.update_tag()


# ------------------------------------------------------------------------------------------------
# hats and hair (life-size head coordinates; call from Head.build(extras=...))
# ------------------------------------------------------------------------------------------------
def dome(name, c, r, mat, rim, z_top=None, nth=18, nphi=5, turn=0.008, power=1.0, top_in=0.0, cap=False):
    """Part of an ellipsoid above the height rim(th) (th = 0 at the front, pi/2 at his left),
    up to the pole or to `z_top`. The rim is turned in underneath by `turn`. `cap` closes the
    top cut at `z_top` (a flat top seen from above was a hole)."""
    bm = bmesh.new()
    rings = []
    rows = [(-1, 0.0)] + [(i, i / nphi) for i in range(nphi + 1)]
    if z_top is not None and top_in:
        rows.append((nphi + 1, 1.0))
    for i, f in rows:
        ring = []
        for j in range(nth):
            th = j / nth * 2 * PI
            p0 = math.asin(min(max((rim(th) - c[2]) / r[2], -1.0), 1.0))
            p1 = PI / 2 if z_top is None else math.asin(min(max((z_top - c[2]) / r[2], -1.0), 1.0))
            ph = lerp(p0, p1, f)
            rr = 1.0
            if i < 0:
                rr = 1.0 - turn / r[0]
            if i > nphi:
                rr = 1.0 - top_in / r[0]
            cp = max(math.cos(ph), 0.0) ** power
            ring.append(bm.verts.new((c[0] + r[0] * rr * cp * math.sin(th), c[1] - r[1] * rr * cp * math.cos(th), c[2] + r[2] * math.sin(ph))))
        rings.append(ring)
    for i in range(len(rings) - 1):
        for j in range(nth):
            try:
                bm.faces.new((rings[i][j], rings[i][(j + 1) % nth], rings[i + 1][(j + 1) % nth], rings[i + 1][j]))
            except ValueError:
                pass
    if cap and z_top is not None:
        mid = bm.verts.new(sum((v.co for v in rings[-1]), Vector()) / nth)
        for j in range(nth):
            bm.faces.new((rings[-1][j], rings[-1][(j + 1) % nth], mid))
    bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=1e-5)
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    orient(bm, Vector(c))
    return k._add(name, bm, mat)


def peak(name, mat, y0=-0.078, z0=1.708, length=0.075, width=0.074, droop=0.018, curve=0.012, tuck=0.022, thick=0.004, ns=8, nt=3):
    """Stiff cap peak, curved across, built as top, underside and edge."""
    def side(top):
        def f(a, b, inset=0):
            u = a * 2 - 1
            x = width * u * (1 - 0.22 * b * b)
            y = y0 - b * length * math.sqrt(max(1 - 0.72 * u * u, 0.0)) - tuck * (1 - u * u) + tuck
            z = z0 - droop * b - curve * u * u + (0.0 if top else -thick)
            return Vector((x, y, z))
        return f
    ft, fb = side(True), side(False)
    for top, f in ((True, ft), (False, fb)):
        bm = bmesh.new()
        g = [[bm.verts.new(f(j / ns, i / nt)) for j in range(ns + 1)] for i in range(nt + 1)]
        for i in range(nt):
            for j in range(ns):
                q = (g[i][j], g[i][j + 1], g[i + 1][j + 1], g[i + 1][j])
                bm.faces.new(q[::-1] if top else q)
        k._add(name, bm, mat)
    pts = [(0.0, i / nt) for i in range(nt)] + [(j / ns, 1.0) for j in range(ns + 1)] + [(1.0, 1 - i / nt) for i in range(1, nt + 1)]
    bm = bmesh.new()
    a = [bm.verts.new(ft(u, v)) for u, v in pts]
    b = [bm.verts.new(fb(u, v)) for u, v in pts]
    for i in range(len(pts) - 1):
        bm.faces.new((a[i], a[i + 1], b[i + 1], b[i]))
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    orient(bm, Vector((0, y0, z0 - 0.002)))
    k._add(name + "_edge", bm, mat)


def baseball_cap(mat, peak_mat=None, button=True):
    dome("cap", (0, 0.014, 1.688), (0.0835, 0.1045, 0.092), mat, lambda th: 1.703 - 0.006 * math.cos(th) - 0.004 * math.sin(th) ** 2, nth=18, nphi=5)
    peak("cap_peak", peak_mat or mat, y0=-0.080, z0=1.712, length=0.082, width=0.072, droop=0.020, curve=0.016)
    if button:
        k.lathe("cap_button", [(0.0, 0.004), (0.006, 0.0025), (0.007, 0.0)], (0, 0.014, 1.7795), mat, segs=8)


def flat_cap(mat):
    """The player's flat cap (assets/player.py cap()), a little lighter."""
    bm = bmesh.new()
    nth, nup, ndn = 20, 4, 2
    rings = []
    for i in range(-ndn, nup + 1):
        ring = []
        for j in range(nth):
            th = j / nth * 2 * PI
            sx, cy = math.sin(th), -math.cos(th)
            rim = Vector((0.100 * sx, -0.014 + 0.134 * cy, 1.723 + 0.055 * 0.134 * cy))
            if i >= 0:
                f = i / nup
                r = math.cos(f * PI / 2) ** 0.8
                h = 0.047 + 0.010 * ss((cy + 0.2) / 0.9)
                p = Vector((rim.x * r, -0.014 + (rim.y + 0.014) * r + 0.010 * (1 - r), (rim.z + h * math.sin(f * PI / 2)) * r + 1.776 * (1 - r)))
            else:
                f = -i / ndn
                band = Vector((0.0795 * sx, 0.014 + 0.101 * cy, 1.702 - 0.010 * max(cy, 0) + 0.010 * max(-cy, 0)))
                p = rim.lerp(band, f)
                p.z -= 0.006 * math.sin(f * PI)
            ring.append(bm.verts.new(p))
        rings.append(ring)
    for i in range(len(rings) - 1):
        for j in range(nth):
            try:
                bm.faces.new((rings[i][j], rings[i][(j + 1) % nth], rings[i + 1][(j + 1) % nth], rings[i + 1][j]))
            except ValueError:
                pass
    bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=1e-5)
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    orient(bm, Vector((0, 0, 1.72)))
    k._add("cap_crown", bm, mat)
    peak("cap_peak", mat, y0=-0.092, z0=1.7150, length=0.072, width=0.074, droop=0.022, curve=0.013, tuck=0.020, thick=0.0045)
    k.lathe("cap_button", [(0.0, 0.005), (0.006, 0.0035), (0.008, 0.0)], (0, -0.004, 1.7755), mat, segs=8)


def beanie(mat, cuff_mat=None):
    rim = lambda th: 1.672 + 0.018 * max(math.cos(th), 0.0) ** 2 - 0.018 * max(-math.cos(th), 0.0)
    dome("beanie", (0, 0.014, 1.672), (0.083, 0.104, 0.108), mat, rim, nth=18, nphi=5, power=0.9)
    dome("beanie_cuff", (0, 0.014, 1.672), (0.089, 0.110, 0.115), cuff_mat or mat, rim, z_top=1.722, nth=18, nphi=2, top_in=0.007, turn=0.008)


def hood(mat, lining=None):
    """A hood worn up: a shell round the head, open at the face (the pole is at the back)."""
    c = (0, 0.016, 1.662)
    r = (0.104, 0.128, 0.128)
    npsi, nth = 6, 18
    psi1 = 0.70 * PI
    bm = bmesh.new()
    rings = []
    # (the edge turns in and the inside runs on back over the crown: past the face, from below,
    # the inside of the hood is seen; it was not there, and showed the sky)
    rows = [(i / npsi, 0.0) for i in range(1, npsi + 1)] + [(1.0, 0.012), (0.9, 0.016), (0.72, 0.016), (0.52, 0.016)]
    pole = bm.verts.new((c[0], c[1] + r[1], c[2] - 0.01))
    for f, inset in rows:
        ps = psi1 * f
        ring = []
        for j in range(nth):
            th = j / nth * 2 * PI          # 0 = top, going round the y axis
            sx, cz = math.sin(th), math.cos(th)
            rr = math.sin(ps)
            # the hood sags behind the neck and hangs under the chin
            down = 1.0 + 0.10 * max(-cz, 0.0)
            x = (r[0] - inset) * rr * sx
            z = c[2] + (r[2] - inset) * rr * cz * down - 0.012 * (1 - f)
            y = c[1] + r[1] * math.cos(ps) + 0.012 * max(-cz, 0.0) * f + inset * 0.2
            ring.append(bm.verts.new((x, y, z)))
        rings.append(ring)
    for j in range(nth):
        bm.faces.new((pole, rings[0][j], rings[0][(j + 1) % nth]))
    for i in range(len(rings) - 1):
        for j in range(nth):
            bm.faces.new((rings[i][j], rings[i][(j + 1) % nth], rings[i + 1][(j + 1) % nth], rings[i + 1][j]))
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    orient(bm, Vector(c))
    k._add("hood", bm, mat)


def custodian(mat, band_mat, silver):
    """Beat constable's helmet: tall rounded crown, narrow sloping brim, a plain oval plate on the
    front (no crest), a small boss on top."""
    c = (0, 0.014, 1.705)
    rim = lambda th: 1.705
    dome("helmet", c, (0.088, 0.108, 0.152), mat, rim, nth=18, nphi=6, power=0.62, turn=0.0)
    # brim: flares out and down, a little deeper front and back
    def pt(f, th):
        fb = abs(math.cos(th)) ** 1.5
        out = (0.014 + 0.012 * fb) * f
        dz = -(0.012 + 0.016 * fb) * f ** 1.3
        return (c[0] + (0.088 + out) * math.sin(th), c[1] - (0.108 + out) * math.cos(th), c[2] + dz)
    brim("helmet_brim", mat, pt, 18)
    dome("helmet_band", c, (0.0895, 0.1095, 0.154), band_mat, lambda th: 1.707, z_top=1.722, nth=18, nphi=1, power=0.62, turn=0.0)
    # plate: an eight-pointed plain star with a domed centre
    pts = []
    for i in range(16):
        a = i / 16 * 2 * PI
        rr = 0.027 if i % 2 == 0 else 0.019
        pts.append((rr * math.sin(a), rr * math.cos(a) * 1.15))
    vs = [(x, 0.0, z) for x, z in pts] + [(0, -0.004, 0)]
    fs = [(i, (i + 1) % 16, 16) for i in range(16)]
    py = c[1] - 0.108 * math.cos(math.asin(0.062 / 0.152)) ** 0.62
    k.mesh("helmet_plate", vs, fs, silver, loc=(0, py - 0.003, 1.767), rot=(-0.20, 0, 0))
    k.lathe("helmet_plate_boss", [(0.0, 0.004), (0.007, 0.0025), (0.009, 0.0)], (0, py - 0.006, 1.767), band_mat, rot=(PI / 2 - 0.20, 0, 0), segs=8)
    k.lathe("helmet_boss", [(0.0, 0.014), (0.007, 0.011), (0.010, 0.004), (0.016, 0.0)], (0, c[1], 1.852), silver, segs=8)


def brim(name, mat, pt, nth, under=0.003):
    """A hat's brim with an underside: `pt(f, th)` is the top at `f` (0 at the crown, 1 at the
    edge) round the angle `th`; the edge is rounded and the underside runs back `under` lower.
    The game draws only the front of a face, so a single sheet left the brim invisible from
    below, wherever it turns up or flares out (the back and sides from eye height)."""
    bm = bmesh.new()
    rings = []
    for f, low in ((0.0, 0.0), (0.5, 0.0), (1.0, 0.0), (None, under * 0.5), (1.0, under), (0.5, under), (0.0, under)):
        ring = []
        for j in range(nth):
            th = j / nth * 2 * PI
            p = Vector(pt(1.0 if f is None else f, th))
            if f is None:       # the edge: a little further out, half way down
                p += Vector((math.sin(th), -math.cos(th), 0.0)) * 0.0015
            p.z -= low
            ring.append(bm.verts.new(p))
        rings.append(ring)
    for i in range(len(rings) - 1):
        for j in range(nth):
            bm.faces.new((rings[i][j], rings[i][(j + 1) % nth], rings[i + 1][(j + 1) % nth], rings[i + 1][j]))
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    # (outward is up on the top sheet: `orient` cannot tell, the two sheets' normals cancel)
    top = next(f for f in bm.faces if all(v in rings[0] or v in rings[1] for v in f.verts))
    if top.normal.z < 0:
        bmesh.ops.reverse_faces(bm, faces=list(bm.faces))
    return k._add(name, bm, mat)


TRILBY_DROP = 0.015


def trilby(mat, band_mat):
    """A soft felt hat: a rounded crown with a band, a brim turned down at the front and up at
    the back. It sits down on the head, the brim a finger over the brows (`TRILBY_DROP` lower
    than it was first built, when it perched on the crown and floated over his head)."""
    z = -TRILBY_DROP
    c = (0, 0.012, 1.690 + z)
    r = (0.087, 0.107, 0.090)
    dome("hat", c, r, mat, lambda th: 1.712 + z, nth=20, nphi=6, power=0.32, turn=0.0)
    dome("hat_band", c, (r[0] + 0.0015, r[1] + 0.0015, r[2] + 0.0015), band_mat, lambda th: 1.7125 + z, z_top=1.731 + z, nth=20, nphi=1, power=0.32, turn=0.0)
    def pt(f, th):
        cf, cb = max(math.cos(th), 0.0), max(-math.cos(th), 0.0)
        out = (0.036 + 0.008 * cf) * f
        dz = (-0.014 * cf ** 1.5 + 0.012 * cb ** 1.5 + 0.004 * abs(math.sin(th))) * f ** 1.4
        return (c[0] + (r[0] + out) * math.sin(th), c[1] - (r[1] + out) * math.cos(th), 1.713 + z + dz)
    brim("hat_brim", mat, pt, 20)
    # the crown's lining, across the inside at the band: seen from below, between the brim's
    # underside and his head, past the head it was open into the crown (inside the head it is
    # hidden)
    bm = bmesh.new()
    ring = [bm.verts.new(pt(0.0, j / 20 * 2 * PI)) for j in range(20)]
    for v in ring:
        v.co.z -= 0.003
    mid = bm.verts.new(sum((v.co for v in ring), Vector()) / 20)
    for j in range(20):
        bm.faces.new((ring[j], ring[(j + 1) % 20], mid))
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    if next(iter(bm.faces)).normal.z > 0:
        bmesh.ops.reverse_faces(bm, faces=list(bm.faces))
    k._add("hat_lining", bm, mat)


def ballistic_helmet(mat, trim):
    c = (0, 0.016, 1.676)
    rim = lambda th: 1.700 - 0.058 * ss((1 - math.cos(th)) / 1.1) + 0.012 * ss((-math.cos(th) - 0.55) / 0.45)
    dome("bhelmet", c, (0.094, 0.115, 0.104), mat, rim, nth=20, nphi=5, power=0.9, turn=0.012)
    dome("bhelmet_rim", c, (0.097, 0.118, 0.107), trim, rim, z_top=None, nth=20, nphi=1, turn=0.004) if False else None
    # short visor lip at the front
    peak("bhelmet_lip", trim, y0=-0.088, z0=1.703, length=0.022, width=0.070, droop=0.004, curve=0.010, tuck=0.012, thick=0.005, ns=6, nt=1)


def hair_blob(name, mat, parts, tris=420, voxel=0.004, smooth=6):
    """Hair as a fused mass: parts = [("e", centre, radii[, rot]) | ("c", p0, p1, r0, r1)]."""
    def build(bm):
        for p in parts:
            if p[0] == "e":
                ell(bm, p[1], p[2], p[3] if len(p) > 3 else (0, 0, 0))
            else:
                capsule(bm, p[1], p[2], p[3], p[4])
    return blob(name, build, mat, voxel=voxel, smooth=smooth, tris=tris)


def keyed(keys):
    """Piecewise-linear function of |angle| from (angle, value) keys covering 0..pi."""
    def f(th):
        a = abs(wrap(th))
        for (a0, v0), (a1, v1) in zip(keys, keys[1:]):
            if a <= a1:
                return lerp(v0, v1, ss((a - a0) / max(a1 - a0, 1e-6)))
        return keys[-1][1]
    return f


def hair_cap(mat, keys, c=(0, 0.016, 1.678), r=(0.0815, 0.1025, 0.095), power=1.0, nth=20, nphi=4, turn=0.01):
    """Hair as a close shell over the skull with a clean hairline: `keys` = [(angle, height)] gives
    the hairline from the middle of the forehead (0) round to the nape (pi)."""
    return dome("hair", c, r, mat, keyed(keys), nth=nth, nphi=nphi, power=power, turn=turn)


HAIR = {
    # a bob: full on top with a fringe, hanging to the jaw and covering the ears
    "bob": [("e", (0, 0.024, 1.694), (0.088, 0.104, 0.092)), ("e", (0, 0.075, 1.625), (0.074, 0.048, 0.075)),
            ("e", (0.070, 0.012, 1.625), (0.026, 0.060, 0.072)), ("e", (-0.070, 0.012, 1.625), (0.026, 0.060, 0.072)),
            ("e", (0, -0.064, 1.719), (0.064, 0.022, 0.028), (0.15, 0, 0))],
    # scraped back into a high ponytail
    "pony": [("e", (0, 0.026, 1.690), (0.0815, 0.102, 0.0905)), ("e", (0, 0.112, 1.735), (0.024, 0.026, 0.024)),
             ("c", (0, 0.125, 1.735), (0, 0.170, 1.66), 0.026, 0.022), ("c", (0, 0.170, 1.66), (0, 0.165, 1.565), 0.022, 0.009)],
    # mid-90s curtains: longer on top, parted in the middle
    "curtains": [("e", (0, 0.024, 1.706), (0.083, 0.102, 0.076)), ("e", (0.036, -0.046, 1.730), (0.040, 0.046, 0.020), (0.25, 0.35, 0)),
                 ("e", (-0.036, -0.046, 1.730), (0.040, 0.046, 0.020), (0.25, -0.35, 0)), ("e", (0.060, -0.062, 1.708), (0.016, 0.022, 0.030)),
                 ("e", (-0.060, -0.062, 1.708), (0.016, 0.022, 0.030)), ("e", (0, 0.072, 1.665), (0.070, 0.045, 0.055))],
    # short and thick on top
    "top": [("e", (0, 0.020, 1.712), (0.082, 0.100, 0.072)), ("e", (0, -0.050, 1.732), (0.060, 0.036, 0.028), (0.3, 0, 0))],
    # tight short afro / flat top
    "fade": [("e", (0, 0.018, 1.716), (0.0785, 0.098, 0.062)), ("e", (0, 0.012, 1.748), (0.064, 0.080, 0.032))],
}


# ------------------------------------------------------------------------------------------------
# hair as locks (life-size head coordinates; call from Head.build(extras=...))
# ------------------------------------------------------------------------------------------------
# A head of hair is a thin under-layer over the scalp (`hair_cap`, so no skin shows between the
# locks) and a few dozen locks over it: tapered clumps, three-sided in section (a ridge on top, a
# flat underside), laid from a root on the scalp along a combing direction, pulled by gravity and
# kept off the head by its real surface (the head's own mesh, `HEAD`, set by Head.build). The tips
# lift off and break the outline, and the roots at the edge make the hairline. Everything is
# geometry in the one opaque atlas, so both clients draw it as they draw the rest of the person.
HEAD = None             # the head object of the person being built (life size, before the enlargement)
SCALP = ((0.0, 0.016, 1.678), (0.0815, 0.1025, 0.095))      # the ellipsoid hair roots lie on


class Scalp:
    """Where the hair lies: the head's own surface when there is one (`HEAD`), else an ellipsoid;
    `lift(p, off)` keeps a point at least `off` out from it."""

    def __init__(self, c=None, r=None):
        self.c = Vector(c or SCALP[0])
        self.r = Vector(r or SCALP[1])
        self.bvh = None
        if HEAD is not None:
            dg = bpy.context.evaluated_depsgraph_get()
            dg.update()
            self.bvh = BVHTree.FromObject(HEAD, dg)

    def ell(self, d, off=0.0):
        """The point of the ellipsoid (inflated by `off`) in direction `d` from its centre."""
        d = Vector(d).normalized()
        u = Vector((d.x / self.r.x, d.y / self.r.y, d.z / self.r.z))
        return self.c + d / u.length + d * off

    def near(self, p):
        """Nearest point of the scalp and its outward normal."""
        p = Vector(p)
        e = self.ell(p - self.c)
        n = (e - self.c)
        n = Vector((n.x / self.r.x ** 2, n.y / self.r.y ** 2, n.z / self.r.z ** 2)).normalized()
        if self.bvh is not None:
            hit = self.bvh.find_nearest(p)
            if hit[0] is not None and (hit[0] - p).length < 0.05:
                return hit[0], hit[1].normalized()
        return e, n

    def layer(self, name, mat, keep, off=0.0012):
        """The under-layer of the hair: the head's own skin wherever `keep(p)` holds (inside the
        hairline, under any hat), lifted `off` along its normals. Without a head, None."""
        if HEAD is None:
            return None
        dg = bpy.context.evaluated_depsgraph_get()
        dg.update()
        me = bpy.data.meshes.new_from_object(HEAD.evaluated_get(dg), depsgraph=dg)
        bm = bmesh.new()
        bm.from_mesh(me)
        bpy.data.meshes.remove(me)
        bm.transform(HEAD.matrix_world)
        bm.normal_update()
        # (judged where each point is on the scalp ellipsoid, like the roots of the locks)
        on = lambda p: keep(self.ell(p - self.c))
        drop = [f for f in bm.faces if not any(on(v.co) for v in f.verts)]
        bmesh.ops.delete(bm, geom=drop, context="FACES")
        bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS")
        # the head is coarse over the crown (its triangles are spent on the face): split and
        # round the copy, so it does not catch the light in facets, and lay it back on the skin
        bmesh.ops.triangulate(bm, faces=list(bm.faces))
        bmesh.ops.subdivide_edges(bm, edges=list(bm.edges), cuts=1, smooth=0.5, use_grid_fill=True)
        for v in bm.verts:
            hit = self.bvh.find_nearest(v.co)
            if hit[0] is not None:
                n = hit[1].normalized()
                if v.is_boundary:       # the hairline: thinned almost to nothing, no step at the edge
                    v.co = hit[0] + n * (off * 0.5)
                    continue
                h = (v.co - hit[0]).dot(n)
                if h < off:
                    v.co = v.co + n * (off - h)
        bm.normal_update()
        # the locks lie on this layer where there is one (it stands a little proud of the skin)
        bm.verts.index_update()
        vs = [v.co.copy() for v in bm.verts]
        ps = [[v.index for v in f.verts] for f in bm.faces]
        dg.update()
        me = bpy.data.meshes.new_from_object(HEAD.evaluated_get(dg), depsgraph=dg)
        n0 = len(vs)
        vs += [HEAD.matrix_world @ v.co for v in me.vertices]
        ps += [[n0 + i for i in p.vertices] for p in me.polygons]
        bpy.data.meshes.remove(me)
        bm.verts.index_update()
        ob = k._add(name, bm, mat)
        self.bvh = BVHTree.FromPolygons(vs, ps)
        return ob

    def lift(self, p, off):
        q, n = self.near(p)
        h = (Vector(p) - q).dot(n)
        if h < off:
            return Vector(p) + n * (off - h), n
        return Vector(p), n


def _lock_mesh(bm, path, frames, widths, thicks, blunt=False):
    """One lock: a three-sided tapered strip along `path` (frames: (side, normal) per point; the
    widths are half widths), closed at the root, drawn to a point at the tip or, `blunt`, cut
    square (a bob's ends)."""
    rings = []
    last = path if blunt else path[:-1]
    for p, (sd, nm), w, t in zip(last, frames, widths, thicks):
        rings.append([bm.verts.new(p - sd * w - nm * t * 0.1), bm.verts.new(p + nm * t), bm.verts.new(p + sd * w - nm * t * 0.1)])
    for a, b in zip(rings, rings[1:]):
        for j in range(3):
            bm.faces.new((a[j], a[(j + 1) % 3], b[(j + 1) % 3], b[j]))
    if blunt:
        bm.faces.new(rings[-1])
    else:
        tip = bm.verts.new(path[-1])
        for j in range(3):
            bm.faces.new((rings[-1][j], rings[-1][(j + 1) % 3], tip))
    bm.faces.new((rings[0][2], rings[0][1], rings[0][0]))


def locks(name, mat, seeds, flow, length, scalp=None, width=0.0075, thick=0.0028, n=5, off=(0.0015, 0.004), gravity=0.0, curl=0.0, spin=0.35, seed=1,
          tip_out=0.002, rigid=True, blunt=False):
    """Lays a lock from each root in `seeds` (points near the scalp, life size). `flow(p)` is the
    combing direction at p (a 3D vector; only its part along the scalp is used); `length(p)` its
    length in metres (or a number). `off` = (root, middle) height above the scalp; `gravity`
    pulls the lock down (below the widest part of the head it then falls clear of it), `curl`
    turns it about the scalp normal (radians per metre), `spin` scatters the start direction
    (radians), `tip_out` lifts the tip off the layer under it. One object of all of them."""
    import random
    rnd = random.Random(seed)
    sc = scalp or Scalp()
    bm = bmesh.new()
    down = Vector((0, 0, -1))
    for s0 in seeds:
        p, nm = sc.lift(sc.near(s0)[0], off[0])
        L = length(p) if callable(length) else length
        L *= rnd.uniform(0.85, 1.15)
        if L < 0.004:
            continue
        ds = L / (n - 1)
        turn = rnd.uniform(-spin, spin)
        ww = width * rnd.uniform(0.8, 1.2)
        tt = thick * rnd.uniform(0.8, 1.2)
        cr = curl * rnd.uniform(0.7, 1.3)
        path, frames = [p], []
        prev = None
        for i in range(1, n):
            f = Vector(flow(p))
            f = f - nm * f.dot(nm)
            if f.length < 1e-6:
                f = prev if prev is not None else (Vector((0, 1, 0)) - nm * nm.y)
            f.normalize()
            ang = (turn if i == 1 else turn * 0.3) + cr * ds * i
            f = Matrix.Rotation(ang, 3, nm) @ f
            d = f + down * gravity * (i / (n - 1))
            if prev is not None:
                d = d + prev * 0.6
            d.normalize()
            t = i / (n - 1)
            q = p + d * ds
            o = lerp(off[0], off[1], math.sin(t * PI) ** 0.7 if t < 0.5 else lerp(1.0, 0.75, (t - 0.5) * 2)) + tip_out * t * t
            # held at its height over the head (combed hair lies on it), except where gravity has
            # it hanging below the widest part of the skull: there it is only kept off the head
            qs, nm2 = sc.near(q)
            h = (q - qs).dot(nm2)
            if h < o or not (gravity > 0 and q.z < sc.c.z - 0.015):
                q = qs + nm2 * o
            prev = (q - p).normalized() if (q - p).length > 1e-7 else prev
            p, nm = q, nm2
            path.append(p)
        # frames: side across the lock, normal away from the head
        for i, p in enumerate(path):
            tg = (path[min(i + 1, n - 1)] - path[max(i - 1, 0)])
            tg = tg.normalized() if tg.length > 1e-8 else Vector((0, 1, 0))
            _, nn = sc.near(p)
            sd = tg.cross(nn)
            if sd.length < 1e-6:
                sd = Vector((1, 0, 0))
            sd.normalize()
            nn = sd.cross(tg).normalized()
            frames.append((sd, nn))
        taper = 0.35 if blunt else 0.55
        widths = [ww * (0.75 + 0.35 * math.sin(min(i / (n - 1), 1.0) * PI * 0.8 + 0.3)) * (1.0 - taper * (i / (n - 1)) ** 2) for i in range(n)]
        thicks = [tt * (1.0 - 0.5 * (i / (n - 1))) for i in range(n)]
        _lock_mesh(bm, path, frames, widths, thicks, blunt)
    bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=1e-6)
    ob = k._add(name, bm, mat)
    ob["hwm_dens"] = 0.45       # hair: the shared strip of the atlas (hwm.Kit.finish)
    if rigid:
        k.rigid(ob)
    return ob


def scalp_points(count, keep, seed=2, scalp=None):
    """About `count` roots spread evenly over the scalp ellipsoid where `keep(p)` (p a point on
    it) holds: a Fibonacci spiral, jittered."""
    import random
    rnd = random.Random(seed)
    sc = scalp or Scalp()
    out = []
    N = count * 6
    tries = 0
    while len(out) < count and tries < 6:
        out = []
        for i in range(N):
            z = 1.0 - 2.0 * (i + 0.5) / N
            a = i * 2.399963 + rnd.uniform(-0.25, 0.25)
            rr = math.sqrt(max(0.0, 1 - z * z))
            d = Vector((rr * math.cos(a), rr * math.sin(a), z))
            p = sc.ell(d)
            if keep(p):
                out.append(p)
        if len(out) < count:
            N = int(N * 1.6 * count / max(len(out), 1))
        tries += 1
    rnd.shuffle(out)
    return out[:count]


def az(p, c=None):
    """Angle of a point round the head: 0 at the front, pi/2 at his left, +-pi at the back."""
    c = c or SCALP[0]
    return math.atan2(p[0] - c[0], -(p[1] - c[1]))


def under_line(keys, lo=None, hi=None):
    """A keep() for scalp_points: above the hairline `keys` ([(angle, z)] as hair_cap), and below
    the line `hi` (a hat's rim, same form) if given."""
    f = keyed(keys)
    g = keyed(hi) if hi else None
    return lambda p: p[2] > f(az(p)) and (g is None or p[2] < g(az(p))) and (lo is None or p[2] > lo)


def comb_back(lift_front=0.35):
    """Combed straight back: forward of the crown the hair goes back and a little up."""
    return lambda p: Vector((0.0, 1.0, lift_front * max(0.0, -(p[1] - 0.0) / 0.1)))


def comb_down(c=(0, 0.02, 1.76)):
    """Falling from the crown in every direction."""
    def f(p):
        v = Vector(p) - Vector(c)
        v.z = 0
        return v.normalized() * 0.5 + Vector((0, 0, -1))
    return f


def toward(t, bias=(0, 0, 0)):
    """Drawn towards a point (a ponytail's band, a bun)."""
    return lambda p: (Vector(t) - Vector(p)).normalized() + Vector(bias)


def from_part(x0, side_bias=0.0):
    """Away from a parting along x = x0, over the head and down the side."""
    def f(p):
        s = 1.0 if p[0] > x0 else -1.0
        return Vector((s, 0.25 + side_bias, -0.5))
    return f


# hairlines ([(angle round the head, z)], as hair_cap) and hat rims to keep under
LINE_CROP = [(0.0, 1.726), (0.45, 1.722), (0.8, 1.712), (1.15, 1.694), (1.5, 1.672), (2.1, 1.640), (2.6, 1.616), (PI, 1.606)]
LINE_HIGH = [(0.0, 1.752), (0.35, 1.744), (0.7, 1.722), (1.1, 1.700), (1.5, 1.676), (2.1, 1.642), (2.6, 1.616), (PI, 1.606)]   # receding at the temples
LINE_WOMAN = [(0.0, 1.728), (0.5, 1.722), (0.9, 1.704), (1.3, 1.672), (1.6, 1.652), (2.2, 1.626), (PI, 1.600)]
RIM = {     # (lowest z of the hat's rim by angle) minus a little, so hair stays out of it
    "cap": [(0.0, 1.692), (1.0, 1.694), (PI / 2, 1.696), (2.2, 1.698), (PI, 1.700)],
    "flat_cap": [(0.0, 1.688), (1.0, 1.692), (PI / 2, 1.696), (2.2, 1.704), (PI, 1.708)],
    "beanie": [(0.0, 1.686), (1.0, 1.680), (PI / 2, 1.670), (2.2, 1.660), (PI, 1.652)],
    "helmet": [(0.0, 1.700), (PI, 1.700)],
    "trilby": [(0.0, 1.708 - TRILBY_DROP), (PI, 1.708 - TRILBY_DROP)],
    "ballistic": [(0.0, 1.700), (0.9, 1.690), (PI / 2, 1.665), (2.2, 1.652), (PI, 1.650)],
    "hood": [(0.0, 1.735), (0.5, 1.725), (0.9, 1.69), (PI / 2, 1.60), (PI, 1.50)],
}


def style(kind, mat, line=None, hat=None, count=None, length=None, seed=5, under=True, scalp=None, **kw):
    """A head of hair (life size, from Head.build's extras): `kind` is
      crop       short back and sides, a little longer on top, growing from the crown whorl
      back       combed straight back from a high hairline (`length` on top)
      bob        to the jaw all round with a fringe
      curtains   parted in the middle, falling forward and to each side
      pony       scraped back into a high ponytail (with the tail)
      bun        drawn back from a side parting into a low bun at the nape, a strand loose
      curls      a set of soft curls
      flattop    a flat top: squared, with a sharp edge-up hairline (the sides are painted fades)
      number2    a very short crop: a close layer with a broken, bristly edge
      under      only what shows under a hat (`hat`: a key of RIM): sides, back, sideburns
    over an under-layer (`hair_cap`) along the hairline `line`. Returns the objects."""
    line = line or LINE_CROP
    hi = RIM[hat] if hat else None
    sc = scalp or Scalp()
    out = []
    crown = (0.0, 0.040, 1.775)
    keep = under_line(line, hi=[(a, z - 0.004) for a, z in hi] if hi else None)
    if under and kind != "flattop":
        # the under-layer: the skin of the scalp itself, lifted a little (the ears left bare
        # unless the hair covers them)
        ears = kind not in ("bob", "curls")
        inside = under_line(line, hi=[(a, z + 0.004) for a, z in hi] if hi else None)       # (a little way up under the hat)
        ob = sc.layer("hair", mat, lambda p: inside(p) and not (ears and abs(p[0]) > 0.066 and p[2] < 1.70 and -0.01 < p[1] < 0.06))
        if ob is None:
            ob = hair_cap(mat, line, turn=0.006)
        ob["hwm_dens"] = 0.45
        k.rigid(ob)
        out.append(ob)
    if kind == "crop":
        top = lambda p: lerp(kw.get("side", 0.014), kw.get("top", 0.030), ss((p[2] - 1.69) / 0.05))
        out.append(locks("locks", mat, scalp_points(count or 140, keep, seed, sc), comb_down(crown), length or top, sc, width=0.0045, thick=0.0012, n=4,
                         off=(0.0016, 0.0020), spin=0.15, seed=seed, tip_out=0.0010))
    elif kind == "number2":
        # the close layer, and short flat tufts all over it so it is not a smooth shell
        out.append(locks("bristle", mat, scalp_points(count or 110, keep, seed, sc), comb_down(crown), length or 0.010, sc, width=0.0045, thick=0.0009,
                         off=(0.0014, 0.0016), n=3, spin=0.3, seed=seed, tip_out=0.0008))
    elif kind == "back":
        top = lambda p: lerp(kw.get("side", 0.024), length or 0.060, ss((p[2] - 1.68) / 0.06))
        # back over the crown, and down behind the ears
        comb = lambda p: Vector((0.25 * sgn(p[0]) * ss((abs(p[0]) - 0.04) / 0.03), 1.0, -0.25 - 0.6 * ss(p[1] / 0.06)))
        out.append(locks("locks", mat, scalp_points(count or 90, keep, seed, sc), comb, top, sc, width=0.0036, thick=0.0010, off=(0.0016, 0.0022), spin=0.05, seed=seed, n=5, tip_out=0.0006))
    elif kind == "under":
        def f(p):
            a = az(p)
            if abs(a) < 1.25:       # in front of the ear: down the sideburn
                return Vector((0.0, 0.25, -1.0))
            return Vector((0.0, 0.6, -1.0))
        out.append(locks("locks", mat, scalp_points(count or 90, keep, seed, sc), f, length or 0.020, sc, width=0.0045, thick=0.0012,
                         off=(0.0016, 0.0020), spin=0.12, seed=seed, tip_out=0.0008, n=4))
    elif kind == "bob":
        jaw = kw.get("jaw", 1.600)
        def L(p):
            if az(p) == 0 or abs(az(p)) < 0.55:      # the fringe: to just above the brows
                return max(0.012, p[2] - 1.700 + 0.010)
            return max(0.02, (p[2] - jaw) * 1.25 + 0.01)
        out.append(locks("locks", mat, scalp_points(count or 90, keep, seed, sc), comb_down((0, 0.035, 1.775)), length or L, sc, width=0.0110, thick=0.0018,
                         off=(0.003, 0.010), gravity=0.7, spin=0.15, seed=seed, n=7, tip_out=0.004, blunt=True))
    elif kind == "curtains":
        def f(p):
            s = 1.0 if p[0] > 0 else -1.0
            front = ss((0.02 - p[1]) / 0.06)
            return Vector((s * (0.7 + 0.3 * front), -0.6 * front + 0.5 * (1 - front), -0.6))
        def L(p):
            return lerp(0.035, kw.get("top", 0.085), ss((p[2] - 1.68) / 0.06)) if p[1] < 0.03 else lerp(0.03, 0.05, ss((p[2] - 1.68) / 0.06))
        out.append(locks("locks", mat, scalp_points(count or 80, keep, seed, sc), f, length or L, sc, width=0.0095, thick=0.0016,
                         off=(0.002, 0.007), gravity=0.35, spin=0.12, seed=seed, n=7, tip_out=0.003))
    elif kind == "pony":
        band = Vector(kw.get("band", (0, 0.112, 1.735)))
        out.append(locks("locks", mat, scalp_points(count or 70, keep, seed, sc), toward(band), lambda p: (Vector(p) - band).length * 0.95, sc, width=0.0090, thick=0.0013,
                         off=(0.0010, 0.0030), spin=0.05, seed=seed, n=6, tip_out=0.0))
        # the tail: locks from the band, out and down
        bm_seeds = [band + Vector((0.011 * math.cos(a), 0.004, 0.011 * math.sin(a))) for a in [i / 14 * 2 * PI for i in range(14)]]
        tail = Scalp((band.x, band.y - 0.01, band.z - 0.08), (0.02, 0.02, 0.09))     # a slim column for the tail to hang by
        tail.bvh = None
        out.append(locks("tail", mat, bm_seeds, lambda p: Vector((0, 0.45, -1.0)), kw.get("tail", 0.16), tail, width=0.0125, thick=0.0045, off=(0.0, 0.008),
                         gravity=1.2, spin=0.3, seed=seed + 1, n=7, tip_out=0.004))
    elif kind == "bun":
        bun = Vector(kw.get("bun", (0, 0.112, 1.640)))
        px = kw.get("part", 0.022)
        def f(p):
            t = (bun - Vector(p)).normalized()
            # away from the parting first, then round to the bun
            s = 1.0 if p[0] > px else -1.0
            near = ss((0.035 - abs(p[0] - px)) / 0.035) * ss((0.0 - p[1]) / 0.05)
            return t + Vector((s * 0.9 * near, 0, 0))
        out.append(locks("locks", mat, scalp_points(count or 80, keep, seed, sc), f, lambda p: min((Vector(p) - bun).length * 1.05, 0.16), sc, width=0.0090, thick=0.0013,
                         off=(0.0010, 0.0035), spin=0.04, seed=seed, n=7, tip_out=0.0))
        # the bun: locks wound round it
        coil = Scalp(tuple(bun), (0.020, 0.016, 0.020))
        coil.bvh = None
        cs = [bun + Vector((0.020 * math.cos(a), -0.004, 0.020 * math.sin(a))) for a in [i / 9 * 2 * PI for i in range(9)]]
        out.append(locks("bun", mat, cs, lambda p: Vector((-(p[2] - bun.z), 0.0, p[0] - bun.x)), 0.06, coil, width=0.0100, thick=0.0040, off=(0.004, 0.010),
                         curl=0.0, spin=0.1, seed=seed + 2, n=6, tip_out=0.002))
        # a strand loose at the temple
        t0 = kw.get("strand", (0.060, -0.040, 1.690))
        out.append(locks("strand", mat, [Vector(t0)], lambda p: Vector((0.15, -0.15, -1.0)), 0.075, sc, width=0.0050, thick=0.0014, off=(0.002, 0.006),
                         gravity=0.8, spin=0.0, seed=seed + 3, n=6, tip_out=0.004))
    elif kind == "curls":
        out.append(locks("curls", mat, scalp_points(count or 70, keep, seed, sc), comb_down((0, 0.03, 1.78)), length or 0.040, sc, width=0.0085, thick=0.0045,
                         off=(0.004, 0.010), curl=kw.get("curl", 120.0), spin=PI, seed=seed, n=6, tip_out=0.002))
    elif kind == "flattop":
        c, r = (0, 0.016, 1.684), (0.0805, 0.1005, 0.090)
        ob = dome("hair", c, r, mat, keyed(line), z_top=kw.get("top", 1.772), nth=28, nphi=4, power=0.55, turn=0.004, top_in=0.010, cap=True)
        ob["hwm_dens"] = 0.5
        k.rigid(ob)
        out.append(ob)
    for ob in out:
        k.rigid(ob)
    return out


def brows(mat, bushy=1.0, col_seed=3, lift=0.0006, spread=1.0):
    """Eyebrows with volume: a row of short tufts along each brow, rooted in the skin over the
    brow bone (found on the head's mesh), lying outwards and a little up; `bushy` lengthens and
    thickens them (an old man's). They move with the brow bones (weighted as the face)."""
    import random
    rnd = random.Random(col_seed)
    if HEAD is None:
        return []
    dg = bpy.context.evaluated_depsgraph_get()
    dg.update()
    bvh = BVHTree.FromObject(HEAD, dg)
    out = []
    for s in (1, -1):
        bm = bmesh.new()
        nt = int(round(9 * spread))
        for row in range(2):
            for i in range(nt):
                u = (i + 0.5 * row + rnd.uniform(-0.2, 0.2)) / nt       # 0 inner end .. 1 outer end
                x = s * (0.012 + 0.036 * u * spread)
                z = 1.6755 + 0.0055 * math.sin(u * PI * 0.9) + (0.0022 if row else -0.0010) - 0.003 * u * u
                hit = bvh.ray_cast(Vector((x, -0.2, z)), Vector((0, 1, 0)))
                if hit[0] is None:
                    continue
                q, nm = hit[0], hit[1].normalized()
                # the hairs lie out along the brow and a little up; the inner ones stand up more
                d = Vector((s * (0.55 + 0.45 * u), 0.0, 0.55 - 0.45 * u + 0.15 * rnd.uniform(-1, 1)))
                d = (d - nm * d.dot(nm)).normalized()
                L = (0.0065 + 0.004 * bushy) * rnd.uniform(0.8, 1.2) * (1.15 - 0.3 * u)
                w = (0.0016 + 0.0009 * bushy) * rnd.uniform(0.8, 1.2) * (1.0 - 0.35 * u)
                t = (0.0008 + 0.0007 * bushy)
                pts, frames = [], []
                for j in range(4):
                    tt = j / 3
                    p = q + nm * (lift + 0.0006 + 0.0016 * bushy * math.sin(tt * PI * 0.8)) + d * L * tt + nm * 0.0012 * bushy * tt * tt
                    pts.append(p)
                for j, p in enumerate(pts):
                    tg = (pts[min(j + 1, 3)] - pts[max(j - 1, 0)]).normalized()
                    sd = tg.cross(nm).normalized()
                    frames.append((sd, sd.cross(tg).normalized()))
                _lock_mesh(bm, pts, frames, [w, w * 0.95, w * 0.6, 0.0], [t, t * 0.8, t * 0.5, 0.0])
        bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=1e-6)
        ob = k._add("brow", bm, mat)
        ob["hwm_dens"] = 0.6
        k.face(ob)
        out.append(ob)
    return out


# ------------------------------------------------------------------------------------------------
# bodies
# ------------------------------------------------------------------------------------------------
#        z      w      front  back   yc     (the player's torso)
TORSO_M = [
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
]


# how far round an open top its facing runs inside each front edge (a share of the way round)
FACING = 0.15


class Body:
    """Build: `sh`, `waist`, `hip` scale the widths at the shoulders, waist and hips; `depth` scales
    front-to-back; `belly`, `bust`, `seat` add to the front or back (metres); `limb` scales arm and
    leg thickness; `neck` the neck."""

    def __init__(self, skin, sh=1.0, waist=1.0, hip=1.0, depth=1.0, belly=0.0, bust=0.0, seat=0.0, limb=1.0, neck=1.0, chest=0.0, foot=1.0, hand=1.0):
        self.skin = skin
        self.limb, self.neck_s, self.foot, self.hand_s = limb, neck, foot, hand
        k.skeleton.fit(hand=hand)
        rows = []
        for z, w, f, b, yc in TORSO_M:
            t_sh = ss((z - 1.14) / 0.12)
            t_hip = ss((0.99 - z) / 0.08)
            ws = lerp(lerp(waist, hip, t_hip), sh, t_sh)
            if z >= 1.47:
                ws = lerp(ws, neck, 0.7)
            f2 = f * depth + belly * bump(z, 1.02, 0.13) + bust * bump(z, 1.27, 0.062) + chest * bump(z, 1.28, 0.10)
            b2 = b * depth + seat * bump(z, 0.87, 0.07) + 0.4 * belly * bump(z, 1.0, 0.12)
            if z >= 1.44:
                f2, b2 = lerp(f, f2, 0.4), lerp(b, b2, 0.4)
            rows.append((z, w * ws, f2, b2, yc))
        self.rows = rows
        self.T = Curve(rows)
        self.NK = Curve([(1.44, 0.062 * neck, 0.057 * neck, 0.063 * neck, 0.020), (1.50, 0.060 * neck, 0.056 * neck, 0.061 * neck, 0.016), (1.565, 0.058 * neck, 0.055 * neck, 0.059 * neck, 0.011)])

    def pt(self, z, a, off=0.0):
        return fpt(self.T, z, a, off, TP)

    # -- torso pieces (part "body")
    def pelvis(self, mat, z1=0.995, off=0.002):
        k.set_part("body")
        form("pelvis", self.T, mat, [0.765, 0.80, 0.86, 0.92, z1], nseg=20, off=off, p=TP, caps=(True, False))

    def neck(self):
        """Nothing now: the neck is the lower end of the head's skin (Head.mass), so there is no
        step under the jaw and it turns with the head."""

    def under(self, mat, z0=0.975, z1=1.50, keep=None, off=0.0, nseg=22):
        """The layer next to the body (shirt, T-shirt); `keep(a, z)` leaves out what is hidden."""
        k.set_part("body")
        zs = [z for z in (0.975, 1.06, 1.14, 1.24, 1.33, 1.38, 1.41, 1.44, 1.47, 1.50) if z0 - 1e-6 <= z <= z1 + 1e-6]
        if zs[0] > z0 + 1e-6:
            zs = [z0] + zs
        form("under", self.T, mat, zs, nseg=nseg, off=off, p=TP, caps=(False, True), keep=keep)

    def hung(self, z0, hang=0.88, flare=0.0):
        """The torso sections, but below `hang` the cloth drops straight (or flares) instead of
        following the seat in between the legs."""
        rows = [r for r in self.rows if r[0] >= hang - 1e-6]
        if z0 < hang - 0.005:
            w, f, b, yc = self.T(hang)[:4]
            rows = [(z0 - 0.01, w + flare, f + flare, b + flare, yc), (hang, w, f, b, yc)] + [r for r in rows if r[0] > hang + 0.01]
        return Curve(rows)

    def garment(self, name, mat, z0, z1=1.462, off=0.008, a0=None, wr=None, ns=20, zs=None, rim=0.006, flare=0.0, a_max=None, yoke=0.03, hang=0.88, closed=False, part="body", lip=0.012):
        """A top round the torso from hem `z0` to `z1`. Open garments run from one front edge to the
        other: `a0(z)` is the angle of the front edge (0 = the two edges meet as a zip). `closed`
        makes a seamless pullover instead, its ends turned in by `lip` (as far as the gap to what
        is under it, or from below the inside shows past the hem: nothing). `yoke` widens the
        shoulders so the sleeve head sits under them; `flare` lets the hem stand off; `a_max` stops
        it short of the back."""
        k.set_part(part)
        cur = self.hung(z0, hang, flare)
        zs = zs or [z for z in (0.56, 0.64, 0.72, 0.80, 0.84, 0.88, 0.92, 0.96, 1.00, 1.06, 1.12, 1.18, 1.24, 1.29, 1.33, 1.37, 1.40, 1.425, 1.445, 1.462, 1.48) if z0 + 0.012 < z < z1 - 0.008]
        zs = [z0] + list(zs) + [z1]
        nt = len(zs) - 1

        def extra(ang, z):
            return yoke * bump(z, 1.405, 0.05) * math.sin(ang) ** 2 + (wr(ang, z) if wr else 0.0)
        if closed:
            return form(name, cur, mat, zs, nseg=ns, off=off, p=TP, wr=extra, caps=(False, False), lip=(lip, lip))

        def f(a, b, inset):
            fi = b * nt
            i = min(int(fi), nt - 1)
            z = lerp(zs[i], zs[i + 1], fi - i)
            A0 = a0(z) if a0 else 0.0
            A1 = (2 * PI - A0) if a_max is None else a_max
            ang = lerp(A0, A1, a)
            return fpt(cur, z, ang, off + extra(ang, z) - inset, TP)
        # (a facing down each front edge, so past the edge the inside of the far front is seen)
        return surface(name, f, ns, nt, mat, (0, 0, (z0 + z1) / 2), rim=rim, lining=[(0.0, FACING), (1.0 - FACING, 1.0)])

    def skirts(self, mat, z0, z1=0.86, off=0.02, flare=0.035, n=8, rows=4, hang=0.88):
        """The part of a long coat below the hips, as two halves that swing with the thighs."""
        w, f, b, yc = self.T(hang)[:4]
        for s in (1, -1):
            k.set_part("thigh_" + ("l" if s > 0 else "r"), (s * HIP_X, 0, HIP_Z))
            bm = bmesh.new()
            grid = []
            for i in range(rows + 1):
                t = i / rows
                z = lerp(z1, z0, t)
                o = off + flare * t
                row = []
                for j in range(n + 1):
                    ang = s * PI * j / n
                    sa, ca = math.sin(ang), math.cos(ang)
                    e = 2.0 / TP
                    x = (w + o) * sgn(sa) * abs(sa) ** e
                    d = ((f if ca > 0 else b) + o) * sgn(ca) * abs(ca) ** e
                    fold = 0.004 * math.sin(ang * 7 + s) * t
                    row.append(bm.verts.new((x + (0.002 * s if j in (0, n) else 0.0), yc - d - fold * ca, z)))
                grid.append(row)
            for i in range(rows):
                for j in range(n):
                    bm.faces.new((grid[i][j], grid[i][j + 1], grid[i + 1][j + 1], grid[i + 1][j]))
                bm.faces.new((grid[i][0], grid[i + 1][0], grid[i + 1][n], grid[i][n]))    # the inner face between the legs
            bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
            orient(bm, Vector((s * 0.1, 0, (z0 + z1) / 2)))
            k._add("skirt", bm, mat)

    def stand_collar(self, mat, top=1.530, off=0.014, gap=0.22, base_z=1.455, base_off=0.008, ns=14, rim=0.005, lean=0.0):
        """Stand-up collar (tracksuit funnel, anorak, fleece): rises from the shoulders round the neck,
        open by `gap` radians each side of the front."""
        k.set_part("body")

        def f(a, b, inset):
            ang = lerp(gap, 2 * PI - gap, a)
            front = abs(a * 2 - 1) ** 3
            lo = self.pt(base_z, ang, base_off)
            hi = fpt(self.NK, top - 0.012 * front, ang, off + lean * front)
            mid = fpt(self.NK, lerp(base_z, top, 0.35), ang, off + 0.012)
            p = (1 - b) ** 2 * lo + 2 * b * (1 - b) * mid + b * b * hi
            if inset:
                p = p + (Vector((0, 0.012, p.z)) - p).normalized() * inset
            return p
        surface("collar", f, ns, 3, mat, (0, 0.012, 1.49), rim=rim, lining=[(0.0, 1.0)])

    def fold_collar(self, mat, ztop=1.512, leaf=0.036, gap=0.36, off=0.0075, edge_off=0.0125, ns=16, point=0.020):
        """Shirt or jacket collar: stands at the neck and folds down on to the shoulders (after the
        player's shirt collar)."""
        k.set_part("body")

        def f(a, b, inset):
            ang = lerp(gap, 2 * PI - gap, a)
            front_ = abs(a * 2 - 1) ** 3
            zt = ztop - 0.016 * front_ - 0.004 * (1 - abs(math.cos(ang)))
            lf = leaf + point * front_
            top = fpt(self.NK, zt, ang, off)
            swing = ang + (0.20 * front_ * (1 if a < 0.5 else -1))
            edge = self.pt(zt - lf, swing, edge_off)
            edge.z = zt - lf
            mid = top.lerp(edge, 0.5) + Vector((top.x, top.y - 0.012, 0)).normalized() * 0.006
            mid.z += 0.010
            p = (1 - b) ** 2 * top + 2 * b * (1 - b) * mid + b * b * edge
            if inset:
                p = p + (Vector((0, 0.012, p.z)) - p).normalized() * inset
            return p
        surface("collar", f, ns, 3, mat, (0, 0.012, 1.47), rim=0.004, lining=[(0.0, 1.0)])

    def neck_fill(self, mat, z, off, yoke=0.0, gap=0.0, ns=28, inner=-0.014):
        """The floor of the gap round the neck, under a collar: a ring at height `z` from inside
        the neck out to just inside the outermost top (its `off` and `yoke`), facing up, round the
        back from `gap` radians either side of the front (0: all round, under a closed top). The
        clothes are open shells over a trunk that is not there, so looking down past a collar or
        the top of a jacket, into the gap between it and the neck or the layer under it, showed the
        inside of the back of the top and nothing in front of it: what was behind the figure."""
        k.set_part("body")

        def f(a, b, inset):
            ang = lerp(gap, 2 * PI - gap, a)
            lo = fpt(self.NK, z, ang, inner)
            hi = self.pt(z, ang, off - 0.003 + yoke * bump(z, 1.405, 0.05) * math.sin(ang) ** 2)
            return lo.lerp(hi, b)
        return surface("neck_fill", f, ns, 2, mat, (0, 0.012, z - 0.5))

    # -- legs
    def leg(self, s, mat, kind="trouser", lw=1.0, shin_mat=None, short_mat=None, short_len=0.22, nseg=12, hem_z=0.078, crease=0.0):
        """kind: 'trouser' (cloth to a hem over the shoe), 'slim' (leggings, tights or bare legs down
        to the ankle), 'shorts' (bare legs in `mat`, shorts in `short_mat` on the thigh)."""
        tag = "l" if s > 0 else "r"
        cx = s * HIP_X
        L = self.limb
        slim = kind in ("slim", "shorts")
        tw = lw * L * (0.92 if slim else 1.0)
        TH_ROWS = [(z + HIP_Z, w * tw, f * tw, b * tw, 0.0) for z, w, f, b in [
            (0.095, 0.030, 0.035, 0.035), (0.07, 0.066, 0.074, 0.076), (0.03, 0.084, 0.096, 0.102), (-0.02, 0.087, 0.101, 0.106), (-0.12, 0.086, 0.097, 0.098),
            (-0.24, 0.079, 0.086, 0.084), (-0.34, 0.071, 0.076, 0.074)]]
        TH_Z = [HIP_Z + z for z in (0.095, 0.07, 0.03, -0.02, -0.06, -0.12, -0.24, -0.32)]
        KNEE_ZS = [KNEE_Z + z for z in (0.07, 0.04, 0.015, -0.015, -0.04, -0.07)]

        def cr(a):
            return crease * (bump(wrap(a), 0, 0.09) + 0.7 * bump(wrap(a - PI), 0, 0.09))

        def thigh_wr(a, z):
            return cr(a) * ss((HIP_Z - 0.06 - z) / 0.1) * ss((z - (KNEE_Z - 0.03)) / 0.04) \
                + 0.0028 * math.sin(z * 70 + 2.5 * math.sin(a + s)) * bump(z, KNEE_Z + 0.07, 0.06) * (0.4 + 0.6 * abs(math.sin(a)))
        if kind == "shorts":
            k.set_part("thigh_" + tag, (cx, 0, HIP_Z))
            SH = Curve([(z + HIP_Z, w * lw * L, f * lw * L, b * lw * L, 0.0) for z, w, f, b in [
                (0.095, 0.034, 0.040, 0.040), (0.07, 0.072, 0.080, 0.082), (0.03, 0.092, 0.104, 0.110), (-0.02, 0.097, 0.110, 0.114), (-0.12, 0.099, 0.110, 0.110), (-0.30, 0.100, 0.108, 0.106)]])
            form("shorts", SH, short_mat, [HIP_Z + z for z in (0.095, 0.07, 0.03, -0.02, -0.06, -0.10, -0.16, -short_len)], nseg=nseg, cx=cx, caps=(True, False), lip=(0, 0.02),
                 wr=lambda a, z: 0.003 * math.sin(a * 5 + z * 30 + s) * ss((HIP_Z - z) / 0.15))
        # one tube from inside the seat to the hem or ankle (named for the shin, whose shoe it meets)
        k.set_part("shin_" + tag, (cx, 0, KNEE_Z))
        sm = shin_mat or mat
        split = None if sm is mat else (sm, KNEE_Z + 0.03)
        if not slim:
            LEG = Curve(TH_ROWS + [(z + KNEE_Z, w * tw, f * tw, b * tw, yc) for z, w, f, b, yc in [
                (0.0, 0.0658, 0.0698, 0.0698, 0), (-0.06, 0.064, 0.066, 0.072, 0.002), (-0.16, 0.062, 0.063, 0.072, 0.004),
                (-0.25, 0.061, 0.063, 0.070, 0.004), (-0.30, 0.062, 0.068, 0.073, 0.004), (-0.322, 0.063, 0.074, 0.075, 0.004)]])
            hz = hem_z - KNEE_Z
            form("leg", LEG, mat, TH_Z + KNEE_ZS + [KNEE_Z + z for z in (-0.14, -0.22, -0.27, hz + 0.022, hz)], nseg=nseg, cx=cx, caps=(True, False), lip=(0, 0.02), mat2=split,
                 wr=lambda a, z: thigh_wr(a, z) if z > KNEE_Z else cr(a) * ss((KNEE_Z - 0.02 - z) / 0.05)
                 + 0.0045 * math.sin(z * 150 + 1.5 * math.sin(a * 2 + s)) * ss((0.20 - z) / 0.08) * (0.35 + 0.65 * max(math.cos(a), 0.0)))
        else:
            LEG = Curve(TH_ROWS + [(z + KNEE_Z, w * tw, f * tw, b * tw, yc) for z, w, f, b, yc in [
                (0.0, 0.064, 0.068, 0.068, 0), (-0.07, 0.060, 0.058, 0.074, 0.004), (-0.14, 0.057, 0.054, 0.074, 0.006),
                (-0.22, 0.046, 0.046, 0.058, 0.006), (-0.28, 0.038, 0.040, 0.046, 0.006), (-0.33, 0.036, 0.040, 0.044, 0.008)]])
            form("leg", LEG, mat, TH_Z + KNEE_ZS + [KNEE_Z + z for z in (-0.14, -0.22, -0.28, -0.33)], nseg=nseg, cx=cx, caps=(True, False), mat2=split)

    def shoe(self, s, mat, sole_mat, top=0.15, sole=0.026, heel=0.0, NB=16, NH=5, bulk=1.0, tread=None):
        """Shoe on the shin part: an upper that rises from the sole outline to the ankle at `top`,
        on a sole slab `sole` thick (`heel` adds a block under the heel and lifts the rest)."""
        tag = "l" if s > 0 else "r"
        cx = s * HIP_X
        F = self.foot
        k.set_part("shin_" + tag, (cx, 0, KNEE_Z))

        def outline(grow, n=NB):
            pts = []
            for i in range(n):
                th = i / n * 2 * PI
                y = -0.0575 - 0.1385 * F * math.cos(th)
                t = (y + 0.196) / 0.277
                w = (0.035 + 0.013 * bump(t, 0.33, 0.24) + 0.002 * bump(t, 0.9, 0.15) - 0.003 * bump(t, 0.63, 0.12)) * F * bulk
                sq = sgn(math.sin(th)) * abs(math.sin(th)) ** 0.8
                pts.append(Vector((cx + (w + grow) * sq - s * 0.006 * bump(t, 0.2, 0.25), -0.0575 - (0.1385 * F + grow) * math.cos(th), 0.0)))
            return pts
        base = outline(-0.0015)
        bm = bmesh.new()
        rings = []
        for j in range(NH + 1):
            f = j / NH
            ring = []
            for i in range(NB):
                th = i / NB * 2 * PI
                toe = max(math.cos(th), 0.0) ** 1.5
                heel_ = max(-math.cos(th), 0.0)
                p0 = base[i].copy()
                p0.z = sole
                p2 = Vector((cx + 0.041 * math.sin(th), 0.010 - 0.043 * math.cos(th), top))
                p1 = p0.lerp(p2, 0.10 + 0.10 * toe)
                p1.z = sole + (top - sole) * (0.48 - 0.20 * toe + 0.08 * heel_) * bulk
                p1 = p1.lerp(Vector((p2.x, p2.y, p1.z)), 0.35 * heel_)
                ring.append(bm.verts.new((1 - f) ** 2 * p0 + 2 * f * (1 - f) * p1 + f * f * p2))
            rings.append(ring)
        for j in range(NH):
            for i in range(NB):
                bm.faces.new((rings[j][i], rings[j][(i + 1) % NB], rings[j + 1][(i + 1) % NB], rings[j + 1][i]))
        bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
        orient(bm, Vector((cx, -0.04, 0.08)))
        k._add("shoe", bm, mat)
        if heel > 0:
            slab("sole", outline(0.003), heel * 0.4, sole, sole_mat)
            slab("heel", [q for q in outline(0.002, 28) if q.y > 0.012], 0.0, heel * 0.4 + 0.001, sole_mat)
            slab("forepart", [q for q in outline(0.002, 28) if q.y < -0.050], 0.0, heel * 0.4 + 0.001, sole_mat)
        else:
            slab("sole", outline(0.0035), 0.0, sole, tread or sole_mat)

    # -- arms
    def arm(self, s, mat, fore_mat=None, short=False, off=0.0, cuff_z=0.822, hand=True, nseg=10, puff=None, fist=False, glove=None, hand_tris=300, wr_amt=1.0):
        """Upper arm and forearm in `mat` (`fore_mat` if the forearm differs; `short` = short
        sleeve over a bare arm). The left hand is part of fore_l; the right hand is its own part
        hand_r (pivot at the palm), as in player.py."""
        tag = "l" if s > 0 else "r"
        cx = s * SH_X
        L = self.limb
        up = [(0.040, 0.016, 0.020, 0.020), (0.031, 0.032, 0.038, 0.038), (0.010, 0.047, 0.055, 0.055), (-0.03, 0.055, 0.064, 0.063), (-0.10, 0.056, 0.063, 0.061),
              (-0.18, 0.054, 0.061, 0.059), (-0.25, 0.052, 0.057, 0.056)]
        fo = [(0.0, 0.0495, 0.0535, 0.054, 0), (-0.05, 0.050, 0.057, 0.054, -0.002), (-0.11, 0.047, 0.053, 0.050, -0.002),
              (-0.18, 0.038, 0.043, 0.042, 0), (-0.235, 0.028, 0.034, 0.033, 0), (-0.272, 0.0245, 0.031, 0.030, 0)]
        UP_Z = [SH_Z + z for z in (0.040, 0.031, 0.010, -0.03, -0.065, -0.10, -0.18, -0.24)]
        ELBOW_ZS = [ELBOW_Z + z for z in (0.055, 0.03, 0.01, -0.01, -0.03, -0.055)]
        pf0 = puff or (lambda a, z: 0.0)
        pf = lambda a, z: pf0(a, z) - off * ss((z - SH_Z + 0.02) / 0.05)     # no extra bulk on the point of the shoulder
        fm = fore_mat or mat
        bare = short or fm is self.skin
        # one tube from inside the shoulder to the cuff or wrist (named for the forearm, whose hand
        # it meets); a short sleeve is a second, open tube over the bare arm
        k.set_part("fore_" + tag, (cx, 0, ELBOW_Z))
        if short:
            ARM = Curve([(z + SH_Z, w * L - 0.004, f * L - 0.004, b * L - 0.004, 0.0) for z, w, f, b in up[3:]] + [(z + ELBOW_Z, w * L, f * L, b * L, yc) for z, w, f, b, yc in fo])
            form("arm", ARM, self.skin, UP_Z[4:] + ELBOW_ZS + [ELBOW_Z + z for z in (-0.11, -0.18, -0.235, -0.272)], nseg=nseg, cx=cx, caps=(False, True))
            k.set_part("upper_" + tag, (cx, 0, SH_Z))
            UP = Curve([(z + SH_Z, w * L, f * L, b * L, 0.0) for z, w, f, b in up])
            form("sleeve", UP, mat, [SH_Z + z for z in (0.040, 0.031, 0.010, -0.03, -0.065, -0.10, -0.165)], nseg=nseg, cx=cx, off=off + 0.004, caps=(True, False), lip=(0, 0.012),
                 wr=lambda a, z: 0.002 * math.sin(a * 5 + z * 30) * bump(z, SH_Z - 0.03, 0.06))
            k.set_part("fore_" + tag, (cx, 0, ELBOW_Z))
        elif bare:
            ARM = Curve([(z + SH_Z, w * L + off, f * L + off, b * L + off, 0.0) for z, w, f, b in up] + [(z + ELBOW_Z, w * L, f * L, b * L, yc) for z, w, f, b, yc in fo])
            form("arm", ARM, mat, UP_Z + ELBOW_ZS + [ELBOW_Z + z for z in (-0.11, -0.18, -0.235, -0.272)], nseg=nseg, cx=cx, caps=(True, True), mat2=(self.skin, ELBOW_Z + 0.03), wr=pf)
        else:
            # sleeve to a cuff at the wrist: fuller than the arm, gathered at the end
            cz = cuff_z - ELBOW_Z
            ARM = Curve([(z + SH_Z, w * L + off, f * L + off, b * L + off, 0.0) for z, w, f, b in up] + [(z + ELBOW_Z, w * L + off, f * L + off, b * L + off, 0.0) for z, w, f, b in [
                (0.0, 0.0515, 0.0555, 0.0565), (-0.06, 0.052, 0.058, 0.056), (-0.14, 0.048, 0.053, 0.051),
                (cz + 0.035, 0.042, 0.047, 0.046), (cz + 0.006, 0.039, 0.044, 0.043), (cz, 0.034, 0.039, 0.038)]])
            form("arm", ARM, mat, UP_Z + ELBOW_ZS + [ELBOW_Z + z for z in (-0.10, -0.14, cz + 0.035, cz + 0.006, cz)], nseg=nseg, cx=cx, caps=(True, False), lip=(0, 0.012),
                 mat2=None if fm is mat else (fm, ELBOW_Z + 0.03),
                 wr=lambda a, z: pf(a, z) + wr_amt * ((0.0035 * math.sin(z * 95 + 2.2 * math.sin(a * 2 + s)) * bump(z, SH_Z - 0.20, 0.07)
                                                       + 0.002 * math.sin(a * 5 + z * 30) * bump(z, SH_Z - 0.03, 0.06)) if z > ELBOW_Z
                                                      else 0.003 * math.sin(z * 110 + 2.0 * math.sin(a * 2 - s)) * bump(z, ELBOW_Z - 0.06, 0.07)))
        if not hand:
            return
        hand_parts(s, glove or self.skin, self.hand_s, hand_tris)


def hand_parts(s, mat, H=1.0, tris=300):
    """A hand hanging from the wrist, palm to the thigh, thumb forward, loosely open: the palm,
    the index finger, the other three fingers and the thumb are separate pieces on their own
    bones (hwm.HumanSkeleton: hand_*, idx*_*, fng*_*, thumb_*), so the game can close it into a
    fist, point with it or open it flat. `tris` is the budget for the whole hand."""
    t = "l" if s > 0 else "r"
    cx = s * SH_X
    W = (cx, 0, WRIST_Z)
    K = hwm.HumanSkeleton

    def tf(c):
        return Vector((W[0] + s * c[0] * H, W[1] + c[1] * H, W[2] + c[2] * H))

    def palm(bm):
        E = lambda c, r: ell(bm, tf(c), tuple(v * H for v in r))
        E((0, 0, 0.012), (0.021, 0.030, 0.035))
        E((0.001, 0.0, -0.048), (0.0135, 0.041, 0.048))
        E((-0.008, -0.024, -0.036), (0.012, 0.017, 0.028))
        E((-0.006, 0.026, -0.042), (0.010, 0.012, 0.030))

    def finger(ly, L, r, curl):
        def f(bm):
            p = Vector((0.002, ly, K.KNUCKLE + 0.016))
            q = Vector((0.002, ly, K.KNUCKLE))
            capsule(bm, tf(p), tf(q), r * H * 1.02, r * H)
            p = q
            ang = 0.0
            lean = ly * 2.2 + 0.015
            for seg, (frac, bend) in enumerate(((0.46, 0.14), (0.30, 0.30), (0.24, 0.26))):
                ang += bend * curl
                d = Vector((-math.sin(ang), lean, -math.cos(ang))).normalized()
                q = p + d * L * frac
                capsule(bm, tf(p), tf(q), r * H * (1 - 0.06 * seg), r * H * (1 - 0.06 * (seg + 1)))
                p = q
        return f

    def thumb(bm):
        p = Vector(K.THUMB) + Vector((0.004, 0.006, 0.010))
        for d, L, r0, r1 in (((-0.30, -0.42, -0.86), 0.046, 0.0125, 0.0100), ((-0.34, -0.22, -0.91), 0.028, 0.0098, 0.0088), ((-0.40, -0.10, -0.91), 0.023, 0.0088, 0.0074)):
            q = p + Vector(d).normalized() * L
            capsule(bm, tf(p), tf(q), r0 * H, r1 * H)
            p = q
    k.set_part("hand_" + t, (cx, 0, PALM_Z))
    blob("palm_" + t, palm, mat, voxel=0.0016, smooth=2, tris=int(tris * 0.36))
    fingers = ((-0.0290, 0.074, 0.0083, 0.85), (-0.0100, 0.084, 0.0085, 1.0), (0.0090, 0.078, 0.0080, 1.15), (0.0265, 0.061, 0.0071, 1.3))
    for i, (ly, L, r, curl) in enumerate(fingers):
        k.set_part(("idx_" if i == 0 else "fng_") + t, tf((0.002, ly, K.KNUCKLE)))
        blob("finger%d_%s" % (i, t), finger(ly, L, r, curl), mat, voxel=0.0014, smooth=2, tris=int(tris * 0.13))
    k.set_part("thumb_" + t, tf(K.THUMB))
    blob("thumb_" + t, thumb, mat, voxel=0.0014, smooth=2, tris=int(tris * 0.14))
    k.set_part("fore_" + t, (cx, 0, ELBOW_Z))


def hand_open(bm, W, s, H=1.0):
    """Relaxed open hand hanging from wrist W, palm to the thigh, thumb forward."""
    def tf(c):
        return Vector((W[0] + s * c[0] * H, W[1] + c[1] * H, W[2] + c[2] * H))

    def E(c, r):
        ell(bm, tf(c), tuple(v * H for v in r))
    E((0, 0, 0.012), (0.021, 0.030, 0.035))
    E((0.001, 0.0, -0.048), (0.0135, 0.041, 0.048))
    E((-0.008, -0.024, -0.036), (0.012, 0.017, 0.028))
    E((-0.006, 0.026, -0.042), (0.010, 0.012, 0.030))
    for ly, L, r, curl in ((-0.0290, 0.074, 0.0083, 0.85), (-0.0100, 0.084, 0.0085, 1.0), (0.0090, 0.078, 0.0080, 1.15), (0.0265, 0.061, 0.0071, 1.3)):
        p = Vector((0.002, ly, -0.086))
        ang = 0.0
        lean = ly * 3.2 + 0.02
        for seg, (frac, bend) in enumerate(((0.46, 0.20), (0.30, 0.42), (0.24, 0.34))):
            ang += bend * curl
            d = Vector((-math.sin(ang), lean, -math.cos(ang))).normalized()
            q = p + d * L * frac
            capsule(bm, tf(p), tf(q), r * H * (1 - 0.06 * seg), r * H * (1 - 0.06 * (seg + 1)))
            p = q
    p = Vector((-0.006, -0.031, -0.024))
    for d, L, r0, r1 in (((-0.30, -0.42, -0.86), 0.034, 0.0120, 0.0100), ((-0.34, -0.22, -0.91), 0.028, 0.0098, 0.0088), ((-0.40, -0.10, -0.91), 0.023, 0.0088, 0.0074)):
        q = p + Vector(d).normalized() * L
        capsule(bm, tf(p), tf(q), r0 * H, r1 * H)
        p = q


def hand_fist(bm, Gp):
    """Right hand closed round a pistol grip that runs back from the palm centre Gp."""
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


# ------------------------------------------------------------------------------------------------
# previews of exported files (what the game will load)
# ------------------------------------------------------------------------------------------------
PARENT = {"head": "body", "thigh_l": "body", "thigh_r": "body", "upper_l": "body", "upper_r": "body", "shin_l": "thigh_l", "shin_r": "thigh_r",
          "fore_l": "upper_l", "fore_r": "upper_r", "hand_r": "fore_r"}
WALK = {"thigh_l": -0.45, "shin_l": 0.25, "thigh_r": 0.40, "shin_r": 0.75, "upper_l": 0.45, "fore_l": -0.35, "upper_r": -0.40, "fore_r": -0.5}


def read_hwm(path):
    """[(part, pivot (Blender space), verts (n, 8) in game space, tris)] from an HWM2 or HWM3 file."""
    return [(name, Vector((pv[0], -pv[2], pv[1])), v, t) for name, pv, v, t in hwm.read_hwm(path)]


def load_model(name, at=(0, 0, 0), pose=None, turn=0.0, scale=1.0):
    """Loads game/assets/<name>.{hwm,png} into the scene as parented objects (one per part) with
    the baked texture, optionally posed: pose = {part: rotation about x in radians}."""
    parts = read_hwm(os.path.join(hwm.GAME, name + ".hwm"))
    _, bones, skins = hwm.read_hwm(os.path.join(hwm.GAME, name + ".hwm"), skin=True)
    if bones:
        # a skinned model: deform it as the game does, into one object
        posed = []
        for (part, pv, v, t), skin in zip(parts, skins):
            if skin is not None:
                P, N = hwm.skinned(v, bones, skin, {b: hwm._rx(a) for b, a in (pose or {}).items()})
                v = v.copy()
                v[:, 0:3], v[:, 3:6] = P, N
            posed.append((part, Vector((0, 0, 0)), v, t))
        parts, pose = posed, None
    mat = bpy.data.materials.new(name + "_baked")
    mat.use_nodes = True
    t = mat.node_tree.nodes.new("ShaderNodeTexImage")
    t.image = bpy.data.images.load(os.path.join(hwm.GAME, name + ".png"), check_existing=False)
    bsdf = mat.node_tree.nodes["Principled BSDF"]
    mat.node_tree.links.new(t.outputs["Color"], bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value = 0.8
    root = bpy.data.objects.new(name, None)
    root.location = at
    root.rotation_euler = (0, 0, turn)
    root.scale = (scale, scale, scale)
    scene.collection.objects.link(root)
    obs, piv, tris = {}, {}, 0
    for part, pv, v, t in parts:
        me = bpy.data.meshes.new(name + "_" + part)
        co = np.stack([v[:, 0], -v[:, 2], v[:, 1]], axis=1)
        me.from_pydata(co.tolist(), [], t.tolist())
        uv = me.uv_layers.new(name="UVMap")
        li = np.zeros(len(me.loops), dtype=np.int32)
        me.loops.foreach_get("vertex_index", li)
        uvs = np.stack([v[li, 6], 1.0 - v[li, 7]], axis=1)
        uv.data.foreach_set("uv", uvs.reshape(-1))
        no = np.stack([v[:, 3], -v[:, 5], v[:, 4]], axis=1)
        for p in me.polygons:
            p.use_smooth = True
        try:
            me.set_sharp_from_angle(angle=math.radians(65))
        except Exception:
            pass
        me.materials.append(mat)
        ob = bpy.data.objects.new(name + "_" + part, me)
        scene.collection.objects.link(ob)
        obs[part], piv[part] = ob, pv
        tris += len(t)
    for part, ob in obs.items():
        par = PARENT.get(part)
        if par in obs:
            ob.parent = obs[par]
            ob.location = piv[part] - piv[par]
        else:
            ob.parent = root
            ob.location = piv[part]
        if pose and part in pose:
            ob.rotation_euler = (pose[part], 0, 0)
    return root, tris


def render_models(out_name, names, spacing=0.75, pose=None, res=(2400, 900), cam=None, turn=0.0, ground=(0.22, 0.22, 0.23), samples=32, scales=None, rows=1, row_gap=1.6):
    """One render of several exported models side by side: assets/out/<out_name>.png."""
    begin()
    n = len(names)
    per = int(math.ceil(n / rows))
    stats = {}
    for i, nm in enumerate(names):
        r, c = divmod(i, per)
        x = (c - (per - 1) / 2) * spacing
        _, tris = load_model(nm, at=(x, r * row_gap, 0), pose=pose if nm != "player" or pose is None else pose, turn=turn, scale=(scales or {}).get(nm, 1.0))
        stats[nm] = tris
    width = per * spacing
    if cam is None:
        th = 18.0 / 85.0 * (1.0 if res[0] >= res[1] else res[0] / res[1])
        tv = th * res[1] / res[0]
        dist = max((width / 2 + 0.15) / th, (1.05 + (rows - 1) * row_gap * 0.35) / tv)
        cam = ("lineup", (0.0, -dist, 1.25 + 0.3 * dist * (rows - 1) / 3), (0, (rows - 1) * row_gap / 2, 0.93), 85)
    path = k.previews(out_name, None, (cam,), res=res, ground=ground, samples=samples)[0]
    final = os.path.join(hwm.OUT, out_name + ".png")
    if os.path.exists(final):
        os.remove(final)
    os.rename(path, final)
    return {"png": final, "tris": stats}


def downsample(path, factor=2, kind="colour"):
    """Box-filters a baked PNG down by `factor` in place: baking large and shrinking gives clean
    edges on painted stripes, lettering and faces at the shipped size. `kind` "normal" keeps the
    normals unit length, "data" (and "normal") keeps the file linear."""
    img = bpy.data.images.load(path, check_existing=False)
    if kind != "colour":
        img.colorspace_settings.name = "Non-Color"
    w, h = img.size
    a = np.array(img.pixels[:], dtype=np.float32).reshape(h, w, 4)
    bpy.data.images.remove(img)
    a = a.reshape(h // factor, factor, w // factor, factor, 4).mean(axis=(1, 3))
    if kind == "normal":
        v = a[:, :, :3] * 2.0 - 1.0
        v /= np.maximum(np.linalg.norm(v, axis=2, keepdims=True), 1e-6)
        a[:, :, :3] = v * 0.5 + 0.5
    # an atlas with see-through texels (window glass, hwm.Kit.finish `alpha`) keeps its alpha
    keep = kind == "colour" and bool((a[:, :, 3] < 0.995).any())
    if not keep:
        a[:, :, 3] = 1.0
    hwm.write_png(path, a, alpha=keep)
    return w // factor


def downsample_all(r, factor, name, view=None, res=(900, 700), ground=(0.22, 0.22, 0.23)):
    """Shrinks everything `finish()` wrote (its result `r`) to the shipped size, then renders the
    maps comparison from the shipped files."""
    if factor > 1:
        downsample(r["png"], factor)
        if "normal" in r:
            downsample(r["normal"], factor, "normal")
            downsample(r["orm"], factor, "data")
    if "normal" in r:
        r["maps_preview"] = [hwm.maps_preview(name, view, res=res, ground=ground)]
    return r
