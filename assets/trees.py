# Builds the countryside trees in Blender and exports them for the game.
#
#   node harness/blender.mjs run assets/trees.py            (through a running bridge)
#
# Output (game/assets/): trees.png   2048x1024 atlas: top row leaf sprays (alpha), bottom row bark
#                        trees_n.png the same layout: tangent-space normals (+Y up, linear data): the
#                                    tilt of every leaf in the sprays, the fissures of the bark
#                        trees_r.png the same layout: R 1 (no occlusion), G roughness, B metallic 0
#                                    (see assets/MAPS.md)
#                        trees.hwm   all tree meshes in the game's simple mesh format
# Preview (assets/out/): trees_preview.png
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

SPECIES = [
    # name, leaf colours (dark, light), leaf shape (length, width), bark colours, needle
    dict(name="oak", leaf=((0.05, 0.13, 0.03), (0.16, 0.30, 0.07)), shape=(0.11, 0.065), bark=((0.16, 0.13, 0.10), (0.30, 0.26, 0.21)), needle=False),
    dict(name="ash", leaf=((0.08, 0.19, 0.05), (0.24, 0.40, 0.10)), shape=(0.13, 0.04), bark=((0.25, 0.24, 0.21), (0.42, 0.41, 0.36)), needle=False),
    dict(name="thorn", leaf=((0.07, 0.15, 0.04), (0.20, 0.33, 0.09)), shape=(0.07, 0.05), bark=((0.13, 0.11, 0.09), (0.26, 0.22, 0.18)), needle=False),
    dict(name="pine", leaf=((0.03, 0.10, 0.06), (0.09, 0.22, 0.12)), shape=(0.2, 0.012), bark=((0.20, 0.12, 0.08), (0.40, 0.25, 0.16)), needle=True),
]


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
    return m


# ---------------------------------------------------------------------------------------------
# Leaf spray textures: real leaf geometry rendered straight on, with transparency
# ---------------------------------------------------------------------------------------------

