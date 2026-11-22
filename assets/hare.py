# A brown hare, in rigid parts for a bounding run: body, head (with ears), fl, fr, hl, hr.
#
#   node harness/blender.mjs run assets/hare.py --port 9877
import sys, os, importlib, math
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hwm, shapes
importlib.reload(hwm)
importlib.reload(shapes)

scene = hwm.reset()
k = hwm.Kit(scene)
PI = math.pi

fur = k.mat("fur", (0.42, 0.32, 0.21), rough=0.75, wear=0.3, surf="fur", bump=1.5)
belly = k.mat("belly", (0.8, 0.75, 0.66), rough=0.85, surf="fur", bump=1.5)
dark = k.mat("dark", (0.04, 0.035, 0.03), rough=0.25, surf="skin")

k.set_part("body")
shapes.loft(k, "trunk", [(-0.2, 0.15, 0.02, 0.03, 0.9), (-0.15, 0.155, 0.07, 0.09, 0.8), (-0.04, 0.165, 0.075, 0.1, 0.8), (0.08, 0.155, 0.06, 0.08, 0.8), (0.16, 0.16, 0.03, 0.045, 0.9)], fur, n=10)
k.lathe("scut", [(0.0, -0.03), (0.025, -0.015), (0.03, 0.01), (0.0, 0.03)], (-0.2, 0, 0.17), belly, rot=(0, 0.6, 0), segs=8)

HEAD = (0.14, 0, 0.19)
k.set_part("head", HEAD)
k.skin("skull", [(0.14, 0, 0.2, 0.04, 0.045), (0.22, 0, 0.215, 0.036, 0.04), (0.275, 0, 0.2, 0.02, 0.022)], [(0, 1), (1, 2)], fur, subdiv=2)
k.lathe("nose", [(0.0, -0.008), (0.008, 0.0), (0.0, 0.008)], (0.278, 0, 0.202), dark, rot=(0, PI / 2, 0), segs=6)
for sy in (-1, 1):
    k.lathe("eye", [(0.0, -0.01), (0.009, -0.006), (0.011, 0.0), (0.009, 0.006), (0.0, 0.01)], (0.225, sy * 0.034, 0.228), dark, segs=8)
    k.skin("ear", [(0.17, sy * 0.022, 0.245, 0.016, 0.01), (0.14, sy * 0.03, 0.33, 0.02, 0.008), (0.115, sy * 0.034, 0.4, 0.009, 0.005)], [(0, 1), (1, 2)], fur, subdiv=2)
    k.skin("ear_tip", [(0.122, sy * 0.033, 0.385, 0.011, 0.006), (0.113, sy * 0.034, 0.405, 0.007, 0.004)], [(0, 1)], dark, subdiv=1)

for tag, sy in (("fl", 1), ("fr", -1)):
    k.set_part(tag, (0.1, sy * 0.04, 0.12))
    k.skin("foreleg", [(0.1, sy * 0.04, 0.13, 0.022, 0.026), (0.11, sy * 0.04, 0.05, 0.012, 0.014), (0.13, sy * 0.04, 0.012, 0.013, 0.011)], [(0, 1), (1, 2)], fur, subdiv=2)
for tag, sy in (("hl", 1), ("hr", -1)):
    k.set_part(tag, (-0.12, sy * 0.05, 0.14))
    k.skin("haunch", [(-0.12, sy * 0.05, 0.15, 0.04, 0.06), (-0.04, sy * 0.055, 0.07, 0.024, 0.03), (-0.14, sy * 0.055, 0.02, 0.015, 0.013), (-0.03, sy * 0.055, 0.012, 0.016, 0.01)], [(0, 1), (1, 2), (2, 3)], fur, subdiv=2)

result = k.finish("hare", tex=256, ao_strength=0.6, previews=(
    ("side", (0.03, -0.95, 0.24), (0.03, 0, 0.18), 45),
))
