# The player's home: an open-lot (bow-top) wagon, with its hearth beside it.
#
#   node harness/blender.mjs run assets/vardo.py --port 9877
#
# Writes game/assets/vardo.{png,hwm,json} and previews to assets/out/vardo_*.png.
# x is forward (the shafts), y is left, z is up; the ground is z = 0. Units are metres.
import sys, os, importlib, math, random
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hwm
importlib.reload(hwm)
from mathutils import Vector

scene = hwm.reset()
k = hwm.Kit(scene)
k.debug = bool(globals().get("ARGS", {}).get("debug", 0))
rnd = random.Random(7)
PI = math.pi

# ---- paint and materials
maroon = k.mat("maroon", (0.30, 0.03, 0.035), rough=0.45, grain=0.35, grain_scale=22, wear=0.18)
red = k.mat("red", (0.60, 0.05, 0.04), rough=0.38, wear=0.15, surf="paint_wood", grain_scale=22)
yellow = k.mat("yellow", (0.84, 0.60, 0.07), rough=0.42, wear=0.15, surf="paint_wood", grain_scale=22)
cream = k.mat("cream", (0.84, 0.78, 0.60), rough=0.55, wear=0.1, surf="paint_wood", grain_scale=22)
green = k.mat("canvas", (0.055, 0.17, 0.085), rough=0.95, wear=0.35)
lining = k.mat("lining", (0.80, 0.72, 0.55), rough=0.95, wear=0.2, surf="cloth", period=0.008)
gold = k.mat("gold", (0.86, 0.62, 0.16), rough=0.36, metal=1.0, surf="metal", bevel=0.0015)        # gilt
brass = k.mat("brass", (0.72, 0.52, 0.18), rough=0.33, metal=1.0, wear=0.15, surf="metal", bevel=0.002)
iron = k.mat("iron", (0.03, 0.03, 0.035), rough=0.55, metal=0.4, wear=0.3, surf="iron")       # blacked, rusting where worn
steel = k.mat("steel", (0.55, 0.57, 0.58), rough=0.35, metal=1.0, wear=0.25, surf="metal")
wood = k.mat("wood", (0.33, 0.20, 0.10), rough=0.7, grain=0.5, grain_scale=18)
velvet = k.mat("velvet", (0.42, 0.03, 0.07), rough=1.0, wear=0.25, surf="cloth", weave=0.08, period=0.006)
glass = k.mat("glass", (0.07, 0.11, 0.14), rough=0.06, surf="glass")
quilt_a = k.mat("quilt_a", (0.55, 0.08, 0.10), rough=0.95, surf="cloth", weave=0.4, period=0.008)
quilt_b = k.mat("quilt_b", (0.10, 0.22, 0.42), rough=0.95, surf="cloth", weave=0.4, period=0.008)
white = k.mat("linen", (0.88, 0.86, 0.80), rough=0.88, surf="cloth", weave=0.3, period=0.006)
stone = k.mat("stone", (0.36, 0.34, 0.31), rough=0.95, wear=0.3)
char = k.mat("char", (0.02, 0.018, 0.016), rough=1.0)
leather = k.mat("leather", (0.16, 0.08, 0.04), rough=0.5, wear=0.2, surf="leather")

FLOOR = 1.05                  # top of the floor
L0, L1 = -1.6, 1.6            # body, back to front
WF, WT = 0.72, 0.95           # half width at the floor and at the top of the sides
SIDE_H = 0.75
ZS = FLOOR + SIDE_H           # where the bows spring from
BOW_H = 1.15
LEAN = math.atan((WT - WF) / SIDE_H)
POSTS = [L0 + 0.05 + i * (L1 - L0 - 0.1) / 6 for i in range(7)]


def bow(scale=1.0, n=20, drop=0.0, width=WT):
    """Cross-section of the roof: (y, z) points from the right side over to the left."""
    pts = []
    if drop:
        pts.append((-(width * scale), ZS - drop))
    for i in range(n + 1):
        a = i / n * PI
        y = -math.cos(a)
        y = math.copysign(abs(y) ** 0.8, y) * width * scale
        z = ZS + (math.sin(a) ** 0.85) * BOW_H * scale
        pts.append((y, z))
    if drop:
        pts.append((width * scale, ZS - drop))
    return pts


# ---- the bed: floor boards on two long summers
k.box("floor", (L1 - L0, 2 * WF, 0.05), (0, 0, FLOOR - 0.025), maroon, bevel=0.004)
for sy in (-1, 1):
    k.box("summer", (L1 - L0 + 0.1, 0.075, 0.1), (0, sy * 0.45, FLOOR - 0.1), yellow, bevel=0.012)
for x in (-1.45, -0.5, 0.5, 1.45):
    k.box("bearer", (0.06, 2 * WF, 0.06), (x, 0, FLOOR - 0.08), yellow, bevel=0.008)
# rag rug
for i in range(9):
    k.box("rug", (0.11, 0.8, 0.012), (-0.35 + i * 0.11, 0, FLOOR + 0.006), [quilt_a, cream, quilt_b][i % 3])