def render_spray(sp, index):
    s = reset()
    rnd = random.Random(100 + index)
    me = bpy.data.meshes.new("spray")
    bm = bmesh.new()
    col = bm.loops.layers.color.new("Col")
    dark, light = Vector(sp["leaf"][0]), Vector(sp["leaf"][1])

    def leaf(pos, direction, tilt, scale):
        L, W = sp["shape"][0] * scale, sp["shape"][1] * scale
        d = direction.normalized()
        side = d.cross(Vector((0, 0, 1))).normalized()
        up = Vector((0, 0, 1)) * math.sin(tilt)
        pts = [(0, 0), (0.25, 0.5), (0.6, 0.42), (1.0, 0.0), (0.6, -0.42), (0.25, -0.5)]
        c = dark.lerp(light, rnd.random())
        vs = [bm.verts.new(pos + d * (p[0] * L) + side * (p[1] * W) + up * (p[0] * L * 0.6 + abs(p[1]) * W * 0.5)) for p in pts]
        f = bm.faces.new(vs)
        for lp in f.loops:
            k = 0.75 + 0.5 * (lp.vert.co - pos).length / L
            lp[col] = (c.x * k, c.y * k, c.z * k, 1)

    def twig(start, direction, length, depth):
        steps = 6
        p = start.copy()
        d = direction.normalized()
        for i in range(steps):
            d = (d + Vector((rnd.uniform(-0.25, 0.25), rnd.uniform(-0.25, 0.25), 0))).normalized()
            q = p + d * (length / steps)
            # twig as a thin quad
            n = d.cross(Vector((0, 0, 1))).normalized() * 0.006 * (depth + 1)
            f = bm.faces.new([bm.verts.new(p - n), bm.verts.new(p + n), bm.verts.new(q + n), bm.verts.new(q - n)])
            for lp in f.loops:
                lp[col] = (0.12, 0.09, 0.06, 1)
            count = 5 if sp["needle"] else 2
            for _ in range(count):
                a = rnd.uniform(-1.3, 1.3)
                ld = Matrix.Rotation(a, 3, "Z") @ d
                leaf(q, ld, rnd.uniform(-0.3, 0.5), rnd.uniform(0.8, 1.25))
            if depth > 0 and rnd.random() < 0.55:
                twig(q, Matrix.Rotation(rnd.choice([-1, 1]) * rnd.uniform(0.5, 1.0), 3, "Z") @ d, length * 0.6, depth - 1)
            p = q

    n_main = 9 if not sp["needle"] else 7
    for k in range(n_main):
        a = k / n_main * math.tau + rnd.uniform(-0.2, 0.2)
        twig(Vector((0, 0, rnd.uniform(-0.02, 0.02))), Vector((math.cos(a), math.sin(a), 0)), rnd.uniform(0.3, 0.46), 2)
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
    sun.data.energy = 4.0
    sun.rotation_euler = (0.5, 0.3, 0)
    s.collection.objects.link(sun)
    w = bpy.data.worlds.new("w")
    w.use_nodes = True
    w.node_tree.nodes["Background"].inputs["Color"].default_value = (0.7, 0.8, 1, 1)
    w.node_tree.nodes["Background"].inputs["Strength"].default_value = 0.9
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
    if sp["name"] == "ash":
        rgb = np.where((np.sin(y * 60 + np.sin(x * 9) * 2) > 0.93)[:, :, None], rgb * 0.5, rgb)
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
    def __init__(self, species, seed):
        self.i = species
        self.rnd = random.Random(seed)
        self.verts = []   # (pos Vector, normal Vector, u, v)
        self.tris = []
        self.cards = []   # (centre, right, up)

    def uv_bark(self, u, v):
        return ((self.i + 0.02 + 0.96 * u) * TILE / ATLAS_W, (0.02 + 0.96 * v) * 0.5)

    def uv_leaf(self, u, v):
        return ((self.i + u) * TILE / ATLAS_W, 0.5 + 0.5 * v)

    def tube(self, pts, radii, sides):
        """Tapered tube through pts; returns nothing. v mirrors every segment so it never leaves the tile."""
        base = len(self.verts)
        prev_axis = None
        for k, (p, r) in enumerate(zip(pts, radii)):
            d = (pts[min(k + 1, len(pts) - 1)] - pts[max(k - 1, 0)]).normalized()
            a = d.cross(Vector((0, 0, 1)))
            if a.length < 1e-3:
                a = Vector((1, 0, 0))
            a.normalize()
            if prev_axis is not None and a.dot(prev_axis) < 0:
                a = -a
            prev_axis = a
            b = d.cross(a).normalized()
            for s in range(sides + 1):
                ang = s / sides * math.tau
                n = a * math.cos(ang) + b * math.sin(ang)
                u, v = self.uv_bark(s / sides, k % 2)
                self.verts.append((p + n * r, n, u, v))
        for k in range(len(pts) - 1):
            for s in range(sides):
                i0 = base + k * (sides + 1) + s
                i1 = i0 + 1
                j0 = i0 + sides + 1
                j1 = j0 + 1
                self.tris += [(i0, j0, j1), (i0, j1, i1)]

    def card(self, centre, size, lean):
        rnd = self.rnd
        # a cluster: two upright cards crossing each other and one lying nearly flat
        yaw = rnd.uniform(0, math.tau)
        up = (Vector((0, 0, 1)) + lean * 0.5).normalized() * size
        for k in range(2):
            a = yaw + k * math.pi / 2 + rnd.uniform(-0.3, 0.3)
            self.cards.append((centre, Vector((math.cos(a), math.sin(a), 0)) * size, up))
        a = yaw + 0.7
        flat_r = Vector((math.cos(a), math.sin(a), rnd.uniform(-0.2, 0.2))) * size * 1.1
        flat_u = Vector((-math.sin(a), math.cos(a), rnd.uniform(-0.2, 0.2))) * size * 1.1
        self.cards.append((centre + Vector((0, 0, size * 0.15)), flat_r, flat_u))

    def branch(self, start, direction, length, radius, depth, max_depth, sp):
        rnd = self.rnd
        steps = 4 if depth == 0 else 3
        pts, radii = [start], [radius]
        d = direction.normalized()
        p = start
        for i in range(steps):
            wob = 0.18 if depth else 0.07
            d = (d + Vector((rnd.uniform(-wob, wob), rnd.uniform(-wob, wob), rnd.uniform(-0.02, 0.1) if depth else 0.0)) * (1.0 if depth else 0.6)).normalized()
            p = p + d * (length / steps)
            pts.append(p)
            radii.append(radius * (1.0 - 0.75 * (i + 1) / steps) if depth == max_depth else radius * (1.0 - 0.45 * (i + 1) / steps))
        self.tube(pts, radii, 7 if depth == 0 else (5 if depth == 1 else 4))
        if depth == max_depth:
            for k in range(sp["cards"]):
                t = rnd.uniform(0.35, 1.0)
                c = pts[0].lerp(pts[-1], t) + Vector((rnd.uniform(-0.5, 0.5), rnd.uniform(-0.5, 0.5), rnd.uniform(-0.2, 0.5))) * sp["card"] * 0.5
                self.card(c, sp["card"] * rnd.uniform(0.8, 1.2), d)
            return
        n = sp["kids"][depth]
        for k in range(n):
            t = 0.45 + 0.55 * (k + rnd.random() * 0.6) / n if depth else 0.5 + 0.5 * (k + rnd.random() * 0.6) / n
            idx = min(int(t * steps), steps - 1)
            origin = pts[idx].lerp(pts[idx + 1], t * steps - idx)
            ang = k / n * math.tau + rnd.uniform(-0.5, 0.5) + depth
            spread = sp["spread"] * rnd.uniform(0.8, 1.2)
            side = Vector((math.cos(ang), math.sin(ang), 0))
            nd = (d * math.cos(spread) + side * math.sin(spread)).normalized()
            self.branch(origin, nd, length * sp["shrink"] * rnd.uniform(0.85, 1.15), radii[idx] * 0.55, depth + 1, max_depth, sp)
        # the leader carries on
        if depth == 0:
            self.branch(pts[-1], d, length * 0.5, radii[-1], depth + 1, max_depth, sp)

    def pine(self, height, sp):
        rnd = self.rnd
        pts = [Vector((0, 0, 0))]
        radii = [0.26]
        n = 6
        for i in range(1, n + 1):
            pts.append(Vector((rnd.uniform(-0.1, 0.1), rnd.uniform(-0.1, 0.1), height * i / n)))
            radii.append(0.26 * (1 - 0.88 * i / n))
        self.tube(pts, radii, 7)
        z = height * 0.38
        while z < height * 0.98:
            t = z / height
            reach = (1.0 - t) * height * 0.3 + 0.5
            for k in range(5):
                ang = k / 5 * math.tau + z * 2.4 + rnd.uniform(-0.3, 0.3)
                side = Vector((math.cos(ang), math.sin(ang), 0))
                o = Vector((0, 0, z))
                tip = o + side * reach + Vector((0, 0, -reach * 0.28))
                self.tube([o, tip], [0.05, 0.012], 3)
                c = o.lerp(tip, 0.6)
                across = side.cross(Vector((0, 0, 1))).normalized()
                self.cards.append((c, side * reach * 0.6, (across + Vector((0, 0, 0.15))) * reach * 0.5))
                self.cards.append((c + Vector((0, 0, -0.15)), side * reach * 0.6, (Vector((0, 0, 1)) + across * 0.2).normalized() * reach * 0.3))
            z += height * 0.075
        self.cards.append((Vector((0, 0, height * 0.99)), Vector((0.5, 0, 0)), Vector((0, 0, 0.7))))

    def finish(self, crown):
        for centre, right, up in self.cards:
            n = ((centre - crown).normalized() * 0.55 + Vector((0, 0, 0.8))).normalized()
            base = len(self.verts)
            for (su, sv) in [(-1, -1), (1, -1), (1, 1), (-1, 1)]:
                u, v = self.uv_leaf(0.5 + 0.5 * su, 0.5 + 0.5 * sv)
                self.verts.append((centre + right * su + up * sv, n, u, v))
            # both windings: the game culls back faces
            self.tris += [(base, base + 1, base + 2), (base, base + 2, base + 3), (base + 2, base + 1, base), (base + 3, base + 2, base)]


