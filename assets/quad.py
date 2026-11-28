# The farm quad: a late-90s utility ATV of no real make (no maker's name, logo or badge): four
# fat low-pressure tyres, a long straddle seat, handlebars, wide mudguards in one colour (tinted
# by the game: the `_paint` part is baked neutral grey), tubular racks fore and aft, and a
# season's mud up its sides.
#
#   harness/remote.sh blender run assets/quad.py              bake and export
#   harness/remote.sh blender run assets/quad.py quick=1      unbaked previews
#   ... views=side,front   only these previews        tex=1024   atlas size
#
# Output: game/assets/car_quad.{hwm,png,json}, car_quad_n.png, car_quad_r.png (the vehicles'
# format, assets/CARS.md, baked by carkit.CarKit.finish); previews in assets/out/car_quad_*.png.
# x is forward, y is left, z is up; the origin is on the ground halfway between the axles.
#
# Parts: body (frame, engine, seat, racks, footwells), body_paint (mudguards, tank cover, front
# cowl), wheel_fl wheel_fr (steered) wheel_rl wheel_rr, and handlebar (stem, bars, grips, the
# pod; not `bars`, a key of the notes), turned about the stem (the .json's `steer_axis` points down it).
import sys, os, importlib, math
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hwm
import carkit
import farm_parts
importlib.reload(hwm)
importlib.reload(carkit)
importlib.reload(farm_parts)
import bpy
from mathutils import Vector
from farm_parts import arc, pipe, plate, wheel

ARGS = globals().get("ARGS", {})
QUICK = bool(ARGS.get("quick", 0))
VIEWS = set(str(ARGS.get("views", "")).split(",")) - {""}
PI = math.pi

# ---------------------------------------------------------------- dimensions (metres)
R_W = 0.29
W_F, W_R = 0.22, 0.26
T_F, T_R = 0.42, 0.41
AX_F, AX_R = 0.60, -0.60
SEAT_Z = 0.80
STEM_TOP = Vector((0.30, 0.0, 1.00))
STEM_FOOT = Vector((0.46, 0.0, 0.52))
GRIP_Y = 0.35
HITCH = Vector((-1.03, 0.0, 0.36))