# ---- sides: chamfered standards, matchboard panels, rails and gilded scrollwork
for sy in (-1, 1):
    rot = (-sy * LEAN, 0, 0)
    up = Vector((0, sy * math.sin(LEAN), math.cos(LEAN)))
    out = Vector((0, sy * math.cos(LEAN), -math.sin(LEAN)))
    base = Vector((0, sy * WF, FLOOR))
    slant = SIDE_H / math.cos(LEAN)
    for i, x in enumerate(POSTS):
        c = base + Vector((x, 0, 0)) + up * (slant / 2) + out * 0.012
        k.box("standard", (0.055, 0.055, slant), c, yellow, rot=rot, bevel=0.014)
        # carved notches picked out in red
        for t in (0.22, 0.5, 0.78):
            k.box("notch", (0.06, 0.012, 0.05), base + Vector((x, 0, 0)) + up * (slant * t) + out * 0.04, red, rot=rot, bevel=0.004)
    for i in range(6):
        x0, x1 = POSTS[i] + 0.03, POSTS[i + 1] - 0.03
        n = 5
        w = (x1 - x0) / n
        for j in range(n):
            c = base + Vector((x0 + (j + 0.5) * w, 0, 0)) + up * (slant / 2)
            k.box("board", (w - 0.002, 0.018, slant - 0.06), c, maroon, rot=rot, bevel=0.005)
        # an S-scroll in gilt on each panel
        cx = (x0 + x1) / 2
        for half in (-1, 1):
            pts = []
            for q in range(30):
                t = q / 29
                r = 0.105 * (1 - 0.78 * t)
                a = half * (t * 2.3 * PI) + (PI / 2 if half > 0 else -PI / 2)
                u = half * 0.085 * 0 + r * math.cos(a)
                v = half * 0.105 + r * math.sin(a) * 1.0 - half * 0.105 * (1 - 0) * 0 
                pts.append(base + Vector((cx + u * (1 if sy > 0 else -1), 0, 0)) + up * (slant * 0.5 + half * 0.1 + r * math.sin(a) - half * 0.105) + out * 0.014)
            k.tube("scroll", pts, 0.0075, gold, segs=5)
        for (du, dv) in ((-0.14, 0.2), (0.14, -0.2), (-0.14, -0.2), (0.14, 0.2)):
            k.lathe("stud", [(0.0, 0.0), (0.014, 0.002), (0.012, 0.008), (0.0, 0.011)], base + Vector((cx + du, 0, 0)) + up * (slant * 0.5 + dv) + out * 0.009, gold, rot=(-sy * (PI / 2 + LEAN) + (PI if sy < 0 else 0), 0, 0), segs=8)
    # rails
    k.box("bottom_rail", (L1 - L0, 0.05, 0.06), base + up * 0.03 + out * 0.02, yellow, rot=rot, bevel=0.012)
    k.box("top_rail", (L1 - L0 + 0.06, 0.07, 0.07), base + up * (slant - 0.02) + out * 0.03, yellow, rot=rot, bevel=0.016)
    k.tube("bead", [base + Vector((L0, 0, 0)) + up * (slant - 0.085) + out * 0.03, base + Vector((L1, 0, 0)) + up * (slant - 0.085) + out * 0.03], 0.009, red, segs=6)
    k.tube("bead", [base + Vector((L0, 0, 0)) + up * 0.085 + out * 0.03, base + Vector((L1, 0, 0)) + up * 0.085 + out * 0.03], 0.007, gold, segs=6)

# ---- the bows and the canvas sheet stretched over them
sec = [(-0.02, -0.01), (0.02, -0.01), (0.02, 0.01), (-0.02, 0.01)]
for x in POSTS:
    k.sweep("bow", [(x, y, z) for (y, z) in bow(0.985)], sec, cream, side=(1, 0, 0))
for (y, z) in [bow(0.975)[5], bow(0.975)[15], bow(0.975)[10]]:
    k.box("purlin", (L1 - L0, 0.03, 0.018), (0, y, z), cream)
stations = []
x = L0 - 0.26
while x <= L1 + 0.42 + 1e-6:
    stations.append(x)
    x += 0.1325
rows = []
for x in stations:
    # the sheet sags a touch between the bows
    near = min(abs(x - p) for p in POSTS)
    span = (POSTS[1] - POSTS[0]) / 2
    sag = 1.0 - 0.014 * math.sin(min(near / span, 1.0) * PI / 2) ** 2 if L0 <= x <= L1 else 1.0 - 0.006
    rows.append([(x, y * 1.0, ZS + (z - ZS) * sag if z > ZS else z) for (y, z) in bow(1.012, n=26, drop=0.07, width=WT + 0.012)])
k.grid("canvas", rows, green, thickness=0.012, mat_inner=lining)
for xe, col in ((stations[0], yellow), (stations[-1], yellow)):
    k.tube("piping", [(xe, y, z) for (y, z) in bow(1.02, n=26, drop=0.07, width=WT + 0.014)], 0.017, col, segs=6)
    k.tube("piping2", [(xe + (0.03 if xe < 0 else -0.03), y, z) for (y, z) in bow(1.024, n=26, drop=0.07, width=WT + 0.014)], 0.008, red, segs=5)