PARAMS = {
    "oak": dict(height=4.2, radius=0.42, kids=[4, 3], spread=1.0, shrink=0.62, cards=2, card=1.5, depth=2),
    "ash": dict(height=6.5, radius=0.3, kids=[4, 2], spread=0.7, shrink=0.55, cards=2, card=1.35, depth=2),
    "thorn": dict(height=1.9, radius=0.16, kids=[4, 2], spread=1.0, shrink=0.7, cards=1, card=0.95, depth=2),
}


def build_tree(i, variant):
    sp = SPECIES[i]
    b = Builder(i, 1000 + i * 10 + variant)
    if sp["needle"]:
        h = 11.0 + variant * 2.5
        b.pine(h, sp)
        crown = Vector((0, 0, h * 0.6))
    else:
        p = dict(PARAMS[sp["name"]])
        p["height"] *= 1.0 + 0.18 * variant
        b.branch(Vector((0, 0, -0.3)), Vector((b.rnd.uniform(-0.06, 0.06), b.rnd.uniform(-0.06, 0.06), 1)), p["height"], p["radius"], 0, p["depth"], p)
        zs = [c[0].z for c in b.cards]
        crown = Vector((sum(c[0].x for c in b.cards) / len(zs), sum(c[0].y for c in b.cards) / len(zs), sum(zs) / len(zs) * 0.92))
        # fill the heart of the crown so the sky does not show through the middle
        spread_r = max((c[0] - crown).length for c in b.cards)
        for k in range(4):
            a = k / 4 * math.tau + 0.4
            b.card(crown + Vector((math.cos(a), math.sin(a), 0.25)) * spread_r * 0.35, p["card"] * 1.25, Vector((0, 0, 0)))
    b.finish(crown)
    return "%s%d" % (sp["name"], variant), b


