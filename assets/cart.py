# A two-wheeled trap (flat cart) for a single horse, as driven about the town and lanes.
#
#   node harness/blender.mjs run assets/cart.py --port 9877
#
# Parts: body (cart, seat, shafts), wheel_l, wheel_r (pivots on the axle, so the game can spin
# them). x is forward, y is left, z is up; the origin is on the ground under the axle. The horse
# stands between the shafts with its own origin about 2.05 m ahead of the axle.
import sys, os, importlib, math
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hwm
importlib.reload(hwm)
from mathutils import Vector

scene = hwm.reset()
k = hwm.Kit(scene)
k.debug = bool(globals().get("ARGS", {}).get("debug", 0))
PI = math.pi

maroon = k.mat("maroon", (0.30, 0.03, 0.035), rough=0.45, grain=0.35, grain_scale=22, wear=0.18)
red = k.mat("red", (0.60, 0.05, 0.04), rough=0.38, wear=0.15, surf="paint_wood", grain_scale=22)
yellow = k.mat("yellow", (0.84, 0.60, 0.07), rough=0.42, wear=0.15, surf="paint_wood", grain_scale=22)
gold = k.mat("gold", (0.86, 0.62, 0.16), rough=0.36, metal=1.0, surf="metal", bevel=0.0015)
brass = k.mat("brass", (0.72, 0.52, 0.18), rough=0.33, metal=1.0, wear=0.15, surf="metal", bevel=0.002)
iron = k.mat("iron", (0.03, 0.03, 0.035), rough=0.55, metal=0.4, wear=0.3, surf="iron")
wood = k.mat("wood", (0.33, 0.20, 0.10), rough=0.7, grain=0.5, grain_scale=18)
leather = k.mat("leather", (0.10, 0.05, 0.03), rough=0.45, wear=0.2, surf="leather")
cushion = k.mat("cushion", (0.36, 0.05, 0.07), rough=0.95, wear=0.2, surf="cloth", weave=0.3, period=0.006)

R = 0.62          # wheel radius
TRACK = 0.78      # half the distance between the wheels
BED = 0.92        # top of the cart floor


def wheel(part, y):
    c = Vector((0, y, R))
    k.set_part(part, c)
    rot = (PI / 2, 0, 0)
    side = 1 if y > 0 else -1
    k.lathe("hub", [(0.035, -0.14), (0.05, -0.13), (0.075, -0.09), (0.1, -0.045), (0.105, 0.0), (0.1, 0.045), (0.075, 0.09), (0.05, 0.13), (0.035, 0.14)], c, yellow, rot=rot, segs=16)
    for z in (-0.08, 0.08):
        k.lathe("hub_band", [(0.084, z - 0.012), (0.09, z - 0.012), (0.09, z + 0.012), (0.084, z + 0.012)], c, iron, rot=rot, segs=16, closed=True)
    k.lathe("axle_cap", [(0.0, 0.0), (0.04, 0.0), (0.04, 0.03), (0.02, 0.05), (0.0, 0.052)], c + Vector((0, side * 0.14, 0)), brass, rot=(-side * PI / 2, 0, 0), segs=10)
    inner, outer = 0.09, R - 0.065
    for i in range(14):
        a = i / 14 * 2 * PI
        d = Vector((math.sin(a), 0, math.cos(a)))
        k.box("spoke", (0.032, 0.045, outer - inner), c + d * ((inner + outer) / 2), yellow, rot=(0, a, 0), bevel=0.01, taper=(0.72, 0.8))
        k.box("spoke_foot", (0.042, 0.052, 0.055), c + d * (inner + 0.03), red, rot=(0, a, 0), bevel=0.008)
    k.lathe("felloe", [(R - 0.07, -0.028), (R - 0.012, -0.028), (R - 0.012, 0.028), (R - 0.07, 0.028)], c, yellow, rot=rot, segs=32, closed=True)
    k.lathe("tyre", [(R - 0.012, -0.03), (R, -0.03), (R, 0.03), (R - 0.012, 0.03)], c, iron, rot=rot, segs=32, closed=True)
    for s in (-1, 1):
        k.lathe("lining", [(R - 0.052, s * 0.029 - 0.001), (R - 0.036, s * 0.029 - 0.001), (R - 0.036, s * 0.029 + 0.001), (R - 0.052, s * 0.029 + 0.001)], c, red, rot=rot, segs=32, closed=True)