# lashing down the canvas along each side
for sy in (-1, 1):
    for i in range(12):
        x = L0 + 0.15 + i * 0.265
        k.tube("lash", [(x, sy * (WT + 0.03), ZS - 0.05), (x + 0.02, sy * (WT + 0.045), ZS - 0.16)], 0.004, cream, segs=4)
        k.lathe("hook", [(0.0, 0.0), (0.012, 0.0), (0.012, 0.01), (0.0, 0.012)], (x + 0.02, sy * (WT + 0.04), ZS - 0.17), brass, rot=(sy * -PI / 2, 0, 0), segs=6)

# ---- back wall: boarded, with a shuttered window, horseshoe and the cratch below
prof = bow(0.97, n=24)
back = [(L0, y, z) for (y, z) in prof] + [(L0, WF * 0.99, FLOOR), (L0, -WF * 0.99, FLOOR)]
k.mesh("back_out", back, [list(range(len(back)))[::-1]], maroon)
k.mesh("back_in", [(L0 + 0.02, y, z) for (_, y, z) in back], [list(range(len(back)))], cream)
for i in range(-9, 10):
    y = i * 0.1
    top = ZS + BOW_H * 0.97 * (1 - (abs(y) / (WT * 0.97)) ** 2.2) ** 0.55 if abs(y) < WT * 0.95 else ZS
    k.box("groove", (0.006, 0.006, max(top - FLOOR - 0.06, 0.1)), (L0 - 0.002, y, FLOOR + (top - FLOOR) / 2), iron)
wz = ZS + 0.42
for (dy, dz, sy_, sz_) in ((0, 0.21, 0.5, 0.045), (0, -0.21, 0.5, 0.045), (0.23, 0, 0.045, 0.42), (-0.23, 0, 0.045, 0.42), (0, 0, 0.03, 0.4), (0, 0, 0.44, 0.03)):
    k.box("win_frame", (0.05, sy_, sz_), (L0 - 0.02, dy, wz + dz), yellow, bevel=0.008)
k.box("win_glass", (0.01, 0.42, 0.38), (L0 - 0.012, 0, wz), glass)
k.box("win_sill", (0.08, 0.6, 0.035), (L0 - 0.04, 0, wz - 0.245), yellow, bevel=0.008)
for sy in (-1, 1):
    # shutters folded back, with louvres
    k.box("shutter", (0.025, 0.22, 0.42), (L0 - 0.03, sy * 0.37, wz), red, bevel=0.006)
    for j in range(6):
        k.box("louvre", (0.03, 0.17, 0.02), (L0 - 0.04, sy * 0.37, wz - 0.16 + j * 0.064), yellow, rot=(0, 0.5, 0))
    k.lathe("hinge", [(0.012, -0.05), (0.012, 0.05)], (L0 - 0.03, sy * 0.262, wz + 0.12), brass, segs=6)
    k.lathe("hinge", [(0.012, -0.05), (0.012, 0.05)], (L0 - 0.03, sy * 0.262, wz - 0.12), brass, segs=6)
shoe = [(L0 - 0.03, 0.13 * math.cos(a), wz + 0.5 + 0.15 * math.sin(a)) for a in [(-0.25 + i / 14 * 1.5) * PI for i in range(15)]]
k.sweep("horseshoe", shoe, [(-0.008, -0.02), (0.008, -0.02), (0.008, 0.02), (-0.008, 0.02)], gold, side=(1, 0, 0))
# cratch: the slatted rack, strapped up against the back
for (dy, dz, sy_, sz_) in ((0, 0.0, 1.36, 0.045), (0, 0.6, 1.36, 0.045), (0.66, 0.3, 0.045, 0.64), (-0.66, 0.3, 0.045, 0.64)):
    k.box("cratch", (0.035, sy_, sz_), (L0 - 0.07, dy, FLOOR + 0.05 + dz), yellow, rot=(0, -0.08, 0), bevel=0.008)
for j in range(9):
    k.box("cratch_slat", (0.02, 0.035, 0.58), (L0 - 0.07, -0.56 + j * 0.14, FLOOR + 0.35), red, rot=(0, -0.08, 0), bevel=0.005)
for sy in (-1, 1):
    k.box("strap", (0.012, 0.035, 0.3), (L0 - 0.085, sy * 0.4, FLOOR + 0.72), leather)
    k.box("buckle", (0.016, 0.045, 0.04), (L0 - 0.09, sy * 0.4, FLOOR + 0.76), brass)
# pan box slung under the back
k.box("pan_box", (0.62, 1.0, 0.36), (L0 + 0.36, 0, FLOOR - 0.33), maroon, bevel=0.01)
for (dx, dz) in ((0.0, 0.16), (0.0, -0.16)):
    k.box("pan_edge", (0.64, 1.02, 0.03), (L0 + 0.36, 0, FLOOR - 0.33 + dz), yellow, bevel=0.006)
