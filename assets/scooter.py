# The mobility scooter: a generic British pavement scooter of the late 90s, Class 2/3 style, of no
# real make (no maker's name, badge, decal or livery): four small pneumatic wheels under a moulded
# front shroud and a rear shroud in one colour (tinted by the game: the `_paint` part is baked
# neutral grey), a long rubber-matted footplate between them, a padded swivel captain's seat with
# a headrest and flip-up armrests on a post, an angled tiller with its console, a loop handle with
# thumb levers, a headlamp and a rear-view mirror, a wire basket hung on the front of the tiller, a
# bag on the back of the seat and a walking stick in its holder, tail and indicator lamps, anti-tip
# wheels behind.
#
#   harness/remote.sh blender run assets/scooter.py              bake and export
#   harness/remote.sh blender run assets/scooter.py quick=1      unbaked previews
#   ... views=side,front   only these previews        tex=1024   atlas size
#
# Output: game/assets/car_scooter.{hwm,png,json}, car_scooter_n.png, car_scooter_r.png (the
# vehicles' format, assets/CARS.md, baked by carkit.CarKit.finish); previews in
# assets/out/car_scooter_*.png. x is forward, y is left, z is up; the origin is on the ground
# halfway between the axles.
#
# Parts: body (chassis, footplate, seat, armrests, bag, stick, lamps, bumpers), body_paint (the
# shrouds and the footplate's skirts), wheel_fl wheel_fr (steered) wheel_rl wheel_rr, and
# handlebar (the tiller: its column, console, loop handle, levers, headlamp, mirror and the basket
# hung on it), turned about the column (the .json's `steer_axis` points down it).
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
import bmesh
from mathutils import Vector
from farm_parts import pipe, wheel

ARGS = globals().get("ARGS", {})
QUICK = bool(ARGS.get("quick", 0))
VIEWS = set(str(ARGS.get("views", "")).split(",")) - {""}
PI = math.pi

# ---------------------------------------------------------------- dimensions (metres)
R_F, R_R = 0.125, 0.145            # wheels' radii: front, back
W_F, W_R = 0.085, 0.095            # tyre widths
T_F, T_R = 0.235, 0.245            # half tracks
AX_F, AX_R = 0.42, -0.42           # axles
DECK_Z = 0.17                      # top of the footplate
SEAT = Vector((-0.34, 0.0, 0.72))  # top of the cushion, at its middle
HEAD = Vector((0.20, 0.0, 0.86))   # top of the tiller's column (the pivot)
FOOT = Vector((0.33, 0.0, 0.44))   # where the column goes into the front shroud
GRIP_Y = 0.205


def loft(k, name, sections, mat, smooth=True, sharp=50):
    """A closed shell through `sections` [(y, [(x, z)...])], each the same number of points round,
    in order across the model; the two end sections are capped."""
    bm = bmesh.new()
    rings = [[bm.verts.new((x, y, z)) for (x, z) in prof] for (y, prof) in sections]
    m = len(sections[0][1])
    for i in range(len(rings) - 1):
        for j in range(m):
            bm.faces.new((rings[i][j], rings[i][(j + 1) % m], rings[i + 1][(j + 1) % m], rings[i + 1][j]))
    bm.faces.new(rings[0])
    bm.faces.new(rings[-1][::-1])
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    ob = k._add(name, bm, mat, smooth=smooth)
    k.sharp(ob, sharp)
    return ob


def rounded(prof, half, r, n=3):
    """The sections of a shell of profile `prof` across +-`half`, its ends rounded over `r`: towards
    each end the profile shrinks about its middle (most in height) along a quarter circle."""
    cx = sum(p[0] for p in prof) / len(prof)
    cz = sum(p[1] for p in prof) / len(prof)

    def shrink(f):
        return [(cx + (x - cx) * (1 - (1 - f) * 0.3), cz + (z - cz) * f) for (x, z) in prof]
    ends = [(half - r + r * math.sin(i / n * PI / 2), 0.62 + 0.38 * math.cos(i / n * PI / 2)) for i in range(1, n + 1)]
    out = [(-y, shrink(f)) for (y, f) in reversed(ends)] + [(-(half - r), prof), (half - r, prof)] + [(y, shrink(f)) for (y, f) in ends]
    return out


