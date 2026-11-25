# The town bus: a late-90s British step-entrance midibus, 9 m long, in the livery of Arrayva, the
# operator that runs the 12 (an invented name; no real maker's or operator's likeness, badges or
# lettering). Built from flat bands round a rounded-rectangle plan, with real holes for the
# windows and the entrance, a lined saloon, a driver's cab and seats behind the glass.
#
#   node harness/blender.mjs run assets/bus.py --port 9878                 bake and export
#   node harness/blender.mjs run assets/bus.py --port 9878 quick=1         unbaked previews
#   ... views=near,open   only these previews        tex=1024   atlas size
#
# Output: game/assets/car_bus.{hwm,png,json}, car_bus_n.png, car_bus_r.png (the vehicles' format,
# assets/CARS.md, baked by carkit.CarKit.finish); previews in assets/out/car_bus_*.png.
# x is forward, y is left (the nearside, where the door is), z is up; the origin is on the ground
# under the middle of the bus.
#
# Parts: body (everything fixed: the livery is baked in its real colours, so there is no `_paint`
# part), wheel_fl, wheel_fr, wheel_rl, wheel_rr, and the entrance's two folding leaves: door_fl
# (the front leaf, hinged at the front of the doorway) and door_fl2 (the rear leaf, hinged at its
# back). Both fold inwards: door_fl turns by -door_open_deg (positive, about +y in the file),
# door_fl2 by +door_open_deg; the .json's door_open_deg is negative (-85) to say so.
import sys, os, importlib, math
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hwm
import carkit
importlib.reload(hwm)
importlib.reload(carkit)
import bpy
from mathutils import Vector
from carkit import Buf, srgb

ARGS = globals().get("ARGS", {})
QUICK = bool(ARGS.get("quick", 0))
VIEWS = set(str(ARGS.get("views", "")).split(",")) - {""}
PI = math.pi

# ---------------------------------------------------------------- dimensions
XF, XR = 4.50, -4.50          # front and back of the shell
HW = 1.20                     # half the width
CR = 0.14                     # plan radius of the corners
ZB = 0.32                     # bottom of the skirt
ROOF = 2.95
FLOOR = 0.62                  # saloon floor
CEIL = 2.62
LIN = 0.06                    # wall thickness (outer skin to lining)
R_W = 0.46                    # wheel radius
TYRE_W = 0.28
TRACK = 1.02                  # wheel centre from the centre line
AX_F, AX_R = 2.55, -2.25
R_A, ZC_A = 0.56, 0.48        # wheel arches: radius and centre height
DOOR = (3.20, 4.26)           # the doorway, nearside front
WAIST, WTOP = 1.42, 2.42      # side windows
SCREEN = 1.05                 # bottom of the windscreen
REG = "P412 NVT"
NAME = "Arrayva"

# window bays: nearside up to the doorway, offside up to the cab's window
def bays(x0, x1, n, pillar=0.10):
    w = (x1 - x0 - pillar * (n - 1)) / n
    return [(x0 + i * (w + pillar), x0 + i * (w + pillar) + w) for i in range(n)]

HOLES = []       # (face, a0, a1, z0, z1, kind)
for a, b in bays(-4.20, DOOR[0] - 0.12, 6):
    HOLES.append(("L", a, b, WAIST, WTOP, "glass"))
HOLES.append(("L", DOOR[0], DOOR[1], ZB, WTOP, "door"))
for a, b in bays(-4.20, 3.10, 6):
    HOLES.append(("R", a, b, WAIST, WTOP, "glass"))
HOLES.append(("R", 3.20, DOOR[1], 1.25, WTOP, "glass"))         # the cab's deeper window
HOLES.append(("F", -0.96, -0.035, SCREEN, WTOP, "glass"))       # the split windscreen
HOLES.append(("F", 0.035, 0.96, SCREEN, WTOP, "glass"))
HOLES.append(("F", -0.78, 0.78, 2.50, 2.78, "dest"))            # destination blind
HOLES.append(("B", -0.85, 0.85, 1.85, WTOP, "glass"))           # rear window

Z_OUT = [ZB, 0.52, 0.80, SCREEN, 1.25, WAIST, 1.85, WTOP, 2.50, 2.78, 2.84]
CANT = [(2.90, 0.03, 0.015), (2.935, 0.07, 0.035), (ROOF, 0.12, 0.06)]       # (z, inset across, inset along)
Z_LIN = [FLOOR, 0.80, SCREEN, 1.25, WAIST, 1.85, WTOP, 2.50, CEIL]

ARCHES = (AX_F, AX_R)


def arch_z(x):
    """Height of the arch's edge over x, or None outside both arches."""
    for xa in ARCHES:
        d = x - xa
        if abs(d) <= R_A + 1e-6:
            return ZC_A + math.sqrt(max(R_A * R_A - d * d, 0.0))
    return None


def stations():
    xs = set()
    for f, a, b, *_ in HOLES:
        if f in "LR":
            xs.update((round(a, 4), round(b, 4)))
    for xa in ARCHES:
        for i in range(9):
            xs.add(round(xa - R_A * math.cos(i / 8 * PI), 4))
    return sorted(xs)


XS = stations()
YF = [-0.96, -0.78, -0.035, 0.035, 0.78, 0.96]
YB = [0.85, -0.85]