k.box("hasp", (0.015, 0.06, 0.09), (L0 + 0.04, 0, FLOOR - 0.3), brass)

# ---- the open front: footboard, crown board, wing boards and tied-back curtains
k.box("footboard", (0.5, 2 * WF + 0.16, 0.04), (L1 + 0.24, 0, FLOOR - 0.02), maroon, bevel=0.008)
k.box("foot_edge", (0.035, 2 * WF + 0.2, 0.06), (L1 + 0.49, 0, FLOOR - 0.02), yellow, bevel=0.012)
for sy in (-1, 1):
    # carved brackets under the footboard
    k.mesh("bracket", [(L1, sy * (WF - 0.02), FLOOR - 0.04), (L1 + 0.42, sy * (WF - 0.02), FLOOR - 0.04), (L1, sy * (WF - 0.02), FLOOR - 0.34),
                       (L1, sy * (WF + 0.02), FLOOR - 0.04), (L1 + 0.42, sy * (WF + 0.02), FLOOR - 0.04), (L1, sy * (WF + 0.02), FLOOR - 0.34)],
           [(0, 1, 2), (5, 4, 3), (0, 3, 4, 1), (1, 4, 5, 2), (2, 5, 3, 0)], yellow)
    # wing boards either side of the opening
    k.box("wing", (0.03, 0.26, SIDE_H / math.cos(LEAN)), Vector((L1 - 0.01, sy * (WF - 0.13), FLOOR)) + Vector((0, sy * math.sin(LEAN), math.cos(LEAN))) * (SIDE_H / math.cos(LEAN) / 2), maroon, rot=(-sy * LEAN, 0, 0), bevel=0.006)
    k.box("wing_cap", (0.05, 0.3, 0.05), (L1 - 0.01, sy * (WT - 0.14), ZS), yellow, bevel=0.012)
k.box("front_board", (0.03, 2 * WF, 0.3), (L1 - 0.01, 0, FLOOR + 0.15), maroon, bevel=0.006)
k.box("front_cap", (0.05, 2 * WF + 0.04, 0.045), (L1 - 0.01, 0, FLOOR + 0.31), yellow, bevel=0.01)
k.sweep("crown", [(L1 + 0.02, y, z) for (y, z) in bow(0.975, n=24)], [(-0.015, -0.16), (0.015, -0.16), (0.015, 0.0), (-0.015, 0.0)], red, side=(1, 0, 0))
k.tube("crown_bead", [(L1 + 0.04, y, z) for (y, z) in bow(0.84, n=24)][2:-2], 0.01, gold, segs=5)
for i in range(1, 12):
    y, z = bow(0.9, n=12)[i]
    k.lathe("crown_stud", [(0.0, 0.0), (0.02, 0.003), (0.016, 0.012), (0.0, 0.016)], (L1 + 0.035, y, z), gold, rot=(0, PI / 2, 0), segs=8)
for sy in (-1, 1):
    rows = []
    for i in range(15):
        t = i / 14
        z = ZS + 0.98 - t * 1.62
        gather = 1.0 - 0.8 * math.exp(-((t - 0.62) / 0.14) ** 2)
        width = (0.5 - 0.12 * t) * gather + 0.06
        edge = WT * 0.93 * (1 - 0.35 * max(0.0, (z - ZS) / BOW_H) ** 2.2)
        row = []
        for j in range(13):
            s = j / 12
            y = sy * (edge - s * width)
            row.append((L1 - 0.06 + 0.028 * math.sin(s * 7 * PI) * (0.5 + gather), y, z))
        rows.append(row)
    k.grid("curtain", rows, velvet, thickness=0.006)
    k.tube("tieback", [(L1 - 0.06 + 0.05 * math.cos(a), sy * (WT * 0.9 - 0.06) + 0.05 * math.sin(a) * 0.6, ZS - 0.02) for a in [i / 10 * 2 * PI for i in range(11)]], 0.009, gold, segs=5)

# ---- inside: bed across the back, cupboard doors under it, stove and chest
k.box("bed_base", (0.85, 2 * WF + 0.2, 0.55), (L0 + 0.47, 0, FLOOR + 0.275), maroon, bevel=0.008)
for sy in (-1, 1):
    k.box("cup_door", (0.02, 0.5, 0.4), (L0 + 0.905, sy * 0.3, FLOOR + 0.27), red, bevel=0.006)
    k.box("cup_panel", (0.024, 0.38, 0.28), (L0 + 0.905, sy * 0.3, FLOOR + 0.27), cream, bevel=0.006)
    k.lathe("cup_knob", [(0.0, 0.0), (0.014, 0.0), (0.02, 0.018), (0.0, 0.026)], (L0 + 0.92, sy * 0.08, FLOOR + 0.27), brass, rot=(0, PI / 2, 0), segs=8)
k.box("mattress", (0.82, 2 * WF + 0.26, 0.14), (L0 + 0.46, 0, FLOOR + 0.62), white, bevel=0.03)
for i in range(6):
    for j in range(8):
        k.box("quilt", (0.133, 0.19, 0.03), (L0 + 0.12 + i * 0.134, -0.67 + j * 0.191, FLOOR + 0.7), [quilt_a, quilt_b, cream, velvet][(i * 3 + j * 5) % 4], bevel=0.008)
