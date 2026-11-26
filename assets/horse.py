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

# down the front of the face, poll to nose (x, z; the head pieces as moved by HEAD_SHIFT)
FACE = np.array([(1.16, 1.965), (1.25, 1.932), (1.41, 1.832), (1.55, 1.702), (1.63, 1.60)])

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


result = k.finish("horse", tex=2048, ao_strength=0.6, variants={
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
