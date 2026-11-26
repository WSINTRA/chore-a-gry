# A greyhound-type running dog (a lurcher, near enough), in rigid parts for a gallop:
# body, neck, head, {fl,fr,hl,hr}_{u,l}, tail. About 0.7 m at the shoulder. Recoloured (`variants`)
# for the stray dogs of the terraces: hound_brindle.png, hound_blacktan.png, hound_grey.png; and
# for the farms' collies: hound_collie.png.
#
#   node harness/blender.mjs run assets/hound.py --port 9877
import sys, os, importlib, math
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hwm, shapes
importlib.reload(hwm)
importlib.reload(shapes)

scene = hwm.reset()
k = hwm.Kit(scene)
PI = math.pi

coat = k.mat_patches("coat", (0.47, 0.33, 0.2), (0.86, 0.82, 0.74), scale=2.4, threshold=0.62, seed=5.1, rough=0.55, surf="fur", flow_z=(0.28, 0.42))     # a smooth, close coat
fawn = k.mat("fawn", (0.47, 0.33, 0.2), rough=0.55, wear=0.15, surf="fur", flow_z=(0.28, 0.42))
white = k.mat("white", (0.86, 0.82, 0.74), rough=0.6, surf="fur", flow_z=(0.28, 0.42))
dark = k.mat("dark", (0.04, 0.035, 0.03), rough=0.3, surf="skin")          # nose, eyes, pads: wet
collar = k.mat("collar", (0.5, 0.05, 0.04), rough=0.5, surf="leather")
brass = k.mat("brass", (0.72, 0.52, 0.18), rough=0.3, metal=1.0, surf="metal", bevel=0.001)

k.set_part("body")
shapes.loft(k, "trunk", [
    (-0.49, 0.66, 0.025, 0.035, 0.9), (-0.43, 0.66, 0.08, 0.095, 0.85), (-0.31, 0.665, 0.1, 0.115, 0.8), (-0.13, 0.675, 0.075, 0.09, 0.8),
    (0.05, 0.635, 0.092, 0.145, 0.75), (0.2, 0.60, 0.105, 0.185, 0.7), (0.32, 0.61, 0.1, 0.18, 0.7), (0.42, 0.655, 0.075, 0.125, 0.8), (0.48, 0.68, 0.03, 0.05, 0.9),
], coat, n=12)

NECK = (0.4, 0, 0.72)
k.set_part("neck", NECK)
k.skin("neck", [(0.37, 0, 0.69, 0.065, 0.085), (0.5, 0, 0.82, 0.048, 0.06), (0.6, 0, 0.9, 0.04, 0.048)], [(0, 1), (1, 2)], coat, subdiv=2)
k.tube("collar", [(0.52 + 0.012 * math.sin(a), 0.058 * math.cos(a), 0.83 + 0.07 * math.sin(a)) for a in [i / 12 * 2 * PI for i in range(13)]], 0.012, collar, segs=5)
k.lathe("tag", [(0.0, 0.0), (0.012, 0.0), (0.012, 0.004), (0.0, 0.005)], (0.56, 0, 0.77), brass, rot=(0, PI / 2, 0), segs=8)

HEAD = (0.6, 0, 0.9)
k.set_part("head", HEAD)
k.skin("skull", [(0.585, 0, 0.9, 0.046, 0.05), (0.67, 0, 0.895, 0.042, 0.046), (0.76, 0, 0.87, 0.028, 0.03), (0.84, 0, 0.85, 0.02, 0.02)], [(0, 1), (1, 2), (2, 3)], fawn, subdiv=2)
k.skin("jaw", [(0.66, 0, 0.865, 0.03, 0.02), (0.8, 0, 0.838, 0.016, 0.012)], [(0, 1)], white, subdiv=2)
k.lathe("nose", [(0.0, -0.014), (0.014, -0.008), (0.016, 0.004), (0.0, 0.012)], (0.845, 0, 0.85), dark, rot=(0, PI / 2, 0), segs=8)
for sy in (-1, 1):
    k.lathe("eye", [(0.0, -0.01), (0.009, -0.006), (0.011, 0.0), (0.009, 0.006), (0.0, 0.01)], (0.675, sy * 0.039, 0.915), dark, segs=8)
    # rose ears folded back along the neck
    k.skin("ear", [(0.6, sy * 0.04, 0.945, 0.022, 0.012), (0.55, sy * 0.055, 0.94, 0.024, 0.009), (0.5, sy * 0.06, 0.91, 0.01, 0.005)], [(0, 1), (1, 2)], fawn, subdiv=1)


