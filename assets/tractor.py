# The farm tractor: an old two-wheel-drive tractor of the sixties or seventies of no real make
# (no maker's name, badge or anybody's grille): big lugged back wheels under flat-topped
# mudguards, small ribbed front wheels on a beam axle, a long bonnet over a cast engine, the
# seat and a big wheel in the open, an exhaust stack, a drawbar and the three-point linkage.
# The tinwork is in worn paint, tinted by the game (the `_paint` part is baked neutral grey).
#
#   harness/remote.sh blender run assets/tractor.py              bake and export
#   harness/remote.sh blender run assets/tractor.py quick=1      unbaked previews
#   ... views=side,front   only these previews        tex=1024   atlas size
#
# Output: game/assets/car_tractor.{hwm,png,json}, car_tractor_n.png, car_tractor_r.png (the
# vehicles' format, assets/CARS.md, baked by carkit.CarKit.finish); previews in
# assets/out/car_tractor_*.png. x is forward, y is left, z is up; the origin is on the ground
# under the middle of its length.
#
# Parts: body, body_paint (bonnet, cowl, mudguards), wheel_fl wheel_fr (small, steered) wheel_rl
# wheel_rr (big), steer (the steering wheel, turned about the column: the .json's `steer_axis`
# points down it), and two that the game fits one or the other of: opt_rops (a roll bar behind
# the seat) and opt_cab (a square safety frame with a roof).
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
from farm_parts import arc, pipe, plate, wheel, solid

ARGS = globals().get("ARGS", {})
QUICK = bool(ARGS.get("quick", 0))
VIEWS = set(str(ARGS.get("views", "")).split(",")) - {""}
PI = math.pi

# ---------------------------------------------------------------- dimensions (metres)
R_R, W_R, T_R = 0.66, 0.34, 0.74          # back wheels: radius, tyre width, half track
R_F, W_F, T_F = 0.36, 0.16, 0.62          # front wheels
AX_R, AX_F = -0.80, 1.15                  # axles
BON = (0.22, 1.62)                        # the bonnet, back to front
BON_W, BON_Z0, BON_Z1 = 0.27, 0.98, 1.40
SEAT = Vector((-0.66, 0.0, 1.13))         # top of the seat pan
HUB = Vector((-0.22, 0.0, 1.47))          # middle of the steering wheel
COL0 = Vector((-0.04, 0.0, 1.13))         # foot of the column
HITCH = Vector((-1.42, 0.0, 0.45))        # the drawbar's pin


