# The scrambler: a late-90s two-stroke motocross bike of no real make (no maker's name, logo or
# badge anywhere): tall seat, long-travel forks with gaiter-less chrome stanchions, a high front
# mudguard, knobbly tyres on spoked wheels, a fat expansion chamber down the right-hand side, a
# yellow front number board and white side boards with a painted number, and plastics in one
# loud colour (tinted by the game: the `_paint` parts are baked neutral grey).
#
#   node harness/blender.mjs run assets/moto.py --port 9878                 bake and export
#   node harness/blender.mjs run assets/moto.py --port 9878 quick=1         unbaked previews
#   ... views=side,front   only these previews        tex=1024   atlas size
#
# Output: game/assets/car_moto.{hwm,png,json}, car_moto_n.png, car_moto_r.png (the vehicles'
# format, assets/CARS.md, baked by carkit.CarKit.finish); previews in assets/out/car_moto_*.png.
# x is forward, y is left, z is up; the origin is on the ground halfway between the axles.
#
# Parts: body (frame, engine, pipe, seat, swing arm, number boards: not tinted), body_paint (the
# tank and shrouds, the side covers, the rear mudguard: tinted), fork and fork_paint (the
# steering: stanchions, sliders, clamps, bars, front board; the front mudguard tinted), pivoted
# on the steering axis at the head stock (the .json's `steer_axis` is the axis in file
# coordinates, pointing down the forks), and wheel_f, wheel_r (spun about their axles; wheel_f
# is drawn under the fork, turning with it).
import sys, os, importlib, math
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hwm
import carkit
importlib.reload(hwm)
importlib.reload(carkit)
import bpy
import bmesh
from mathutils import Vector

ARGS = globals().get("ARGS", {})
QUICK = bool(ARGS.get("quick", 0))
VIEWS = set(str(ARGS.get("views", "")).split(",")) - {""}
PI = math.pi
NUMBER = str(ARGS.get("number", "23"))

# ---------------------------------------------------------------- dimensions (metres)
RAKE = math.radians(26.0)
HEAD = Vector((0.39, 0.0, 0.99))                         # middle of the head stock, on the steering axis
AXIS = Vector((math.sin(RAKE), 0.0, -math.cos(RAKE)))    # down the steering axis
FWD = Vector((math.cos(RAKE), 0.0, math.sin(RAKE)))      # square to it, forward
OFFSET = 0.032                                           # the legs ahead of the axis
R_F, R_R = 0.345, 0.335                                  # wheel radii (tyre outside)
T_F = (HEAD.z + OFFSET * FWD.z - R_F) / -AXIS.z          # along the axis to the front axle
AXLE_F = HEAD + AXIS * T_F + FWD * OFFSET
AXLE_R = Vector((-0.735, 0.0, R_R))
SHIFT = -(AXLE_F.x + AXLE_R.x) / 2                        # puts the origin halfway between the axles
LEG_Y = 0.088                                            # each fork leg off the centre line
SEAT_Z = 0.93
PIVOT = Vector((-0.10, 0.0, 0.43))                       # swing arm pivot


def S(p):
    """A point given before the shift to the middle of the wheelbase."""
    return Vector((p[0] + SHIFT, p[1], p[2]))


def pipe(k, name, pts, radii, mat, segs=10):
    """A tube through `pts` whose radius runs through `radii` (one per point), capped."""
    bm = bmesh.new()
    pts = [Vector(p) for p in pts]
    rings = []
    for i, p in enumerate(pts):
        t = (pts[min(i + 1, len(pts) - 1)] - pts[max(i - 1, 0)]).normalized()
        up = Vector((0, 0, 1)) if abs(t.z) < 0.9 else Vector((1, 0, 0))
        a = t.cross(up).normalized()
        b = t.cross(a).normalized()
        r = radii[i]
        rings.append([bm.verts.new(p + (a * math.cos(j / segs * 2 * PI) + b * math.sin(j / segs * 2 * PI)) * r) for j in range(segs)])
    for i in range(len(rings) - 1):
        for j in range(segs):
            bm.faces.new((rings[i][j], rings[i][(j + 1) % segs], rings[i + 1][(j + 1) % segs], rings[i + 1][j]))
    bm.faces.new(rings[0][::-1])
    bm.faces.new(rings[-1])
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    ob = k._add(name, bm, mat, smooth=True)
    k.sharp(ob, 50)
    return ob


