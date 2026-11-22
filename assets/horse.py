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
hoof = k.mat("hoof", (0.16, 0.14, 0.12), rough=0.4, wear=0.2, surf="horn")
muzzle = k.mat("muzzle", (0.42, 0.30, 0.28), rough=0.6, wear=0.15, surf="skin")
eye = k.mat("eye", (0.02, 0.015, 0.012), rough=0.06, surf="gloss")
mane_m = k.mat_patches("mane", (0.04, 0.035, 0.03), (0.84, 0.80, 0.72), scale=2.2, threshold=0.52, seed=1.2, rough=0.85, surf="hair", strand=110.0, bump=1.6)
rope = k.mat("rope", (0.55, 0.45, 0.28), rough=0.9, surf="fibre")
# lower legs and feather are their own material so a coat variant can give the horse dark points
sock = k.mat("sock", (0.86, 0.83, 0.76), rough=0.8, wear=0.12, surf="hair", strand=110.0, bump=1.4)
ear_a = k.mat("ear_a", (0.03, 0.026, 0.024), rough=0.6, wear=0.05, surf="fur")
ear_b = k.mat("ear_b", (0.86, 0.83, 0.76), rough=0.6, wear=0.05, surf="fur")
dock_m = k.mat("dock", (0.03, 0.026, 0.024), rough=0.85, wear=0.05, surf="hair", strand=110.0, bump=1.4)

# ---- body: a deep barrel, heavy quarters and shoulders, with the tops of the legs blended in
k.set_part("body")
def loft(name, sections, mat, n=14, subdiv=2):
    """Smooth body from cross-sections (x, centre z, half width, half height, top narrowing).
    Rounder and cleaner than the skin modifier for a barrel."""
    verts, faces = [], []
    for (x, zc, w, h, narrow) in sections:
        for i in range(n):
            a = i / n * 2 * PI
            c, s_ = math.cos(a), math.sin(a)
            y = math.copysign(abs(c) ** 0.85, c) * w
            z = math.copysign(abs(s_) ** 0.9, s_) * h
            if z > 0:
                y *= 1.0 - (1.0 - narrow) * (z / h) ** 1.5     # narrower over the spine
            verts.append((x, y, zc + z))
    m = len(sections)
    for j in range(m - 1):
        for i in range(n):
            a, b = j * n + i, j * n + (i + 1) % n
            faces.append((a, b, b + n, a + n))
    faces.append(tuple(range(n))[::-1])
    faces.append(tuple(range((m - 1) * n, m * n)))
    ob = k.mesh(name, verts, faces, mat, smooth=True)
    md = ob.modifiers.new("sub", "SUBSURF")
    md.levels = subdiv
    md.render_levels = subdiv
    return ob


loft("barrel", [
    (-0.88, 1.20, 0.07, 0.10, 0.9), (-0.82, 1.21, 0.19, 0.24, 0.85), (-0.68, 1.20, 0.30, 0.35, 0.8), (-0.48, 1.18, 0.32, 0.38, 0.82),
    (-0.22, 1.14, 0.32, 0.39, 0.86), (0.08, 1.11, 0.34, 0.41, 0.88), (0.36, 1.13, 0.33, 0.41, 0.8), (0.54, 1.17, 0.31, 0.40, 0.66),
    (0.68, 1.21, 0.26, 0.35, 0.7), (0.79, 1.22, 0.18, 0.27, 0.8), (0.86, 1.22, 0.08, 0.13, 0.9),
], coat)
# gaskins and forearms bedded into the barrel so the legs grow out of it
for sy in (-1, 1):
    # broad, shallow masses that only just break the surface of the barrel: the quarters run from
    # the croup down to the stifle, the shoulders from the withers down to the elbow
    k.skin("quarter", [(-0.44, sy * 0.13, 1.30, 0.20, 0.21), (-0.58, sy * 0.165, 1.10, 0.215, 0.23), (-0.65, sy * 0.195, 0.90, 0.175, 0.20)], [(0, 1), (1, 2)], coat, subdiv=2)
    k.skin("shoulder", [(0.50, sy * 0.12, 1.30, 0.16, 0.19), (0.58, sy * 0.155, 1.10, 0.17, 0.20), (0.56, sy * 0.175, 0.91, 0.155, 0.175)], [(0, 1), (1, 2)], coat, subdiv=2)