def leg(tag, x, y, top_z, mid_x, mid_z, foot_x, fore):
    k.set_part(tag + "_u", (x, y, top_z))
    if fore:
        k.skin("upper", [(x, y, top_z + 0.04, 0.04, 0.055), (x + 0.01, y, (top_z + mid_z) / 2, 0.028, 0.036), (mid_x, y, mid_z, 0.02, 0.023)], [(0, 1), (1, 2)], coat, subdiv=2)
    else:
        k.skin("thigh", [(x, y, top_z + 0.04, 0.055, 0.085), (x + 0.07, y, top_z - 0.17, 0.04, 0.06), (mid_x, y, mid_z, 0.019, 0.024)], [(0, 1), (1, 2)], coat, subdiv=2)
    k.set_part(tag + "_l", (mid_x, y, mid_z))
    k.skin("lower", [(mid_x, y, mid_z + 0.01, 0.02, 0.023), (foot_x, y, 0.06, 0.016, 0.018), (foot_x + 0.02, y, 0.022, 0.022, 0.02)], [(0, 1), (1, 2)], white, subdiv=2)
    k.skin("paw", [(foot_x + 0.015, y, 0.022, 0.024, 0.02), (foot_x + 0.055, y, 0.018, 0.022, 0.016)], [(0, 1)], white, subdiv=2)


leg("fl", 0.3, 0.07, 0.52, 0.3, 0.27, 0.3, True)
leg("fr", 0.3, -0.07, 0.52, 0.3, 0.27, 0.3, True)
leg("hl", -0.33, 0.078, 0.6, -0.43, 0.25, -0.38, False)
leg("hr", -0.33, -0.078, 0.6, -0.43, 0.25, -0.38, False)

TAIL = (-0.47, 0, 0.66)
k.set_part("tail", TAIL)
k.skin("tail", [(-0.46, 0, 0.66, 0.022, 0.022), (-0.6, 0, 0.5, 0.015, 0.015), (-0.7, 0, 0.32, 0.011, 0.011), (-0.76, 0, 0.24, 0.008, 0.008), (-0.83, 0, 0.26, 0.006, 0.006)], [(0, 1), (1, 2), (2, 3), (3, 4)], coat, subdiv=1)

# ---- coats for the stray dogs of the terraces (core/src/strays.rs): the same mesh and unwrap,
# baked again with other colours (hound_<coat>.png, sharing hound_n.png and hound_r.png)
def _ramp(m):
    return [n for n in m.node_tree.nodes if n.bl_idname == "ShaderNodeValToRGB"][0].color_ramp

def _patches(m, a, b, threshold=None, scale=None, stretch=None):
    r = _ramp(m)
    r.elements[0].color = (a[0], a[1], a[2], 1)
    r.elements[1].color = (b[0], b[1], b[2], 1)
    if threshold is not None:
        r.elements[1].position = threshold
    nodes = m.node_tree.nodes
    if scale is not None:
        [n for n in nodes if n.bl_idname == "ShaderNodeTexNoise"][0].inputs["Scale"].default_value = scale
    if stretch is not None:
        [n for n in nodes if n.bl_idname == "ShaderNodeMapping"][0].inputs["Scale"].default_value = stretch

def _plain(m, c):
    for n in m.node_tree.nodes:
        if n.bl_idname == "ShaderNodeRGB":
            n.outputs[0].default_value = (c[0], c[1], c[2], 1)

def coat_brindle():
    # a brindle lurcher-ish mongrel: dark stripes down the flanks on a dull fawn, a dark head,
    # grubby white toes
    _patches(coat, (0.10, 0.065, 0.035), (0.30, 0.20, 0.11), threshold=0.52, scale=9.0, stretch=(6.0, 6.0, 0.7))
    _plain(fawn, (0.16, 0.10, 0.06))
    _plain(white, (0.50, 0.45, 0.37))
    _plain(collar, (0.10, 0.17, 0.08))

def coat_blacktan():
    # a black-and-tan terrier cross: black over the back and head, tan on the legs and muzzle
    _patches(coat, (0.02, 0.018, 0.016), (0.035, 0.028, 0.022), threshold=0.5, scale=2.4, stretch=(1.0, 1.0, 1.0))
    _plain(fawn, (0.03, 0.026, 0.022))
    _plain(white, (0.40, 0.20, 0.07))
    _plain(collar, (0.06, 0.12, 0.38))

def coat_grey():
    # a scruffy grey: a wiry coat of steel and dirty pale grey, an old leather collar
    _patches(coat, (0.10, 0.10, 0.095), (0.16, 0.155, 0.145), threshold=0.5, scale=14.0, stretch=(3.0, 3.0, 1.0))
    _plain(fawn, (0.11, 0.105, 0.095))
    _plain(white, (0.27, 0.26, 0.24))
    _plain(collar, (0.20, 0.13, 0.07))

def coat_collie():
    # a farm's collie (core/src/town/farm.rs): black over the back with white breaking through at
    # the chest, neck and flanks, a black head, white legs and feet and muzzle, a red collar
    _patches(coat, (0.018, 0.017, 0.016), (0.62, 0.60, 0.56), threshold=0.56, scale=2.2, stretch=(1.0, 1.0, 1.6))
    _plain(fawn, (0.025, 0.022, 0.02))
    _plain(white, (0.64, 0.62, 0.58))
    _plain(collar, (0.45, 0.06, 0.05))

result = k.finish("hound", tex=512, ao_strength=0.6, variants={"brindle": coat_brindle, "blacktan": coat_blacktan, "grey": coat_grey, "collie": coat_collie}, variant_tex=512, previews=(
    ("side", (0.05, -2.4, 0.65), (0.05, 0, 0.5), 45),
    ("front", (1.9, 1.1, 0.9), (0.2, 0, 0.55), 45),
))
