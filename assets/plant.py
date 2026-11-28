# The building site's plant (harness/tasks/building-site.md, NB7): a forward-tip site dumper and a
# 360 tracked excavator, of no real make. No maker's name, badge, decal or livery anywhere, and
# the paint is nobody's: the dumper a faded orange-red all over, the excavator a blue-grey, both
# site-worn and muddy.
#
#   harness/remote.sh blender run assets/plant.py kind=dumper             bake and export
#   harness/remote.sh blender run assets/plant.py kind=excavator
#   ... quick=1   unbaked previews in seconds      views=side,tip   only these      tex=1024
#
# x is forward, y is left, z is up; the origin is on the ground under the middle (the dumper's
# length, the excavator's slew ring).
#
# kind=dumper -> game/assets/car_dumper.{hwm,png,json}, _n.png, _r.png: a vehicle
# (`CarKind::Dumper`, assets/CARS.md). Parts: body, wheel_fl wheel_fr wheel_rl wheel_rr (four the
# same; it steers with the back pair), steer (the steering wheel, about the column: the .json's
# `steer_axis`), skip (the tipping skip, about the cross tube under its front: it tips forward,
# the .json's `tip_deg` at the most).
#
# kind=excavator -> game/assets/prop_excavator.{hwm,png,json}, _n.png, _r.png: scenery
# (`PropModel::Excavator`, placed and posed by map/src/town/plant.rs). Parts, each hung on the one
# before: body (the undercarriage: tracks, frame, blade), house (slews about the upright through
# its pivot) and glass (the cab's panes, with the house), boom (pitches about the cross pin at its
# foot), dipper (about the pin at the boom's end), bucket (about the pin at the dipper's end).
# They are built with the arm stretched out level (boom, dipper and bucket pins on one line), so
# an angle of a part is its turn from that, upwards positive. The hydraulic rams are not in the
# model: their length changes with the pose, so the game draws them between the lugs (the
# .json's `rams`: pairs of points, each in its own part's frame as built). `poses` in the .json
# are the two the game uses (degrees: boom, dipper from the boom, bucket from the dipper).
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
from mathutils import Vector, Matrix
from farm_parts import pipe, plate, wheel, solid

ARGS = globals().get("ARGS", {})
QUICK = bool(ARGS.get("quick", 0))
VIEWS = set(str(ARGS.get("views", "")).split(",")) - {""}
KIND = str(ARGS.get("kind", "dumper"))
PI = math.pi


def beam(k, name, stations, y, width, mat):
    """A box-section beam in the upright plane at `y`: through `stations` [(x, z, depth)]."""
    pts = [Vector((x, 0, z)) for (x, z, _) in stations]
    n = len(pts)
    verts = []
    for i, (x, z, d) in enumerate(stations):
        t = (pts[min(i + 1, n - 1)] - pts[max(i - 1, 0)]).normalized()
        up = Vector((-t.z, 0, t.x))
        for (sy, su) in ((1, -1), (1, 1), (-1, 1), (-1, -1)):
            verts.append(Vector((x, y + sy * width / 2, z)) + up * (su * d / 2))
    faces = [(0, 1, 2, 3), tuple(range(4 * (n - 1), 4 * n))]
    for i in range(n - 1):
        a, b = i * 4, i * 4 + 4
        faces += [(a + j, a + (j + 1) % 4, b + (j + 1) % 4, b + j) for j in range(4)]
    return solid(k, name, verts, faces, mat)


def turn_y(pivot, deg):
    """A turn about the cross axis through `pivot`: positive lifts what is ahead of it."""
    return Matrix.Translation(pivot) @ Matrix.Rotation(math.radians(-deg), 4, "Y") @ Matrix.Translation(-Vector(pivot))


def views_of(all_views):
    views = tuple(v for v in all_views if not VIEWS or v[0] in VIEWS)
    if ARGS.get("cam"):
        c = str(ARGS["cam"]).split(",")
        f = [float(v) for v in c[:7]]
        views = (("cam", tuple(f[0:3]), tuple(f[3:6]), f[6]),)
    return views


# =================================================================== the dumper
R_W, W_W, T_W = 0.42, 0.30, 0.62           # wheels: radius, tyre width, half track
AX_F, AX_R = 0.60, -1.00                   # axles
SEAT = Vector((-0.64, 0.0, 1.14))          # top of the seat pan
HUB = Vector((-0.20, 0.0, 1.46))           # middle of the steering wheel
COL0 = Vector((-0.04, 0.0, 1.08))          # foot of the column
PIV = Vector((1.12, 0.0, 0.74))            # the skip's pivot
TIP_DEG = 62.0


