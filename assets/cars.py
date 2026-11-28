# The game's eight vehicles: late-90s British street furniture on wheels. No badges, no logos.
#
#   node harness/blender.mjs run assets/cars.py --port 9878 kind=hatch            bake and export one
#   node harness/blender.mjs run assets/cars.py --port 9878                       all eight (slow: longer
#                                                    than blender.mjs waits; prefer one kind per call)
#   node harness/blender.mjs run assets/cars.py --port 9878 kind=hatch quick=1    unbaked previews
#   ... views=front,open   only these previews        tex=2048   atlas size
#
# Output: game/assets/car_<kind>.{hwm,png,json} and car_<kind>_n.png, car_<kind>_r.png; previews in
# assets/out/car_<kind>_*.png (quick previews are car_<kind>_q_*.png). The format, parts and
# pivots are described in assets/CARS.md; the specifications are in carspec.py, the kit in carkit.py.
# x is forward, y is left, z is up, the origin is on the ground under the middle of the car.
import sys, os, importlib, math
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hwm
import carkit
importlib.reload(hwm)
importlib.reload(carkit)
import carspec
importlib.reload(carspec)
import bpy
from mathutils import Vector
from carkit import Prof, Body, Cap, Buf, round_poly, clamp, smooth, srgb

ARGS = globals().get("ARGS", {})
QUICK = bool(ARGS.get("quick", 0))
VIEWS = set(str(ARGS.get("views", "")).split(",")) - {""}
PI = math.pi
carkit.DEBUG = bool(ARGS.get("debug", 0))
GAP = 0.005          # half a shut line
SEAL = [(-0.004, 0.0015), (0.009, 0.002), (0.012, -0.007)]


def sub(chains, pred):
    """The runs of each chain whose parameters satisfy pred(a, b)."""
    out = []
    for ch in chains or []:
        run = []
        for i, p in enumerate(ch["pts"]):
            if pred(*p):
                run.append(i)
            else:
                if len(run) > 1:
                    out.append({key: [ch[key][j] for j in run] for key in ("pts", "P", "N", "B")} | {"closed": False})
                run = []
        if len(run) > 1:
            out.append({key: [ch[key][j] for j in run] for key in ("pts", "P", "N", "B")} | {"closed": ch["closed"] and len(run) == len(ch["pts"])})
    return out