def wheel(k, part, c, R, width, rim_m, tyre_m, hub_m, spoke_m, disc_side, sprocket=False, mats=None):
    """A spoked wheel with a knobbly tyre, turned about y through `c`."""
    k.set_part(part, c)
    hw = width / 2
    rr = R - 0.075                       # the rim's outer edge
    k.dens = 0.7
    # the carcass: a fat round section from bead to bead
    prof = []
    for j in range(11):
        a = -PI / 2 + j / 10 * PI
        prof.append((rr - 0.004 + (R - 0.016 - rr) * max(math.cos(a), 0.0) ** 0.55, hw * 0.95 * math.sin(a)))
    k.lathe_y("tyre", prof, c, 1, tyre_m, segs=28)
    # the knobs: two staggered rows on the crown and a row on each shoulder
    n = 26
    for i in range(n):
        a = i / n * 2 * PI
        for (off, rad, sz) in ((0.30 * hw if i % 2 else -0.30 * hw, R - 0.012, (0.030, 0.034, 0.024)),
                               (0.80 * hw * (1 if i % 2 else -1), R - 0.030, (0.026, 0.026, 0.022))):
            p = c + Vector((rad * math.cos(a), off, rad * math.sin(a)))
            k.box("knob", sz, p, tyre_m, rot=(0, -a + PI / 2, 0))
    # the rim, hub and spokes
    k.dens = 1.2
    k.lathe_y("rim", [(rr, -0.024), (rr + 0.012, -0.026), (rr + 0.012, 0.026), (rr, 0.024), (rr - 0.018, 0.0)], c, 1, rim_m, segs=28)
    k.lathe_y("rim_in", [(rr - 0.018, 0.0), (rr, -0.024)], c, 1, rim_m, segs=28)
    k.cyl("hub", 0.05, 0.14, c, hub_m, rot=(PI / 2, 0, 0), segs=12)
    for side in (1, -1):
        k.cyl("flange", 0.068, 0.012, c + Vector((0, side * 0.055, 0)), hub_m, rot=(PI / 2, 0, 0), segs=12)
    m = 16
    for side in (1, -1):
        for i in range(m):
            a0 = (i + (0.5 if side > 0 else 0.0)) / m * 2 * PI
            a1 = a0 + side * 0.9
            p0 = c + Vector((0.062 * math.cos(a0), side * 0.055, 0.062 * math.sin(a0)))
            p1 = c + Vector(((rr - 0.016) * math.cos(a1), side * 0.006, (rr - 0.016) * math.sin(a1)))
            k.tube("spoke", [p0, p1], 0.0026, spoke_m, segs=3)
    # a brake disc on one side, the rear sprocket on the other
    k.dens = 0.8
    k.lathe_y("disc", [(0.06, 0.0), (0.12 if part == "wheel_f" else 0.10, 0.0), (0.12 if part == "wheel_f" else 0.10, 0.004), (0.06, 0.004)],
              c + Vector((0, disc_side * 0.068, 0)), disc_side, mats["disc"], segs=20)
    if sprocket:
        k.lathe_y("sprocket", [(0.05, 0.0), (0.105, 0.0), (0.105, 0.005), (0.05, 0.005)], c + Vector((0, -disc_side * 0.07, 0)), -disc_side, mats["sprocket"], segs=24)