def dumper():
    scene = hwm.reset()
    k = carkit.CarKit(scene)
    k.sun_z = float(ARGS.get("sun", 45))
    name = "car_dumper"

    red = k.mat_body("plant_red", (0.40, 0.085, 0.035), dirt=0.8, dirt_z=(0.45, 1.7), mottle=0.16, rough=0.65)
    grey = k.mat_body("chassis_grey", (0.05, 0.052, 0.055), dirt=0.9, dirt_z=(0.35, 1.1), mottle=0.18, rough=0.75)
    inside = k.mat("skip_inside", (0.21, 0.19, 0.17), rough=0.9, wear=0.55)
    steel = k.mat("bare_steel", (0.20, 0.19, 0.18), rough=0.55, metal=0.7, wear=0.4)
    rust = k.mat("rusty_steel", (0.16, 0.08, 0.04), rough=0.85, metal=0.2, wear=0.5)
    black = k.mat_paint("black_paint", (0.02, 0.02, 0.022), rough=0.6, mottle=0.15)
    tyre_m = k.mat_body("tyre_rubber", (0.020, 0.019, 0.017), dirt=0.95, dirt_z=(-2.0, 3.5), mottle=0.25, rough=0.92)
    rim_m = k.mat_body("rim_grey", (0.33, 0.33, 0.31), dirt=0.9, dirt_z=(-2.0, 3.5), mottle=0.18, rough=0.65)
    hub_m = k.mat("hub_iron", (0.12, 0.11, 0.10), rough=0.7, metal=0.4, wear=0.3)
    seat_m = k.mat_paint("seat_vinyl", (0.03, 0.03, 0.032), rough=0.7, mottle=0.2, mottle_scale=120)
    grille = k.mat_grad("grille_mesh", (0.015, 0.015, 0.016), (0.05, 0.05, 0.052), 0.7, 1.2, rough=0.7, bands=(0.03, 0.5, "Z"))
    amber = k.mat("beacon_amber", (0.80, 0.30, 0.02), rough=0.25)
    chrome = k.mat("ram_rod", (0.55, 0.55, 0.55), rough=0.25, metal=1.0)

    # ---------------------------------------------------------------- wheels: four the same
    for part, xa, s in (("wheel_fl", AX_F, 1), ("wheel_fr", AX_F, -1), ("wheel_rl", AX_R, 1), ("wheel_rr", AX_R, -1)):
        wheel(k, part, (xa, s * T_W, R_W), s, R_W, W_W, 0.24, tyre_m, rim_m, hub_m, lug=(14, 0.035, 0.13, 0.055), segs=22, dish=0.06, nuts=6)

    # ---------------------------------------------------------------- the chassis
    k.set_part("body")
    k.dens = 0.8
    for s in (1, -1):
        k.box("rail", (2.90, 0.10, 0.14), (-0.20, s * 0.28, 0.52), grey)
        k.box("pivot_post", (0.12, 0.06, 0.26), (PIV.x, s * 0.33, 0.63), grey)
    k.box("cross_front", (0.10, 0.46, 0.12), (1.17, 0, 0.52), grey)
    k.box("cross_mid", (0.10, 0.46, 0.12), (0.10, 0, 0.52), grey)
    k.tube("pivot_tube", [(PIV.x, 0.38, PIV.z), (PIV.x, -0.38, PIV.z)], 0.03, steel, segs=8)
    # the axles: the front one fixed and driven, the back one steered on a pin
    for xa in (AX_F, AX_R):
        k.tube("axle", [(xa, T_W - W_W / 2 + 0.02, R_W), (xa, -T_W + W_W / 2 - 0.02, R_W)], 0.065, grey, segs=10)
        k.rbox("diff", (0.30, 0.30, 0.28), (xa, 0, R_W), grey, r=0.06)
        for s in (1, -1):
            k.cyl("axle_flange", 0.13, 0.04, (xa, s * (T_W - W_W / 2 - 0.03), R_W), hub_m, rot=(PI / 2, 0, 0), segs=12)
    k.tube("prop_shaft", [(AX_F - 0.15, 0, R_W), (AX_R + 0.15, 0, R_W)], 0.03, steel, segs=6)
    k.tube("steer_ram", [(AX_R + 0.20, 0.30, R_W + 0.04), (AX_R + 0.20, -0.05, R_W + 0.04)], 0.03, black, segs=8)
    k.tube("steer_rod", [(AX_R + 0.20, -0.05, R_W + 0.04), (AX_R + 0.20, -0.40, R_W + 0.04)], 0.014, chrome, segs=6)
    k.tube("track_rod", [(AX_R - 0.16, T_W - 0.20, R_W), (AX_R - 0.16, -T_W + 0.20, R_W)], 0.014, steel, segs=6)
    # the skip's ram, lying under it
    k.tube("tip_ram", [(0.18, 0, 0.56), (0.62, 0, 0.66)], 0.045, black, segs=8)
    k.tube("tip_rod", [(0.62, 0, 0.66), (0.80, 0, 0.70)], 0.022, chrome, segs=6)
    # the back: a weight across the tail, a towing eye
    k.rbox("tail_weight", (0.16, 1.24, 0.34), (-1.70, 0, 0.62), grey, r=0.03)
    k.box("tow_eye", (0.10, 0.08, 0.03), (-1.80, 0, 0.56), steel)

    # ---------------------------------------------------------------- the engine and the driver's place
    k.dens = 1.0
    k.rbox("engine_cover", (0.80, 0.86, 0.62), (-1.22, 0, 0.93), red, r=0.04)
    k.box("cover_grille", (0.02, 0.58, 0.34), (-1.628, 0, 0.96), grille)
    for s in (1, -1):
        k.box("side_louvre", (0.40, 0.012, 0.22), (-1.25, s * 0.432, 0.98), grille)
    k.cyl("filler", 0.045, 0.04, (-1.02, 0.26, 1.255), black, segs=10)
    pipe(k, "exhaust", [(-1.36, -0.28, 1.20), (-1.36, -0.28, 1.36), (-1.36, -0.28, 1.39), (-1.36, -0.28, 1.66), (-1.36, -0.28, 1.69), (-1.36, -0.28, 1.86)],
         [0.022, 0.022, 0.05, 0.05, 0.02, 0.02], rust, segs=10)
    k.rbox("seat_base", (0.50, 0.56, 0.46), (-0.60, 0, 0.85), red, r=0.03)
    k.rbox("seat_pan", (0.44, 0.46, 0.08), SEAT - Vector((0, 0, 0.04)), seat_m, r=0.03)
    k.rbox("seat_back", (0.08, 0.44, 0.34), SEAT + Vector((-0.22, 0, 0.16)), seat_m, rot=(0, -0.15, 0), r=0.03)
    k.box("floor", (0.66, 1.08, 0.03), (-0.16, 0, 0.605), steel)
    for s in (1, -1):
        k.box("floor_kick", (0.66, 0.02, 0.07), (-0.16, s * 0.53, 0.64), grey)
        k.box("step", (0.26, 0.16, 0.025), (-0.22, s * 0.63, 0.36), steel)
        k.tube("step_hanger", [(-0.33, s * 0.56, 0.60), (-0.33, s * 0.63, 0.36), (-0.11, s * 0.63, 0.36), (-0.11, s * 0.56, 0.60)], 0.012, grey, segs=5)
    k.rbox("pedestal", (0.16, 0.30, 0.50), (-0.03, 0, 0.86), red, r=0.03)
    k.tube("column", [COL0, HUB - (HUB - COL0).normalized() * 0.02], 0.022, black, segs=8)
    for y in (-0.22, -0.34):
        k.tube("pedal", [(-0.02, y, 0.63), (0.04, y, 0.76)], 0.011, steel, segs=5)
        k.box("pedal_pad", (0.07, 0.08, 0.015), (0.04, y, 0.77), steel, rot=(0, -0.5, 0))
    k.tube("clutch", [(-0.02, 0.28, 0.63), (0.04, 0.28, 0.76)], 0.011, steel, segs=5)
    k.box("clutch_pad", (0.07, 0.08, 0.015), (0.04, 0.28, 0.77), steel, rot=(0, -0.5, 0))
    # the tip lever by his right hand, the gear lever by his left
    for (y, lean, nm) in ((-0.33, 0.06, "tip_lever"), (0.33, -0.04, "gear_lever")):
        top = Vector((-0.50 + lean, y, 1.34))
        k.tube(nm, [(-0.52, y * 0.82, 0.90), top], 0.011, steel, segs=5)
        k.cyl(nm + "_knob", 0.026, 0.045, top, black, segs=8)
    # mudguards over the back wheels
    for s in (1, -1):
        k.box("mudguard", (0.96, 0.36, 0.025), (AX_R, s * T_W, R_W + 0.50), red)
        k.box("mudguard_lip", (0.025, 0.36, 0.16), (AX_R - 0.48, s * T_W, R_W + 0.43), red)
        k.box("mudguard_stay", (0.05, 0.20, 0.30), (AX_R, s * 0.40, R_W + 0.36), grey)
    # the roll bar: a hoop behind the seat, a beacon on its corner
    post = [(-0.03, -0.03), (0.03, -0.03), (0.03, 0.03), (-0.03, 0.03)]
    k.sweep("roll_bar", [(-0.90, 0.50, 0.60), (-0.90, 0.50, 2.12), (-0.90, 0.42, 2.20), (-0.90, -0.42, 2.20), (-0.90, -0.50, 2.12), (-0.90, -0.50, 0.60)], post, grey, side=(1, 0, 0))
    for s in (1, -1):
        k.box("bar_hinge", (0.10, 0.09, 0.14), (-0.90, s * 0.50, 1.30), grey)
        k.tube("bar_stay", [(-0.90, s * 0.50, 1.20), (-1.30, s * 0.46, 0.70)], 0.02, grey, segs=5)
    k.cyl("beacon_base", 0.045, 0.03, (-0.90, 0.36, 2.245), black, segs=10)
    k.cyl("beacon", 0.04, 0.085, (-0.90, 0.36, 2.30), amber, segs=10)

    # ---------------------------------------------------------------- the skip
    k.set_part("skip", PIV)
    k.dens = 1.0
    rows = [
        [(0.10, 0.74, 1.42), (0.10, 0.37, 1.42), (0.10, 0.0, 1.42), (0.10, -0.37, 1.42), (0.10, -0.74, 1.42)],
        [(0.13, 0.74, 1.42), (0.22, 0.40, 0.80), (0.22, 0.0, 0.80), (0.22, -0.40, 0.80), (0.13, -0.74, 1.42)],
        [(1.10, 0.74, 1.40), (1.02, 0.40, 0.80), (1.02, 0.0, 0.80), (1.02, -0.40, 0.80), (1.10, -0.74, 1.40)],
        [(1.60, 0.67, 1.37), (1.78, 0.37, 1.31), (1.81, 0.0, 1.30), (1.78, -0.37, 1.31), (1.60, -0.67, 1.37)],
    ]
    k.grid("skip_shell", rows, inside, thickness=0.02, mat_inner=red)
    rim = [rows[1][0], rows[2][0], rows[3][0], rows[3][1], rows[3][2], rows[3][3], rows[3][4], rows[2][4], rows[1][4], rows[0][3], rows[0][2], rows[0][1]]
    k.tube("skip_rim", rim, 0.024, red, segs=6, closed=True)
    for y in (0.24, -0.24):
        k.box("skip_rib", (0.05, 0.05, 0.60), (0.135, y, 1.11), red, rot=(0, 0.16, 0))
        k.box("skip_runner", (0.92, 0.07, 0.06), (0.62, y * 1.2, 0.765), grey)
        k.box("skip_lug", (0.16, 0.05, 0.12), (PIV.x - 0.02, y * 1.2, 0.77), grey)
    for s in (1, -1):
        k.box("skip_side_rib", (0.05, 0.03, 0.66), (0.62, s * 0.585, 1.11), red, rot=(s * -0.50, 0, 0))

    # ---------------------------------------------------------------- the steering wheel
    axis = (COL0 - HUB).normalized()          # down the column
    k.part_pivot("steer", HUB)
    k.set_part("steer", HUB)
    tilt = math.atan2(-axis.x, -axis.z)
    side = Vector((0, 1, 0))
    fwd = side.cross(-axis).normalized()
    ring = [HUB + (fwd * math.cos(i / 18 * 2 * PI) + side * math.sin(i / 18 * 2 * PI)) * 0.19 for i in range(18)]
    k.sweep("wheel_rim", ring, [(0.016 * math.cos(j / 6 * 2 * PI), 0.016 * math.sin(j / 6 * 2 * PI)) for j in range(6)], black, side=-axis, closed=True, smooth=True)
    for i in range(3):
        a = i / 3 * 2 * PI + PI / 2
        k.tube("wheel_spoke", [HUB + axis * 0.03, HUB + (fwd * math.cos(a) + side * math.sin(a)) * 0.18], 0.009, steel, segs=5)
    k.cyl("wheel_boss", 0.035, 0.05, HUB + axis * 0.02, black, rot=(0, tilt, 0), segs=8)

    # ---------------------------------------------------------------- notes, previews, bake
    k.marks["driver_seat"] = [SEAT + Vector((0.04, 0, 0.10))]
    k.marks["bars"] = [HUB + side * 0.18 - axis * 0.02, HUB - side * 0.18 - axis * 0.02]
    k.marks["pegs"] = [Vector((-0.10, 0.24, 0.625)), Vector((-0.10, -0.24, 0.625))]
    k.marks["exhaust"] = [Vector((-1.36, -0.28, 1.88))]
    file_axis = [round(axis.x, 4), round(axis.z, 4), round(-axis.y, 4)]
    k.info.update(kind="dumper", wheel_radius=R_W, tyre_width=W_W, half_track=T_W, axle_front=AX_F, axle_rear=AX_R, steer_axis=file_axis, height=2.3, tinted=False, tip_deg=TIP_DEG)
    k.info["size"] = {"length": 3.63, "width": round(2 * T_W + W_W, 3), "seat": SEAT.z, "bar": 2.23}

    def pose_fn(part, ps):
        if part == "skip" and "skip" in ps:
            return turn_y(PIV, -ps["skip"])
        return None
    k.pose_fn = pose_fn

    T = (0, 0, 0.95)
    tipped = {"skip": TIP_DEG, "wheel_rl": -22, "wheel_rr": -22}
    views = views_of((
        ("side", (0.0, 7.5, 1.3), T, 40),
        ("off", (0.0, -7.5, 1.3), T, 40),
        ("near", (4.6, 4.2, 2.2), T, 38),
        ("rear", (-4.8, 3.4, 2.3), T, 38),
        ("front", (6.5, 0.0, 1.5), (0, 0, 1.0), 45),
        ("seat", (-2.4, 1.8, 2.7), (-0.2, 0, 1.1), 35),
        ("top", (0.05, -0.05, 7.5), (0, 0, 0), 40),
        ("tip", (4.4, 4.4, 2.0), T, 38, tipped),
        ("tipside", (0.0, 7.5, 1.3), T, 40, tipped),
    ))
    if QUICK:
        return k.quick(name + "_q", views)
    res = k.finish(name, tex=int(ARGS.get("tex", 1024)), views=views, explode=("wheel_",), samples_see=8)
    return {"tris": res["total_tris"], "parts": {p: s["tris"] for p, s in res["parts"].items()}, "pivots": res["pivots"], "previews": res["previews"]}