def spread(vals, lo, hi):
    """Stations clamped into (lo, hi), kept in order and apart."""
    n = len(vals)
    out = []
    for i, v in enumerate(vals):
        out.append(min(max(v, lo + 1e-3 * (i + 1)), hi - 1e-3 * (n - i)))
    return out


def ring(z, dy=0.0, dx=0.0):
    """The plan outline at height z, inset by (dx along, dy across): [(point, face, param, normal)]
    anticlockwise seen from above, starting at the offside rear corner. Faces: R, F, L, B, C."""
    xf, xr, hw = XF - dx, XR + dx, HW - dy
    out = []

    def corner(cx, cy, a0):
        for k in (1, 2, 3):
            a = math.radians(a0 + 22.5 * k)
            n = Vector((math.cos(a), math.sin(a), 0))
            out.append((Vector((cx + CR * n.x, cy + CR * n.y, z)), "C", 0.0, n))
    out.append((Vector((xr + CR, -hw, z)), "R", xr + CR, Vector((0, -1, 0))))
    for x in spread([x for x in XS if XR + CR < x < XF - CR], xr + CR, xf - CR):
        out.append((Vector((x, -hw, z)), "R", x, Vector((0, -1, 0))))
    out.append((Vector((xf - CR, -hw, z)), "R", xf - CR, Vector((0, -1, 0))))
    corner(xf - CR, -hw + CR, -90)
    out.append((Vector((xf, -hw + CR, z)), "F", -hw + CR, Vector((1, 0, 0))))
    for y in spread(YF, -hw + CR, hw - CR):
        out.append((Vector((xf, y, z)), "F", y, Vector((1, 0, 0))))
    out.append((Vector((xf, hw - CR, z)), "F", hw - CR, Vector((1, 0, 0))))
    corner(xf - CR, hw - CR, 0)
    out.append((Vector((xf - CR, hw, z)), "L", xf - CR, Vector((0, 1, 0))))
    for x in spread([x for x in XS if XR + CR < x < XF - CR], xr + CR, xf - CR)[::-1]:
        out.append((Vector((x, hw, z)), "L", x, Vector((0, 1, 0))))
    out.append((Vector((xr + CR, hw, z)), "L", xr + CR, Vector((0, 1, 0))))
    corner(xr + CR, hw - CR, 90)
    out.append((Vector((xr, hw - CR, z)), "B", hw - CR, Vector((-1, 0, 0))))
    for y in spread(YB[::-1], -hw + CR, hw - CR)[::-1]:
        out.append((Vector((xr, y, z)), "B", y, Vector((-1, 0, 0))))
    out.append((Vector((xr, -hw + CR, z)), "B", -hw + CR, Vector((-1, 0, 0))))
    corner(xr + CR, -hw + CR, 180)
    return out


def at(face, a, z, d=0.0):
    """A point on face `face` at parameter a (x on the sides, y on the ends), inset by d."""
    if face == "L":
        return Vector((a, HW - d, z))
    if face == "R":
        return Vector((a, -HW + d, z))
    if face == "F":
        return Vector((XF - d, a, z))
    return Vector((XR + d, a, z))


NORMAL = {"L": Vector((0, 1, 0)), "R": Vector((0, -1, 0)), "F": Vector((1, 0, 0)), "B": Vector((-1, 0, 0))}


def hole_at(face, a, b, z0, z1, lining=False):
    lo, hi = min(a, b), max(a, b)
    for f, h0, h1, hz0, hz1, kind in HOLES:
        if f == face and lo >= h0 - 1e-4 and hi <= h1 + 1e-4 and z0 >= hz0 - 1e-4 and z1 <= hz1 + 1e-4:
            if lining and kind == "dest":
                return None
            return kind
    return None


