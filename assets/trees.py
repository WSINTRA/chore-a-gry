# Builds the countryside trees in Blender and exports them for the game.
#
#   CAG_SLOT=<slot> harness/remote.sh blender run assets/trees.py     (on the build machine)
#   node harness/blender.mjs run assets/trees.py                      (through a running bridge)
#
# Output (game/assets/): trees.png   2048x1024 atlas: top row leaf sprays (alpha), bottom row bark,
#                                    one column per species: oak, ash, thorn, pine
#                        trees_n.png the same layout: tangent-space normals (+Y up, linear data): the
#                                    tilt of every leaf in the sprays, the fissures of the bark
#                        trees_r.png the same layout: R 1 (no occlusion), G roughness, B metallic 0
#                                    (see assets/MAPS.md)
#                        trees.hwm   24 meshes in the game's simple mesh format: every tree at three
#                                    levels of detail, the same size and outline so they can be
#                                    cross-faded in place:
#                                      0..7   oak0 oak1 ash0 ash1 thorn0 thorn1 pine0 pine1   (LOD0,
#                                             the full crown: clumps of small cards round the twig
#                                             ends, an inner fill, trunk with root flare, boughs,
#                                             secondary branches and twigs)
#                                      8..15  <name>_l1   (LOD1: three large cards a clump, trunk and
#                                             boughs only; also all the WebGL client draws)
#                                      16..23 <name>_l2   (LOD2: a three-sided trunk and about a
#                                             dozen large cards that keep the outline)
# Preview (assets/out/): trees_preview.png          the eight LOD0 trees in a row
#                        trees_sprays.png           the four spray tiles as cut out by the alpha test
#                        trees_lods_<species>.png   LOD0 | LOD1 | LOD2 of one tree from eye height
#                        trees_under_<species>.png  the oak and the ash from beneath, looking up
#                        trees_at85.png             LOD0 next to LOD1 of each species at 85 m
#                        trees_at200.png            LOD1 next to LOD2 of each species at 200 m
#                        spray_<species>.png, spray_<species>_n.png   the raw spray renders
#
# A spray tile is a clump of many small leaves seen from outside (dense in the middle, ragged at
# the edge, transparent margins all round: the game also uses the thorn tile for hedge fringes).
# Leaf cards are written with both windings sharing their vertices, so both sides carry the same
# soft normal: a blend of "outwards from the middle of the crown", "outwards from the middle of
# the card's own clump" and "up", taken at each corner.
#
# Mesh format "HWM1": u32 mesh count, then per mesh: 16-byte name, u32 vertex count, u32 triangle
# count, vertices as 8 f32 (position xyz, normal xyz, uv) in game space (y up), u32 indices.
import bpy, bmesh, math, random, struct, os
from mathutils import Vector, Matrix, noise
import numpy as np
import sys, importlib
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from hwm import write_png      # only the PNG writer: trees have their own exporter

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "out")
GAME = os.path.join(HERE, "..", "game", "assets")
os.makedirs(OUT, exist_ok=True)
os.makedirs(GAME, exist_ok=True)
TILE = 512
ATLAS_W, ATLAS_H = 2048, 1024
Z = Vector((0, 0, 1))

SPECIES = [
    # name, leaf colours (dark, light; linear), leaf shape (length, width), bark colours, needle
    dict(name="oak", leaf=((0.045, 0.100, 0.025), (0.190, 0.310, 0.075)), shape=(0.090, 0.055), bark=((0.16, 0.13, 0.10), (0.30, 0.26, 0.21)), needle=False),
    dict(name="ash", leaf=((0.090, 0.170, 0.040), (0.280, 0.400, 0.110)), shape=(0.075, 0.026), bark=((0.25, 0.24, 0.21), (0.42, 0.41, 0.36)), needle=False),
    dict(name="thorn", leaf=((0.035, 0.090, 0.025), (0.140, 0.260, 0.065)), shape=(0.052, 0.042), bark=((0.13, 0.11, 0.09), (0.26, 0.22, 0.18)), needle=False),
    dict(name="pine", leaf=((0.035, 0.090, 0.052), (0.120, 0.225, 0.135)), shape=(0.085, 0.009), bark=((0.20, 0.12, 0.08), (0.40, 0.25, 0.16)), needle=True),
]

# outline of a leaf: half-width (0..1) at steps along the midrib
PROFILE = {
    "oak": [0.10, 0.50, 0.32, 0.78, 0.48, 1.00, 0.62, 0.80, 0.0],
    "ash": [0.10, 0.85, 1.00, 0.62, 0.0],
    "thorn": [0.12, 0.90, 0.50, 1.00, 0.48, 0.62, 0.0],
    "pine": [1.0, 0.7],
}


def reset():
    bpy.ops.wm.read_homefile(use_empty=True, use_factory_startup=True)
    s = bpy.context.scene
    s.render.engine = "CYCLES"
    s.cycles.samples = 24
    s.cycles.use_denoising = False
    s.render.film_transparent = True
    s.view_settings.view_transform = "Standard"
    return s