# =================================================================== the excavator
TR_X, TR_R, TR_Y, TR_W = 1.15, 0.34, 0.85, 0.45     # tracks: the end wheels' x, their radius over the pads, the tracks' y and width
HP = Vector((0.0, 0.0, 0.90))                       # the slew ring
YB = -0.15                                          # the arm's plane
BF = Vector((0.70, YB, 1.45))                       # the boom's foot pin
DP = Vector((4.30, YB, 1.45))                       # the pin at the boom's end
BP = Vector((6.20, YB, 1.45))                       # the pin at the dipper's end
BUCKET = [(-0.22, 0.10), (0.10, 0.13), (0.40, -0.05), (0.50, -0.40), (0.37, -0.72), (0.05, -0.88), (-0.33, -0.84)]   # its side, from its pin
TEETH = (-0.47, -0.82)
# the rams' ends, as built: (part, point) to (part, point)
RAMS = (
    (("house", Vector((1.08, YB, 1.12))), ("boom", Vector((2.30, YB, 1.72)))),
    (("boom", Vector((2.55, YB, 2.30))), ("dipper", Vector((3.90, YB, 1.76)))),
    (("dipper", Vector((4.55, YB, 1.72))), ("bucket", Vector((6.00, YB, 1.60)))),
)


def arm_matrices(ps):
    """Each part's matrix for a pose {house, boom, dipper, bucket: degrees}."""
    m = {"body": Matrix.Identity(4)}
    m["house"] = Matrix.Translation(HP) @ Matrix.Rotation(math.radians(ps.get("house", 0.0)), 4, "Z") @ Matrix.Translation(-HP)
    m["glass"] = m["house"]
    m["boom"] = m["house"] @ turn_y(BF, ps.get("boom", 0.0))
    m["dipper"] = m["boom"] @ turn_y(DP, ps.get("dipper", 0.0))
    m["bucket"] = m["dipper"] @ turn_y(BP, ps.get("bucket", 0.0))
    return m