for sy in (-1, 1):
    k.box("pillow", (0.3, 0.5, 0.12), (L0 + 0.2, sy * 0.36, FLOOR + 0.77), white, bevel=0.045, rot=(0, -0.25, 0))
# the stove, with its pipe going out through the roof
sx, sy0 = 0.35, 0.5
k.lathe("stove", [(0.0, 0.0), (0.15, 0.0), (0.17, 0.04), (0.16, 0.42), (0.18, 0.46), (0.14, 0.5), (0.0, 0.5)], (sx, sy0, FLOOR + 0.12), iron, segs=14)
for a in (0.4, 2.5, 4.6):
    k.box("stove_leg", (0.025, 0.025, 0.13), (sx + 0.13 * math.cos(a), sy0 + 0.13 * math.sin(a), FLOOR + 0.065), iron)
k.box("stove_door", (0.02, 0.14, 0.14), (sx - 0.165, sy0, FLOOR + 0.34), iron, bevel=0.004)
k.box("stove_glow", (0.012, 0.09, 0.05), (sx - 0.172, sy0, FLOOR + 0.34), k.mat("ember", (0.9, 0.35, 0.05), rough=0.9))
k.box("hearth", (0.5, 0.45, 0.02), (sx, sy0, FLOOR + 0.01), steel)
top_z = ZS + BOW_H * 0.8
k.tube("flue", [(sx, sy0, FLOOR + 0.6), (sx, sy0, top_z - 0.2), (sx, sy0 + 0.08, top_z + 0.1), (sx, sy0 + 0.08, top_z + 0.55)], 0.045, iron, segs=10)
k.lathe("cowl", [(0.05, 0.0), (0.11, 0.03), (0.0, 0.14)], (sx, sy0 + 0.08, top_z + 0.55), iron, segs=10)
k.lathe("flue_collar", [(0.05, 0.0), (0.1, 0.0), (0.1, 0.02), (0.05, 0.03)], (sx, sy0 + 0.07, top_z + 0.02), brass, segs=12)
# chest of drawers opposite, with china on it
k.box("chest", (0.75, 0.36, 0.72), (0.2, -0.5, FLOOR + 0.36), maroon, bevel=0.008)
for j in range(3):
    k.box("drawer", (0.68, 0.02, 0.19), (0.2, -0.315, FLOOR + 0.13 + j * 0.225), red, bevel=0.006)
    for dx in (-0.2, 0.2):
        k.lathe("knob", [(0.0, 0.0), (0.012, 0.0), (0.018, 0.016), (0.0, 0.022)], (0.2 + dx, -0.3, FLOOR + 0.13 + j * 0.225), brass, rot=(-PI / 2, 0, 0), segs=8)
for i, (dx, c) in enumerate(((-0.22, white), (0.0, quilt_b), (0.22, white))):
    k.lathe("plate", [(0.0, 0.0), (0.05, 0.0), (0.09, 0.012), (0.085, 0.016), (0.05, 0.006), (0.0, 0.006)], (0.2 + dx, -0.62, FLOOR + 0.85), c, rot=(PI / 2 - 0.25, 0, 0), segs=14)
k.box("mirror_frame", (0.3, 0.02, 0.4), (-0.35, -WF - 0.1, ZS + 0.28), gold, bevel=0.01, rot=(LEAN * 0.8, 0, 0))
k.box("mirror", (0.24, 0.022, 0.34), (-0.35, -WF - 0.097, ZS + 0.28), steel, rot=(LEAN * 0.8, 0, 0))

# ---- wheels
def wheel(x, y, r, spokes, phase=0.0):
    c = Vector((x, y, r))
    rot = (PI / 2, 0, 0)
    side = 1 if y > 0 else -1
    k.lathe("hub", [(0.035, -0.15), (0.05, -0.14), (0.075, -0.1), (0.1, -0.05), (0.105, 0.0), (0.1, 0.05), (0.075, 0.1), (0.05, 0.14), (0.035, 0.15)], c, yellow, rot=rot, segs=16)
    for z in (-0.085, 0.085):
        k.lathe("hub_band", [(0.084, z - 0.012), (0.09, z - 0.012), (0.09, z + 0.012), (0.084, z + 0.012)], c, iron, rot=rot, segs=16, closed=True)
    k.lathe("axle_cap", [(0.0, 0.0), (0.04, 0.0), (0.04, 0.03), (0.02, 0.05), (0.0, 0.052)], c + Vector((0, side * 0.15, 0)), brass, rot=(-side * PI / 2, 0, 0), segs=10)
    inner, outer = 0.09, r - 0.07
    for i in range(spokes):
        a = phase + i / spokes * 2 * PI
        d = Vector((math.sin(a), 0, math.cos(a)))
        k.box("spoke", (0.036, 0.05, outer - inner), c + d * ((inner + outer) / 2), yellow, rot=(0, a, 0), bevel=0.011, taper=(0.72, 0.8))
        k.box("spoke_foot", (0.046, 0.058, 0.06), c + d * (inner + 0.03), red, rot=(0, a, 0), bevel=0.008)
    k.lathe("felloe", [(r - 0.078, -0.032), (r - 0.012, -0.032), (r - 0.012, 0.032), (r - 0.078, 0.032)], c, yellow, rot=rot, segs=32, closed=True)
    k.lathe("tyre", [(r - 0.012, -0.034), (r, -0.034), (r, 0.034), (r - 0.012, 0.034)], c, iron, rot=rot, segs=32, closed=True)
    for s in (-1, 1):
        k.lathe("lining", [(r - 0.058, s * 0.033 - 0.001), (r - 0.04, s * 0.033 - 0.001), (r - 0.04, s * 0.033 + 0.001), (r - 0.058, s * 0.033 + 0.001)], c, red, rot=rot, segs=32, closed=True)

