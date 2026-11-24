# A hill ewe of the Teesside fells and the fields below them: a North Country Mule, near enough
# (a fleecy rounded body, a speckled black-and-white face with a Roman nose and long ears held out
# sideways, slim speckled legs, a docked tail), in rigid parts for grazing, walking and looking up:
# body, neck, head, ear_l, ear_r, horns, fl, fr, hl, hr, tail. The legs are one piece each.
#
#   node harness/blender.mjs run assets/sheep.py --port 9877
#
# x is forward, y is left, z is up; the ground is z = 0. About 0.78 m to the top of the fleece over
# the shoulder. Each part's pivot is the joint it turns about. Kept cheap (a flock is many of
# them): one subdivision on everything.
#
# The variants are colour only (`sheep_<variant>.png`, sharing the normal and roughness maps):
# swale (a Swaledale: a black face with a white nose, greyer coarser fleece; the game shows the
# horns on this one only), dark (a muddy fleece and a darker face), lamb (a clean white fleece; the
# game draws it smaller).
import sys, os, importlib, math
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hwm
importlib.reload(hwm)

scene = hwm.reset()
k = hwm.Kit(scene)
PI = math.pi

BLACK, WHITE = (0.03, 0.028, 0.026), (0.80, 0.78, 0.72)
# the fleece: dirty cream with weathered grey-brown blotches, soft lumpy staples in the relief
fleece = k.mat_patches("fleece", (0.34, 0.29, 0.20), (0.56, 0.51, 0.40), scale=3.0, threshold=0.45, seed=2.1, rough=0.95, surf="stone", bump=3.2)
# speckled legs: mostly dark, flecked grey-white
legs = k.mat_patches("legs", BLACK, (0.58, 0.55, 0.50), scale=90.0, threshold=0.55, seed=1.9, rough=0.7, surf="fur", bump=0.6)
hoof = k.mat("hoof", (0.10, 0.09, 0.08), rough=0.45, wear=0.2, surf="horn")
eye = k.mat("eye", (0.04, 0.03, 0.02), rough=0.08, surf="gloss")
horn = k.mat("horn", (0.52, 0.47, 0.38), rough=0.5, wear=0.25, surf="horn")


def layered(m, layers):
    """Paints `layers` (hwm.Kit._layers) over a material's colour; returns their mix nodes, so a
    variant can change their colour and strength (`set_layer`)."""
    nt = m.node_tree
    b = nt.nodes["Principled BSDF"]
    before = set(n.name for n in nt.nodes)
    cur = b.inputs["Base Color"].links[0].from_socket
    out = k._layers(nt, cur, layers)
    nt.links.new(out, b.inputs["Base Color"])
    return [n for n in nt.nodes if n.name not in before and n.bl_idname == "ShaderNodeMixRGB"]

def soften(m, lo, hi):
    """Turns a patch material's hard-edged ramp into a soft blend between `lo` and `hi`."""
    r = [n for n in m.node_tree.nodes if n.bl_idname == "ShaderNodeValToRGB"][0].color_ramp
    r.interpolation = "EASE"
    r.elements[0].position = lo
    r.elements[1].position = hi

# the fleece's colour drifts softly; it is dirtier underneath and down the breeching, and greyer
# along the back where the rain sits
soften(fleece, 0.25, 0.7)
DIRT = layered(fleece, [
    dict(c=(0.0, 0.0, 0.33), r=(0.8, 0.42, 0.16), col=(0.36, 0.30, 0.21), a=0.75, soft=0.9),
    dict(c=(-0.52, 0.0, 0.50), r=(0.12, 0.3, 0.2), col=(0.40, 0.34, 0.25), a=0.5, soft=0.9),
    dict(c=(0.0, 0.0, 0.88), r=(0.6, 0.12, 0.08), col=(0.55, 0.53, 0.48), a=0.35, soft=0.9),
])

def set_layer(mix, col, a):
    mix.inputs["Color2"].default_value = (col[0], col[1], col[2], 1.0)
    mix.inputs["Fac"].links[0].from_node.inputs["To Max"].default_value = a

# the face and ears: speckled black and white, the nose and round the eyes painted over (dark on
# the Mule, white on the Swaledale)
face = k.mat_patches("face", BLACK, WHITE, scale=48.0, threshold=0.55, seed=4.4, rough=0.7, surf="fur", bump=0.6)
soften(face, 0.5, 0.6)
NOSE, RINGS = layered(face, [
    dict(c=(0.685, 0.0, 0.74), r=(0.075, 0.07, 0.06), col=(0.22, 0.20, 0.18), a=0.8, soft=0.5),
]), layered(face, [
    dict(c=(0.555, 0.055, 0.862), r=(0.03, 0.03, 0.024), col=WHITE, a=0.0, soft=0.6),
    dict(c=(0.555, -0.055, 0.862), r=(0.03, 0.03, 0.024), col=WHITE, a=0.0, soft=0.6),
])