def bucket_low(ps):
    """The lowest point of the bucket in a pose, and where its pin is."""
    m = arm_matrices(ps)["bucket"]
    pts = [m @ Vector((BP.x + x, YB, BP.z + z)) for (x, z) in BUCKET + [TEETH]]
    return min(p.z for p in pts), m @ BP


def solve(dipper, tilt, low):
    """The pose with the dipper turned `dipper` from the boom and the bucket turned `tilt` from
    level in all, whose bucket's lowest point is at height `low`: the boom's angle is found."""
    lo, hi = -30.0, 70.0
    for _ in range(40):
        b = (lo + hi) / 2
        ps = {"boom": b, "dipper": dipper, "bucket": tilt - b - dipper}
        if bucket_low(ps)[0] < low:
            lo = b
        else:
            hi = b
    return {n: round(v, 1) for n, v in ps.items()}


def excavator():
    scene = hwm.reset()
    k = carkit.CarKit(scene)
    k.sun_z = float(ARGS.get("sun", 45))
    name = "prop_excavator"

    blue = k.mat_body("plant_blue_grey", (0.13, 0.19, 0.24), dirt=0.7, dirt_z=(0.9, 2.6), mottle=0.14, rough=0.6)
    arm = k.mat_body("arm_blue_grey", (0.13, 0.19, 0.24), dirt=0.35, dirt_z=(-3.0, 6.0), mottle=0.18, rough=0.6)
    grey = k.mat_body("frame_grey", (0.05, 0.052, 0.055), dirt=0.95, dirt_z=(0.3, 1.3), mottle=0.18, rough=0.75)
    cast = k.mat_body("weight_grey", (0.085, 0.088, 0.09), dirt=0.6, dirt_z=(0.9, 2.2), mottle=0.2, rough=0.8)
    track = k.mat_body("track_steel", (0.07, 0.06, 0.05), dirt=0.95, dirt_z=(-1.0, 1.6), mottle=0.3, rough=0.85)
    steel = k.mat("bare_steel", (0.20, 0.19, 0.18), rough=0.55, metal=0.7, wear=0.4)
    worn = k.mat("worn_steel", (0.30, 0.28, 0.26), rough=0.5, metal=0.8, wear=0.5)
    rust = k.mat("rusty_steel", (0.16, 0.08, 0.04), rough=0.85, metal=0.2, wear=0.5)
    black = k.mat_paint("black_paint", (0.02, 0.02, 0.022), rough=0.6, mottle=0.15)
    seat_m = k.mat_paint("seat_vinyl", (0.03, 0.03, 0.032), rough=0.7, mottle=0.2, mottle_scale=120)
    lining = k.mat_paint("cab_lining", (0.10, 0.10, 0.10), rough=0.8, mottle=0.1)
    grille = k.mat_grad("grille_mesh", (0.015, 0.015, 0.016), (0.05, 0.05, 0.052), 1.0, 1.9, rough=0.7, bands=(0.035, 0.5, "Z"))
    glass = k.mat("cab_glass", (0.03, 0.04, 0.045), rough=0.1)
    hose = k.mat("hose_rubber", (0.015, 0.015, 0.016), rough=0.8)
    lens = k.mat("lamp_lens", (0.75, 0.72, 0.60), rough=0.2)

    # ---------------------------------------------------------------- the undercarriage
    k.set_part("body")
    k.dens = 0.7
    n_arc = 7
    for s in (1, -1):
        y = s * TR_Y
        path = [Vector((-TR_X, y, 2 * TR_R - 0.03)), Vector((TR_X, y, 2 * TR_R - 0.03))]
        path += [Vector((TR_X + (TR_R - 0.03) * math.sin(i / n_arc * PI), y, TR_R + (TR_R - 0.03) * math.cos(i / n_arc * PI))) for i in range(1, n_arc)]
        path += [Vector((TR_X, y, 0.03)), Vector((-TR_X, y, 0.03))]
        path += [Vector((-TR_X - (TR_R - 0.03) * math.sin(i / n_arc * PI), y, TR_R - (TR_R - 0.03) * math.cos(i / n_arc * PI))) for i in range(1, n_arc)]
        k.sweep("track", path, [(-TR_W / 2, -0.025), (TR_W / 2, -0.025), (TR_W / 2, 0.025), (-TR_W / 2, 0.025)], track, side=(0, 1, 0), closed=True)
        # the pads' bars, all the way round
        length = 4 * TR_X + 2 * PI * TR_R
        n_pad = 38
        for i in range(n_pad):
            d = i / n_pad * length
            if d < 2 * TR_X:
                p, a = Vector((-TR_X + d, y, 2 * TR_R)), 0.0
            elif d < 2 * TR_X + PI * TR_R:
                a = (d - 2 * TR_X) / TR_R
                p = Vector((TR_X + TR_R * math.sin(a), y, TR_R + TR_R * math.cos(a)))
            elif d < 4 * TR_X + PI * TR_R:
                p, a = Vector((TR_X - (d - 2 * TR_X - PI * TR_R), y, 0.0)), PI
            else:
                a = PI + (d - 4 * TR_X - PI * TR_R) / TR_R
                p = Vector((-TR_X + TR_R * math.sin(a), y, TR_R + TR_R * math.cos(a)))
            inwards = Vector((-math.sin(a), 0, -math.cos(a)))
            k.box("pad_bar", (0.07, TR_W + 0.02, 0.03), p + inwards * 0.015, track, rot=(0, a, 0))
        k.dens = 0.6
        k.rbox("track_frame", (2 * TR_X - 0.1, 0.26, 0.26), (0, y, TR_R), grey, r=0.03)
        for x in (-TR_X, TR_X):
            k.cyl("end_wheel", TR_R - 0.06, 0.20, (x, y, TR_R), grey, rot=(PI / 2, 0, 0), segs=14)
            k.cyl("end_hub", 0.11, 0.30, (x, y, TR_R), steel, rot=(PI / 2, 0, 0), segs=8)
        for i in range(5):
            k.cyl("roller", 0.085, 0.24, (-0.72 + i * 0.36, y, 0.135), grey, rot=(PI / 2, 0, 0), segs=8)
        k.cyl("top_roller", 0.07, 0.24, (0.0, y, 2 * TR_R - 0.125), grey, rot=(PI / 2, 0, 0), segs=8)
        k.dens = 0.7
    k.rbox("centre_frame", (1.30, 2 * TR_Y - 0.2, 0.30), (0, 0, 0.52), grey, r=0.04)
    k.cyl("slew_ring", 0.56, 0.20, (0, 0, 0.79), grey, segs=20)
    k.cyl("slew_teeth", 0.60, 0.05, (0, 0, 0.86), steel, segs=20)
    # the blade, down on the ground in front
    blade = [(TR_X + 0.62, 0.0), (TR_X + 0.70, 0.02), (TR_X + 0.66, 0.24), (TR_X + 0.70, 0.46), (TR_X + 0.62, 0.48), (TR_X + 0.58, 0.24)]
    plate(k, "blade", blade, -TR_Y - TR_W / 2, TR_Y + TR_W / 2, grey)
    for s in (1, -1):
        k.box("blade_arm", (0.72, 0.08, 0.12), (TR_X + 0.28, s * 0.42, 0.26), grey, rot=(0, 0.12, 0))
        k.box("blade_end", (0.14, 0.03, 0.50), (TR_X + 0.66, s * (TR_Y + TR_W / 2), 0.25), grey)

    # ---------------------------------------------------------------- the house
    k.set_part("house", HP)
    k.dens = 0.9
    k.rbox("deck", (2.62, 2.04, 0.12), (-0.15, 0, 0.98), grey, r=0.02)
    k.rbox("engine_house", (1.22, 2.00, 0.86), (-0.80, 0, 1.47), blue, r=0.05)
    k.rbox("counterweight", (0.34, 2.00, 0.72), (-1.50, 0, 1.40), cast, r=0.10)
    k.box("rear_grille", (0.02, 1.20, 0.34), (-1.674, 0, 1.56), grille)
    for s in (1, -1):
        k.box("side_louvre", (0.70, 0.012, 0.42), (-0.80, s * 1.002, 1.52), grille)
    k.rbox("tank_box", (1.18, 0.62, 0.62), (0.44, -0.70, 1.35), blue, r=0.04)
    k.cyl("tank_cap", 0.05, 0.04, (0.10, -0.70, 1.68), black, segs=10)
    k.tube("hand_rail", [(-0.10, -0.98, 1.66), (-0.10, -0.98, 1.92), (0.95, -0.98, 1.92), (0.95, -0.98, 1.66)], 0.014, black, segs=6)
    pipe(k, "exhaust", [(-1.10, -0.55, 1.88), (-1.10, -0.55, 2.02), (-1.10, -0.55, 2.05), (-1.10, -0.55, 2.36), (-1.10, -0.55, 2.39), (-1.10, -0.55, 2.56)],
         [0.03, 0.03, 0.07, 0.07, 0.028, 0.028], rust, segs=10)
    pipe(k, "air_intake", [(-0.55, -0.55, 1.88), (-0.55, -0.55, 2.10), (-0.55, -0.55, 2.12), (-0.55, -0.55, 2.22)], [0.045, 0.045, 0.085, 0.085], black, segs=10)
    for s in (1, -1):
        k.box("boom_cheek", (0.56, 0.04, 0.70), (0.72, YB + s * 0.19, 1.32), blue)
    k.tube("foot_pin", [(BF.x, YB + 0.23, BF.z), (BF.x, YB - 0.23, BF.z)], 0.045, steel, segs=8)
    k.box("ram_lug", (0.14, 0.20, 0.12), RAMS[0][0][1], grey)
    # the cab, on the left at the front: a frame, low panels, a roof; the panes are part `glass`
    cx0, cx1, cy0, cy1, cz0, cz1 = -0.05, 1.15, 0.12, 1.00, 1.04, 2.70
    sill = 1.62
    for x in (cx0, cx1):
        for y in (cy0, cy1):
            k.box("cab_post", (0.07, 0.07, cz1 - cz0), (x, y, (cz0 + cz1) / 2), blue)
    k.rbox("cab_roof", (cx1 - cx0 + 0.12, cy1 - cy0 + 0.12, 0.08), ((cx0 + cx1) / 2, (cy0 + cy1) / 2, cz1 + 0.02), blue, r=0.03)
    k.box("cab_ceiling", (cx1 - cx0, cy1 - cy0, 0.01), ((cx0 + cx1) / 2, (cy0 + cy1) / 2, cz1 - 0.03), lining)
    k.box("cab_floor", (cx1 - cx0, cy1 - cy0, 0.02), ((cx0 + cx1) / 2, (cy0 + cy1) / 2, cz0 + 0.01), lining)
    for y in (cy0, cy1):
        k.box("cab_side", (cx1 - cx0, 0.04, sill - cz0), ((cx0 + cx1) / 2, y, (cz0 + sill) / 2), blue)
        k.box("cab_top_rail", (cx1 - cx0, 0.06, 0.07), ((cx0 + cx1) / 2, y, cz1 - 0.035), blue)
    k.box("door_post", (0.05, 0.05, cz1 - sill), (0.42, cy1, (sill + cz1) / 2), blue)
    k.box("door_handle", (0.12, 0.02, 0.03), (0.52, cy1 + 0.03, 1.50), black)
    k.box("cab_rear", (0.04, cy1 - cy0, sill - cz0), (cx0, (cy0 + cy1) / 2, (cz0 + sill) / 2), blue)
    k.box("cab_front", (0.04, cy1 - cy0, 0.32), (cx1, (cy0 + cy1) / 2, cz0 + 0.16), blue)
    for x in (cx0, cx1):
        k.box("cab_head_rail", (0.06, cy1 - cy0, 0.07), (x, (cy0 + cy1) / 2, cz1 - 0.035), blue)
    # inside: the seat, a lever each side on its console
    k.rbox("cab_seat_base", (0.46, 0.50, 0.34), (0.28, 0.56, cz0 + 0.19), black, r=0.03)
    k.rbox("cab_seat", (0.46, 0.48, 0.10), (0.30, 0.56, cz0 + 0.41), seat_m, r=0.04)
    k.rbox("cab_seat_back", (0.10, 0.46, 0.62), (0.06, 0.56, cz0 + 0.74), seat_m, rot=(0, -0.12, 0), r=0.04)
    for y in (0.26, 0.86):
        k.rbox("console", (0.42, 0.12, 0.42), (0.42, y, cz0 + 0.23), black, r=0.02)
        k.tube("lever", [(0.56, y, cz0 + 0.44), (0.60, y, cz0 + 0.66)], 0.012, steel, segs=5)
        k.cyl("lever_knob", 0.024, 0.04, (0.60, y, cz0 + 0.68), black, segs=8)
    for y in (0.46, 0.66):
        k.tube("travel_lever", [(0.92, y, cz0 + 0.02), (0.90, y, cz0 + 0.62)], 0.010, steel, segs=5)
    # two work lamps on the cab's brow
    for y in (cy0 + 0.16, cy1 - 0.16):
        k.box("work_lamp", (0.07, 0.14, 0.09), (cx1 + 0.06, y, cz1 + 0.10), black)
        k.box("work_lens", (0.012, 0.12, 0.07), (cx1 + 0.10, y, cz1 + 0.10), lens)
    k.set_part("glass", HP)
    k.box("pane_front", (0.012, cy1 - cy0 - 0.07, cz1 - cz0 - 0.39), (cx1, (cy0 + cy1) / 2, (cz0 + 0.32 + cz1 - 0.07) / 2), glass)
    k.box("pane_rear", (0.012, cy1 - cy0 - 0.07, cz1 - sill - 0.07), (cx0, (cy0 + cy1) / 2, (sill + cz1 - 0.07) / 2), glass)
    for y in (cy0, cy1):
        k.box("pane_side", (cx1 - cx0 - 0.07, 0.012, cz1 - sill - 0.07), ((cx0 + cx1) / 2, y, (sill + cz1 - 0.07) / 2), glass)

    # ---------------------------------------------------------------- the boom
    k.set_part("boom", BF)
    k.dens = 0.9
    beam(k, "boom", [(0.70, 1.45, 0.40), (1.60, 1.83, 0.48), (2.40, 2.00, 0.50), (3.40, 1.78, 0.38), (4.30, 1.45, 0.26)], YB, 0.30, arm)
    k.tube("boom_foot", [(BF.x, YB + 0.17, BF.z), (BF.x, YB - 0.17, BF.z)], 0.16, arm, segs=10)
    k.tube("boom_nose", [(DP.x, YB + 0.19, DP.z), (DP.x, YB - 0.19, DP.z)], 0.11, arm, segs=10)
    k.box("ram_lug", (0.16, 0.36, 0.12), RAMS[0][1][1] + Vector((0, 0, 0.03)), arm)
    k.box("ram_lug", (0.18, 0.14, 0.14), RAMS[1][0][1] - Vector((0, 0, 0.05)), arm)
    for s in (1, -1):
        k.tube("boom_hose", [(1.0, YB + s * 0.10, 1.83), (1.65, YB + s * 0.10, 2.10), (2.40, YB + s * 0.10, 2.27), (3.40, YB + s * 0.10, 1.99), (4.05, YB + s * 0.10, 1.70)], 0.014, hose, segs=5)

    # ---------------------------------------------------------------- the dipper
    k.set_part("dipper", DP)
    beam(k, "dipper", [(3.86, 1.70, 0.14), (4.30, 1.50, 0.36), (5.30, 1.47, 0.26), (6.20, 1.45, 0.18)], YB, 0.22, arm)
    k.tube("dipper_pin", [(DP.x, YB + 0.22, DP.z), (DP.x, YB - 0.22, DP.z)], 0.04, steel, segs=8)
    k.box("ram_lug", (0.14, 0.12, 0.12), RAMS[2][0][1] - Vector((0, 0, 0.04)), arm)
    k.tube("dipper_nose", [(BP.x, YB + 0.13, BP.z), (BP.x, YB - 0.13, BP.z)], 0.085, arm, segs=10)

    # ---------------------------------------------------------------- the bucket
    k.set_part("bucket", BP)
    bw = 0.70
    outline = [(BP.x + x, BP.z + z) for (x, z) in BUCKET]
    rows = [[(x, YB - bw / 2, z), (x, YB + bw / 2, z)] for (x, z) in outline]
    k.grid("bucket_shell", rows, grey, thickness=0.025, mat_inner=worn)
    for s in (1, -1):
        y = YB + s * bw / 2
        plate(k, "bucket_side", outline, y + s * 0.002, y + s * 0.022, grey)
        k.box("bucket_ear", (0.34, 0.03, 0.26), (BP.x - 0.08, YB + s * 0.15, BP.z + 0.10), grey)
    edge = Vector((BP.x + BUCKET[-1][0], YB, BP.z + BUCKET[-1][1]))
    k.box("cutting_edge", (0.12, bw, 0.03), edge + Vector((0.03, 0, 0.0)), worn, rot=(0, 0.1, 0))
    for i in range(4):
        k.box("tooth", (0.17, 0.07, 0.045), edge + Vector((-0.08, (i - 1.5) * 0.19, 0.01)), worn, rot=(0, 0.1, 0))
    k.tube("bucket_pin", [(BP.x, YB + 0.18, BP.z), (BP.x, YB - 0.18, BP.z)], 0.035, steel, segs=8)

    # ---------------------------------------------------------------- notes, previews, bake
    parked = solve(-135.0, -24.0, 0.0)
    dug = solve(-80.0, -62.0, -0.50)
    dug["house"] = 0.0
    k.info.update(kind="excavator", poses={"parked": parked, "dug_in": dug}, height=2.76,
                  rams=[[a[0], [round(a[1].x, 3), round(a[1].z, 3), round(-a[1].y, 3)], b[0], [round(b[1].x, 3), round(b[1].z, 3), round(-b[1].y, 3)]] for a, b in RAMS])
    k.info["size"] = {"tracks": [round(2 * (TR_X + TR_R), 2), round(2 * TR_Y + TR_W, 2), round(2 * TR_R, 2)], "house": [2.87, 2.04], "cab_roof": 2.76}
    k.pose_fn = lambda part, ps: arm_matrices(ps).get(part) if ps else None

    T = (1.6, 0, 1.3)
    slewed = dict(dug, house=35.0)
    views = views_of((
        ("parked", (2.0, 12.0, 2.2), T, 40, parked),
        ("dug", (2.6, 13.5, 2.2), (2.4, 0, 1.2), 40, dug),
        ("near", (7.5, 6.5, 3.2), T, 36, parked),
        ("off", (2.0, -12.0, 2.2), T, 40, parked),
        ("rear", (-7.0, 5.0, 3.4), (0.6, 0, 1.3), 36, parked),
        ("front", (11.0, 0.6, 2.2), (0, 0, 1.4), 40, parked),
        ("slew", (8.5, 8.5, 4.5), (1.5, 0.5, 1.0), 36, slewed),
        ("cab", (3.2, 3.4, 2.4), (0.5, 0.6, 1.8), 40, parked),
        ("top", (0.1, -0.1, 16.0), (1.6, 0, 0), 40, parked),
        ("bucket", (4.6, 3.0, 1.6), (3.1, 0, 0.5), 40, parked),
        ("bind", (3.0, 13.0, 2.2), (3.0, 0, 1.3), 40),
    ))
    if QUICK:
        r = k.quick(name + "_q", views)
        r["poses"] = k.info["poses"]
        return r
    res = k.finish(name, tex=int(ARGS.get("tex", 1024)), views=views, explode=(), samples_see=8)
    return {"tris": res["total_tris"], "parts": {p: s["tris"] for p, s in res["parts"].items()}, "pivots": res["pivots"], "poses": k.info["poses"], "previews": res["previews"]}


result = excavator() if KIND == "excavator" else dumper()