# ---- neck: short and thick, with a heavy mane falling to the near side
NECK = (0.70, 0, 1.30)
k.set_part("neck", NECK)
k.skin("neck", [(0.62, 0, 1.24, 0.24, 0.32), (0.84, 0, 1.48, 0.18, 0.26), (1.05, 0, 1.70, 0.135, 0.19), (1.18, 0, 1.84, 0.115, 0.15)], [(0, 1), (1, 2), (2, 3)], coat, subdiv=2)
for i in range(12):
    t = i / 11
    top = Vector((0.64 + 0.53 * t, 0.0, 1.57 + 0.41 * t))
    ln = 0.36 + 0.14 * math.sin(t * PI)
    k.skin("mane_lock", [(top.x, 0.03, top.z, 0.04, 0.035), (top.x - 0.03, 0.17, top.z - ln * 0.45, 0.045, 0.024), (top.x - 0.05, 0.19 + 0.02 * (i % 2), top.z - ln, 0.022, 0.012)], [(0, 1), (1, 2)], mane_m, subdiv=1)

# ---- head: short, broad between the eyes, with a deep jaw
HEAD_SHIFT = Vector((0.08, 0, 0.09))   # the head pieces below were laid out for a shorter neck
POLL = (1.18, 0, 1.84)
k.set_part("head", POLL)
k.origin = HEAD_SHIFT
k.skin("head", [(1.08, 0, 1.75, 0.11, 0.125), (1.22, 0, 1.71, 0.115, 0.135), (1.36, 0, 1.62, 0.088, 0.105), (1.48, 0, 1.53, 0.07, 0.08), (1.54, 0, 1.49, 0.062, 0.06)], [(0, 1), (1, 2), (2, 3), (3, 4)], coat, subdiv=2)
k.skin("jaw", [(1.16, 0, 1.63, 0.08, 0.095), (1.27, 0, 1.585, 0.068, 0.082)], [(0, 1)], coat, subdiv=2)
k.skin("muzzle", [(1.47, 0, 1.52, 0.07, 0.072), (1.56, 0, 1.465, 0.062, 0.056)], [(0, 1)], muzzle, subdiv=2)
# a broad white blaze down the face
k.skin("blaze", [(1.17, 0, 1.842, 0.04, 0.012), (1.33, 0, 1.742, 0.045, 0.012), (1.47, 0, 1.612, 0.035, 0.012)], [(0, 1), (1, 2)], white, subdiv=1)
for sy in (-1, 1):
    k.lathe("eye", [(0.0, -0.024), (0.022, -0.015), (0.028, 0.0), (0.022, 0.015), (0.0, 0.024)], (1.24, sy * 0.105, 1.755), eye, segs=10)
    k.lathe("nostril", [(0.0, 0.0), (0.02, 0.002), (0.0, 0.012)], (1.532, sy * 0.034, 1.482), black, rot=(0, PI / 2 + 0.5, sy * 0.5), segs=8)
for i in range(5):
    # forelock
    k.skin("forelock", [(1.11, (i - 2) * 0.028, 1.87, 0.03, 0.02), (1.2, (i - 2) * 0.042, 1.83, 0.03, 0.014), (1.28, (i - 2) * 0.05, 1.74, 0.015, 0.008)], [(0, 1), (1, 2)], mane_m, subdiv=1)
for sy, part in ((1, "ear_l"), (-1, "ear_r")):
    base = (1.10, sy * 0.07, 1.85)
    k.set_part(part, Vector(base) + HEAD_SHIFT)
    k.skin("ear", [(base[0], base[1], base[2], 0.036, 0.03), (base[0] + 0.01, base[1] + sy * 0.012, base[2] + 0.08, 0.032, 0.02), (base[0] + 0.02, base[1] + sy * 0.015, base[2] + 0.15, 0.008, 0.006)], [(0, 1), (1, 2)], ear_a if sy > 0 else ear_b, subdiv=2)