def h01(i, j):
    """A repeatable pseudo-random number in -1..1."""
    x = math.sin(i * 12.9898 + j * 78.233) * 43758.5453
    return (x - math.floor(x)) * 2.0 - 1.0


def lumpy_loft(name, sections, mat, n=16, lump=0.045):
    """The fleece: a loft from cross-sections (x, centre z, half width, height above, depth below)
    with its surface pushed in and out at random in soft lumps (staples of wool), more ragged
    along the bottom, and one subdivision."""
    verts, faces = [], []
    for j, (x, zc, w, ht, hb) in enumerate(sections):
        end = j == 0 or j == len(sections) - 1
        for i in range(n):
            a = i / n * 2 * PI
            c, s = math.cos(a), math.sin(a)
            y = math.copysign(abs(c) ** 0.75, c) * w
            z = math.copysign(abs(s) ** 0.8, s) * (ht if s > 0 else hb)
            if s > 0:
                y *= 1.0 - 0.15 * s ** 2          # a little narrower over the back
            l = 0.0 if end else lump * h01(i, j) * (1.4 if s < -0.4 else 1.0)
            r = max(0.001, math.hypot(y, z))
            f = 1.0 + l / r
            verts.append((x, y * f, zc + z * f))
    m = len(sections)
    for j in range(m - 1):
        for i in range(n):
            a, b = j * n + i, j * n + (i + 1) % n
            faces.append((a, b, b + n, a + n))
    faces.append(tuple(range(n))[::-1])
    faces.append(tuple(range((m - 1) * n, m * n)))
    ob = k.mesh(name, verts, faces, mat, smooth=True)
    md = ob.modifiers.new("sub", "SUBSURF")
    md.levels = 1
    md.render_levels = 1
    return ob


# ---- body: a deep, round fleece, the rump square and high, the belly hanging a little
k.set_part("body")
lumpy_loft("fleece", [
    (-0.53, 0.63, 0.05, 0.06, 0.06), (-0.505, 0.63, 0.17, 0.17, 0.18), (-0.45, 0.625, 0.235, 0.215, 0.235), (-0.35, 0.62, 0.265, 0.225, 0.25),
    (-0.21, 0.615, 0.28, 0.225, 0.265), (-0.06, 0.615, 0.285, 0.225, 0.27), (0.09, 0.62, 0.275, 0.22, 0.26), (0.21, 0.63, 0.25, 0.215, 0.245),
    (0.31, 0.65, 0.21, 0.20, 0.22), (0.39, 0.675, 0.15, 0.17, 0.18), (0.44, 0.70, 0.07, 0.09, 0.10),
], fleece)

# ---- neck: short and woolly, rising to the head
# (hinged low in the chest, so that grazing she gets her nose down to the grass)
NECK = (0.25, 0, 0.58)
k.set_part("neck", NECK)
k.skin("neck", [(0.25, 0, 0.60, 0.15, 0.15), (0.38, 0, 0.74, 0.125, 0.125), (0.50, 0, 0.855, 0.072, 0.075)], [(0, 1), (1, 2)], fleece, subdiv=1)

# ---- head: long, with a Roman nose; clean of wool in front of the poll
POLL = (0.48, 0, 0.85)
k.set_part("head", POLL)
k.skin("head", [(0.47, 0, 0.865, 0.062, 0.07), (0.545, 0, 0.85, 0.064, 0.07), (0.615, 0, 0.80, 0.05, 0.058), (0.67, 0, 0.755, 0.038, 0.045), (0.695, 0, 0.735, 0.028, 0.032)], [(0, 1), (1, 2), (2, 3), (3, 4)], face, subdiv=2)
for sy in (-1, 1):
    k.lathe("eye", [(0.0, -0.013), (0.011, -0.007), (0.013, 0.0), (0.011, 0.007), (0.0, 0.013)], (0.555, sy * 0.056, 0.862), eye, segs=6)
# a tuft of wool on the poll
k.skin("topknot", [(0.47, 0, 0.905, 0.05, 0.03), (0.50, 0, 0.915, 0.035, 0.02)], [(0, 1)], fleece, subdiv=1)

# ears: long, held out to the side and a little down
for sy, part in ((1, "ear_l"), (-1, "ear_r")):
    base = (0.49, sy * 0.05, 0.88)
    k.set_part(part, base)
    k.skin("ear", [(base[0], base[1], base[2], 0.028, 0.022), (base[0] + 0.02, sy * 0.12, base[2] - 0.01, 0.046, 0.02), (base[0] + 0.03, sy * 0.175, base[2] - 0.022, 0.022, 0.01)], [(0, 1), (1, 2)], face, subdiv=1)

# ---- horns (a Swaledale's: the game shows them on that variant only): a curl back and down
# round each ear from the top of the head
k.set_part("horns", POLL)
for sy in (-1, 1):
    pts = []
    for i in range(9):
        t = i / 8
        a = 0.3 + t * 1.55 * PI
        rad = 0.07 * (1.0 - 0.35 * t)
        pts.append((0.47 - rad * math.cos(a) * 0.9 + 0.02, sy * (0.065 + 0.075 * t), 0.865 + rad * math.sin(a), 0.024 * (1.0 - 0.75 * t) + 0.004, 0.02 * (1.0 - 0.75 * t) + 0.004))
    k.skin("horn", pts, [(i, i + 1) for i in range(8)], horn, subdiv=1)