def emission_free_material(name, vertex_colors=True):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    bsdf = nt.nodes.get("Principled BSDF")
    if vertex_colors:
        attr = nt.nodes.new("ShaderNodeVertexColor")
        attr.layer_name = "Col"
        nt.links.new(attr.outputs["Color"], bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value = 0.7
    for key in ("Specular IOR Level", "Specular"):       # hardly any sheen: the sky would grey the leaves
        if key in bsdf.inputs:
            bsdf.inputs[key].default_value = 0.12
    return m


# ---------------------------------------------------------------------------------------------
# Leaf spray textures: real leaf geometry rendered straight on, with transparency
# ---------------------------------------------------------------------------------------------

def render_spray(sp, index):
    """A clump of leafy shoots seen from outside the tree (the camera looks down -z): a dome of
    shoots, the top ones pale and lit, the ones underneath darker, inside a lumpy outline that
    stays clear of the edge of the tile."""
    s = reset()
    rnd = random.Random(100 + index)
    name = sp["name"]
    me = bpy.data.meshes.new("spray")
    bm = bmesh.new()
    col = bm.loops.layers.color.new("Col")
    dark, light = Vector(sp["leaf"][0]), Vector(sp["leaf"][1])
    prof = PROFILE[name]
    LIMIT = 0.478                      # nothing may come nearer the edge of the tile than this
    Z_LO, Z_HI = -0.16, 0.16

    def shade(z, jitter=0.3):
        zn = min(max((z - Z_LO) / (Z_HI - Z_LO), 0.0), 1.0)
        f = min(max(zn * 0.95 - 0.12 + rnd.uniform(-jitter, jitter), 0.0), 1.0)
        c = dark.lerp(light, f) * (0.62 + 0.5 * zn)
        if not sp["needle"] and rnd.random() < 0.06:      # the odd yellowing leaf of late summer
            c = c.lerp(Vector((0.26, 0.26, 0.06)), 0.45)
        return c

    def leaf(pos, d, scale, c, roll=None):
        L, W = sp["shape"][0] * scale, sp["shape"][1] * 0.5 * scale
        d = d.normalized()
        side = d.cross(Z)
        if side.length < 1e-3:
            side = Vector((1, 0, 0))
        side.normalize()
        side = Matrix.Rotation(rnd.uniform(-0.7, 0.7) if roll is None else roll, 3, d) @ side
        upl = side.cross(d).normalized()
        fold = rnd.uniform(0.05, 0.4)
        droop = rnd.uniform(-0.05, 0.3)
        n = len(prof) - 1
        rows = []
        for k, w in enumerate(prof):
            t = k / n
            mid = pos + d * (L * t) - upl * (droop * L * t * t)
            rows.append((mid, mid + side * (W * w) + upl * (fold * W * w), mid - side * (W * w) + upl * (fold * W * w)))
        for row in rows:
            for p in row:
                if abs(p.x) > LIMIT or abs(p.y) > LIMIT:
                    return
        vs = [[bm.verts.new(p) for p in row] for row in rows]
        for k in range(n):
            for sgn in (1, 2):
                a, b2, c2, d2 = vs[k][0], vs[k][sgn], vs[k + 1][sgn], vs[k + 1][0]
                f = bm.faces.new([a, b2, c2, d2] if sgn == 1 else [a, d2, c2, b2])
                for lp in f.loops:
                    t = (lp.vert.co - pos).length / max(L, 1e-4)
                    e = 0.8 + 0.4 * t if sgn == 1 else 0.72 + 0.4 * t     # one half a touch darker: the midrib shows
                    lp[col] = (c.x * e, c.y * e, c.z * e, 1)

    def stick(p, q, r, c=(0.10, 0.075, 0.05)):
        d = (q - p)
        if d.length < 1e-4:
            return
        n = d.cross(Z)
        if n.length < 1e-4:
            return
        n = n.normalized() * r
        for v in (p, q):
            if abs(v.x) > LIMIT or abs(v.y) > LIMIT:
                return
        f = bm.faces.new([bm.verts.new(p - n), bm.verts.new(p + n), bm.verts.new(q + n), bm.verts.new(q - n)])
        for lp in f.loops:
            lp[col] = (c[0], c[1], c[2], 1)

    def shoot(tip, axis, zl):
        """One leafy shoot ending at tip, growing along axis."""
        axis = axis.normalized()
        base = tip - axis * rnd.uniform(0.07, 0.12)
        stick(base, tip, 0.004)
        if name == "pine":
            # a bottle-brush of needles round the last of the shoot, longest at the end
            for k in range(46):
                t = rnd.random() ** 0.7
                p = base.lerp(tip, t)
                a = rnd.uniform(0, math.tau)
                rad = Vector((math.cos(a), math.sin(a), rnd.uniform(-0.5, 0.7)))
                d = (axis * (0.35 + 0.9 * t) + rad).normalized()
                c = shade(p.z + d.z * 0.05, 0.22)
                leaf(p, d, rnd.uniform(0.75, 1.15), c * (0.8 + 0.35 * t))
        elif name == "ash":
            # pinnate leaves: pairs of leaflets along a stalk and one at the end
            for k in range(4):
                a = rnd.uniform(-1.9, 1.9)
                d = (Matrix.Rotation(a, 3, "Z") @ Vector((axis.x, axis.y, 0)).normalized() + Vector((0, 0, rnd.uniform(-0.25, 0.3)))).normalized()
                p0 = base.lerp(tip, rnd.uniform(0.5, 1.0))
                ln = rnd.uniform(0.15, 0.21)
                c = shade(p0.z + d.z * ln * 0.5)
                stick(p0, p0 + d * ln, 0.0025, (c.x * 0.8, c.y * 0.8, c.z * 0.6))
                sidev = d.cross(Z).normalized()
                for j in range(1, 5):
                    q = p0 + d * (ln * j / 4.6)
                    for sgn in (-1, 1):
                        leaf(q, (d * 0.75 + sidev * sgn).normalized(), rnd.uniform(0.85, 1.1) * (1.0 - 0.06 * j), c * rnd.uniform(0.9, 1.1), roll=rnd.uniform(-0.35, 0.35))
                leaf(p0 + d * ln * 0.95, d, 1.05, c, roll=rnd.uniform(-0.3, 0.3))
        else:
            count = 7 if name == "oak" else 9
            for k in range(count):
                t = rnd.uniform(0.35, 1.0)
                p = base.lerp(tip, t)
                a = rnd.uniform(-2.2, 2.2) * (1.0 if t < 0.9 else 0.6)
                flat = Vector((axis.x, axis.y, 0))
                if flat.length < 1e-3:
                    flat = Vector((1, 0, 0))
                d = (Matrix.Rotation(a, 3, "Z") @ flat.normalized() + Vector((0, 0, rnd.uniform(-0.35, 0.35)))).normalized()
                leaf(p, d, rnd.uniform(0.75, 1.2), shade(p.z + zl * 0.0))

    # the outline: a lumpy round, different for every species, well inside the tile
    reach = sp["shape"][0] * (1.0 if not sp["needle"] else 0.9)
    if name == "ash":
        reach = 0.19
    r_base = 0.285 if name == "ash" else 0.46 - reach * 0.6
    ph = [rnd.uniform(0, math.tau) for _ in range(4)]

    def outline(a):
        return r_base * (1.0 + 0.13 * math.sin(3 * a + ph[0]) + 0.09 * math.sin(5 * a + ph[1]) + 0.06 * math.sin(8 * a + ph[2]))

    n_shoot = {"oak": 105, "ash": 36, "thorn": 140, "pine": 84}[name]
    # a few woody twigs underneath, from the middle out into the lobes
    for k in range(6):
        a = k / 6 * math.tau + rnd.uniform(-0.3, 0.3)
        p = Vector((0, 0, Z_LO - 0.02))
        d = Vector((math.cos(a), math.sin(a), 0))
        ln = outline(a) * rnd.uniform(0.6, 0.85)
        for j in range(5):
            d = (d + Vector((rnd.uniform(-0.2, 0.2), rnd.uniform(-0.2, 0.2), 0))).normalized()
            q = p + d * (ln / 5)
            stick(p, q, 0.008 - 0.001 * j)
            p = q
    for k in range(n_shoot):
        # lower layers first and spread wide, upper ones heaped towards the middle
        layer = k / max(n_shoot - 1, 1)
        a = rnd.uniform(0, math.tau)
        r = outline(a) * math.sqrt(rnd.random()) * (1.0 - 0.22 * layer)
        if layer < 0.3:
            r = outline(a) * (0.55 + 0.45 * math.sqrt(rnd.random()))      # the ragged rim is made early, and low
        dome = 1.0 - (r / outline(a)) ** 2
        z = Z_LO + (Z_HI - Z_LO) * (0.15 + 0.5 * layer + 0.35 * dome * layer) + rnd.uniform(-0.03, 0.03)
        tip = Vector((r * math.cos(a), r * math.sin(a), z))
        out = Vector((math.cos(a), math.sin(a), 0))
        a2 = rnd.uniform(0, math.tau)
        axis = out * (0.4 + 0.8 * r / r_base) + Vector((math.cos(a2), math.sin(a2), 0)) * 0.6 + Vector((0, 0, 0.3))
        shoot(tip, axis, z)
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new("spray", me)
    s.collection.objects.link(ob)
    mat = emission_free_material("leaf")
    mat.node_tree.nodes["Principled BSDF"].inputs["Roughness"].default_value = 0.5
    me.materials.append(mat)

    cam = bpy.data.cameras.new("cam")
    cam.type = "ORTHO"
    cam.ortho_scale = 1.0
    co = bpy.data.objects.new("cam", cam)
    co.location = (0, 0, 3)
    s.collection.objects.link(co)
    s.camera = co
    sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    sun.data.energy = 4.2
    sun.data.angle = 0.35              # soft shadows: the game lights the cards again
    sun.rotation_euler = (0.45, 0.25, 0)
    s.collection.objects.link(sun)
    w = bpy.data.worlds.new("w")
    w.use_nodes = True
    w.node_tree.nodes["Background"].inputs["Color"].default_value = (1.0, 0.98, 0.94, 1)     # not sky blue: the game adds its own sky
    w.node_tree.nodes["Background"].inputs["Strength"].default_value = 2.2
    s.world = w
    s.render.resolution_x = s.render.resolution_y = TILE
    s.render.resolution_percentage = 100
    s.render.image_settings.file_format = "PNG"
    s.render.image_settings.color_mode = "RGBA"
    path = os.path.join(OUT, "spray_%s.png" % sp["name"])
    s.render.filepath = path
    bpy.ops.render.render(write_still=True)
    # the same view again with every leaf showing which way it faces: the spray's normal map
    # (the camera looks straight down z with y up, so world x, y, z are the card's tangent frame)
    nt = mat.node_tree
    geo = nt.nodes.new("ShaderNodeNewGeometry")
    ma = nt.nodes.new("ShaderNodeVectorMath")
    ma.operation = "MULTIPLY_ADD"
    nt.links.new(geo.outputs["Normal"], ma.inputs[0])
    ma.inputs[1].default_value = (0.5, 0.5, 0.5)
    ma.inputs[2].default_value = (0.5, 0.5, 0.5)
    em = nt.nodes.new("ShaderNodeEmission")
    nt.links.new(ma.outputs[0], em.inputs["Color"])
    nt.links.new(em.outputs[0], next(n for n in nt.nodes if n.type == "OUTPUT_MATERIAL").inputs["Surface"])
    s.view_settings.view_transform = "Raw"
    s.render.filepath = os.path.join(OUT, "spray_%s_n.png" % sp["name"])
    bpy.ops.render.render(write_still=True)
    s.view_settings.view_transform = "Standard"
    return path


def load_rgba(path, data=False):
    img = bpy.data.images.load(path)
    if data:
        img.colorspace_settings.name = "Non-Color"
    w, h = img.size
    a = np.array(img.pixels[:], dtype=np.float32).reshape(h, w, 4)
    bpy.data.images.remove(img)
    return a


def bark_tile(sp, index):
    rnd = np.random.default_rng(7 + index)
    y, x = np.mgrid[0:TILE, 0:TILE].astype(np.float32) / TILE
    v = np.zeros((TILE, TILE), np.float32)
    # vertical fissures: stretched noise, tileable horizontally
    for o, (fx, fy, amp) in enumerate([(7, 1.0, 0.55), (17, 2.0, 0.3), (43, 5.0, 0.15)]):
        ph = rnd.uniform(0, 6.28, 4)
        wave = np.sin(x * fx * 6.283 + ph[0] + 1.1 * np.sin(y * fy * 6.283 + ph[1]) + 0.6 * np.sin(y * fy * 3.0 * 6.283 + ph[2]))
        v += amp * (1.0 - np.abs(wave) ** 0.6)
    v = 1.0 - v
    v += rnd.normal(0, 0.06, v.shape).astype(np.float32)
    v = np.clip(v, 0, 1) ** 1.5
    d, l = np.array(sp["bark"][0], np.float32), np.array(sp["bark"][1], np.float32)
    rgb = d[None, None, :] + (l - d)[None, None, :] * v[:, :, None]
    if sp["name"] == "pine":
        # a Scots pine: grey-brown plates at the foot (v = 0), thin flaking orange bark up in the
        # crown (v = 1); the trunk's UVs climb the tile with height
        k = np.clip((y - 0.25) / 0.5, 0, 1)
        k = (k * k * (3 - 2 * k))[:, :, None]
        low = np.array((0.15, 0.115, 0.095), np.float32) + (np.array((0.33, 0.25, 0.20), np.float32) - np.array((0.15, 0.115, 0.095), np.float32)) * v[:, :, None]
        high = np.array((0.36, 0.17, 0.07), np.float32) + (np.array((0.62, 0.34, 0.16), np.float32) - np.array((0.36, 0.17, 0.07), np.float32)) * (v[:, :, None] ** 0.6)
        rgb = low * (1 - k) + high * k
    # relief: the pale ridges stand proud of the dark fissures (u wraps round the trunk)
    hgt = v.copy()
    for _ in range(3):      # the speckle in the colour is too fine to be relief
        hgt = (hgt + np.roll(hgt, 1, axis=1) + np.roll(hgt, -1, axis=1)) / 3.0
        hgt[1:-1] = (hgt[:-2] + hgt[1:-1] + hgt[2:]) / 3.0
    rough = np.clip(0.95 - 0.15 * hgt, 0, 1)
    hgt *= 9.0
    dx = (np.roll(hgt, -1, axis=1) - np.roll(hgt, 1, axis=1)) * 0.5
    dy = np.gradient(hgt, axis=0)
    n = np.stack([-dx, -dy, np.ones_like(dx)], axis=2)
    n /= np.linalg.norm(n, axis=2, keepdims=True)
    return np.concatenate([rgb, np.ones((TILE, TILE, 1), np.float32)], axis=2), n * 0.5 + 0.5, rough


# ---------------------------------------------------------------------------------------------
# Tree meshes
# ---------------------------------------------------------------------------------------------

class Builder:
    """Collects the vertices and triangles of one mesh."""

    def __init__(self, species):
        self.i = species
        self.verts = []   # (pos Vector, normal Vector, u, v)
        self.tris = []
        self.cards = []   # (centre, right, up, clump centre, clump radius)

    def uv_bark(self, u, v):
        return ((self.i + 0.02 + 0.96 * u) * TILE / ATLAS_W, (0.02 + 0.96 * v) * 0.5)

    def uv_leaf(self, u, v):
        # half a texel inside the tile, so a card's edge is never exactly on the leaf / bark line
        return ((self.i + 0.001 + 0.998 * u) * TILE / ATLAS_W, 0.5 + 0.5 * (0.001 + 0.998 * v))

    def tube(self, pts, radii, sides, vmap=None, lobes=None):
        """Tapered tube through pts. v mirrors every segment (or follows vmap(ring, point), 0..1)
        so it never leaves the tile. lobes: per ring (amplitude, count, phase) for a root flare."""
        base = len(self.verts)
        a = None
        for k, (p, r) in enumerate(zip(pts, radii)):
            d = (pts[min(k + 1, len(pts) - 1)] - pts[max(k - 1, 0)]).normalized()
            if a is None:
                a = d.orthogonal()
            a = a - d * a.dot(d)       # carried along the tube, so the rings never twist
            if a.length < 1e-4:
                a = d.orthogonal()
            a.normalize()
            b = d.cross(a).normalized()
            v01 = (k % 2) if vmap is None else min(max(vmap(k, p), 0.0), 1.0)
            for s in range(sides + 1):
                ang = s / sides * math.tau
                n = a * math.cos(ang) + b * math.sin(ang)
                rr = r
                if lobes is not None and lobes[k][0] > 0:
                    rr = r * (1.0 + lobes[k][0] * math.cos(lobes[k][1] * ang + lobes[k][2]))
                u, v = self.uv_bark(s / sides, v01)
                self.verts.append((p + n * rr, n, u, v))
        for k in range(len(pts) - 1):
            for s in range(sides):
                i0 = base + k * (sides + 1) + s
                i1 = i0 + 1
                j0 = i0 + sides + 1
                j1 = j0 + 1
                self.tris += [(i0, j0, j1), (i0, j1, i1)]

    def finish(self, crown, radii, blend, warp=0.0):
        """Turns the cards into quads. The normal at each corner blends "outwards from the middle
        of the crown" (as on the crown's ellipsoid), "outwards from the middle of the clump" and
        "up", so a crown shades as a volume made of rounded masses."""
        w_out, w_clump, w_up = blend
        self.card_tri0 = len(self.tris)
        for centre, right, up, cc, cr in self.cards:
            base = len(self.verts)
            # the quad is folded a little along its diagonal, so it is never wholly edge-on
            fold = right.cross(up).normalized() * (warp * min(right.length, up.length))
            for k, (su, sv) in enumerate([(-1, -1), (1, -1), (1, 1), (-1, 1)]):
                p = centre + right * su + up * sv + fold * (1 if k % 2 else -1)
                d = p - crown
                out = Vector((d.x / radii[0] ** 2, d.y / radii[1] ** 2, d.z / radii[2] ** 2))
                if out.length < 1e-6:
                    out = Vector((0, 0, 1))
                out.normalize()
                loc = (p - cc) / max(cr, 1e-3)
                if loc.length > 1.0:
                    loc.normalize()
                n = (out * w_out + loc * w_clump + Z * w_up).normalized()
                u, v = self.uv_leaf(0.5 + 0.5 * su, 0.5 + 0.5 * sv)
                self.verts.append((p, n, u, v))
            # both windings: the game culls back faces (and both share the one normal)
            self.tris += [(base, base + 1, base + 2), (base, base + 2, base + 3), (base + 2, base + 1, base), (base + 3, base + 2, base)]


def kmeans(points, k, iters=14):
    """Groups of indices; farthest-point start, so it is the same every run."""
    k = max(1, min(k, len(points)))
    cents = [points[0].copy()]
    while len(cents) < k:
        cents.append(max(points, key=lambda p: min((p - c).length_squared for c in cents)).copy())
    groups = []
    for _ in range(iters):
        groups = [[] for _ in cents]
        for i, p in enumerate(points):
            groups[min(range(len(cents)), key=lambda j: (p - cents[j]).length_squared)].append(i)
        for j, g in enumerate(groups):
            if g:
                cents[j] = sum((points[i] for i in g), Vector()) / len(g)
    return [g for g in groups if g]


def poly_at(pts, t):
    x = min(max(t, 0.0), 1.0) * (len(pts) - 1)
    i = min(int(x), len(pts) - 2)
    return pts[i].lerp(pts[i + 1], x - i)


def poly_nearest(pts, p, tmin, tmax=1.0):
    return min((tmin + (tmax - tmin) * k / 16 for k in range(17)), key=lambda t: (poly_at(pts, t) - p).length_squared)


def card_frame(g, roll, rnd=None):
    """right and up of a card whose plane has the normal g."""
    g = g.normalized()
    r = g.orthogonal().normalized()
    r = Matrix.Rotation(roll, 3, g) @ r
    return r, g.cross(r).normalized()


PARAMS = {
    # heights are the finished tree's (top of the highest card); everything else is a fraction of
    # the height unless it says metres.  tris: the budget of each level of detail.
    "oak": dict(height=7.5, grow=0.11, radius=0.40, cz=0.60, rx=0.55, rzu=0.36, rzd=0.17, zmin=-0.55, lump=0.24,
                clumps=46, clump_r=0.105, boughs=6, pull=0.14, fork=0.27, leader=0.2, bend=(0.65, 0.3), reach=0.7,
                gnarl=0.07, bough_r=0.60, sec=True, per_sec=3, twig_r=0.034, card=(0.40, 0.66), mix=(0.36, 0.14),
                fill=44, fill_size=0.78, flat=(0.7, 1.0), tris=(3500, 900, 120), sides=(9, 6, 3), bough_sides=(5, 4),
                l2_k=6, mid=2, blend=(0.55, 0.38, 0.42)),
    "ash": dict(height=10.0, grow=0.13, radius=0.29, cz=0.60, rx=0.25, rzu=0.38, rzd=0.30, zmin=-0.8, lump=0.22,
                clumps=36, clump_r=0.068, boughs=5, pull=0.26, fork=0.30, leader=0.65, bend=(0.3, 0.6), reach=0.72,
                gnarl=0.04, bough_r=0.55, sec=True, per_sec=3, twig_r=0.03, card=(0.38, 0.62), mix=(0.36, 0.12),
                fill=14, fill_size=0.7, flat=(0.75, 1.0), tris=(3100, 880, 120), sides=(9, 6, 3), bough_sides=(5, 4),
                l2_k=6, mid=3, blend=(0.50, 0.42, 0.42)),
    "thorn": dict(height=3.5, grow=0.12, radius=0.15, cz=0.60, rx=0.45, rzu=0.36, rzd=0.24, zmin=-0.7, lump=0.16,
                  clumps=22, clump_r=0.135, boughs=4, pull=0.05, fork=0.24, leader=0.3, bend=(0.5, 0.5), reach=0.7,
                  gnarl=0.10, bough_r=0.62, sec=False, per_sec=3, twig_r=0.02, card=(0.27, 0.42), mix=(0.36, 0.14),
                  fill=26, fill_size=0.5, flat=(0.75, 1.0), tris=(1500, 600, 100), sides=(8, 5, 3), bough_sides=(5, 4),
                  l2_k=4, mid=1, blend=(0.60, 0.32, 0.42)),
    "pine": dict(height=11.6, grow=0.17, radius=0.27, cz=0.79, rx=0.27, rzu=0.165, rzd=0.14, zmin=-0.85, lump=0.42,
                 clumps=30, clump_r=0.072, boughs=6, pull=0.3, fork=0.56, leader=0.45, bend=(0.7, 0.1), reach=0.72,
                 gnarl=0.05, bough_r=0.55, sec=True, per_sec=3, twig_r=0.035, card=(0.42, 0.68), mix=(0.27, 0.26),
                 fill=12, fill_size=0.75, flat=(1.0, 0.5), tris=(3000, 850, 120), sides=(8, 6, 4), bough_sides=(5, 4),
                 l2_k=5, mid=4, blend=(0.42, 0.45, 0.48)),
}


class Tree:
    """The skeleton of one tree (trunk, boughs, secondary branches, twigs, the clumps of foliage
    at the twig ends, the fill inside), from which each level of detail is cut."""

    def __init__(self, i, variant):
        self.i, self.variant = i, variant
        self.sp = SPECIES[i]
        self.P = P = PARAMS[self.sp["name"]]
        self.seed = 1000 + i * 10 + variant
        rnd = self.rnd = random.Random(self.seed)
        self.H = H = P["height"] * (1.0 + P["grow"] * variant)
        self.centre = centre = Vector((rnd.uniform(-1, 1) * 0.025 * H, rnd.uniform(-1, 1) * 0.025 * H, P["cz"] * H))
        self.rx, self.ry = P["rx"] * H * rnd.uniform(0.93, 1.07), P["rx"] * H * rnd.uniform(0.93, 1.07)
        self.rzu, self.rzd = P["rzu"] * H, P["rzd"] * H
        seedv = Vector((variant * 7.3 + i * 3.1, 1.7 + i, 0.4))

        def env(d, frac):
            lump = 1.0 + P["lump"] * noise.noise(d * 1.7 + seedv) * 1.6
            return centre + Vector((d.x * self.rx, d.y * self.ry, d.z * (self.rzu if d.z > 0 else self.rzd))) * (lump * frac)
        self.env = env

        # where the foliage is: clumps on the outside of the crown
        n = P["clumps"]
        targets = []
        for k in range(n):
            z = 1.0 - (k + 0.5) / n * (1.0 - P["zmin"])
            a = k * 2.39996 + rnd.uniform(-0.25, 0.25)
            h = math.sqrt(max(1.0 - z * z, 0.0))
            d = (Vector((h * math.cos(a), h * math.sin(a), z)) + Vector((rnd.uniform(-1, 1), rnd.uniform(-1, 1), rnd.uniform(-1, 1))) * 0.12).normalized()
            targets.append(env(d, rnd.uniform(0.8, 0.98)))
        groups = kmeans(targets, P["boughs"])
        for g in groups:       # each bough's foliage draws together a little: masses, with gaps between
            c = sum((targets[j] for j in g), Vector()) / len(g)
            for j in g:
                targets[j] = targets[j].lerp(c, P["pull"])
        self.clumps = [(t, P["clump_r"] * H * rnd.uniform(0.85, 1.15)) for t in targets]

        # trunk
        r0 = P["radius"] * (1.0 + 0.5 * P["grow"] * variant)
        fork = P["fork"] * H
        top = centre.z + P["leader"] * self.rzu
        lean = Vector((rnd.uniform(-1, 1), rnd.uniform(-1, 1), 0)) * 0.02 * H
        wig = [rnd.uniform(0, math.tau) for _ in range(2)]
        zs = [-0.3, 0.0, 0.5 * r0, 1.4 * r0, 3.2 * r0]
        zs += [zs[-1] + (fork - zs[-1]) * (k + 1) / (P["mid"] + 1) for k in range(P["mid"] + 1)]
        self.fork_ring = len(zs) - 1
        zs += [fork + (top - fork) * t for t in (0.35, 0.7, 1.0)]

        def axis(z):
            t = max(z, 0.0) / H
            p = lean * t * 2.0 + Vector((math.sin(t * 5.0 + wig[0]), math.sin(t * 4.0 + wig[1]), 0)) * (0.012 * H * min(t * 4, 1.0))
            k = min(max((z - fork) / max(top - fork, 1e-3), 0.0), 1.0)
            end = Vector((centre.x, centre.y, 0)) * 0.6
            return Vector((p.x + (end.x - p.x) * k * k, p.y + (end.y - p.y) * k * k, z))

        def trunk_r(z):
            if z <= fork:
                return r0 * (1.0 - 0.26 * max(z, 0.0) / fork) * (1.0 + 0.85 * math.exp(-max(z, -0.1) / (0.95 * r0)))
            k = (z - fork) / max(top - fork, 1e-3)
            return r0 * 0.74 * (0.85 - 0.6 * k)
        self.trunk_r = trunk_r
        lobe_n, lobe_ph = rnd.choice([4, 5]), rnd.uniform(0, math.tau)
        self.trunk = ([axis(z) for z in zs], [trunk_r(z) for z in zs],
                      [(0.2 * math.exp(-max(z, 0.0) / (1.3 * r0)), lobe_n, lobe_ph) for z in zs])
        if self.sp["needle"]:
            # grey plates at the foot, orange in the upper half
            def climb(z):
                k = min(max((z - 0.06 * H) / (0.5 * H), 0.0), 1.0)
                return 0.78 * k * k * (3 - 2 * k)
            self.vmap_trunk = lambda k, p: climb(p.z) + 0.22 * (k % 2)
            self.vmap_branch = lambda k, p: 0.78 + 0.22 * (k % 2)
        else:
            self.vmap_trunk = self.vmap_branch = None

        # boughs: one to each mass of foliage, the lowest leaving the trunk at the fork
        self.boughs, self.seconds, self.twigs = [], [], []
        groups.sort(key=lambda g: sum(targets[j].z for j in g) / len(g))
        K = len(groups)
        for rank, g in enumerate(groups):
            cen = sum((targets[j] for j in g), Vector()) / len(g)
            za = fork + (top - fork) * 0.85 * (rank / max(K - 1, 1)) ** 1.2
            p0 = axis(za)
            e = p0.lerp(cen, P["reach"])
            hv = e - p0
            c = p0 + Vector((hv.x * P["bend"][0], hv.y * P["bend"][0], hv.z * P["bend"][1]))
            nseg = 4
            pts = []
            for k in range(nseg + 1):
                t = k / nseg
                p = p0 * (1 - t) ** 2 + c * (2 * t * (1 - t)) + e * t * t
                if 0 < k < nseg:
                    p += Vector((rnd.uniform(-1, 1), rnd.uniform(-1, 1), rnd.uniform(-0.6, 0.6))) * P["gnarl"] * hv.length
                pts.append(p)
            rb = max(trunk_r(za) * P["bough_r"], P["twig_r"] * 2.2)
            radii = [rb * (1.0 - 0.6 * k / nseg) for k in range(nseg + 1)]
            self.boughs.append((pts, radii))
            if P["sec"]:
                sub = kmeans([targets[j] for j in g], math.ceil(len(g) / P["per_sec"]))
                for sg in sub:
                    ids = [g[j] for j in sg]
                    sc = sum((targets[j] for j in ids), Vector()) / len(ids)
                    t0 = poly_nearest(pts, sc, 0.3)
                    q = poly_at(pts, t0)
                    end = q.lerp(sc, 0.72)
                    mid = q.lerp(end, 0.5) + Vector((rnd.uniform(-1, 1), rnd.uniform(-1, 1), rnd.uniform(0.0, 1.2))) * P["gnarl"] * (end - q).length
                    rs = max(rb * (1.0 - 0.6 * t0) * 0.62, P["twig_r"] * 1.5)
                    spts = [q, mid, end]
                    self.seconds.append((spts, [rs, rs * 0.75, rs * 0.5]))
                    for j in ids:
                        st = poly_at(spts, rnd.uniform(0.55, 1.0))
                        self.twigs.append(([st, st.lerp(targets[j], 0.88)], [P["twig_r"], P["twig_r"] * 0.45]))
            else:
                for j in g:
                    st = poly_at(pts, poly_nearest(pts, targets[j], 0.25))
                    en = st.lerp(targets[j], 0.88)
                    mid = st.lerp(en, 0.5) + Vector((rnd.uniform(-1, 1), rnd.uniform(-1, 1), rnd.uniform(0, 1))) * P["gnarl"] * (en - st).length
                    self.twigs.append(([st, mid, en], [P["twig_r"] * 1.6, P["twig_r"], P["twig_r"] * 0.5]))
        # a Scots pine keeps a dead snag or two below its crown
        self.snags = []
        if self.sp["needle"]:
            for k in range(2):
                z = H * rnd.uniform(0.36, 0.52)
                a = rnd.uniform(0, math.tau)
                d = Vector((math.cos(a), math.sin(a), rnd.uniform(0.0, 0.35)))
                ln = rnd.uniform(0.5, 1.0)
                self.snags.append(([axis(z), axis(z) + d * ln * 0.6, axis(z) + d * ln + Vector((0, 0, 0.08))], [0.05, 0.035, 0.012]))

        # foliage inside the crown, so the sky does not show through its heart
        self.fill = []
        for k in range(P["fill"]):
            z = rnd.uniform(max(P["zmin"], -0.5), 0.95)
            a = rnd.uniform(0, math.tau)
            h = math.sqrt(1.0 - z * z)
            self.fill.append(env(Vector((h * math.cos(a), h * math.sin(a), z)), rnd.uniform(0.25, 0.62)))

    def lod(self, level):
        P = self.P
        rnd = random.Random(self.seed * 7 + level)
        b = Builder(self.i)
        tp, tr, tl = self.trunk
        fr = self.fork_ring
        if level == 0:
            b.tube(tp, tr, P["sides"][0], self.vmap_trunk, tl)
            for pts, radii in self.boughs:
                b.tube(pts, radii, P["bough_sides"][0], self.vmap_branch)
            for pts, radii in self.seconds:
                b.tube(pts, radii, 4, self.vmap_branch)
            for pts, radii in self.twigs + self.snags:
                b.tube(pts, radii, 3, self.vmap_branch)
        elif level == 1:
            keep = sorted(set([0, 1, 3, fr, len(tp) - 2, len(tp) - 1] + list(range(4, fr, 2))))
            b.tube([tp[k] for k in keep], [tr[k] for k in keep], P["sides"][1], self.vmap_trunk)
            for pts, radii in self.boughs:
                b.tube(pts[::2], radii[::2], P["bough_sides"][1], self.vmap_branch)
        else:
            keep = [0, 3, fr, len(tp) - 1] if self.sp["needle"] else [0, fr, len(tp) - 1]
            b.tube([tp[k] for k in keep], [tr[k] * (1.15 if k else 0.8) for k in keep], P["sides"][2], self.vmap_trunk)

        centre = self.centre
        smin, smax = P["card"]
        smean = 0.5 * (smin + smax)
        w_out, w_flat = P["mix"]
        budget = (P["tris"][level] - len(b.tris)) // 4       # cards this level can afford

        def scatter(c, o, rc, size, cc, cr):
            off = Vector((rnd.uniform(-1, 1), rnd.uniform(-1, 1), rnd.uniform(-1, 1)))
            while off.length > 1.0:
                off = Vector((rnd.uniform(-1, 1), rnd.uniform(-1, 1), rnd.uniform(-1, 1)))
            off -= o * off.dot(o) * (1.0 - P["flat"][0])
            off.z *= P["flat"][1]
            r = rnd.random()
            rv = Vector((rnd.uniform(-1, 1), rnd.uniform(-1, 1), rnd.uniform(-1, 1)))
            rest = 1.0 - w_out - w_flat
            if r < w_out:
                g = o + rv * 0.45                                 # facing out of the crown, tilted
            elif r < w_out + w_flat:
                g = Z * 0.85 + o * 0.6 + rv * 0.4                      # a shelf of leaves, tipped outwards
            elif r < w_out + w_flat + rest * 0.6:
                t = Z.cross(o)                                    # upright along a radius: what fills the
                if t.length < 0.2:                                # outline where the others are edge-on
                    t = Vector((1, 0, 0))
                g = t.normalized() + rv * 0.45
            else:
                a = rnd.uniform(0, math.tau)
                g = Vector((math.cos(a), math.sin(a), rnd.uniform(-0.35, 0.35)))   # upright, any way round
            right, up = card_frame(g, rnd.uniform(0, math.tau))
            b.cards.append((c + off * rc, right * size, up * size, cc, cr))

        def outward(c):
            o = c - centre
            return o.normalized() if o.length > 1e-3 else Vector((0, 0, 1))

        if level == 0:
            nfill = len(self.fill)
            per = (budget - nfill) / len(self.clumps)
            for k, (c, rc) in enumerate(self.clumps):
                for _ in range(int(per * (k + 1)) - int(per * k)):
                    scatter(c, outward(c), rc, rnd.uniform(smin, smax), c, rc + smean)
            for c in self.fill:
                scatter(c, outward(c), P["fill_size"] * 0.5, P["fill_size"] * rnd.uniform(0.85, 1.15), c, P["fill_size"] * 2)
        elif level == 1:
            fill = self.fill[::4]
            per = min(3.0, (budget - len(fill)) / len(self.clumps))
            for k, (c, rc) in enumerate(self.clumps):
                o = outward(c)
                t = Z.cross(o)
                if t.length < 0.3:
                    t = Vector((math.cos(k), math.sin(k), 0))
                t.normalize()
                wv = o.cross(t).normalized()
                size = 0.72 * rc + 0.8 * smean
                for g in [t, o, wv][:int(per * (k + 1)) - int(per * k)]:
                    g = g + Vector((rnd.uniform(-1, 1), rnd.uniform(-1, 1), rnd.uniform(-1, 1))) * 0.22
                    right, up = card_frame(g, rnd.uniform(0, math.tau))
                    s = size * rnd.uniform(0.92, 1.1)
                    b.cards.append((c + o * rnd.uniform(-0.15, 0.1) * rc, right * s, up * s, c, rc + smean))
            for c in fill:
                scatter(c, outward(c), 0.2, P["fill_size"] * 1.7, c, P["fill_size"] * 3)
        else:
            pts = [c for c, rc in self.clumps]
            rc = sum(r for c, r in self.clumps) / len(self.clumps)
            pad = 0.7 * rc + 0.6 * smean
            for g in kmeans(pts, P["l2_k"]):
                cg = sum((pts[j] for j in g), Vector()) / len(g)
                o = Vector((cg.x - centre.x, cg.y - centre.y, 0))
                if o.length < 0.05:
                    o = Vector((1, 0, 0))
                o.normalize()
                t = Z.cross(o).normalized()
                ho = max(abs((pts[j] - cg).dot(o)) for j in g) + pad
                ht = max(abs((pts[j] - cg).dot(t)) for j in g) + pad
                hz = max(abs((pts[j] - cg).z) for j in g) + pad
                tilt = Z * rnd.uniform(-0.12, 0.12)
                b.cards.append((cg, t * ht, (Z + o * rnd.uniform(-0.15, 0.15)).normalized() * hz, cg, max(ho, ht, hz)))     # faces outwards
                b.cards.append((cg, (o + tilt).normalized() * ho, (Z + t * rnd.uniform(-0.15, 0.15)).normalized() * hz, cg, max(ho, ht, hz)))   # edge on to that
            # two crossed through the middle to close the gaps between those, and one lying across
            # it, for looking down on the tree or up into it
            mid = centre + Z * 0.5 * (self.rzu - self.rzd)
            hz = 0.5 * (self.rzu + self.rzd) * 1.05
            a = rnd.uniform(0, math.pi)
            for k in range(2):
                d = Vector((math.cos(a + k * math.pi / 2), math.sin(a + k * math.pi / 2), 0))
                b.cards.append((mid, d * (self.rx + self.ry) * 0.45, Z * hz, mid, self.rx))
            b.cards.append((centre + Z * 0.15 * self.rzu, Vector((self.rx * 0.95, 0, 0.1 * self.rx)), Vector((0, self.ry * 0.95, -0.08 * self.ry)), centre, self.rx))
        b.finish(centre, (self.rx, self.ry, self.rzu), P["blend"], 0.1 if level == 2 else 0.26)
        return b


def build_tree(i, variant):
    """The three levels of detail of one tree, scaled together so the full one stands exactly as
    high as the species should."""
    t = Tree(i, variant)
    lods = [t.lod(k) for k in range(3)]
    s = t.H / max(v[0].z for v in lods[0].verts)
    for b in lods:
        b.verts = [(Vector((p.x * s, p.y * s, p.z * s if p.z > 0 else p.z)), n, u, v) for (p, n, u, v) in b.verts]
    return "%s%d" % (t.sp["name"], variant), lods


def to_object(name, b, scene, offset):
    me = bpy.data.meshes.new(name)
    # one winding of each card is enough here: Cycles shows both sides of a face
    tris = b.tris[:b.card_tri0] + [t for k, t in enumerate(b.tris[b.card_tri0:]) if k % 4 < 2]
    me.from_pydata([v[0] for v in b.verts], [], tris)
    uv = me.uv_layers.new(name="UVMap")
    for poly in me.polygons:
        for li in poly.loop_indices:
            v = b.verts[me.loops[li].vertex_index]
            uv.data[li].uv = (v[2], v[3])
    me.normals_split_custom_set_from_vertices([v[1] for v in b.verts])
    ob = bpy.data.objects.new(name, me)
    ob.location = offset
    scene.collection.objects.link(ob)
    return ob


def export(meshes):
    path = os.path.join(GAME, "trees.hwm")
    with open(path, "wb") as f:
        f.write(b"HWM1")
        f.write(struct.pack("<I", len(meshes)))
        for name, b in meshes:
            f.write(name.encode("ascii")[:16].ljust(16, b"\0"))
            f.write(struct.pack("<II", len(b.verts), len(b.tris)))
            for (p, n, u, v) in b.verts:
                # Blender (x, y, z up) -> game (x, y up, z): a rotation, so winding is preserved.
                # v is flipped: image row 0 is the top in the game's textures.
                f.write(struct.pack("<8f", p.x, p.z, -p.y, n.x, n.z, -n.y, u, 1.0 - v))
            for t in b.tris:
                f.write(struct.pack("<3I", *t))
    return path


def preview_material(img, extra):
    """Shades as the game does: the cut-out at 0.5, back faces culled, and light counted by the
    soft normal alone whichever side of the card it falls on (diffuse + translucent)."""
    mat = bpy.data.materials.new("trees")
    mat.use_nodes = True
    nt = mat.node_tree
    for n in list(nt.nodes):
        if n.type != "OUTPUT_MATERIAL":
            nt.nodes.remove(n)
    out = next(n for n in nt.nodes if n.type == "OUTPUT_MATERIAL")
    tex = nt.nodes.new("ShaderNodeTexImage")
    tex.image = img
    tn = nt.nodes.new("ShaderNodeTexImage")
    tn.image = extra["_n"]
    nm = nt.nodes.new("ShaderNodeNormalMap")
    nm.uv_map = "UVMap"
    nt.links.new(tn.outputs["Color"], nm.inputs["Color"])
    geo = nt.nodes.new("ShaderNodeNewGeometry")
    sign = nt.nodes.new("ShaderNodeMath")           # Cycles turns the normal round on a back face: turn it back
    sign.operation = "MULTIPLY_ADD"
    nt.links.new(geo.outputs["Backfacing"], sign.inputs[0])
    sign.inputs[1].default_value = -2.0
    sign.inputs[2].default_value = 1.0
    pos = nt.nodes.new("ShaderNodeVectorMath")
    pos.operation = "SCALE"
    nt.links.new(nm.outputs[0], pos.inputs[0])
    nt.links.new(sign.outputs[0], pos.inputs["Scale"])
    neg = nt.nodes.new("ShaderNodeVectorMath")
    neg.operation = "SCALE"
    neg.inputs["Scale"].default_value = -1.0
    nt.links.new(pos.outputs[0], neg.inputs[0])
    dif = nt.nodes.new("ShaderNodeBsdfDiffuse")
    nt.links.new(tex.outputs["Color"], dif.inputs["Color"])
    nt.links.new(pos.outputs[0], dif.inputs["Normal"])
    trl = nt.nodes.new("ShaderNodeBsdfTranslucent")
    nt.links.new(tex.outputs["Color"], trl.inputs["Color"])
    nt.links.new(neg.outputs[0], trl.inputs["Normal"])
    add = nt.nodes.new("ShaderNodeAddShader")
    nt.links.new(dif.outputs[0], add.inputs[0])
    nt.links.new(trl.outputs[0], add.inputs[1])
    cut = nt.nodes.new("ShaderNodeMath")
    cut.operation = "GREATER_THAN"
    cut.inputs[1].default_value = 0.5
    nt.links.new(tex.outputs["Alpha"], cut.inputs[0])
    clear = nt.nodes.new("ShaderNodeBsdfTransparent")
    mix = nt.nodes.new("ShaderNodeMixShader")
    nt.links.new(cut.outputs[0], mix.inputs[0])
    nt.links.new(clear.outputs[0], mix.inputs[1])
    nt.links.new(add.outputs[0], mix.inputs[2])
    nt.links.new(mix.outputs[0], out.inputs["Surface"])
    return mat


def main():
    sprays = [render_spray(sp, i) for i, sp in enumerate(SPECIES)]
    atlas = np.zeros((ATLAS_H, ATLAS_W, 4), np.float32)
    nrm = np.ones((ATLAS_H, ATLAS_W, 4), np.float32)
    orm = np.ones((ATLAS_H, ATLAS_W, 4), np.float32)
    orm[:, :, 2] = 0.0
    cover = {}
    sheet = np.zeros((TILE, ATLAS_W, 3), np.float32)
    for i, sp in enumerate(SPECIES):
        a = load_rgba(sprays[i])
        # un-premultiply and bleed colour into the transparent texels so mip-mapping has no dark halo
        alpha = a[:, :, 3:4]
        rgb = np.where(alpha > 0.02, a[:, :, :3] / np.maximum(alpha, 1e-3), 0)
        mean = (rgb * (alpha > 0.5)).sum(axis=(0, 1)) / max((alpha > 0.5).sum(), 1)
        rgb = np.where(alpha > 0.3, rgb, mean[None, None, :])
        atlas[TILE:, i * TILE:(i + 1) * TILE, :3] = rgb
        atlas[TILE:, i * TILE:(i + 1) * TILE, 3:] = (alpha > 0.35).astype(np.float32)
        solid = alpha[:, :, 0] > 0.35
        yy, xx = np.mgrid[0:TILE, 0:TILE]
        mid = ((xx - TILE / 2) ** 2 + (yy - TILE / 2) ** 2) < (TILE * 0.3) ** 2
        edge = min(int(np.argmax(solid.any(axis=1))), int(np.argmax(solid.any(axis=1)[::-1])),
                   int(np.argmax(solid.any(axis=0))), int(np.argmax(solid.any(axis=0)[::-1])))
        cover[sp["name"]] = dict(tile=round(float(solid.mean()), 3), middle=round(float(solid[mid].mean()), 3), margin_px=edge,
                                 mean_srgb=[round(float(c), 3) for c in mean])
        sheet[:, i * TILE:(i + 1) * TILE] = np.where(solid[:, :, None], np.clip(rgb, 0, 1), np.array([0.62, 0.74, 0.9], np.float32))
        bark, bark_n, bark_r = bark_tile(sp, i)
        atlas[:TILE, i * TILE:(i + 1) * TILE] = bark
        nrm[:TILE, i * TILE:(i + 1) * TILE, :3] = bark_n
        orm[:TILE, i * TILE:(i + 1) * TILE, 1] = bark_r
        # leaves: their own facing, softened towards the card's (it is a spray, not a mirror)
        ln = load_rgba(sprays[i].replace(".png", "_n.png"), data=True)
        lv = ln[:, :, :3] * 2.0 - 1.0
        lv[:, :, 2] = np.maximum(lv[:, :, 2], 0.0) + 0.6
        lv /= np.maximum(np.linalg.norm(lv, axis=2, keepdims=True), 1e-6)
        nrm[TILE:, i * TILE:(i + 1) * TILE, :3] = np.where(solid[:, :, None], lv * 0.5 + 0.5, np.array([0.5, 0.5, 1.0], np.float32))
        orm[TILE:, i * TILE:(i + 1) * TILE, 1] = 0.6 if sp["needle"] else 0.45       # waxy leaves, duller needles
    write_png(os.path.join(OUT, "trees_sprays.png"), sheet)
    reset()
    img = bpy.data.images.new("trees", ATLAS_W, ATLAS_H, alpha=True)
    img.pixels = atlas.reshape(-1)
    img.filepath_raw = os.path.join(GAME, "trees.png")
    img.file_format = "PNG"
    img.save()
    extra = {}
    for suffix, arr in (("_n", nrm), ("_r", orm)):
        im = bpy.data.images.new("trees" + suffix, ATLAS_W, ATLAS_H, alpha=False)
        im.colorspace_settings.name = "Non-Color"
        im.pixels = arr.reshape(-1)
        im.filepath_raw = os.path.join(GAME, "trees%s.png" % suffix)
        write_png(im.filepath_raw, arr)
        extra[suffix] = im

    # meshes: the eight full trees, then their LOD1s, then their LOD2s
    trees, stats = [], {}
    for i in range(len(SPECIES)):
        for variant in range(2):
            trees.append(build_tree(i, variant))
    meshes = []
    for level, suffix in enumerate(("", "_l1", "_l2")):
        for name, lods in trees:
            b = lods[level]
            meshes.append((name + suffix, b))
            zs = [v[0].z for v in b.verts]
            xs = [abs(v[0].x) for v in b.verts] + [abs(v[0].y) for v in b.verts]
            stats[name + suffix] = "%d verts, %d tris, %d cards, height %.2f, foot %.2f, reach %.2f" % (
                len(b.verts), len(b.tris), len(b.cards), max(zs), min(zs), max(xs))
    path = export(meshes)

    # previews, shaded with the atlas and the maps as the game will
    s = bpy.context.scene
    s.render.film_transparent = False
    s.cycles.samples = 32
    s.cycles.transparent_max_bounces = 96
    s.cycles.max_bounces = 3
    mat = preview_material(img, extra)
    gme = bpy.data.meshes.new("ground")
    gme.from_pydata([(-900, -900, 0), (900, -900, 0), (900, 900, 0), (-900, 900, 0)], [], [(0, 1, 2, 3)])
    ground = bpy.data.objects.new("ground", gme)
    s.collection.objects.link(ground)
    gm = bpy.data.materials.new("ground")
    gm.use_nodes = True
    gm.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (0.12, 0.2, 0.06, 1)
    ground.data.materials.append(gm)
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    cam.data.clip_end = 2000
    s.collection.objects.link(cam)
    s.camera = cam
    sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    sun.data.energy = 4.0
    sun.rotation_euler = (0.9, 0.2, 0.3)
    s.collection.objects.link(sun)
    w = bpy.data.worlds.new("w")
    w.use_nodes = True
    w.node_tree.nodes["Background"].inputs["Color"].default_value = (0.55, 0.7, 0.95, 1)
    w.node_tree.nodes["Background"].inputs["Strength"].default_value = 1.0
    s.world = w
    previews = []

    def shot(file, placed, eye, look, lens, res):
        obs = []
        for (b, where) in placed:
            ob = to_object("t", b, s, Vector(where))
            ob.data.materials.append(mat)
            obs.append(ob)
        cam.location = eye
        cam.rotation_euler = (Vector(look) - Vector(eye)).to_track_quat("-Z", "Y").to_euler()
        cam.data.lens = lens
        s.render.resolution_x, s.render.resolution_y = res
        s.render.filepath = os.path.join(OUT, file)
        bpy.ops.render.render(write_still=True)
        previews.append(s.render.filepath)
        for ob in obs:
            me = ob.data
            bpy.data.objects.remove(ob)
            bpy.data.meshes.remove(me)

    only = set(str((globals().get("ARGS") or {}).get("views", "row,lods,far")).split(","))     # views=row,lods,far
    if "row" in only:
        shot("trees_preview.png", [(lods[0], (k * 11.0 - 38.5, 0, 0)) for k, (name, lods) in enumerate(trees)], (0, -80, 5), (0, 0, 5.2), 36, (2200, 560))
    if "lods" in only:
        for i, sp in enumerate(SPECIES):
            name, lods = trees[i * 2]
            h = max(v[0].z for v in lods[0].verts)
            wide = 2.0 * max(max(abs(v[0].x), abs(v[0].y)) for v in lods[0].verts)
            gap = wide * 1.08
            dist = max(gap * 1.75, h * 1.25)
            shot("trees_lods_%s.png" % sp["name"], [(lods[k], ((k - 1) * gap, 0, 0)) for k in range(3)], (0, -dist, 1.7), (0, 0, h * 0.52), 20, (2100, 900))
            if sp["name"] in ("oak", "ash"):       # standing under it, looking up into the crown
                shot("trees_under_%s.png" % sp["name"], [(lods[0], (0, 0, 0))], (2.6, -2.8, 1.7), (0, 0, h * 0.72), 16, (1000, 900))
    if "far" in only:
        row = []
        for i in range(len(SPECIES)):
            name, lods = trees[i * 2 + (i % 2)]
            row += [(lods[0], ((i * 2 - 3.5) * 9.5, 0, 0)), (lods[1], ((i * 2 - 2.5) * 9.5, 0, 0))]
        shot("trees_at85.png", row, (0, -85, 1.7), (0, 0, 5.5), 40, (2200, 520))
        row = []
        for i in range(len(SPECIES)):
            name, lods = trees[i * 2 + (i % 2)]
            row += [(lods[1], ((i * 2 - 3.5) * 9.5, 0, 0)), (lods[2], ((i * 2 - 2.5) * 9.5, 0, 0))]
        shot("trees_at200.png", row, (0, -200, 1.7), (0, 0, 5.5), 94, (2200, 520))
    return dict(atlas=img.filepath_raw, meshes=path, previews=previews, sprays=cover, stats=stats)


result = main()