def build():
    scene = hwm.reset()
    k = carkit.CarKit(scene)
    k.sun_z = float(ARGS.get("sun", 45))
    name = "car_bus"
    GLYPHS = carkit.GLYPHS
    # a plain bold sans of our own for the fleet name: the lower case it needs
    GLYPHS.update({
        "a": [[(0.5, 4), (3.0, 4), (3.7, 3.3), (3.7, 0)], [(3.7, 2.3), (1.0, 2.3), (0.3, 1.6), (0.3, 0.7), (1.0, 0), (3.7, 0)]],
        "r": [[(0.7, 0), (0.7, 4)], [(0.7, 2.6), (2.0, 4), (3.5, 4)]],
        "y": [[(0.3, 4), (2.0, 0.4)], [(3.7, 4), (1.5, -1.6)]],
        "v": [[(0.3, 4), (2.0, 0), (3.7, 4)]],
    })

    # ---------------------------------------------------------------- materials (linear colours)
    green = srgb(0x2a8a5a)
    green_d = srgb(0x1c5a3c)
    cream = srgb(0xeee4c6)
    roofc = srgb(0xf2efe6)
    m_green = k.mat_body("livery_green", green, dirt=0.35, dirt_z=(0.3, 0.9))
    m_skirt = k.mat_body("livery_skirt", green_d, dirt=0.5, dirt_z=(0.3, 0.6))
    m_cream = k.mat_body("livery_cream", cream, dirt=0.0)
    m_roof = k.mat_body("livery_roof", roofc, dirt=0.0, mottle=0.05)
    m_black = k.mat_paint("black", (0.016, 0.016, 0.018), rough=0.5, mottle=0.06)
    glass = k.mat_grad("glass", (0.010, 0.014, 0.018), (0.07, 0.095, 0.12), WAIST, WTOP + 0.2, rough=0.1, noise=0.2)
    k.see["glass"] = (0.55, 1.7)
    glass_in = k.mat("glass_in", (0.30, 0.38, 0.46), rough=0.3)
    rubber = k.mat("rubber", (0.011, 0.011, 0.012), rough=0.8)
    panel = k.mat_paint("panel", (0.20, 0.22, 0.20), rough=0.6, mottle=0.05)
    lining = k.mat_paint("lining", (0.55, 0.52, 0.44), rough=0.7, mottle=0.04)
    floor = k.mat_paint("floor", (0.07, 0.08, 0.085), rough=0.9, mottle=0.2, mottle_scale=90)
    step_m = k.mat_grad("step", (0.06, 0.065, 0.07), (0.55, 0.45, 0.05), 0.0, 1.0, rough=0.8)
    trim = k.mat_paint("trim", (0.05, 0.052, 0.058), rough=0.8, mottle=0.08)
    moquette = k.mat_cloth("moquette", (0.05, 0.06, 0.15), weave=0.2, period=0.012, fleck=(0.40, 0.14, 0.03), fleck_amt=0.45,
                           check=(0.30, 0.10, 0.02), check_period=0.06, check_amt=0.3, wear=0.15)
    seat_frame = k.mat("seat_frame", (0.12, 0.12, 0.13), rough=0.5)
    pole = k.mat("pole", (0.80, 0.55, 0.04), rough=0.35)
    tube_light = k.glow(k.mat("tube_light", (0.85, 0.86, 0.82), rough=0.3), 0.6)
    liner = k.mat("liner", (0.008, 0.008, 0.009), rough=0.95)
    tyre = k.mat_paint("tyre", (0.014, 0.014, 0.015), rough=0.85, mottle=0.15, mottle_scale=90)
    try:
        steel = k.mat("steel", (0.30, 0.31, 0.33), rough=0.45, surf="plastic")
    except TypeError:
        steel = k.mat("steel", (0.30, 0.31, 0.33), rough=0.45)
    lens = k.glow(k.mat_grad("lens", (0.60, 0.62, 0.64), (0.85, 0.87, 0.9), 0.6, 0.8, rough=0.15, bands=(0.011, 0.2, "Y")), 0.2)
    red_l = k.mat_grad("red_lens", (0.40, 0.012, 0.01), (0.62, 0.02, 0.015), 0.5, 1.1, rough=0.2, bands=(0.009, 0.25, "Z"))
    amber_l = k.mat_grad("amber_lens", (0.75, 0.24, 0.02), (0.90, 0.32, 0.03), 0.5, 1.1, rough=0.2, bands=(0.009, 0.25, "Z"))
    grille = k.mat_grad("grille", (0.02, 0.02, 0.022), (0.03, 0.03, 0.033), 0.5, 0.9, rough=0.7, bands=(0.02, 0.6, "Z"))
    plate_m = k.mat("plate", (0.8, 0.8, 0.8), rough=0.4)
    blind = k.mat("blind", (0.01, 0.01, 0.012), rough=0.3)
    dial = k.mat("dial", (0.4, 0.4, 0.38))
    for m in (panel, lining, floor, trim, moquette, seat_frame, pole, step_m):
        k.glow(m, 0.3)

    def livery(face, z0, z1, x):
        zm = (z0 + z1) / 2
        if (face == "F" or (face == "C" and x > 0)) and zm > SCREEN:
            return m_black
        if face == "B" and 1.85 < zm < WTOP:
            return m_black
        if zm < 0.52:
            return m_skirt
        if zm < 1.25:
            return m_green
        return m_cream

    # ---------------------------------------------------------------- the shell and its lining
    k.set_part("body")

    def shell(rings, inward, matf, name_, lining_=False):
        """Quads between consecutive rings, skipping holes; flat runs along one face merged."""
        buf = Buf()
        mats = []

        def mi(m):
            if m not in mats:
                mats.append(m)
            return mats.index(m)

        def quad(pts, want, m):
            buf.face_facing([buf.vert(p) for p in pts], want, mi(m))
        for i in range(len(rings) - 1):
            lo, hi = rings[i], rings[i + 1]
            z0, z1 = lo[0][0].z, hi[0][0].z
            n = len(lo)
            run = None          # (first point, last point, face, material)

            def flush():
                if run is not None:
                    a, e, face, m = run
                    nm = NORMAL[face] * (-1 if inward else 1)
                    quad([lo[a][0], lo[e][0], hi[e][0], hi[a][0]], nm, m)
            for j in range(n):
                j2 = (j + 1) % n
                fa, fb = lo[j][1], lo[j2][1]
                face = fa if fa == fb and fa != "C" else "C"
                xm = (lo[j][0].x + lo[j2][0].x) / 2
                if face != "C" and hole_at(face, lo[j][2], lo[j2][2], z0, z1, lining_):
                    flush()
                    run = None
                    continue
                m = matf(face, z0, z1, xm)
                out = (lo[j][3] + lo[j2][3]).normalized() * (-1 if inward else 1)
                if face == "C":
                    flush()
                    run = None
                    quad([lo[j][0], lo[j2][0], hi[j2][0], hi[j][0]], out, m)
                    continue
                # arches cut the lower bands of the sides
                za, zb = arch_z(lo[j][0].x), arch_z(lo[j2][0].x)
                if face in "LR" and not lining_ and z0 < SCREEN - 1e-4 and za is not None and zb is not None:
                    flush()
                    run = None
                    # what of the band lies above the arch's edge: its edge between the two
                    # stations, clamped to the band, with a corner wherever it crosses the band's
                    # bottom or top; closed along the top
                    xa_, xb_, y_ = lo[j][0].x, lo[j2][0].x, lo[j][0].y

                    def cross(level):
                        fa_, fb_ = arch_z(xa_) - level, arch_z(xb_) - level
                        if fa_ * fb_ >= 0:
                            return None
                        p0, p1 = xa_, xb_
                        for _ in range(30):
                            mid = (p0 + p1) / 2
                            if (arch_z(mid) - level) * fa_ > 0:
                                p0 = mid
                            else:
                                p1 = mid
                        return (p0 + p1) / 2
                    xs_ = [xa_, xb_] + [c for c in (cross(z0), cross(z1)) if c is not None]
                    xs_.sort(key=lambda x: (x - xa_) * (1 if xb_ > xa_ else -1))
                    bottom = [Vector((x, y_, min(max(arch_z(x), z0), z1))) for x in xs_]
                    poly = [p for p in bottom if p.z < z1 - 1e-4]
                    if poly:
                        # (the band's top over the stations, and over a crossing of it)
                        poly = [bottom[0] if bottom[0].z < z1 - 1e-4 else hi[j][0]] + [p for p in bottom[1:-1]] + [bottom[-1] if bottom[-1].z < z1 - 1e-4 else hi[j2][0]]
                        poly += [hi[j2][0], hi[j][0]]
                        clean = []
                        for p in poly:
                            if not clean or (p - clean[-1]).length > 1e-4:
                                clean.append(p)
                        if len(clean) > 1 and (clean[0] - clean[-1]).length < 1e-4:
                            clean.pop()
                        if len(clean) >= 3:
                            quad(clean, out, m)
                    continue
                if run is not None and run[2] == face and run[3] is m and run[1] == j:
                    run = (run[0], j2, face, m)
                else:
                    flush()
                    run = (j, j2, face, m)
            flush()
        k.emit(name_, buf, mats, "body", 1, smooth=True, sharp=40)

    outer = [ring(z) for z in Z_OUT] + [ring(z, dy, dx) for z, dy, dx in CANT]
    k.dens = 1.0
    shell(outer, False, livery, "shell")
    # the roof
    top = outer[-1]
    buf = Buf()
    buf.face_facing([buf.vert(p[0]) for p in top], Vector((0, 0, 1)), 0)
    k.emit("roof", buf, m_roof, "body", 1, smooth=False)
    # the lining
    k.dens = 0.5
    inner = [ring(z, LIN, LIN) for z in Z_LIN]
    shell(inner, True, lambda f, z0, z1, x: panel if (z0 + z1) / 2 < WAIST else lining, "lining", lining_=True)

    # reveals, glass, the blind
    for f, a0, a1, z0, z1, kind in HOLES:
        n = NORMAL[f]
        depth = 0.035 if kind == "dest" else LIN
        corners = [(a0, z0), (a1, z0), (a1, z1), (a0, z1)]
        cen = (at(f, (a0 + a1) / 2, (z0 + z1) / 2, 0) + at(f, (a0 + a1) / 2, (z0 + z1) / 2, depth)) / 2
        buf = Buf()
        for e in range(4):
            if kind == "door" and e == 0:
                continue            # the doorway's sill is the step
            p, q = corners[e], corners[(e + 1) % 4]
            v = [buf.vert(at(f, p[0], p[1], 0)), buf.vert(at(f, q[0], q[1], 0)), buf.vert(at(f, q[0], q[1], depth)), buf.vert(at(f, p[0], p[1], depth))]
            mid = (buf.v[v[0]] + buf.v[v[1]]) / 2
            buf.face_facing(v, cen - mid, 0)
        k.dens = 0.4
        k.emit("reveal", buf, rubber if kind != "door" else trim, "body", 1, smooth=False)
        if kind == "glass":
            k.dens = 0.8
            for nm_, mat, d, want in (("glass", glass, 0.025, n), ("glass_in", glass_in, 0.029, -n)):
                b2 = Buf()
                b2.face_facing([b2.vert(at(f, c[0], c[1], d)) for c in corners], want, 0)
                k.emit(nm_, b2, mat, "body", 1, smooth=False, dens=0.8 if mat is glass else 0.3)
        elif kind == "dest":
            b2 = Buf()
            b2.face_facing([b2.vert(at(f, c[0], c[1], depth)) for c in corners], n, 0)
            k.emit("blind", b2, blind, "body", 1, smooth=False, dens=1.5)
            img = carkit.text_image("12", 420, 72, (1.0, 0.62, 0.08), (0.01, 0.01, 0.012), char_h=0.8, stroke=0.16, alpha_bg=1.0)
            k.decal(img, (XF - depth, a0, z0), (0, a1 - a0, 0), (0, 0, z1 - z0), tol=0.01)
    k.dens = 1.0

    # underside, with room for the wheels
    buf = Buf()
    xs_u = [XR + 0.05]
    for xa in sorted(ARCHES):
        xs_u += [xa - R_A, xa + R_A]
    xs_u.append(XF - 0.05)
    for i in range(len(xs_u) - 1):
        x0, x1 = xs_u[i], xs_u[i + 1]
        yy = HW - 0.40 if i in (1, 3) else HW - 0.01
        buf.face_facing([buf.vert((x0, -yy, ZB + 0.005)), buf.vert((x1, -yy, ZB + 0.005)), buf.vert((x1, yy, ZB + 0.005)), buf.vert((x0, yy, ZB + 0.005))], Vector((0, 0, -1)), 0)
    k.emit("under", buf, liner, "body", 1, smooth=False, dens=0.15)
    # arch liners: over the wheel and its inner wall (mirrored to both sides)
    for xa in ARCHES:
        buf = Buf()
        xs = [xa - R_A * math.cos(i / 8 * PI) for i in range(9)]
        pts = [(xa - R_A, ZB)] + [(x, arch_z(x)) for x in xs] + [(xa + R_A, ZB)]
        for i in range(len(pts) - 1):
            (xa0, za0), (xb0, zb0) = pts[i], pts[i + 1]
            v = [buf.vert((xa0, HW - 0.005, za0)), buf.vert((xb0, HW - 0.005, zb0)), buf.vert((xb0, HW - 0.44, zb0)), buf.vert((xa0, HW - 0.44, za0))]
            mid = Vector(((xa0 + xb0) / 2, HW, (za0 + zb0) / 2))
            buf.face_facing(v, Vector((xa, HW, ZC_A)) - mid, 0)
        wall = [buf.vert((x, HW - 0.44, z)) for x, z in pts]
        buf.face_facing(wall, Vector((0, 1, 0)), 0)
        k.emit("arch", buf, liner, "body", 0, smooth=False, dens=0.2)

    # ---------------------------------------------------------------- saloon
    k.dens = 0.35
    W_IN = HW - LIN

    def rect(nm_, x0, x1, y0, y1, z, mat, up=True, dens=0.35):
        b = Buf()
        b.face_facing([b.vert((x0, y0, z)), b.vert((x1, y0, z)), b.vert((x1, y1, z)), b.vert((x0, y1, z))], Vector((0, 0, 1 if up else -1)), 0)
        k.emit(nm_, b, mat, "body", 1, smooth=False, dens=dens)

    def wallq(nm_, p0, p1, z0, z1, want, mat, dens=0.3):
        b = Buf()
        b.face_facing([b.vert((p0[0], p0[1], z0)), b.vert((p1[0], p1[1], z0)), b.vert((p1[0], p1[1], z1)), b.vert((p0[0], p0[1], z1))], Vector(want), 0)
        k.emit(nm_, b, mat, "body", 1, smooth=False, dens=dens)
    d0, d1 = DOOR
    well = HW - 0.36
    rect("floor", XR + LIN, d0, -W_IN, W_IN, FLOOR, floor)
    rect("floor", d0, XF - LIN, -W_IN, well, FLOOR, floor)
    rect("floor", d1, XF - LIN, well, W_IN, FLOOR, floor)
    rect("ceiling", XR + LIN, XF - LIN, -W_IN, W_IN, CEIL, lining, up=False, dens=0.25)
    # the entrance steps: kerb, middle step, floor
    rect("step", d0, d1, HW - 0.20, HW - 0.01, ZB + 0.02, step_m, dens=0.5)
    rect("step", d0, d1, well, HW - 0.20, 0.48, step_m, dens=0.5)
    wallq("riser", (d0, HW - 0.20), (d1, HW - 0.20), ZB + 0.02, 0.48, (0, 1, 0), trim)
    wallq("riser", (d0, well), (d1, well), 0.48, FLOOR, (0, 1, 0), trim)
    for x, sgn in ((d0, 1), (d1, -1)):
        wallq("well", (x, well), (x, HW - 0.01), ZB + 0.02, FLOOR, (sgn, 0, 0), trim)
    # strip lights and hand rails
    for s in (1, -1):
        k.box("striplight", (7.4, 0.12, 0.02), (-0.4, s * 0.62, CEIL - 0.012), tube_light)
        k.tube("rail", [(-3.9, s * 0.45, CEIL - 0.08), (3.0, s * 0.45, CEIL - 0.08)], 0.016, pole, segs=6)
    # seats: doubles down both sides, a bench across the back
    k.dens = 0.45

    def seat(x, y, w=0.90):
        k.box("cushion", (0.44, w, 0.10), (x, y, 1.0), moquette)
        k.rbox("seatback", (0.08, w, 0.60), (x - 0.25, y, 1.34), moquette, rot=(0, -0.14, 0), r=0.03, seg=1)
        k.box("pedestal", (0.06, 0.06, 0.32), (x, y - math.copysign(0.36, y), 0.79), seat_frame)
    ys = W_IN - 0.02 - 0.45
    near_rows = [1.80 - 0.78 * i for i in range(7)]
    off_rows = [2.70 - 0.78 * i for i in range(8)]
    for x in near_rows:
        seat(x, ys)
    for x in off_rows:
        seat(x, -ys)
    k.box("bench", (0.46, 2 * W_IN - 0.04, 0.12), (-3.80, 0, 1.12), moquette)
    k.box("bench_base", (0.46, 2 * W_IN - 0.04, 0.44), (-3.80, 0, 0.84), trim)
    k.rbox("bench_back", (0.09, 2 * W_IN - 0.04, 0.58), (-4.10, 0, 1.46), moquette, rot=(0, -0.12, 0), r=0.03, seg=1)
    for i, x in enumerate(near_rows):
        if i % 2 == 0:
            k.tube("pole", [(x - 0.30, 0.20, FLOOR), (x - 0.30, 0.20, CEIL)], 0.018, pole, segs=6)
    for i, x in enumerate(off_rows):
        if i % 2 == 1:
            k.tube("pole", [(x - 0.30, -0.20, FLOOR), (x - 0.30, -0.20, CEIL)], 0.018, pole, segs=6)
    # the wheel boxes inside, over the arches (what is under the floor is hidden by it)
    for xa in ARCHES:
        buf = Buf()
        xs = [xa - R_A * math.cos(i / 8 * PI) for i in range(9)]
        pts = [(x, arch_z(x) + 0.02) for x in xs]
        for i in range(len(pts) - 1):
            (xa0, za0), (xb0, zb0) = pts[i], pts[i + 1]
            v = [buf.vert((xa0, W_IN, za0)), buf.vert((xb0, W_IN, zb0)), buf.vert((xb0, HW - 0.46, zb0)), buf.vert((xa0, HW - 0.46, za0))]
            mid = Vector(((xa0 + xb0) / 2, HW, (za0 + zb0) / 2))
            buf.face_facing(v, mid - Vector((xa, HW, ZC_A)), 0)
        buf.face_facing([buf.vert((x, HW - 0.46, z)) for x, z in [(xa - R_A, FLOOR)] + pts + [(xa + R_A, FLOOR)]], Vector((0, -1, 0)), 0)
        k.emit("hump", buf, trim, "body", 0, smooth=False, dens=0.3)
    k.tube("pole", [(d0 - 0.06, well + 0.02, FLOOR), (d0 - 0.06, well + 0.02, CEIL)], 0.018, pole, segs=6)

    # ---------------------------------------------------------------- the driver's cab (offside front)
    k.dens = 0.5
    k.box("cab_floor", (1.22, 0.92, 0.14), (3.80, -0.67, FLOOR + 0.07), trim)
    k.box("dash", (0.24, 2 * W_IN - 0.02, 0.48), (XF - LIN - 0.13, 0, 0.87), trim)
    k.rbox("binnacle", (0.22, 0.52, 0.12), (4.17, -0.64, 1.16), trim, r=0.03, seg=1)
    for dy in (-0.10, 0.10):
        k.cyl("dial", 0.05, 0.006, (4.06, -0.64 + dy, 1.17), dial, rot=(0, PI / 2 - 0.5, 0), segs=10)
    hip = Vector((3.60, -0.64, 1.23))
    wc = hip + Vector((0.47, 0, 0.28))
    tilt = -0.62
    k.lathe("wheel_rim", [(0.21 + 0.018 * math.cos(a), 0.018 * math.sin(a)) for a in [i / 5 * 2 * PI for i in range(5)]], wc, trim, rot=(0, tilt, 0), segs=14, closed=True)
    k.tube("column", [wc + Vector((0.28, 0, -0.42)), wc], 0.03, trim, segs=6)
    k.box("seat_cushion", (0.48, 0.50, 0.12), (hip.x, hip.y, hip.z - 0.10), moquette)
    k.rbox("seat_back", (0.10, 0.50, 0.64), (hip.x - 0.28, hip.y, hip.z + 0.26), moquette, rot=(0, -0.18, 0), r=0.04, seg=1)
    k.box("seat_post", (0.12, 0.12, 0.30), (hip.x, hip.y, 0.92), seat_frame)
    k.box("screen", (0.95, 0.04, 0.80), (3.72, -0.19, 1.15), trim)
    k.rbox("ticket_machine", (0.22, 0.20, 0.22), (3.98, -0.06, 1.33), seat_frame, r=0.02, seg=1)
    k.box("cash_tray", (0.30, 0.22, 0.05), (4.10, -0.08, 1.12), seat_frame)

    # ---------------------------------------------------------------- the ends
    k.dens = 0.8
    # front: bumper, lamps, grille, plate, wipers, mirrors
    k.rbox("bumper_f", (0.10, 2 * HW - 0.04, 0.22), (XF + 0.03, 0, 0.42), m_black, r=0.03, seg=1)
    k.rbox("bumper_r", (0.10, 2 * HW - 0.04, 0.22), (XR - 0.03, 0, 0.42), m_black, r=0.03, seg=1)
    for s in (1, -1):
        k.rbox("headlamp", (0.04, 0.32, 0.15), (XF + 0.012, s * 0.80, 0.70), lens, r=0.012, seg=1)
        k.rbox("indicator", (0.04, 0.11, 0.15), (XF + 0.012, s * 1.06, 0.70), amber_l, r=0.012, seg=1)
        k.rbox("tail", (0.04, 0.15, 0.34), (XR - 0.012, s * 1.02, 0.80), red_l, r=0.012, seg=1)
        k.rbox("tail_ind", (0.04, 0.15, 0.13), (XR - 0.012, s * 1.02, 1.06), amber_l, r=0.012, seg=1)
        k.rbox("wiper", (0.012, 0.72, 0.022), (XF + 0.012, s * 0.48, 1.22), m_black, rot=(s * 0.55, 0, 0), r=0.0)
        # mirrors on arms off the front corners
        k.tube("mirror_arm", [(XF - 0.05, s * (HW - 0.04), 2.40), (XF + 0.30, s * (HW + 0.10), 2.32), (XF + 0.30, s * (HW + 0.10), 2.05)], 0.018, m_black, segs=6)
        k.rbox("mirror", (0.06, 0.22, 0.36), (XF + 0.31, s * (HW + 0.11), 1.88), m_black, r=0.025, seg=1)
    k.rbox("grille", (0.03, 0.86, 0.17), (XF + 0.008, 0, 0.70), grille, r=0.01, seg=1)
    k.rbox("engine_grille", (0.03, 1.30, 0.30), (XR - 0.008, 0, 0.74), grille, r=0.01, seg=1)
    k.box("plate_f", (0.012, 0.52, 0.11), (XF + 0.084, 0, 0.42), plate_m)
    k.box("plate_r", (0.012, 0.52, 0.11), (XR - 0.084, 0, 0.42), plate_m)
    pf = carkit.text_image(REG, 520, 110, (0.02, 0.02, 0.02), (0.86, 0.86, 0.84), char_h=0.68)
    pr = carkit.text_image(REG, 520, 110, (0.02, 0.02, 0.02), (0.90, 0.72, 0.06), char_h=0.68)
    k.decal(pf, (XF + 0.09, -0.26, 0.365), (0, 0.52, 0), (0, 0, 0.11), tol=0.01)
    k.decal(pr, (XR - 0.09, 0.26, 0.365), (0, -0.52, 0), (0, 0, 0.11), tol=0.01)
    k.tube("exhaust", [(XR + 0.25, -0.75, ZB - 0.02), (XR - 0.10, -0.75, ZB - 0.02)], 0.045, rubber, segs=8)
    # roof: two hatches and the blind's box behind the destination
    k.dens = 0.4
    for x in (1.2, -2.0):
        k.rbox("hatch", (0.70, 0.70, 0.06), (x, 0, ROOF + 0.02), m_roof, r=0.02, seg=1)

    # ---------------------------------------------------------------- lettering
    k.dens = 1.0
    nm_img = carkit.text_image(NAME, 760, 120, (cream[0], cream[1], cream[2]), (0, 0, 0), char_h=0.62, stroke=0.21, alpha_bg=0.0)
    k.decal(nm_img, (1.55, HW, 0.72), (-2.5, 0, 0), (0, 0, 0.40), tol=0.012)
    k.decal(nm_img, (-0.95, -HW, 0.72), (2.5, 0, 0), (0, 0, 0.40), tol=0.012)
    k.decal(nm_img, (XR, 0.75, 0.94), (0, -1.5, 0), (0, 0, 0.24), tol=0.012)
    rt = carkit.text_image("12", 120, 80, (1.0, 0.62, 0.08), (0.01, 0.01, 0.012), char_h=0.78, stroke=0.16)
    k.box("route_box", (0.02, 0.30, 0.20), (XR - 0.01, 0, 2.62), blind)
    k.decal(rt, (XR - 0.021, 0.15, 2.52), (0, -0.30, 0), (0, 0, 0.20), tol=0.01)

    # ---------------------------------------------------------------- the entrance's folding leaves
    k.dens = 0.8
    yo, yi = HW - 0.018, HW - 0.055
    yg = (yo + yi) / 2
    for part, hinge, sgn in (("door_fl", d1 - 0.015, -1), ("door_fl2", d0 + 0.015, 1)):
        k.set_part(part, (hinge, yg, 0))
        x0, x1 = sorted((hinge, hinge + sgn * ((d1 - d0) / 2 - 0.02)))
        xb = [x0, x0 + 0.05, x1 - 0.05, x1]
        zb = [ZB + 0.04, FLOOR, SCREEN, 1.15, WTOP - 0.10, WTOP - 0.02]
        panes = [(FLOOR, SCREEN), (1.15, WTOP - 0.10)]
        frame = Buf()
        for (y, want) in ((yo, Vector((0, 1, 0))), (yi, Vector((0, -1, 0)))):
            for i in range(3):
                for j in range(5):
                    if i == 1 and (zb[j], zb[j + 1]) in panes:
                        continue
                    frame.face_facing([frame.vert((xb[i], y, zb[j])), frame.vert((xb[i + 1], y, zb[j])), frame.vert((xb[i + 1], y, zb[j + 1])), frame.vert((xb[i], y, zb[j + 1]))], want, 1 if j == 0 else 0)
        # edges of the leaf and of its panes
        for (p0, p1, want) in (((x0, zb[0]), (x1, zb[0]), (0, 0, -1)), ((x0, zb[-1]), (x1, zb[-1]), (0, 0, 1))):
            frame.face_facing([frame.vert((p0[0], yo, p0[1])), frame.vert((p1[0], yo, p1[1])), frame.vert((p1[0], yi, p1[1])), frame.vert((p0[0], yi, p0[1]))], Vector(want), 0)
        for x, want in ((x0, -1), (x1, 1)):
            frame.face_facing([frame.vert((x, yo, zb[0])), frame.vert((x, yo, zb[-1])), frame.vert((x, yi, zb[-1])), frame.vert((x, yi, zb[0]))], Vector((want, 0, 0)), 0)
        for (pz0, pz1) in panes:
            a, b = xb[1], xb[2]
            for (q0, q1, cen) in (((a, pz0), (b, pz0), (0, 0, 1)), ((a, pz1), (b, pz1), (0, 0, -1)), ((a, pz0), (a, pz1), (1, 0, 0)), ((b, pz0), (b, pz1), (-1, 0, 0))):
                frame.face_facing([frame.vert((q0[0], yo, q0[1])), frame.vert((q1[0], yo, q1[1])), frame.vert((q1[0], yi, q1[1])), frame.vert((q0[0], yi, q0[1]))], Vector(cen), 0)
            for nm_, mat, y, want in (("leaf_glass", glass, yg + 0.002, Vector((0, 1, 0))), ("leaf_glass_in", glass_in, yg - 0.002, Vector((0, -1, 0)))):
                b2 = Buf()
                b2.face_facing([b2.vert((a, y, pz0)), b2.vert((b, y, pz0)), b2.vert((b, y, pz1)), b2.vert((a, y, pz1))], want, 0)
                k.emit(nm_, b2, mat, part, 1, smooth=False)
        k.emit("leaf", frame, [m_black, m_green], part, 1, smooth=False)
        k.tube("leaf_rail", [(xb[1] + 0.02, yi - 0.03, 1.0), (xb[2] - 0.02, yi - 0.03, 1.0)], 0.014, pole, segs=6)

    # ---------------------------------------------------------------- wheels
    img = carkit.wheel_image("steel")
    rr = R_W * 0.58
    hw = TYRE_W / 2
    for part, xa, s in (("wheel_fl", AX_F, 1), ("wheel_fr", AX_F, -1), ("wheel_rl", AX_R, 1), ("wheel_rr", AX_R, -1)):
        c = Vector((xa, s * TRACK, R_W))
        k.set_part(part, c)
        k.dens = 0.6
        prof = [(rr, -hw * 0.8), (R_W - 0.03, -hw), (R_W, -hw * 0.6), (R_W, hw * 0.6), (R_W - 0.03, hw), (rr, hw * 0.8)]
        k.lathe_y("tyre", prof, c, s, tyre, segs=16)
        k.dens = 1.4
        k.lathe_y("rim", [(rr, hw * 0.8), (rr - 0.02, hw * 0.72), (rr * 0.3, hw * 0.70), (0, hw * 0.74)], c, s, steel, segs=12)
        k.dens = 0.3
        k.lathe_y("rim_back", [(0, -hw * 0.5), (rr, -hw * 0.8)], c, s, liner, segs=10)
        d = rr - 0.014
        fy = s * (TRACK + hw * 0.72)
        if s > 0:
            k.decal(img, (xa + d, fy, R_W - d), (-2 * d, 0, 0), (0, 0, 2 * d), tol=0.05, rigid=c)
        else:
            k.decal(img, (xa - d, fy, R_W - d), (2 * d, 0, 0), (0, 0, 2 * d), tol=0.05, rigid=c)
    k.set_part("body")
    k.dens = 0.25
    for xa in ARCHES:
        k.tube("axle", [(xa, -TRACK + hw, R_W), (xa, TRACK - hw, R_W)], 0.05, liner, segs=5)
    k.dens = 1.0

    # ---------------------------------------------------------------- notes, previews, bake
    k.marks["headlamps"] = [Vector((XF + 0.03, 0.80, 0.70)), Vector((XF + 0.03, -0.80, 0.70))]
    k.marks["taillamps"] = [Vector((XR - 0.03, 1.02, 0.80)), Vector((XR - 0.03, -1.02, 0.80))]
    k.marks["exhaust"] = [Vector((XR - 0.12, -0.75, ZB - 0.02))]
    k.marks["driver_seat"] = [hip]
    k.marks["passenger_seat"] = [Vector((near_rows[0] - 0.05, ys + 0.2, 1.10))]
    k.marks["door"] = [Vector(((d0 + d1) / 2, HW + 0.45, 0.0))]
    k.info.update(kind="bus", wheel_radius=R_W, tyre_width=TYRE_W, half_track=TRACK, axle_front=AX_F, axle_rear=AX_R, door_open_deg=-85, tinted=False,
                  operator=NAME, route="12")
    k.info["size"] = {"length": round(XF - XR + 0.16, 3), "width": round(2 * HW, 3), "height": ROOF, "front": XF + 0.08, "rear": XR - 0.08}

    T = (0, 0, 1.3)
    opened = {"door_fl": 85, "door_fl2": -85}
    ALL = (
        ("near", (9.5, 11.0, 2.6), T, 35),
        ("off", (9.5, -11.0, 2.6), T, 35),
        ("rear", (-11.0, 7.5, 2.8), T, 35),
        ("side", (0.0, 17.0, 1.6), T, 35),
        ("front", (15.0, 0.0, 1.7), (0, 0, 1.5), 45),
        ("open", (8.6, 5.2, 1.7), (3.6, 1.0, 1.3), 35, opened),
        ("cabin", (4.0, 2.7, 1.9), (3.6, -0.4, 1.3), 28, opened),
        ("top", (0.3, -0.5, 24.0), (0, 0, 0), 40),
    )
    views = tuple(v for v in ALL if not VIEWS or v[0] in VIEWS)
    if ARGS.get("cam"):
        c = str(ARGS["cam"]).split(",")
        f = [float(v) for v in c[:7]]
        views = (("cam", tuple(f[0:3]), tuple(f[3:6]), f[6], opened if len(c) > 7 else {}),)
    if QUICK:
        return k.quick(name + "_q", views)
    res = k.finish(name, tex=int(ARGS.get("tex", 2048)), views=views, tint=(0.5, 0.5, 0.5), samples_see=int(ARGS.get("see", 48)))
    return {"tris": res["total_tris"], "parts": {p: s["tris"] for p, s in res["parts"].items()}, "pivots": res["pivots"], "previews": res["previews"]}


result = build()