def build():
    scene = hwm.reset()
    k = carkit.CarKit(scene)
    k.sun_z = float(ARGS.get("sun", 45))
    name = "car_scooter"

    # ---------------------------------------------------------------- materials (linear colours)
    shell = k.mat_body("shroud_paint", (0.62, 0.62, 0.62), dirt=0.25, dirt_z=(0.10, 0.32), mottle=0.04, rough=0.32)
    black = k.mat_paint("black_plastic", (0.018, 0.018, 0.02), rough=0.55, mottle=0.12)
    grey = k.mat_paint("grey_plastic", (0.09, 0.09, 0.095), rough=0.6, mottle=0.1)
    vinyl = k.mat_paint("seat_vinyl", (0.035, 0.036, 0.04), rough=0.5, mottle=0.18, mottle_scale=140)
    mat_rub = k.mat_grad("deck_mat", (0.012, 0.012, 0.013), (0.04, 0.04, 0.042), -0.2, 0.4, rough=0.85, axis="X", bands=(0.018, 0.5, "X"))
    chrome = k.mat("chrome", (0.62, 0.62, 0.62), rough=0.18, metal=1.0)
    steel = k.mat("frame_steel", (0.05, 0.05, 0.055), rough=0.5, metal=0.5, wear=0.2)
    tyre_m = k.mat_paint("tyre_rubber", (0.022, 0.022, 0.022), rough=0.9, mottle=0.2, mottle_scale=60)
    rim_m = k.mat_paint("rim_silver", (0.42, 0.42, 0.43), rough=0.4, mottle=0.08)
    hub_m = k.mat("hub_grey", (0.12, 0.12, 0.13), rough=0.6, metal=0.4)
    rubber = k.mat("grip_rubber", (0.02, 0.02, 0.022), rough=0.9)
    lens = k.mat("lamp_lens", (0.80, 0.78, 0.68), rough=0.15)
    red = k.mat("lamp_red", (0.48, 0.02, 0.015), rough=0.25)
    amber = k.mat("lamp_amber", (0.85, 0.32, 0.02), rough=0.25)
    glass = k.mat("mirror_glass", (0.30, 0.33, 0.36), rough=0.05, metal=0.9)
    wire = k.mat("basket_wire", (0.035, 0.035, 0.04), rough=0.45, metal=0.5)
    wood = k.mat_paint("stick_wood", (0.16, 0.075, 0.03), rough=0.45, mottle=0.25, mottle_scale=30)
    bag_m = k.mat_cloth("bag_tartan", (0.025, 0.035, 0.09), weave=0.2, period=0.004, check=(0.30, 0.03, 0.03), check_period=0.035, check_amt=0.6, rough=0.9)
    dash_m = k.mat_grad("dash_gauge", (0.55, 0.05, 0.02), (0.05, 0.45, 0.06), -0.05, 0.05, rough=0.3, axis="Y")

    # ---------------------------------------------------------------- wheels: pneumatic, ribbed
    for part, xa, s, r, w, tr in (("wheel_fl", AX_F, 1, R_F, W_F, T_F), ("wheel_fr", AX_F, -1, R_F, W_F, T_F), ("wheel_rl", AX_R, 1, R_R, W_R, T_R), ("wheel_rr", AX_R, -1, R_R, W_R, T_R)):
        wheel(k, part, (xa, s * tr, r), s, r, w, r * 0.52, tyre_m, rim_m, hub_m, ribs=2, segs=16, dish=0.012, nuts=5)
        c = Vector((xa, s * tr, r))
        # the rim's spokes: five, moulded, and a hub cap
        k.dens = 0.6
        for i in range(5):
            a = i / 5 * 2 * PI
            d = Vector((math.cos(a), 0, math.sin(a)))
            k.box("spoke", (0.012, 0.012, r * 0.42), c + d * r * 0.30 + Vector((0, s * w * 0.30, 0)), rim_m, rot=(0, -a + PI / 2, 0))
        k.cyl("hub_cap", r * 0.16, 0.012, c + Vector((0, s * w * 0.40, 0)), black, rot=(PI / 2, 0, 0), segs=10)
        k.dens = 1.0

    # ---------------------------------------------------------------- the chassis and footplate
    k.set_part("body")
    k.dens = 0.7
    k.box("chassis", (1.08, 0.30, 0.07), (-0.06, 0, 0.115), steel)
    k.box("cross_front", (0.06, 2 * T_F - W_F - 0.02, 0.04), (AX_F, 0, R_F), steel)
    k.rbox("transaxle", (0.16, 2 * T_R - W_R - 0.04, 0.12), (AX_R, 0, R_R), grey, r=0.03)
    k.cyl("motor", 0.06, 0.20, (AX_R + 0.10, -0.08, R_R + 0.02), grey, rot=(0, PI / 2, 0), segs=12)
    k.box("deck", (0.52, 0.46, 0.035), (0.05, 0, DECK_Z - 0.0175), steel)
    k.dens = 1.0
    k.box("deck_mat", (0.50, 0.44, 0.006), (0.05, 0, DECK_Z + 0.003), mat_rub)
    # anti-tip wheels behind, on their stays
    for s in (1, -1):
        k.tube("antitip_stay", [(-0.66, s * 0.16, 0.15), (-0.76, s * 0.17, 0.11), (-0.80, s * 0.17, 0.06)], 0.011, steel, segs=6)
        k.cyl("antitip_wheel", 0.035, 0.022, (-0.80, s * 0.17, 0.045), black, rot=(PI / 2, 0, 0), segs=10)
    # bumpers: black rubber across the nose and the tail
    k.rbox("bumper_front", (0.05, 0.50, 0.07), (0.685, 0, 0.215), black, r=0.02)
    k.rbox("bumper_rear", (0.05, 0.50, 0.07), (-0.765, 0, 0.215), black, r=0.02)

    # ---------------------------------------------------------------- the shrouds (tinted)
    k.set_part("body_paint")
    k.dens = 1.1
    front = [(0.22, 0.20), (0.22, 0.38), (0.26, 0.46), (0.36, 0.50), (0.50, 0.49), (0.60, 0.45), (0.67, 0.37), (0.70, 0.28), (0.69, 0.21), (0.62, 0.19)]
    loft(k, "front_shroud", rounded(front, 0.30, 0.08), shell)
    rear = [(-0.14, 0.17), (-0.15, 0.40), (-0.19, 0.46), (-0.30, 0.48), (-0.62, 0.47), (-0.72, 0.43), (-0.77, 0.34), (-0.78, 0.24), (-0.75, 0.17), (-0.44, 0.31), (-0.30, 0.31)]
    loft(k, "rear_shroud", rounded(rear, 0.31, 0.08), shell)
    k.dens = 0.8
    for s in (1, -1):
        k.rbox("deck_skirt", (0.50, 0.025, 0.07), (0.05, s * 0.235, DECK_Z - 0.025), shell, r=0.01)

    # ---------------------------------------------------------------- lamps on the shrouds
    k.set_part("body")
    k.dens = 0.8
    for s in (1, -1):
        k.rbox("tail_lamp", (0.02, 0.09, 0.05), (-0.777, s * 0.17, 0.33), red, r=0.008)
        k.rbox("rear_indicator", (0.02, 0.05, 0.035), (-0.765, s * 0.26, 0.40), amber, r=0.008)
        k.rbox("front_indicator", (0.04, 0.05, 0.035), (0.655, s * 0.245, 0.40), amber, r=0.01, rot=(0, 0, s * 0.5))
        k.cyl("reflector", 0.022, 0.008, (0.70, s * 0.16, 0.285), lens, rot=(0, PI / 2, 0), segs=10)
    k.box("charge_cover", (0.05, 0.004, 0.035), (-0.25, -0.31, 0.38), black)
    k.rbox("freewheel_lever", (0.07, 0.02, 0.025), (-0.70, 0.12, 0.455), red, r=0.008)

    # ---------------------------------------------------------------- the seat: a swivel captain's chair
    k.dens = 0.8
    k.cyl("seat_post", 0.032, 0.14, (SEAT.x, 0, 0.53), chrome, segs=12)
    k.cyl("swivel_plate", 0.12, 0.02, (SEAT.x, 0, 0.61), black, segs=16)
    k.tube("swivel_lever", [(SEAT.x + 0.10, -0.10, 0.62), (SEAT.x + 0.22, -0.22, 0.615)], 0.008, chrome, segs=5)
    k.cyl("swivel_knob", 0.015, 0.03, (SEAT.x + 0.235, -0.235, 0.615), red, segs=8)
    k.rbox("seat_base", (0.42, 0.44, 0.05), (SEAT.x, 0, 0.635), black, r=0.015)
    k.dens = 1.1
    k.rbox("cushion", (0.46, 0.48, 0.10), (SEAT.x, 0, SEAT.z - 0.05), vinyl, r=0.045, seg=3)
    k.rbox("cushion_welt", (0.03, 0.46, 0.06), (SEAT.x + 0.20, 0, SEAT.z - 0.045), vinyl, r=0.015)
    back = Vector((SEAT.x - 0.245, 0, SEAT.z + 0.26))
    k.rbox("backrest", (0.11, 0.46, 0.50), back, vinyl, rot=(0, -0.17, 0), r=0.045, seg=3)
    k.rbox("backrest_shell", (0.03, 0.44, 0.46), back + Vector((-0.07, 0, -0.01)), black, rot=(0, -0.17, 0), r=0.012)
    for s in (1, -1):
        k.tube("headrest_post", [back + Vector((-0.06, s * 0.08, 0.22)), back + Vector((-0.07, s * 0.08, 0.32))], 0.008, chrome, segs=6)
    k.rbox("headrest", (0.10, 0.28, 0.14), back + Vector((-0.08, 0, 0.37)), vinyl, rot=(0, -0.17, 0), r=0.04)
    # flip-up armrests, hinged on the back's frame
    for s in (1, -1):
        y = s * 0.265
        k.cyl("arm_hinge", 0.022, 0.05, (SEAT.x - 0.20, y, SEAT.z + 0.13), chrome, rot=(PI / 2, 0, 0), segs=10)
        k.tube("arm_frame", [(SEAT.x - 0.20, y, SEAT.z + 0.13), (SEAT.x + 0.14, y, SEAT.z + 0.12)], 0.013, black, segs=6)
        k.tube("arm_strut", [(SEAT.x + 0.08, y, SEAT.z + 0.12), (SEAT.x + 0.02, s * 0.235, SEAT.z - 0.08)], 0.011, chrome, segs=6)
        k.rbox("arm_pad", (0.34, 0.075, 0.05), (SEAT.x - 0.03, y, SEAT.z + 0.16), vinyl, r=0.02)
    # a tartan bag on the back of the seat, and a walking stick in its holder beside it
    k.dens = 1.0
    k.rbox("bag", (0.11, 0.32, 0.27), back + Vector((-0.13, 0.05, -0.06)), bag_m, rot=(0, -0.17, 0), r=0.035, seg=3)
    k.rbox("bag_flap", (0.03, 0.30, 0.10), back + Vector((-0.18, 0.05, 0.02)), bag_m, rot=(0, -0.3, 0), r=0.012)
    for s in (1, -1):
        k.tube("bag_strap", [back + Vector((-0.09, 0.05 + s * 0.12, 0.07)), back + Vector((-0.05, 0.05 + s * 0.12, 0.20))], 0.006, black, segs=4)
    sx, sy = SEAT.x - 0.39, -0.20
    k.cyl("stick_cup", 0.024, 0.09, (sx, sy, 0.50), black, segs=10)
    k.tube("stick_clip", [(sx + 0.02, sy, 0.92), (sx + 0.09, sy, 0.96)], 0.007, black, segs=5)
    k.tube("stick", [(sx, sy, 0.47), (sx + 0.005, sy, 0.80), (sx + 0.01, sy, 1.12)], 0.012, wood, segs=7)
    hook = [(sx + 0.01 + 0.055 - 0.055 * math.cos(a), sy, 1.12 + 0.055 * math.sin(a)) for a in [i / 6 * PI for i in range(7)]]
    k.tube("stick_crook", hook, 0.012, wood, segs=7)
    k.cyl("stick_ferrule", 0.014, 0.03, (sx, sy, 0.465), black, segs=8)

    # ---------------------------------------------------------------- the tiller (steering)
    axis = (FOOT - HEAD).normalized()       # down the column
    k.part_pivot("handlebar", HEAD)
    k.set_part("handlebar", HEAD)
    k.dens = 1.0
    up = -axis
    pipe(k, "column", [FOOT + axis * 0.02, FOOT - axis * 0.10, HEAD + axis * 0.10, HEAD], [0.05, 0.045, 0.038, 0.036], black, segs=12)
    k.tube("column_boot", [FOOT + axis * 0.03, FOOT - axis * 0.04], 0.058, rubber, segs=12)
    tilt = math.atan2(axis.x, -axis.z)
    console = HEAD + up * 0.03
    k.rbox("console", (0.15, 0.32, 0.10), console, black, rot=(0, tilt * 0.6, 0), r=0.035, seg=3)
    k.rbox("dash", (0.08, 0.20, 0.006), console + Vector((-0.02, 0, 0.052)), grey, rot=(0, tilt * 0.6 - 0.3, 0), r=0.002)
    k.box("gauge", (0.025, 0.10, 0.004), console + Vector((0.0, 0.03, 0.056)), dash_m, rot=(0, tilt * 0.6 - 0.3, 0))
    k.cyl("key", 0.012, 0.03, console + Vector((-0.03, -0.07, 0.06)), chrome, segs=8)
    k.cyl("speed_knob", 0.016, 0.02, console + Vector((0.01, -0.05, 0.058)), grey, segs=10)
    k.cyl("horn_button", 0.012, 0.012, console + Vector((-0.04, 0.0, 0.056)), amber, segs=8)
    # the headlamp in the console's nose
    k.cyl("headlamp_bezel", 0.048, 0.03, console + Vector((0.08, 0, -0.01)), chrome, rot=(0, PI / 2, 0), segs=14)
    k.cyl("headlamp", 0.04, 0.01, console + Vector((0.097, 0, -0.01)), lens, rot=(0, PI / 2, 0), segs=14)
    # the loop handle round the back of the console, a grip each side, thumb levers
    gz = HEAD.z - 0.005
    loop = [Vector((HEAD.x + 0.06, 0.15, gz + 0.01)), Vector((HEAD.x + 0.0, GRIP_Y, gz)), Vector((HEAD.x - 0.09, GRIP_Y, gz - 0.005)),
            Vector((HEAD.x - 0.12, 0.13, gz - 0.01)), Vector((HEAD.x - 0.125, 0.0, gz - 0.012))]
    loop = loop + [Vector((p.x, -p.y, p.z)) for p in reversed(loop[:-1])]
    k.tube("loop_handle", loop, 0.012, chrome, segs=8)
    for s in (1, -1):
        k.tube("grip", [Vector((HEAD.x + 0.005, s * GRIP_Y, gz)), Vector((HEAD.x - 0.085, s * GRIP_Y, gz - 0.005))], 0.019, rubber, segs=10)
        k.rbox("thumb_lever", (0.03, 0.05, 0.012), Vector((HEAD.x - 0.02, s * 0.15, gz + 0.03)), grey, rot=(0, -0.5, 0), r=0.004)
    # the mirror on its stalk, on the left
    k.tube("mirror_stalk", [console + Vector((-0.01, 0.15, 0.03)), console + Vector((-0.01, 0.24, 0.10)), console + Vector((-0.02, 0.28, 0.17))], 0.007, black, segs=6)
    mc = console + Vector((-0.025, 0.29, 0.20))
    k.cyl("mirror_back", 0.055, 0.022, mc, black, rot=(0, PI / 2, 0.1), segs=14)
    k.cyl("mirror", 0.048, 0.004, mc + Vector((-0.012, 0, 0)), glass, rot=(0, PI / 2, 0.1), segs=14)
    # the basket, hung on the front of the tiller
    k.dens = 0.9
    b0, b1, bz0, bz1, bw = HEAD.x + 0.13, HEAD.x + 0.39, 0.60, 0.80, 0.19
    k.box("basket_floor", (b1 - b0, 2 * bw, 0.006), ((b0 + b1) / 2, 0, bz0), wire)
    k.box("basket_front", (0.006, 2 * bw, bz1 - bz0), (b1, 0, (bz0 + bz1) / 2), wire)
    k.box("basket_back", (0.006, 2 * bw, bz1 - bz0), (b0, 0, (bz0 + bz1) / 2), wire)
    for s in (1, -1):
        k.box("basket_side", (b1 - b0, 0.006, bz1 - bz0), ((b0 + b1) / 2, s * bw, (bz0 + bz1) / 2), wire)
    k.tube("basket_rim", [(b0, bw, bz1), (b1, bw, bz1), (b1, -bw, bz1), (b0, -bw, bz1), (b0, bw, bz1)], 0.008, chrome, segs=6)
    for x in (b0 + 0.065, (b0 + b1) / 2, b1 - 0.065):
        for s in (1, -1):
            k.tube("basket_rib", [(x, s * (bw + 0.004), bz0), (x, s * (bw + 0.004), bz1)], 0.004, chrome, segs=4)
    for y in (-0.09, 0.0, 0.09):
        k.tube("basket_rib", [(b1 + 0.004, y, bz0), (b1 + 0.004, y, bz1)], 0.004, chrome, segs=4)
    k.tube("basket_bracket", [HEAD + axis * 0.16, (b0, 0.05, bz1 - 0.04)], 0.009, black, segs=6)
    k.tube("basket_bracket", [HEAD + axis * 0.16, (b0, -0.05, bz1 - 0.04)], 0.009, black, segs=6)

    # ---------------------------------------------------------------- notes, previews, bake
    k.marks["driver_seat"] = [Vector((SEAT.x - 0.02, 0, SEAT.z + 0.09))]
    k.marks["bars"] = [Vector((HEAD.x - 0.04, GRIP_Y, gz)), Vector((HEAD.x - 0.04, -GRIP_Y, gz))]
    k.marks["pegs"] = [Vector((0.10, 0.11, DECK_Z + 0.01)), Vector((0.10, -0.11, DECK_Z + 0.01))]
    k.marks["headlamps"] = [console + Vector((0.10, 0, -0.01))]
    k.marks["taillamps"] = [Vector((-0.79, 0.17, 0.33)), Vector((-0.79, -0.17, 0.33))]
    file_axis = [round(axis.x, 4), round(axis.z, 4), round(-axis.y, 4)]
    k.info.update(kind="scooter", wheel_radius=R_F, wheel_radius_rear=R_R, tyre_width=W_R, half_track=T_R, axle_front=AX_F, axle_rear=AX_R, steer_axis=file_axis, height=1.36, tinted=True)
    k.info["size"] = {"length": 1.54, "width": round(2 * T_R + W_R, 3), "seat": SEAT.z}

    T = (0, 0, 0.55)
    ALL = (
        ("side", (0.0, 3.6, 0.8), T, 40),
        ("off", (0.0, -3.6, 0.8), T, 40),
        ("near", (2.2, 2.0, 1.4), T, 38),
        ("rear", (-2.4, 1.6, 1.4), T, 38),
        ("front", (3.2, 0.0, 1.0), (0, 0, 0.6), 45),
        ("top", (0.05, -0.05, 3.6), (0, 0, 0), 40),
        ("steer", (2.0, 1.8, 1.6), T, 38, {"wheel_fl": 25, "wheel_fr": 25, "handlebar": 25}),
        ("game", (-5.5, 4.5, 3.6), T, 30),
    )
    views = tuple(v for v in ALL if not VIEWS or v[0] in VIEWS)
    if ARGS.get("cam"):
        c = str(ARGS["cam"]).split(",")
        f = [float(v) for v in c[:7]]
        views = (("cam", tuple(f[0:3]), tuple(f[3:6]), f[6]),)
    if QUICK:
        return k.quick(name + "_q", views)
    res = k.finish(name, tex=int(ARGS.get("tex", 1024)), views=views, tint=(0.30, 0.025, 0.03), explode=("wheel_",), samples_see=8)
    return {"tris": res["total_tris"], "parts": {p: s["tris"] for p, s in res["parts"].items()}, "pivots": res["pivots"], "previews": res["previews"]}


result = build()