def build():
    scene = hwm.reset()
    k = carkit.CarKit(scene)
    k.sun_z = float(ARGS.get("sun", 45))
    name = "car_quad"

    # ---------------------------------------------------------------- materials (linear colours)
    plastic = k.mat_body("plastic_paint", (0.62, 0.62, 0.62), dirt=0.85, dirt_z=(0.30, 0.85), mottle=0.08, rough=0.5)
    black = k.mat_paint("black_plastic", (0.02, 0.02, 0.022), rough=0.6, mottle=0.2)
    seat_m = k.mat_paint("seat_vinyl", (0.014, 0.014, 0.016), rough=0.65, mottle=0.15, mottle_scale=120)
    frame_m = k.mat("frame_steel", (0.05, 0.05, 0.055), rough=0.55, metal=0.4, wear=0.3)
    rack_m = k.mat("rack_steel", (0.035, 0.035, 0.04), rough=0.6, metal=0.4, wear=0.45)
    alu = k.mat("alu_cases", (0.36, 0.36, 0.34), rough=0.55, metal=0.7, wear=0.3)
    muddy = k.mat_paint("muddy_iron", (0.10, 0.075, 0.05), rough=0.9, mottle=0.3)
    pipe_m = k.mat("pipe_steel", (0.09, 0.07, 0.06), rough=0.6, metal=0.6, wear=0.4)
    tyre_m = k.mat_paint("tyre_rubber", (0.030, 0.025, 0.019), rough=0.94, mottle=0.35, mottle_scale=50)
    rim_m = k.mat_paint("rim_steel", (0.30, 0.28, 0.24), rough=0.7, mottle=0.3)
    hub_m = k.mat("hub_iron", (0.10, 0.09, 0.08), rough=0.75, metal=0.4, wear=0.3)
    rubber = k.mat("grip_rubber", (0.02, 0.02, 0.022), rough=0.9)
    lens = k.mat("lamp_lens", (0.75, 0.73, 0.62), rough=0.2)
    red = k.mat("lamp_red", (0.45, 0.02, 0.015), rough=0.3)

    # ---------------------------------------------------------------- wheels
    for part, xa, s, w, tr in (("wheel_fl", AX_F, 1, W_F, T_F), ("wheel_fr", AX_F, -1, W_F, T_F), ("wheel_rl", AX_R, 1, W_R, T_R), ("wheel_rr", AX_R, -1, W_R, T_R)):
        wheel(k, part, (xa, s * tr, R_W), s, R_W, w, 0.125, tyre_m, rim_m, hub_m, lug=(13, 0.026, 0.09, 0.05), segs=22, dish=0.04, nuts=4)

    # ---------------------------------------------------------------- frame, engine, running gear
    k.set_part("body")
    k.dens = 0.8
    for s in (1, -1):
        y = s * 0.14
        k.tube("frame_low", [(0.78, y, 0.30), (0.40, y, 0.22), (-0.40, y, 0.22), (-0.72, y, 0.34)], 0.018, frame_m, segs=6)
        k.tube("frame_top", [(0.78, y, 0.30), (0.62, y, 0.62), (0.20, y * 0.8, 0.70), (-0.50, y, 0.68), (-0.95, y, 0.66)], 0.018, frame_m, segs=6)
        k.tube("frame_post", [(-0.40, y, 0.22), (-0.50, y, 0.68)], 0.016, frame_m, segs=6)
        # wishbones and a shock to each front hub; the back axle on its swing arm
        hub = Vector((AX_F, s * (T_F - W_F / 2 - 0.02), R_W))
        k.tube("wishbone", [(0.74, y, 0.26), hub + Vector((0, 0, -0.07)), (0.46, y, 0.26)], 0.014, frame_m, segs=5)
        k.tube("wishbone_up", [(0.70, y, 0.44), hub + Vector((0, 0, 0.08)), (0.50, y, 0.44)], 0.012, frame_m, segs=5)
        pipe(k, "shock", [(0.60, s * 0.17, 0.66), (0.60, s * 0.22, 0.52), (0.60, s * 0.27, 0.36)], [0.016, 0.03, 0.016], pipe_m, segs=8)
        k.tube("stub", [hub, (AX_F, s * (T_F - 0.02), R_W)], 0.026, hub_m, segs=6)
        k.tube("swing_arm", [(-0.12, y, 0.30), (AX_R, s * 0.20, R_W)], 0.02, frame_m, segs=6)
        # footwells: a ribbed plate with a peg, the guard between the mudguards
        k.box("footwell", (0.42, 0.18, 0.02), (0.02, s * 0.36, 0.29), black)
        k.tube("footpeg", [(0.02, s * 0.27, 0.315), (0.02, s * 0.45, 0.315)], 0.014, frame_m, segs=6)
        k.tube("peg_stay", [(0.02, y, 0.24), (0.02, s * 0.30, 0.29)], 0.014, frame_m, segs=5)
    k.tube("axle_r", [(AX_R, T_R - 0.02, R_W), (AX_R, -T_R + 0.02, R_W)], 0.03, muddy, segs=8)
    k.rbox("diff", (0.20, 0.16, 0.20), (AX_R, 0, R_W), muddy, r=0.04)
    pipe(k, "shock_r", [(-0.52, 0, 0.64), (-0.56, 0, 0.50), (AX_R + 0.02, 0, 0.38)], [0.018, 0.034, 0.018], pipe_m, segs=8)
    # the engine: an air-cooled single under the seat
    k.rbox("crankcase", (0.42, 0.30, 0.22), (0.02, 0, 0.36), alu, r=0.04)
    k.rbox("barrel", (0.16, 0.18, 0.20), (0.12, 0, 0.54), alu, rot=(0, 0.25, 0), r=0.02)
    for j in range(5):
        k.rbox("fin", (0.20, 0.22, 0.008), (0.105 + j * 0.008, 0, 0.47 + j * 0.035), alu, rot=(0, 0.25, 0), r=0.003)
    k.rbox("cvt_cover", (0.34, 0.05, 0.20), (-0.02, 0.17, 0.38), black, r=0.04)
    k.rbox("airbox", (0.24, 0.22, 0.14), (-0.32, 0, 0.56), black, r=0.03)
    k.tube("header", [(0.20, -0.06, 0.56), (0.30, -0.14, 0.50), (0.24, -0.19, 0.38), (-0.30, -0.20, 0.36)], 0.018, pipe_m, segs=6)
    pipe(k, "silencer", [(-0.30, -0.20, 0.36), (-0.40, -0.20, 0.42), (-0.86, -0.20, 0.50), (-0.92, -0.20, 0.51)], [0.02, 0.05, 0.05, 0.02], pipe_m, segs=10)
    k.tube("stem_tube", [STEM_FOOT, STEM_FOOT + (STEM_TOP - STEM_FOOT) * 0.55], 0.022, frame_m, segs=6)
    # the seat: long enough to slide back on, humped at the back
    k.dens = 1.1
    seat = [Vector((0.10 - j * 0.105, 0, SEAT_Z + (0.02 if j > 5 else 0.0) - 0.03 * max(0, 1 - j))) for j in range(8)]
    k.sweep("seat", seat, [(-0.15, -0.09), (-0.16, 0.0), (-0.12, 0.035), (0.0, 0.045), (0.12, 0.035), (0.16, 0.0), (0.15, -0.09)], seat_m, side=(0, 1, 0), smooth=True)
    # racks: a tubular frame with cross bars, on stays, over each pair of mudguards
    k.dens = 0.6
    for (x0, x1, hy, z) in ((0.44, 0.98, 0.38, 0.86), (-1.02, -0.44, 0.40, 0.85)):
        k.tube("rack_frame", [(x0, hy, z), (x1, hy, z), (x1, -hy, z), (x0, -hy, z), (x0, hy, z)], 0.013, rack_m, segs=6)
        for i in range(1, 4):
            x = x0 + (x1 - x0) * i / 4
            k.tube("rack_bar", [(x, hy, z), (x, -hy, z)], 0.009, rack_m, segs=5)
        k.tube("rack_spine", [(x0, 0, z), (x1, 0, z)], 0.009, rack_m, segs=5)
        for s in (1, -1):
            for x in (x0 + 0.06, x1 - 0.06):
                k.tube("rack_stay", [(x, s * 0.24, z), (x, s * 0.18, z - 0.17)], 0.010, rack_m, segs=5)
    # a hoop of a bumper, two lamps in the cowl, a red one and the tow ball behind
    k.tube("bumper", [(0.80, 0.24, 0.34), (1.02, 0.22, 0.42), (1.02, 0.22, 0.62), (1.02, -0.22, 0.62), (1.02, -0.22, 0.42), (0.80, -0.24, 0.34)], 0.015, rack_m, segs=6)
    for s in (1, -1):
        k.cyl("lamp_lens", 0.055, 0.02, (0.915, s * 0.15, 0.665), lens, rot=(0, PI / 2, 0), segs=10)
        k.cyl("lamp_rim", 0.062, 0.016, (0.905, s * 0.15, 0.665), black, rot=(0, PI / 2, 0), segs=10)
    k.box("tail_lamp", (0.02, 0.12, 0.05), (-0.975, 0, 0.66), red)
    k.box("hitch_plate", (0.14, 0.08, 0.012), (HITCH.x + 0.05, 0, HITCH.z - 0.03), rack_m)
    k.lathe("tow_ball", [(0.0, -0.03), (0.012, -0.03), (0.012, -0.005), (0.025, 0.012), (0.018, 0.035), (0.0, 0.04)], HITCH - Vector((0, 0, 0.005)), rack_m, segs=8)

    # ---------------------------------------------------------------- the plastics (tinted)
    k.set_part("body_paint")
    k.dens = 1.0
    for (xa, tr, w) in ((AX_F, T_F, W_F), (AX_R, T_R, W_R)):
        for s in (1, -1):
            c = (xa, 0, R_W)
            a0, a1 = (25, 165) if xa > 0 else (15, 160)
            pts = arc(c, R_W + 0.085, a0, a1, 9, y=s * (tr - 0.015))
            hwid = w / 2 + 0.05
            k.sweep("mudguard", pts, [(-hwid, -0.012), (-hwid + 0.02, 0.0), (hwid - 0.02, 0.0), (hwid, -0.012), (hwid - 0.02, -0.014), (-hwid + 0.02, -0.014)], plastic, side=(0, 1, 0), smooth=True)
    k.rbox("front_cowl", (0.44, 0.56, 0.16), (0.68, 0, 0.665), plastic, r=0.05, taper=(0.8, 0.9))
    k.rbox("nose", (0.10, 0.44, 0.15), (0.885, 0, 0.66), plastic, r=0.03)
    k.rbox("tank_cover", (0.40, 0.36, 0.16), (0.32, 0, 0.78), plastic, r=0.06, taper=(0.85, 0.7))
    k.rbox("rear_body", (0.56, 0.56, 0.10), (-0.70, 0, 0.70), plastic, r=0.04)
    for s in (1, -1):
        k.rbox("side_cover", (0.50, 0.03, 0.24), (-0.20, s * 0.17, 0.58), plastic, r=0.012)
        k.box("well_guard", (0.44, 0.014, 0.16), (0.02, s * 0.455, 0.37), plastic)

    # ---------------------------------------------------------------- the bars (steering)
    axis = (STEM_FOOT - STEM_TOP).normalized()       # down the stem
    k.part_pivot("handlebar", STEM_TOP)
    k.set_part("handlebar", STEM_TOP)
    k.dens = 1.0
    k.tube("stem", [STEM_TOP - axis * 0.02, STEM_TOP + axis * 0.24], 0.018, frame_m, segs=6)
    bar = [STEM_TOP + Vector((-0.06, GRIP_Y + 0.05, 0.07)), STEM_TOP + Vector((-0.03, 0.20, 0.07)), STEM_TOP + Vector((0.0, 0.08, 0.01)),
           STEM_TOP + Vector((0.0, -0.08, 0.01)), STEM_TOP + Vector((-0.03, -0.20, 0.07)), STEM_TOP + Vector((-0.06, -GRIP_Y - 0.05, 0.07))]
    k.tube("bar", bar, 0.012, frame_m, segs=8)
    for s in (1, -1):
        g0 = STEM_TOP + Vector((-0.047, s * (GRIP_Y - 0.07), 0.07))
        g1 = STEM_TOP + Vector((-0.061, s * (GRIP_Y + 0.055), 0.07))
        k.tube("grip", [g0, g1], 0.018, rubber, segs=8)
        k.tube("lever", [g0 + Vector((0.03, -s * 0.02, 0.0)), g0 + Vector((0.07, s * 0.05, -0.01)), g1 + Vector((0.07, -s * 0.02, -0.02))], 0.006, alu, segs=5)
    k.rbox("pod", (0.10, 0.20, 0.07), STEM_TOP + Vector((0.01, 0, 0.05)), black, r=0.02)

    # ---------------------------------------------------------------- notes, previews, bake
    k.marks["driver_seat"] = [Vector((-0.22, 0, SEAT_Z + 0.105))]
    k.marks["bars"] = [STEM_TOP + Vector((-0.054, GRIP_Y, 0.07)), STEM_TOP + Vector((-0.054, -GRIP_Y, 0.07))]
    k.marks["pegs"] = [Vector((0.02, 0.34, 0.33)), Vector((0.02, -0.34, 0.33))]
    k.marks["hitch"] = [HITCH]
    k.marks["exhaust"] = [Vector((-0.92, -0.20, 0.51))]
    k.marks["headlamps"] = [Vector((0.93, 0.15, 0.665)), Vector((0.93, -0.15, 0.665))]
    k.marks["taillamps"] = [Vector((-0.99, 0.03, 0.66)), Vector((-0.99, -0.03, 0.66))]
    file_axis = [round(axis.x, 4), round(axis.z, 4), round(-axis.y, 4)]
    k.info.update(kind="quad", wheel_radius=R_W, tyre_width=W_R, half_track=T_F, axle_front=AX_F, axle_rear=AX_R, steer_axis=file_axis, height=1.1, tinted=True)
    k.info["size"] = {"length": 2.06, "width": round(2 * T_F + W_F, 3), "seat": SEAT_Z}

    T = (0, 0, 0.5)
    ALL = (
        ("side", (0.0, 4.8, 0.8), T, 40),
        ("off", (0.0, -4.8, 0.8), T, 40),
        ("near", (2.9, 2.7, 1.5), T, 38),
        ("rear", (-3.0, 2.2, 1.6), T, 38),
        ("front", (4.2, 0.0, 1.0), (0, 0, 0.6), 45),
        ("top", (0.05, -0.05, 4.6), (0, 0, 0), 40),
        ("steer", (2.6, 2.4, 1.9), T, 38, {"wheel_fl": 25, "wheel_fr": 25, "handlebar": 25}),
    )
    views = tuple(v for v in ALL if not VIEWS or v[0] in VIEWS)
    if ARGS.get("cam"):
        c = str(ARGS["cam"]).split(",")
        f = [float(v) for v in c[:7]]
        views = (("cam", tuple(f[0:3]), tuple(f[3:6]), f[6]),)
    if QUICK:
        return k.quick(name + "_q", views)
    res = k.finish(name, tex=int(ARGS.get("tex", 1024)), views=views, tint=(0.38, 0.03, 0.02), explode=("wheel_",), samples_see=8)
    return {"tris": res["total_tris"], "parts": {p: s["tris"] for p, s in res["parts"].items()}, "pivots": res["pivots"], "previews": res["previews"]}


result = build()