def build():
    scene = hwm.reset()
    k = carkit.CarKit(scene)
    k.sun_z = float(ARGS.get("sun", 45))
    name = "car_moto"

    # ---------------------------------------------------------------- materials (linear colours)
    plastic = k.mat_body("plastic_paint", (0.62, 0.62, 0.62), dirt=0.35, dirt_z=(0.25, 0.7), mottle=0.04, rough=0.35)
    black = k.mat_paint("black_plastic", (0.018, 0.018, 0.02), rough=0.55, mottle=0.08)
    seat_m = k.mat_paint("seat_vinyl", (0.012, 0.012, 0.014), rough=0.6, mottle=0.12, mottle_scale=120)
    gripper = k.mat_paint("seat_gripper", (0.05, 0.05, 0.055), rough=0.85, mottle=0.2, mottle_scale=200)
    frame_m = k.mat("frame_steel", (0.34, 0.35, 0.37), rough=0.4, metal=0.6, wear=0.15)
    alu = k.mat("alu_cases", (0.42, 0.42, 0.40), rough=0.5, metal=0.7, wear=0.2)
    fins = k.mat("cylinder_alu", (0.10, 0.10, 0.11), rough=0.6, metal=0.4)
    chrome = k.mat("chrome_stanchion", (0.75, 0.76, 0.78), rough=0.12, metal=1.0)
    slider = k.mat_paint("slider_black", (0.03, 0.03, 0.033), rough=0.45, mottle=0.05)
    pipe_m = k.mat("pipe_steel", (0.10, 0.09, 0.085), rough=0.45, metal=0.8, wear=0.35)
    silencer = k.mat("silencer_alu", (0.55, 0.55, 0.53), rough=0.35, metal=0.9)
    tyre_m = k.mat_paint("tyre_rubber", (0.016, 0.016, 0.017), rough=0.9, mottle=0.15, mottle_scale=90)
    rim_m = k.mat("rim_alu", (0.62, 0.62, 0.60), rough=0.3, metal=1.0)
    hub_m = k.mat("hub_alu", (0.50, 0.50, 0.48), rough=0.4, metal=0.9)
    spoke_m = k.mat("spoke_steel", (0.55, 0.56, 0.58), rough=0.3, metal=1.0)
    rubber = k.mat("grip_rubber", (0.02, 0.02, 0.022), rough=0.9)
    radiator = k.mat_grad("radiator", (0.05, 0.05, 0.055), (0.09, 0.09, 0.095), 0.6, 0.9, rough=0.7, bands=(0.006, 0.5, "Z"))
    spring = k.mat("spring_paint", (0.75, 0.42, 0.02), rough=0.4)
    disc = k.mat("disc_steel", (0.50, 0.50, 0.50), rough=0.35, metal=1.0)
    chain = k.mat("chain_steel", (0.08, 0.07, 0.06), rough=0.6, metal=0.8)
    sprocket = k.mat("sprocket_steel", (0.25, 0.25, 0.25), rough=0.5, metal=0.9)
    white_board = k.mat_paint("board_white", (0.80, 0.80, 0.78), rough=0.45, mottle=0.04)
    yellow_board = k.mat_paint("board_yellow", (0.80, 0.60, 0.02), rough=0.45, mottle=0.04)
    mats = {"disc": disc, "sprocket": sprocket}

    # ---------------------------------------------------------------- wheels
    af, ar = S(AXLE_F), S(AXLE_R)
    wheel(k, "wheel_f", af, R_F, 0.090, rim_m, tyre_m, hub_m, spoke_m, 1, mats=mats)
    wheel(k, "wheel_r", ar, R_R, 0.120, rim_m, tyre_m, hub_m, spoke_m, -1, sprocket=True, mats=mats)

    # ---------------------------------------------------------------- the fork (steering)
    head = S(HEAD)
    k.part_pivot("fork", head)
    k.set_part("fork", head)
    k.dens = 1.0
    top = head - AXIS * 0.115           # the top clamp
    low = head + AXIS * 0.095           # the bottom clamp
    for s in (1, -1):
        y = Vector((0, s * LEG_Y, 0))
        leg_top = top + FWD * OFFSET + y - AXIS * 0.03
        knee = head + AXIS * 0.42 + FWD * OFFSET + y
        foot = af + y + AXIS * 0.02
        k.tube("stanchion", [leg_top, knee + AXIS * 0.04], 0.0235, chrome, segs=12)
        pipe(k, "slider", [knee - AXIS * 0.02, knee + AXIS * 0.03, foot - AXIS * 0.05, foot], [0.031, 0.031, 0.029, 0.026], slider, segs=12)
        k.box("axle_lug", (0.05, 0.03, 0.06), foot + AXIS * 0.01 - Vector((0, s * 0.0, 0)), slider)
    for c, h in ((top, 0.03), (low, 0.04)):
        k.rbox("clamp", (0.10, 2 * LEG_Y + 0.07, h), c + FWD * 0.018, alu, rot=(0, -RAKE, 0), r=0.012)
    k.tube("axle", [af + Vector((0, LEG_Y + 0.02, 0)), af - Vector((0, LEG_Y + 0.02, 0))], 0.009, hub_m, segs=6)
    # the brake caliper on the left leg
    k.rbox("caliper", (0.07, 0.03, 0.09), af + Vector((-0.06, 0.07, 0.07)), slider, r=0.01)
    # the bars: risers, a bend with a cross brace, grips and levers
    bar_c = top - AXIS * 0.06 + FWD * 0.01
    gy = 0.40
    bar = [bar_c + Vector((-0.03, gy, 0.07)), bar_c + Vector((-0.01, 0.26, 0.07)), bar_c + Vector((0.02, 0.12, 0.02)),
           bar_c + Vector((0.02, -0.12, 0.02)), bar_c + Vector((-0.01, -0.26, 0.07)), bar_c + Vector((-0.03, -gy, 0.07))]
    k.tube("bar", bar, 0.0115, frame_m, segs=8)
    k.tube("bar_brace", [bar[1] + Vector((0.01, -0.06, 0.0)), bar[4] + Vector((0.01, 0.06, 0.0))], 0.008, frame_m, segs=6)
    for s in (1, -1):
        k.tube("riser", [bar_c + Vector((0, s * 0.05, -0.05)), bar_c + Vector((0.02, s * 0.11, 0.02))], 0.012, alu, segs=6)
        g0 = bar_c + Vector((-0.024, s * 0.27, 0.07))
        g1 = bar_c + Vector((-0.032, s * (gy + 0.01), 0.072))
        k.tube("grip", [g0, g1], 0.017, rubber, segs=8)
        k.tube("lever", [g0 + Vector((0.025, -s * 0.01, 0.0)), g0 + Vector((0.07, s * 0.06, -0.012)), g1 + Vector((0.07, -s * 0.01, -0.02))], 0.0055, alu, segs=5)
        k.rbox("perch", (0.04, 0.03, 0.03), g0 + Vector((0.01, -s * 0.01, 0)), black, r=0.006)
    # the front number board, tipped back over the bars
    board_c = low + FWD * 0.11 - AXIS * 0.02
    k.rbox("front_board", (0.012, 0.27, 0.22), board_c, yellow_board, rot=(0, -RAKE - 0.12, 0), r=0.004)
    fb_n = Vector((math.cos(RAKE + 0.12), 0, math.sin(RAKE + 0.12)))
    fb_up = Vector((-math.sin(RAKE + 0.12), 0, math.cos(RAKE + 0.12)))
    img = carkit.text_image(NUMBER, 180, 120, (0.01, 0.01, 0.01), (0.80, 0.60, 0.02), char_h=0.74, stroke=0.17)
    o = board_c + fb_n * 0.0065 - Vector((0, 0.12, 0)) - fb_up * 0.095
    k.decal(img, o, (0, 0.24, 0), fb_up * 0.19, tol=0.01)
    # the high front mudguard (tinted)
    k.set_part("fork_paint", head)
    k.dens = 0.9
    mg = []
    for j in range(12):
        a = math.radians(-30 + j * 9.8)                     # round the top of the tyre, from behind to ahead
        r = R_F + 0.065 + max(0, j - 7) * 0.012
        mg.append(af + Vector((r * math.sin(a), 0, r * math.cos(a) + 0.03 + 0.012 * max(0, 6 - j))))
    mg.reverse()                                             # (swept backwards, so the section's "out" is up)
    k.sweep("mudguard_f", mg, [(-0.075, -0.012), (-0.07, 0.0), (0.0, 0.012), (0.07, 0.0), (0.075, -0.012), (0.07, -0.006), (0.0, 0.004), (-0.07, -0.006)],
            plastic, side=(0, 1, 0), smooth=True)

    # ---------------------------------------------------------------- the frame (body)
    k.set_part("body")
    k.dens = 0.9
    k.tube("head_tube", [head - AXIS * 0.085, head + AXIS * 0.075], 0.026, frame_m, segs=12)
    sp = S((-0.14, 0, 0.72))
    k.tube("backbone", [head - AXIS * 0.05 - FWD * 0.02, S((0.20, 0, 0.86)), S((0.02, 0, 0.80)), sp], 0.021, frame_m, segs=8)
    for s in (1, -1):
        y = Vector((0, s * 0.05, 0))
        k.tube("cradle", [head + AXIS * 0.06 - FWD * 0.02, S((0.33, 0, 0.62)) + y * 0.4, S((0.31, 0, 0.30)) + y, S((0.22, 0, 0.18)) + y,
                          S((-0.06, 0, 0.18)) + y, S((-0.14, 0, 0.34)) + y, S((-0.14, 0, 0.56)) + y, sp + y * 0.6], 0.016, frame_m, segs=8)
        k.tube("subframe", [sp + Vector((0, s * 0.07, 0.02)), S((-0.62, s * 0.075, 0.86))], 0.012, frame_m, segs=6)
        k.tube("strut", [S((-0.15, s * 0.07, 0.50)), S((-0.50, s * 0.075, 0.84))], 0.010, frame_m, segs=6)
        # the swing arm, from its pivot back to the rear axle
        k.tube("swingarm", [S(PIVOT) + Vector((0, s * 0.075, 0)), ar + Vector((0.06, s * 0.075, 0.0))], 0.022, alu, segs=8)
        k.rbox("chain_adj", (0.07, 0.025, 0.05), ar + Vector((0.0, s * 0.075, 0)), alu, r=0.008)
        # foot pegs (folding, serrated) and their hangers
        k.rbox("footpeg", (0.05, 0.10, 0.022), S((-0.045, s * 0.20, 0.37)), frame_m, r=0.006)
    k.tube("pivot_bolt", [S(PIVOT) + Vector((0, 0.10, 0)), S(PIVOT) - Vector((0, 0.10, 0))], 0.012, hub_m, segs=8)
    k.tube("rear_axle", [ar + Vector((0, 0.10, 0)), ar - Vector((0, 0.10, 0))], 0.009, hub_m, segs=6)
    # the shock: body, spring, reservoir
    k.tube("shock", [sp + Vector((0.02, 0, -0.02)), S((-0.27, 0, 0.42))], 0.018, alu, segs=10)
    for j in range(8):
        t = 0.2 + j * 0.075
        p = sp + Vector((0.02, 0, -0.02)) + (S((-0.27, 0, 0.42)) - sp - Vector((0.02, 0, -0.02))) * t
        k.cyl("spring", 0.034, 0.012, p, spring, rot=(0, math.atan2(0.27 - 0.14 + 0.02, 0.72 - 0.42 - 0.02), 0), segs=12)
    k.tube("reservoir", [S((-0.12, 0.05, 0.66)), S((-0.22, 0.06, 0.62))], 0.02, alu, segs=8)
    # the chain on the left, round the sprockets
    cs = S((0.03, 0.105, 0.37))
    rs = ar + Vector((0, 0.105, 0))
    for dz0, dz1 in ((0.04, 0.10), (-0.04, -0.10)):
        k.tube("chain", [cs + Vector((0, 0, dz0)), rs + Vector((0, 0, dz1))], 0.007, chain, segs=4)
    k.cyl("chain_guide", 0.045, 0.012, cs, chain, rot=(PI / 2, 0, 0), segs=10)

    # ---------------------------------------------------------------- the engine: a two-stroke single
    k.dens = 1.0
    k.rbox("crankcase", (0.30, 0.20, 0.22), S((0.08, 0, 0.33)), alu, r=0.04)
    k.rbox("clutch_cover", (0.18, 0.04, 0.16), S((0.04, -0.115, 0.33)), alu, r=0.03)
    k.rbox("ignition_cover", (0.12, 0.035, 0.12), S((0.14, 0.11, 0.34)), black, r=0.025)
    tilt = math.radians(14)
    cyl_base = S((0.15, 0, 0.44))
    up = Vector((math.sin(tilt), 0, math.cos(tilt)))
    for j in range(8):
        k.rbox("fin", (0.15 - abs(j - 3.5) * 0.004, 0.17 - j * 0.004, 0.010), cyl_base + up * (0.02 + j * 0.026), fins, rot=(0, tilt, 0), r=0.004)
    k.rbox("barrel", (0.10, 0.11, 0.21), cyl_base + up * 0.10, fins, rot=(0, tilt, 0), r=0.02)
    k.rbox("head", (0.13, 0.15, 0.04), cyl_base + up * 0.235, alu, rot=(0, tilt, 0), r=0.015)
    k.tube("plug", [cyl_base + up * 0.25, cyl_base + up * 0.29 + Vector((-0.01, 0, 0))], 0.008, rubber, segs=6)
    # carburettor and air boot, behind the barrel
    k.tube("carb", [S((0.06, 0, 0.53)), S((-0.06, 0, 0.58))], 0.03, alu, segs=10)
    k.tube("boot", [S((-0.06, 0, 0.58)), S((-0.16, 0, 0.62))], 0.034, rubber, segs=10)
    # kick start (right) and gear lever (left)
    k.tube("kickstart", [S((-0.02, -0.15, 0.36)), S((-0.08, -0.16, 0.46)), S((-0.18, -0.17, 0.52))], 0.010, frame_m, segs=6)
    k.tube("gear_lever", [S((0.07, 0.13, 0.36)), S((0.07, 0.17, 0.36)), S((0.10, 0.18, 0.40))], 0.008, frame_m, segs=6)
    k.tube("brake_pedal", [S((-0.08, -0.15, 0.33)), S((0.06, -0.17, 0.35))], 0.009, frame_m, segs=6)
    # radiators behind the shrouds, and their hoses
    for s in (1, -1):
        k.rbox("radiator", (0.13, 0.05, 0.22), S((0.31, s * 0.115, 0.70)), radiator, rot=(0, -0.2, s * 0.12), r=0.01)
        k.tube("hose", [S((0.25, s * 0.10, 0.60)), S((0.22, s * 0.05, 0.52))], 0.012, rubber, segs=6)

    # ---------------------------------------------------------------- the expansion chamber (right)
    k.dens = 0.8
    pts = [S((0.22, -0.02, 0.53)), S((0.32, -0.04, 0.47)), S((0.38, -0.08, 0.36)), S((0.33, -0.13, 0.24)), S((0.18, -0.16, 0.22)),
           S((0.02, -0.18, 0.30)), S((-0.12, -0.18, 0.44)), S((-0.25, -0.165, 0.58)), S((-0.36, -0.155, 0.68))]
    pipe(k, "chamber", pts, [0.024, 0.030, 0.042, 0.056, 0.062, 0.058, 0.046, 0.030, 0.020], pipe_m, segs=12)
    k.tube("silencer", [S((-0.34, -0.155, 0.68)), S((-0.40, -0.152, 0.72)), S((-0.78, -0.145, 0.86))], 0.048, silencer, segs=12)
    k.tube("tailpipe", [S((-0.78, -0.145, 0.86)), S((-0.84, -0.145, 0.885))], 0.016, pipe_m, segs=8)

    # ---------------------------------------------------------------- seat, boards
    k.dens = 1.1
    seat = []
    for j in range(9):
        x = 0.16 - j * 0.105
        seat.append(S((x, 0, SEAT_Z + 0.02 * (j / 8) - 0.02 * max(0, 1 - j))))
    k.sweep("seat", seat, [(-0.115, -0.06), (-0.12, 0.0), (-0.09, 0.03), (0.0, 0.04), (0.09, 0.03), (0.12, 0.0), (0.115, -0.06)], seat_m, side=(0, 1, 0), smooth=True)
    k.sweep("seat_top", seat[1:-1], [(-0.075, 0.035), (0.0, 0.0425), (0.075, 0.035)], gripper, side=(0, 1, 0), smooth=True, cap=False)
    # side number boards (white) with the number, over the airbox
    for s in (1, -1):
        c = S((-0.33, s * 0.15, 0.73))
        k.rbox("side_board", (0.30, 0.012, 0.22), c, white_board, rot=(0, 0.12, s * 0.10), r=0.02)
        img = carkit.text_image(NUMBER, 180, 120, (0.01, 0.01, 0.01), (0.80, 0.80, 0.78), char_h=0.74, stroke=0.17)
        n = Vector((-math.sin(0.10) * s * 0.0, s, 0)).normalized()
        o = c + n * 0.008 + (Vector((0.12, 0, -0.09)) if s > 0 else Vector((-0.12, 0, -0.09)))
        k.decal(img, o, (-0.24 * s, 0, 0), (0, 0, 0.18), tol=0.03)
    k.rbox("airbox", (0.26, 0.20, 0.20), S((-0.30, 0, 0.72)), black, r=0.03)

    # ---------------------------------------------------------------- plastics (tinted)
    k.set_part("body_paint")
    k.dens = 1.0
    # the tank, low between the knees, running into the seat
    tank = [S((0.36, 0, 0.94)), S((0.30, 0, 0.965)), S((0.20, 0, 0.965)), S((0.10, 0, 0.945)), S((0.04, 0, 0.92))]
    k.sweep("tank", tank, [(-0.08, -0.16), (-0.12, -0.08), (-0.115, 0.0), (-0.07, 0.035), (0.0, 0.045), (0.07, 0.035), (0.115, 0.0), (0.12, -0.08), (0.08, -0.16)],
            plastic, side=(0, 1, 0), smooth=True)
    # the radiator shrouds, flared out round the knees
    for s in (1, -1):
        sh = []
        for (x, z, w) in ((0.44, 0.92, 0.12), (0.40, 0.66, 0.15), (0.30, 0.56, 0.17), (0.18, 0.62, 0.17), (0.14, 0.86, 0.13)):
            sh.append(S((x, s * w, z)))
        verts = [tuple(p) for p in sh] + [tuple(p + Vector((0, s * 0.012, 0))) for p in sh]
        faces = [(0, 1, 2, 3, 4), (9, 8, 7, 6, 5)] + [(i, (i + 1) % 5, 5 + (i + 1) % 5, 5 + i) for i in range(5)]
        k.mesh("shroud", verts, faces, plastic, smooth=False)
    # side covers under the seat, behind the boards
    for s in (1, -1):
        k.rbox("side_cover", (0.36, 0.014, 0.14), S((-0.24, s * 0.135, 0.84)), plastic, rot=(0, 0.10, s * 0.05), r=0.02)
    # the long rear mudguard, rising behind the seat
    rg = [S((-0.42, 0, 0.88)), S((-0.62, 0, 0.90)), S((-0.82, 0, 0.93)), S((-1.00, 0, 0.97)), S((-1.06, 0, 0.98))]
    k.sweep("mudguard_r", rg, [(-0.09, -0.03), (-0.085, 0.0), (0.0, 0.012), (0.085, 0.0), (0.09, -0.03), (0.08, -0.024), (0.0, 0.0), (-0.08, -0.024)],
            plastic, side=(0, 1, 0), smooth=True)
    k.dens = 1.0

    # ---------------------------------------------------------------- notes, previews, bake
    seat_hip = S((-0.20, 0, SEAT_Z + 0.105))
    k.marks["driver_seat"] = [seat_hip]
    k.marks["bars"] = [bar[0] + Vector((-0.005, -0.06, 0.0)), bar[-1] + Vector((-0.005, 0.06, 0.0))]
    k.marks["pegs"] = [S((-0.045, 0.20, 0.385)), S((-0.045, -0.20, 0.385))]
    k.marks["exhaust"] = [S((-0.84, -0.145, 0.885))]
    k.marks["headlamps"] = []
    k.marks["taillamps"] = []
    file_axis = [round(AXIS.x, 4), round(AXIS.z, 4), round(-AXIS.y, 4)]
    k.info.update(kind="moto", wheel_radius=R_F, wheel_radius_rear=R_R, tyre_width=0.12, axle_front=round(af.x, 3), axle_rear=round(ar.x, 3),
                  steer_axis=file_axis, rake_deg=math.degrees(RAKE), height=round(SEAT_Z + 0.25, 3), tinted=True, number=NUMBER)
    k.info["size"] = {"length": round(S((0.85, 0, 0)).x - S((-1.06, 0, 0)).x, 3), "width": 0.84, "seat": SEAT_Z}

    T = (0, 0, 0.6)
    steer = {"fork": 20}
    ALL = (
        ("side", (0.0, 4.6, 0.8), T, 40),
        ("off", (0.0, -4.6, 0.8), T, 40),
        ("near", (2.6, 2.6, 1.3), T, 38),
        ("rear", (-2.8, 1.9, 1.4), T, 38),
        ("front", (3.8, 0.0, 1.0), (0, 0, 0.7), 45),
        ("steer", (2.4, 2.0, 1.8), T, 38, steer),
        ("top", (0.05, -0.05, 4.2), (0, 0, 0), 40),
        ("engine", (0.6, -1.4, 0.6), (0.1, 0, 0.45), 40),
    )
    views = tuple(v for v in ALL if not VIEWS or v[0] in VIEWS)
    if ARGS.get("cam"):
        c = str(ARGS["cam"]).split(",")
        f = [float(v) for v in c[:7]]
        views = (("cam", tuple(f[0:3]), tuple(f[3:6]), f[6]),)
    if QUICK:
        return k.quick(name + "_q", views)
    res = k.finish(name, tex=int(ARGS.get("tex", 1024)), views=views, tint=(0.80, 0.70, 0.02), explode=("wheel_",), samples_see=8)
    return {"tris": res["total_tris"], "parts": {p: s["tris"] for p, s in res["parts"].items()}, "pivots": res["pivots"], "previews": res["previews"]}


result = build()
