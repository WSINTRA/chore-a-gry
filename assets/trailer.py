# The farm trailer: a single-axle tipping trailer of no real make (no maker's plate): a plank
# deck with low drop sides and a taller headboard in worn paint (tinted by the game: the `_paint`
# part is baked neutral grey), a steel chassis and A-frame drawbar with a ring to drop over a
# tractor's pin, the tipping ram under the bed.
#
#   harness/remote.sh blender run assets/trailer.py              bake and export
#   harness/remote.sh blender run assets/trailer.py quick=1      unbaked previews
#
# Output: game/assets/car_trailer.{hwm,png,json}, car_trailer_n.png, car_trailer_r.png (the
# vehicles' format, assets/CARS.md, baked by carkit.CarKit.finish); previews in
# assets/out/car_trailer_*.png. x is forward (towards the drawbar), y is left, z is up; the
# origin is on the ground under the middle of the bed.
#
# Parts: body (chassis, deck, drawbar, ram, lamps), body_paint (sides, headboard, tailboard),
# wheel_rl wheel_rr, and three the game fits or leaves off: opt_jack (the drawbar's leg, down
# while it stands unhitched), opt_load (two round bales on the deck) and opt_stock (a slatted
# aluminium stock box stood on the deck: the sheep farms' trailer).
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
from farm_parts import wheel

ARGS = globals().get("ARGS", {})
QUICK = bool(ARGS.get("quick", 0))
VIEWS = set(str(ARGS.get("views", "")).split(",")) - {""}
PI = math.pi

# ---------------------------------------------------------------- dimensions (metres)
X0, X1 = -1.80, 1.80                # the bed, back to front
HW = 0.95                           # half its width
DECK = 0.95                         # top of the deck
SIDE_H, HEAD_H = 0.38, 0.62
R_W, W_W, TRACK = 0.42, 0.26, 0.76
AXLE = -0.30
EYE = Vector((3.05, 0.0, 0.47))     # the drawbar's ring