wheel("wheel_l", TRACK)
wheel("wheel_r", -TRACK)

k.set_part("body")
# axle and springs
k.lathe("axle", [(0.026, -TRACK), (0.026, TRACK)], (0, 0, R), iron, rot=(PI / 2, 0, 0), segs=8)
for sy in (-1, 1):
    for leaf in range(4):
        half = 0.5 - leaf * 0.08
        pts = [(t * half, sy * 0.56, R + 0.05 + leaf * 0.016 + (BED - R - 0.17) * (abs(t) ** 1.6)) for t in [i / 8 - 1 for i in range(17)]]
        k.sweep("leaf", pts, [(-0.022, -0.006), (0.022, -0.006), (0.022, 0.006), (-0.022, 0.006)], iron, side=(0, 1, 0))
    k.box("spring_clip", (0.05, 0.06, 0.09), (0, sy * 0.56, R + 0.07), iron)
# the bed: a shallow tray with raked sides
k.box("floor", (1.5, 1.1, 0.04), (0.05, 0, BED - 0.02), maroon, bevel=0.006)
for sy in (-1, 1):
    k.box("bearer", (1.7, 0.06, 0.07), (0.1, sy * 0.45, BED - 0.075), yellow, bevel=0.012)
    k.box("side", (1.5, 0.025, 0.26), (0.05, sy * 0.58, BED + 0.12), maroon, rot=(-sy * 0.22, 0, 0), bevel=0.006)
    k.box("side_rail", (1.56, 0.045, 0.04), (0.05, sy * 0.61, BED + 0.25), yellow, bevel=0.01)
    k.tube("side_bead", [(-0.68, sy * 0.598, BED + 0.1), (0.78, sy * 0.598, BED + 0.1)], 0.008, gold, segs=5)
    for i in range(5):
        k.box("spindle", (0.03, 0.03, 0.24), (-0.6 + i * 0.33, sy * 0.6, BED + 0.12), yellow, rot=(-sy * 0.22, 0, 0), bevel=0.007)
    # mudguards over the wheels
    arc = [((R + 0.07) * math.sin(a), sy * TRACK, R + (R + 0.07) * math.cos(a)) for a in [(-0.5 + i / 12) * PI * 0.62 for i in range(13)]]
    k.sweep("mudguard", arc, [(-0.07, -0.006), (0.07, -0.006), (0.07, 0.006), (-0.07, 0.006)], maroon, side=(0, 1, 0))
    k.tube("guard_stay", [(0, sy * 0.62, BED + 0.24), (0, sy * TRACK, 2 * R + 0.07)], 0.008, iron, segs=5)
k.box("tailboard", (0.025, 1.14, 0.24), (-0.7, 0, BED + 0.12), maroon, rot=(0, 0.18, 0), bevel=0.006)
k.box("tail_rail", (0.04, 1.2, 0.04), (-0.72, 0, BED + 0.25), yellow, bevel=0.01)
k.box("dash", (0.025, 1.14, 0.34), (0.8, 0, BED + 0.17), maroon, rot=(0, -0.2, 0), bevel=0.006)
k.box("dash_rail", (0.04, 1.2, 0.04), (0.835, 0, BED + 0.35), yellow, bevel=0.01)
# seat with a buttoned cushion and a low back rail
k.box("seat_box", (0.42, 1.06, 0.3), (0.1, 0, BED + 0.15), maroon, bevel=0.008)
k.box("seat_cushion", (0.44, 1.02, 0.09), (0.1, 0, BED + 0.345), cushion, bevel=0.03)
for i in range(4):
    for j in range(2):
        k.lathe("button", [(0.0, 0.0), (0.012, 0.0), (0.012, 0.006), (0.0, 0.008)], (0.0 + j * 0.2, -0.36 + i * 0.24, BED + 0.39), brass, segs=6)