def build():
    scene = hwm.reset()
    k = carkit.CarKit(scene)
    k.sun_z = float(ARGS.get("sun", 45))
    name = "car_tractor"

    # ---------------------------------------------------------------- materials (linear colours)
    paint = k.mat_body("tin_paint", (0.62, 0.62, 0.62), dirt=0.55, dirt_z=(0.35, 1.25), mottle=0.12, rough=0.6)
    iron = k.mat("cast_iron", (0.10, 0.105, 0.11), rough=0.75, metal=0.3, wear=0.35)
    steel = k.mat("bare_steel", (0.20, 0.19, 0.18), rough=0.55, metal=0.7, wear=0.4)
    rust = k.mat("rusty_steel", (0.16, 0.08, 0.04), rough=0.85, metal=0.2, wear=0.5)
    black = k.mat_paint("black_paint", (0.02, 0.02, 0.022), rough=0.6, mottle=0.15)
    rubber = k.mat("grip_rubber", (0.02, 0.02, 0.022), rough=0.9)
    tyre_m = k.mat_paint("tyre_rubber", (0.020, 0.019, 0.017), rough=0.92, mottle=0.25, mottle_scale=60)
    rim_m = k.mat_paint("rim_cream", (0.55, 0.52, 0.42), rough=0.6, mottle=0.18)
    hub_m = k.mat("hub_iron", (0.12, 0.11, 0.10), rough=0.7, metal=0.4, wear=0.3)
    seat_m = k.mat_paint("seat_pan", (0.03, 0.03, 0.032), rough=0.7, mottle=0.2, mottle_scale=120)
    grille = k.mat_grad("grille_mesh", (0.015, 0.015, 0.016), (0.05, 0.05, 0.052), 1.0, 1.4, rough=0.7, bands=(0.022, 0.5, "Z"))
    lens = k.mat("lamp_lens", (0.75, 0.72, 0.60), rough=0.2)
    red = k.mat("lamp_red", (0.45, 0.02, 0.015), rough=0.3)
    chrome = k.mat("lamp_bowl", (0.55, 0.55, 0.55), rough=0.25, metal=1.0)
    white = k.mat_paint("cab_roof", (0.70, 0.69, 0.64), rough=0.6, mottle=0.12)
    dial = k.mat("dial_face", (0.55, 0.55, 0.5), rough=0.4)

    # ---------------------------------------------------------------- wheels
    for part, xa, s, R, w, tr, rr, lug, ribs in (
        ("wheel_fl", AX_F, 1, R_F, W_F, T_F, 0.215, None, 3), ("wheel_fr", AX_F, -1, R_F, W_F, T_F, 0.215, None, 3),
        ("wheel_rl", AX_R, 1, R_R, W_R, T_R, 0.37, (20, 0.045, 0.20, 0.05), 0), ("wheel_rr", AX_R, -1, R_R, W_R, T_R, 0.37, (20, 0.045, 0.20, 0.05), 0),
    ):
        wheel(k, part, (xa, s * tr, R), s, R, w, rr, tyre_m, rim_m, hub_m, lug=lug, ribs=ribs, segs=28 if lug else 20, dish=0.07 if lug else 0.03, nuts=8 if lug else 5)

    # ---------------------------------------------------------------- the engine, gearbox and axles
    k.set_part("body")
    k.dens = 0.8
    k.rbox("engine", (1.02, 0.36, 0.50), (0.90, 0, 0.74), iron, r=0.03)
    k.rbox("sump", (0.62, 0.26, 0.14), (0.92, 0, 0.45), iron, r=0.03)
    k.rbox("rocker_cover", (0.70, 0.20, 0.07), (0.92, 0, 1.01), black, r=0.02)
    for i in range(4):
        k.cyl("injector", 0.018, 0.06, (0.66 + i * 0.17, 0.12, 1.02), steel, segs=6)
    k.rbox("pump", (0.26, 0.10, 0.16), (0.70, 0.23, 0.78), iron, r=0.02)
    k.cyl("filter", 0.045, 0.16, (0.98, 0.24, 0.80), steel, segs=10)
    k.cyl("dynamo", 0.05, 0.20, (1.20, -0.24, 0.86), black, rot=(0, PI / 2, 0), segs=10)
    k.cyl("fan_pulley", 0.09, 0.04, (1.43, 0, 0.72), iron, rot=(0, PI / 2, 0), segs=12)
    k.rbox("front_casting", (0.30, 0.30, 0.34), (1.30, 0, 0.60), iron, r=0.03)
    # the gearbox and back-axle housing in one long casting
    k.rbox("gearbox", (1.20, 0.40, 0.46), (-0.20, 0, 0.72), iron, r=0.04)
    k.rbox("diff", (0.46, 0.48, 0.50), (AX_R, 0, R_R + 0.02), iron, r=0.08)
    k.tube("axle_r", [(AX_R, T_R - W_R / 2 + 0.02, R_R), (AX_R, -T_R + W_R / 2 - 0.02, R_R)], 0.085, iron, segs=10)
    for s in (1, -1):
        k.cyl("axle_flange", 0.15, 0.04, (AX_R, s * (T_R - W_R / 2 - 0.03), R_R), hub_m, rot=(PI / 2, 0, 0), segs=12)
    k.rbox("lift_cover", (0.42, 0.34, 0.12), (-0.72, 0, 1.00), iron, r=0.03)
    # the front axle: a beam swung on a pin under the nose, king pins, track rod, drag link
    k.tube("axle_f", [(AX_F, T_F - 0.12, R_F + 0.05), (AX_F, 0.25, R_F + 0.10), (AX_F, -0.25, R_F + 0.10), (AX_F, -T_F + 0.12, R_F + 0.05)], 0.035, iron, segs=8)
    k.rbox("axle_pivot", (0.14, 0.14, 0.16), (AX_F, 0, R_F + 0.12), iron, r=0.02)
    for s in (1, -1):
        k.tube("king_pin", [(AX_F, s * (T_F - 0.12), R_F - 0.07), (AX_F, s * (T_F - 0.12), R_F + 0.16)], 0.028, iron, segs=8)
        k.tube("stub", [(AX_F, s * (T_F - 0.12), R_F), (AX_F, s * (T_F - W_F / 2 + 0.01), R_F)], 0.03, hub_m, segs=8)
    k.tube("track_rod", [(AX_F - 0.14, T_F - 0.14, R_F + 0.02), (AX_F - 0.14, -T_F + 0.14, R_F + 0.02)], 0.014, steel, segs=6)
    k.tube("drag_link", [(0.10, 0.24, 0.90), (0.60, 0.33, 0.62), (AX_F - 0.14, T_F - 0.16, R_F + 0.06)], 0.014, steel, segs=6)
    k.tube("radius_arm_l", [(0.30, 0.16, 0.50), (AX_F, 0.30, R_F + 0.08)], 0.022, iron, segs=6)
    k.tube("radius_arm_r", [(0.30, -0.16, 0.50), (AX_F, -0.30, R_F + 0.08)], 0.022, iron, segs=6)

    # ---------------------------------------------------------------- the driver's place
    k.dens = 1.0
    for s in (1, -1):
        k.box("footplate", (0.62, 0.26, 0.03), (-0.12, s * 0.37, 0.56), steel)
        k.tube("plate_stay", [(-0.36, s * 0.20, 0.52), (-0.36, s * 0.46, 0.55)], 0.016, iron, segs=5)
        k.tube("plate_stay", [(0.12, s * 0.20, 0.52), (0.12, s * 0.46, 0.55)], 0.016, iron, segs=5)
    # pedals: clutch on the left, the two brakes on the right, the throttle
    k.tube("clutch", [(0.10, 0.22, 0.62), (0.20, 0.33, 0.78)], 0.012, steel, segs=5)
    k.box("clutch_pad", (0.07, 0.09, 0.015), (0.20, 0.34, 0.79), steel, rot=(0, -0.5, 0))
    for y in (-0.30, -0.40):
        k.tube("brake", [(0.10, -0.22, 0.62), (0.20, y, 0.78)], 0.012, steel, segs=5)
        k.box("brake_pad", (0.07, 0.08, 0.015), (0.20, y, 0.79), steel, rot=(0, -0.5, 0))
    # gear levers out of the top of the box, the hydraulic quadrant by the seat
    for (x, y, lean) in ((-0.20, 0.05, 0.10), (-0.34, -0.06, -0.06)):
        top = Vector((x + lean, y * 2.0, 1.36))
        k.tube("gear_lever", [(x, y, 0.94), top], 0.011, steel, segs=5)
        k.cyl("gear_knob", 0.028, 0.045, top, black, segs=8)
    k.tube("lift_lever", [(-0.62, -0.26, 0.98), (-0.56, -0.33, 1.22)], 0.009, steel, segs=5)
    k.cyl("lift_knob", 0.02, 0.035, (-0.56, -0.33, 1.23), black, segs=6)
    k.box("quadrant", (0.18, 0.012, 0.10), (-0.60, -0.30, 1.04), steel)
    # the seat: a pressed pan with a low back on a leaf spring
    k.tube("seat_spring", [(-0.42, 0, 0.96), (-0.56, 0, 1.03), (-0.68, 0, 1.08)], 0.022, steel, segs=6)
    k.rbox("seat_pan", (0.42, 0.46, 0.07), SEAT - Vector((0, 0, 0.035)), seat_m, r=0.03)
    k.rbox("seat_back", (0.07, 0.44, 0.24), SEAT + Vector((-0.20, 0, 0.11)), seat_m, rot=(0, -0.18, 0), r=0.03)
    for s in (1, -1):
        k.rbox("seat_side", (0.30, 0.05, 0.09), SEAT + Vector((-0.04, s * 0.22, 0.02)), seat_m, r=0.02)
    # the steering column up from the back of the tank
    k.tube("column", [COL0, HUB - (HUB - COL0).normalized() * 0.02], 0.022, black, segs=8)
    # exhaust stack (right) and air cleaner (left), up through the bonnet line
    k.tube("manifold", [(0.80, -0.19, 0.96), (0.98, -0.25, 1.00), (1.02, -0.31, 1.10)], 0.028, rust, segs=8)
    pipe(k, "stack", [(1.02, -0.31, 1.08), (1.02, -0.31, 1.44), (1.02, -0.31, 1.48), (1.02, -0.31, 1.86), (1.02, -0.31, 1.90), (1.02, -0.31, 2.14)],
         [0.026, 0.026, 0.058, 0.058, 0.024, 0.024], rust, segs=10)
    k.box("rain_cap", (0.075, 0.07, 0.008), (1.035, -0.31, 2.165), rust, rot=(0, -0.5, 0))
    pipe(k, "air_cleaner", [(0.48, 0.31, 0.92), (0.48, 0.31, 1.30), (0.48, 0.31, 1.33), (0.48, 0.31, 1.52)], [0.07, 0.07, 0.03, 0.03], black, segs=10)
    k.cyl("air_cap", 0.055, 0.05, (0.48, 0.31, 1.545), black, segs=10)
    # the nose: the radiator's mesh in a plain painted surround, a lamp on a stalk each side
    k.box("grille", (0.02, 2 * BON_W - 0.10, BON_Z1 - BON_Z0 - 0.06), (BON[1] + 0.075, 0, (BON_Z0 + BON_Z1) / 2 - 0.02), grille)
    for s in (1, -1):
        c = Vector((BON[1] - 0.12, s * (BON_W + 0.13), 1.16))
        k.tube("lamp_stalk", [(c.x - 0.02, s * (BON_W - 0.01), 1.06), c - Vector((0.02, 0, 0.06))], 0.012, black, segs=5)
        k.lathe("lamp_bowl", [(0.0, -0.09), (0.05, -0.07), (0.078, -0.02), (0.082, 0.02)], c, black, rot=(0, PI / 2, 0), segs=12)
        k.cyl("lamp_rim", 0.084, 0.012, c + Vector((0.022, 0, 0)), chrome, rot=(0, PI / 2, 0), segs=12)
        k.cyl("lamp_lens", 0.074, 0.012, c + Vector((0.028, 0, 0)), lens, rot=(0, PI / 2, 0), segs=12)
    # the dials on the cowl, facing the seat
    k.cyl("dial", 0.045, 0.01, (0.005, 0.10, 1.30), dial, rot=(0, PI / 2 + 0.35, 0), segs=10)
    k.cyl("dial", 0.03, 0.01, (0.005, -0.08, 1.30), dial, rot=(0, PI / 2 + 0.35, 0), segs=8)

    # ---------------------------------------------------------------- the back: drawbar, linkage
    k.dens = 0.8
    k.box("drawbar", (0.72, 0.09, 0.03), (HITCH.x + 0.30, 0, HITCH.z - 0.03), steel)
    k.box("clevis", (0.10, 0.09, 0.03), (HITCH.x + 0.01, 0, HITCH.z + 0.04), steel)
    k.cyl("hitch_pin", 0.014, 0.16, HITCH + Vector((0, 0, 0.02)), steel, segs=6)
    k.cyl("pto", 0.03, 0.10, (AX_R - 0.28, 0, 0.62), steel, rot=(0, PI / 2, 0), segs=8)
    for s in (1, -1):
        low0, low1 = Vector((AX_R - 0.05, s * 0.24, 0.50)), Vector((-1.50, s * 0.36, 0.44))
        k.tube("lower_link", [low0, low1], 0.022, steel, segs=6)
        k.cyl("link_ball", 0.035, 0.03, low1, steel, rot=(PI / 2, 0, 0), segs=8)
        arm0, arm1 = Vector((-0.86, s * 0.22, 1.02)), Vector((-1.16, s * 0.30, 1.00))
        k.tube("lift_arm", [arm0, arm1], 0.022, iron, segs=6)
        k.tube("lift_rod", [arm1, low0 + (low1 - low0) * 0.62], 0.012, steel, segs=5)
    k.tube("rock_shaft", [(-0.86, 0.26, 1.02), (-0.86, -0.26, 1.02)], 0.03, iron, segs=8)
    k.tube("top_link", [(AX_R - 0.24, 0, 0.92), (-1.46, 0, 0.86)], 0.018, steel, segs=6)
    # a red lamp on the back of each mudguard
    for s in (1, -1):
        k.cyl("tail_lamp", 0.04, 0.03, (AX_R - 0.745, s * T_R, R_R + 0.10), red, rot=(0, PI / 2, 0), segs=10)

    # ---------------------------------------------------------------- the tinwork (tinted)
    k.set_part("body_paint")
    k.dens = 1.0
    # the bonnet: an arched lid from the cowl forward to the nose, a touch lower at the front
    # (swept from the nose back, so that the section's "out" is up)
    hb = BON_Z1 - BON_Z0
    sect = [(-BON_W, 0.0), (-BON_W, hb * 0.72), (-BON_W * 0.84, hb * 0.92), (-BON_W * 0.42, hb), (0.0, hb * 1.02),
            (BON_W * 0.42, hb), (BON_W * 0.84, hb * 0.92), (BON_W, hb * 0.72), (BON_W, 0.0)]
    k.sweep("bonnet", [(BON[1] + 0.06, 0, BON_Z0 - 0.03), (0.9, 0, BON_Z0), (BON[0], 0, BON_Z0)], sect, paint, side=(0, 1, 0), smooth=True)
    k.rbox("nose_surround", (0.05, 2 * BON_W + 0.02, BON_Z1 - BON_Z0 + 0.02), (BON[1] + 0.045, 0, (BON_Z0 + BON_Z1) / 2), paint, r=0.02)
    for s in (1, -1):
        k.box("side_panel", (0.50, 0.012, 0.30), (0.50, s * (BON_W - 0.004), BON_Z0 - 0.13), paint)
    k.rbox("cowl", (0.26, 2 * BON_W + 0.06, 0.52), (0.10, 0, 1.14), paint, r=0.04)
    k.rbox("tank_tail", (0.20, 0.34, 0.20), (-0.02, 0, 1.03), paint, r=0.04)
    # the mudguards: a flat-topped shell over each back wheel, a plate down its inside
    for s in (1, -1):
        c = (AX_R, 0, R_R)
        pts = arc(c, R_R + 0.09, 22, 172, 12, y=s * T_R)
        k.sweep("mudguard", pts, [(-0.20, 0.0), (0.20, 0.0), (0.20, 0.014), (-0.20, 0.014)], paint, side=(0, 1, 0), smooth=True)
        yi = s * (T_R - 0.20)
        outline = [(p.x, p.z) for p in arc(c, R_R + 0.09, 22, 172, 12)]
        plate(k, "guard_plate", outline, yi, yi + s * 0.014, paint)

    # ---------------------------------------------------------------- the steering wheel
    axis = (COL0 - HUB).normalized()          # down the column
    k.part_pivot("steer", HUB)
    k.set_part("steer", HUB)
    k.dens = 1.0
    tilt = math.atan2(-axis.x, -axis.z)       # the wheel's plane off the level, about y
    side = Vector((0, 1, 0))
    fwd = side.cross(-axis).normalized()
    ring = [HUB + (fwd * math.cos(i / 20 * 2 * PI) + side * math.sin(i / 20 * 2 * PI)) * 0.21 for i in range(20)]
    k.sweep("wheel_rim", ring, [(0.016 * math.cos(j / 6 * 2 * PI), 0.016 * math.sin(j / 6 * 2 * PI)) for j in range(6)], black, side=-axis, closed=True, smooth=True)
    for i in range(3):
        a = i / 3 * 2 * PI + PI / 2
        k.tube("wheel_spoke", [HUB + axis * 0.03, HUB + (fwd * math.cos(a) + side * math.sin(a)) * 0.20], 0.009, steel, segs=5)
    k.cyl("wheel_boss", 0.035, 0.05, HUB + axis * 0.02, black, rot=(0, tilt, 0), segs=8)

    # ---------------------------------------------------------------- a roll bar, or a cab
    k.set_part("opt_rops")
    k.dens = 0.7
    post = [(-0.03, -0.03), (0.03, -0.03), (0.03, 0.03), (-0.03, 0.03)]
    k.sweep("roll_bar", [(-1.00, 0.52, 0.70), (-1.00, 0.52, 2.12), (-1.00, 0.44, 2.20), (-1.00, -0.44, 2.20), (-1.00, -0.52, 2.12), (-1.00, -0.52, 0.70)], post, black, side=(1, 0, 0))
    for s in (1, -1):
        k.tube("bar_stay", [(-1.00, s * 0.52, 1.30), (-0.62, s * 0.52, 0.86)], 0.02, black, segs=5)
    k.set_part("opt_cab")
    k.dens = 0.7
    ROOF = 2.34
    for (x, y, z0) in ((0.16, 0.50, 0.58), (-1.06, 0.56, 1.20)):
        for s in (1, -1):
            k.box("cab_post", (0.05, 0.05, ROOF - z0), (x, s * y, (ROOF + z0) / 2), black)
    for s in (1, -1):
        k.box("cab_rail", (1.26, 0.05, 0.05), (-0.45, s * 0.53, ROOF - 0.05), black)
        k.box("cab_sill", (1.0, 0.03, 0.04), (-0.56, s * 0.55, 1.56), black)
    for x, y in ((0.16, 0.50), (-1.06, 0.56)):
        k.box("cab_cross", (0.05, 2 * y, 0.05), (x, 0, ROOF - 0.05), black)
    k.box("screen_rail", (0.04, 1.0, 0.04), (0.16, 0, 1.46), black)
    k.rbox("cab_roof", (1.50, 1.30, 0.07), (-0.45, 0, ROOF + 0.02), white, r=0.03)

    # ---------------------------------------------------------------- notes, previews, bake
    k.marks["driver_seat"] = [SEAT + Vector((0.04, 0, 0.10))]
    # (where his hands go on the wheel's rim, left first, and the footplates under his feet)
    k.marks["bars"] = [HUB + side * 0.20 - axis * 0.02, HUB - side * 0.20 - axis * 0.02]
    k.marks["pegs"] = [Vector((-0.06, 0.37, 0.575)), Vector((-0.06, -0.37, 0.575))]
    k.marks["hitch"] = [HITCH]
    k.marks["exhaust"] = [Vector((1.02, -0.31, 2.16))]
    k.marks["headlamps"] = [Vector((BON[1] - 0.09, BON_W + 0.13, 1.16)), Vector((BON[1] - 0.09, -BON_W - 0.13, 1.16))]
    k.marks["taillamps"] = [Vector((AX_R - 0.76, T_R, R_R + 0.10)), Vector((AX_R - 0.76, -T_R, R_R + 0.10))]
    file_axis = [round(axis.x, 4), round(axis.z, 4), round(-axis.y, 4)]
    k.info.update(kind="tractor", wheel_radius=R_F, wheel_radius_rear=R_R, tyre_width=W_R, half_track=T_R, axle_front=AX_F, axle_rear=AX_R,
                  steer_axis=file_axis, height=2.2, tinted=True)
    k.info["size"] = {"length": round(BON[1] + 0.10 + 1.52, 3), "width": round(2 * T_R + W_R, 3), "seat": SEAT.z, "stack": 2.17}

    T = (0, 0, 0.95)
    ALL = (
        ("side", (0.0, 7.5, 1.3), T, 40),
        ("off", (0.0, -7.5, 1.3), T, 40),
        ("near", (4.6, 4.2, 2.2), T, 38),
        ("rear", (-4.8, 3.4, 2.3), T, 38),
        ("front", (6.5, 0.0, 1.5), (0, 0, 1.0), 45),
        ("seat", (-2.2, 1.6, 2.5), (-0.2, 0, 1.2), 35),
        ("top", (0.05, -0.05, 7.5), (0, 0, 0), 40),
        ("steer", (4.2, 3.8, 2.6), T, 38, {"wheel_fl": 25, "wheel_fr": 25}),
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