REAR_X, FRONT_X, RR, FR = -0.92, 1.02, 0.6, 0.43
for sy in (-1, 1):
    wheel(REAR_X, sy * 0.9, RR, 14, phase=0.1 * sy)
    wheel(FRONT_X, sy * 0.7, FR, 12, phase=0.2 + 0.1 * sy)

# ---- underworks: axles, leaf springs, the lock (turntable) and brake
k.box("rear_axle_bed", (0.1, 1.5, 0.1), (REAR_X, 0, RR + 0.06), yellow, bevel=0.014)
k.lathe("rear_axle", [(0.028, -0.92), (0.028, 0.92)], (REAR_X, 0, RR), iron, rot=(PI / 2, 0, 0), segs=8)
k.box("front_axle_bed", (0.1, 1.2, 0.1), (FRONT_X, 0, FR + 0.06), yellow, bevel=0.014)
k.lathe("front_axle", [(0.026, -0.72), (0.026, 0.72)], (FRONT_X, 0, FR), iron, rot=(PI / 2, 0, 0), segs=8)
for (ax, zr, top) in ((REAR_X, RR + 0.13, FLOOR - 0.15), (FRONT_X, FR + 0.13, FLOOR - 0.25)):
    for sy in (-1, 1):
        for leaf in range(4):
            half = 0.46 - leaf * 0.075
            pts = [(ax + t * half, sy * 0.52, zr + 0.03 + leaf * 0.016 + (top - zr - 0.12) * (abs(t) ** 1.6)) for t in [i / 8 - 1 for i in range(17)]]
            k.sweep("leaf", pts, [(-0.022, -0.006), (0.022, -0.006), (0.022, 0.006), (-0.022, 0.006)], iron, side=(0, 1, 0))
        k.box("spring_clip", (0.05, 0.06, 0.1), (ax, sy * 0.52, zr + 0.05), iron)
k.lathe("lock_ring", [(0.4, -0.012), (0.46, -0.012), (0.46, 0.012), (0.4, 0.012)], (FRONT_X, 0, FLOOR - 0.2), iron, segs=28, closed=True)
k.lathe("lock_ring2", [(0.4, -0.012), (0.46, -0.012), (0.46, 0.012), (0.4, 0.012)], (FRONT_X, 0, FLOOR - 0.228), iron, segs=28, closed=True)
k.lathe("king_pin", [(0.02, 0.0), (0.02, 0.34)], (FRONT_X, 0, FR + 0.1), iron, segs=8)
for sy in (-1, 1):
    k.box("fore_carriage", (1.0, 0.06, 0.07), (FRONT_X + 0.12, sy * 0.3, FLOOR - 0.27), yellow, bevel=0.01)
k.box("splinter_bar", (0.07, 1.25, 0.07), (FRONT_X + 0.62, 0, FLOOR - 0.3), yellow, bevel=0.012)
# brake: blocks on the rear tyres worked by a wheel at the front
for sy in (-1, 1):
    k.box("brake_block", (0.09, 0.07, 0.16), (REAR_X + RR + 0.06, sy * 0.9, RR + 0.05), wood, rot=(0, 0.2, 0), bevel=0.01)
k.lathe("brake_bar", [(0.018, -0.95), (0.018, 0.95)], (REAR_X + RR + 0.1, 0, RR + 0.1), iron, rot=(PI / 2, 0, 0), segs=6)
k.tube("brake_rod", [(REAR_X + RR + 0.1, WF + 0.05, RR + 0.1), (L1 + 0.3, WF + 0.1, FLOOR - 0.12)], 0.01, iron, segs=5)
k.lathe("brake_wheel", [(0.11, -0.012), (0.13, -0.012), (0.13, 0.012), (0.11, 0.012)], (L1 + 0.34, WF + 0.16, FLOOR + 0.02), brass, rot=(PI / 2, 0, 0), segs=14, closed=True)
for a in (0, PI / 3, 2 * PI / 3):
    k.box("brake_wheel_spoke", (0.24, 0.012, 0.012), (L1 + 0.34, WF + 0.16, FLOOR + 0.02), brass, rot=(0, a, 0))