def build():
    scene = hwm.reset()
    k = carkit.CarKit(scene)
    k.sun_z = float(ARGS.get("sun", 45))
    name = "car_trailer"

    paint = k.mat_body("side_paint", (0.62, 0.62, 0.62), dirt=0.6, dirt_z=(0.5, 1.4), mottle=0.14, rough=0.65)
    wood = k.mat("deck_planks", (0.20, 0.15, 0.10), rough=0.85, grain=0.5, grain_scale=24.0, wear=0.3)
    steel = k.mat("chassis_steel", (0.035, 0.035, 0.04), rough=0.65, metal=0.4, wear=0.45)
    bare = k.mat("bare_steel", (0.22, 0.20, 0.18), rough=0.5, metal=0.7, wear=0.4)
    tyre_m = k.mat_paint("tyre_rubber", (0.022, 0.020, 0.018), rough=0.92, mottle=0.25, mottle_scale=60)
    rim_m = k.mat_paint("rim_red", (0.30, 0.05, 0.04), rough=0.65, mottle=0.25)
    hub_m = k.mat("hub_iron", (0.12, 0.11, 0.10), rough=0.7, metal=0.4, wear=0.3)
    red = k.mat("lamp_red", (0.45, 0.02, 0.015), rough=0.3)
    hay = k.mat("hay_bale", (0.42, 0.33, 0.14), rough=0.95, grain=0.6, grain_scale=60.0, wear=0.3)
    net = k.mat("bale_end", (0.33, 0.26, 0.11), rough=0.95, wear=0.4)
    alu = k.mat("stock_alu", (0.52, 0.53, 0.54), rough=0.4, metal=0.85, wear=0.25)
    alu_dark = k.mat("stock_frame", (0.30, 0.31, 0.32), rough=0.5, metal=0.8, wear=0.3)

    # ---------------------------------------------------------------- wheels
    for part, s in (("wheel_rl", 1), ("wheel_rr", -1)):
        wheel(k, part, (AXLE, s * TRACK, R_W), s, R_W, W_W, 0.22, tyre_m, rim_m, hub_m, lug=(16, 0.016, 0.07, 0.045), segs=22, dish=0.05, nuts=5)

    # ---------------------------------------------------------------- chassis, deck, drawbar
    k.set_part("body")
    k.dens = 0.7
    beam = [(-0.04, -0.07), (0.04, -0.07), (0.04, 0.07), (-0.04, 0.07)]
    for s in (1, -1):
        k.box("rail", (X1 - X0 - 0.1, 0.08, 0.14), (0, s * 0.45, DECK - 0.12), steel)
        k.sweep("drawbar", [(X1 - 0.3, s * 0.45, DECK - 0.19), (X1 + 0.25, s * 0.40, 0.62), (EYE.x - 0.16, s * 0.05, EYE.z)], beam, steel, side=(0, 1, 0))
        k.box("spring_hanger", (0.5, 0.06, 0.20), (AXLE, s * 0.45, R_W + 0.14), steel)
        k.box("tail_lamp", (0.02, 0.14, 0.07), (X0 - 0.035, s * 0.78, DECK - 0.10), red)
    for i in range(6):
        k.box("cross_member", (0.06, 2 * HW - 0.1, 0.07), (X0 + 0.15 + i * (X1 - X0 - 0.3) / 5, 0, DECK - 0.085), steel)
    k.tube("axle", [(AXLE, TRACK - 0.05, R_W), (AXLE, -TRACK + 0.05, R_W)], 0.04, steel, segs=8)
    k.box("drawbar_plate", (0.20, 0.14, 0.03), (EYE.x - 0.16, 0, EYE.z), steel)
    k.lathe("eye", [(0.028, -0.018), (0.062, -0.018), (0.062, 0.018), (0.028, 0.018)], EYE, bare, segs=12, closed=True)
    k.tube("ram", [(0.95, 0, 0.60), (0.55, 0, DECK - 0.20)], 0.045, steel, segs=8)
    k.tube("ram_rod", [(0.55, 0, DECK - 0.20), (0.32, 0, DECK - 0.07)], 0.022, bare, segs=6)
    k.box("ram_cross", (0.07, 0.94, 0.07), (0.98, 0, 0.60), steel)
    k.dens = 1.0
    # the deck: planks along it, a steel edge
    for i in range(8):
        y = -HW + 0.03 + (i + 0.5) * (2 * HW - 0.06) / 8
        k.box("plank", (X1 - X0 - 0.04, (2 * HW - 0.06) / 8 - 0.008, 0.045), (0, y, DECK - 0.0225), wood)
    for s in (1, -1):
        k.box("deck_edge", (X1 - X0, 0.03, 0.07), (0, s * (HW - 0.015), DECK - 0.035), steel)
        # the sides' posts and catches
        for x in (X0 + 0.04, 0.0, X1 - 0.04):
            k.box("stanchion", (0.05, 0.04, SIDE_H + 0.06), (x, s * (HW + 0.02), DECK + SIDE_H / 2 - 0.02), steel)

    # ---------------------------------------------------------------- the sides (tinted)
    k.set_part("body_paint")
    for s in (1, -1):
        for j in range(3):
            z = DECK + 0.005 + (j + 0.5) * SIDE_H / 3
            k.box("side_board", (X1 - X0 - 0.02, 0.03, SIDE_H / 3 - 0.008), (0, s * (HW - 0.016), z), paint)
    for j in range(3):
        z = DECK + 0.005 + (j + 0.5) * SIDE_H / 3
        k.box("tail_board", (0.03, 2 * HW - 0.07, SIDE_H / 3 - 0.008), (X0 + 0.016, 0, z), paint)
    for j in range(5):
        z = DECK + 0.005 + (j + 0.5) * HEAD_H / 5
        k.box("head_board", (0.03, 2 * HW - 0.07, HEAD_H / 5 - 0.008), (X1 - 0.016, 0, z), paint)
    for s in (1, -1):
        k.box("head_post", (0.05, 0.05, HEAD_H + 0.04), (X1 + 0.025, s * 0.55, DECK + HEAD_H / 2), paint)

    # ---------------------------------------------------------------- the leg under the drawbar
    k.set_part("opt_jack")
    jx = EYE.x - 0.55
    k.tube("jack_leg", [(jx, 0.10, 0.60), (jx, 0.10, 0.05)], 0.022, bare, segs=6)
    k.cyl("jack_foot", 0.07, 0.02, (jx, 0.10, 0.012), steel, segs=8)
    k.tube("jack_handle", [(jx, 0.10, 0.60), (jx, 0.10, 0.68), (jx - 0.08, 0.10, 0.68)], 0.008, bare, segs=5)

    # ---------------------------------------------------------------- a load: two round bales
    k.set_part("opt_load")
    k.dens = 0.7
    for x in (-0.82, 0.62):
        c = (x, 0, DECK + 0.60)
        k.cyl("bale", 0.60, 1.20, c, hay, rot=(PI / 2, 0, 0), segs=18, caps=False)
        for s in (1, -1):
            k.lathe("bale_end", [(0.0, 0.0), (0.25, 0.012), (0.60, 0.0)], (x, s * 0.60, DECK + 0.60), net, rot=(-s * PI / 2, 0, 0), segs=18)

    # ---------------------------------------------------------------- a stock box
    k.set_part("opt_stock")
    k.dens = 0.6
    B0, B1 = DECK + SIDE_H + 0.01, 2.28
    bx0, bx1, by = X0 + 0.05, X1 - 0.05, HW - 0.05
    for s in (1, -1):
        k.box("stock_side", (bx1 - bx0, 0.025, 0.46), (0, s * by, B0 + 0.23), alu)
        for j in range(3):
            k.box("stock_slat", (bx1 - bx0, 0.02, 0.13), (0, s * by, B0 + 0.56 + j * 0.19), alu)
        for x in (bx0, bx0 + (bx1 - bx0) / 3, bx0 + 2 * (bx1 - bx0) / 3, bx1):
            k.box("stock_post", (0.05, 0.04, B1 - B0), (x, s * (by + 0.01), (B0 + B1) / 2), alu_dark)
    k.box("stock_front", (0.025, 2 * by, B1 - B0), (bx1, 0, (B0 + B1) / 2), alu)
    k.box("stock_ramp", (0.03, 2 * by, B1 - B0 - 0.02), (bx0, 0, (B0 + B1) / 2), alu)
    for z in (B0 + 0.25, (B0 + B1) / 2, B1 - 0.25):
        k.box("ramp_rib", (0.03, 2 * by - 0.1, 0.04), (bx0 - 0.02, 0, z), alu_dark)
    k.rbox("stock_roof", (bx1 - bx0 + 0.08, 2 * by + 0.08, 0.06), (0, 0, B1 + 0.02), alu, r=0.02)

    # ---------------------------------------------------------------- notes, previews, bake
    k.marks["hitch"] = [EYE]
    # (nobody sits on it: the vehicles' notes want a seat, so the middle of the deck)
    k.marks["driver_seat"] = [Vector((0, 0, DECK + 0.1))]
    k.marks["headlamps"] = []
    k.marks["taillamps"] = [Vector((X0 - 0.05, 0.78, DECK - 0.10)), Vector((X0 - 0.05, -0.78, DECK - 0.10))]
    k.info.update(kind="trailer", wheel_radius=R_W, tyre_width=W_W, half_track=TRACK, axle_rear=AXLE, height=round(DECK + HEAD_H, 3), tinted=True)
    k.info["size"] = {"length": round(EYE.x - X0, 3), "bed": round(X1 - X0, 3), "width": round(2 * HW + 0.1, 3), "deck": DECK}

    T = (0.4, 0, 0.9)
    ALL = (
        ("side", (0.4, 9.0, 1.4), T, 40),
        ("near", (6.4, 5.2, 2.8), T, 38),
        ("rear", (-6.0, 4.4, 2.8), T, 38),
        ("front", (9.0, 0.0, 1.8), T, 45),
        ("top", (0.45, -0.05, 10.0), (0.4, 0, 0), 40),
        ("under", (2.5, 3.0, 0.35), (0.3, 0, 0.6), 30),
    )
    views = tuple(v for v in ALL if not VIEWS or v[0] in VIEWS)
    if QUICK:
        return k.quick(name + "_q", views)
    res = k.finish(name, tex=int(ARGS.get("tex", 1024)), views=views, tint=(0.03, 0.10, 0.30), explode=("wheel_",), samples_see=8)
    return {"tris": res["total_tris"], "parts": {p: s["tris"] for p, s in res["parts"].items()}, "pivots": res["pivots"], "previews": res["previews"]}


result = build()