# ---- legs: slim, speckled, one piece each from inside the fleece to the cleat
def leg(tag, x, y, top_z, mid, foot):
    k.set_part(tag, (x, y, top_z))
    k.skin("leg", [(x, y, top_z + 0.02, 0.05, 0.055), (mid[0], y, mid[1], 0.03, 0.033), (foot, y, 0.07, 0.022, 0.024), (foot + 0.005, y, 0.04, 0.024, 0.025)], [(0, 1), (1, 2), (2, 3)], legs, subdiv=1)
    k.lathe("hoof", [(0.0, 0.0), (0.03, 0.0), (0.026, 0.035), (0.0, 0.04)], (foot + 0.008, y, 0.0), hoof, segs=8)

leg("fl", 0.28, 0.10, 0.44, (0.285, 0.24), 0.29)
leg("fr", 0.28, -0.10, 0.44, (0.285, 0.24), 0.29)
# (the hind legs angle back to the hock and down to the foot)
leg("hl", -0.36, 0.11, 0.46, (-0.42, 0.22), -0.38)
leg("hr", -0.36, -0.11, 0.46, (-0.42, 0.22), -0.38)

# ---- tail: docked short, hanging
k.set_part("tail", (-0.51, 0, 0.72))
k.skin("tail", [(-0.50, 0, 0.72, 0.05, 0.05), (-0.545, 0, 0.62, 0.05, 0.05), (-0.555, 0, 0.52, 0.035, 0.035)], [(0, 1), (1, 2)], fleece, subdiv=1)


# ---- variants: the same mesh and unwrap, baked again with other colours (sheep_<variant>.png)
def _ramp(m):
    return [n for n in m.node_tree.nodes if n.bl_idname == "ShaderNodeValToRGB"][0].color_ramp

def _patches(m, a, b, threshold=None):
    r = _ramp(m)
    r.elements[0].color = (a[0], a[1], a[2], 1)
    r.elements[1].color = (b[0], b[1], b[2], 1)
    if threshold is not None:
        # (a softened ramp keeps its width: both stops move, the lower one first when going down)
        w = r.elements[1].position - r.elements[0].position if r.interpolation != "CONSTANT" else 0.0
        if w > 0 and threshold - w < r.elements[0].position:
            r.elements[0].position = threshold - w
            r.elements[1].position = threshold
        else:
            r.elements[1].position = threshold
            if w > 0:
                r.elements[0].position = threshold - w

def swale():
    # Swaledale: greyer, coarser fleece; a black face with a white nose and white round the
    # eyes; legs black and white
    _patches(fleece, (0.30, 0.29, 0.26), (0.52, 0.50, 0.45), threshold=0.5)
    _patches(face, BLACK, (0.07, 0.065, 0.06), threshold=0.5)
    set_layer(NOSE[0], (0.80, 0.78, 0.72), 1.0)
    for m in RINGS:
        set_layer(m, (0.78, 0.76, 0.70), 0.9)
    _patches(legs, BLACK, WHITE, threshold=0.45)

def dark():
    # a muddy, weathered fleece and a darker face
    _patches(fleece, (0.24, 0.20, 0.14), (0.44, 0.39, 0.29), threshold=0.5)
    _patches(face, BLACK, WHITE, threshold=0.7)
    _patches(legs, BLACK, (0.58, 0.55, 0.50), threshold=0.7)
    set_layer(NOSE[0], (0.06, 0.055, 0.05), 0.8)
    for m in RINGS:
        set_layer(m, WHITE, 0.0)

def lamb():
    # this year's lamb: a clean white fleece, a speckled face
    _patches(fleece, (0.58, 0.56, 0.50), (0.74, 0.72, 0.66), threshold=0.45)
    _patches(face, BLACK, WHITE, threshold=0.45)
    _patches(legs, BLACK, (0.58, 0.55, 0.50), threshold=0.5)
    set_layer(NOSE[0], (0.22, 0.20, 0.18), 0.6)
    for m in RINGS:
        set_layer(m, WHITE, 0.0)

result = k.finish("sheep", tex=512, ao_strength=0.55, explode_ao=True, variants={"swale": swale, "dark": dark, "lamb": lamb}, variant_tex=512, normal_tex=512, orm_tex=256, previews=(
    ("side", (0.0, -2.6, 0.6), (0.0, 0, 0.45), 45),
    ("front", (2.0, 1.2, 0.95), (0.3, 0, 0.55), 45),
    ("back", (-1.9, 1.3, 0.9), (-0.1, 0, 0.5), 45),
), maps_view=(
    ("side", (0.0, -2.6, 0.6), (0.0, 0, 0.45), 45),
    ("head", (1.25, -0.7, 0.9), (0.55, 0, 0.78), 50),
), maps_res=(900, 700))
