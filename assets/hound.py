# A greyhound-type running dog (a lurcher, near enough), in rigid parts for a gallop:
# body, neck, head, {fl,fr,hl,hr}_{u,l}, tail. About 0.7 m at the shoulder.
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

result = k.finish("hound", tex=512, ao_strength=0.6, previews=(
    ("side", (0.05, -2.4, 0.65), (0.05, 0, 0.5), 45),
    ("front", (1.9, 1.1, 0.9), (0.2, 0, 0.55), 45),
))
