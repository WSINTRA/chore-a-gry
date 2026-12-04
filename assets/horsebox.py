# The horsebox: a late-90s British rigid horsebox of about seven and a half tonnes, of no real make
# (no maker's name, badge, grille emblem or coachbuilder's plate anywhere): a square tilt cab in
# the vehicle's colour (the `_paint` parts, baked neutral grey and tinted by the game) on a ladder
# chassis, and behind it a tall coachbuilt box in cream panels with aluminium cappings, a Luton
# peak over the cab, a band of the cab's colour along it, barred windows by the horses' heads, a
# groom's door on the nearside, two roof vents; inside, rubber matting, kick boards, a padded
# partition between two stalls and a breast bar; at the back a full-width ramp hinged at the floor
# that lets down to the ground, ribbed with battens on its inside face. Twin wheels behind.
#
#   harness/remote.sh blender run assets/horsebox.py              bake and export
#   harness/remote.sh blender run assets/horsebox.py quick=1      unbaked previews
#   ... views=side,ramp   only these      tex=1024|2048
#
# Output: game/assets/car_horsebox.{hwm,png,json}, car_horsebox_n.png, car_horsebox_r.png (the
# vehicles' format, assets/CARS.md, baked by carkit.CarKit.finish); previews in
# assets/out/car_horsebox_*.png. x is forward, y is left, z is up; the origin is on the ground
# under the middle of its length.
#
# Parts: body, body_paint (the cab's panels, the band along the box), wheel_fl wheel_fr (single),
# wheel_rl wheel_rr (each a pair of twins), door_fl door_fl_paint door_fr door_fr_paint (the cab's
# doors, hinged at their front edges as a car's), and ramp ramp_paint (the ramp and its band),
# pivoted on its hinge at the back of the floor: built shut (standing up as the back of the box),
# it lets down about the file z axis with a positive angle (its top going back), `ramp_deg` at the
# most, where its end rests on the ground. The walking face is the plane through the hinge
# (`ramp_len` down it); its battens stand `batten` proud of it. `floor` is the top of the box's
# floor, level with the hinge.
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
from farm_parts import wheel, plate

ARGS = globals().get("ARGS", {})
QUICK = bool(ARGS.get("quick", 0))
VIEWS = set(str(ARGS.get("views", "")).split(",")) - {""}
PI = math.pi

# ---------------------------------------------------------------- dimensions (metres)
XF, XB = 3.95, -3.95                # front of the bumper, back of the box
BOX_X1 = 2.15                       # the box's front wall, the back of the cab
HB, HC = 1.22, 1.15                 # half widths: the box, the cab
FLOOR = 0.95                        # top of the box's floor (and the ramp's hinge)
ROOF = 3.30
CAB_ROOF = 2.70
LUTON_X1 = 3.38                     # the peak over the cab
R_W, W_W = 0.40, 0.22               # wheels
AX_F, AX_R = 2.85, -1.55
T_F, T_RI, T_RO = 0.97, 0.80, 1.05  # half tracks: front, rear inner and outer twins
SKIRT = 0.62                        # bottom of the box's skirt
# the ramp
HX = -3.875                         # the hinge: x of the walking face shut, at FLOOR
RT = 0.07                           # its thickness
RL = 2.25                           # its length up the walking face
RW = 2.20                           # its width
BATTEN = 0.03
# let down, the bottom of its end on the ground: FLOOR = RL sin a + RT cos a
_a = 0.4
for _ in range(40):
    _a -= (RL * math.sin(_a) + RT * math.cos(_a) - FLOOR) / (RL * math.cos(_a) - RT * math.sin(_a))
SLOPE = math.degrees(_a)
RAMP_DEG = 90.0 + SLOPE
# the cab
DOOR_X0, DOOR_X1 = 2.30, 3.40       # the doors' back and front (hinged) edges
DOOR_Z0, WIN_Z0, WIN_Z1, DOOR_Z1 = 1.00, 1.86, 2.48, 2.56
SEAT = Vector((2.80, -0.55, 1.60))  # the driver's cushion (right-hand drive: y < 0)
WHEEL_C = Vector((3.38, -0.55, 1.98))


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