# ---- shafts resting on the grass, and the steps
for sy in (-1, 1):
    pts = [(FRONT_X + 0.62 + t * 2.75, sy * (0.4 + 0.06 * math.sin(t * PI)), (FLOOR - 0.3) * (1 - t) ** 1.25 + 0.07 + 0.1 * math.sin(t * PI)) for t in [i / 14 for i in range(15)]]
    k.sweep("shaft", pts, [(-0.026, -0.032), (0.026, -0.032), (0.026, 0.032), (-0.026, 0.032)], yellow, side=(0, 1, 0))
    k.sweep("shaft_line", [(p[0], p[1] + sy * 0.027, p[2]) for p in pts[1:-1]], [(-0.002, -0.012), (0.002, -0.012), (0.002, 0.012), (-0.002, 0.012)], red, side=(0, 1, 0))
    k.sweep("shaft_tip", pts[-3:], [(-0.03, -0.036), (0.03, -0.036), (0.03, 0.036), (-0.03, 0.036)], iron, side=(0, 1, 0))
    k.lathe("tug_stop", [(0.0, 0.0), (0.02, 0.0), (0.02, 0.05), (0.0, 0.06)], (pts[9][0], pts[9][1] + sy * 0.03, pts[9][2]), iron, rot=(-sy * PI / 2, 0, 0), segs=6)
k.box("shaft_stay", (0.05, 0.9, 0.05), (FRONT_X + 1.15, 0, 0.62), yellow, bevel=0.01)
step_top, step_bot = Vector((L1 + 0.5, 0, FLOOR - 0.04)), Vector((L1 + 1.15, 0, 0.02))
run = step_bot - step_top
for sy in (-1, 1):
    k.box("stringer", (run.length, 0.035, 0.11), (step_top + step_bot) / 2 + Vector((0, sy * 0.3, 0)), yellow, rot=(0, math.atan2(-run.z, run.x), 0), bevel=0.01)
for i in range(4):
    p = step_top + run * ((i + 0.6) / 4.4)
    k.box("tread", (0.2, 0.6, 0.03), p, red, bevel=0.008)
    k.box("tread_nose", (0.02, 0.62, 0.035), p + Vector((0.1, 0, 0)), yellow, bevel=0.006)

# ---- lamp, harness on the shaft, and bits hanging off the wagon
lz = ZS + 0.25
k.tube("lamp_bracket", [(L1 + 0.02, -WT * 0.92, lz + 0.3), (L1 + 0.28, -WT * 0.92, lz + 0.34), (L1 + 0.3, -WT * 0.92, lz + 0.24)], 0.008, iron, segs=5)
k.lathe("lamp", [(0.0, 0.0), (0.06, 0.0), (0.065, 0.03), (0.04, 0.05), (0.05, 0.06), (0.055, 0.17), (0.04, 0.19), (0.06, 0.2), (0.03, 0.24), (0.0, 0.245)], (L1 + 0.3, -WT * 0.92, lz), brass, segs=12)
k.lathe("lamp_glass", [(0.052, 0.065), (0.057, 0.165)], (L1 + 0.3, -WT * 0.92, lz), k.mat("lamp_glow", (0.95, 0.75, 0.35), rough=0.3), segs=12)
collar = [(FRONT_X + 2.0 + 0.05 * math.sin(a * 2), 0.42 + 0.2 * math.cos(a), 0.34 + 0.3 * math.sin(a)) for a in [i / 16 * 2 * PI for i in range(17)]]
k.tube("collar", collar, 0.045, leather, segs=8)
k.tube("hames", [(p[0] + 0.03, p[1], p[2]) for p in collar[2:15]], 0.012, brass, segs=5)
k.tube("reins", [(FRONT_X + 2.0, 0.42, 0.62), (FRONT_X + 1.6, 0.44, 0.4), (FRONT_X + 1.2, 0.47, 0.5), (FRONT_X + 0.7, 0.5, 0.74)], 0.008, leather, segs=5)
for i, x in enumerate((-0.9, -0.3, 0.3)):
    # pots and a bucket hung along the side
    k.lathe("hung_pot", [(0.0, 0.0), (0.08 + 0.02 * i, 0.0), (0.1 + 0.02 * i, 0.12), (0.09 + 0.02 * i, 0.13)], (x, -WT - 0.12, ZS - 0.42), [iron, steel, iron][i], segs=12)
    k.tube("pot_handle", [(x, -WT - 0.12 + 0.1 * math.cos(a), ZS - 0.29 + 0.12 * math.sin(a)) for a in [j / 8 * PI for j in range(9)]], 0.005, iron, segs=4)

# ---- the hearth beside the wagon: fire ring, kettle iron and kettle, water jack, stool
HX, HY = 3.2, 1.9
for i in range(9):
    a = i / 9 * 2 * PI
    r = 0.42 + 0.04 * rnd.random()
    k.box("fire_stone", (0.2 + 0.08 * rnd.random(), 0.16, 0.13 + 0.05 * rnd.random()), (HX + r * math.cos(a), HY + r * math.sin(a), 0.05), stone, rot=(rnd.uniform(-0.2, 0.2), rnd.uniform(-0.2, 0.2), a + PI / 2), bevel=0.035)