def to_object(name, b, scene, offset):
    me = bpy.data.meshes.new(name)
    me.from_pydata([v[0] for v in b.verts], [], b.tris)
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


def main():
    sprays = [render_spray(sp, i) for i, sp in enumerate(SPECIES)]
    atlas = np.zeros((ATLAS_H, ATLAS_W, 4), np.float32)
    nrm = np.ones((ATLAS_H, ATLAS_W, 4), np.float32)
    orm = np.ones((ATLAS_H, ATLAS_W, 4), np.float32)
    orm[:, :, 2] = 0.0
    for i, sp in enumerate(SPECIES):
        a = load_rgba(sprays[i])
        # un-premultiply and bleed colour into the transparent texels so mip-mapping has no dark halo
        alpha = a[:, :, 3:4]
        rgb = np.where(alpha > 0.02, a[:, :, :3] / np.maximum(alpha, 1e-3), 0)
        mean = (rgb * (alpha > 0.5)).sum(axis=(0, 1)) / max((alpha > 0.5).sum(), 1)
        rgb = np.where(alpha > 0.3, rgb, mean[None, None, :])
        atlas[TILE:, i * TILE:(i + 1) * TILE, :3] = rgb
        atlas[TILE:, i * TILE:(i + 1) * TILE, 3:] = (alpha > 0.35).astype(np.float32)
        bark, bark_n, bark_r = bark_tile(sp, i)
        atlas[:TILE, i * TILE:(i + 1) * TILE] = bark
        nrm[:TILE, i * TILE:(i + 1) * TILE, :3] = bark_n
        orm[:TILE, i * TILE:(i + 1) * TILE, 1] = bark_r
        # leaves: their own facing, softened towards the card's (it is a spray, not a mirror)
        ln = load_rgba(sprays[i].replace(".png", "_n.png"), data=True)
        lv = ln[:, :, :3] * 2.0 - 1.0
        lv[:, :, 2] = np.maximum(lv[:, :, 2], 0.0) + 0.6
        lv /= np.maximum(np.linalg.norm(lv, axis=2, keepdims=True), 1e-6)
        solid = alpha[:, :, 0] > 0.35
        nrm[TILE:, i * TILE:(i + 1) * TILE, :3] = np.where(solid[:, :, None], lv * 0.5 + 0.5, np.array([0.5, 0.5, 1.0], np.float32))
        orm[TILE:, i * TILE:(i + 1) * TILE, 1] = 0.6 if sp["needle"] else 0.45       # waxy leaves, duller needles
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

    # meshes + a preview render using the atlas
    s = bpy.context.scene
    s.render.film_transparent = False
    mat = bpy.data.materials.new("trees")
    mat.use_nodes = True
    nt = mat.node_tree
    tex = nt.nodes.new("ShaderNodeTexImage")
    tex.image = img
    bsdf = nt.nodes["Principled BSDF"]
    nt.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
    nt.links.new(tex.outputs["Alpha"], bsdf.inputs["Alpha"])
    bsdf.inputs["Roughness"].default_value = 0.8
    # the preview uses the maps too, as the game will
    tr = nt.nodes.new("ShaderNodeTexImage")
    tr.image = extra["_r"]
    sep = nt.nodes.new("ShaderNodeSeparateColor")
    nt.links.new(tr.outputs["Color"], sep.inputs[0])
    nt.links.new(sep.outputs[1], bsdf.inputs["Roughness"])
    tn = nt.nodes.new("ShaderNodeTexImage")
    tn.image = extra["_n"]
    nm = nt.nodes.new("ShaderNodeNormalMap")
    nm.uv_map = "UVMap"
    nt.links.new(tn.outputs["Color"], nm.inputs["Color"])
    nt.links.new(nm.outputs[0], bsdf.inputs["Normal"])
    meshes, stats = [], {}
    k = 0
    for i in range(len(SPECIES)):
        for variant in range(2):
            name, b = build_tree(i, variant)
            meshes.append((name, b))
            ob = to_object(name, b, s, Vector((k * 9.0 - 31.5, 0, 0)))
            ob.data.materials.append(mat)
            stats[name] = dict(verts=len(b.verts), tris=len(b.tris), height=round(max(v[0].z for v in b.verts), 1))
            k += 1
    path = export(meshes)

    gme = bpy.data.meshes.new("ground")
    gme.from_pydata([(-100, -100, 0), (100, -100, 0), (100, 100, 0), (-100, 100, 0)], [], [(0, 1, 2, 3)])
    ground = bpy.data.objects.new("ground", gme)
    s.collection.objects.link(ground)
    gm = bpy.data.materials.new("ground")
    gm.use_nodes = True
    gm.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (0.12, 0.2, 0.06, 1)
    ground.data.materials.append(gm)
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    cam.location = (0, -52, 9)
    cam.rotation_euler = (math.radians(86), 0, 0)
    cam.data.lens = 34
    s.collection.objects.link(cam)
    s.camera = cam
    sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    sun.data.energy = 6.0
    sun.rotation_euler = (0.9, 0.2, 0.3)
    s.collection.objects.link(sun)
    w = bpy.data.worlds.new("w")
    w.use_nodes = True
    w.node_tree.nodes["Background"].inputs["Color"].default_value = (0.55, 0.7, 0.95, 1)
    w.node_tree.nodes["Background"].inputs["Strength"].default_value = 1.6
    s.world = w
    s.render.resolution_x, s.render.resolution_y = 1600, 600
    s.render.filepath = os.path.join(OUT, "trees_preview.png")
    s.cycles.samples = 32
    bpy.ops.render.render(write_still=True)
    return dict(atlas=img.filepath_raw, meshes=path, preview=s.render.filepath, stats=stats)


result = main()