k.tube("seat_rail", [(-0.12, -0.52, BED + 0.4), (-0.16, -0.5, BED + 0.6), (-0.16, 0.5, BED + 0.6), (-0.12, 0.52, BED + 0.4)], 0.014, iron, segs=6)
k.box("seat_back", (0.03, 0.9, 0.12), (-0.16, 0, BED + 0.56), cushion, bevel=0.02)
k.box("footboard", (0.34, 1.0, 0.03), (0.6, 0, BED + 0.05), wood, rot=(0, -0.35, 0), bevel=0.006)
# steps either side and candle lamps on the dash
for sy in (-1, 1):
    k.tube("step_iron", [(0.45, sy * 0.6, BED - 0.05), (0.47, sy * 0.72, 0.55), (0.47, sy * 0.86, 0.5)], 0.012, iron, segs=5)
    k.box("step_plate", (0.16, 0.14, 0.012), (0.47, sy * 0.84, 0.5), iron)
    k.tube("lamp_arm", [(0.82, sy * 0.57, BED + 0.3), (0.86, sy * 0.68, BED + 0.33)], 0.008, iron, segs=5)
    k.lathe("lamp", [(0.0, 0.0), (0.035, 0.0), (0.04, 0.02), (0.045, 0.12), (0.03, 0.14), (0.04, 0.15), (0.02, 0.19), (0.0, 0.195)], (0.86, sy * 0.7, BED + 0.26), brass, segs=10)
    k.lathe("lamp_glass", [(0.042, 0.03), (0.046, 0.115)], (0.86, sy * 0.7, BED + 0.26), k.mat("lamp_glow", (0.95, 0.78, 0.4), rough=0.1, surf="glass"), segs=10)
# shafts: out from under the bed, swept up to the horse's shoulders
for sy in (-1, 1):
    pts = []
    for i in range(17):
        t = i / 16
        x = -0.3 + t * 3.45
        y = sy * (0.47 + 0.07 * math.sin(min(t * 1.6, 1.0) * PI / 2) - 0.03 * t)
        z = BED - 0.11 + 0.26 * (t ** 1.5) - 0.04 * math.sin(t * PI)
        pts.append((x, y, z))
    k.sweep("shaft", pts, [(-0.024, -0.03), (0.024, -0.03), (0.024, 0.03), (-0.024, 0.03)], yellow, side=(0, 1, 0))
    k.sweep("shaft_line", [(p[0], p[1] + sy * 0.025, p[2]) for p in pts[2:-1]], [(-0.002, -0.011), (0.002, -0.011), (0.002, 0.011), (-0.002, 0.011)], red, side=(0, 1, 0))
    k.sweep("shaft_tip", pts[-3:], [(-0.028, -0.034), (0.028, -0.034), (0.028, 0.034), (-0.028, 0.034)], iron, side=(0, 1, 0))
    k.lathe("tug_stop", [(0.0, 0.0), (0.02, 0.0), (0.02, 0.05), (0.0, 0.06)], (pts[11][0], pts[11][1] + sy * 0.028, pts[11][2]), iron, rot=(-sy * PI / 2, 0, 0), segs=6)
k.box("shaft_bar", (0.06, 1.0, 0.05), (0.92, 0, BED - 0.1), yellow, bevel=0.01)
k.box("whip_socket", (0.03, 0.03, 0.12), (0.8, -0.5, BED + 0.4), iron)
k.tube("whip", [(0.8, -0.5, BED + 0.4), (0.74, -0.5, BED + 1.2), (0.6, -0.46, BED + 1.75), (0.42, -0.4, BED + 1.9)], 0.007, leather, segs=5)

result = k.finish("cart", tex=1024, maps_view=(("wheel", (1.9, -2.6, 1.3), (0.4, -0.5, 0.8), 50), ("side", (0.9, -5.2, 1.5), (0.9, 0, 0.9), 40)), maps_res=(1000, 750), previews=(
    ("side", (0.9, -5.2, 1.5), (0.9, 0, 0.9), 40),
    ("front", (4.4, 2.6, 2.0), (0.6, 0, 0.9), 40),
    ("back", (-3.2, 2.2, 1.9), (0.3, 0, 0.9), 40),
))