k.origin = Vector((0, 0, 0))

# ---- legs: an upper and a lower piece each; feather over the hooves like a proper cob
def leg(tag, x, y, top_z, knee, knee_x, fore):
    sy = 1 if y > 0 else -1
    k.set_part(tag + "_u", (x, y, top_z))
    if fore:
        k.skin("forearm", [(x, y, top_z + 0.03, 0.125, 0.14), (x + 0.0, y, (top_z + knee) / 2, 0.088, 0.102), (knee_x, y, knee + 0.02, 0.066, 0.072)], [(0, 1), (1, 2)], coat, subdiv=2)
    else:
        k.skin("gaskin", [(x, y, top_z + 0.03, 0.145, 0.165), (x - 0.05, y, (top_z + knee) / 2 + 0.03, 0.105, 0.12), (knee_x, y, knee + 0.02, 0.068, 0.08)], [(0, 1), (1, 2)], coat, subdiv=2)
    k.set_part(tag + "_l", (knee_x, y, knee))
    fx = knee_x + (0.0 if fore else 0.05)
    k.skin("cannon", [(knee_x, y, knee + 0.04, 0.066, 0.074), (knee_x, y, knee - 0.06, 0.058, 0.064), (fx, y, 0.3, 0.052, 0.058), (fx + 0.02, y, 0.18, 0.06, 0.066)], [(0, 1), (1, 2), (2, 3)], sock, subdiv=2)
    # feather: long white hair flaring over the hoof
    k.lathe("feather", [(0.05, 0.27), (0.075, 0.2), (0.115, 0.1), (0.135, 0.035), (0.11, 0.02), (0.06, 0.03)], (fx + 0.02, y, 0.0), sock, segs=14)
    for i in range(10):
        a = i / 10 * 2 * PI
        k.skin("feather_lock", [(fx + 0.02 + 0.07 * math.cos(a), y + 0.07 * math.sin(a), 0.17, 0.03, 0.02), (fx + 0.02 + 0.13 * math.cos(a), y + 0.13 * math.sin(a), 0.03, 0.016, 0.01)], [(0, 1)], sock, subdiv=1)
    k.lathe("hoof", [(0.0, 0.0), (0.078, 0.0), (0.07, 0.07), (0.055, 0.09), (0.0, 0.09)], (fx + 0.035, y, 0.0), hoof, segs=12)

leg("fl", 0.56, 0.18, 0.90, 0.5, 0.56, True)
leg("fr", 0.56, -0.18, 0.90, 0.5, 0.56, True)
leg("hl", -0.64, 0.20, 0.88, 0.55, -0.76, False)
leg("hr", -0.64, -0.20, 0.88, 0.55, -0.76, False)

# ---- tail: full, to the hocks and beyond
DOCK = (-0.86, 0, 1.28)
k.set_part("tail", DOCK)
k.skin("dock", [(-0.84, 0, 1.28, 0.065, 0.065), (-0.95, 0, 1.17, 0.055, 0.055)], [(0, 1)], dock_m, subdiv=1)
for i in range(11):
    a = (i - 5) * 0.17
    k.skin("tail_lock", [(-0.93, 0.03 * math.sin(a * 3), 1.19, 0.05, 0.045), (-1.03 - 0.03 * abs(a), 0.12 * math.sin(a * 2.2), 0.8, 0.07, 0.045), (-1.0 - 0.02 * abs(a), 0.17 * math.sin(a * 2.2), 0.4 + 0.05 * (i % 3), 0.05, 0.028), (-0.97, 0.19 * math.sin(a * 2.2), 0.2 + 0.04 * (i % 2), 0.015, 0.01)], [(0, 1), (1, 2), (2, 3)], mane_m, subdiv=1)