def build(kind):
    S = carspec.SPECS[kind]
    scene = hwm.reset()
    k = carkit.CarKit(scene)
    k.sun_z = float(ARGS.get("sun", 45))      # sun=-45 lights the car from behind (for looking at the tail)
    cop = S.get("cop", False)
    tint = srgb(S.get("tint", 0xb01c1c))
    name = "car_" + kind

    def P(part):
        """Name of the tinted twin of a part (police vehicles are not tinted)."""
        return part if cop else part + "_paint"

    # ---------------------------------------------------------------- materials (linear colours)
    base = (0.8, 0.8, 0.8)
    if cop:
        paint = k.mat_body("paint", (0.86, 0.86, 0.84), stripe=((0.95, 0.22, 0.02), S["stripe"][0], S["stripe"][1], S["W2"] * 0.55))
    else:
        paint = k.mat_body("paint", tint if QUICK else base)
    zb0 = S["belt"][len(S["belt"]) // 2][1]
    glass = k.mat_grad("glass", (0.010, 0.014, 0.018), (0.075, 0.105, 0.135), zb0, S["H"] + 0.1, rough=0.1, noise=0.25)
    k.see["glass"] = (S.get("see", 0.5), S.get("see_gain", 1.5))
    glass_in = k.mat("glass_in", (0.30, 0.38, 0.46), rough=0.3)
    rubber = k.mat("rubber", (0.011, 0.011, 0.012), rough=0.8)
    gapm = k.mat("gapm", (0.003, 0.003, 0.003), rough=0.9)
    plastic = k.mat_paint("plastic", S.get("plastic", (0.040, 0.042, 0.046)), rough=0.7, mottle=0.10, mottle_scale=120)
    black = k.mat_paint("black", (0.014, 0.014, 0.016), rough=0.6, mottle=0.08)
    trim = k.mat_paint("trim", (0.045, 0.047, 0.055), rough=0.8, mottle=0.08)
    lining = k.mat_grad("lining", (0.045, 0.047, 0.055), (0.38, 0.38, 0.36), zb0 + 0.02, zb0 + 0.04, rough=0.9)
    cloth = k.mat_cloth("cloth", S.get("cloth", (0.085, 0.10, 0.14)), weave=0.2, period=0.01, fleck=S.get("fleck", (0.30, 0.10, 0.10)), fleck_amt=0.35, wear=0.15)
    carpet = k.mat_paint("carpet", (0.018, 0.018, 0.020), rough=0.95, mottle=0.2, mottle_scale=200)
    chrome = k.mat("chrome", (0.80, 0.81, 0.83), rough=0.2)
    silver = k.mat("silver", (0.42, 0.43, 0.45), rough=0.35)
    lens = k.mat_grad("lens", (0.55, 0.58, 0.60), (0.80, 0.83, 0.86), 0.5, 0.75, rough=0.15, bands=(0.011, 0.22, "Y"))
    k.see["lens"] = (0.6, 1.0)
    red_l = k.mat_grad("red_lens", (0.40, 0.012, 0.01), (0.62, 0.02, 0.015), 0.5, 1.0, rough=0.2, bands=(0.009, 0.25, "Z"))
    amber_l = k.mat_grad("amber_lens", (0.75, 0.24, 0.02), (0.90, 0.32, 0.03), 0.5, 1.0, rough=0.2, bands=(0.009, 0.25, "Z"))
    white_l = k.mat_grad("white_lens", (0.62, 0.62, 0.60), (0.80, 0.80, 0.78), 0.5, 1.0, rough=0.2, bands=(0.009, 0.25, "Z"))
    tyre = k.mat_paint("tyre", (0.014, 0.014, 0.015), rough=0.85, mottle=0.15, mottle_scale=90)
    liner = k.mat("liner", (0.008, 0.008, 0.009), rough=0.95)
    alloy = isinstance(S.get("wheel", "trim"), tuple)
    try:        # wheel faces: plastic trim or painted steel is not metal in the roughness / metal map; alloys are
        steel = k.mat("steel", (0.30, 0.31, 0.33), rough=0.35 if alloy else 0.45, surf="metal" if alloy else "plastic")
    except TypeError:
        steel = k.mat("steel", (0.30, 0.31, 0.33), rough=0.4)
    plate_m = k.mat("plate", (0.8, 0.8, 0.8), rough=0.4)
    bowl = k.glow(k.mat("bowl", (0.85, 0.86, 0.84), rough=0.2), 0.15)
    for m in (trim, lining, cloth, carpet):
        k.glow(m, S.get("cabin_glow", 0.3))

    # ---------------------------------------------------------------- the body surface
    r = S["r"]
    Ra = r + S.get("arch", 0.06)
    xa_f, xa_r = S["axle"]
    B = Body(S["xr"], S["xf"], S["W2"], Prof(S["top"], S.get("top_r", 0.07)), Prof(S["belt"], 0.10), S["wr"], z0=S["z0"],
             crown=S.get("crown", 0.03), rf=S.get("rf", 0.05), barrel=S.get("barrel", 0.012), tuck=S.get("tuck", 0.05),
             front=S.get("front"), rear=S.get("rear"), wheels=((xa_f, r, Ra), (xa_r, r, Ra)), flare=S.get("flare", 0.012), flare_w=S.get("flare_w", 0.05),
             keys=[p[0] + d * S.get("top_r", 0.07) for p in S["top"][1:-1] for d in (-0.75, 0.75)] if S.get("top_r", 0.07) <= 0.0 else ())
    Cf, Cr = Cap(B, 1), Cap(B, -1)
    xr, xf, z0 = S["xr"], S["xf"], S["z0"]
    UTOP = 0.77           # edge of the windscreen / roof panels, just inside the roof rail
    UG0, UG1 = 1.30, 1.955    # side glass

    def crect(x0, x1, u1, rr=0.03, g=0.0, hole=False):
        """Region (or hole) across the centre line. `u1` may be (u at x0, u at x1)."""
        u0 = -0.2 if hole else 0.0
        ua, ub = u1 if isinstance(u1, tuple) else (u1, u1)
        return round_poly([(x0 - g, u0), (x1 + g, u0), (x1 + g, ub + g * 2), (x0 - g, ua + g * 2)], [0, 0, rr + g, rr + g])

    def srect(x0, x1, zlo, zhi, rr=0.02, g=0.0):
        """Side-view rectangle on the lower body, as a region."""
        cs = [(x0 - g, B.u_side(x0 - g, zhi + g)), (x1 + g, B.u_side(x1 + g, zhi + g)), (x1 + g, B.u_side(x1 + g, zlo - g)), (x0 - g, B.u_side(x0 - g, zlo - g))]
        return round_poly(cs, rr + g, 0.05)

    def glass_pair(nm, surf, poly, part="body", side=0, off=-0.007):
        k.panel(nm, surf, poly, [], glass, part, off=off, side=side, grid=2, dens=0.8)
        k.panel(nm + "_in", surf, poly[::2], [], glass_in, part, off=off - 0.004, flip=True, side=side, grid=4, dens=0.3)

    # ---------------------------------------------------------------- regions
    xs0, xs1 = S["screen"]                     # windscreen: base and header
    scr = dict(x0=xs1, x1=xs0, u1=UTOP)
    bon = dict(x0=xs0 + S.get("scuttle", 0.035), x1=xf, u1=S.get("bonnet_u", 0.86))
    xd0, xd1 = S["door"]                       # front door: rear and front shut lines
    zs = S["sill"]                             # bottom of the doors
    DTOP = 1.24

    def door_poly(x0, x1, g=0.0, top=DTOP):
        cs = [(x0 - g, top - g * 2), (x1 + g, top - g * 2), (x1 + g, B.u_side(x1 + g, zs - g)), (x0 - g, B.u_side(x0 - g, zs - g))]
        return round_poly(cs, [0.05 + g, 0.02 + g, 0.03 + g, 0.03 + g], 0.05)

    def win_poly(x0, x1, u0=UG0, u1=UG1, rr=0.035):
        return round_poly([(x0, u0), (x1, u0), (x1, u1), (x0, u1)], rr, 0.05)
    dwin = win_poly(xd0 + 0.055, S["dwin_x1"])
    side_wins = [win_poly(a, b) for (a, b) in S.get("side_wins", [])]
    rear_doors = S.get("rear_doors", [])       # [(x0, x1, window x0, window x1)]

    holes = [(crect(scr["x0"], scr["x1"], scr["u1"], 0.04, hole=True), "glass"),
             (crect(bon["x0"], bon["x1"] + 0.05, bon["u1"], 0.03, GAP, hole=True), "gap"),
             (door_poly(xd0, xd1, GAP), "door")]
    holes += [(w, "glass") for w in side_wins]
    for (a, b, wa, wb) in rear_doors:
        holes.append((door_poly(a, b, GAP), "gap"))
    for xa in (xa_f, xa_r):
        holes.append((B.xz_circle(xa, r, Ra), "arch"))
    zbt_f, zbt_r = S["bump_f"][0], S["bump_r"][0]       # top of the bumpers
    BW = S.get("bump_wing", 0.045)                      # painted wing between the arch and the bumper end
    holes.append((B.xz_poly([(xa_f + Ra + BW, -0.3), (xf + 0.5, -0.3), (xf + 0.5, zbt_f - 0.012), (xa_f + Ra + BW, zbt_f - 0.012)]), "none"))
    holes.append((B.xz_poly([(xa_r - Ra - BW, -0.3), (xr - 0.5, -0.3), (xr - 0.5, zbt_r - 0.012), (xa_r - Ra - BW, zbt_r - 0.012)]), "none"))
    signs = []          # lettering gets its own flush panels (set into the paint) with more texture
    for (x0, x1, za, zb2) in S.get("letters", []):
        m = 0.012
        sp = round_poly([(x0 - m, B.u_side(x0 - m, zb2 + m)), (x1 + m, B.u_side(x1 + m, zb2 + m)), (x1 + m, B.u_side(x1 + m, za - m)), (x0 - m, B.u_side(x0 - m, za - m))], 0, 0.08)
        signs.append((sp, x0 > xd0 and x1 < xd1))
    holes += [(sp, "none") for sp, on_door in signs if not on_door]
    ip = None
    if S["nose"].get("indicator"):       # amber lamps wrapped round the front corners, set into the wings
        x0, x1, za, zb2 = S["nose"]["indicator"]
        ip = round_poly([(x0, B.u_side(x0, zb2)), (x1, B.u_side(x1, zb2)), (x1, B.u_side(x1, za)), (x0, B.u_side(x0, za))], 0.012, 0.03)
        holes.append((ip, "ind"))
    rear = S["rear_style"]
    if rear == "hatch":
        tg = dict(x0=xr, x1=S["tailgate_x"], u1=S.get("tailgate_u", 0.84))
        rs = dict(x0=S["rscreen"][0], x1=S["rscreen"][1], u1=S.get("rscreen_u", 0.72))
        holes.append((crect(tg["x0"] - 0.05, tg["x1"], tg["u1"], 0.04, GAP, hole=True), "gap"))
    elif rear == "boot":
        rs = dict(x0=S["rscreen"][0], x1=S["rscreen"][1], u1=UTOP)
        bt = dict(x0=xr, x1=S["boot_x"], u1=S.get("boot_u", 0.86))
        holes.append((crect(rs["x0"], rs["x1"], rs["u1"], 0.04, hole=True), "glass"))
        holes.append((crect(bt["x0"] - 0.05, bt["x1"], bt["u1"], 0.03, GAP, hole=True), "gap"))

    # ---------------------------------------------------------------- shell
    k.set_part("body")
    k.dens = 0.6
    ch = k.panel("shell", B, B.rect(xr, xf, 0, 3, r=0), holes, paint, P("body"))
    k.strip("gap_wall", ch.get("gap"), [(0, 0), (0, -0.012)], gapm, "body", dens=0.3)
    k.strip("gap_floor", ch.get("gap"), [(-0.001, -0.012), (2 * GAP + 0.003, -0.012)], gapm, "body", dens=0.3)
    k.strip("aperture", ch.get("door"), [(0, 0), (0, -0.022)], gapm, "body", dens=0.3)
    k.strip("seal", ch.get("glass"), SEAL, rubber, "body", dens=0.6)
    k.strip("arch_lip", ch.get("arch"), [(0, 0), (0, -0.022)], paint, P("body"))
    k.strip("arch_liner", ch.get("arch"), [(-0.005, -0.018), (-0.005, -0.30), (Ra * 0.55, -0.31), (Ra * 0.98, -0.31)], liner, "body", dens=0.35)
    for sp, on_door in signs:
        if not on_door:
            k.panel("sign", B, sp, [], paint, P("body"), dens=2.6, grid=2)
    if ip:
        k.strip("ind_wall", ch.get("ind"), [(-0.004, 0.0015), (0.002, 0.0015), (0.003, -0.006)], black, "body", dens=0.6)
        k.panel("indicator", B, ip, [], amber_l, "body", off=-0.004, dens=1.5)
    k.strip("sill_lip", sub(ch.get("outer"), lambda a, b: b > 2.99 and xa_r < a < xa_f), [(0, 0), (0, -0.04)], paint, P("body"))

    # bonnet
    c2 = k.panel("bonnet", B, crect(bon["x0"], bon["x1"], bon["u1"], 0.03), [], paint, P("body"))
    k.strip("bonnet_edge", sub(c2.get("outer"), lambda a, b: a < xf - 0.001), [(0, 0), (0, -0.012)], gapm, "body", dens=0.3)
    # windscreen
    glass_pair("windscreen", B, crect(scr["x0"], scr["x1"], scr["u1"], 0.04))
    for i, w in enumerate(side_wins):
        glass_pair("side_glass%d" % i, B, w)
    # rear doors: fixed panels with real shut lines
    for i, (a, b, wa, wb) in enumerate(rear_doors):
        w = win_poly(wa, wb)
        c2 = k.panel("rdoor%d" % i, B, door_poly(a, b), [(w, "glass")], paint, P("body"))
        k.strip("rdoor_edge", c2.get("outer"), [(0, 0), (0, -0.012)], gapm, "body", dens=0.3)
        k.strip("rdoor_seal", c2.get("glass"), SEAL, rubber, "body", dens=0.6)
        glass_pair("rdoor_glass%d" % i, B, w)
        side_wins.append(w)
    if rear == "hatch":
        rsp = crect(rs["x0"], rs["x1"], rs["u1"], 0.04)
        c2 = k.panel("tailgate", B, crect(tg["x0"], tg["x1"], tg["u1"], 0.04), [(crect(rs["x0"], rs["x1"], rs["u1"], 0.04, hole=True), "glass")], paint, P("body"))
        k.strip("tailgate_edge", sub(c2.get("outer"), lambda a, b: a > xr + 0.001), [(0, 0), (0, -0.012)], gapm, "body", dens=0.3)
        k.strip("rscreen_seal", c2.get("glass"), SEAL, rubber, "body", dens=0.6)
        glass_pair("rscreen", B, rsp)
    elif rear == "boot":
        rsp = crect(rs["x0"], rs["x1"], rs["u1"], 0.04)
        glass_pair("rscreen", B, rsp)
        c2 = k.panel("bootlid", B, crect(bt["x0"], bt["x1"], bt["u1"], 0.03), [], paint, P("body"))
        k.strip("boot_edge", sub(c2.get("outer"), lambda a, b: a > xr + 0.001), [(0, 0), (0, -0.012)], gapm, "body", dens=0.3)
    else:
        rsp = None

    # ---------------------------------------------------------------- front doors
    for s, dp in ((1, "door_fl"), (-1, "door_fr")):
        hp = B.side(xd1, 0.6)
        k.part_pivot(dp, (hp.x, s * (hp.y - 0.012), 0.6))
        c2 = k.panel("door", B, door_poly(xd0, xd1), [(dwin, "glass")] + [(sp, "none") for sp, on_door in signs if on_door], paint, P(dp), side=s)
        for sp, on_door in signs:
            if on_door:
                k.panel("sign", B, sp, [], paint, P(dp), side=s, dens=2.6, grid=2)
        k.strip("door_edge", c2.get("outer"), [(0, 0), (0, -0.02)], gapm, dp, side=s, dens=0.3)
        k.strip("door_seal", c2.get("glass"), SEAL, rubber, dp, side=s, dens=0.6)
        glass_pair("door_glass", B, dwin, dp, side=s)
        c3 = k.panel("door_card", B, door_poly(xd0, xd1)[::2], [(dwin[::2], "glass")], lining, dp, off=-0.05, flip=True, side=s, grid=2, dens=0.7)
        k.strip("door_shut", c3.get("outer"), [(0, 0), (0, 0.03)], trim, dp, side=s, flip=True, dens=0.5)
        k.strip("door_reveal", c3.get("glass"), [(0, 0), (0, 0.04)], rubber, dp, side=s, flip=True, dens=0.4)
        k.strip("door_lip", c3.get("outer"), [(-0.002, 0.004), (0.017, 0.004)], rubber, dp, side=s, dens=0.3)     # the seal that closes the shut line

    # ---------------------------------------------------------------- cabin lining, floor
    k.dens = 1.0
    x_fw = S.get("firewall", xa_f - Ra - 0.02)
    x_in = S.get("cabin_rear", xr + 0.06)
    lin_holes = [(crect(scr["x0"], scr["x1"], scr["u1"], 0.04, hole=True), "glass"), (door_poly(xd0, xd1, GAP), "door")] + [(w, "glass") for w in side_wins]
    if rsp is not None:
        lin_holes.append((crect(rs["x0"], rs["x1"], rs["u1"], 0.04, hole=True), "glass"))
    k.dens = 0.5
    lin_holes = [(h[0][::2] if h[1] == "glass" else h[0], h[1]) for h in lin_holes]
    c4 = k.panel("lining", B, round_poly([(x_in, 0), (x_fw, 0), (x_fw, 2.95), (x_in, 2.95)], 0, 0.12), lin_holes, lining, "body", off=-0.035, flip=True, grid=2)
    k.strip("lining_door", c4.get("door"), [(0, 0), (0, 0.013)], trim, "body", flip=True)
    k.strip("lining_reveal", c4.get("glass"), [(0, 0), (0, 0.025)], rubber, "body", flip=True)
    zf = z0 + S.get("floor_h", 0.045)
    yw = S["W2"] - 0.06
    def inside(x, z, m=0.05):
        """Half width available inside the body at (x, z): interior pieces must not poke through."""
        return min(yw, B.side(clamp(x, xr, xf), z).y - m)
    fx = [x_in, x_in + 0.25, x_fw - 0.25, x_fw]
    k.quad("floor", [(x, -inside(x, zf), zf) for x in fx] + [(x, inside(x, zf), zf) for x in fx[::-1]], carpet, "body")
    yf0, yf1 = inside(x_fw, zf), inside(x_fw, zb0)
    k.quad("firewall", [(x_fw, -yf0, zf), (x_fw, -yf1, zb0), (x_fw, yf1, zb0), (x_fw, yf0, zf)], trim, "body")
    yr0, yr1 = inside(x_in, zf), inside(x_in, zb0)
    if S.get("rear_wall_full"):
        k.quad("rear_wall", [(x_in, yr0, zf), (x_in, yr1, zb0), (x_in, S["wr"], S["H"] - 0.06), (x_in, -S["wr"], S["H"] - 0.06), (x_in, -yr1, zb0), (x_in, -yr0, zf)], silver, "body")
    else:
        k.quad("rear_wall", [(x_in, yr0, zf), (x_in, yr1, zb0), (x_in, -yr1, zb0), (x_in, -yr0, zf)], trim, "body")
    k.dens = 0.2
    ux = [xr + 0.2, xr + 0.5, xf - 0.5, xf - 0.2]
    k.quad("under", [(x, inside(x, z0 + 0.03, 0.08), z0 + 0.01) for x in ux] + [(x, -inside(x, z0 + 0.03, 0.08), z0 + 0.01) for x in ux[::-1]], liner, "body")
    k.dens = 1.0
    interior(k, S, B, locals())
    wheels(k, S, B, locals())
    ends(k, S, B, Cf, Cr, locals())
    details(k, S, B, locals())

    # ---------------------------------------------------------------- previews / bake
    L = (xf - xr) / 3.74
    T = (0, 0, S["H"] * 0.42)
    opened = {"door_fr": 62, "door_fl": -35, "wheel_fl": 24, "wheel_fr": 24}
    ALL = (
        ("front", (4.5 * L, -3.3 * L, 1.9), T, 50),
        ("side", (0.0, -6.6 * L, 1.0), T, 55),
        ("rear", (-4.5 * L, -3.3 * L, 1.9), T, 50),
        ("left", (3.6 * L, 4.3 * L, 1.5), T, 50),
        ("open", (2.2 * L, -5.0 * L, 2.1), T, 50, opened),
        ("cabin", (xd0 - 0.25, -2.3 - S["W2"], z0 + 1.2), ((xd0 + xd1) / 2 + 0.15, -0.2, z0 + 0.55), 35, opened),
        ("top", (0.3, -0.6, 7.5 * L), (0, 0, 0.5), 50),
        ("nose", (3.6, -0.9, 0.9), (xf, 0, 0.55), 60),
        ("tail", (-3.6, -0.9, 1.0), (xr, 0, 0.6), 60),
        ("wheel", (xa_f + 0.9, -2.3, 0.6), (xa_f - 0.2, -S["W2"], 0.4), 60),
    )
    views = tuple(v for v in ALL if not VIEWS or v[0] in VIEWS)
    if ARGS.get("cam"):         # cam=x,y,z,tx,ty,tz,lens[,open]  a one-off view
        c = str(ARGS["cam"]).split(",")
        f = [float(v) for v in c[:7]]
        views = (("cam", tuple(f[0:3]), tuple(f[3:6]), f[6], opened if len(c) > 7 else {}),)
    if ARGS.get("dump"):
        out = {}
        bpy.context.view_layer.update()
        for ob, part in k.objs:
            bb = [ob.matrix_world @ Vector(c) for c in ob.bound_box]
            out[ob.name] = [part, len(ob.data.polygons)] + [round(min(b[i] for b in bb), 2) for i in range(3)] + [round(max(b[i] for b in bb), 2) for i in range(3)]
        return out
    k.marks["exhaust"] = [Vector((xr - 0.12, -S["W2"] * 0.5, S["bump_r"][1] - 0.01))]
    k.marks["driver_seat"] = [Vector((S["seat_x"] + 0.2, -S.get("seat_y", 0.36), z0 + S.get("floor_h", 0.045) + S.get("seat_h", 0.26) + 0.07))]
    k.info.update(kind=kind, wheel_radius=r, tyre_width=S["tyre_w"], half_track=S["track"], axle_front=xa_f, axle_rear=xa_r, door_open_deg=62, tinted=not cop)
    if S.get("scale"):
        k.rescale(*S["scale"])
        k.info.update(half_track=round(S["track"] * S["scale"][1], 4), axle_front=round(xa_f * S["scale"][0], 4), axle_rear=round(xa_r * S["scale"][0], 4))
    bpy.context.view_layer.update()
    lo, hi = Vector((9, 9, 9)), Vector((-9, -9, -9))
    for ob, part in k.objs:
        if part == "rack" or ob.name.startswith(("aerial", "mirror", "light", "lens", "bar_", "exhaust", "guard")):
            continue
        for c in ob.bound_box:
            w = ob.matrix_world @ Vector(c)
            for i in range(3):
                lo[i], hi[i] = min(lo[i], w[i]), max(hi[i], w[i])
    k.info["size"] = {"length": round(hi.x - lo.x, 3), "width": round(hi.y - lo.y, 3), "height": round(hi.z, 3), "front": round(hi.x, 3), "rear": round(lo.x, 3)}
    if QUICK:
        q = k.quick(name + "_q", views)
        q["size"] = k.info["size"]
        return q
    res = k.finish(name, tex=int(ARGS.get("tex", S.get("tex", 1024))), views=views, tint=tint)
    return {"tris": res["total_tris"], "parts": {p: s["tris"] for p, s in res["parts"].items()}, "pivots": res["pivots"], "size": k.info["size"], "previews": res["previews"]}


# ---------------------------------------------------------------------------------------------
def interior(k, S, B, E):
    trim, cloth, black, silver, carpet, chrome = (k.mats[n] for n in ("trim", "cloth", "black", "silver", "carpet", "chrome"))
    k.set_part("body")
    k.dens = 0.6
    z0 = S["z0"]
    zf = z0 + S.get("floor_h", 0.045)
    xs0 = S["screen"][0]
    W = S["W2"]
    zd = B.belt(xs0) - 0.005            # dashboard top
    yd = W - 0.075
    # dashboard: a pad across the car, with the binnacle in front of the driver (right-hand side)
    dx0, dx1 = xs0 + 0.04, xs0 - S.get("dash_depth", 0.40)
    sec = [(dx0, zd + 0.01), (dx1 + 0.12, zd), (dx1 + 0.03, zd - 0.015), (dx1, zd - 0.06), (dx1 + 0.015, zd - 0.15), (dx1 + 0.06, zd - 0.26), (dx1 + 0.10, zd - 0.30), (dx0, zd - 0.30)]
    k.sweep("dash", [(0, -yd, 0), (0, yd, 0)], sec, trim, side=(1, 0, 0), smooth=True)
    ys = -S.get("seat_y", 0.36)
    k.rbox("binnacle", (0.20, 0.36, 0.085), (dx1 + 0.12, ys, zd + 0.025), trim, r=0.03)
    k.dens = 1.2
    for i, dy in enumerate((-0.075, 0.075)):
        k.cyl("dial", 0.052, 0.006, (dx1 + 0.016, ys + dy, zd - 0.012), k.mat("dial", (0.55, 0.55, 0.5)), rot=(0, PI / 2 - 0.25, 0), segs=10)
    k.dens = 0.6
    k.rbox("glovebox", (0.02, 0.36, 0.13), (dx1 + 0.035, -ys, zd - 0.17), k.mat("trim2", (0.03, 0.031, 0.035)), r=0.008, seg=1)
    k.rbox("console", (0.05, 0.22, 0.20), (dx1 + 0.03, 0, zd - 0.17), black, r=0.01, seg=1)
    for i in range(3):
        k.cyl("knob", 0.014, 0.012, (dx1 + 0.0, -0.06 + i * 0.06, zd - 0.19), silver, rot=(0, PI / 2, 0), segs=6)
    k.rbox("radio", (0.012, 0.17, 0.045), (dx1 + 0.004, 0, zd - 0.12), k.mat("radio", (0.10, 0.10, 0.11)), r=0.004, seg=1)
    # steering wheel and column
    sw = Vector((dx1 - 0.11, ys, zd - 0.02))
    ax = Vector((-0.92, 0, 0.39)).normalized()
    ang = math.atan2(ax.x, ax.z)
    k.tube("column", [sw - ax * 0.22, sw], 0.022, black, segs=6)
    rr, rt = 0.185, 0.015
    k.lathe("wheel_rim", [(rr + rt * math.cos(a), rt * math.sin(a)) for a in [i / 6 * 2 * PI for i in range(6)]], sw, black, rot=(0, ang, 0), segs=16, closed=True)
    k.cyl("wheel_hub", 0.055, 0.035, sw - ax * 0.012, black, rot=(0, ang, 0), segs=10)
    e1 = Vector((0, 1, 0))
    e2 = e1.cross(ax)
    for a in (PI / 2, PI / 2 + 2.2, PI / 2 - 2.2):
        d = e1 * math.cos(a) + e2 * math.sin(a)
        k.sweep("spoke", [sw - ax * 0.008 + d * 0.03, sw + d * rr], [(-0.016, -0.006), (0.016, -0.006), (0.016, 0.006), (-0.016, 0.006)], black, side=d.cross(ax))
    for sgn in (1, -1):
        k.tube("stalk", [sw - ax * 0.07, sw - ax * 0.06 + Vector((0, sgn * 0.14, 0.0))], 0.007, black, segs=4)
    # tunnel, gear lever, handbrake
    sx = S["seat_x"]
    k.rbox("tunnel", (dx1 + 0.05 - (sx - 0.3), 0.16, 0.12), ((dx1 + 0.05 + sx - 0.3) / 2, 0, zf + 0.05), trim, r=0.02, seg=1)
    gl = Vector((sx + 0.36, 0, zf + 0.10))
    k.rbox("gaiter", (0.10, 0.09, 0.05), gl, black, r=0.015, seg=1, taper=(0.5, 0.5))
    k.tube("gear_lever", [gl, gl + Vector((-0.03, 0, 0.19))], 0.008, chrome, segs=5)
    k.rbox("gear_knob", (0.045, 0.04, 0.05), gl + Vector((-0.032, 0, 0.21)), black, r=0.015, seg=2)
    k.rbox("handbrake", (0.24, 0.035, 0.035), (sx + 0.06, 0, zf + 0.15), black, rot=(0, -0.22, 0), r=0.012, seg=1)
    # seats
    k.dens = 0.75
    zc = zf + S.get("seat_h", 0.26)

    def seat(x, y, w, hb=0.60, head=True):
        k.rbox("seat_base", (0.46, w - 0.06, 0.10), (x + 0.20, y, zc - 0.10), trim, r=0.02, seg=1)
        k.rbox("seat_cushion", (0.50, w, 0.13), (x + 0.21, y, zc), cloth, rot=(0, -0.10, 0), r=0.045, seg=1)
        k.rbox("seat_back", (0.13, w, hb), (x - 0.10, y, zc + hb / 2 + 0.01), cloth, rot=(0, -0.27, 0), r=0.05, seg=2, taper=(0.75, 0.9))
        for sy in (-1, 1):
            k.rbox("bolster", (0.42, 0.07, 0.07), (x + 0.21, y + sy * (w / 2 - 0.03), zc + 0.045), cloth, rot=(0, -0.10, 0), r=0.03, seg=1)
        if head:
            top = Vector((x - 0.10 - math.sin(0.27) * (hb / 2 + 0.11), y, zc + 0.01 + hb / 2 + math.cos(0.27) * (hb / 2 + 0.11)))
            k.rbox("headrest", (0.10, 0.25, 0.17), top, cloth, rot=(0, -0.2, 0), r=0.04, seg=2)
            for sy in (-1, 1):
                k.tube("head_post", [top + Vector((0.02, sy * 0.06, -0.14)), top + Vector((0, sy * 0.06, -0.05))], 0.006, chrome, segs=4)
    sy0 = S.get("seat_y", 0.36)
    seat(sx, -sy0, S.get("seat_w", 0.50))
    seat(sx, sy0, S.get("seat_w", 0.50))
    if S.get("bench"):
        bx, bw = S["bench"]
        k.rbox("bench_cushion", (0.48, bw, 0.14), (bx + 0.20, 0, zc - 0.005), cloth, rot=(0, -0.08, 0), r=0.045, seg=1)
        k.rbox("bench_base", (0.44, bw - 0.04, 0.14), (bx + 0.20, 0, zc - 0.13), trim, r=0.02, seg=1)
        k.rbox("bench_back", (0.13, bw, 0.52), (bx - 0.09, 0, zc + 0.27), cloth, rot=(0, -0.3, 0), r=0.05, seg=1)
        for sy in (-1, 1):
            k.rbox("bench_head", (0.09, 0.22, 0.13), (bx - 0.21, sy * bw * 0.27, zc + 0.60), cloth, rot=(0, -0.2, 0), r=0.035, seg=1)
    if S.get("shelf"):
        a, b = S["shelf"]
        zsh = B.belt(a) - 0.03
        ysh = W - 0.09
        k.box("parcel_shelf", (b - a, 2 * ysh, 0.02), ((a + b) / 2, 0, zsh), k.mat("shelf", (0.03, 0.03, 0.033), rough=0.9))
    # inner arch humps over the rear wheels
    xa_r, r = S["axle"][1], S["r"]
    if S.get("humps", True):
        Ra = r + S.get("arch", 0.06)
        x0, x1, zt, yi, yo = xa_r - Ra - 0.03, xa_r + Ra + 0.03, r + Ra + 0.03, W - 0.335, W - 0.045
        buf = Buf()
        v = [buf.vert(p) for p in [(x0, yi, zf), (x1, yi, zf), (x1, yi, zt), (x0, yi, zt), (x0, yo, zf), (x1, yo, zf), (x1, yo, zt), (x0, yo, zt)]]
        buf.face_facing([v[0], v[1], v[2], v[3]], Vector((0, -1, 0)))
        buf.face_facing([v[3], v[2], v[6], v[7]], Vector((0, 0, 1)))
        buf.face_facing([v[1], v[5], v[6], v[2]], Vector((1, 0, 0)))
        buf.face_facing([v[0], v[4], v[7], v[3]], Vector((-1, 0, 0)))
        k.emit("hump", buf, trim, "body", 0, smooth=False)
    k.dens = 1.0


def yw_(S):
    return S["W2"] - 0.07


# ---------------------------------------------------------------------------------------------
def wheels(k, S, B, E):
    tyre, steel, liner = k.mats["tyre"], k.mats["steel"], k.mats["liner"]
    r, w = S["r"], S["tyre_w"]
    rr = S.get("rim", r * 0.62)
    hw = w / 2
    yc = S["track"]
    style = S.get("wheel", "trim")
    img = carkit.wheel_image(style)
    for part, xa, s in (("wheel_fl", S["axle"][0], 1), ("wheel_fr", S["axle"][0], -1), ("wheel_rl", S["axle"][1], 1), ("wheel_rr", S["axle"][1], -1)):
        c = Vector((xa, s * yc, r))
        k.set_part(part, c)
        k.dens = 0.7
        sq = S.get("tyre_square", 0.0)
        prof = [(rr, -hw * 0.82), (rr + (r - rr) * 0.45, -hw), (r - 0.02 + sq * 0.012, -hw * 0.94), (r, -hw * 0.62), (r, hw * 0.62), (r - 0.02 + sq * 0.012, hw * 0.94), (rr + (r - rr) * 0.45, hw), (rr, hw * 0.82)]
        k.lathe_y("tyre", prof, c, s, tyre, segs=20)
        # rim: lip, well and face (the face pattern is painted on as a decal)
        dish = S.get("dish", 0.012)
        k.dens = 1.6
        k.lathe_y("rim", [(rr, hw * 0.82), (rr - 0.008, hw * 0.86), (rr - 0.016, hw * 0.80), (rr - 0.03, hw * 0.80 - dish), (rr * 0.45, hw * 0.80 - dish + 0.012), (rr * 0.22, hw * 0.80 - dish + 0.03), (0, hw * 0.80 - dish + 0.034)], c, s, steel, segs=16)
        k.dens = 0.3
        k.lathe_y("rim_back", [(0, -hw * 0.5), (rr * 0.5, -hw * 0.5), (rr, -hw * 0.82)], c, s, liner, segs=12)
        k.dens = 1.0
        face_y = s * (yc + hw * 0.80)
        d = rr - 0.014
        if s > 0:
            k.decal(img, (xa + d, face_y, r - d), (-2 * d, 0, 0), (0, 0, 2 * d), tol=0.05, rigid=c)
        else:
            k.decal(img, (xa - d, face_y, r - d), (2 * d, 0, 0), (0, 0, 2 * d), tol=0.05, rigid=c)
    k.set_part("body")
    # axles and a hint of suspension so the arches are not empty
    k.dens = 0.25
    for xa in S["axle"]:
        k.tube("axle", [(xa, -yc + hw, r), (xa, yc - hw, r)], 0.03, liner, segs=5)
    k.dens = 1.0


# ---------------------------------------------------------------------------------------------
def bumper(k, S, B, end, sect, mat, part, name="bumper", x_from=None, dens=0.8):
    """Sweeps `sect` [(out, z)] round the nose (end = 1) or tail (-1) from wheel arch to wheel arch."""
    sgn = float(end)
    xe = B.xf if end > 0 else B.xr
    r = S["r"]
    Ra = r + S.get("arch", 0.06)
    xa = S["axle"][0 if end > 0 else 1]
    x0 = xa + sgn * (Ra + S.get("bump_wing", 0.045) - 0.002) if x_from is None else x_from
    zm = (sect[0][1] + sect[-1][1]) / 2
    xs = [x0] + [x for x in (B.xs if end > 0 else B.xs[::-1]) if sgn * (x - x0) > 0.03 and sgn * (xe - x) > 0.004]
    path = []
    for x in xs:
        p = B.side(x, zm)
        path.append(Vector((p.x, p.y)))
    ye = B.F0(xe, B.u_side(xe, zm)).y
    n = 7
    for i in range(n + 1):
        p = B.D(Vector((xe, ye * (1 - i / n), zm)))
        path.append(Vector((p.x, p.y)))
    m = len(path)
    seg_n = []
    for i in range(m - 1):
        t = (path[i + 1] - path[i]).normalized()
        seg_n.append(Vector((-t.y, t.x)) * sgn)
    nor = []
    for i in range(m):
        a, b = seg_n[max(i - 1, 0)], seg_n[min(i, m - 2)]
        v = (a + b).normalized()
        nor.append(v / max(v.dot(b), 0.6))
    nor[-1] = Vector((sgn, 0))
    buf = Buf()
    rings = [[buf.vert((path[i].x + nor[i].x * o, path[i].y + nor[i].y * o, z)) for (o, z) in sect] for i in range(m)]
    for i in range(m - 1):
        for q in range(len(sect) - 1):
            do, dz = sect[q + 1][0] - sect[q][0], sect[q + 1][1] - sect[q][1]
            nn = (nor[i] + nor[i + 1]).normalized()
            want = Vector((nn.x * -dz, nn.y * -dz, do))
            buf.face_facing([rings[i][q], rings[i + 1][q], rings[i + 1][q + 1], rings[i][q + 1]], want)
    buf.face_facing(rings[0], Vector((-sgn, 0, 0)))
    k.emit(name, buf, mat, part, 0, dens=dens, sharp=50)
    return path, nor


def bump_sect(zt, zb, o, style=None):
    h = zt - zb
    if style == "box":
        return [(-0.035, zt), (o - 0.008, zt), (o, zt - 0.01), (o, zb + 0.01), (o - 0.008, zb), (-0.035, zb)]
    return [(-0.035, zt + 0.004), (o * 0.35, zt + 0.004), (o * 0.85, zt - 0.012), (o, zt - min(0.05, h * 0.2)), (o, zt - h * 0.45), (o * 0.8, zt - h * 0.55), (o * 0.55, zb + h * 0.2), (o * 0.4, zb + 0.01), (-0.02, zb - 0.01), (-0.09, zb)]


def ends(k, S, B, Cf, Cr, E):
    """Nose and tail: caps with lamps and grille, bumpers, number plates."""
    paint, plastic, black, chrome, lens, gapm, rubber, glass = (k.mats[n] for n in ("paint", "plastic", "black", "chrome", "lens", "gapm", "rubber", "glass"))
    red_l, amber_l, white_l, plate_m = (k.mats[n] for n in ("red_lens", "amber_lens", "white_lens", "plate"))
    P, GAP_ = E["P"], GAP
    xf, xr = S["xf"], S["xr"]
    zbt_f, zbt_r = S["bump_f"][0], S["bump_r"][0]
    k.set_part("body")

    def rpoly(y0, y1, z0, z1, rr=0.02):
        return round_poly([(y0, z0), (y1, z0), (y1, z1), (y0, z1)], rr, 0.05, us=1.0)

    def lamp_unit(C, poly, depth=0.045, bulbs=()):
        return poly

    # ---- nose
    F = S["nose"]
    cut = [(-1, -1), (2, -1), (2, zbt_f - 0.012), (-1, zbt_f - 0.012)]
    holes = [(cut, "none")]
    hl = round_poly(F["lamp"], F.get("lamp_r", 0.025), 0.05, us=1.0)
    holes.append((hl, "lamp"))
    if F.get("grille"):
        y1, zg0, zg1 = F["grille"]
        gr = round_poly([(-0.2, zg0), (y1, zg0), (y1, zg1), (-0.2, zg1)], [0, 0.015, 0.015, 0], 0.05, us=1.0)
        holes.append((gr, "grille"))
    ch = k.panel("nose", Cf, Cf.outline(), holes, paint, P("body"), dens=0.6)
    k.dens = 1.5
    bowl = k.mats["bowl"]
    k.strip("lamp_bezel", ch.get("lamp"), [(-0.007, 0.0015), (0.003, 0.002), (0.005, -0.012)], black, "body")
    k.strip("lamp_bowl", ch.get("lamp"), [(0.005, -0.012), (0.02, -0.05)], bowl, "body")
    k.panel("lamp_back", Cf, hl, [], bowl, "body", off=-0.05)
    k.panel("lamp_lens", Cf, hl, [], lens, "body", off=-0.004)
    lc = Vector((sum(p[0] for p in F["lamp"]) / len(F["lamp"]), sum(p[1] for p in F["lamp"]) / len(F["lamp"])))
    hc = Cf.pos(lc.x, lc.y)
    k.marks["headlamps"] = [Vector((hc.x, hc.y, hc.z)), Vector((hc.x, -hc.y, hc.z))]
    for sy in (-1, 1):
        for i, dy in enumerate(F.get("bulbs", (0.0,))):
            c = Cf.pos(lc.x + dy, lc.y)
            k.lathe("bulb", [(0.0, 0.0), (0.03, 0.004), (0.045, 0.02), (0.02, 0.03), (0.012, 0.045), (0.0, 0.05)], (c.x - 0.052, sy * c.y, c.z), k.glow(k.mat("bulb", (0.95, 0.93, 0.80)), 2.0), rot=(0, PI / 2, 0), segs=8)
    k.dens = 1.0
    if F.get("grille"):
        k.strip("grille_wall", ch.get("grille"), [(0, 0), (0, -0.03)], black, "body", dens=0.5)
        k.panel("grille_back", Cf, round_poly([(0, zg0), (y1, zg0), (y1, zg1), (0, zg1)], 0, 0.05, us=1.0), [], gapm, "body", off=-0.03, dens=0.3)
        ns = F.get("slats", 2)
        for i in range(ns):
            z = zg0 + (zg1 - zg0) * (i + 1) / (ns + 1)
            pts = [(-y1 + 0.004 + (2 * y1 - 0.008) * j / 8, z) for j in range(9)]
            k.rail("slat", Cf, pts, [(-0.005, -0.022), (0.005, -0.022), (0.005, -0.004), (-0.005, -0.004)], F.get("slat_mat") and k.mats[F["slat_mat"]] or black, "body", side=1, dens=0.6)
    for (y0, y1, za, zb2) in F.get("amber", []):
        k.panel("amber", Cf, rpoly(y0, y1, za, zb2, 0.008), [], amber_l, "body", off=0.003, dens=1.5)
    # front bumper
    bm = paint if S.get("bumper_paint") else plastic
    bp = P("body") if S.get("bumper_paint") else "body"
    zt, zb_ = S["bump_f"]
    o = S.get("bump_out", 0.035)
    sect = bump_sect(zt, zb_, o, S.get("bump_style"))
    path, nor = bumper(k, S, B, 1, sect, bm, bp)
    xn = path[-1].x + o
    # intake slot and number plate
    zpl = zt - 0.095
    def out_at(z):
        for (o1, z1), (o2, z2) in zip(sect[:-1], sect[1:]):
            if min(z1, z2) <= z <= max(z1, z2) and abs(z2 - z1) > 1e-6:
                return o1 + (o2 - o1) * (z - z1) / (z2 - z1)
        return o
    if F.get("intake"):         # a dark slot painted on a ribbon that follows the bumper
        iw, iz0, iz1 = F["intake"]
        buf = Buf()
        pts = [i for i in range(len(path)) if abs(path[i].y) <= iw / 2]
        ring = [(buf.vert((path[i].x + nor[i].x * (out_at(iz0) + 0.002), path[i].y + nor[i].y * (out_at(iz0) + 0.002), iz0)),
                 buf.vert((path[i].x + nor[i].x * (out_at(iz1) + 0.002), path[i].y + nor[i].y * (out_at(iz1) + 0.002), iz1))) for i in pts]
        for a, b in zip(ring[:-1], ring[1:]):
            buf.face_facing([a[0], b[0], b[1], a[1]], Vector((1, 0, 0)))
        k.emit("intake", buf, gapm, "body", 0, dens=0.3)
    k.dens = 3.0
    pz = F.get("plate_z", zpl)
    k.box("plate_f", (0.012, 0.52, 0.111), (xn + 0.003, 0, pz), plate_m)
    k.decal(carkit.text_image(S["reg"], 468, 100, (0.05, 0.05, 0.05), (0.93, 0.93, 0.90)), (xn + 0.009, -0.26, pz - 0.0555), (0, 0.52, 0), (0, 0, 0.111), tol=0.006)
    k.dens = 1.0
    if F.get("fogs"):
        fy, fz, fr = F["fogs"]
        for sy in (-1, 1):
            i = min(range(len(path)), key=lambda j: abs(path[j].y - fy))
            xfog = path[i].x + nor[i].x * out_at(fz) - 0.014
            k.dens = 2.0
            k.lathe("fog", [(0.0, -0.03), (fr, -0.03), (fr, 0.0), (fr * 0.95, 0.008), (fr * 0.6, 0.012), (0.0, 0.012)], (xfog, sy * fy, fz), k.mat_grad("fog_lens", (0.6, 0.6, 0.5), (0.9, 0.9, 0.8), fz - fr, fz + fr, bands=(0.008, 0.25, "Y")), rot=(0, PI / 2, 0), segs=12)
            k.lathe("fog_ring", [(fr - 0.002, -0.03), (fr - 0.002, 0.014), (fr + 0.012, 0.012), (fr + 0.012, -0.03)], (xfog, sy * fy, fz), black, rot=(0, PI / 2, 0), segs=12, closed=True)
            k.dens = 1.0

    # ---- tail
    T = S["tail"]
    cut = [(-1, -1), (2, -1), (2, zbt_r - 0.012), (-1, zbt_r - 0.012)]
    holes = [(cut, "none")]
    tl = round_poly(T["lamp"], T.get("lamp_r", 0.02), 0.05, us=1.0)
    holes.append((tl, "lamp"))
    lid = None
    if T.get("lid"):
        ly, lz0 = T["lid"]
        lid = [(-0.2, lz0), (ly, lz0), (ly, 3.0), (-0.2, 3.0)]
        holes.append((round_poly([(-0.2, lz0 - GAP_), (ly + GAP_, lz0 - GAP_), (ly + GAP_, 3.0), (-0.2, 3.0)], [0, 0.02, 0, 0], 0.05, us=1.0), "gap"))
    out = Cr.outline()
    ch = k.panel("tail", Cr, out, holes, paint, P("body"), dens=0.6)
    k.strip("tail_gap", ch.get("gap"), [(0, 0), (0, -0.012)], gapm, "body", dens=0.3)
    k.strip("tail_gap_floor", ch.get("gap"), [(-0.001, -0.012), (2 * GAP_ + 0.003, -0.012)], gapm, "body", dens=0.3)
    k.strip("tlamp_wall", ch.get("lamp"), [(0, 0), (0, -0.012)], black, "body")
    if lid:
        lh = [(cut, "none")]
        rw = T.get("rwin")
        if rw:
            wy, wz0, wz1 = rw[:3]
            wy0 = rw[3] if len(rw) > 3 else 0.0
            if wy0 > 0:
                wp = round_poly([(wy0, wz0), (wy, wz0), (wy, wz1), (wy0, wz1)], 0.04, 0.05, us=1.0)
                lh.append((wp, "glass"))
            else:
                wp = round_poly([(0, wz0), (wy, wz0), (wy, wz1), (0, wz1)], [0, 0.04, 0.04, 0], 0.05, us=1.0)
                lh.append((round_poly([(-0.2, wz0), (wy, wz0), (wy, wz1), (-0.2, wz1)], [0, 0.04, 0.04, 0], 0.05, us=1.0), "glass"))
        if T.get("vsplit"):
            lh.append(([(-1, lz0 - 0.1), (GAP_, lz0 - 0.1), (GAP_, 3.1), (-1, 3.1)], "split"))
            k.panel("lid_vsplit_floor", Cr, [(0, lz0), (GAP_ + 0.002, lz0), (GAP_ + 0.002, S["H"] - 0.06), (0, S["H"] - 0.06)], [], gapm, "body", off=-0.012, dens=0.3)
        zsplit = T.get("split")
        lp = round_poly([(0, lz0), (ly, lz0), (ly, 3.0), (0, 3.0)], [0, 0.02, 0, 0], 0.05, us=1.0)
        # clip the lid to the cap outline: triangulate the outline with everything outside the lid removed
        outside = [(ly, -1), (3, -1), (3, 4), (ly, 4)]
        below = [(-1, -1), (3, -1), (3, lz0), (-1, lz0)]
        lh += [(outside, "none"), (below, "none")]
        if zsplit:
            lh.append(([(-1, zsplit - GAP_), (3, zsplit - GAP_), (3, zsplit + GAP_), (-1, zsplit + GAP_)], "split"))
        c2 = k.panel("lid", Cr, out, lh, paint, P("body"), dens=0.6)
        k.strip("lid_edge", c2.get("none"), [(0, 0), (0, -0.012)], gapm, "body", dens=0.3)
        if zsplit or T.get("vsplit"):
            k.strip("lid_split", c2.get("split"), [(0, 0), (0, -0.012)], gapm, "body", dens=0.3)
        if zsplit:
            k.panel("lid_split_floor", Cr, [(0, zsplit - GAP_ - 0.002), (ly, zsplit - GAP_ - 0.002), (ly, zsplit + GAP_ + 0.002), (0, zsplit + GAP_ + 0.002)], [], gapm, "body", off=-0.012, dens=0.3)
        if rw:
            k.strip("rwin_seal", c2.get("glass"), SEAL, rubber, "body", dens=0.6)
            k.panel("rwin", Cr, wp, [], glass, "body", off=-0.007, grid=2, dens=0.8)
            k.panel("rwin_in", Cr, wp[::2], [], k.mats["glass_in"], "body", off=-0.011, flip=True, grid=4, dens=0.3)
    # lamp cluster: amber, red, white bands
    k.dens = 1.5
    zs_ = sorted(p[1] for p in T["lamp"])
    ys_ = sorted(p[0] for p in T["lamp"])
    tc = Cr.pos((ys_[0] + ys_[-1]) / 2, (zs_[0] + zs_[-1]) / 2)
    k.marks["taillamps"] = [Vector((tc.x, tc.y, tc.z)), Vector((tc.x, -tc.y, tc.z))]
    lo, hi = zs_[0], zs_[-1]
    if T.get("bands", "z") == "z":
        za, zw = hi - (hi - lo) * 0.30, lo + (hi - lo) * 0.2
        k.panel("tl_amber", Cr, tl, [([(-1, -1), (3, -1), (3, za), (-1, za)], "x")], amber_l, "body", off=-0.004)
        k.panel("tl_red", Cr, tl, [([(-1, za), (3, za), (3, 4), (-1, 4)], "x"), ([(-1, -1), (3, -1), (3, zw), (-1, zw)], "x")], red_l, "body", off=-0.004)
        k.panel("tl_white", Cr, tl, [([(-1, zw), (3, zw), (3, 4), (-1, 4)], "x")], white_l, "body", off=-0.004)
    else:       # side by side: amber outboard, red, white inboard
        y0, y1 = ys_[0], ys_[-1]
        ya, yw2 = y1 - (y1 - y0) * 0.30, y0 + (y1 - y0) * 0.22
        k.panel("tl_amber", Cr, tl, [([(-1, -1), (ya, -1), (ya, 4), (-1, 4)], "x")], amber_l, "body", off=-0.004)
        k.panel("tl_red", Cr, tl, [([(ya, -1), (3, -1), (3, 4), (ya, 4)], "x"), ([(-1, -1), (yw2, -1), (yw2, 4), (-1, 4)], "x")], red_l, "body", off=-0.004)
        k.panel("tl_white", Cr, tl, [([(yw2, -1), (3, -1), (3, 4), (yw2, 4)], "x")], white_l, "body", off=-0.004)
    k.dens = 1.0
    # rear bumper
    zt, zb_ = S["bump_r"]
    sect = bump_sect(zt, zb_, o, S.get("bump_style"))
    path, nor = bumper(k, S, B, -1, sect, bm, bp)
    xt = path[-1].x - o
    # rear plate (yellow), on the lid or the bumper
    pz = T["plate_z"]
    px = Cr.pos(0, pz).x - 0.004 if not T.get("plate_on_bumper") else xt - 0.003
    k.dens = 3.0
    k.box("plate_r", (0.012, 0.52, 0.111), (px, 0, pz), plate_m)
    k.decal(carkit.text_image(S["reg"], 468, 100, (0.05, 0.05, 0.05), (0.96, 0.78, 0.08)), (px - 0.006, 0.26, pz - 0.0555), (0, -0.52, 0), (0, 0, 0.111), tol=0.006)
    k.dens = 1.0
    if T.get("handle"):
        hz = T["handle"]
        hx = Cr.pos(0, hz).x
        k.rbox("lid_handle", (0.03, 0.56, 0.03), (hx - 0.006, 0, hz), black, r=0.01, seg=1)
    # exhaust
    ey = -S["W2"] * 0.5
    k.cyl("exhaust", 0.024, 0.26, (xt + 0.10, ey, zb_ - 0.01), chrome, rot=(0, PI / 2, 0), segs=8)
    k.cyl("exhaust_in", 0.019, 0.262, (xt + 0.10, ey, zb_ - 0.01), gapm, rot=(0, PI / 2, 0), segs=8)


# ---------------------------------------------------------------------------------------------
def details(k, S, B, E):
    paint, plastic, black, chrome, rubber, silver, gapm = (k.mats[n] for n in ("paint", "plastic", "black", "chrome", "rubber", "silver", "gapm"))
    P = E["P"]
    xd0, xd1 = S["door"]
    xa_f, xa_r = S["axle"]
    r = S["r"]
    Ra = r + S.get("arch", 0.06)
    xs0, xs1 = S["screen"]
    W = S["W2"]
    k.set_part("body")
    # rubbing strips along the flanks, split at the doors
    zr = S.get("rub_z")
    RUB = [(-0.022, -0.002), (-0.016, 0.011), (0.016, 0.011), (0.022, -0.002)]

    def run(x0, x1, z, part, side, sec=RUB, mat=plastic, step=0.09):
        n = max(2, int(abs(x1 - x0) / step) + 1)
        pts = [(x0 + (x1 - x0) * i / n, B.u_side(x0 + (x1 - x0) * i / n, z)) for i in range(n + 1)]
        k.rail("rub", B, pts, sec, mat, part, side=side, dens=0.6)
    if zr:
        run(xa_r + Ra + 0.035, xd0 - 0.012, zr, "body", 0)
        run(xd1 + 0.012, xa_f - Ra - 0.035, zr, "body", 0)
        for s, dp in ((1, "door_fl"), (-1, "door_fr")):
            run(xd0 + 0.01, xd1 - 0.01, zr, dp, s)
    # doors: handle, mirror, card furniture
    for s, dp in ((1, "door_fl"), (-1, "door_fr")):
        k.set_part(dp)
        zh = B.belt(xd0) - S.get("handle_drop", 0.10)
        xh = xd0 + 0.13
        hp = round_poly([(xh - 0.065, B.u_side(xh - 0.065, zh + 0.028)), (xh + 0.065, B.u_side(xh + 0.065, zh + 0.028)), (xh + 0.065, B.u_side(xh + 0.065, zh - 0.028)), (xh - 0.065, B.u_side(xh - 0.065, zh - 0.028))], 0.012, 0.05)
        k.panel("handle_recess", B, hp, [], black, dp, off=0.0015, side=s, dens=1.2)
        c = B.side(xh, zh + 0.008, 0.014)
        k.rbox("handle", (0.105, 0.016, 0.024), (c.x, s * c.y, c.z), chrome if S.get("chrome_handles") else black, r=0.006, seg=1)
        # mirror on the quarter panel ahead of the window
        xm = S.get("mirror_x", S["dwin_x1"] + 0.07)
        zm = B.belt(xm) + 0.035
        mp = B.side(xm, zm)
        k.rbox("mirror_foot", (0.11, 0.05, 0.07), (mp.x, s * (mp.y + 0.012), mp.z + 0.015), black, r=0.015, seg=1)
        mc = Vector((mp.x - 0.01, s * (mp.y + 0.105), mp.z + 0.045))
        if S.get("mirror_paint"):
            k.set_part(P(dp))
        k.rbox("mirror", (0.075, 0.17, 0.115), mc, paint if S.get("mirror_paint") else black, r=0.03, seg=2)
        k.set_part(dp)
        k.quad("mirror_glass", [mc + Vector((-0.039, s * 0.07, 0.045)), mc + Vector((-0.039, s * -0.07, 0.045)), mc + Vector((-0.039, s * -0.07, -0.045)), mc + Vector((-0.039, s * 0.07, -0.045))] if s > 0 else
               [mc + Vector((-0.039, s * -0.07, 0.045)), mc + Vector((-0.039, s * 0.07, 0.045)), mc + Vector((-0.039, s * 0.07, -0.045)), mc + Vector((-0.039, s * -0.07, -0.045))], k.mat_grad("mirror_glass", (0.25, 0.28, 0.30), (0.55, 0.65, 0.75), zm, zm + 0.1, rough=0.1), dp, dens=1.0)
        # inside: armrest, pull, winder, pocket
        za = B.belt(xd0) - 0.20
        xmid = (xd0 + xd1) / 2
        c = B.side(xmid - 0.05, za, -0.075)
        k.rbox("armrest", (0.42, 0.06, 0.05), (c.x, s * c.y, c.z), k.mats["trim"], r=0.02, seg=1)
        c = B.side(xmid + 0.22, za - 0.08, -0.058)
        k.cyl("winder", 0.028, 0.02, (c.x, s * c.y, c.z), black, rot=(PI / 2, 0, 0), segs=8)
        c = B.side(xmid, S["sill"] + 0.11, -0.065)
        k.rbox("pocket", (0.55, 0.035, 0.11), (c.x, s * c.y, c.z), k.mats["trim"], r=0.012, seg=1)
        c = B.side(xd0 + 0.14, za + 0.08, -0.055)
        k.rbox("release", (0.09, 0.015, 0.03), (c.x, s * c.y, c.z), chrome, r=0.006, seg=1)
    k.set_part("body")
    for (a, b, wa, wb) in S.get("rear_doors", []):      # rear door handles
        zh = B.belt(a) - S.get("handle_drop", 0.10)
        xh = a + 0.13
        hp = round_poly([(xh - 0.065, B.u_side(xh - 0.065, zh + 0.028)), (xh + 0.065, B.u_side(xh + 0.065, zh + 0.028)), (xh + 0.065, B.u_side(xh + 0.065, zh - 0.028)), (xh - 0.065, B.u_side(xh - 0.065, zh - 0.028))], 0.012, 0.05)
        k.panel("rhandle_recess", B, hp, [], black, "body", off=0.0015, dens=1.2)
        c = B.side(xh, zh + 0.008, 0.014)
        for s in (1, -1):
            k.rbox("rhandle", (0.105, 0.016, 0.024), (c.x, s * c.y, c.z), chrome if S.get("chrome_handles") else black, r=0.006, seg=1)
    # wipers
    sec = B.sect(xs0 - 0.02)
    for yp in S.get("wipers", (-0.38, 0.10)):
        def on_screen(x, y, off):
            return B.P(x, 0.8 * y / sec[1][0], off)
        p0 = on_screen(xs0 + 0.012, yp, 0.012)
        p1 = on_screen(xs0 - 0.05, yp + 0.25, 0.022)
        k.cyl("wiper_boss", 0.016, 0.02, p0, black, segs=6)
        k.tube("wiper_arm", [p0, p1], 0.005, black, segs=4)
        a, b = on_screen(xs0 - 0.035, yp + 0.02, 0.012), on_screen(xs0 - 0.065, yp + 0.46, 0.012)
        k.sweep("wiper_blade", [a, (a + b) / 2 + Vector((0, 0, 0.002)), b], [(-0.004, -0.008), (0.004, -0.008), (0.004, 0.008), (-0.004, 0.008)], black, side=(1, 0, 0))
    # mudflaps behind each wheel
    for xa in (xa_f, xa_r):
        for sy in (-1, 1):
            k.box("mudflap", (0.012, 0.19, 0.15), (xa - math.sqrt(max(Ra * Ra - (S["z0"] - r) ** 2, 0.01)) - 0.008, sy * S["track"], S["z0"] - 0.045), black)
    # aerial
    ax, ay = S.get("aerial", (xs1 - 0.06, 0.0))
    ap = B.P(ax, 0.8 * ay / max(B.sect(ax)[1][0], 0.1))
    k.cyl("aerial_base", 0.014, 0.02, ap + Vector((0, 0, 0.006)), black, segs=6)
    k.tube("aerial", [ap, ap + Vector((-0.20, 0, 0.42))], 0.0035, black, segs=3)
    # fuel flap (right-hand rear quarter)
    if S.get("fuel"):
        fx, fz = S["fuel"]
        fp = round_poly([(fx - 0.075, B.u_side(fx - 0.075, fz + 0.065)), (fx + 0.075, B.u_side(fx + 0.075, fz + 0.065)), (fx + 0.075, B.u_side(fx + 0.075, fz - 0.065)), (fx - 0.075, B.u_side(fx - 0.075, fz - 0.065))], 0.03, 0.05)
        c2 = k.panel("fuel_flap", B, fp, [], paint, P("body"), off=0.003, side=-1)
        k.strip("fuel_edge", c2.get("outer"), [(0, 0), (0.001, -0.006)], gapm, "body", side=-1)
    # roof gutters / rails
    for name in S.get("extras", ()):
        EXTRAS[name](k, S, B, E, run)


# ---------------------------------------------------------------------------------------------
# things only some vehicles have
def x_cop(k, S, B, E, run):
    """Roof light bar (lenses are the parts light_l, light_r) and POLICE lettering.

    A late-90s British bar: long, low and straight across the roof, a black base on two rubber feet
    that stand on the roof (the roof is crowned, so they are taller towards its edges) and a strap
    from each down to the door frame, a blue lens over each half, a white box in the middle with
    POLICE ahead and behind, and rounded black end caps. It sits 15 mm clear of the roof's highest
    point under it."""
    black = k.mats["black"]
    xb, W = S["bar_x"], S.get("bar_w", 1.04)
    D = S.get("bar_d", 0.25)               # fore and aft
    L = W / 2

    def roof_at(x, y):
        """Height of the roof at (x, y) (the body's top surface, found along its u)."""
        y = abs(y)
        lo, hi = 0.0, 1.2
        if B.pos(x, hi).y <= y:
            return B.pos(x, hi).z
        for _ in range(28):
            m = (lo + hi) / 2
            if B.pos(x, m).y < y:
                lo = m
            else:
                hi = m
        return B.pos(x, lo).z
    xs = (xb - D / 2, xb, xb + D / 2)
    z0 = max(roof_at(x, y) for x in xs for y in (0.0, 0.2 * L, 0.5 * L, 0.8 * L, L)) + 0.015
    H = 0.095                              # base to the top of the lenses
    zl = z0 + 0.012                        # foot of the lenses and the sign box
    blue = k.mat_grad("blue_lens", (0.012, 0.05, 0.42), (0.03, 0.14, 0.78), zl, z0 + H, rough=0.12, bands=(0.010, 0.25, "Y"))
    white = k.mat("bar_white", (0.72, 0.72, 0.70), rough=0.35)
    rubber = k.mat("bar_rubber", (0.02, 0.02, 0.02), rough=0.9)
    k.set_part("body")
    # the base: a black extrusion the full length, under the lenses, the box and the end caps
    k.rbox("bar_base", (D, W - 0.02, 0.020), (xb, 0, z0 + 0.010), black, r=0.008, seg=1)
    # feet: rubber pads on the roof under the base, and the strap that holds each to the
    # door frame down the roof's edge
    for sy in (-1, 1):
        yf = sy * (L - 0.14)
        zf = min(roof_at(x, yf) for x in xs) - 0.004
        k.box("bar_foot", (D * 0.55, 0.07, z0 - zf), (xb, yf, (z0 + zf) / 2), rubber)
        e0 = B.P(xb, 0.86, 0.004)
        e1 = B.P(xb, 1.02, 0.004)
        k.tube("bar_strap", [Vector((xb, yf, z0 + 0.004)), Vector((xb, sy * (abs(yf) + 0.06), roof_at(xb, abs(yf) + 0.06) + 0.004)),
                             Vector((e0.x, sy * e0.y, e0.z)), Vector((e1.x, sy * e1.y, e1.z))], 0.004, black, segs=4)
    # the sign box in the middle: white, with POLICE on its front and back faces
    ys = 0.15
    k.dens = 4.0                           # (finer in the atlas, so the lettering is legible)
    k.rbox("bar_sign", (D - 0.03, 2 * ys - 0.01, H - 0.014), (xb, 0, zl + (H - 0.014) / 2), white, r=0.012, seg=1)
    sign = carkit.text_image("POLICE", 400, 80, (0.03, 0.05, 0.30), (1, 1, 1), char_h=0.78, stroke=0.15, alpha_bg=0.0)
    xf = xb + (D - 0.03) / 2
    sw, sh = 2 * ys - 0.07, (H - 0.014) * 0.55
    zs = zl + (H - 0.014) / 2 - sh / 2
    k.decal(sign, (xf, -sw / 2, zs), (0, sw, 0), (0, 0, sh), tol=0.012)            # read from ahead
    k.decal(sign, (2 * xb - xf, sw / 2, zs), (0, -sw, 0), (0, 0, sh), tol=0.012)   # and from behind
    k.dens = 1.0
    # end caps, rounded off
    for sy in (-1, 1):
        k.rbox("bar_end", (D - 0.008, 0.07, H - 0.006), (xb, sy * (L - 0.045), zl + (H - 0.006) / 2 - 0.003), black, r=0.03, seg=3)
    # the lenses, one over each half, rounded at every edge
    ly0, ly1 = ys, L - 0.075
    for sy, part in ((1, "light_l"), (-1, "light_r")):
        c = Vector((xb, sy * (ly0 + ly1) / 2, zl + H / 2 - 0.006))
        k.set_part(part, c)
        k.dens = 1.5
        k.rbox("lens", (D - 0.012, ly1 - ly0, H - 0.012), c, blue, r=0.032, seg=3)
    k.set_part("body")
    k.dens = 1.0
    img = carkit.text_image("POLICE", 400, 80, (0.04, 0.07, 0.38), (1, 1, 1), char_h=0.82, stroke=0.16, alpha_bg=0.0)
    xd0, xd1 = S["door"]
    for (x0, x1, z0, z1) in S["letters"]:
        ys = B.side((x0 + x1) / 2, (z0 + z1) / 2).y + 0.012
        k.decal(img, (x1, ys, z0), (x0 - x1, 0, 0), (0, 0, z1 - z0), tol=0.032)
        k.decal(img, (x0, -ys, z0), (x1 - x0, 0, 0), (0, 0, z1 - z0), tol=0.032)


def x_sports(k, S, B, E, run):
    """Whale tail, lip spoiler, splitter, sill skirts, bonnet vents."""
    paint, black = k.mats["paint"], k.mats["black"]
    P = E["P"]
    xr, z0 = S["xr"], S["z0"]
    zd = B.top(xr + 0.22)
    zw = zd + 0.17
    k.set_part(P("body"))
    k.dens = 0.7
    sec = [(xr + 0.40, zw - 0.04), (xr + 0.22, zw - 0.008), (xr - 0.02, zw + 0.012), (xr - 0.07, zw + 0.034), (xr - 0.078, zw + 0.016), (xr - 0.02, zw - 0.016), (xr + 0.22, zw - 0.034)]
    k.sweep("wing", [(0, -0.70, 0), (0, 0.70, 0)], sec, paint, side=(1, 0, 0), smooth=True)
    for sy in (-1, 1):
        k.rbox("wing_end", (0.50, 0.03, 0.11), (xr + 0.16, sy * 0.705, zw - 0.022), paint, rot=(0, 0.09, 0), r=0.012, seg=1)
        k.rbox("wing_leg", (0.24, 0.07, zw - zd + 0.04), (xr + 0.25, sy * 0.50, (zw + zd) / 2 - 0.035), paint, rot=(0, -0.25, 0), r=0.025, seg=1)
    zl = B.top(xr + 0.03)
    k.sweep("lip", [(0, -0.60, 0), (0, 0.60, 0)], [(xr + 0.12, zl - 0.012), (xr - 0.035, zl + 0.03), (xr - 0.045, zl + 0.012), (xr + 0.01, zl - 0.03)], paint, side=(1, 0, 0), smooth=True)
    k.set_part("body")
    o = S.get("bump_out", 0.035)
    zb = S["bump_f"][1]
    bumper(k, S, B, 1, [(-0.03, zb + 0.03), (o + 0.03, zb + 0.03), (o + 0.036, zb + 0.014), (o + 0.03, zb), (-0.03, zb)], black, "body", name="splitter", dens=0.4)
    r = S["r"]
    Ra = r + S.get("arch", 0.06)
    run(S["axle"][1] + Ra + 0.03, S["axle"][0] - Ra - 0.03, z0 + 0.045, P("body"), 0, sec=[(-0.05, -0.006), (-0.042, 0.02), (0.035, 0.03), (0.05, -0.006)], mat=paint)
    k.dens = 1.0
    xs0 = S["screen"][0]
    k.panel("vent", B, round_poly([(xs0 + 0.26, 0.2), (xs0 + 0.52, 0.2), (xs0 + 0.52, 0.44), (xs0 + 0.26, 0.44)], 0.012), [], k.mat_grad("louvre", (0.01, 0.01, 0.011), (0.03, 0.03, 0.033), 0, 1, bands=(0.035, 0.6, "X")), "body", off=0.0025)


def x_jeep(k, S, B, E, run):
    """Roof rails, bonnet castellations, black pillars."""
    paint, black, plastic = k.mats["paint"], k.mats["black"], k.mats["plastic"]
    P = E["P"]
    xs0, xs1 = S["screen"]
    xd0, xd1 = S["door"]
    k.set_part("body")
    k.dens = 0.5
    # castellations: raised strips along the bonnet edges
    pts = [(xs0 + 0.07 + (S["xf"] - 0.05 - xs0 - 0.07) * i / 8, 0.64) for i in range(9)]
    k.rail("castle", B, pts, [(-0.075, -0.004), (-0.06, 0.02), (0.06, 0.02), (0.075, -0.004)], paint, P("body"), side=0)
    # roof rails on feet
    xa, xb = xs1 - 0.25, S["xr"] + 0.2
    n = 6
    for sy in (-1, 1):
        pp = [B.P(xa + (xb - xa) * i / n, 0.70, 0.055) for i in range(n + 1)]
        k.tube("roof_rail", [Vector((p.x, sy * p.y, p.z)) for p in pp], 0.014, black, segs=5)
        for i in range(0, n + 1, 2):
            f = B.P(xa + (xb - xa) * i / n, 0.70, 0.02)
            k.box("rail_foot", (0.07, 0.03, 0.05), (f.x, sy * f.y, f.z), black)
    # black pillars between the side windows
    u0, u1 = E["UG0"] - 0.035, E["UG1"] + 0.012

    def pil(x0, x1, part, side):
        k.panel("pillar", B, round_poly([(x0, u0), (x1, u0), (x1, u1), (x0, u1)], 0), [], black, part, off=0.002, side=side, dens=0.4)
    a, b, wa, wb = S["rear_doors"][0]
    pil(wb + 0.012, xd0 - 0.004, "body", 0)
    for s, dp in ((1, "door_fl"), (-1, "door_fr")):
        pil(xd0 + 0.004, xd0 + 0.045, dp, s)
    pil(S["side_wins"][0][1] + 0.012, wa - 0.012, "body", 0)
    k.dens = 1.0


def x_van(k, S, B, E, run):
    """Pressed ribs along the sides, panel seams, sliding-door outline, rear door handle."""
    paint, black, gapm = k.mats["paint"], k.mats["black"], k.mats["gapm"]
    P = E["P"]
    xd0 = S["door"][0]
    RIB = [(-0.035, -0.003), (-0.02, 0.009), (0.02, 0.009), (0.035, -0.003)]
    k.set_part("body")
    for z in (0.83, 1.02, 1.42):
        run(xd0 - 0.12, S["xr"] + 0.12, z, P("body"), 0, sec=RIB, mat=paint, step=0.3)
    SEAM = [(-0.004, 0.0), (0.004, 0.0), (0.004, 0.0015), (-0.004, 0.0015)]

    def seam(x, z0, z1, side):
        pts = [(x, B.u_side(x, z0 + (z1 - z0) * i / 6)) for i in range(7)]
        k.rail("seam", B, pts, SEAM, gapm, "body", side=side, dens=0.3)
    seam(-0.85, 0.45, 1.88, 0)
    seam(xd0 - 0.07, 0.45, 1.88, 1)             # sliding door on the nearside
    run(-0.87, S["xr"] + 0.35, 1.115, "body", 1, sec=[(-0.012, 0.0), (0.012, 0.0), (0.012, 0.01), (-0.012, 0.01)], mat=black)
    hp = B.side(-0.72, 1.02, 0.012)
    k.rbox("slide_handle", (0.10, 0.02, 0.03), (hp.x, hp.y, hp.z), black, r=0.006, seg=1)
    k.rbox("rear_handle", (0.02, 0.035, 0.16), (S["xr"] - 0.012, -0.07, 1.05), black, r=0.006, seg=1)
    for sy in (-1, 1):                         # hinges
        for z in (0.75, 1.55):
            k.box("hinge", (0.03, 0.02, 0.07), (S["xr"] - 0.004, sy * (S["W2"] - 0.065), z), black)


def x_rack(k, S, B, E, run):
    """Roof rack with a ladder: the optional part `rack`."""
    H = S["H"]
    galv = k.mat("galv", (0.33, 0.34, 0.35), rough=0.5, wear=0.2)
    alu = k.mat("alu", (0.55, 0.56, 0.57), rough=0.4)
    k.set_part("rack", (0, 0, H))
    k.dens = 0.6
    x0, x1, yr, z = -2.15, 0.55, 0.74, H + 0.15
    for sy in (-1, 1):
        k.box("rack_rail", (x1 - x0, 0.03, 0.03), ((x0 + x1) / 2, sy * yr, z), galv)
        k.box("rack_rail2", (x1 - x0, 0.02, 0.02), ((x0 + x1) / 2, sy * yr, z + 0.09), galv)
        for i in range(4):
            x = x0 + 0.1 + (x1 - x0 - 0.2) * i / 3
            k.box("rack_leg", (0.03, 0.03, 0.2), (x, sy * (yr + 0.035), H + 0.06), galv, rot=(sy * 0.35, 0, 0))
            k.box("rack_post", (0.02, 0.02, 0.09), (x, sy * yr, z + 0.045), galv)
    for i in range(6):
        x = x0 + (x1 - x0) * i / 5
        k.box("rack_bar", (0.03, 2 * yr, 0.025), (x, 0, z), galv)
    for y in (0.20, 0.56):
        k.box("ladder_side", (2.5, 0.022, 0.06), (-0.85, y, z + 0.05), alu)
    for i in range(9):
        k.box("ladder_rung", (0.025, 0.36, 0.025), (-2.0 + i * 0.2875, 0.38, z + 0.05), alu)
    k.set_part("body")
    k.dens = 1.0


def x_swat(k, S, B, E, run):
    """Mesh guard over the windscreen."""
    black = k.mats["black"]
    xs0, xs1 = S["screen"]
    k.set_part("body")
    k.dens = 0.5
    us = 0.74

    def pt(x, u):
        p = B.P(x, abs(u), 0.04)
        return Vector((p.x, math.copysign(p.y, u) if u else 0.0, p.z))
    xa, xb = xs0 - 0.03, xs1 + 0.03
    for i in range(13):
        u = -us + 2 * us * i / 12
        k.tube("guard_v", [pt(xa, u), pt((xa + xb) / 2, u), pt(xb, u)], 0.006 if 0 < i < 12 else 0.012, black, segs=4)
    for j in range(7):
        x = xa + (xb - xa) * j / 6
        k.tube("guard_h", [pt(x, -us + 2 * us * i / 6) for i in range(7)], 0.006 if 0 < j < 6 else 0.012, black, segs=4)
    for u in (-us, us):
        for x in (xa, xb):
            a = pt(x, u)
            b = B.P(x, abs(u), 0.0)
            k.tube("guard_stay", [a, Vector((b.x, math.copysign(b.y, u), b.z))], 0.008, black, segs=4)
    k.dens = 1.0


def x_pickup(k, S, B, E, run):
    """The pickup's back: a ribbed load floor on the deck behind the cab, drop sides and a
    tailboard round it, a ladder frame behind the cab, and the cab's back window."""
    paint, black, plastic = k.mats["paint"], k.mats["black"], k.mats["plastic"]
    glass = k.mats["glass"]
    P = E["P"]
    W, xr = S["W2"], S["xr"]
    xc = S["top"][-3][0]                  # the foot of the cab's back
    zd = S["top"][-2][1]                  # the deck
    x0, x1 = xr + 0.05, xc - 0.06
    h = 0.30
    k.set_part("body")
    k.dens = 0.5
    k.box("load_floor", (x1 - x0 - 0.06, 2 * W - 0.20, 0.012), ((x0 + x1) / 2, 0, zd + 0.012), plastic)
    for i in range(7):
        y = -W + 0.16 + i * (2 * W - 0.32) / 6
        k.box("floor_rib", (x1 - x0 - 0.10, 0.03, 0.012), ((x0 + x1) / 2, y, zd + 0.022), plastic)
    # the ladder frame: two posts, a top rail, a mesh of bars over the cab's back window
    zt = S["H"] + 0.03
    for s in (1, -1):
        k.box("frame_post", (0.04, 0.04, zt - zd), (x1 + 0.03, s * (W - 0.10), (zt + zd) / 2), black)
    k.box("frame_rail", (0.04, 2 * W - 0.16, 0.04), (x1 + 0.03, 0, zt), black)
    for i in range(1, 6):
        y = -W + 0.10 + i * (2 * W - 0.20) / 6
        k.box("frame_bar", (0.016, 0.016, zt - zd - 0.36), (x1 + 0.03, y, (zt + zd + 0.36) / 2), black)
    k.box("frame_mid", (0.03, 2 * W - 0.2, 0.03), (x1 + 0.03, 0, zd + 0.36), black)
    # the cab's back window: a dark pane let into the back of the cab
    xa, za = S["top"][-4]
    slope = math.atan2(xa - xc, za - zd)
    zm = zd + (za - zd) * 0.60
    xm = xc + (xa - xc) * 0.60 - 0.012
    k.box("cab_window", (0.014, 2 * S["wr"] - 0.34, (za - zd) * 0.46), (xm, 0, zm), glass, rot=(0, slope, 0))
    k.set_part(P("body"))
    k.dens = 0.8
    for s in (1, -1):
        k.box("drop_side", (x1 - x0, 0.03, h), ((x0 + x1) / 2, s * (W - 0.04), zd + h / 2), paint)
        for x in (x0 + 0.02, (x0 + x1) / 2, x1 - 0.02):
            k.box("side_strap", (0.05, 0.012, h + 0.03), (x, s * (W - 0.02), zd + h / 2 - 0.015), paint)
    k.box("tail_board", (0.03, 2 * W - 0.10, h), (x0 + 0.015, 0, zd + h / 2), paint)
    k.set_part("body")
    k.dens = 1.0


EXTRAS = {"cop": x_cop, "sports": x_sports, "jeep": x_jeep, "van": x_van, "rack": x_rack, "swat": x_swat, "pickup": x_pickup}


kinds = [str(ARGS["kind"])] if ARGS.get("kind") else list(carspec.SPECS.keys())
result = {}
for kind in kinds:
    result[kind] = build(kind)