for i in range(5):
    a = i * 1.3
    k.lathe("log", [(0.0, -0.3), (0.045, -0.3), (0.05, 0.3), (0.0, 0.3)], (HX + 0.05 * math.cos(a), HY + 0.05 * math.sin(a), 0.07 + 0.03 * (i % 2)), char if i % 2 else wood, rot=(PI / 2 - 0.15, 0, a), segs=7)
k.lathe("ash", [(0.0, 0.0), (0.36, 0.0), (0.3, 0.03), (0.0, 0.04)], (HX, HY, 0.0), k.mat("ash", (0.3, 0.29, 0.28), rough=1.0), segs=12)
# kettle iron: a rod driven into the ground with a crook over the fire
crook = [(HX + 0.62, HY, -0.05), (HX + 0.6, HY, 0.9), (HX + 0.52, HY, 1.12), (HX + 0.3, HY, 1.2), (HX + 0.08, HY, 1.13), (HX + 0.02, HY, 0.98), (HX + 0.08, HY, 0.9)]
k.tube("kettle_iron", crook, 0.012, iron, segs=6)
kz = 0.58
k.lathe("kettle", [(0.0, 0.0), (0.12, 0.0), (0.15, 0.05), (0.15, 0.15), (0.1, 0.22), (0.05, 0.24), (0.05, 0.26), (0.02, 0.28), (0.0, 0.28)], (HX + 0.04, HY, kz), iron, segs=14)
k.tube("kettle_spout", [(HX + 0.04 + 0.13, HY, kz + 0.08), (HX + 0.04 + 0.24, HY, kz + 0.16), (HX + 0.04 + 0.28, HY, kz + 0.24)], 0.02, iron, segs=6)
k.tube("kettle_handle", [(HX + 0.04 + 0.11 * math.cos(a), HY, kz + 0.2 + 0.2 * math.sin(a)) for a in [i / 10 * PI for i in range(11)]], 0.008, iron, segs=5)
# water jack
k.lathe("water_jack", [(0.0, 0.0), (0.15, 0.0), (0.17, 0.03), (0.17, 0.42), (0.1, 0.52), (0.09, 0.6), (0.11, 0.62), (0.11, 0.64), (0.0, 0.64)], (2.4, 1.2, 0.0), steel, segs=16)
for a in (0, PI):
    k.tube("jack_handle", [(2.4 + 0.17 * math.cos(a), 1.2 + 0.17 * math.sin(a), 0.3), (2.4 + 0.24 * math.cos(a), 1.2 + 0.24 * math.sin(a), 0.36), (2.4 + 0.17 * math.cos(a), 1.2 + 0.17 * math.sin(a), 0.42)], 0.008, steel, segs=5)
k.lathe("bucket", [(0.0, 0.0), (0.11, 0.0), (0.15, 0.26), (0.155, 0.27), (0.14, 0.27), (0.1, 0.02), (0.0, 0.02)], (2.85, 1.25, 0.0), steel, segs=14)
k.tube("bucket_handle", [(2.85 + 0.15 * math.cos(a), 1.25, 0.27 + 0.13 * math.sin(a) * 0.3 - 0.05 * math.sin(a)) for a in [i / 8 * PI for i in range(9)]], 0.005, iron, segs=4)
# three-legged stool and a log seat
k.lathe("stool_seat", [(0.0, 0.0), (0.16, 0.0), (0.17, 0.02), (0.16, 0.04), (0.0, 0.04)], (HX - 0.2, HY + 0.95, 0.38), wood, segs=14)
for a in (0.3, 2.4, 4.5):
    k.tube("stool_leg", [(HX - 0.2 + 0.1 * math.cos(a), HY + 0.95 + 0.1 * math.sin(a), 0.38), (HX - 0.2 + 0.18 * math.cos(a), HY + 0.95 + 0.18 * math.sin(a), 0.0)], 0.018, wood, segs=6)
k.lathe("log_seat", [(0.0, -0.4), (0.17, -0.4), (0.19, 0.0), (0.17, 0.4), (0.0, 0.4)], (HX - 0.9, HY - 0.3, 0.18), wood, rot=(PI / 2, 0, 0.5), segs=10)

result = k.finish("vardo", tex=2048, previews=(
    ("front", (6.2, 3.6, 2.2), (0.6, 0.2, 1.4), 35),
    ("side", (0.2, -7.0, 1.9), (0.2, 0, 1.4), 35),
    ("back", (-5.4, 2.8, 2.4), (-0.4, 0, 1.5), 35),
    ("detail", (2.6, -2.2, 1.5), (1.0, -0.4, 1.0), 40),
), maps_view=(
    ("panel", (2.5, -2.5, 1.6), (0.9, -0.7, 1.15), 50),
    ("front", (6.2, 3.6, 2.2), (0.6, 0.2, 1.4), 35),
    ("hearth", (HX + 1.6, HY - 2.2, 1.1), (HX - 0.2, HY, 0.25), 50),
), maps_res=(1100, 800))