# ---- head collar
k.set_part("head", POLL)
k.origin = HEAD_SHIFT
k.tube("noseband", [(1.41, 0.088 * math.cos(a), 1.575 + 0.105 * math.sin(a)) for a in [i / 14 * 2 * PI for i in range(15)]], 0.012, rope, segs=5)
k.tube("headpiece", [(1.14 + 0.05 * abs(math.sin(a)), 0.122 * math.cos(a), 1.72 + 0.15 * math.sin(a)) for a in [i / 14 * 2 * PI for i in range(15)]], 0.011, rope, segs=5)
for sy in (-1, 1):
    k.tube("cheek", [(1.17, sy * 0.115, 1.69), (1.41, sy * 0.088, 1.59)], 0.011, rope, segs=5)


# ---- coats: the same mesh and unwrap, baked again with other colours (horse_<coat>.png)
def _ramp(m):
    return [n for n in m.node_tree.nodes if n.bl_idname == "ShaderNodeValToRGB"][0].color_ramp

def _patches(m, a, b, threshold=None, scale=None, seed=None):
    r = _ramp(m)
    r.elements[0].color = (a[0], a[1], a[2], 1)
    r.elements[1].color = (b[0], b[1], b[2], 1)
    if threshold is not None:
        r.elements[1].position = threshold
    nodes = m.node_tree.nodes
    if scale is not None:
        [n for n in nodes if n.bl_idname == "ShaderNodeTexNoise"][0].inputs["Scale"].default_value = scale
    if seed is not None:
        [n for n in nodes if n.bl_idname == "ShaderNodeMapping"][0].inputs["Location"].default_value = (seed, seed * 0.7, seed * 1.3)

def _plain(m, c):
    for n in m.node_tree.nodes:
        if n.bl_idname == "ShaderNodeRGB":
            n.outputs[0].default_value = (c[0], c[1], c[2], 1)

BLACK, CREAM = (0.03, 0.026, 0.024), (0.86, 0.83, 0.76)

def coat_bay():
    _patches(coat, (0.20, 0.075, 0.03), (0.25, 0.10, 0.04), threshold=0.5, scale=3.0)
    _patches(mane_m, BLACK, (0.05, 0.04, 0.035))
    for m in (sock, ear_a, ear_b, dock_m):
        _plain(m, BLACK)

def coat_skewbald():
    _patches(coat, (0.33, 0.13, 0.045), CREAM, threshold=0.47, scale=1.2, seed=9.3)
    _patches(mane_m, (0.36, 0.17, 0.07), (0.84, 0.80, 0.72), threshold=0.5)
    for m in (sock, ear_b):
        _plain(m, CREAM)
    for m in (ear_a, dock_m):
        _plain(m, (0.33, 0.13, 0.045))

def coat_grey():
    # dapple grey: small pale rings on steel, silver mane and tail, dark knees
    _patches(coat, (0.36, 0.37, 0.39), (0.62, 0.62, 0.63), threshold=0.5, scale=7.5, seed=2.2)
    _patches(mane_m, (0.55, 0.55, 0.56), (0.80, 0.79, 0.76), threshold=0.5)
    _plain(sock, (0.30, 0.30, 0.32))
    for m in (ear_a, ear_b, dock_m):
        _plain(m, (0.34, 0.35, 0.37))

result = k.finish("horse", tex=2048, ao_strength=0.6, variants={"bay": coat_bay, "skewbald": coat_skewbald, "grey": coat_grey}, variant_tex=1024, previews=(
    ("side", (0.3, -4.6, 1.3), (0.2, 0, 1.0), 40),
    ("front", (3.6, 1.9, 1.7), (0.5, 0, 1.2), 40),
    ("back", (-3.4, 2.4, 1.6), (0.0, 0, 1.0), 40),
), maps_view=(
    ("side", (0.3, -4.6, 1.3), (0.2, 0, 1.0), 40),
    ("flank", (1.3, -2.3, 1.7), (0.2, 0, 1.2), 50),
), maps_res=(1000, 750))