def build():
    scene = hwm.reset()
    k = carkit.CarKit(scene)
    k.sun_z = float(ARGS.get("sun", 45))
    name = "car_horsebox"

    tint = (0.02, 0.10, 0.05)
    paint = k.mat_body("paint", tint if QUICK else (0.8, 0.8, 0.8), dirt=0.3, dirt_z=(0.7, 1.4))
    cream = k.mat_body("box_cream", (0.74, 0.70, 0.58), dirt=0.45, dirt_z=(0.6, 1.5), mottle=0.04, rough=0.45)
    roof_m = k.mat_body("roof_white", (0.80, 0.79, 0.74), dirt=0.2, dirt_z=(3.0, 3.4), mottle=0.06, rough=0.5)
    alu = k.mat("alu_capping", (0.55, 0.56, 0.57), rough=0.35, metal=0.9, wear=0.2)
    chassis = k.mat("chassis_black", (0.025, 0.025, 0.028), rough=0.6, metal=0.3, wear=0.35)
    plastic = k.mat_paint("black_plastic", (0.030, 0.031, 0.034), rough=0.65, mottle=0.12)
    grey = k.mat_paint("bumper_grey", (0.12, 0.125, 0.13), rough=0.6, mottle=0.1)
    rubber = k.mat("rubber", (0.012, 0.012, 0.013), rough=0.85)
    mat_m = k.mat_paint("floor_mat", (0.035, 0.034, 0.033), rough=0.9, mottle=0.25, mottle_scale=90)
    batten_m = k.mat("ramp_batten", (0.20, 0.14, 0.08), rough=0.85, grain=0.5, grain_scale=24.0, wear=0.4)
    kick = k.mat_paint("kick_board", (0.06, 0.05, 0.04), rough=0.8, mottle=0.2)
    lining = k.mat_paint("lining", (0.62, 0.61, 0.57), rough=0.7, mottle=0.05)
    pad = k.mat_paint("partition_pad", (0.05, 0.06, 0.09), rough=0.75, mottle=0.12)
    tyre_m = k.mat_paint("tyre_rubber", (0.022, 0.020, 0.019), rough=0.92, mottle=0.25, mottle_scale=60)
    rim_m = k.mat_paint("rim_white", (0.62, 0.62, 0.60), rough=0.5, mottle=0.12)
    hub_m = k.mat("hub_iron", (0.12, 0.11, 0.10), rough=0.7, metal=0.4, wear=0.3)
    glass = k.mat_grad("glass", (0.010, 0.014, 0.018), (0.07, 0.095, 0.12), 1.8, 2.7, rough=0.1, noise=0.2)
    k.see["glass"] = (0.5, 1.6)
    glass_in = k.mat("glass_in", (0.30, 0.38, 0.46), rough=0.3)
    lamp = k.mat_grad("lens", (0.75, 0.75, 0.72), (0.92, 0.92, 0.88), 0.4, 0.8, rough=0.15, bands=(0.012, 0.25, "Y"))
    red = k.mat("lamp_red", (0.45, 0.02, 0.015), rough=0.3)
    amber = k.mat("lamp_amber", (0.80, 0.32, 0.02), rough=0.3)
    seat_m = k.mat_cloth("seat_cloth", (0.06, 0.065, 0.075), weave=0.2, period=0.01)
    dash_m = k.mat_paint("dash", (0.05, 0.052, 0.058), rough=0.75, mottle=0.08)
    plate_m = k.mat("plate", (0.9, 0.9, 0.88), rough=0.4)

    def pane(nm, pts, n, part):
        """A pane of glass with its inside face a few millimetres behind it (the game finds the
        glass by the pair: `meshgen::split_glass`)."""
        n = Vector(n).normalized()
        for nm_, mat, off, want, dens in ((nm, glass, 0.0, n, 0.8), (nm + "_in", glass_in, -0.004, -n, 0.3)):
            b = carkit.Buf()
            b.face_facing([b.vert(Vector(p) + n * off) for p in pts], want, 0)
            k.emit(nm_, b, mat, part, 1, smooth=False, dens=dens)

    # ---------------------------------------------------------------- wheels
    for part, xa, s in (("wheel_fl", AX_F, 1), ("wheel_fr", AX_F, -1)):
        wheel(k, part, (xa, s * T_F, R_W), s, R_W, W_W, 0.235, tyre_m, rim_m, hub_m, ribs=4, segs=24, dish=0.07, nuts=6)
    for part, s in (("wheel_rl", 1), ("wheel_rr", -1)):
        wheel(k, part, (AX_R, s * T_RO, R_W), s, R_W, W_W, 0.235, tyre_m, rim_m, hub_m, ribs=4, segs=24, dish=0.05, nuts=6)
        wheel(k, part, (AX_R, s * T_RI, R_W), -s, R_W, W_W, 0.235, tyre_m, rim_m, hub_m, ribs=4, segs=24, dish=0.05, nuts=6)

    # ---------------------------------------------------------------- chassis and running gear
    k.set_part("body")
    k.dens = 0.6
    for s in (1, -1):
        k.box("rail", (7.25, 0.07, 0.24), (-0.10, s * 0.43, 0.68), chassis)
        # leaf springs and their hangers
        for xa in (AX_F, AX_R):
            k.box("spring", (1.20, 0.07, 0.06), (xa, s * 0.43, R_W + 0.12), chassis)
            k.box("hanger", (0.08, 0.06, 0.20), (xa + 0.62, s * 0.43, R_W + 0.20), chassis)
            k.box("hanger", (0.08, 0.06, 0.20), (xa - 0.62, s * 0.43, R_W + 0.20), chassis)
        # side guards between the axles
        for z in (0.40, 0.60):
            k.box("side_guard", (2.55, 0.03, 0.08), (0.62, s * 1.12, z), alu)
        for x in (1.85, 0.62, -0.62):
            k.box("guard_stay", (0.05, 0.60, 0.05), (x, s * 0.80, 0.60), chassis)
    for x in (-3.4, -2.3, -0.6, 0.5, 1.6, 3.3):
        k.box("cross_member", (0.07, 0.86, 0.12), (x, 0, 0.68), chassis)
    for xa, t in ((AX_F, T_F), (AX_R, T_RI)):
        k.tube("axle", [(xa, t - 0.08, R_W), (xa, -t + 0.08, R_W)], 0.055, chassis, segs=10)
    k.rbox("diff", (0.36, 0.40, 0.34), (AX_R, 0, R_W), chassis, r=0.08)
    k.tube("prop_shaft", [(AX_R + 0.2, 0, R_W + 0.05), (1.9, 0, 0.62)], 0.04, chassis, segs=8)
    k.rbox("engine_sump", (0.9, 0.55, 0.40), (2.65, 0, 0.72), chassis, r=0.06)
    k.rbox("gearbox", (0.6, 0.40, 0.32), (1.95, 0, 0.68), chassis, r=0.05)
    # the tank and the battery box on the outsides of the rails
    k.cyl("fuel_tank", 0.25, 0.95, (0.85, -0.78, 0.66), alu, rot=(0, PI / 2, 0), segs=16)
    for s in (1, -1):
        k.box("tank_strap", (0.04, 0.54, 0.54), (0.85 + s * 0.30, -0.78, 0.66), chassis)
    k.rbox("battery_box", (0.62, 0.40, 0.36), (0.80, 0.74, 0.66), plastic, r=0.03)
    k.cyl("silencer", 0.14, 0.75, (-0.45, 0.70, 0.55), chassis, rot=(0, PI / 2, 0), segs=12)
    k.tube("tailpipe", [(-0.83, 0.70, 0.55), (-1.0, 0.95, 0.42)], 0.04, chassis, segs=8)
    # the rear underrun bar with the number plate
    k.box("underrun", (0.08, 2.20, 0.16), (XB + 0.07, 0, 0.50), chassis)
    for s in (1, -1):
        k.box("underrun_stay", (0.40, 0.06, 0.20), (XB + 0.28, s * 0.43, 0.56), chassis)
    k.dens = 2.0
    k.box("plate_r", (0.012, 0.52, 0.111), (XB + 0.025, 0, 0.50), plate_m)
    k.decal(carkit.text_image("S714 KHN", 468, 100, (0.05, 0.05, 0.05), (0.96, 0.78, 0.08)), (XB + 0.019, 0.26, 0.4445), (0, -0.52, 0), (0, 0, 0.111), tol=0.006)

    # ---------------------------------------------------------------- the cab (not paint)
    k.dens = 1.0
    # bumper, grille, lamps
    k.rbox("bumper", (0.26, 2.34, 0.34), (XF - 0.12, 0, 0.56), grey, r=0.04)
    k.box("plate_f", (0.012, 0.52, 0.111), (XF + 0.008, 0, 0.50), plate_m)
    k.decal(carkit.text_image("S714 KHN", 468, 100, (0.05, 0.05, 0.05), (0.93, 0.93, 0.90)), (XF + 0.015, -0.26, 0.4445), (0, 0.52, 0), (0, 0, 0.111), tol=0.006)
    for s in (1, -1):
        k.box("headlamp_bezel", (0.03, 0.40, 0.20), (XF + 0.005, s * 0.80, 0.62), plastic)
        k.box("headlamp", (0.012, 0.34, 0.15), (XF + 0.02, s * 0.80, 0.62), lamp)
        k.box("indicator", (0.012, 0.12, 0.10), (XF + 0.02, s * 1.06, 0.62), amber)
    k.box("grille_back", (0.03, 1.56, 0.52), (XF - 0.06, 0, 1.12), rubber)
    for i in range(6):
        k.box("grille_slat", (0.03, 1.50, 0.035), (XF - 0.035, 0, 0.92 + i * 0.08), plastic)
    k.box("grille_post", (0.03, 0.04, 0.52), (XF - 0.035, 0, 1.12), plastic)
    # the windscreen, its rubber and the wipers
    ws = [(XF - 0.03, 1.04, 1.84), (XF - 0.03, -1.04, 1.84), (XF - 0.13, -1.04, 2.50), (XF - 0.13, 1.04, 2.50)]
    rake = Vector((0.66, 0, 0.10)).normalized()
    pane("windscreen", ws, rake, "body")
    k.tube("screen_rubber", [ws[0], ws[1], ws[2], ws[3]], 0.018, rubber, segs=6, closed=True)
    for y in (0.45, -0.35):
        k.tube("wiper", [(XF - 0.01, y + 0.05, 1.86), (XF - 0.08, y - 0.45, 2.30)], 0.008, plastic, segs=5)
    # inside: floor, dash, wheel, seats, the engine hump
    k.dens = 0.6
    k.box("cab_floor", (1.55, 2.20, 0.04), (3.0, 0, 1.13), rubber)
    k.box("engine_hump", (0.80, 0.70, 0.30), (3.25, 0, 1.28), dash_m)
    k.rbox("dash", (0.28, 2.16, 0.36), (XF - 0.30, 0, 1.68), dash_m, r=0.04)
    k.box("binnacle", (0.12, 0.40, 0.12), (XF - 0.42, -0.55, 1.88), dash_m)
    k.tube("column", [(XF - 0.40, -0.55, 1.62), WHEEL_C], 0.03, dash_m, segs=8)
    axis = Vector((-0.45, 0, 0.89)).normalized()
    side = Vector((0, 1, 0))
    fwd = side.cross(axis).normalized()
    ring = [WHEEL_C + (fwd * math.cos(i / 20 * 2 * PI) + side * math.sin(i / 20 * 2 * PI)) * 0.24 for i in range(20)]
    k.sweep("steering_wheel", ring, [(0.017 * math.cos(j / 6 * 2 * PI), 0.017 * math.sin(j / 6 * 2 * PI)) for j in range(6)], dash_m, side=axis, closed=True, smooth=True)
    for sy, w in ((-0.55, 0.52), (0.40, 0.84)):
        k.rbox("seat_cushion", (0.50, w, 0.12), (SEAT.x, sy, SEAT.z - 0.06), seat_m, r=0.04)
        k.rbox("seat_back", (0.12, w, 0.62), (SEAT.x - 0.27, sy, SEAT.z + 0.30), seat_m, rot=(0, -0.12, 0), r=0.04)
        k.box("seat_base", (0.46, w - 0.06, 0.40), (SEAT.x, sy, SEAT.z - 0.32), dash_m)
    k.box("cab_back_wall", (0.04, 2.24, 1.60), (BOX_X1 + 0.03, 0, 1.92), dash_m)
    k.dens = 1.0
    for s in (1, -1):
        # mirrors on their arms
        k.tube("mirror_arm", [(3.55, s * HC, 2.36), (3.66, s * (HC + 0.24), 2.42), (3.66, s * (HC + 0.30), 2.40)], 0.014, plastic, segs=6)
        k.tube("mirror_arm", [(3.55, s * HC, 1.92), (3.66, s * (HC + 0.30), 1.98)], 0.014, plastic, segs=6)
        k.rbox("mirror", (0.07, 0.22, 0.40), (3.66, s * (HC + 0.32), 2.18), plastic, r=0.02)
        k.box("mirror_glass", (0.004, 0.19, 0.36), (3.624, s * (HC + 0.32), 2.18), glass_in)
        # steps up to the door, behind the front wheel
        for z in (0.48, 0.78):
            k.box("cab_step", (0.24, 0.16, 0.03), (2.28, s * (HC - 0.06), z), alu)
        k.box("step_hanger", (0.24, 0.03, 0.40), (2.28, s * (HC - 0.13), 0.65), chassis)
        # the arch liner over the front wheel
        arc = [Vector((AX_F + 0.52 * math.cos(a), s * (HC - 0.16), R_W + 0.52 * math.sin(a))) for a in [i / 10 * PI for i in range(11)]]
        k.sweep("arch_liner", arc, [(-0.16, 0.0), (0.16, 0.0), (0.16, 0.03), (-0.16, 0.03)], plastic, side=(0, 1, 0))
        k.box("cab_lamp", (0.012, 0.08, 0.05), (3.0, s * (HC + 0.006), 1.32), amber)

    # ---------------------------------------------------------------- the cab's panels (paint)
    k.set_part("body_paint")
    k.box("front_panel", (0.07, 2.30, 0.98), (XF - 0.09, 0, 1.26), paint)
    k.box("screen_sill", (0.12, 2.30, 0.08), (XF - 0.07, 0, 1.79), paint)
    k.box("header", (0.16, 2.30, 0.22), (XF - 0.17, 0, 2.60), paint)
    k.box("cab_roof", (1.66, 2.30, 0.06), (3.0, 0, CAB_ROOF), paint)
    for s in (1, -1):
        y = s * (HC - 0.02)
        k.box("a_pillar", (0.10, 0.10, 0.70), (XF - 0.09, s * 1.10, 2.16), paint, rot=(0, -0.15, 0))
        k.box("front_corner", (0.55, 0.04, 0.82), (3.68, y, 1.40), paint)
        k.box("quarter", (0.48, 0.04, 0.78), (3.64, y, 2.28), paint)
        k.box("sill_front", (0.52, 0.04, 0.30), (3.66, y, 0.85), paint)
        k.box("b_panel", (0.15, 0.04, 1.95), (2.225, y, 1.72), paint)
        k.box("sill_back", (0.18, 0.04, 0.30), (2.24, y, 0.85), paint)
        k.box("above_arch", (1.10, 0.04, 0.06), (2.85, y, 0.97), paint)

    # ---------------------------------------------------------------- the cab doors
    for part, s in (("door_fl", 1), ("door_fr", -1)):
        y = s * HC
        k.part_pivot(part, (DOOR_X1, y, DOOR_Z0))
        k.set_part(part + "_paint", (DOOR_X1, y, DOOR_Z0))
        k.box("door_skin", (DOOR_X1 - DOOR_X0, 0.04, WIN_Z0 - DOOR_Z0), ((DOOR_X0 + DOOR_X1) / 2, y - s * 0.02, (DOOR_Z0 + WIN_Z0) / 2), paint)
        k.box("door_frame_top", (DOOR_X1 - DOOR_X0, 0.04, DOOR_Z1 - WIN_Z1), ((DOOR_X0 + DOOR_X1) / 2, y - s * 0.02, (WIN_Z1 + DOOR_Z1) / 2), paint)
        k.box("door_frame_back", (0.07, 0.04, WIN_Z1 - WIN_Z0), (DOOR_X0 + 0.035, y - s * 0.02, (WIN_Z0 + WIN_Z1) / 2), paint)
        k.box("door_frame_front", (0.07, 0.04, WIN_Z1 - WIN_Z0), (DOOR_X1 - 0.035, y - s * 0.02, (WIN_Z0 + WIN_Z1) / 2), paint)
        k.set_part(part, (DOOR_X1, y, DOOR_Z0))
        pane("door_glass", [(DOOR_X0 + 0.07, y - s * 0.025, WIN_Z0), (DOOR_X1 - 0.07, y - s * 0.025, WIN_Z0), (DOOR_X1 - 0.07, y - s * 0.025, WIN_Z1), (DOOR_X0 + 0.07, y - s * 0.025, WIN_Z1)], (0, s, 0), part)
        k.box("door_card", (DOOR_X1 - DOOR_X0 - 0.06, 0.02, WIN_Z0 - DOOR_Z0 - 0.04), ((DOOR_X0 + DOOR_X1) / 2, y - s * 0.05, (DOOR_Z0 + WIN_Z0) / 2), dash_m)
        k.box("door_handle", (0.16, 0.025, 0.04), (DOOR_X0 + 0.16, y + s * 0.012, WIN_Z0 - 0.12), plastic)
        k.box("door_seal", (0.012, 0.012, DOOR_Z1 - DOOR_Z0), (DOOR_X0 + 0.006, y + s * 0.002, (DOOR_Z0 + DOOR_Z1) / 2), rubber)

    # ---------------------------------------------------------------- the box (not paint)
    k.set_part("body")
    k.dens = 0.7
    k.box("subframe", (XF - 0.0 - (XF - BOX_X1) - XB, 2.44, 0.10), ((BOX_X1 + XB) / 2, 0, FLOOR - 0.05), chassis)
    k.box("floor_mat", (BOX_X1 - 0.05 - HX, 2.34, 0.012), ((BOX_X1 - 0.05 + HX) / 2, 0, FLOOR - 0.004), mat_m)
    # the skirt along the sides, with the rear wheels' arch
    for s in (1, -1):
        y = s * (HB - 0.02)
        for (x0, x1) in ((XB, AX_R - 0.62), (AX_R + 0.62, BOX_X1)):
            k.box("skirt", (x1 - x0, 0.04, FLOOR - SKIRT), ((x0 + x1) / 2, y, (FLOOR + SKIRT) / 2), cream)
        arc = [Vector((AX_R + 0.60 * math.cos(a), s * (HB - 0.20), R_W + 0.10 + 0.42 * math.sin(a))) for a in [i / 10 * PI for i in range(11)]]
        k.sweep("rear_arch", arc, [(-0.20, 0.0), (0.20, 0.0), (0.20, 0.03), (-0.20, 0.03)], plastic, side=(0, 1, 0))
        k.box("mudflap", (0.012, 0.42, 0.40), (AX_R - 0.66, s * (HB - 0.24), 0.42), rubber)
    # the sides: cream panels round the horses' windows
    WX0, WX1, WZ0, WZ1 = 0.30, 1.20, 2.10, 2.62
    for s in (1, -1):
        y = s * (HB - 0.02)
        k.box("side", (WX0 - XB, 0.04, ROOF - 0.05 - FLOOR), ((XB + WX0) / 2, y, (FLOOR + ROOF - 0.05) / 2), cream)
        k.box("side", (BOX_X1 - WX1, 0.04, ROOF - 0.05 - FLOOR), ((WX1 + BOX_X1) / 2, y, (FLOOR + ROOF - 0.05) / 2), cream)
        k.box("side", (WX1 - WX0, 0.04, WZ0 - FLOOR), ((WX0 + WX1) / 2, y, (FLOOR + WZ0) / 2), cream)
        k.box("side", (WX1 - WX0, 0.04, ROOF - 0.05 - WZ1), ((WX0 + WX1) / 2, y, (WZ1 + ROOF - 0.05) / 2), cream)
        pane("horse_window", [(WX0, y - s * 0.01, WZ0), (WX1, y - s * 0.01, WZ0), (WX1, y - s * 0.01, WZ1), (WX0, y - s * 0.01, WZ1)], (0, s, 0), "body")
        k.tube("window_frame", [(WX0, y + s * 0.022, WZ0), (WX1, y + s * 0.022, WZ0), (WX1, y + s * 0.022, WZ1), (WX0, y + s * 0.022, WZ1)], 0.015, alu, segs=6, closed=True)
        k.box("window_slide", (0.025, 0.03, WZ1 - WZ0), ((WX0 + WX1) / 2, y + s * 0.012, (WZ0 + WZ1) / 2), alu)
        for i in range(1, 7):
            x = WX0 + i * (WX1 - WX0) / 7
            k.box("window_bar", (0.016, 0.016, WZ1 - WZ0 - 0.02), (x, y + s * 0.035, (WZ0 + WZ1) / 2), chassis)
        # aluminium cappings: the corners, the top rail, the joints of the panels (their backs
        # flat on the panel: a back a few millimetres off it would pair it as glass, and the game
        # would see through the panel: `meshgen::split_glass`)
        for x in (-2.55, -1.05, 0.15, 1.35):
            k.box("capping", (0.045, 0.018, ROOF - 0.05 - FLOOR), (x, y + s * 0.029, (FLOOR + ROOF - 0.05) / 2), alu)
        k.box("top_rail", (BOX_X1 - XB, 0.03, 0.06), ((BOX_X1 + XB) / 2, y + s * 0.035, ROOF - 0.08), alu)
        k.box("rub_rail", (BOX_X1 - XB, 0.03, 0.05), ((BOX_X1 + XB) / 2, y + s * 0.03, FLOOR + 0.02), alu)
        k.box("front_corner_post", (0.06, 0.06, ROOF - SKIRT), (BOX_X1 - 0.03, s * (HB - 0.01), (ROOF + SKIRT) / 2), alu)
        k.box("rear_post", (0.10, 0.12, ROOF - SKIRT), (XB + 0.03, s * (HB - 0.05), (ROOF + SKIRT) / 2), alu)
        k.box("tail_lamp_red", (0.015, 0.10, 0.14), (XB - 0.025, s * (HB - 0.05), 0.86), red)
        k.box("tail_lamp_amber", (0.015, 0.10, 0.09), (XB - 0.025, s * (HB - 0.05), 0.72), amber)
        k.box("marker_lamp", (0.015, 0.06, 0.04), (XB - 0.025, s * (HB - 0.05), ROOF - 0.16), red)
        k.box("side_marker", (0.06, 0.012, 0.04), (-2.0, s * (HB + 0.012), 0.80), amber)
    # the groom's door on the nearside, at the front of the box
    y = HB + 0.004
    GD0, GD1, GZ0, GZ1 = 1.42, 2.02, 1.02, 2.92
    k.tube("groom_door_seal", [(GD0, y, GZ0), (GD1, y, GZ0), (GD1, y, GZ1), (GD0, y, GZ1)], 0.012, rubber, segs=5, closed=True)
    k.box("groom_door_handle", (0.03, 0.03, 0.18), (GD0 + 0.08, y + 0.02, 1.80), alu)
    for z in (1.25, 2.65):
        k.box("groom_door_hinge", (0.06, 0.02, 0.10), (GD1 - 0.03, y + 0.012, z), alu)
    k.box("groom_step", (0.50, 0.24, 0.03), ((GD0 + GD1) / 2, HB - 0.06, 0.48), alu)
    k.box("groom_step_hanger", (0.03, 0.24, 0.16), (GD0 + 0.04, HB - 0.06, 0.55), chassis)
    k.box("groom_step_hanger", (0.03, 0.24, 0.16), (GD1 - 0.04, HB - 0.06, 0.55), chassis)
    # the roof and its vents, the Luton over the cab
    k.rbox("roof", (BOX_X1 - XB + 0.04, 2 * HB + 0.04, 0.08), ((BOX_X1 + XB) / 2, 0, ROOF - 0.03), roof_m, r=0.03)
    for x in (-2.2, 0.6):
        k.lathe("roof_vent", [(0.26, 0.0), (0.25, 0.04), (0.18, 0.11), (0.0, 0.13)], (x, 0, ROOF + 0.01), roof_m, segs=16)
    k.rbox("luton", (LUTON_X1 - BOX_X1 + 0.10, 2 * HB - 0.04, ROOF - CAB_ROOF - 0.05), ((LUTON_X1 + BOX_X1 - 0.10) / 2, 0, (ROOF + CAB_ROOF + 0.05) / 2), cream, r=0.14, seg=3)
    k.box("luton_lamp", (0.012, 0.10, 0.04), (LUTON_X1 - 0.01, 0.85, ROOF - 0.12), amber)
    k.box("luton_lamp", (0.012, 0.10, 0.04), (LUTON_X1 - 0.01, -0.85, ROOF - 0.12), amber)
    # the back: the header over the ramp, the hinge
    k.box("rear_header", (0.10, 2 * HB, ROOF - FLOOR - RL - 0.02), (XB + 0.05, 0, (ROOF + FLOOR + RL) / 2), alu)
    k.tube("hinge_bar", [(HX - RT / 2, RW / 2, FLOOR - 0.02), (HX - RT / 2, -RW / 2, FLOOR - 0.02)], 0.025, chassis, segs=8)
    # inside: the lining, kick boards, the front wall, the partition and the breast bar
    k.dens = 0.5
    for s in (1, -1):
        k.box("lining", (BOX_X1 - HX - 0.06, 0.02, ROOF - FLOOR - 0.10), ((BOX_X1 + HX) / 2, s * (HB - 0.05), (ROOF + FLOOR - 0.10) / 2), lining)
        # (flat on the lining: a few millimetres off it, the pair would be taken for glass)
        k.box("kick_board", (BOX_X1 - HX - 0.08, 0.025, 0.90), ((BOX_X1 + HX) / 2, s * (HB - 0.0725), FLOOR + 0.45), kick)
        k.box("tie_ring", (0.03, 0.03, 0.06), (1.65, s * (HB - 0.09), 2.05), alu)
    k.box("front_wall", (0.05, 2 * HB - 0.08, ROOF - FLOOR - 0.08), (BOX_X1 - 0.04, 0, (ROOF + FLOOR - 0.08) / 2), lining)
    k.box("partition", (3.70, 0.06, 0.95), (-0.65, 0, 1.78), pad)
    k.tube("partition_rail", [(-2.50, 0, 2.30), (1.20, 0, 2.30)], 0.025, alu, segs=8)
    for x in (-2.4, 1.1):
        k.tube("partition_hanger", [(x, 0, 2.30), (x, 0, ROOF - 0.08)], 0.02, alu, segs=6)
    k.tube("breast_bar", [(1.75, -HB + 0.08, 1.60), (1.75, HB - 0.08, 1.60)], 0.03, alu, segs=8)
    k.tube("breast_post", [(1.75, 0, FLOOR), (1.75, 0, 1.60)], 0.03, alu, segs=8)
    for x in (-1.6, 0.8):
        k.box("roof_light", (0.30, 0.12, 0.03), (x, 0, ROOF - 0.08), lamp)

    # ---------------------------------------------------------------- the band (paint)
    k.set_part("body_paint")
    k.dens = 0.6
    BZ0, BZ1 = 1.12, 1.38
    for s in (1, -1):
        y = s * (HB + 0.002)
        for (x0, x1) in ((XB + 0.08, GD0 - 0.04), (GD1 + 0.04, BOX_X1 - 0.03)) if s > 0 else ((XB + 0.08, BOX_X1 - 0.03),):
            k.box("band", (x1 - x0, 0.006, BZ1 - BZ0), ((x0 + x1) / 2, y, (BZ0 + BZ1) / 2), paint)
        k.box("luton_band", (LUTON_X1 - BOX_X1 - 0.1, 0.006, 0.10), ((LUTON_X1 + BOX_X1 - 0.1) / 2, s * (HB - 0.02 + 0.003), CAB_ROOF + 0.15), paint)

    # ---------------------------------------------------------------- the ramp (shut: standing up)
    H = Vector((HX, 0.0, FLOOR))
    k.part_pivot("ramp", H)
    k.set_part("ramp", H)
    k.dens = 0.8
    k.box("ramp_plate", (RT, RW, RL), (HX - RT / 2, 0, FLOOR + RL / 2), cream)
    k.box("ramp_mat", (0.006, RW - 0.08, RL - 0.06), (HX + 0.003, 0, FLOOR + RL / 2), mat_m)
    n = 8
    for i in range(n):
        z = FLOOR + 0.18 + i * (RL - 0.36) / (n - 1)
        k.box("batten", (BATTEN, RW - 0.20, 0.045), (HX + BATTEN / 2, 0, z), batten_m)
    for s in (1, -1):
        k.box("ramp_edge", (0.10, 0.03, RL), (HX - RT / 2, s * (RW / 2 - 0.015), FLOOR + RL / 2), alu)
        k.box("ramp_handle", (0.03, 0.14, 0.04), (HX - RT - 0.015, s * 0.75, FLOOR + RL - 0.25), alu)
        k.cyl("ramp_spring", 0.05, 0.40, (HX - RT / 2, s * (RW / 2 - 0.25), FLOOR + 0.04), chassis, rot=(PI / 2, 0, 0), segs=10)
    for z in (FLOOR + 0.55, FLOOR + 1.35):
        k.box("ramp_rib", (0.012, RW - 0.10, 0.04), (HX - RT - 0.006, 0, z), alu)
    k.box("ramp_lip", (RT, RW, 0.03), (HX - RT / 2, 0, FLOOR + RL - 0.015), alu)
    k.set_part("ramp_paint", H)
    k.box("ramp_band", (0.006, RW - 0.06, BZ1 - BZ0), (HX - RT - 0.003, 0, (BZ0 + BZ1) / 2), paint)

    # ---------------------------------------------------------------- notes, previews, bake
    k.marks["driver_seat"] = [SEAT + Vector((0.02, 0, 0.08))]
    k.marks["headlamps"] = [Vector((XF + 0.02, 0.80, 0.62)), Vector((XF + 0.02, -0.80, 0.62))]
    k.marks["taillamps"] = [Vector((XB - 0.03, 1.17, 0.86)), Vector((XB - 0.03, -1.17, 0.86))]
    k.marks["exhaust"] = [Vector((-1.02, 0.97, 0.41))]
    k.info.update(kind="horsebox", wheel_radius=R_W, tyre_width=W_W, half_track=T_F, half_track_rear=[T_RI, T_RO], axle_front=AX_F, axle_rear=AX_R,
                  door_open_deg=60.0, height=ROOF + 0.02, tinted=True, floor=FLOOR, ramp_deg=round(RAMP_DEG, 2), ramp_len=RL, ramp_width=RW, batten=BATTEN,
                  box=[XB, BOX_X1, HB])
    k.info["size"] = {"length": XF - XB, "width": 2 * HB, "height": ROOF + 0.02, "front": XF, "rear": XB}

    def pose_fn(part, ps):
        if part == "ramp" and "ramp" in ps:
            return turn_y(H, ps["ramp"])
        return None
    k.pose_fn = pose_fn

    down = {"ramp": RAMP_DEG}
    T = (0, 0, 1.6)
    views = views_of((
        ("side", (0.0, 15.0, 1.9), T, 40),
        ("off", (0.0, -15.0, 1.9), T, 40),
        ("near", (10.5, 8.5, 3.0), T, 38),
        ("front", (11.0, 0.0, 1.9), (0, 0, 1.6), 45),
        ("rear", (-10.5, 6.0, 2.6), T, 38),
        ("ramp", (-11.0, 7.5, 2.8), (-3.5, 0, 1.0), 38, down),
        ("rampside", (-4.6, 10.0, 1.4), (-4.6, 0, 0.8), 38, down),
        ("inside", (-8.5, 0.6, 2.2), (0.5, 0, 1.6), 40, down),
        ("open", (6.5, -5.5, 2.4), (2.9, 0, 1.8), 38, {"door_fr": 60, "door_fl": -60, "wheel_fl": 24, "wheel_fr": 24}),
        ("top", (0.05, -0.05, 20.0), (0, 0, 0), 38),
    ))
    if QUICK:
        return k.quick(name + "_q", views)
    res = k.finish(name, tex=int(ARGS.get("tex", 2048)), views=views, tint=tint, explode=("wheel_",), samples_see=8)
    return {"tris": res["total_tris"], "parts": {p: s["tris"] for p, s in res["parts"].items()}, "pivots": res["pivots"], "previews": res["previews"], "ramp_deg": RAMP_DEG}


result = build()
