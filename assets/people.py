# Townspeople and police, on the player's part scheme and pivots (see assets/person_kit.py and
# assets/PEOPLE.md). Each character is exported to game/assets/person_<name>.{hwm,png,json}.
#
#   node harness/blender.mjs run assets/people.py --port 9879 only=trackie            bake one
#   node harness/blender.mjs run assets/people.py --port 9879 only=trackie quick=1    unbaked look
#   node harness/blender.mjs run assets/people.py --port 9879 lineup=1                render the exported set
#   for n in $(node harness/blender.mjs run assets/people.py --port 9879 list=1 | ...); do ...; done
#
#   node harness/blender.mjs run assets/people.py --port 9879 skin=1 only=player,trackie   posed previews of the skinned files
#
# Arguments: only=a,b  quick=1  views=front,head_front  tex=1024  lineup=1 (pose=walk)  list=1  skin=1 (skinviews=knees,arms,neck poses=walk,sit)  chest=1 (poses=)  noskin=1
import sys, os, importlib, math
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hwm
importlib.reload(hwm)
import person_kit as pk
importlib.reload(pk)
from person_kit import PI, lerp, ss, bump, wrap, mixc, mulc, hexc, zband, paint
from mathutils import Vector
from mathutils.bvhtree import BVHTree
import bpy

ARGS = globals().get("ARGS", {})
ONLY = [s for s in str(ARGS.get("only", "")).split(",") if s]
QUICK = bool(ARGS.get("quick", 0))
VIEWS = set(str(ARGS.get("views", "")).split(",")) - {""}
TEX = int(ARGS.get("tex", 512))      # shipped atlas size (the named cast ask for more: CAST_TEX)
HEAD_DENSITY = 2.6
SS = int(ARGS.get("ss", 2))          # supersampling of the bake

# skin tones and hair colours (linear)
# (the first heads were all within a few percent of one pink and burnt out to white in the sun;
# these spread from fair to weathered, each a little warmer or cooler, yellower or redder)
PALE = (0.50, 0.33, 0.26)       # fair, cool and pink
FAIR = (0.48, 0.31, 0.215)      # fair, warmer
RUDDY = (0.46, 0.255, 0.18)     # high colour, outdoor or drink
SALLOW = (0.44, 0.31, 0.21)     # yellowish, indoors
TAN = (0.37, 0.215, 0.135)      # weathered, works outside
BROWN = (0.27, 0.145, 0.085)
DARK = (0.115, 0.062, 0.040)
H_BLACK = (0.012, 0.010, 0.009)
H_DARK = (0.030, 0.020, 0.013)
H_BROWN = (0.075, 0.042, 0.022)
H_MOUSE = (0.16, 0.105, 0.06)
H_BLOND = (0.42, 0.29, 0.13)
H_GINGER = (0.36, 0.11, 0.035)
H_GREY = (0.36, 0.36, 0.36)
WHITE = (0.80, 0.80, 0.78)
OFFWHITE = (0.66, 0.65, 0.62)
BLACK = (0.012, 0.012, 0.014)
SILVER = (0.62, 0.64, 0.66)
BLUE_EYE = (0.12, 0.22, 0.34)
GREEN_EYE = (0.14, 0.22, 0.12)

SH_X, SH_Z, HIP_X, HIP_Z, KNEE_Z, ELBOW_Z = pk.SH_X, pk.SH_Z, pk.HIP_X, pk.HIP_Z, pk.KNEE_Z, pk.ELBOW_Z


# ------------------------------------------------------------------------------------------------
# shared outfit pieces
# ------------------------------------------------------------------------------------------------
def side_stripes(cx, s, zc, zr, col, n=2, gap=0.011, w=0.0042, reach=0.12):
    """Layers: `n` stripes down the outside of a limb centred at x = cx."""
    out = []
    for i in range(n):
        y = (i - (n - 1) / 2) * gap + 0.004
        out.append({"c": (cx + s * reach, y, zc), "r": (reach, w, zr), "col": col, "a": 1.0, "soft": 0.35})
    return out


def hair_mat(col, streak=0.35):
    return paint("hair", col, streak=streak, mottle=0.12, mottle_scale=60.0, rough=0.5)


def trainer_mat(s, base, flash=None, toe=None, sock=None, sock_z=0.105, dirt=0.25):
    """Trainer upper: panels, a flash on each side, laces, a dark collar; `sock` paints the ankle."""
    cx = s * HIP_X
    grey = mulc(base, 0.55)
    L = [
        {"c": (cx, -0.150, 0.045), "r": (0.060, 0.050, 0.030), "col": toe or mulc(base, 0.82), "a": 0.9, "soft": 0.15},        # toe bumper
        {"c": (cx, 0.075, 0.07), "r": (0.060, 0.030, 0.06), "col": toe or mulc(base, 0.82), "a": 0.9, "soft": 0.15},            # heel counter
        {"c": (cx, -0.085, 0.10), "r": (0.017, 0.07, 0.06), "col": mulc(base, 0.7), "a": 0.9, "soft": 0.25},                     # lace panel
    ]
    for i in range(4):   # laces
        L.append({"c": (cx, -0.050 - i * 0.022, 0.10), "r": (0.019, 0.0035, 0.06), "col": mulc(base, 1.1) if sum(base) < 1.2 else grey, "a": 0.9, "soft": 0.4})
    if flash:
        for side in (1, -1):
            L.append({"c": (cx + side * 0.05, -0.045, 0.062), "r": (0.03, 0.050, 0.011), "rot": (0.45, 0, 0), "col": flash, "a": 1.0, "soft": 0.25})
    L.append(zband(0.0, 0.034, (0.20, 0.17, 0.13), a=dirt, soft=1.0))
    if sock:
        L.append(zband(sock_z, 0.40, sock, soft=0.06))
    return paint("trainer_" + ("l" if s > 0 else "r"), base, L, mottle=0.08, mottle_scale=90.0, rough=0.6)


def trainers(B, base=WHITE, flash=None, sole=(0.55, 0.55, 0.52), sock=None, top=0.15, **kw):
    sm = paint("sole", sole, [zband(-0.01, 0.007, mulc(sole, 0.35), soft=0.3)], mottle=0.1, rough=0.8)
    for s in (1, -1):
        B.shoe(s, trainer_mat(s, base, flash, sock=sock, **kw), sm, top=top, sole=0.028, bulk=1.06)


def boots(B, col, sole=(0.03, 0.025, 0.02), top=0.19, toe_scuff=0.4):
    sm = paint("sole", sole, mottle=0.1, rough=0.8)
    for s in (1, -1):
        cx = s * HIP_X
        dark = mulc(col, 0.35)
        m = paint("boot_" + ("l" if s > 0 else "r"), col, [
            {"c": (cx, -0.165, 0.06), "r": (0.05, 0.05, 0.05), "col": mixc(col, (0.5, 0.45, 0.4), 0.5), "a": toe_scuff, "soft": 1.0},
            {"c": (cx, -0.142, 0.05), "r": (0.06, 0.0025, 0.06), "col": dark, "a": 0.8, "soft": 0.6},
            {"c": (cx, -0.075, 0.11), "r": (0.016, 0.06, 0.07), "col": dark, "a": 0.75, "soft": 0.3},
            {"c": (cx, -0.06, 0.03), "r": (0.08, 0.17, 0.012), "col": dark, "a": 0.6, "soft": 0.8},
        ] + [{"c": (cx, -0.045 - i * 0.022, 0.11), "r": (0.018, 0.003, 0.07), "col": mixc(col, (0.4, 0.3, 0.2), 0.5), "a": 0.9, "soft": 0.4} for i in range(4)],
            mottle=0.15, mottle_scale=45.0, rough=0.5)
        B.shoe(s, m, sm, top=top, sole=0.024, heel=0.028)


def jeans_mat(name, cx, base=(0.045, 0.095, 0.22), fade=0.5):
    """Denim: twill, pale wear on the thighs and knees, a seam down each side, a turned hem."""
    pale = mixc(base, (0.45, 0.52, 0.62), 0.6)
    L = [
        {"c": (cx, -0.09, 0.66), "r": (0.06, 0.07, 0.17), "col": pale, "a": fade, "soft": 1.0},
        {"c": (cx, -0.08, 0.42), "r": (0.05, 0.06, 0.07), "col": pale, "a": fade * 0.9, "soft": 1.0},
        {"c": (cx, 0.10, 0.80), "r": (0.07, 0.06, 0.07), "col": pale, "a": fade * 0.6, "soft": 1.0},
        {"c": (cx + (0.12 if cx > 0 else -0.12), 0.004, 0.45), "r": (0.12, 0.0028, 0.5), "col": mulc(base, 0.45), "a": 0.8, "soft": 0.5},
        {"c": (cx + (0.12 if cx > 0 else -0.12), 0.011, 0.45), "r": (0.12, 0.0022, 0.5), "col": (0.50, 0.33, 0.12), "a": 0.5, "soft": 0.5},
        zband(0.078, 0.100, mulc(base, 0.6), a=0.6, soft=0.2),
        zband(0.096, 0.100, (0.50, 0.33, 0.12), a=0.6, soft=0.4),
    ]
    return paint(name, base, L, weave=0.30, period=0.0035, wear=0.22, rough=0.9)


# ------------------------------------------------------------------------------------------------
# gold, as the estate lads wore it in the late nineties (the scramblers: dazza, kev, shaun).
# Mallone's chain, watch and ring are his own (mallone()); the townswomen's hoops are in their
# builders. Everything here is a little bigger than life, so it reads as gold at game distance,
# and kept clear of the cloth under it so that nothing fights or pokes through as he moves.
# ------------------------------------------------------------------------------------------------
GOLD = (0.95, 0.66, 0.20)      # bright yellow gold (linear): a metal's colour is its reflection


def gold_mat(name="gold", col=GOLD, rough=0.16):
    """Gold: metal (metallic 1 in the roughness map) and smooth, so it catches the sun."""
    return paint(name, col, mottle=0.05, mottle_scale=300.0, rough=rough, surf="metal")


def _outer_bvh():
    """Everything on the trunk and the head built so far, but the hair: what a chain lies on."""
    dg = bpy.context.evaluated_depsgraph_get()
    vs, fs = [], []
    for ob, part in pk.k.objs:
        if part not in ("body", "head") or ob.get("hwm_dens", 1.0) < 1.0:
            continue
        ev = ob.evaluated_get(dg)
        me = ev.to_mesh()
        M = ob.matrix_world.copy()
        n0 = len(vs)
        vs.extend(M @ v.co for v in me.vertices)
        fs.extend([n0 + i for i in p.vertices] for p in me.polygons)
        ev.to_mesh_clear()
    return BVHTree.FromPolygons(vs, fs)


def _clear_of(bvh, p, gap, out):
    """`p` moved out until it is `gap` from the nearest surface (`out` if it is on it)."""
    for _ in range(6):
        loc, _n, _i, d = bvh.find_nearest(p)
        if loc is None or d >= gap - 1e-5:
            break
        away = (p - loc).normalized() if d > 1e-6 else out
        if away.dot(out) < 0:      # inside a shell: out the way the chain faces
            away = out
        p = loc + away * gap
    return p


def neck_loop(B, front_z, back_z=1.478, r=0.003, clear=0.0025, n=80, smooth=6):
    """A chain round the neck as it hangs: over the back of the collar (or the top, or the neck)
    at `back_z`, down over the collarbones to `front_z` in the middle of the chest, lying on
    whatever is outermost there. Returns [(point, normal out of the cloth)], a closed loop from the
    front round his left. `r` is how far the chain stands from its centre line towards the cloth;
    every point is kept `r + clear` off it."""
    bvh = _outer_bvh()
    gap = r + clear
    pts, outs = [], []
    for i in range(n):
        a = i / n * 2 * PI
        drop = max(math.cos(a), 0.0) ** 1.6
        z = back_z - (back_z - front_z) * drop
        yc = B.T(z)[3]
        c = Vector((0.0, yc, z))
        q = B.pt(z, a)
        out = Vector((q.x, q.y - yc, 0.0)).normalized()
        # (from above and outside round the back and sides, so that it comes to rest where the
        # collar or the neck meets the shoulders, not out on a bulky top's shoulder line;
        # level at the front, where it hangs against the chest)
        o = c + out * 0.40 + Vector((0, 0, 0.30 * (1.0 - drop)))
        hit = bvh.ray_cast(o, (c - o).normalized(), 1.0)[0]
        p = (hit if hit is not None else q) + out * gap
        pts.append(_clear_of(bvh, p, gap, out))
        outs.append(out)
    for _ in range(smooth):
        pts = [pts[i] * 0.5 + (pts[i - 1] + pts[(i + 1) % n]) * 0.25 for i in range(n)]
        pts = [_clear_of(bvh, p, gap, o) for p, o in zip(pts, outs)]
    loop = []
    for p, o in zip(pts, outs):
        loc, nor, _i, d = bvh.find_nearest(p)
        nn = (p - loc).normalized() if loc is not None and d > 1e-6 else o
        loop.append((p, nn if nn.dot(o) > 0 else o))
    return loop


def _resample(loop, step):
    """Points every `step` along a closed loop [(point, normal)], with the tangent there:
    [(point, tangent, normal)]."""
    P = [p for p, _ in loop] + [loop[0][0]]
    seg = [(P[i + 1] - P[i]).length for i in range(len(loop))]
    total = sum(seg)
    m = max(3, round(total / step))
    out, i, acc = [], 0, 0.0
    for j in range(m):
        s = total * j / m
        while acc + seg[i] < s:
            acc += seg[i]
            i += 1
        t = (s - acc) / max(seg[i], 1e-9)
        p = P[i].lerp(P[i + 1], t)
        nn = loop[i][1].lerp(loop[(i + 1) % len(loop)][1], t).normalized()
        out.append((p, (P[i + 1] - P[i]).normalized(), nn))
    # tangents from the neighbours, so a link sits along the chain and not along one segment
    return [(p, (out[(j + 1) % m][0] - out[j - 1][0]).normalized(), nn) for j, (p, _t, nn) in enumerate(out)]


def chain_links(name, loop, mat, L=0.024, W=0.014, wire=0.0028, twist=0.45, belcher=False, nth=8, nsec=4, rigid=False):
    """A chain of real links along a closed loop [(point, normal)], one mesh: each link a ring of
    wire `wire` thick, `L` long and `W` wide outside, overlapping the next as a chain's do. Curb
    (`belcher` False): the links lie nearly flat on the cloth, leaning by +-`twist` in turn about
    the chain, as a curb's twisted links do; belcher: every other link stands a quarter turn up."""
    step = L - 2.0 * wire - 0.25 * (L - 2.0 * wire)
    a, b = L / 2 - wire, W / 2 - wire
    verts, faces = [], []
    for j, (c, t, nn) in enumerate(_resample(loop, step)):
        bi = t.cross(nn).normalized()
        nn = bi.cross(t).normalized()
        ang = (PI / 2 if j % 2 else 0.0) if belcher else (twist if j % 2 else -twist)
        side = bi * math.cos(ang) + nn * math.sin(ang)
        plane = t.cross(side).normalized()
        base = len(verts)
        for i in range(nth):
            th = i / nth * 2 * PI
            cp = c + t * (a * math.cos(th)) + side * (b * math.sin(th))
            rad = (t * (math.cos(th) / a) + side * (math.sin(th) / b)).normalized()
            for kk in range(nsec):
                ph = kk / nsec * 2 * PI
                verts.append(tuple(cp + (rad * math.cos(ph) + plane * math.sin(ph)) * wire))
        for i in range(nth):
            for kk in range(nsec):
                v0 = base + i * nsec + kk
                v1 = base + i * nsec + (kk + 1) % nsec
                v2 = base + ((i + 1) % nth) * nsec + (kk + 1) % nsec
                v3 = base + ((i + 1) % nth) * nsec + kk
                faces.append((v0, v1, v2, v3))
    ob = pk.k.mesh(name, verts, faces, mat, smooth=True)
    return pk.k.rigid(ob) if rigid else ob


def loop_tube(name, loop, r, mat, nsec=6, step=0.004):
    """A fine chain: a tube of radius `r` along a closed loop [(point, normal)], its sections
    framed by the cloth's normal (so it does not pinch where it runs across, as `Kit.tube` does)."""
    pts = _resample(loop, step)
    verts, faces = [], []
    m = len(pts)
    for c, t, nn in pts:
        bi = t.cross(nn).normalized()
        nn = bi.cross(t).normalized()
        for kk in range(nsec):
            ph = kk / nsec * 2 * PI
            verts.append(tuple(c + (nn * math.cos(ph) + bi * math.sin(ph)) * r))
    for j in range(m):
        for kk in range(nsec):
            faces.append((j * nsec + kk, j * nsec + (kk + 1) % nsec, ((j + 1) % m) * nsec + (kk + 1) % nsec, ((j + 1) % m) * nsec + kk))
    return pk.k.mesh(name, verts, faces, mat, smooth=True)


# the fingers as person_kit.hand_parts builds them: across, length, radius, curl (index, middle,
# ring, little)
FINGERS = ((-0.0290, 0.074, 0.0083, 0.85), (-0.0100, 0.084, 0.0085, 1.0), (0.0090, 0.078, 0.0080, 1.15), (0.0265, 0.061, 0.0071, 1.3))


def sovereign(B, s, finger, mat, face=0.0112):
    """A sovereign ring on a finger (`s` 1 his left hand, -1 his right; `finger` 0 index .. 3
    little): a heavy band on the first joint and a big round face on the back of the finger, a
    raised boss in a sunk field inside a raised rim, no design on it. Rigid on the finger's bone.
    Faces this size on two fingers side by side would touch: one to a hand, or skip a finger."""
    ly, L_, rf, curl = FINGERS[finger]
    Hs, K = B.hand_s, hwm.HumanSkeleton
    A = 0.14 * curl
    d = Vector((-math.sin(A), ly * 2.2 + 0.015, -math.cos(A))).normalized()
    c0 = Vector((0.002, ly, K.KNUCKLE)) + d * L_ * 0.46 * 0.45
    tf = lambda c: Vector((s * pk.SH_X + s * c[0] * Hs, c[1] * Hs, pk.WRIST_Z + c[2] * Hs))
    k = pk.k
    k.set_part(("idx_" if finger == 0 else "fng_") + ("l" if s > 0 else "r"), tf((0.002, ly, K.KNUCKLE)))
    rr = rf * Hs * 0.97 + 0.0012
    k.rigid(k.lathe("sov_band", [(rr + 0.0019 * math.cos(t), 0.0030 * math.sin(t)) for t in [i / 6 * 2 * PI for i in range(6)]], tuple(tf(c0)), mat, rot=(0, s * A, 0), segs=12,
                    closed=True))
    R = face
    prof = [(0.0, 0.0052), (0.30 * R, 0.0050), (0.48 * R, 0.0040), (0.66 * R, 0.0036), (0.80 * R, 0.0038), (0.86 * R, 0.0048), (0.95 * R, 0.0047), (R, 0.0036), (R, 0.0)]
    k.rigid(k.lathe("sov_face", prof, tuple(tf(c0) + Vector((s * (rr + 0.0004), 0, 0))), mat, rot=(0, s * PI / 2, 0), segs=16))
    k.set_part("body")


def sleeper(H, s, mat, R=0.0125, wire=0.0017):
    """A gold sleeper (a plain hoop) through the lobe of one ear (`s` 1 his left). Call it inside
    Head.build's extras: it is built at life size and enlarged with the head."""
    h = H.h
    e = h["ear"]
    lobe_x, lobe_z = 0.0735 * h["cw"], 1.648 - 0.024 * e
    top = lobe_z - 0.010 * e + 0.0045      # through the lobe a little above its foot
    pk.k.lathe("sleeper", [(R + wire * math.cos(t), wire * math.sin(t)) for t in [i / 6 * 2 * PI for i in range(6)]], (s * (lobe_x + 0.0012), 0.020, top - R), mat,
               rot=(PI / 2, 0, s * 0.4), segs=16, closed=True)


def id_bracelet(B, s, mat, z=0.806):
    """A gold ID bracelet loose on the wrist: chunky curb links and a plain flat plate on the back
    of the wrist (nothing engraved). Rigid on the forearm, as Mallone's watch is."""
    cx = s * pk.SH_X
    k = pk.k
    k.set_part("fore_" + ("l" if s > 0 else "r"), (cx, 0, pk.ELBOW_Z))
    rc = 0.031 * B.limb + 0.0075
    n = 36
    ring = [(Vector((cx + rc * math.cos(i / n * 2 * PI), rc * math.sin(i / n * 2 * PI), z)), Vector((math.cos(i / n * 2 * PI), math.sin(i / n * 2 * PI), 0.0))) for i in range(n)]
    chain_links("id_chain", ring, mat, L=0.020, W=0.011, wire=0.0022, twist=0.5, nth=6, nsec=4, rigid=True)
    k.rigid(k.box("id_plate", (0.0040, 0.034, 0.013), (cx + s * (rc + 0.0035), 0.0, z), mat, bevel=0.0016))
    k.set_part("body")


def watch(B, s, mat, dial_col=(0.06, 0.05, 0.04), z=0.808, face=0.0175):
    """A chunky gold-look watch on a wrist (`s` 1 his left): a heavy round band, a big round case
    on the back of the wrist, a dark dial with a few gold marks under its glass. Rigid on the forearm."""
    cx = s * pk.SH_X
    k = pk.k
    k.set_part("fore_" + ("l" if s > 0 else "r"), (cx, 0, pk.ELBOW_Z))
    r = 0.031 * B.limb + 0.0015
    k.rigid(k.lathe("watch_band", [(r + 0.0036 * math.cos(t), 0.0068 * math.sin(t)) for t in [i / 6 * 2 * PI for i in range(6)]], (cx, 0.0, z), mat, segs=16, closed=True))
    at = Vector((cx + s * (r + 0.0028), 0.0, z))
    k.rigid(k.lathe("watch_case", [(0.0, 0.0050), (0.78 * face, 0.0050), (0.86 * face, 0.0062), (face, 0.0045), (face, 0.0)], tuple(at), mat, rot=(0, s * PI / 2, 0), segs=16))
    dial = paint("dial", dial_col, [{"c": tuple(at + Vector((s * 0.006, 0, 0))), "r": (0.004, 0.0012, 0.0012 + 0.5 * face), "col": (0.6, 0.45, 0.15), "a": 0.9, "soft": 0.3},
                                    {"c": tuple(at + Vector((s * 0.006, 0, 0))), "r": (0.004, 0.0012 + 0.5 * face, 0.0012), "col": (0.6, 0.45, 0.15), "a": 0.9, "soft": 0.3}],
                 rough=0.12, surf="glass")
    k.rigid(k.lathe("watch_dial", [(0.0, 0.0002), (0.74 * face, 0.0)], tuple(at + Vector((s * 0.0052, 0, 0))), dial, rot=(0, s * PI / 2, 0), segs=16))
    k.set_part("body")


GREY = (0.22, 0.22, 0.23)
ALL = (
    ("front", (0.0, -5.2, 1.05), (0, 0, 0.9), 85),
    ("side", (-5.2, 0.0, 1.05), (0, 0, 0.9), 85),
    ("back", (0.0, 5.2, 1.05), (0, 0, 0.9), 85),
    ("3q", (3.2, -4.1, 1.9), (0, 0, 0.9), 85),
    ("head_front", (0.0, -0.95, 1.66), (0, 0, 1.652), 85),
    ("head_3q", (0.58, -0.75, 1.68), (0, 0, 1.652), 85),
    ("head_side", (-0.95, 0.0, 1.66), (0, 0, 1.652), 85),
    ("torso", (0.35, -2.0, 1.3), (0, 0, 1.2), 85),
)


# close views of the posed figures of hwm.skin_preview (they stand 1.05 m apart: rest, walk, run, sit, aim, crouch)
SKIN_VIEWS = (
    ("knees", (-0.6, -4.2, 0.8), (0.0, 0, 0.55), 85),      # run and sit, hips to feet
    ("arms", (1.5, -3.6, 1.5), (1.05, 0, 1.15), 85),         # sit and aim, shoulders and elbows
    ("neck", (0.95, -1.7, 1.42), (0.525, 0, 1.27), 85),      # sat, head turned
    ("crouch", (3.3, -3.0, 1.0), (2.625, 0, 0.55), 85),
)
MAPS_VIEW = ("maps", (0.75, -2.5, 1.35), (0, 0, 1.12), 85)      # head to knee, for <name>_maps.png


def finish(name, density=None):
    views = tuple(v for v in ALL if not VIEWS or v[0] in VIEWS)
    res = (int(ARGS.get("w", 500)), int(ARGS.get("h", 700)))
    if ARGS.get("count"):
        n = 0
        for me, part, _ in pk.k._evaluated():
            n += sum(len(p.vertices) - 2 for p in me.polygons)
        return {"tris": n}
    if QUICK:
        return {"previews": pk.k.previews("person_%s_q" % name, None, views, res=res, ground=GREY, samples=16, sheet=4)[-1:]}
    d = {"head": HEAD_DENSITY, "fore_l": 1.1, "thigh_l": 0.75, "thigh_r": 0.75, "shin_l": 0.8, "shin_r": 0.8, "upper_l": 0.8, "upper_r": 0.8}
    # the face's own pieces as fine as the face; the hands a little finer than cloth
    d.update({p + t: HEAD_DENSITY for p in ("eye_", "lidu_", "lidd_") for t in "lr"})
    d.update({p + t: 1.2 for p in ("hand_", "idx_", "fng_", "thumb_") for t in "lr"})
    d["jaw"] = 1.0
    d.update(density or {})
    # baked at SS times the shipped size and box-filtered down (clean stripe and lettering edges)
    r = pk.k.finish("person_" + name + str(ARGS.get("suffix", "")), tex=TEX * SS, ao_strength=0.8, margin=0.006, bake_margin=max(3, TEX * SS // 128), previews=views, explode_ao=True, density=d, sharp=65,
                    res=res, ground=GREY, sheet=4, maps_view=False)
    full = "person_" + name + str(ARGS.get("suffix", ""))
    pk.downsample_all(r, SS, full, MAPS_VIEW, res=(700, 900), ground=GREY)
    if not ARGS.get("noskin"):
        hwm.face_preview(full)
    skin = hwm.skin_preview(full, res=(2000, 800), views=None if not ARGS.get("skinviews") else [v for v in SKIN_VIEWS if v[0] in str(ARGS["skinviews"]).split(",")]) if not ARGS.get("noskin") else []
    return {"tris": r["total_tris"], "skin": r["parts"].get("skin"), "skin_previews": skin, "parts": {p: s["tris"] for p, s in r["parts"].items()}, "sheet": r["previews"][-1], "tex": TEX, "maps": r.get("maps_preview"), "bake_seconds": r["bake_seconds"],
            "pivots": {p: [round(c, 4) for c in v] for p, v in pk.k.pivots.items()}}


# ------------------------------------------------------------------------------------------------
# the characters
# ------------------------------------------------------------------------------------------------
def trackie():
    """Lad in a navy tracksuit with white stripes, white baseball cap, white trainers."""
    H = pk.Head("lad", PALE, H_MOUSE, stubble=0.25, crop="short", iris=BLUE_EYE, blush=0.3, freckles=0.25)
    B = pk.Body(H.skin, sh=0.97, waist=0.94, hip=0.95, depth=0.93, limb=0.95, neck=0.92)
    navy = (0.016, 0.026, 0.085)
    capw = paint("cap", WHITE, [zband(1.70, 1.72, mulc(WHITE, 0.75), a=0.5, soft=1.0)], weave=0.08, period=0.003, wear=0.08)
    H.build(lambda: (pk.baseball_cap(capw), pk.style("under", hair_mat(H_MOUSE, 0.3), hat="cap")))
    tee = paint("tee", WHITE, weave=0.05, period=0.003, wear=0.05)
    top = paint("top", navy, [
        {"c": (0, -0.2, 1.2), "r": (0.0035, 0.2, 0.33), "col": SILVER, "a": 0.9, "soft": 0.3},             # zip
        {"c": (0, -0.2, 1.2), "r": (0.012, 0.2, 0.33), "col": mulc(navy, 0.5), "a": 0.6, "soft": 0.3, "blend": "MULTIPLY"},
        zband(0.895, 0.935, mulc(navy, 0.6), a=0.8, soft=0.15),                                         # ribbed hem
    ], weave=0.10, period=0.003, wear=0.12, rough=0.6)
    B.neck()
    B.pelvis(paint("seat", navy, weave=0.10, period=0.003, wear=0.12))
    B.under(tee, keep=lambda a, z: z > 1.33)
    v = lambda z: 0.0 if z < 1.36 else 0.42 * ((z - 1.36) / 0.10) ** 1.2
    B.garment("top", top, 0.895, off=0.011, a0=v, flare=0.006,
              wr=lambda a, z: 0.003 * math.sin(z * 60 + 2.0 * math.sin(a * 3)) * bump(z, 1.0, 0.08) - 0.006 * bump(z, 0.90, 0.02))
    B.stand_collar(paint("collar", navy, [zband(1.512, 1.53, WHITE, soft=0.3)], weave=0.10, period=0.003), top=1.528, gap=0.42, lean=0.01)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, navy, side_stripes(s * SH_X, s, 1.12, 0.36, WHITE) + [zband(0.82, 0.85, mulc(navy, 0.6), a=0.8)], weave=0.10, period=0.003, wear=0.12, rough=0.6)
        B.arm(s, sl, off=0.006)
        lg = paint("leg%d" % s, navy, side_stripes(s * HIP_X, s, 0.45, 0.42, WHITE), weave=0.10, period=0.003, wear=0.14, rough=0.6)
        B.leg(s, lg, lw=1.07)
    trainers(B, WHITE, flash=(0.03, 0.05, 0.16))
    return finish("trackie")



def shell():
    """90s shell suit, purple and teal, trainers."""
    H = pk.Head("wiry", DARK, H_BLACK, crop="short", crop_a=0.9, stubble=0.15, iris=(0.05, 0.025, 0.012), blush=0.08, lip=mixc(DARK, (0.25, 0.08, 0.08), 0.5), eye_shadow=0.3)
    B = pk.Body(H.skin, sh=0.98, waist=0.96, depth=0.95, limb=0.97)
    purple, teal = (0.14, 0.022, 0.24), (0.012, 0.25, 0.25)
    H.build(lambda: pk.style("flattop", hair_mat(H_BLACK, 0.2), line=[(0.0, 1.722), (0.45, 1.720), (0.75, 1.712), (0.95, 1.700), (1.6, 1.698), (PI, 1.680)], top=1.772))
    kw = dict(mottle=0.14, mottle_scale=28.0, wear=0.10, rough=0.4)
    flash = [{"c": (0, 0, 1.19), "r": (0.5, 0.5, 0.020), "rot": (0, 0.42, 0), "col": WHITE, "a": 1.0, "soft": 0.15},
             {"c": (0, 0, 1.135), "r": (0.5, 0.5, 0.035), "rot": (0, 0.42, 0), "col": teal, "a": 1.0, "soft": 0.1}]
    top = paint("top", purple, flash + [
        zband(1.335, 1.60, teal, soft=0.02),
        zband(1.325, 1.337, WHITE, soft=0.3),
        {"c": (0, -0.2, 1.2), "r": (0.0035, 0.2, 0.33), "col": SILVER, "a": 0.9, "soft": 0.3},
        zband(0.89, 0.93, mulc(purple, 0.55), a=0.85, soft=0.15)], **kw)
    B.neck()
    B.pelvis(paint("seat", purple, **kw))
    B.under(paint("tee", (0.55, 0.55, 0.50), weave=0.05), keep=lambda a, z: z > 1.36)
    v = lambda z: 0.0 if z < 1.40 else 0.36 * ((z - 1.40) / 0.06) ** 1.2
    B.garment("top", top, 0.89, off=0.016, a0=v, flare=0.004,
              wr=lambda a, z: 0.004 * math.sin(z * 48 + 2.5 * math.sin(a * 3)) * bump(z, 1.02, 0.10) - 0.010 * bump(z, 0.895, 0.02) + 0.006 * bump(z, 0.95, 0.03))
    B.stand_collar(paint("collar", teal, [zband(1.515, 1.54, purple, soft=0.2)], **kw), top=1.532, gap=0.30, off=0.016)
    B.neck_fill(top, 1.458, 0.016, yoke=0.03, gap=0.40)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, teal, [zband(1.19, 1.27, purple, soft=0.05), zband(1.18, 1.19, WHITE, soft=0.3), zband(0.82, 0.855, mulc(purple, 0.6), a=0.9)], **kw)
        B.arm(s, sl, off=0.010, wr_amt=1.4)
        lg = paint("leg%d" % s, purple, [{"c": (s * (HIP_X + 0.12), 0.0, 0.50), "r": (0.12, 0.022, 0.30), "col": teal, "a": 1.0, "soft": 0.1},
                                         {"c": (s * (HIP_X + 0.12), 0.0, 0.50), "r": (0.12, 0.030, 0.31), "col": WHITE, "a": 0.0, "soft": 0.1},
                                         zband(0.078, 0.105, mulc(purple, 0.55), a=0.85)], **kw)
        B.leg(s, lg, lw=1.10)
    trainers(B, WHITE, flash=(0.012, 0.25, 0.25), toe=(0.5, 0.5, 0.5))
    return finish("shell")


def football(name, a_col, b_col, head, legs, cap=None, collar_col=None, belly=0.0, hem=0.86):
    """Striped football shirt (no crest, no sponsor), worn loose. `head` = (Head, hair builder)."""
    H, hair = head
    B = pk.Body(H.skin, belly=belly, depth=1.0 + belly * 2, waist=1.0 + belly * 3, limb=0.98 + belly)
    H.build(lambda: (cap() if cap else None, hair() if hair else None))
    collar_col = collar_col or b_col
    shirt = paint("shirt", a_col, [zband(hem - 0.01, hem + 0.012, collar_col, soft=0.2)],
                  stripes=[dict(axis="x", period=0.088, duty=0.5, phase=0.25, col=b_col)], weave=0.06, period=0.0025, wear=0.08, rough=0.6)
    B.neck()
    B.pelvis(legs["seat"])
    B.under(H.skin, z0=1.38, keep=lambda a, z: z > 1.40)
    B.garment("shirt", shirt, hem, z1=1.475, off=0.012, closed=True, flare=0.012, yoke=0.022, ns=24,
              wr=lambda a, z: 0.005 * math.sin(a * 7 + z * 14) * ss((1.05 - z) / 0.15) + 0.003 * math.sin(z * 50 + 2 * math.sin(a * 3)) * bump(z, 1.0, 0.08))
    B.fold_collar(paint("collar", collar_col, weave=0.06, period=0.0025), ztop=1.508, leaf=0.034, gap=0.34, off=0.012, edge_off=0.030, point=0.022)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, a_col, [zband(1.205, 1.232, collar_col, soft=0.15)], stripes=[dict(axis="x", period=0.088, duty=0.5, phase=0.25, col=b_col)], weave=0.06, period=0.0025, rough=0.6)
        B.arm(s, sl, short=True, off=0.004)
    legs["build"](B)
    return finish(name)


def stripes():
    """Black-and-white striped football shirt, jeans, trainers."""
    def head():
        H = pk.Head("bloke", RUDDY, H_DARK, weather=0.3, crop="short", stubble=0.6, iris=(0.10, 0.16, 0.22), blush=0.38, wrinkles=0.3)
        return H, lambda: pk.style("crop", hair_mat(H_DARK, 0.3), top=0.024, side=0.010, count=60)

    def build(B):
        for s in (1, -1):
            B.leg(s, jeans_mat("jeans%d" % s, s * HIP_X), lw=1.03)
        trainers(B, WHITE, flash=(0.02, 0.02, 0.02))
    return football("stripes", OFFWHITE, (0.016, 0.016, 0.018), head(), dict(seat=paint("seat", (0.045, 0.095, 0.22), weave=0.3, period=0.0035, wear=0.2), build=build), belly=0.035)


def redwhite():
    """Red-and-white striped football shirt, black shorts, dark cap."""
    H = pk.Head("lad", FAIR, H_GINGER, crop="short", freckles=0.45, iris=GREEN_EYE, blush=0.3, brow=mixc(H_GINGER, FAIR, 0.3))
    black = (0.014, 0.014, 0.016)
    capm = paint("cap", (0.018, 0.018, 0.022), weave=0.15, period=0.003, wear=0.15)

    def build(B):
        sh = paint("shorts", black, [zband(0.585, 0.60, WHITE, a=0.9, soft=0.3)], weave=0.06, period=0.003, wear=0.1, rough=0.5)
        for s in (1, -1):
            sock = paint("shin%d" % s, FAIR, [zband(0.0, 0.215, WHITE, soft=0.03), zband(0.185, 0.20, (0.45, 0.02, 0.02), soft=0.2)], mottle=0.06, mottle_scale=180.0)
            thigh = paint("thigh%d" % s, FAIR, mottle=0.06, mottle_scale=180.0)
            B.leg(s, thigh, kind="shorts", shin_mat=sock, short_mat=sh, short_len=0.235)
        trainers(B, WHITE, flash=(0.45, 0.02, 0.02), sock=WHITE)
    return football("redwhite", (0.50, 0.025, 0.02), OFFWHITE, (H, lambda: pk.style("under", hair_mat(H_GINGER, 0.3), hat="cap")), dict(seat=paint("seat", black, weave=0.06), build=build),
                    cap=lambda: pk.baseball_cap(capm), collar_col=OFFWHITE, hem=0.84)


def oldlad():
    """Older man: flat cap, beige anorak, grey trousers, brown shoes; heavier build, grey hair."""
    H = pk.Head("old", RUDDY, H_GREY, weather=0.5, crop="receding", stubble=0.25, stubble_col=(0.4, 0.4, 0.4), iris=(0.16, 0.22, 0.28), blush=0.42, wrinkles=1.0, brow=(0.42, 0.42, 0.42), brow_w=1.3, eye_open=0.8, lip_a=0.45)
    B = pk.Body(H.skin, sh=1.0, waist=1.12, hip=1.05, depth=1.07, belly=0.05, seat=0.005, limb=1.03, neck=1.05)
    tweed = hwm_tweed()
    H.build(lambda: (pk.flat_cap(tweed), pk.style("under", hair_mat(H_GREY, 0.4), line=pk.LINE_HIGH, hat="flat_cap", length=0.016),
                     pk.brows(hair_mat((0.42, 0.42, 0.42), 0.3), bushy=0.9)))
    beige = (0.42, 0.36, 0.24)
    dk = mulc(beige, 0.55)
    an = paint("anorak", beige, [
        {"c": (0, -0.2, 1.15), "r": (0.004, 0.2, 0.36), "col": dk, "a": 0.9, "soft": 0.3},
        {"c": (0.016, -0.2, 1.15), "r": (0.002, 0.2, 0.36), "col": dk, "a": 0.5, "soft": 0.5},
        {"c": (0.105, -0.2, 0.975), "r": (0.052, 0.2, 0.003), "rot": (0, 0.12, 0), "col": dk, "a": 0.85, "soft": 0.4},
        {"c": (-0.105, -0.2, 0.975), "r": (0.052, 0.2, 0.003), "rot": (0, -0.12, 0), "col": dk, "a": 0.85, "soft": 0.4},
        {"c": (0.105, -0.2, 0.96), "r": (0.058, 0.2, 0.022), "rot": (0, 0.12, 0), "col": dk, "a": 0.18, "soft": 0.2},
        {"c": (-0.105, -0.2, 0.96), "r": (0.058, 0.2, 0.022), "rot": (0, -0.12, 0), "col": dk, "a": 0.18, "soft": 0.2},
        zband(0.835, 0.85, dk, a=0.6, soft=0.4),
        zband(0.99, 1.0, dk, a=0.35, soft=0.6),
    ], weave=0.12, period=0.003, wear=0.18, rough=0.7)
    B.neck()
    grey = (0.10, 0.10, 0.105)
    B.pelvis(paint("seat", grey, weave=0.3, period=0.004, wear=0.15))
    check = paint("shirtc", (0.50, 0.52, 0.50), stripes=[dict(axis="x", period=0.02, duty=0.18, col=(0.20, 0.30, 0.42), a=0.7), dict(axis="z", period=0.02, duty=0.18, col=(0.20, 0.30, 0.42), a=0.7)], weave=0.05)
    B.under(check, keep=lambda a, z: z > 1.30 and (abs(wrap(a)) < 0.9 or z > 1.42))
    v = lambda z: 0.0 if z < 1.33 else 0.46 * ((z - 1.33) / 0.13) ** 1.1
    B.garment("anorak", an, 0.835, off=0.016, a0=v, flare=0.012,
              wr=lambda a, z: 0.004 * math.sin(z * 40 + 2.0 * math.sin(a * 3)) * bump(z, 0.98, 0.10) + 0.004 * bump(z, 0.99, 0.02))
    B.fold_collar(paint("coll", beige, weave=0.12, period=0.003, wear=0.18), ztop=1.515, leaf=0.045, gap=0.42, off=0.014, edge_off=0.022)
    k = pk.k
    k.set_part("body")
    for s in (1, -1):   # shirt collar points and a dark tie knot
        pass
    for s in (1, -1):
        sl = paint("sleeve%d" % s, beige, [zband(0.822, 0.85, dk, a=0.5, soft=0.3)], weave=0.12, period=0.003, wear=0.18, rough=0.7)
        B.arm(s, sl, off=0.010)
        lg = paint("leg%d" % s, grey, weave=0.3, period=0.004, wear=0.15)
        B.leg(s, lg, lw=1.06, crease=0.0035)
    boots(B, (0.16, 0.075, 0.03), top=0.14, toe_scuff=0.25)
    return finish("oldlad")


def hwm_tweed():
    return pk.k.mat_cloth("tweed", (0.11, 0.10, 0.075), weave=0.40, period=0.0045, fleck=(0.24, 0.20, 0.12), fleck_amt=0.45, check=(0.20, 0.10, 0.05), check_period=0.05, check_amt=0.22, wear=0.15)


FEMALE = dict(sh=0.90, waist=0.83, hip=1.02, depth=0.86, bust=0.022, seat=0.006, limb=0.84, neck=0.80, foot=0.88, hand=0.86)


def puffer():
    """Young woman: ponytail, puffer jacket, leggings, white trainers."""
    H = pk.Head("lass", FAIR, H_BLOND, crop="full", crop_a=0.9, iris=BLUE_EYE, blush=0.35, lip=(0.50, 0.10, 0.14), lip_a=0.85, liner=0.5, brow=(0.16, 0.10, 0.05), brow_w=0.55, brow_z=0.004, brow_arch=0.08, eye_shadow=-0.45)
    B = pk.Body(H.skin, **FEMALE)
    k = pk.k
    gold = paint("gold", (0.85, 0.60, 0.16), mottle=0.1, rough=0.25)

    def extras():
        hm = hair_mat(H_BLOND, 0.3)
        pk.style("pony", hm, line=[(0.0, 1.724), (0.55, 1.716), (1.0, 1.690), (1.45, 1.684), (1.9, 1.655), (PI, 1.615)], band=(0, 0.112, 1.735), tail=0.17)
        k.lathe("scrunchie", [(0.016 + 0.009 * math.cos(t), 0.009 * math.sin(t)) for t in [i / 6 * 2 * PI for i in range(6)]], (0, 0.118, 1.737), paint("scr", (0.45, 0.03, 0.25), mottle=0.2), rot=(-1.0, 0, 0), segs=10, closed=True)
        for s in (1, -1):
            k.lathe("hoop", [(0.011 + 0.0013 * math.cos(t), 0.0013 * math.sin(t)) for t in [i / 4 * 2 * PI for i in range(4)]], (s * 0.0745, 0.021, 1.612), gold, rot=(PI / 2, 0, s * 0.4), segs=10, closed=True)
    H.build(extras)
    pink = (0.62, 0.07, 0.22)
    per = 0.085
    seams = [dict(axis="z", period=per, duty=0.12, phase=-0.93 / per + 0.06, col=mulc(pink, 0.45), a=0.85)]
    pm = paint("puffer", pink, [{"c": (0, -0.2, 1.2), "r": (0.004, 0.2, 0.33), "col": mulc(pink, 0.35), "a": 0.9, "soft": 0.3}], stripes=seams, mottle=0.08, mottle_scale=40.0, wear=0.06, rough=0.4)
    B.neck()
    black = (0.016, 0.016, 0.018)
    B.pelvis(paint("seat", black, weave=0.05, wear=0.05))
    puff = lambda a, z: 0.013 * abs(math.sin(PI * (z - 0.93) / per)) ** 0.6
    zs = [0.93 + per * i / 2 for i in range(1, 12)] + [1.425, 1.445]
    B.garment("puffer", pm, 0.93, off=0.016, a0=lambda z: 0.0, wr=puff, zs=zs, yoke=0.016, rim=0.012)
    B.stand_collar(paint("pcollar", pink, mottle=0.08, mottle_scale=40.0, rough=0.4), top=1.55, off=0.030, gap=0.12, base_off=0.018, rim=0.016)
    B.neck_fill(pm, 1.450, 0.016, yoke=0.016)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, pink, [zband(0.822, 0.845, mulc(pink, 0.4), a=0.9)], stripes=[dict(axis="z", period=0.08, duty=0.12, phase=0.3, col=mulc(pink, 0.45), a=0.85)], mottle=0.08, mottle_scale=40.0, rough=0.4)
        B.arm(s, sl, off=0.022, puff=lambda a, z: 0.008 * abs(math.sin(PI * (z / 0.08 + 0.3 - 0.06))) ** 0.6, wr_amt=0.3)
        lg = paint("leg%d" % s, black, [{"c": (s * HIP_X, -0.08, 0.42), "r": (0.04, 0.05, 0.05), "col": (0.06, 0.06, 0.065), "a": 0.5, "soft": 1.0}], weave=0.05, wear=0.08, rough=0.6)
        B.leg(s, lg, kind="slim", lw=1.0)
    trainers(B, WHITE, flash=(0.62, 0.07, 0.22), sock=WHITE, sock_z=0.10, top=0.145)
    return finish("puffer")


def coat():
    """Woman with a bob in a long coat, dark tights, court shoes."""
    H = pk.Head("woman", PALE, H_BROWN, crop="full", crop_a=0.9, iris=(0.14, 0.09, 0.04), blush=0.3, lip=(0.42, 0.06, 0.07), lip_a=0.85, liner=0.35, brow=(0.07, 0.04, 0.02), brow_w=0.6, brow_z=0.003, brow_arch=0.06, wrinkles=0.3, eye_shadow=-0.35)
    fm = dict(FEMALE)
    fm.update(waist=0.92, hip=1.05, depth=0.93, limb=0.90, bust=0.026)
    B = pk.Body(H.skin, **fm)
    k = pk.k
    H.build(lambda: pk.style("bob", hair_mat(H_BROWN, 0.35), line=pk.LINE_WOMAN, jaw=1.606))
    camel = (0.30, 0.17, 0.075)
    dk = mulc(camel, 0.5)
    cm = paint("coat", camel, [
        zband(1.03, 1.075, dk, a=0.55, soft=0.12),                       # belt
        {"c": (0.105, -0.2, 0.90), "r": (0.045, 0.2, 0.003), "rot": (0, 0.2, 0), "col": dk, "a": 0.8, "soft": 0.4},
        {"c": (-0.105, -0.2, 0.90), "r": (0.045, 0.2, 0.003), "rot": (0, -0.2, 0), "col": dk, "a": 0.8, "soft": 0.4},
        {"c": (0, 0.2, 0.62), "r": (0.003, 0.2, 0.22), "col": dk, "a": 0.7, "soft": 0.4},      # back vent
    ] + [{"c": (0.035, -0.16, z), "r": (0.011, 0.1, 0.011), "col": (0.05, 0.03, 0.02), "a": 1.0, "soft": 0.2} for z in (0.95, 1.12, 1.22)],
        weave=0.22, period=0.004, wear=0.12, rough=0.85)
    B.neck()
    tights = (0.050, 0.038, 0.036)
    B.pelvis(paint("seat", tights, mottle=0.03))
    scarf = paint("scarf", (0.10, 0.22, 0.30), stripes=[dict(axis="z", period=0.03, duty=0.3, col=(0.5, 0.45, 0.3), a=0.8)], weave=0.2, period=0.003)
    B.under(scarf, keep=lambda a, z: z > 1.24 and (abs(wrap(a)) < 0.9 or z > 1.42), off=0.004)
    v = lambda z: -0.035 if z < 1.26 else -0.035 + 0.50 * ((z - 1.26) / 0.20) ** 1.0
    B.garment("coat", cm, 0.80, off=0.016, a0=v, yoke=0.024, hang=0.90, flare=0.0, rim=0.003,
              wr=lambda a, z: -0.006 * bump(z, 1.05, 0.03) + 0.003 * math.sin(a * 9 + z * 10) * ss((1.0 - z) / 0.1))
    B.skirts(paint("coatskirt", camel, [{"c": (0.035, -0.2, 0.80), "r": (0.011, 0.1, 0.011), "col": (0.05, 0.03, 0.02), "a": 1.0, "soft": 0.2},
                                        {"c": (0, 0.2, 0.62), "r": (0.004, 0.2, 0.22), "col": dk, "a": 0.7, "soft": 0.4}], weave=0.22, period=0.004, wear=0.12, rough=0.85),
             z0=0.47, z1=0.84, off=0.0155, flare=0.03, hang=0.90)
    B.fold_collar(paint("ccollar", camel, weave=0.22, period=0.004, wear=0.12), ztop=1.50, leaf=0.06, gap=0.50, off=0.016, edge_off=0.024, point=0.05)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, camel, [zband(0.84, 0.846, dk, a=0.7, soft=0.5)], weave=0.22, period=0.004, wear=0.12, rough=0.85)
        B.arm(s, sl, off=0.010)
        lg = paint("leg%d" % s, tights, [{"c": (s * HIP_X, -0.06, 0.28), "r": (0.03, 0.04, 0.16), "col": mixc(tights, PALE, 0.25), "a": 0.6, "soft": 1.0}], mottle=0.03, rough=0.5)
        B.leg(s, lg, kind="slim", lw=1.0)
    sm = paint("sole", (0.02, 0.02, 0.02), rough=0.6)
    for s in (1, -1):
        cx = s * HIP_X
        sh = paint("court%d" % s, tights, [zband(0.0, 0.062, (0.014, 0.014, 0.016), soft=0.08),
                                           {"c": (cx, -0.165, 0.05), "r": (0.06, 0.06, 0.05), "col": (0.014, 0.014, 0.016), "a": 1.0, "soft": 0.1},
                                           {"c": (cx, 0.08, 0.06), "r": (0.05, 0.035, 0.045), "col": (0.014, 0.014, 0.016), "a": 1.0, "soft": 0.1},
                                           {"c": (cx, -0.05, 0.085), "r": (0.028, 0.075, 0.035), "col": tights, "a": 1.0, "soft": 0.12}], mottle=0.03, rough=0.35)
        B.shoe(s, sh, sm, top=0.14, sole=0.030, heel=0.045, bulk=0.9)
    # handbag on a long strap
    k.set_part("body")
    bag = paint("bag", (0.05, 0.02, 0.012), [zband(0.905, 0.91, (0.6, 0.45, 0.15), a=0.8, soft=0.5)], mottle=0.15, mottle_scale=50.0, rough=0.45)
    k.rigid(k.box("bag", (0.05, 0.20, 0.15), (-0.258, 0.02, 0.84), bag, bevel=0.012))
    strap = [(-0.245, 0.02, 0.91)] + [tuple(B.pt(z, -1.35, 0.045 if z < 1.38 else 0.036)) for z in (1.0, 1.15, 1.30, 1.40)] + [(-0.15, 0.01, 1.468), (-0.12, 0.06, 1.44)] + [tuple(B.pt(z, -2.1, 0.04)) for z in (1.30, 1.15, 1.0)] + [(-0.245, 0.06, 0.91)]
    k.rigid(k.sweep("strap", strap, [(-0.008, -0.002), (0.008, -0.002), (0.008, 0.002), (-0.008, 0.002)], bag, side=(0, 1, 0)))
    return finish("coat")


REFLECT = (0.60, 0.62, 0.64)


def hivis_layers(col, braces=True):
    L = [zband(1.03, 1.085, REFLECT, soft=0.06, dr=-0.35, h=0.25), zband(1.20, 1.255, REFLECT, soft=0.06, dr=-0.35, h=0.25),
         zband(1.026, 1.03, mulc(col, 0.5), a=0.6, soft=0.5), zband(1.255, 1.259, mulc(col, 0.5), a=0.6, soft=0.5)]
    if braces:
        for s in (1, -1):
            L.append({"c": (s * 0.105, 0, 1.44), "r": (0.026, 2, 0.20), "col": REFLECT, "a": 1.0, "soft": 0.08, "dr": -0.35, "h": 0.25})
    L.append({"c": (0, -0.2, 1.15), "r": (0.004, 0.2, 0.36), "col": mulc(col, 0.35), "a": 0.9, "soft": 0.3})
    L.append({"c": (0, 0, 1.0), "r": (1, 1, 1), "col": (0.12, 0.10, 0.08), "a": 0.35, "soft": 0.5, "noise": 9.0, "thresh": 0.62, "width": 0.08})   # grime
    return L


def workman():
    """Hi-vis orange jacket with reflective bands, beanie, navy trousers, tan boots."""
    H = pk.Head("bloke", TAN, H_DARK, weather=0.8, crop="short", stubble=0.9, iris=(0.12, 0.07, 0.03), blush=0.3, wrinkles=0.5)
    B = pk.Body(H.skin, sh=1.02, waist=1.06, depth=1.04, belly=0.02, limb=1.04, neck=1.08)
    wool = paint("beanie", (0.022, 0.022, 0.026), stripes=[dict(axis="x", period=0.008, duty=0.4, col=(0.0, 0.0, 0.0), a=0.45)], weave=0.3, period=0.004)
    H.build(lambda: (pk.beanie(wool), pk.style("under", hair_mat(H_DARK, 0.3), hat="beanie", length=0.014)))
    orange = (0.85, 0.24, 0.02)
    jm = paint("hivis", orange, hivis_layers(orange), weave=0.08, period=0.003, wear=0.15, rough=0.6)
    B.neck()
    navy = (0.022, 0.030, 0.062)
    B.pelvis(paint("seat", navy, weave=0.25, period=0.004, wear=0.2))
    B.under(paint("fleece", (0.03, 0.035, 0.04), weave=0.2, period=0.004), keep=lambda a, z: z > 1.33)
    v = lambda z: 0.0 if z < 1.36 else 0.40 * ((z - 1.36) / 0.10) ** 1.2
    B.garment("hivis", jm, 0.85, off=0.018, a0=v, flare=0.014,
              wr=lambda a, z: 0.004 * math.sin(z * 40 + 2.0 * math.sin(a * 3)) * bump(z, 0.98, 0.10))
    B.stand_collar(paint("hcollar", (0.03, 0.035, 0.04), weave=0.2, period=0.004), top=1.535, gap=0.30, off=0.016, base_off=0.016)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, orange, [zband(0.90, 0.95, REFLECT, soft=0.06, dr=-0.35, h=0.25), zband(1.14, 1.19, REFLECT, soft=0.06, dr=-0.35, h=0.25), zband(0.82, 0.84, mulc(orange, 0.4), a=0.8),
                                            {"c": (0, 0, 1.0), "r": (1, 1, 1), "col": (0.12, 0.10, 0.08), "a": 0.35, "soft": 0.5, "noise": 9.0, "thresh": 0.62, "width": 0.08}],
                   weave=0.08, period=0.003, wear=0.15, rough=0.6)
        B.arm(s, sl, off=0.012)
        lg = paint("leg%d" % s, navy, [{"c": (s * HIP_X, -0.08, 0.42), "r": (0.06, 0.06, 0.09), "col": (0.20, 0.17, 0.13), "a": 0.4, "soft": 1.0},
                                       zband(0.07, 0.2, (0.20, 0.17, 0.13), a=0.35, soft=1.0)], weave=0.25, period=0.004, wear=0.2)
        B.leg(s, lg, lw=1.05)
    boots(B, (0.42, 0.24, 0.09), sole=(0.05, 0.04, 0.03), top=0.19, toe_scuff=0.5)
    return finish("workman")


def hoodie():
    """Grey hoodie with the hood up, jeans, trainers."""
    H = pk.Head("lad", SALLOW, H_DARK, crop="short", stubble=0.4, iris=(0.12, 0.08, 0.04), blush=0.2, eye_shadow=0.5)
    B = pk.Body(H.skin, sh=0.98, waist=0.96, depth=0.95, limb=0.96, neck=0.92)
    grey = (0.19, 0.195, 0.20)
    dk = mulc(grey, 0.55)
    kw = dict(weave=0.18, period=0.0035, fleck=(0.30, 0.30, 0.31), fleck_amt=0.35, wear=0.12, rough=0.9)
    H.build(lambda: (pk.hood(paint("hood", grey, **kw)), pk.style("crop", hair_mat(H_DARK, 0.3), hat="hood", under=False, count=16, top=0.020)))
    hm = paint("hoodie", grey, [
        zband(0.875, 0.915, dk, a=0.5, soft=0.15),
        # kangaroo pocket: a darker outline on the front
        {"c": (0, -0.2, 1.065), "r": (0.105, 0.2, 0.003), "col": dk, "a": 0.8, "soft": 0.4},
        {"c": (0.12, -0.2, 1.0), "r": (0.003, 0.2, 0.07), "rot": (0, -0.35, 0), "col": dk, "a": 0.8, "soft": 0.4},
        {"c": (-0.12, -0.2, 1.0), "r": (0.003, 0.2, 0.07), "rot": (0, 0.35, 0), "col": dk, "a": 0.8, "soft": 0.4},
        {"c": (0, -0.2, 1.0), "r": (0.13, 0.2, 0.07), "col": dk, "a": 0.12, "soft": 0.1},
    ], **kw)
    B.neck()
    B.pelvis(paint("seat", (0.045, 0.095, 0.22), weave=0.3, period=0.0035, wear=0.2))
    B.garment("hoodie", hm, 0.875, z1=1.478, off=0.016, closed=True, flare=0.008, ns=24,
              wr=lambda a, z: 0.004 * math.sin(z * 44 + 2.2 * math.sin(a * 3)) * bump(z, 1.0, 0.10) - 0.008 * bump(z, 0.88, 0.02) + 0.006 * bump(z, 0.94, 0.03))
    # the hood's neck: a soft roll round the throat, and the drawstrings
    k = pk.k
    k.set_part("body")
    NK = pk.Curve([(1.44, 0.105, 0.085, 0.10, 0.012), (1.50, 0.088, 0.082, 0.098, 0.014), (1.57, 0.080, 0.080, 0.10, 0.016)])
    pk.form("hood_neck", NK, paint("hoodn", grey, **kw), [1.455, 1.50, 1.545, 1.575], nseg=14, caps=(False, False), lip=(0, 0.02))
    B.neck_fill(hm, 1.468, 0.016, yoke=0.03)
    cord = paint("cord", (0.5, 0.5, 0.48), rough=0.8)
    for s in (1, -1):
        p0 = B.pt(1.44, s * 0.25, 0.02)
        k.tube("cord", [p0, B.pt(1.38, s * 0.22, 0.02), B.pt(1.30, s * 0.20, 0.02), B.pt(1.25 + 0.02 * s, s * 0.20, 0.019)], 0.003, cord, segs=4)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, grey, [zband(0.822, 0.86, dk, a=0.5, soft=0.15)], **kw)
        B.arm(s, sl, off=0.010, wr_amt=1.3)
        B.leg(s, jeans_mat("jeans%d" % s, s * HIP_X, base=(0.05, 0.085, 0.17), fade=0.6), lw=1.06)
    trainers(B, (0.70, 0.70, 0.68), flash=(0.02, 0.02, 0.02), toe=(0.4, 0.4, 0.4))
    return finish("hoodie")


def denim():
    """Denim jacket open over a white T-shirt, black jeans."""
    H = pk.Head("wiry", BROWN, H_BLACK, crop="short", stubble=0.5, tash=None, iris=(0.07, 0.035, 0.015), blush=0.12, eye_shadow=0.35, lip=mixc(BROWN, (0.30, 0.09, 0.08), 0.5))
    B = pk.Body(H.skin, sh=0.99, waist=0.97, depth=0.96, limb=0.97)
    H.build(lambda: pk.style("curtains", hair_mat(H_BLACK, 0.3), line=pk.LINE_CROP, top=0.090))
    blue = (0.060, 0.125, 0.27)
    pale = mixc(blue, (0.45, 0.52, 0.62), 0.6)
    tan = (0.50, 0.33, 0.12)
    seams = []
    for s in (1, -1):
        seams += [
            {"c": (s * 0.10, -0.2, 1.285), "r": (0.045, 0.2, 0.0035), "col": mulc(blue, 0.45), "a": 0.85, "soft": 0.4},        # pocket flap
            {"c": (s * 0.10, -0.2, 1.262), "r": (0.045, 0.2, 0.022), "col": mulc(blue, 0.5), "a": 0.25, "soft": 0.15},
            {"c": (s * 0.10, -0.2, 1.268), "r": (0.006, 0.2, 0.006), "col": (0.55, 0.42, 0.22), "a": 1.0, "soft": 0.3},        # flap button
            {"c": (s * 0.075, -0.2, 1.10), "r": (0.0025, 0.2, 0.15), "rot": (0, -s * 0.12, 0), "col": tan, "a": 0.55, "soft": 0.5},  # front seams
            {"c": (s * 0.125, 0.2, 1.15), "r": (0.0025, 0.2, 0.2), "rot": (0, s * 0.10, 0), "col": tan, "a": 0.55, "soft": 0.5},
        ]
    jm = paint("denim", blue, seams + [
        zband(0.925, 0.965, mulc(blue, 0.6), a=0.6, soft=0.12), zband(0.962, 0.966, tan, a=0.6, soft=0.5),
        zband(1.335, 1.340, tan, a=0.55, soft=0.5),
        {"c": (0, 0.1, 1.2), "r": (0.14, 0.12, 0.2), "col": pale, "a": 0.35, "soft": 1.0},
        {"c": (0, -0.1, 1.15), "r": (0.2, 0.12, 0.2), "col": pale, "a": 0.25, "soft": 1.0},
    ], weave=0.30, period=0.0035, wear=0.2, rough=0.9)
    B.neck()
    blackj = (0.020, 0.020, 0.024)
    B.pelvis(paint("seat", blackj, weave=0.25, period=0.0035, wear=0.2))
    tee = paint("tee", WHITE, [zband(1.462, 1.478, mulc(WHITE, 0.8), a=0.7, soft=0.3)], weave=0.05, period=0.003, wear=0.06)
    B.under(tee, z0=0.95, keep=lambda a, z: abs(wrap(a)) < 0.75 or z > 1.36, off=0.003)
    v = lambda z: 0.34 + 0.08 * bump(z, 1.2, 0.2) + (0.30 * ((z - 1.36) / 0.10) ** 1.2 if z > 1.36 else 0.0)
    B.garment("jacket", jm, 0.925, off=0.015, a0=v, flare=0.004, ns=20,
              wr=lambda a, z: 0.003 * math.sin(z * 50 + 2.0 * math.sin(a * 3)) * bump(z, 1.05, 0.10))
    B.fold_collar(paint("dcollar", blue, [zband(1.44, 1.60, pale, a=0.2, soft=1.0)], weave=0.30, period=0.0035, wear=0.2), ztop=1.505, leaf=0.05, gap=0.55, off=0.014, edge_off=0.022, point=0.03)
    k = pk.k
    k.set_part("body")
    brass = paint("brass", (0.55, 0.42, 0.22), rough=0.3)
    for z in (0.945, 1.03, 1.115, 1.20, 1.285):
        k.lathe("stud", [(0.0, 0.003), (0.006, 0.002), (0.007, 0.0)], B.pt(z, v(z) + 0.05, 0.0165), brass, rot=(PI / 2, 0, 0.3), segs=6)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, blue, [zband(0.822, 0.862, mulc(blue, 0.6), a=0.6, soft=0.12), zband(0.86, 0.864, tan, a=0.6, soft=0.5),
                                          {"c": (s * SH_X, 0.05, 1.08), "r": (0.05, 0.05, 0.08), "col": pale, "a": 0.4, "soft": 1.0}], weave=0.30, period=0.0035, wear=0.2, rough=0.9)
        B.arm(s, sl, off=0.009)
        B.leg(s, jeans_mat("jeans%d" % s, s * HIP_X, base=blackj, fade=0.12), lw=1.0)
    boots(B, (0.03, 0.028, 0.028), top=0.17, toe_scuff=0.25)
    return finish("denim")


# ---- police -------------------------------------------------------------------------------------
POLICE_BLACK = (0.012, 0.013, 0.018)


def police_legs(B, lw=1.03):
    for s in (1, -1):
        lg = paint("leg%d" % s, POLICE_BLACK, weave=0.25, period=0.004, wear=0.12)
        B.leg(s, lg, lw=lw, crease=0.0035)
    boots(B, (0.014, 0.014, 0.016), top=0.19, toe_scuff=0.3)


def kit_belt(B, off, z=0.975):
    """Black duty belt with a buckle, pouches, cuffs and a baton ring (body part)."""
    k = pk.k
    k.set_part("body")
    leather = paint("kit", (0.014, 0.014, 0.015), mottle=0.2, mottle_scale=60.0, rough=0.45)
    silver = paint("silver", SILVER, mottle=0.1, rough=0.3)
    pk.form("belt", B.T, leather, [z - 0.022, z + 0.022], nseg=20, off=off, p=pk.TP, caps=(False, False), lip=(0.008, 0.008))
    p = B.pt(z, 0, off)
    k.box("buckle", (0.05, 0.008, 0.04), (0, p.y - 0.003, z), silver, bevel=0.003)
    for a, size in ((0.75, (0.06, 0.035, 0.085)), (-0.8, (0.075, 0.03, 0.065)), (-2.2, (0.06, 0.035, 0.08)), (2.45, (0.05, 0.03, 0.10))):
        q = B.pt(z, a, off + size[1] / 2)
        k.box("pouch", size, (q.x, q.y, z - 0.012), leather, rot=(0, 0, math.atan2(q.x, -q.y) if abs(a) < 1.6 else math.atan2(-q.x, q.y)), bevel=0.006)
    q = B.pt(z, 1.62, off + 0.02)
    k.rigid(k.cyl("baton", 0.014, 0.30, (q.x, q.y, z - 0.10), leather, segs=8))
    k.rigid(k.cyl("baton_grip", 0.017, 0.05, (q.x, q.y, z + 0.06), leather, segs=8))


def radio(B, off, s=1):
    """Personal radio clipped high on the chest, with its aerial and a curly lead."""
    k = pk.k
    k.set_part("body")
    blk = paint("radio", (0.016, 0.016, 0.018), [zband(1.375, 1.39, (0.08, 0.08, 0.085), a=0.9, soft=0.3)], mottle=0.1, rough=0.4)
    p = B.pt(1.345, s * 0.50, off + 0.014)
    rz = math.atan2(p.x, -p.y) * 0.8
    k.box("radio", (0.042, 0.026, 0.085), p, blk, rot=(0.12, 0, rz), bevel=0.004)
    k.cyl("aerial", 0.004, 0.07, (p.x + s * 0.012, p.y + 0.012, p.z + 0.075), blk, segs=5)
    k.cyl("knob", 0.006, 0.014, (p.x - s * 0.01, p.y + 0.004, p.z + 0.048), blk, segs=6)
    k.tube("lead", [p + Vector((0, -0.006, -0.04)), B.pt(1.22, s * 0.62, off + 0.012), B.pt(1.10, s * 0.9, off + 0.008), B.pt(1.0, s * 1.2, off + 0.004)], 0.0035, blk, segs=4)


def epaulettes(B, mat, z=1.458, digits=True):
    k = pk.k
    k.set_part("body")
    silver = paint("epsilver", SILVER, rough=0.3)
    for s in (1, -1):
        k.box("epaulette", (0.085, 0.048, 0.008), (s * 0.150, 0.006, z), mat, rot=(0, s * 0.42, 0), bevel=0.002)
        if digits:
            for i in range(3):
                k.box("epnum", (0.008, 0.012, 0.004), (s * (0.150 + (i - 1) * 0.014), 0.006, z + 0.0055 - (i - 1) * 0.006 * 1.0 * (1 if s > 0 else 1)), silver, rot=(0, s * 0.42, 0))


def shirt_and_tie(B, keep_z=1.26):
    k = pk.k
    white = paint("shirt", (0.72, 0.72, 0.70), weave=0.05, period=0.003, wear=0.05)
    B.under(white, keep=lambda a, z: z > keep_z and (abs(wrap(a)) < 0.9 or z > 1.42), off=0.002)
    B.fold_collar(white, ztop=1.512, leaf=0.026, gap=0.16, off=0.007, edge_off=0.009, point=0.016)
    k.set_part("body")
    black = paint("tie", (0.012, 0.012, 0.014), weave=0.2, period=0.002)

    def tie(a, b, inset):
        z = lerp(keep_z, 1.468, b)
        w = 0.020 + 0.012 * (1 - b) if b < 0.86 else 0.016
        p = B.pt(z, 0.0, 0.0065 + (0.006 if b >= 0.86 else 0.0))
        return Vector((p.x + (a * 2 - 1) * w, p.y - 0.002 * math.sin(a * PI), z))
    pk.surface("tie", tie, 2, 7, black, (0, 0, 1.35))


def custodian_helmet(hair=None):
    hm = paint("helmet", (0.010, 0.011, 0.016), weave=0.25, period=0.003, wear=0.1, rough=0.8)
    band = paint("hband", (0.006, 0.006, 0.008), rough=0.4)
    silver = paint("hsilver", (0.70, 0.71, 0.72), mottle=0.12, mottle_scale=200.0, rough=0.3)
    pk.custodian(hm, band, silver)
    if hair is not None:
        pk.style("under", hair_mat(hair, 0.3), hat="helmet", length=0.016)


def bobby_hivis(H=None, name="bobby_hivis"):
    """Beat constable: custodian helmet, white shirt and black tie under a hi-vis yellow jacket."""
    H = H or pk.Head("bloke", FAIR, H_BROWN, crop="short", stubble=0.2, iris=(0.14, 0.20, 0.26), blush=0.3, wrinkles=0.3)
    B = pk.Body(H.skin, sh=1.02, waist=1.04, depth=1.03, belly=0.015, limb=1.02, neck=1.06)
    H.build(lambda: custodian_helmet(H.hair))
    yellow = (0.72, 0.80, 0.03)
    jm = paint("hivis", yellow, hivis_layers(yellow)[:-1], weave=0.08, period=0.003, wear=0.08, rough=0.6)
    B.neck()
    B.pelvis(paint("seat", POLICE_BLACK, weave=0.25, period=0.004))
    shirt_and_tie(B, keep_z=1.27)
    v = lambda z: 0.0 if z < 1.29 else 0.50 * ((z - 1.29) / 0.17) ** 1.1
    B.garment("hivis", jm, 0.86, off=0.018, a0=v, flare=0.012,
              wr=lambda a, z: 0.004 * math.sin(z * 40 + 2.0 * math.sin(a * 3)) * bump(z, 0.98, 0.10))
    B.fold_collar(paint("jcollar", mulc(yellow, 0.9), weave=0.08, period=0.003), ztop=1.50, leaf=0.05, gap=0.55, off=0.018, edge_off=0.026, point=0.03)
    epaulettes(B, paint("ep", POLICE_BLACK, weave=0.2), z=1.468)
    radio(B, 0.018)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, yellow, [zband(0.90, 0.95, REFLECT, soft=0.06, dr=-0.35, h=0.25), zband(1.14, 1.19, REFLECT, soft=0.06, dr=-0.35, h=0.25), zband(0.82, 0.84, mulc(yellow, 0.4), a=0.8)], weave=0.08, period=0.003, wear=0.08, rough=0.6)
        B.arm(s, sl, off=0.012)
    police_legs(B)
    return finish(name)


def bobby_jumper():
    """Beat constable in a dark NATO jumper: ribbed knit, cloth patches on shoulders and elbows."""
    H = pk.Head("wiry", PALE, H_GINGER, crop="short", stubble=0.15, iris=BLUE_EYE, blush=0.3, wrinkles=0.4, brow=mixc(H_GINGER, PALE, 0.2))
    B = pk.Body(H.skin, sh=1.0, waist=1.0, depth=1.0, limb=1.0)
    H.build(lambda: custodian_helmet(H.hair))
    navy = (0.012, 0.016, 0.034)
    rib = [dict(axis="x", period=0.007, duty=0.45, col=(0, 0, 0), a=0.45)]
    patch = mulc(navy, 0.55)
    jm = paint("jumper", navy, [zband(1.405, 1.60, patch, soft=0.03), zband(0.93, 0.975, mulc(navy, 0.6), a=0.7, soft=0.1)], stripes=rib, weave=0.3, period=0.004, wear=0.1, rough=0.95)
    B.neck()
    B.pelvis(paint("seat", POLICE_BLACK, weave=0.25, period=0.004))
    shirt_and_tie(B, keep_z=1.30)
    v = lambda z: 0.0 if z < 1.33 else 0.42 * ((z - 1.33) / 0.13) ** 1.0
    B.garment("jumper", jm, 0.93, off=0.012, a0=v, flare=0.0, yoke=0.026,
              wr=lambda a, z: 0.003 * math.sin(z * 50 + 2.0 * math.sin(a * 3)) * bump(z, 1.02, 0.08) - 0.004 * bump(z, 0.94, 0.02))
    epaulettes(B, paint("ep", POLICE_BLACK, weave=0.2), z=1.462)
    B.neck_fill(jm, 1.458, 0.012, yoke=0.026, gap=0.47)
    radio(B, 0.012)
    kit_belt(B, 0.016)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, navy, [{"c": (s * SH_X, 0.06, 1.075), "r": (0.07, 0.05, 0.085), "col": patch, "a": 1.0, "soft": 0.06},
                                          zband(0.822, 0.87, mulc(navy, 0.6), a=0.7, soft=0.1)], stripes=[dict(axis="y", period=0.007, duty=0.45, col=(0, 0, 0), a=0.45)], weave=0.3, period=0.004, wear=0.1, rough=0.95)
        B.arm(s, sl, off=0.007)
    police_legs(B)
    return finish("bobby_jumper")


def armed():
    """Armed-response officer: dark overalls, body armour, ballistic helmet, gloves."""
    H = pk.Head("bloke", TAN, H_DARK, crop="short", stubble=0.5, iris=(0.10, 0.07, 0.04), blush=0.2, wrinkles=0.3)
    B = pk.Body(H.skin, sh=1.03, waist=1.06, depth=1.05, chest=0.008, limb=1.05, neck=1.1)
    navy = (0.014, 0.018, 0.032)
    hel = paint("bhel", (0.016, 0.020, 0.034), [zband(1.60, 1.90, (0.05, 0.055, 0.07), a=0.25, soft=1.0)], mottle=0.12, mottle_scale=120.0, rough=0.5)
    trim = paint("btrim", (0.008, 0.008, 0.010), rough=0.5)
    H.build(lambda: (pk.ballistic_helmet(hel, trim), pk.style("under", hair_mat(H_DARK, 0.3), hat="ballistic", length=0.012)))
    k = pk.k
    kw = dict(weave=0.2, period=0.0035, wear=0.14, rough=0.85)
    ov = paint("overall", navy, [zband(0.955, 0.995, (0.006, 0.006, 0.008), soft=0.08)], **kw)
    B.neck()
    B.pelvis(paint("seat", navy, **kw))
    B.garment("overall", ov, 0.95, z1=1.478, off=0.008, closed=True, yoke=0.026, ns=20)
    B.stand_collar(paint("ocollar", navy, **kw), top=1.522, gap=0.20, off=0.012)
    # body armour: a stiff vest front and back, shoulder straps, pouches, lettering patches
    vest = paint("vest", (0.010, 0.011, 0.015), [zband(1.10, 1.105, (0.03, 0.03, 0.035), a=0.8, soft=0.5), zband(1.18, 1.185, (0.03, 0.03, 0.035), a=0.8, soft=0.5)],
                 weave=0.35, period=0.005, wear=0.1, rough=0.9)
    B.garment("vest", vest, 1.02, z1=1.425, off=0.034, closed=True, yoke=0.0, ns=20, zs=[1.06, 1.15, 1.25, 1.33, 1.39], lip=0.028)
    for s in (1, -1):
        k.box("vstrap", (0.06, 0.11, 0.012), (s * 0.115, 0.004, 1.462), vest, rot=(0, s * 0.30, 0), bevel=0.003)
    white = paint("letter", (0.75, 0.75, 0.73), rough=0.7)
    patchm = paint("patch", (0.004, 0.004, 0.006), rough=0.7)
    pf = B.pt(1.30, 0, 0.036)
    k.box("patch_f", (0.15, 0.006, 0.048), (0, pf.y - 0.002, 1.30), patchm)
    pk.text_mesh("police_f", "POLICE", white, (0, pf.y - 0.0055, 1.285), 0.036)
    pb = B.pt(1.27, PI, 0.036)
    k.box("patch_b", (0.24, 0.006, 0.075), (0, pb.y + 0.002, 1.27), patchm)
    pk.text_mesh("police_b", "POLICE", white, (0, pb.y + 0.0055, 1.247), 0.058, rot=(PI / 2, 0, PI))
    for a, size in ((0.55, (0.075, 0.035, 0.10)), (-0.55, (0.075, 0.035, 0.10)), (0.0, (0.06, 0.03, 0.08))):
        q = B.pt(1.10, a, 0.034 + size[1] / 2)
        k.box("vpouch", size, (q.x, q.y, 1.105), vest, rot=(0, 0, math.atan2(q.x, -q.y)), bevel=0.006)
    radio(B, 0.036, s=1)
    kit_belt(B, 0.012, z=0.975)
    gl = paint("glove", (0.012, 0.012, 0.014), mottle=0.15, mottle_scale=80.0, rough=0.6)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, navy, [{"c": (s * SH_X, 0.05, 1.075), "r": (0.07, 0.05, 0.07), "col": mulc(navy, 0.5), "a": 1.0, "soft": 0.06}], **kw)
        B.arm(s, sl, off=0.008, glove=gl, fist=(s < 0))
        lg = paint("leg%d" % s, navy, [{"c": (s * HIP_X, -0.08, 0.41), "r": (0.07, 0.06, 0.075), "col": mulc(navy, 0.5), "a": 1.0, "soft": 0.06},
                                       {"c": (s * (HIP_X + 0.1), 0, 0.62), "r": (0.1, 0.05, 0.06), "col": mulc(navy, 0.6), "a": 0.9, "soft": 0.08}], **kw)
        B.leg(s, lg, lw=1.07, hem_z=0.11)
    # thigh holster on the right
    k.set_part("thigh_r", (-HIP_X, 0, HIP_Z))
    hol = paint("holster", (0.010, 0.010, 0.012), mottle=0.15, rough=0.5)
    k.rigid(k.box("holster", (0.035, 0.085, 0.16), (-HIP_X - 0.105, 0.0, 0.66), hol, rot=(0.15, 0, 0), bevel=0.008))
    k.rigid(k.box("holster_grip", (0.026, 0.045, 0.06), (-HIP_X - 0.105, 0.03, 0.765), hol, rot=(0.5, 0, 0), bevel=0.006))
    boots(B, (0.014, 0.014, 0.016), top=0.24, toe_scuff=0.3)
    return finish("armed")


# ---- the named cast (docs/STORY.md, story/cast.txt) ---------------------------------------------
# Each has a face of their own (person_kit.HEADS) and clothes that say who they are. Written to
# the representation rules of docs/STORY.md section 2: specific, ordinary, dignified people.
OLIVE = (0.41, 0.255, 0.165)
OLIVE_OLD = (0.35, 0.205, 0.13)
H_WHITE = (0.58, 0.57, 0.55)
H_SET = (0.46, 0.45, 0.44)


def buttons(B, zs, a, off, col=(0.03, 0.025, 0.02), r=0.0055):
    k = pk.k
    k.set_part("body")
    m = paint("btn", col, mottle=0.1, rough=0.35)
    for z in zs:
        k.lathe("button", [(0.0, 0.0022), (r, 0.0014), (r, 0.0)], B.pt(z, a, off), m, rot=(PI / 2, 0, 0), segs=8)


def abraham():
    """Abraham, the Puro: an old Romani man, a horse-dealer in his day. A soft felt hat, a brown
    tweed jacket over a dark waistcoat and a collared shirt, a knotted neckerchief, dark
    trousers, brown boots."""
    H = pk.Head("abraham", OLIVE_OLD, H_WHITE, weather=0.8, crop="receding", stubble=0.35, stubble_col=(0.55, 0.54, 0.52), iris=(0.10, 0.06, 0.03), blush=0.18, wrinkles=1.15,
                brow=(0.34, 0.33, 0.31), brow_w=1.25, eye_open=0.86, lip_a=0.4, eye_shadow=0.5)
    B = pk.Body(H.skin, sh=0.98, waist=1.02, hip=1.0, depth=1.0, belly=0.02, limb=0.97, neck=0.98)
    felt = paint("felt", (0.045, 0.040, 0.034), weave=0.05, period=0.002, mottle=0.12, mottle_scale=60.0, wear=0.2, rough=0.85)
    band = paint("hband", (0.012, 0.010, 0.009), weave=0.2, period=0.0015, rough=0.6)
    def extras():
        pk.trilby(felt, band)
        white = hair_mat(H_WHITE, 0.45)
        pk.style("under", white, line=pk.LINE_HIGH, hat="trilby", count=70, length=0.040)
        pk.brows(hair_mat((0.62, 0.61, 0.58), 0.3), bushy=1.4, spread=1.05)
    H.build(extras)
    k = pk.k
    brown = (0.13, 0.085, 0.05)
    tw = k.mat_cloth("jtweed", brown, weave=0.40, period=0.0045, fleck=(0.26, 0.20, 0.12), fleck_amt=0.45, check=(0.06, 0.035, 0.02), check_period=0.06, check_amt=0.3, wear=0.2)
    wc = paint("waistcoat", (0.030, 0.030, 0.034), weave=0.3, period=0.004, wear=0.15, rough=0.8)
    shirt = paint("shirt", (0.55, 0.53, 0.47), stripes=[dict(axis="x", period=0.012, duty=0.12, col=(0.30, 0.32, 0.40), a=0.5)], weave=0.05, period=0.003, wear=0.1)
    B.neck()
    trous = (0.035, 0.033, 0.035)
    B.pelvis(paint("seat", trous, weave=0.3, period=0.004, wear=0.18))
    # the shirt shows in the waistcoat's V, which opens from 1.27 up: it must reach below that
    # (`keep` is asked at the middle of each band of the under-layer, and the band across the V's
    # foot runs 1.24-1.33), or the V's foot is a hole onto whatever is behind him
    B.under(shirt, keep=lambda a, z: z > 1.18 and (abs(wrap(a)) < 0.9 or z > 1.42), off=0.002)
    B.fold_collar(shirt, ztop=1.512, leaf=0.028, gap=0.22, off=0.007, edge_off=0.010, point=0.018)
    vw = lambda z: 0.0 if z < 1.27 else 0.40 * ((z - 1.27) / 0.18) ** 1.1
    B.garment("waistcoat", wc, 0.93, off=0.009, a0=vw, flare=0.004, yoke=0.0)
    buttons(B, (1.00, 1.06, 1.12, 1.18, 1.24), 0.0, 0.012)
    vj = lambda z: 0.30 + 0.05 * bump(z, 1.1, 0.2) + (0.32 * ((z - 1.30) / 0.15) ** 1.1 if z > 1.30 else 0.0)
    B.garment("jacket", tw, 0.80, off=0.020, a0=vj, flare=0.016, yoke=0.026, hang=0.90,
              wr=lambda a, z: 0.004 * math.sin(z * 40 + 2.0 * math.sin(a * 3)) * bump(z, 1.0, 0.12))
    B.skirts(tw, z0=0.70, z1=0.84, off=0.021, flare=0.02, hang=0.90)
    B.fold_collar(k.mat_cloth("jcollar", brown, weave=0.40, period=0.0045, fleck=(0.26, 0.20, 0.12), fleck_amt=0.45, wear=0.2), ztop=1.50, leaf=0.055, gap=0.55, off=0.021, edge_off=0.028, point=0.04)
    # the neckerchief: a dark green silk knotted at the throat, the ends tucked in
    k.set_part("body")
    kf = paint("kerchief", (0.025, 0.11, 0.07), [{"c": (0, 0, 1.45), "r": (1, 1, 1), "col": (0.62, 0.56, 0.40), "a": 0.85, "soft": 1.0, "noise": 260.0, "thresh": 0.72, "width": 0.015}],
               weave=0.12, period=0.003, mottle=0.12, mottle_scale=40.0, rough=0.5)
    ring = [pk.fpt(B.NK, 1.488 - 0.010 * max(math.cos(a), 0.0), a, 0.007) for a in [i / 14 * 2 * PI for i in range(15)]]
    k.tube("kerchief", ring, 0.0065, kf, segs=6)
    kn = pk.fpt(B.NK, 1.476, 0.0, 0.013)
    pk.hair_blob("knot", kf, [("e", tuple(kn), (0.013, 0.010, 0.011)), ("c", tuple(kn), tuple(kn + Vector((0.016, -0.004, -0.040))), 0.008, 0.005),
                              ("c", tuple(kn), tuple(kn + Vector((-0.012, -0.006, -0.044))), 0.008, 0.005)], tris=200, voxel=0.0025, smooth=3)
    for s in (1, -1):
        sl = k.mat_cloth("sleeve%d" % s, brown, weave=0.40, period=0.0045, fleck=(0.26, 0.20, 0.12), fleck_amt=0.45, check=(0.06, 0.035, 0.02), check_period=0.06, check_amt=0.3, wear=0.2)
        B.arm(s, sl, off=0.012)
        B.leg(s, paint("leg%d" % s, trous, weave=0.3, period=0.004, wear=0.18), lw=1.06, crease=0.003)
    boots(B, (0.20, 0.10, 0.045), top=0.17, toe_scuff=0.35)
    return finish("abraham")


def sophi():
    """Sophi, Abraham's daughter, late twenties: dark hair drawn back from a side parting into a
    low bun, a strand loose at the temple; a navy cotton work jacket open over a grey jumper,
    jeans, short brown boots."""
    H = pk.Head("sophi", OLIVE, H_BLACK, crop="full", crop_a=0.92, iris=(0.07, 0.04, 0.02), blush=0.30, lip=(0.42, 0.12, 0.13), lip_a=0.85, liner=0.45,
                brow=(0.03, 0.02, 0.016), brow_w=0.5, brow_z=0.004, brow_arch=0.09, eye_shadow=-0.3)
    B = pk.Body(H.skin, **FEMALE)
    k = pk.k

    def extras():
        hm = hair_mat(mixc(H_BLACK, H_BROWN, 0.4), 0.45)
        pk.style("bun", hm, line=pk.LINE_WOMAN, bun=(0, 0.110, 1.640), part=0.024, strand=(0.062, -0.034, 1.694))
        k.lathe("tie", [(0.018 + 0.004 * math.cos(t), 0.004 * math.sin(t)) for t in [i / 6 * 2 * PI for i in range(6)]], (0, 0.096, 1.640), paint("hairtie", (0.02, 0.02, 0.02)), rot=(-PI / 2, 0, 0), segs=10, closed=True)
    H.build(extras)
    navy = (0.025, 0.035, 0.07)
    jk = paint("jacket", navy, [zband(0.90, 0.93, mulc(navy, 0.55), a=0.7, soft=0.2),
                               {"c": (0.10, -0.2, 1.02), "r": (0.05, 0.2, 0.003), "col": mulc(navy, 0.4), "a": 0.8, "soft": 0.4},
                               {"c": (-0.10, -0.2, 1.02), "r": (0.05, 0.2, 0.003), "col": mulc(navy, 0.4), "a": 0.8, "soft": 0.4}],
               weave=0.25, period=0.0035, wear=0.22, rough=0.85)
    jumper = paint("jumper", (0.22, 0.21, 0.20), stripes=[dict(axis="x", period=0.006, duty=0.4, col=(0.1, 0.1, 0.1), a=0.3)], weave=0.3, period=0.004, wear=0.1, rough=0.95)
    B.neck()
    B.pelvis(paint("seat", (0.05, 0.08, 0.16), weave=0.3, period=0.0035, wear=0.2))
    B.under(jumper, z0=0.93, keep=lambda a, z: abs(wrap(a)) < 0.7 or z > 1.40, off=0.004)
    B.stand_collar(jumper, top=1.52, gap=0.06, off=0.006, base_off=0.004, rim=0.004)
    v = lambda z: 0.26 + 0.06 * bump(z, 1.15, 0.2) + (0.30 * ((z - 1.33) / 0.12) ** 1.2 if z > 1.33 else 0.0)
    B.garment("jacket", jk, 0.90, off=0.016, a0=v, flare=0.006, ns=20,
              wr=lambda a, z: 0.003 * math.sin(z * 50 + 2.0 * math.sin(a * 3)) * bump(z, 1.05, 0.10))
    B.fold_collar(paint("jcollar", (0.10, 0.07, 0.04), weave=0.3, period=0.002, rough=0.7), ztop=1.50, leaf=0.045, gap=0.55, off=0.016, edge_off=0.022, point=0.03)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, navy, [zband(0.822, 0.85, mulc(navy, 0.55), a=0.7, soft=0.2)], weave=0.25, period=0.0035, wear=0.22, rough=0.85)
        B.arm(s, sl, off=0.010)
        B.leg(s, jeans_mat("jeans%d" % s, s * HIP_X, base=(0.05, 0.085, 0.17), fade=0.45), kind="slim", lw=1.04)
    boots(B, (0.16, 0.08, 0.035), top=0.15, toe_scuff=0.3)
    return finish("sophi")


def maureen():
    """Maureen, a neighbour on the Garth: sixties, grey hair set in soft curls, a lilac cardigan
    over a print blouse, slate slacks, flat shoes."""
    H = pk.Head("maureen", PALE, H_SET, crop="full", crop_a=0.9, iris=BLUE_EYE, blush=0.42, lip=(0.42, 0.12, 0.14), lip_a=0.6, wrinkles=0.9, brow=(0.28, 0.25, 0.22), brow_w=0.55,
                brow_z=0.003, brow_arch=0.07, eye_shadow=-0.1, eye_open=0.92)
    fm = dict(FEMALE)
    fm.update(waist=1.0, hip=1.10, depth=0.98, limb=0.92, bust=0.03, belly=0.02, seat=0.01)
    B = pk.Body(H.skin, **fm)
    k = pk.k

    def extras():
        hm = hair_mat(H_SET, 0.2)
        # a soft set: curls all over a close layer, the outline broken by them
        pk.style("curls", hm, line=pk.LINE_WOMAN, count=100, length=0.032, curl=150.0)
    H.build(extras)
    lilac = (0.30, 0.20, 0.36)
    card = paint("cardigan", lilac, [zband(0.86, 0.90, mulc(lilac, 0.7), a=0.7, soft=0.1)], stripes=[dict(axis="x", period=0.006, duty=0.4, col=(0.0, 0.0, 0.0), a=0.3)],
                 weave=0.3, period=0.004, wear=0.12, rough=0.95)
    blouse = paint("blouse", (0.62, 0.60, 0.55), [{"c": (0, 0, 1.3), "r": (1, 1, 1), "col": (0.22, 0.30, 0.45), "a": 0.8, "soft": 1.0, "noise": 120.0, "thresh": 0.62, "width": 0.04}], weave=0.05)
    B.neck()
    slate = (0.07, 0.075, 0.085)
    B.pelvis(paint("seat", slate, weave=0.25, period=0.004, wear=0.1))
    # (the cardigan's fronts stand a little apart all the way down between the buttons, so the
    # blouse is kept down the front from the waist, not only in the V)
    B.under(blouse, keep=lambda a, z: abs(wrap(a)) < 0.8 or z > 1.42, off=0.003)
    B.fold_collar(blouse, ztop=1.505, leaf=0.034, gap=0.30, off=0.008, edge_off=0.012, point=0.03)
    v = lambda z: 0.04 if z < 1.24 else 0.04 + 0.42 * ((z - 1.24) / 0.22) ** 1.0
    B.garment("cardigan", card, 0.86, off=0.014, a0=v, flare=0.016, yoke=0.02,
              wr=lambda a, z: 0.003 * math.sin(z * 45 + 2.0 * math.sin(a * 3)) * bump(z, 1.0, 0.12))
    buttons(B, (0.92, 1.0, 1.08, 1.16, 1.22), 0.0, 0.017, col=(0.55, 0.50, 0.55), r=0.006)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, lilac, [zband(0.822, 0.86, mulc(lilac, 0.7), a=0.7, soft=0.1)], stripes=[dict(axis="y", period=0.006, duty=0.4, col=(0, 0, 0), a=0.3)], weave=0.3, period=0.004, rough=0.95)
        B.arm(s, sl, off=0.010)
        B.leg(s, paint("leg%d" % s, slate, weave=0.25, period=0.004, wear=0.1), lw=1.08, crease=0.003)
    sm = paint("sole", (0.03, 0.025, 0.02), rough=0.7)
    for s in (1, -1):
        sh = paint("shoe%d" % s, (0.06, 0.035, 0.025), [zband(0.0, 0.02, (0.02, 0.015, 0.01), soft=0.2)], mottle=0.12, mottle_scale=50.0, rough=0.45)
        B.shoe(s, sh, sm, top=0.10, sole=0.022, heel=0.012, bulk=0.95)
    k.set_part("body")
    return finish("maureen")


def lieutenant():
    """Mallone's man: late twenties, cropped hair, an olive flight jacket zipped half way over a
    black polo shirt, black jeans, boots."""
    H = pk.Head("lieutenant", mixc(SALLOW, RUDDY, 0.3), H_BROWN, crop="short", crop_a=0.9, stubble=0.45, iris=(0.20, 0.24, 0.24), blush=0.25, brow=(0.06, 0.04, 0.025), brow_w=1.1, eye_shadow=0.5)
    B = pk.Body(H.skin, sh=1.04, waist=1.0, depth=1.02, chest=0.006, limb=1.05, neck=1.12)
    # a number-two crop: a thin shell over the painted scalp
    H.build(lambda: pk.style("number2", hair_mat(H_BROWN, 0.15), line=[(0.0, 1.722), (0.45, 1.718), (0.8, 1.706), (1.1, 1.690), (1.6, 1.676), (2.2, 1.652), (PI, 1.640)]))
    olive = (0.06, 0.07, 0.04)
    kw = dict(mottle=0.10, mottle_scale=40.0, wear=0.12, rough=0.45)
    jk = paint("bomber", olive, [{"c": (0, -0.2, 1.15), "r": (0.0035, 0.2, 0.25), "col": SILVER, "a": 0.9, "soft": 0.3},
                                 {"c": (0.09, -0.2, 1.06), "r": (0.04, 0.2, 0.003), "rot": (0, 0.5, 0), "col": mulc(olive, 0.45), "a": 0.8, "soft": 0.4},
                                 {"c": (-0.09, -0.2, 1.06), "r": (0.04, 0.2, 0.003), "rot": (0, -0.5, 0), "col": mulc(olive, 0.45), "a": 0.8, "soft": 0.4}], **kw)
    rib = paint("rib", (0.02, 0.02, 0.018), stripes=[dict(axis="x", period=0.005, duty=0.4, col=(0, 0, 0), a=0.5)], weave=0.3, period=0.004, rough=0.9)
    polo = paint("polo", (0.02, 0.02, 0.022), weave=0.2, period=0.003, wear=0.05)
    B.neck()
    blk = (0.02, 0.02, 0.024)
    B.pelvis(paint("seat", blk, weave=0.25, period=0.0035, wear=0.2))
    # (down to the band across the foot of the jacket's V, 1.24-1.33: the zip opens from 1.30)
    B.under(polo, keep=lambda a, z: z > 1.30 or (z > 1.18 and abs(wrap(a)) < 0.9), off=0.002)
    B.fold_collar(polo, ztop=1.512, leaf=0.026, gap=0.12, off=0.007, edge_off=0.010, point=0.016)
    v = lambda z: 0.0 if z < 1.30 else 0.40 * ((z - 1.30) / 0.15) ** 1.2
    B.garment("bomber", jk, 0.93, off=0.022, a0=v, flare=0.0,
              wr=lambda a, z: 0.005 * math.sin(z * 40 + 2.0 * math.sin(a * 3)) * bump(z, 1.05, 0.10) - 0.010 * bump(z, 0.94, 0.02) + 0.006 * bump(z, 0.99, 0.03))
    B.garment("bomber_hem", rib, 0.90, z1=0.95, off=0.014, closed=True, yoke=0.0, ns=10, zs=[0.90, 0.925, 0.95])
    B.stand_collar(rib, top=1.525, gap=0.40, off=0.022, base_off=0.020)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, olive, [zband(0.80, 0.86, (0.02, 0.02, 0.018), soft=0.06), {"c": (s * (SH_X + 0.04), -0.02, 1.25), "r": (0.02, 0.03, 0.03), "col": mulc(olive, 0.5), "a": 0.8, "soft": 0.3}], **kw)
        B.arm(s, sl, off=0.016, wr_amt=1.3)
        B.leg(s, jeans_mat("jeans%d" % s, s * HIP_X, base=blk, fade=0.1), lw=1.04)
    boots(B, (0.018, 0.016, 0.016), top=0.20, toe_scuff=0.2)
    return finish("lieutenant")


def mallone():
    """Skin and Bone Mallone (heavy-set, decided 2026-11-23; the nickname is ironic): a big, soft,
    heavy man in his fifties who has never missed a dinner. Pale with high colour in a full,
    fleshy face, small eyes and a thin mouth; short greying hair, neatly cut. Broad all through
    and deep in the gut and chest, a thick neck, soft hands. Money, worn quietly and a little
    vainly: a long camel cashmere overcoat open over a charcoal suit whose jacket no longer meets
    over the belly, a good pale blue shirt open at the neck, a gold chain at the throat, a heavy
    gold watch (left wrist) and a gold signet ring (right hand); polished black shoes."""
    hair_c = mixc(H_MOUSE, H_GREY, 0.62)          # pepper going to salt
    H = pk.Head("mallone", (0.47, 0.33, 0.26), hair_c, crop="short", crop_a=0.7, stubble=0.10, stubble_col=(0.32, 0.30, 0.28), iris=(0.20, 0.24, 0.24), blush=0.36,
                wrinkles=0.55, brow=mixc(hair_c, (0.2, 0.16, 0.12), 0.5), brow_w=0.85, eye_open=0.72, lip=(0.44, 0.24, 0.22), lip_a=0.5, eye_shadow=0.55)
    # big all through: wider at the waist and hips than at the shoulders, and deep: the gut and
    # chest go forward, the seat back. The arms hang from the shared skeleton's shoulders, so the
    # flanks take only some of the width (an arm hangs against them, as a heavy man's does) and
    # the rest of it goes forward. Thick limbs, a thick neck, soft hands.
    B = pk.Body(H.skin, sh=1.07, waist=1.16, hip=1.12, depth=1.42, belly=0.165, chest=0.032, seat=0.022, limb=1.30, neck=1.38, hand=1.12, foot=1.06)
    gold = paint("gold", (0.80, 0.55, 0.16), mottle=0.08, mottle_scale=200.0, rough=0.22, surf="metal")

    def extras():
        hm = hair_mat(hair_c, 0.45)
        # short back and sides, a little more on top, from a hairline gone back at the temples
        pk.style("crop", hm, line=pk.LINE_HIGH, count=170, top=0.022, side=0.009, seed=11)
        pk.brows(hair_mat(mixc(hair_c, (0.2, 0.16, 0.12), 0.55), 0.3), bushy=0.45)
    H.build(extras)
    k = pk.k
    camel = (0.30, 0.18, 0.085)
    dk = mulc(camel, 0.55)
    coat_kw = dict(weave=0.10, period=0.0035, mottle=0.06, mottle_scale=50.0, wear=0.04, rough=0.92, surf="cloth")
    cm = paint("overcoat", camel, [{"c": (0.13, -0.3, 0.95), "r": (0.05, 0.3, 0.003), "rot": (0, 0.12, 0), "col": dk, "a": 0.8, "soft": 0.4},      # pocket flaps
                                   {"c": (-0.13, -0.3, 0.95), "r": (0.05, 0.3, 0.003), "rot": (0, -0.12, 0), "col": dk, "a": 0.8, "soft": 0.4},
                                   {"c": (0.11, -0.3, 1.33), "r": (0.032, 0.3, 0.0025), "col": dk, "a": 0.7, "soft": 0.4},                          # breast pocket
                                   {"c": (0, 0.3, 0.62), "r": (0.003, 0.3, 0.22), "col": dk, "a": 0.7, "soft": 0.4}], **coat_kw)                 # back vent
    char = (0.065, 0.066, 0.072)
    suit = paint("suit", char, stripes=[dict(axis="x", period=0.014, duty=0.05, col=(0.16, 0.16, 0.17), a=0.35)], weave=0.2, period=0.003, wear=0.04, surf="cloth")
    # a good shirt: pale blue with a fine white stripe, pulled smooth over the belly, the button
    # stand down the middle
    shirt = paint("shirt", (0.42, 0.47, 0.56), [{"c": (0, -0.3, 1.15), "r": (0.0025, 0.3, 0.30), "col": (0.30, 0.34, 0.42), "a": 0.6, "soft": 0.4}],
                  stripes=[dict(axis="x", period=0.006, duty=0.18, col=(0.62, 0.64, 0.68), a=0.45)], weave=0.05, period=0.003, wear=0.03, surf="cloth")
    B.neck()
    B.pelvis(paint("seat", char, weave=0.2, period=0.003, surf="cloth"))
    B.under(shirt, keep=lambda a, z: z > 0.96, off=0.002)
    buttons(B, (1.02, 1.10, 1.18, 1.26, 1.34), 0.0, 0.005, col=(0.70, 0.70, 0.68), r=0.0045)
    B.fold_collar(shirt, ztop=1.536, leaf=0.046, gap=0.62, off=0.010, edge_off=0.016, point=0.03)
    # the suit jacket, single-breasted and open: it has not met over the belly for years
    vs = lambda z: 0.24 + 0.08 * bump(z, 1.04, 0.12) + (0.30 * ((z - 1.22) / 0.24) ** 1.1 if z > 1.22 else 0.0)
    B.garment("suit", suit, 0.86, off=0.011, a0=vs, flare=0.008, yoke=0.02, hang=0.90,
              wr=lambda a, z: 0.003 * math.sin(z * 40 + 2.0 * math.sin(a * 3)) * bump(z, 1.05, 0.12))
    B.fold_collar(paint("lapel", char, weave=0.2, period=0.003, surf="cloth"), ztop=1.49, leaf=0.075, gap=0.64, off=0.012, edge_off=0.020, point=0.06)
    # the gold chain on his chest, in the open collar
    k.set_part("body")
    ring = []
    for i in range(29):
        a = i / 28 * 2 * PI
        drop = max(math.cos(a), 0.0) ** 2.2
        ring.append(B.pt(1.478 - 0.056 * drop, a, 0.006 + 0.002 * drop))
    k.tube("chain_gold", ring, 0.0026, gold, segs=6)
    # the overcoat: long, heavy, open, and roomy enough to go round him
    vc = lambda z: 0.40 + 0.06 * bump(z, 1.04, 0.14) if z < 1.16 else 0.40 + 0.22 * ((z - 1.16) / 0.30) ** 1.1
    B.garment("overcoat", cm, 0.80, off=0.026, a0=vc, yoke=0.030, hang=0.90, flare=0.012, rim=0.004,
              wr=lambda a, z: 0.004 * math.sin(a * 9 + z * 10) * ss((1.0 - z) / 0.1) + 0.003 * math.sin(z * 30 + 2.0 * math.sin(a * 3)) * bump(z, 1.1, 0.12))
    B.skirts(paint("coatskirt", camel, [{"c": (0, 0.3, 0.62), "r": (0.003, 0.3, 0.22), "col": dk, "a": 0.7, "soft": 0.4}], **coat_kw), z0=0.36, z1=0.84, off=0.026, flare=0.035, hang=0.90)
    B.fold_collar(paint("ocollar", camel, **coat_kw), ztop=1.540, leaf=0.078, gap=0.64, off=0.028, edge_off=0.038, point=0.06)
    buttons(B, (0.90, 1.02, 1.14), vc(1.02) + 0.06, 0.028, col=(0.10, 0.06, 0.03), r=0.009)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, camel, [zband(0.84, 0.846, dk, a=0.7, soft=0.5)], **coat_kw)
        B.arm(s, sl, off=0.016)
        B.leg(s, paint("leg%d" % s, char, weave=0.2, period=0.003, surf="cloth"), lw=1.12, crease=0.003)
    # a heavy gold watch on the left wrist
    cx = pk.SH_X
    k.set_part("fore_l", (cx, 0, pk.ELBOW_Z))
    r = 0.031 * B.limb
    k.rigid(k.lathe("watch_band", [(r + 0.0032 * math.cos(t), 0.0050 * math.sin(t)) for t in [i / 6 * 2 * PI for i in range(6)]], (cx, 0.0, 0.808), gold, segs=14, closed=True))
    k.rigid(k.lathe("watch_face", [(0.0, 0.004), (0.015, 0.003), (0.017, 0.0)], (cx + r + 0.002, 0.0, 0.808), gold, rot=(0, PI / 2, 0), segs=12))
    # a gold signet ring on the third finger of his right hand, its flat face out (the finger as
    # pk.hand_parts builds it: across, length, radius, curl)
    s, Hs = -1, B.hand_s
    K = hwm.HumanSkeleton
    ly, L_, rf, curl = 0.0090, 0.078, 0.0080, 1.15
    A = 0.14 * curl
    d = Vector((-math.sin(A), ly * 2.2 + 0.015, -math.cos(A))).normalized()
    c0 = Vector((0.002, ly, K.KNUCKLE)) + d * L_ * 0.46 * 0.45
    tf = lambda c: Vector((s * pk.SH_X + s * c[0] * Hs, c[1] * Hs, pk.WRIST_Z + c[2] * Hs))
    k.set_part("fng_r", tf((0.002, ly, K.KNUCKLE)))
    rr = rf * Hs * 0.97 + 0.0012
    k.rigid(k.lathe("ring_band", [(rr + 0.0014 * math.cos(t), 0.0022 * math.sin(t)) for t in [i / 6 * 2 * PI for i in range(6)]], tuple(tf(c0)), gold, rot=(0, s * A, 0), segs=12, closed=True))
    k.rigid(k.lathe("ring_face", [(0.0, 0.0024), (0.0050, 0.0020), (0.0058, 0.0)], tuple(tf(c0) + Vector((s * (rr + 0.0010), 0, 0))), gold, rot=(0, s * PI / 2, 0), segs=10))
    sm = paint("sole", (0.012, 0.01, 0.01), rough=0.6)
    for s in (1, -1):
        sh = paint("shoe%d" % s, (0.008, 0.008, 0.009), [{"c": (s * HIP_X, -0.14, 0.05), "r": (0.04, 0.05, 0.03), "col": (0.12, 0.12, 0.13), "a": 0.4, "soft": 1.0}], mottle=0.05, rough=0.2)
        B.shoe(s, sh, sm, top=0.11, sole=0.022, heel=0.024, bulk=1.06)
    k.set_part("body")
    return finish("mallone")


# The named cast who used to wear a townsperson's model (`story/cast.txt` ped:<n>) have their own
# now, so none of them is dressed as a stranger the player has passed in the street.
def lad_one():
    """Mallone's lad (lad-one: he sets the trap alight, grabs Ladjo at the exchange and drops the
    key): early twenties, a bleached number-two crop; a bottle-green and navy cagoule zipped to
    the chin, grey joggers, black trainers."""
    H = pk.Head("lad_one", FAIR, H_BLOND, crop="short", crop_a=0.9, stubble=0.2, iris=BLUE_EYE, blush=0.38, freckles=0.2, eye_shadow=0.4)
    B = pk.Body(H.skin, sh=1.0, waist=0.97, depth=0.98, limb=1.0, neck=1.02)
    H.build(lambda: pk.style("number2", hair_mat(mixc(H_BLOND, WHITE, 0.3), 0.2), line=pk.LINE_CROP))
    green, navy = (0.012, 0.075, 0.035), (0.012, 0.016, 0.055)
    kw = dict(mottle=0.10, mottle_scale=35.0, wear=0.08, rough=0.4)
    top = paint("cagoule", green, [zband(1.24, 1.60, navy, soft=0.02), zband(1.236, 1.244, WHITE, a=0.8, soft=0.3),
                                   {"c": (0, -0.3, 1.2), "r": (0.0035, 0.3, 0.33), "col": SILVER, "a": 0.9, "soft": 0.3},
                                   zband(0.90, 0.93, mulc(green, 0.5), a=0.8, soft=0.15)], **kw)
    B.neck()
    joggers = (0.20, 0.20, 0.21)
    B.pelvis(paint("seat", joggers, weave=0.25, period=0.004, wear=0.15))
    B.garment("cagoule", top, 0.90, off=0.018, a0=lambda z: 0.0, flare=0.006,
              wr=lambda a, z: 0.005 * math.sin(z * 42 + 2.2 * math.sin(a * 3)) * bump(z, 1.02, 0.10) - 0.008 * bump(z, 0.905, 0.02))
    B.stand_collar(paint("ccollar", navy, **kw), top=1.556, gap=0.10, off=0.020, base_off=0.018)
    B.neck_fill(top, 1.450, 0.018, yoke=0.03)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, green, [zband(1.24, 1.60, navy, soft=0.02), zband(0.82, 0.85, mulc(green, 0.5), a=0.8)], **kw)
        B.arm(s, sl, off=0.014, wr_amt=1.3)
        lg = paint("leg%d" % s, joggers, [zband(0.075, 0.11, mulc(joggers, 0.7), a=0.8, soft=0.2)], weave=0.25, period=0.004, wear=0.15)
        B.leg(s, lg, lw=1.08)
    trainers(B, (0.025, 0.025, 0.028), flash=WHITE, sole=(0.08, 0.08, 0.08))
    return finish("lad_one")


def lad_two():
    """Mallone's other lad (lad-two): late twenties, dark hair cut short; a black leather jacket
    open over a burgundy polo shirt, stonewashed jeans, white trainers."""
    H = pk.Head("lad_two", mixc(FAIR, RUDDY, 0.5), H_BROWN, crop="short", crop_a=0.9, stubble=0.55, iris=(0.12, 0.08, 0.04), blush=0.25, eye_shadow=0.5)
    B = pk.Body(H.skin, sh=1.02, waist=0.98, depth=1.0, chest=0.006, limb=1.02, neck=1.04)
    H.build(lambda: pk.style("crop", hair_mat(H_BROWN, 0.3), top=0.028, side=0.010, count=90, seed=7))
    leather = paint("leather", (0.014, 0.012, 0.012), [zband(0.89, 0.93, (0.006, 0.005, 0.005), a=0.8, soft=0.15)], mottle=0.18, mottle_scale=30.0, wear=0.15, rough=0.35, surf="leather")
    polo = paint("polo", (0.20, 0.02, 0.04), weave=0.2, period=0.003, wear=0.05)
    B.neck()
    B.pelvis(paint("seat", (0.10, 0.16, 0.30), weave=0.3, period=0.0035, wear=0.3))
    B.under(polo, keep=lambda a, z: abs(wrap(a)) < 0.9 or z > 1.38, off=0.003)
    B.fold_collar(polo, ztop=1.515, leaf=0.030, gap=0.30, off=0.008, edge_off=0.012, point=0.016)
    v = lambda z: 0.30 + 0.05 * bump(z, 1.15, 0.15) + (0.30 * ((z - 1.32) / 0.14) ** 1.2 if z > 1.32 else 0.0)
    B.garment("leather", leather, 0.89, off=0.017, a0=v, flare=0.004,
              wr=lambda a, z: 0.004 * math.sin(z * 36 + 2.0 * math.sin(a * 3)) * bump(z, 1.05, 0.12))
    B.fold_collar(paint("lcollar", (0.014, 0.012, 0.012), mottle=0.18, mottle_scale=30.0, rough=0.35, surf="leather"), ztop=1.51, leaf=0.06, gap=0.58, off=0.016,
                  edge_off=0.024, point=0.045)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, (0.014, 0.012, 0.012), [zband(0.82, 0.85, (0.006, 0.005, 0.005), a=0.8)], mottle=0.18, mottle_scale=30.0, wear=0.2, rough=0.35, surf="leather")
        B.arm(s, sl, off=0.012, wr_amt=1.5)
        B.leg(s, jeans_mat("jeans%d" % s, s * HIP_X, base=(0.10, 0.16, 0.30), fade=0.9), lw=1.04)
    trainers(B, WHITE, flash=(0.20, 0.02, 0.04))
    return finish("lad_two")


def dealer():
    """The horse-dealer at the fair (beat 6), a gorjer who keeps his word: fifties, weathered and
    ruddy, grey sideburns under a brown check flat cap; a waxed cotton jacket with a corduroy
    collar over a checked shirt, fawn cords, brown dealer boots."""
    H = pk.Head("dealer", RUDDY, H_GREY, weather=0.7, crop="receding", stubble=0.35, stubble_col=(0.38, 0.37, 0.36), iris=(0.14, 0.18, 0.12), blush=0.45, wrinkles=0.8,
                brow=(0.30, 0.29, 0.28), brow_w=1.2)
    B = pk.Body(H.skin, sh=1.03, waist=1.08, hip=1.04, depth=1.06, belly=0.04, limb=1.04, neck=1.08)
    cap = pk.k.mat_cloth("dtweed", (0.16, 0.10, 0.05), weave=0.40, period=0.0045, fleck=(0.30, 0.22, 0.12), fleck_amt=0.4, check=(0.06, 0.04, 0.02), check_period=0.03,
                         check_amt=0.35, wear=0.15)
    H.build(lambda: (pk.flat_cap(cap), pk.style("under", hair_mat(H_GREY, 0.4), line=pk.LINE_HIGH, hat="flat_cap", length=0.020),
                     pk.brows(hair_mat((0.30, 0.29, 0.28), 0.3), bushy=1.0)))
    wax = (0.055, 0.058, 0.035)
    dk = mulc(wax, 0.5)
    jm = paint("wax", wax, [{"c": (0.11, -0.3, 0.97), "r": (0.06, 0.3, 0.035), "col": dk, "a": 0.35, "soft": 0.2},      # big bellows pockets
                            {"c": (-0.11, -0.3, 0.97), "r": (0.06, 0.3, 0.035), "col": dk, "a": 0.35, "soft": 0.2},
                            {"c": (0.11, -0.3, 1.01), "r": (0.065, 0.3, 0.004), "col": dk, "a": 0.9, "soft": 0.4},
                            {"c": (-0.11, -0.3, 1.01), "r": (0.065, 0.3, 0.004), "col": dk, "a": 0.9, "soft": 0.4},
                            {"c": (0, 0, 1.0), "r": (1, 1, 1), "col": (0.12, 0.12, 0.08), "a": 0.35, "soft": 0.5, "noise": 7.0, "thresh": 0.6, "width": 0.1}],   # worn shine
               mottle=0.25, mottle_scale=25.0, wear=0.3, rough=0.32, surf="nylon")
    shirt = paint("shirtc", (0.42, 0.36, 0.26), stripes=[dict(axis="x", period=0.024, duty=0.2, col=(0.12, 0.20, 0.10), a=0.7), dict(axis="z", period=0.024, duty=0.2, col=(0.12, 0.20, 0.10), a=0.7)],
                  weave=0.1)
    B.neck()
    cord = (0.30, 0.22, 0.12)
    B.pelvis(paint("seat", cord, stripes=[dict(axis="x", period=0.004, duty=0.5, col=mulc(cord, 0.75), a=0.6)], weave=0.2))
    B.under(shirt, keep=lambda a, z: z > 1.28 and (abs(wrap(a)) < 0.9 or z > 1.42))
    B.fold_collar(shirt, ztop=1.515, leaf=0.034, gap=0.34, off=0.010, edge_off=0.014, point=0.02)
    v = lambda z: 0.0 if z < 1.30 else 0.44 * ((z - 1.30) / 0.15) ** 1.1
    B.garment("wax", jm, 0.80, off=0.018, a0=v, flare=0.014, hang=0.88,
              wr=lambda a, z: 0.005 * math.sin(z * 34 + 2.4 * math.sin(a * 3)) * bump(z, 1.0, 0.14) + 0.003 * math.sin(a * 8 + z * 12) * ss((0.9 - z) / 0.08))
    B.fold_collar(paint("corduroy", (0.16, 0.08, 0.03), stripes=[dict(axis="z", period=0.004, duty=0.5, col=(0.08, 0.04, 0.015), a=0.6)], weave=0.2), ztop=1.53, leaf=0.05,
                  gap=0.40, off=0.020, edge_off=0.030, point=0.03)
    buttons(B, (0.86, 0.98, 1.10, 1.22), 0.0, 0.020, col=(0.03, 0.025, 0.02), r=0.008)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, wax, [zband(0.82, 0.85, (0.16, 0.08, 0.03), a=0.9, soft=0.2)], mottle=0.25, mottle_scale=25.0, wear=0.3, rough=0.32, surf="nylon")
        B.arm(s, sl, off=0.014, wr_amt=1.4)
        lg = paint("leg%d" % s, cord, stripes=[dict(axis="x", period=0.004, duty=0.5, col=mulc(cord, 0.75), a=0.6)], weave=0.2, wear=0.2)
        B.leg(s, lg, lw=1.06)
    boots(B, (0.13, 0.065, 0.025), top=0.20, toe_scuff=0.4)
    return finish("dealer")


def brenda():
    """Brenda, the stallholder on Skelby market (beat 8): a woman in her fifties, auburn hair
    dyed and set in a short bob; a navy quilted body-warmer over a raspberry fleece, a canvas
    money pouch at her waist, dark slacks, black flat shoes."""
    H = pk.Head("brenda", FAIR, (0.20, 0.06, 0.025), crop="full", crop_a=0.9, iris=(0.10, 0.14, 0.18), blush=0.42, lip=(0.42, 0.10, 0.12), lip_a=0.7, wrinkles=0.55,
                brow=(0.12, 0.06, 0.03), brow_w=0.6, brow_z=0.003, brow_arch=0.05, eye_shadow=-0.2)
    fm = dict(FEMALE)
    fm.update(waist=1.0, hip=1.08, depth=0.98, limb=0.92, bust=0.030, seat=0.010)
    B = pk.Body(H.skin, **fm)
    k = pk.k
    H.build(lambda: pk.style("bob", hair_mat((0.20, 0.06, 0.025), 0.35), line=pk.LINE_WOMAN, jaw=1.615, count=100, seed=4))
    rasp = (0.30, 0.025, 0.08)
    fleece = paint("fleece", rasp, weave=0.3, period=0.004, mottle=0.12, mottle_scale=60.0, rough=0.95)
    navy = (0.014, 0.020, 0.060)
    per = 0.07
    gm = paint("gilet", navy, [{"c": (0, -0.3, 1.15), "r": (0.004, 0.3, 0.36), "col": SILVER, "a": 0.8, "soft": 0.3}],
               stripes=[dict(axis="z", period=per, duty=0.10, col=mulc(navy, 0.4), a=0.85)], mottle=0.08, mottle_scale=40.0, wear=0.06, rough=0.4)
    B.neck()
    slacks = (0.035, 0.035, 0.040)
    B.pelvis(paint("seat", slacks, weave=0.2, period=0.003))
    B.garment("fleece", fleece, 0.88, z1=1.47, off=0.010, closed=True, flare=0.006)
    B.stand_collar(fleece, top=1.535, gap=0.30, off=0.014, base_off=0.012)
    puff = lambda a, z: 0.010 * abs(math.sin(PI * (z - 0.90) / per)) ** 0.6
    B.garment("gilet", gm, 0.90, off=0.022, a0=lambda z: 0.0 if z < 1.30 else 0.30 * ((z - 1.30) / 0.14), wr=puff, yoke=0.03, rim=0.010,
              zs=[0.90 + per * i / 2 for i in range(1, 16) if 0.90 + per * i / 2 < 1.45])
    B.neck_fill(gm, 1.458, 0.022, yoke=0.03, gap=0.36)
    # her float: a canvas money pouch on a belt at the front
    k.set_part("body")
    canvas = paint("bagpouch", (0.20, 0.17, 0.11), [zband(0.96, 0.965, (0.05, 0.04, 0.03), a=0.8)], weave=0.4, period=0.004, wear=0.3, rough=0.9)
    k.rigid(k.box("pouch", (0.20, 0.05, 0.12), tuple(B.pt(0.93, 0.0, 0.045)), canvas, bevel=0.015))
    for s in (1, -1):
        B.arm(s, paint("sleeve%d" % s, rasp, [zband(0.82, 0.85, mulc(rasp, 0.6), a=0.8)], weave=0.3, period=0.004, mottle=0.12, mottle_scale=60.0, rough=0.95), off=0.012)
        B.leg(s, paint("leg%d" % s, slacks, weave=0.2, period=0.003, wear=0.1), lw=1.06, crease=0.003)
    sm = paint("sole", (0.03, 0.025, 0.02), rough=0.7)
    for s in (1, -1):
        B.shoe(s, paint("shoe%d" % s, (0.012, 0.012, 0.014), mottle=0.08, rough=0.4), sm, top=0.10, sole=0.020, heel=0.010, bulk=0.95)
    k.set_part("body")
    return finish("brenda")


def constable():
    """The constable of the story: the beat uniform (as bobby_hivis) on a face of his own."""
    H = pk.Head("constable", RUDDY, H_BROWN, weather=0.3, crop="short", stubble=0.3, iris=(0.12, 0.10, 0.06), blush=0.4, wrinkles=0.45, brow=mixc(H_BROWN, H_DARK, 0.5), brow_w=1.1)
    return bobby_hivis(H, "constable")


# The lads on the scramblers (core/src/scramblers.rs, story/scenes/scramblers.txt): three teenagers
# off the estates, dressed as the estate dressed in the late nineties, gold and all. The gold is a
# send-up of the fashion, worn as boys wear what makes them feel big: the eldest has the most.
def dazza():
    """Dazza, seventeen, the eldest: as much gold as he can get on him. A chunky gold curb chain
    over a royal blue tracksuit top unzipped down his chest and a white T-shirt; a sovereign ring
    on each hand and a smaller one on his right index finger; a gold ID bracelet on his right
    wrist; a sleeper in his left ear. Gelled short hair; trackie bottoms; white trainers."""
    H = pk.Head("dazza", PALE, H_MOUSE, crop="short", crop_a=0.9, stubble=0.12, iris=BLUE_EYE, blush=0.34, freckles=0.15, eye_shadow=0.35)
    B = pk.Body(H.skin, sh=0.98, waist=0.93, hip=0.95, depth=0.93, limb=0.95, neck=0.94)
    gold = gold_mat()
    hair_c = mixc(H_MOUSE, H_BROWN, 0.4)
    H.build(lambda: (pk.style("crop", hair_mat(hair_c, 0.25), top=0.026, side=0.008, count=90, seed=23), sleeper(H, 1, gold)))
    royal = (0.018, 0.050, 0.30)
    kw = dict(weave=0.10, period=0.003, wear=0.10, rough=0.55)
    top = paint("top", royal, [
        {"c": (0, -0.2, 1.2), "r": (0.0035, 0.2, 0.33), "col": SILVER, "a": 0.9, "soft": 0.3},              # zip
        zband(0.895, 0.935, mulc(royal, 0.6), a=0.8, soft=0.15),                                          # ribbed hem
        zband(1.30, 1.31, WHITE, a=0.9, soft=0.3),                                                         # piping across the chest
    ], **kw)
    B.neck()
    B.pelvis(paint("seat", royal, **kw))
    # (the T-shirt under the open top kept to the band below the foot of the opening)
    B.under(paint("tee", WHITE, weave=0.05, period=0.003, wear=0.05), keep=lambda a, z: z > 1.36 or (z > 1.10 and abs(wrap(a)) < 0.9))
    v = lambda z: 0.0 if z < 1.24 else 0.44 * ((z - 1.24) / 0.22) ** 1.1
    B.garment("top", top, 0.895, off=0.011, a0=v, flare=0.006,
              wr=lambda a, z: 0.003 * math.sin(z * 60 + 2.0 * math.sin(a * 3)) * bump(z, 1.0, 0.08) - 0.006 * bump(z, 0.90, 0.02))
    B.stand_collar(paint("collar", royal, [zband(1.512, 1.53, WHITE, soft=0.3)], **kw), top=1.522, gap=0.62, lean=0.012)
    k = pk.k
    k.set_part("body")
    chain_links("chain", neck_loop(B, 1.315, r=0.0060), gold, L=0.024, W=0.014, wire=0.0028, twist=0.45)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, royal, side_stripes(s * SH_X, s, 1.12, 0.36, WHITE) + [zband(0.82, 0.85, mulc(royal, 0.6), a=0.8)], **kw)
        B.arm(s, sl, off=0.006)
        lg = paint("leg%d" % s, royal, side_stripes(s * HIP_X, s, 0.45, 0.42, WHITE), weave=0.10, period=0.003, wear=0.14, rough=0.55)
        B.leg(s, lg, lw=1.07)
    sovereign(B, 1, 2, gold)
    sovereign(B, -1, 2, gold)
    sovereign(B, -1, 0, gold, face=0.0085)
    id_bracelet(B, -1, gold)
    trainers(B, WHITE, flash=royal)
    return finish("dazza")


def kev():
    """Little Kev, fourteen, the youngest: a shell suit two sizes too big for him, black with jade
    and hot pink, zipped to the chin; a thin gold chain over it and a sovereign on his right hand
    that is too big for his finger; a red baseball cap; white trainers."""
    H = pk.Head("kev", FAIR, H_BLOND, crop="short", crop_a=0.85, freckles=0.5, iris=BLUE_EYE, blush=0.42, eye_shadow=0.15)
    B = pk.Body(H.skin, sh=0.93, waist=0.90, hip=0.92, depth=0.90, limb=0.90, neck=0.88, hand=0.94, foot=0.96)
    gold = gold_mat()
    capm = paint("cap", (0.40, 0.025, 0.025), weave=0.08, period=0.003, wear=0.10)
    H.build(lambda: (pk.baseball_cap(capm), pk.style("under", hair_mat(H_BLOND, 0.3), hat="cap")))
    black, jade, pink = (0.014, 0.014, 0.018), (0.010, 0.22, 0.12), (0.55, 0.02, 0.22)
    kw = dict(mottle=0.14, mottle_scale=28.0, wear=0.10, rough=0.4)
    flash = [{"c": (0, 0, 1.20), "r": (0.5, 0.5, 0.022), "rot": (0, -0.42, 0), "col": jade, "a": 1.0, "soft": 0.1},
             {"c": (0, 0, 1.15), "r": (0.5, 0.5, 0.016), "rot": (0, -0.42, 0), "col": pink, "a": 1.0, "soft": 0.1}]
    top = paint("top", black, flash + [
        {"c": (0, -0.2, 1.2), "r": (0.0035, 0.2, 0.33), "col": SILVER, "a": 0.9, "soft": 0.3},
        zband(0.86, 0.90, mulc(jade, 0.7), a=0.9, soft=0.15)], **kw)
    B.neck()
    B.pelvis(paint("seat", black, **kw))
    B.under(paint("tee", (0.55, 0.55, 0.50), weave=0.05), keep=lambda a, z: z > 1.36)
    v = lambda z: 0.0 if z < 1.42 else 0.30 * ((z - 1.42) / 0.05) ** 1.2
    # (too big: it stands off him, hangs low and bags at the hem)
    B.garment("top", top, 0.86, off=0.024, a0=v, flare=0.010,
              wr=lambda a, z: 0.006 * math.sin(z * 40 + 2.5 * math.sin(a * 3)) * bump(z, 1.02, 0.12) - 0.010 * bump(z, 0.865, 0.02) + 0.008 * bump(z, 0.92, 0.04))
    B.stand_collar(paint("collar", jade, [zband(1.515, 1.54, black, soft=0.2)], **kw), top=1.530, gap=0.26, off=0.020, base_off=0.022)
    B.neck_fill(top, 1.458, 0.024, yoke=0.03, gap=0.36)
    k = pk.k
    k.set_part("body")
    loop_tube("chain", neck_loop(B, 1.355, back_z=1.470, r=0.0022), 0.0022, gold)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, black, [zband(1.17, 1.21, jade, soft=0.05), zband(1.21, 1.225, pink, soft=0.2), zband(0.80, 0.84, mulc(jade, 0.7), a=0.9)], **kw)
        B.arm(s, sl, off=0.018, wr_amt=1.8, cuff_z=0.815)
        lg = paint("leg%d" % s, black, [{"c": (s * (HIP_X + 0.12), 0.0, 0.50), "r": (0.12, 0.020, 0.32), "col": jade, "a": 1.0, "soft": 0.1},
                                        zband(0.07, 0.10, mulc(black, 0.5), a=0.85)], **kw)
        B.leg(s, lg, lw=lw)
    sovereign(B, -1, 2, gold, face=0.0105)
    trainers(B, WHITE, flash=pink, toe=(0.5, 0.5, 0.5))
    return finish("kev")


def shaun():
    """Shaun, sixteen, deadpan: a white T-shirt with a chunky gold belcher chain over it, a big
    gold-look watch on his left wrist; a navy baseball cap; grey marl trackie bottoms; white
    trainers."""
    H = pk.Head("shaun", mixc(FAIR, RUDDY, 0.4), H_BROWN, crop="short", crop_a=0.9, stubble=0.2, iris=(0.12, 0.09, 0.05), blush=0.32, eye_shadow=0.4)
    B = pk.Body(H.skin, sh=0.99, waist=0.95, hip=0.96, depth=0.95, limb=0.97, neck=0.95)
    gold = gold_mat()
    navy = (0.012, 0.018, 0.060)
    capm = paint("cap", navy, weave=0.08, period=0.003, wear=0.12)
    H.build(lambda: (pk.baseball_cap(capm), pk.style("under", hair_mat(H_BROWN, 0.3), hat="cap")))
    tee = paint("tee", WHITE, [zband(0.86, 0.875, mulc(WHITE, 0.85), a=0.6, soft=0.3)], weave=0.05, period=0.0025, wear=0.06, rough=0.75)
    marl = (0.20, 0.20, 0.21)
    B.neck()
    B.pelvis(paint("seat", marl, weave=0.25, period=0.004, wear=0.15, fleck=(0.32, 0.32, 0.33), fleck_amt=0.3))
    B.under(H.skin, z0=1.38, keep=lambda a, z: z > 1.40)
    B.garment("tee", tee, 0.86, z1=1.475, off=0.010, closed=True, flare=0.010, yoke=0.020, ns=24,
              wr=lambda a, z: 0.004 * math.sin(a * 7 + z * 14) * ss((1.05 - z) / 0.15) + 0.003 * math.sin(z * 50 + 2 * math.sin(a * 3)) * bump(z, 1.0, 0.08))
    # a crew neck: a ribbed band from the shoulders up round the foot of the neck
    B.stand_collar(paint("crew", WHITE, weave=0.12, period=0.002, wear=0.06, rough=0.8), top=1.492, off=0.004, gap=0.0, base_z=1.462, base_off=0.012, ns=24, rim=0.003)
    k = pk.k
    k.set_part("body")
    chain_links("chain", neck_loop(B, 1.345, back_z=1.482, r=0.0072), gold, L=0.021, W=0.0145, wire=0.0027, belcher=True)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, WHITE, [zband(1.20, 1.215, mulc(WHITE, 0.85), a=0.6, soft=0.3)], weave=0.05, period=0.0025, rough=0.75)
        B.arm(s, sl, short=True, off=0.004)
        lg = paint("leg%d" % s, marl, [zband(0.075, 0.11, mulc(marl, 0.7), a=0.8, soft=0.2)], weave=0.25, period=0.004, wear=0.15, fleck=(0.32, 0.32, 0.33), fleck_amt=0.3)
        B.leg(s, lg, lw=1.08)
    watch(B, 1, gold, z=0.812)
    trainers(B, WHITE, flash=navy)
    return finish("shaun")


def yardman():
    """The man by Hartwell's Yard (`core/src/eggs/yardman.rs`), as the author describes him
    (his likeness to Abraham is deliberate and unexplained: leave it so):
    Abraham's face (his sculpt, skin and years, painted as his is) with a beard, white as his
    hair; a flat cap like Ladjo's, in grey; a green tweed sweater; plain dark grey trousers;
    plain brown shoes. Nothing else: no jewellery, nothing in his hands."""
    H = pk.Head("abraham", OLIVE_OLD, H_WHITE, weather=0.8, crop="receding", stubble=0.6, stubble_col=(0.55, 0.54, 0.52), iris=(0.10, 0.06, 0.03), blush=0.18, wrinkles=1.15,
                brow=(0.34, 0.33, 0.31), brow_w=1.25, eye_open=0.86, lip_a=0.4, eye_shadow=0.5)
    B = pk.Body(H.skin, sh=0.98, waist=1.02, hip=1.0, depth=1.0, belly=0.02, limb=0.97, neck=0.98)
    k = pk.k
    grey = (0.15, 0.15, 0.155)
    capm = k.mat_cloth("cap", grey, weave=0.40, period=0.004, fleck=(0.28, 0.28, 0.29), fleck_amt=0.4, wear=0.15)

    def extras():
        pk.flat_cap(capm)
        white = hair_mat(H_WHITE, 0.45)
        pk.style("under", white, line=pk.LINE_HIGH, hat="flat_cap", length=0.018)
        pk.brows(hair_mat((0.62, 0.61, 0.58), 0.3), bushy=1.4, spread=1.05)
        # the beard: full but kept short, over the chin, along the jaw and up to the ears, and a
        # moustache over the lip (life size, on the head; the mouth left clear)
        parts = [("e", (0, -0.076, 1.550), (0.028, 0.016, 0.020)), ("e", (0, -0.091, 1.557), (0.024, 0.010, 0.017)), ("e", (0, -0.097, 1.5975), (0.012, 0.006, 0.006))]
        for s in (1, -1):
            parts += [("e", (s * 0.032, -0.064, 1.556), (0.022, 0.016, 0.020)), ("e", (s * 0.052, -0.042, 1.572), (0.014, 0.020, 0.024)), ("e", (s * 0.064, -0.016, 1.600), (0.007, 0.016, 0.028)),
                      ("e", (s * 0.046, -0.066, 1.584), (0.012, 0.010, 0.018)), ("e", (s * 0.030, -0.084, 1.566), (0.014, 0.010, 0.016)), ("c", (s * 0.004, -0.098, 1.598), (s * 0.031, -0.087, 1.587), 0.0075, 0.0055)]
        pk.hair_blob("beard", white, parts, tris=700)
    H.build(extras)
    green = (0.030, 0.075, 0.034)
    tweed = dict(weave=0.45, period=0.0045, fleck=(0.11, 0.17, 0.07), fleck_amt=0.5, wear=0.15)
    sw = k.mat_cloth("jumper", green, **tweed)
    trous = (0.040, 0.040, 0.044)
    B.neck()
    B.pelvis(paint("seat", trous, weave=0.3, period=0.004, wear=0.15))
    B.under(H.skin, z0=1.38, keep=lambda a, z: z > 1.40)
    B.garment("jumper", sw, 0.86, z1=1.478, off=0.015, closed=True, flare=0.010, ns=24,
              wr=lambda a, z: 0.004 * math.sin(z * 44 + 2.2 * math.sin(a * 3)) * bump(z, 1.0, 0.10) - 0.005 * bump(z, 0.87, 0.02))
    # a crew neck, ribbed
    B.stand_collar(k.mat_cloth("crew", mulc(green, 0.85), **tweed), top=1.497, off=0.005, gap=0.0, base_z=1.462, base_off=0.014, ns=24, rim=0.004)
    for s in (1, -1):
        sl = k.mat_cloth("sleeve%d" % s, green, layers=[zband(0.80, 0.84, mulc(green, 0.7), a=0.6, soft=0.2)], **tweed)
        B.arm(s, sl, off=0.012, wr_amt=1.2)
        B.leg(s, paint("leg%d" % s, trous, weave=0.3, period=0.004, wear=0.15), lw=1.06)
    boots(B, (0.20, 0.10, 0.045), top=0.135, toe_scuff=0.2)
    return finish("yardman")


def genie():
    """The Genie (the bag of white dust's egg, `core/src/eggs/genie.rs`): what Ladjo is for a
    while. An original figure, like no genie of film, television or a game: a fairground
    strongman cast in kiln ash. Bald and clean-shaven, a boxer's heavy brow and thick neck; the
    skin a warm ash grey with white dust lying on the tops of the shoulders; a very heavily
    muscled trunk and arms, bare; oxblood cloth wraps round the wrists and knuckles (a
    bare-knuckle man's, not bangles); a tarred rope wound round the waist. Below the rope there
    are no legs: the trunk runs down into a fluted funnel of works-chimney smoke, soot at the top
    going to sulphur yellow at its point, which the game turns and wobbles and hangs with wisps
    (`render/eggs.rs`). No hair of any kind, no jewellery, nothing in his hands."""
    ASH = (0.150, 0.132, 0.115)
    DUST = (0.70, 0.69, 0.65)
    OX = (0.105, 0.016, 0.018)
    g = lambda x, w: math.exp(-(x / w) ** 2)
    H = pk.Head("bloke", ASH, mulc(ASH, 0.5), crop=None, stubble=0.0, iris=(0.30, 0.19, 0.05), blush=0.10, blotch=0.12, eye_shadow=0.6, wrinkles=0.35, brow=mulc(ASH, 0.45), brow_w=1.25,
                lip=mulc(ASH, 0.72), lip_a=0.8)
    B = pk.Body(H.skin, sh=1.36, waist=0.80, hip=0.78, depth=1.16, chest=0.040, limb=1.50, neck=1.36, hand=1.12)
    H.build(None)
    k = pk.k
    # the trunk, bare: pectorals, the groove of the breastbone, the blocks of the belly, the
    # wings of the back and the slope up to the neck, each with its shadow painted under it; dust
    # on the tops of the shoulders
    shade = mulc(ASH, 0.42)
    line = lambda c, r, a=0.75: {"c": c, "r": r, "col": shade, "a": a, "soft": 0.7}
    cuts = [line((0, -0.13, 1.31), (0.010, 0.07, 0.085)), line((0, -0.13, 1.11), (0.007, 0.07, 0.12), 0.65)]
    for s in (1, -1):
        cuts += [line((s * 0.095, -0.13, 1.238), (0.085, 0.08, 0.013)), line((s * 0.19, -0.02, 1.20), (0.012, 0.09, 0.11), 0.5), line((s * 0.11, 0.13, 1.30), (0.012, 0.07, 0.12), 0.45)]
    for z in (1.065, 1.135, 1.20):
        cuts.append(line((0, -0.13, z), (0.085, 0.07, 0.0065), 0.6))
    cuts.append(line((0, 0.13, 1.20), (0.008, 0.07, 0.22), 0.6))
    trunk = paint("skin_trunk", ASH, cuts + [zband(1.46, 1.56, DUST, a=0.28, soft=0.9)], rough=0.6, mottle=0.12, mottle_scale=120.0, wear=0.05)

    def muscle(a, z):
        f = abs(wrap(a))
        return (0.036 * g(f - 0.50, 0.33) * g(z - 1.315, 0.07) - 0.014 * g(f, 0.10) * g(z - 1.30, 0.10)
                + 0.012 * g(f - 0.21, 0.12) * max(0.0, math.sin((z - 0.99) / 0.075 * PI)) * ss((1.23 - z) / 0.03) * ss((z - 0.985) / 0.02)
                - 0.006 * g(f, 0.05) * ss((1.24 - z) / 0.05)
                + 0.034 * g(f - 1.90, 0.40) * g(z - 1.25, 0.11) + 0.022 * g(f - 2.65, 0.32) * g(z - 1.41, 0.06) - 0.010 * g(f - PI, 0.10) * ss((1.40 - z) / 0.1))
    k.set_part("body")
    pk.form("trunk", B.T, trunk, [0.93, 0.975, 1.02, 1.06, 1.10, 1.14, 1.19, 1.215, 1.24, 1.265, 1.29, 1.33, 1.37, 1.40, 1.425, 1.445, 1.47, 1.50], nseg=32, p=pk.TP, caps=(False, True), wr=muscle)
    # the rope round his waist, three turns of it, tarred
    tar = paint("cord", (0.035, 0.026, 0.018), stripes=[dict(axis="z", period=0.012, duty=0.3, col=(0.010, 0.008, 0.006), a=0.7)], weave=0.5, period=0.003, rough=0.9, surf="fibre")
    B.garment("rope", tar, 0.925, z1=1.005, off=0.014, closed=True, yoke=0.0, ns=24, zs=[0.925, 0.95, 0.975, 1.005], hang=0.90,
              wr=lambda a, z: 0.007 * abs(math.sin((z - 0.925) / 0.0267 * PI)))
    # the funnel he stands on: a twister's, flared where it takes the trunk in, drawn in to a
    # point that trails behind him, fluted on the turn and ringed where the smoke rolls
    soot, sulphur = (0.030, 0.027, 0.024), (0.42, 0.33, 0.085)
    smoke = paint("smoke", soot, [zband(0.06, 0.50, sulphur, a=0.85, soft=0.9), zband(0.58, 0.74, (0.17, 0.16, 0.145), a=0.5, soft=0.8)],
                  stripes=[dict(axis="z", period=0.11, duty=0.35, col=(0.22, 0.21, 0.19), a=0.22)], mottle=0.35, mottle_scale=22.0, rough=0.95, surf="plain")
    rows = []
    for i in range(15):
        t = i / 14.0
        z = 0.06 + 0.91 * t
        r = 0.016 + 0.118 * t ** 2.0 + 0.050 * g(t - 0.90, 0.10) + 0.010 * math.sin(t * 11.0) * t
        rows.append((z, r * 1.12, r, r, 0.03 + 0.11 * (1.0 - t) ** 1.6 + 0.02 * math.sin(t * 6.0) * (1.0 - t)))
    pk.form("funnel", pk.Curve(rows), smoke, [r[0] for r in rows], nseg=22, caps=(True, False), lip=(0, 0.03),
            wr=lambda a, z: 0.030 * (z - 0.02) * math.sin(3.0 * a + z * 15.0))
    # a curl of smoke thrown off either side of the funnel, each on a shin: the walk he no longer
    # does flicks them as he goes (and the game's skeleton has its two legs' worth of skin)
    for s in (1, -1):
        k.set_part("shin_l" if s > 0 else "shin_r", (s * HIP_X, 0, KNEE_Z))
        curl = [(0.10 + 0.26 * i / 6.0, 0.007 + 0.017 * (i / 6.0), 0.007 + 0.017 * (i / 6.0), 0.007 + 0.017 * (i / 6.0), 0.05 * math.sin(i * 0.9 + s)) for i in range(7)]
        pk.form("curl%d" % s, pk.Curve(curl), smoke, [r[0] for r in curl], nseg=8, cx=s * (HIP_X + 0.03), caps=(True, True))
    # the arms, bare and thick: the cap of the shoulder, the upper arm, the forearm; the wraps
    for s in (1, -1):
        arm = paint("skin_arm%d" % s, ASH, [zband(0.795, 0.905, OX, a=0.96, soft=0.05), zband(0.690, 0.755, OX, a=0.96, soft=0.08), zband(1.45, 1.50, DUST, a=0.28, soft=0.9),
                                            zband(1.165, 1.19, shade, a=0.55, soft=0.8), zband(1.065, 1.085, shade, a=0.4, soft=0.8)], rough=0.6, mottle=0.12, mottle_scale=120.0, wear=0.05)
        B.skin = arm
        B.arm(s, arm, puff=lambda a, z: 0.020 * g(z - (SH_Z - 0.02), 0.045) + 0.024 * g(z - (SH_Z - 0.14), 0.055) + 0.012 * g(z - (ELBOW_Z - 0.075), 0.05))
    B.skin = H.skin
    return finish("genie")


def gi(H, B, col, belt, heavy, sleeve_z=0.95, tape=None, lw=1.1):
    """A fighting gi over a bare chest (the arcade egg's pair, `core/src/eggs/arcade.rs`): a wrap
    jacket to mid-thigh, its fronts crossing in a V from the belt to the neck with a thick lapel
    band down each edge; three-quarter sleeves; a belt twice round the waist, knotted in front with
    its two ends hanging; wide trousers to the ankle; bare feet. `heavy`: a judo jacket's thick
    rice-grain weave, else a karate gi's light cotton. `tape`: a colour of tape wound round each
    hand's knuckles and wrist (bare hands without)."""
    k = pk.k
    cloth = dict(weave=0.55 if heavy else 0.25, period=0.006 if heavy else 0.0035, wear=0.10, rough=0.85, mottle=0.06, mottle_scale=50.0)
    band = mulc(col, 0.82)
    seam = mulc(col, 0.55)
    v = lambda z: 0.0 if z < 1.08 else 0.40 * ((z - 1.08) / 0.38) ** 0.9
    lapels = []
    for s in (1, -1):
        # the lapel band down each front edge, from the neck to the belt
        lapels.append({"c": (s * 0.065, -0.2, 1.27), "r": (0.020 if heavy else 0.014, 0.2, 0.25), "rot": (0, s * 0.42, 0), "col": band, "a": 0.95, "soft": 0.15})
    jacket = paint("gi", col, lapels + [
        {"c": (-0.03, -0.2, 1.02), "r": (0.0035, 0.2, 0.09), "rot": (0, -0.35, 0), "col": seam, "a": 0.7, "soft": 0.4},     # where the fronts cross below the belt
        zband(0.80, 0.83, band, a=0.9, soft=0.15),                                                                        # the hem's stitched band
        zband(0.845, 0.85, seam, a=0.5, soft=0.3),
        {"c": (0, 0.2, 1.42), "r": (0.16, 0.05, 0.04), "col": band, "a": 0.8, "soft": 0.3},                               # the collar round the back of the neck
    ], **cloth)
    B.neck()
    B.pelvis(paint("seat", col, **cloth))
    # the bare chest in the V, and the body all round under the jacket (looked into past the
    # collar or up under the hem, there is somebody in it)
    B.under(H.skin, z0=0.96, off=0.0)
    off = 0.020 if heavy else 0.014
    B.garment("gi", jacket, 0.80, off=off, a0=v, flare=0.016, hang=0.86,
              wr=lambda a, z: (0.006 if heavy else 0.004) * math.sin(z * 38 + 2.2 * math.sin(a * 3)) * bump(z, 1.12, 0.12) + 0.008 * bump(z, 0.86, 0.06))
    # the floor of the gap round the neck, behind the V
    B.neck_fill(jacket, 1.458, off, yoke=0.03, gap=0.42)
    # the belt, twice round over the jacket, and its knot and two ends in front
    bm = paint("belt", belt, [zband(0.958, 0.962, mulc(belt, 0.6), a=0.6, soft=0.3), zband(0.985, 0.989, mulc(belt, 0.6), a=0.6, soft=0.3)],
               stripes=[dict(axis="z", period=0.006, duty=0.4, col=mulc(belt, 0.7), a=0.35)], weave=0.4, period=0.004, wear=0.3 if not heavy else 0.12, rough=0.8)
    B.garment("belt", bm, 0.952, z1=0.995, off=(0.020 if heavy else 0.014) + 0.012, closed=True, yoke=0.0, ns=24, zs=[0.952, 0.973, 0.995], hang=0.86)
    k.set_part("body")
    knot = [("e", (0.0, -0.172, 0.974), (0.034, 0.016, 0.026))]
    for s, (dx, lz) in ((1, (0.05, 0.80)), (-1, (0.022, 0.83))):
        knot.append(("c", (s * 0.012, -0.178, 0.962), (s * dx, -0.184, lz), 0.012, 0.010))
    pk.hair_blob("belt_knot", bm, knot, tris=500)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, col, [zband(sleeve_z, sleeve_z + 0.03, band, a=0.9, soft=0.15)], **cloth)
        # the forearm bare below the sleeve's end (and the hand: the skin of this arm, so that the
        # tape can be wound on it)
        skin_l = [zband(0.0, sleeve_z - 0.004, H.tone, a=1.0, soft=0.05)]
        if tape:
            skin_l += [zband(0.69, 0.74, tape, a=0.95, soft=0.06), zband(0.775, 0.805, tape, a=0.95, soft=0.06)]
        fore = paint("fore%d" % s, col, [zband(sleeve_z, sleeve_z + 0.03, band, a=0.9, soft=0.15)] + skin_l, **cloth)
        if tape:
            B.skin = paint("skin_hand%d" % s, H.tone, [zband(0.69, 0.74, tape, a=0.95, soft=0.06), zband(0.775, 0.805, tape, a=0.95, soft=0.06)], rough=0.55, mottle=0.08, mottle_scale=170.0)
        B.arm(s, sl, fore_mat=fore, off=0.014 if heavy else 0.010, wr_amt=1.3)
        B.skin = H.skin
        lg = paint("leg%d" % s, col, [zband(0.078, 0.11, band, a=0.8, soft=0.2)], **cloth)
        B.leg(s, lg, lw=lw)
    # bare feet: the foot's shape in skin, the toes drawn on it, a little dirt from the yard
    for s in (1, -1):
        cx = s * HIP_X
        toes = [{"c": (cx + s * 0.012 * (i - 1.5), -0.185, 0.03), "r": (0.0025, 0.02, 0.03), "col": mulc(H.tone, 0.6), "a": 0.8, "soft": 0.5} for i in range(4)]
        ft = paint("foot_" + ("l" if s > 0 else "r"), H.tone, toes + [{"c": (cx, -0.06, 0.0), "r": (0.08, 0.17, 0.012), "col": mulc(H.tone, 0.55), "a": 0.6, "soft": 0.8}],
                   rough=0.6, mottle=0.1, mottle_scale=120.0)
        B.shoe(s, ft, paint("sole_" + ("l" if s > 0 else "r"), mulc(H.tone, 0.7), rough=0.8), top=0.10, sole=0.010, bulk=0.92)


def ben():
    """Ben (the arcade egg, `core/src/eggs/arcade.rs`): the showboat of the two who turn up
    behind the pub. A big, heavy man in his thirties, pleased with himself: a red judo gi, its
    heavy jacket a thick rice-grain weave, a black belt; dark brown hair slicked straight back,
    a thick dark moustache, a day's stubble, a broad flattened nose. Bare feet. Nothing on his
    head (no band of any kind), nothing in his hands."""
    H = pk.Head("ben", RUDDY, H_DARK, crop="short", crop_a=0.9, stubble=0.35, iris=(0.10, 0.06, 0.03), blush=0.4, brow=(0.04, 0.025, 0.015), brow_w=1.2, eye_shadow=0.3,
                wrinkles=0.4)
    B = pk.Body(H.skin, sh=1.14, waist=1.10, hip=1.06, depth=1.12, belly=0.03, chest=0.012, limb=1.14, neck=1.22, hand=1.06)

    def extras():
        pk.style("crop", hair_mat(H_DARK, 0.35), top=0.028, side=0.010, count=110, seed=41)
        # the moustache: thick, over the whole lip and down a little at the corners (the mouth left clear)
        parts = [("e", (0, -0.094, 1.592), (0.026, 0.010, 0.008))]
        for s in (1, -1):
            parts += [("e", (s * 0.022, -0.090, 1.588), (0.016, 0.010, 0.008)), ("c", (s * 0.032, -0.086, 1.585), (s * 0.036, -0.080, 1.570), 0.006, 0.004)]
        pk.hair_blob("tash", hair_mat(H_DARK, 0.3), parts, tris=500)
    H.build(extras)
    gi(H, B, (0.40, 0.022, 0.020), (0.012, 0.011, 0.011), heavy=True, sleeve_z=0.96, lw=1.0)
    return finish("ben")


def whyyou():
    """Why You? (the arcade egg, `core/src/eggs/arcade.rs`): the deadly serious one of the two.
    Lean and hard, in his forties: a white karate gi of light cotton, a black belt worn grey at
    its edges; his head shaved, a short black beard flecked with grey, a hawk's nose, a heavy
    level brow over deep-set eyes; white tape round his knuckles and wrists. Bare feet. Nothing
    on his head (no band of any kind), nothing in his hands."""
    H = pk.Head("whyyou", BROWN, H_BLACK, crop=None, stubble=0.0, iris=(0.05, 0.03, 0.015), blush=0.08, brow=(0.015, 0.012, 0.010), brow_w=1.35, eye_shadow=0.6,
                wrinkles=0.7, lip=mixc(BROWN, (0.20, 0.07, 0.06), 0.4))

    def extras():
        # the beard: short and close, along the jaw and over the chin, with a moustache joined to it
        grey = hair_mat(mixc(H_BLACK, H_GREY, 0.04), 0.3)
        parts = [("e", (0, -0.078, 1.554), (0.030, 0.014, 0.020)), ("e", (0, -0.090, 1.562), (0.024, 0.008, 0.015)), ("e", (0, -0.097, 1.597), (0.012, 0.005, 0.005))]
        for s in (1, -1):
            parts += [("e", (s * 0.030, -0.066, 1.560), (0.024, 0.014, 0.018)), ("e", (s * 0.048, -0.046, 1.572), (0.016, 0.020, 0.022)), ("e", (s * 0.060, -0.024, 1.590), (0.009, 0.018, 0.026)),
                      ("e", (s * 0.064, -0.010, 1.612), (0.006, 0.012, 0.020)),
                      ("c", (s * 0.004, -0.098, 1.597), (s * 0.030, -0.086, 1.584), 0.0055, 0.004)]
        pk.hair_blob("beard", grey, parts, tris=600)
    B = pk.Body(H.skin, sh=1.0, waist=0.90, hip=0.93, depth=0.94, limb=1.0, neck=1.0)
    H.build(extras)
    gi(H, B, (0.70, 0.69, 0.66), (0.014, 0.013, 0.013), heavy=False, sleeve_z=0.93, tape=(0.72, 0.71, 0.68), lw=1.08)
    return finish("whyyou")


# ---- more townsfolk (the "folk": `meshgen::FOLK`, after the cast so that nothing renumbers) -----
# Ordinary people of the town in the late nineties, of different ages, builds and skin tones;
# each carries something of their day: a shopping trolley, a pram, a post bag, carrier bags, a
# Walkman, a guitar. The trolley, the pram and the guitar are separate rigid parts the game holds
# in their hands (assets/props.py `folk`); the bags and the Walkman are built on.

def glasses(col=(0.06, 0.05, 0.045), r=0.0185):
    """Thin-rimmed spectacles (from a head's extras: life size, on the head)."""
    k = pk.k
    m = paint("specs", col, mottle=0.05, rough=0.3, surf="metal")
    y = -0.0905
    for s in (1, -1):
        cx = s * 0.0335
        k.lathe("rim", [(r + 0.0011 * math.cos(t), 0.0011 * math.sin(t)) for t in [i / 4 * 2 * PI for i in range(4)]], (cx, y, 1.6555), m, rot=(PI / 2, 0, 0), segs=14, closed=True)
        # the arm, from the rim's outer edge back over the ear
        k.tube("arm", [(s * (0.0335 + r), y + 0.002, 1.660), (s * 0.071, -0.060, 1.662), (s * 0.074, 0.004, 1.656), (s * 0.072, 0.018, 1.640)], 0.0010, m, segs=4)
    k.tube("bridge", [(0.0335 - r, y, 1.661), (0.0, y - 0.003, 1.664), (-0.0335 + r, y, 1.661)], 0.0011, m, segs=4)


def carrier_bag(s, z_hand=0.665, col=(0.70, 0.70, 0.68), band=(0.04, 0.14, 0.40), name="bag"):
    """A plastic carrier bag full of shopping hanging from the hand on side `s` (rigid with the
    forearm, so it swings with the arm)."""
    k = pk.k
    cx = s * (SH_X + 0.055)
    k.set_part("fore_" + ("l" if s > 0 else "r"), (s * SH_X, 0, ELBOW_Z))
    m = paint(name + ("l" if s > 0 else "r"), col, [zband(z_hand - 0.20, z_hand - 0.17, band, soft=0.15), {"c": (cx, 0, z_hand - 0.30), "r": (0.2, 0.2, 0.2), "col": mulc(col, 0.7), "a": 0.35, "soft": 0.1, "noise": 30.0, "thresh": 0.6, "width": 0.05}],
              mottle=0.15, mottle_scale=30.0, rough=0.35, surf="plastic")
    # the body of the bag, bulging with tins and a loaf; the handles gathered in the fist
    k.rigid(k.box(name, (0.085, 0.27, 0.25), (cx, 0.0, z_hand - 0.24), m, bevel=0.03, taper=(0.75, 0.55)))
    for dy in (-0.035, 0.035):
        k.rigid(k.tube(name + "_h", [(cx, dy * 2.2, z_hand - 0.12), (s * (SH_X + 0.030), dy, z_hand - 0.03), (s * (SH_X + 0.012), dy * 0.4, z_hand + 0.005)], 0.006, m, segs=4))


def pensioner():
    """A pensioner in her seventies: white hair set in soft curls, glasses, a pale blue belted
    raincoat to below the knee over a print blouse, tan tights, brown flat shoes. She pulls a
    tartan shopping trolley behind her (the game's `prop_folk` part `shoptrolley`)."""
    H = pk.Head("woman", PALE, H_WHITE, crop="full", crop_a=0.85, iris=(0.20, 0.24, 0.28), blush=0.40, lip=(0.42, 0.14, 0.16), lip_a=0.55, wrinkles=1.25,
                brow=(0.50, 0.48, 0.46), brow_w=0.5, brow_z=0.002, brow_arch=0.05, eye_shadow=0.1, eye_open=0.88)
    fm = dict(FEMALE)
    fm.update(sh=0.88, waist=0.98, hip=1.06, depth=0.98, limb=0.86, bust=0.026, belly=0.02, seat=0.008)
    B = pk.Body(H.skin, **fm)
    k = pk.k

    def extras():
        pk.style("curls", hair_mat(mixc(H_WHITE, (0.70, 0.70, 0.72), 0.4), 0.2), line=pk.LINE_WOMAN, count=90, length=0.028, curl=170.0)
        glasses((0.30, 0.22, 0.12))
    H.build(extras)
    blue = (0.20, 0.30, 0.40)
    dk = mulc(blue, 0.55)
    cm = paint("mac", blue, [
        zband(1.03, 1.07, dk, a=0.55, soft=0.12),                       # belt
        {"c": (0.105, -0.2, 0.90), "r": (0.045, 0.2, 0.003), "rot": (0, 0.2, 0), "col": dk, "a": 0.8, "soft": 0.4},
        {"c": (-0.105, -0.2, 0.90), "r": (0.045, 0.2, 0.003), "rot": (0, -0.2, 0), "col": dk, "a": 0.8, "soft": 0.4},
    ] + [{"c": (0.035, -0.16, z), "r": (0.010, 0.1, 0.010), "col": (0.62, 0.62, 0.60), "a": 1.0, "soft": 0.2} for z in (0.95, 1.12, 1.24)],
        weave=0.10, period=0.003, wear=0.10, rough=0.6)
    B.neck()
    tights = (0.30, 0.20, 0.14)
    B.pelvis(paint("seat", tights, mottle=0.03))
    blouse = paint("blouse", (0.62, 0.58, 0.55), [{"c": (0, 0, 1.3), "r": (1, 1, 1), "col": (0.45, 0.12, 0.18), "a": 0.8, "soft": 1.0, "noise": 140.0, "thresh": 0.62, "width": 0.04}], weave=0.05)
    B.under(blouse, keep=lambda a, z: z > 1.28 and (abs(wrap(a)) < 0.9 or z > 1.42), off=0.004)
    B.fold_collar(blouse, ztop=1.505, leaf=0.030, gap=0.30, off=0.008, edge_off=0.012, point=0.025)
    v = lambda z: -0.035 if z < 1.26 else -0.035 + 0.46 * ((z - 1.26) / 0.20) ** 1.0
    B.garment("mac", cm, 0.80, off=0.016, a0=v, yoke=0.024, hang=0.90, flare=0.0, rim=0.003,
              wr=lambda a, z: -0.006 * bump(z, 1.05, 0.03) + 0.003 * math.sin(a * 9 + z * 10) * ss((1.0 - z) / 0.1))
    B.skirts(paint("macskirt", blue, [{"c": (0.035, -0.2, 0.80), "r": (0.010, 0.1, 0.010), "col": (0.62, 0.62, 0.60), "a": 1.0, "soft": 0.2}], weave=0.10, period=0.003, wear=0.10, rough=0.6),
             z0=0.44, z1=0.84, off=0.0155, flare=0.035, hang=0.90)
    B.fold_collar(paint("mcollar", blue, weave=0.10, period=0.003, wear=0.10), ztop=1.50, leaf=0.055, gap=0.50, off=0.016, edge_off=0.024, point=0.045)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, blue, [zband(0.84, 0.846, dk, a=0.7, soft=0.5)], weave=0.10, period=0.003, wear=0.10, rough=0.6)
        B.arm(s, sl, off=0.010)
        lg = paint("leg%d" % s, tights, [{"c": (s * HIP_X, -0.06, 0.28), "r": (0.03, 0.04, 0.16), "col": mixc(tights, PALE, 0.3), "a": 0.6, "soft": 1.0}], mottle=0.03, rough=0.5)
        B.leg(s, lg, kind="slim", lw=1.06)
    sm = paint("sole", (0.03, 0.025, 0.02), rough=0.7)
    for s in (1, -1):
        sh = paint("shoe%d" % s, (0.10, 0.055, 0.03), [zband(0.0, 0.02, (0.03, 0.02, 0.012), soft=0.2)], mottle=0.12, mottle_scale=50.0, rough=0.45)
        B.shoe(s, sh, sm, top=0.10, sole=0.022, heel=0.014, bulk=1.0)
    k.set_part("body")
    return finish("pensioner")


def mum():
    """A young mum in her early twenties: dark curly hair drawn back into a ponytail, gold hoops,
    a teal zip fleece over a white T-shirt, black leggings, white trainers. She pushes a pram (the
    game's `prop_folk` part `pram`)."""
    tone = mixc(BROWN, TAN, 0.45)
    H = pk.Head("lass", tone, H_BLACK, crop="full", crop_a=0.92, iris=(0.07, 0.04, 0.02), blush=0.18, lip=mixc(tone, (0.36, 0.10, 0.10), 0.5), lip_a=0.75, liner=0.45,
                brow=(0.03, 0.02, 0.015), brow_w=0.6, brow_z=0.004, brow_arch=0.07, eye_shadow=-0.15)
    fm = dict(FEMALE)
    fm.update(waist=0.88, hip=1.05, limb=0.88)
    B = pk.Body(H.skin, **fm)
    k = pk.k
    gold = paint("gold", (0.85, 0.60, 0.16), mottle=0.1, rough=0.25, surf="metal")

    def extras():
        hm = hair_mat(mixc(H_BLACK, H_BROWN, 0.3), 0.35)
        pk.style("pony", hm, line=pk.LINE_WOMAN, band=(0, 0.110, 1.700), tail=0.12)
        k.lathe("scrunchie", [(0.017 + 0.009 * math.cos(t), 0.009 * math.sin(t)) for t in [i / 6 * 2 * PI for i in range(6)]], (0, 0.116, 1.702), paint("scr", (0.02, 0.02, 0.02), mottle=0.2), rot=(-1.0, 0, 0), segs=10, closed=True)
        for s in (1, -1):
            k.lathe("hoop", [(0.013 + 0.0014 * math.cos(t), 0.0014 * math.sin(t)) for t in [i / 4 * 2 * PI for i in range(4)]], (s * 0.0745, 0.021, 1.608), gold, rot=(PI / 2, 0, s * 0.4), segs=10, closed=True)
    H.build(extras)
    teal = (0.016, 0.17, 0.17)
    kw = dict(weave=0.25, period=0.0035, fleck=(0.03, 0.22, 0.22), fleck_amt=0.3, wear=0.10, rough=0.95)
    top = paint("fleece", teal, [
        {"c": (0, -0.2, 1.2), "r": (0.0035, 0.2, 0.33), "col": (0.02, 0.02, 0.02), "a": 0.9, "soft": 0.3},             # zip
        zband(0.895, 0.93, mulc(teal, 0.6), a=0.8, soft=0.15),
        zband(1.30, 1.60, (0.10, 0.02, 0.14), soft=0.05),                                                             # a purple yoke
    ], **kw)
    B.neck()
    black = (0.016, 0.016, 0.018)
    B.pelvis(paint("seat", black, weave=0.05, wear=0.05))
    B.under(paint("tee", WHITE, weave=0.05, period=0.003, wear=0.05), keep=lambda a, z: z > 1.33)
    v = lambda z: 0.0 if z < 1.36 else 0.40 * ((z - 1.36) / 0.10) ** 1.2
    B.garment("fleece", top, 0.895, off=0.014, a0=v, flare=0.008,
              wr=lambda a, z: 0.004 * math.sin(z * 44 + 2.0 * math.sin(a * 3)) * bump(z, 1.0, 0.08) - 0.006 * bump(z, 0.90, 0.02))
    B.stand_collar(paint("collar", (0.10, 0.02, 0.14), **kw), top=1.535, gap=0.40, off=0.016, base_off=0.014)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, teal, [zband(1.30, 1.45, (0.10, 0.02, 0.14), soft=0.05), zband(0.82, 0.85, mulc(teal, 0.6), a=0.8)], **kw)
        B.arm(s, sl, off=0.010, wr_amt=1.2)
        lg = paint("leg%d" % s, black, [{"c": (s * HIP_X, -0.08, 0.42), "r": (0.04, 0.05, 0.05), "col": (0.06, 0.06, 0.065), "a": 0.5, "soft": 1.0}], weave=0.05, wear=0.08, rough=0.6)
        B.leg(s, lg, kind="slim", lw=1.04)
    trainers(B, WHITE, flash=(0.016, 0.17, 0.17), sock=WHITE, sock_z=0.10, top=0.145)
    return finish("mum")


def postie():
    """The postman, in his fifties, on his round in the heat: grizzled number-two crop, a pale
    blue short-sleeved shirt, navy shorts, dark socks, black shoes, a big red canvas bag on a
    strap across him (no badge or lettering)."""
    tone = mixc(DARK, BROWN, 0.45)
    H = pk.Head("bloke", tone, mixc(H_BLACK, H_GREY, 0.35), crop="short", crop_a=0.8, stubble=0.35, stubble_col=(0.20, 0.19, 0.18), iris=(0.05, 0.025, 0.012), blush=0.06,
                wrinkles=0.6, lip=mixc(tone, (0.25, 0.08, 0.08), 0.5), eye_shadow=0.3, brow=(0.04, 0.035, 0.03))
    B = pk.Body(H.skin, sh=1.02, waist=1.06, depth=1.04, belly=0.03, limb=1.02, neck=1.06)
    H.build(lambda: pk.style("number2", hair_mat(mixc(H_BLACK, H_GREY, 0.22), 0.2), line=[(0.0, 1.735), (0.45, 1.728), (0.8, 1.712), (1.1, 1.694), (1.6, 1.676), (2.2, 1.652), (PI, 1.640)], length=0.0035, count=160))
    k = pk.k
    pale = (0.40, 0.48, 0.60)
    navy = (0.014, 0.02, 0.06)
    shirt = paint("shirt", pale, [{"c": (0, -0.2, 1.15), "r": (0.004, 0.2, 0.36), "col": mulc(pale, 0.6), "a": 0.8, "soft": 0.3},
                                  {"c": (0.10, -0.2, 1.30), "r": (0.04, 0.2, 0.003), "col": mulc(pale, 0.6), "a": 0.7, "soft": 0.4}],
                  weave=0.06, period=0.0025, wear=0.08, rough=0.7)
    B.neck()
    B.pelvis(paint("seat", navy, weave=0.2, period=0.004, wear=0.15))
    B.under(H.skin, z0=1.38, keep=lambda a, z: z > 1.40)
    B.garment("shirt", shirt, 0.93, z1=1.475, off=0.012, closed=True, flare=0.006, yoke=0.022, ns=24,
              wr=lambda a, z: 0.003 * math.sin(z * 50 + 2 * math.sin(a * 3)) * bump(z, 1.0, 0.08) - 0.006 * bump(z, 0.94, 0.02))
    B.fold_collar(paint("collar", pale, weave=0.06, period=0.0025), ztop=1.510, leaf=0.034, gap=0.40, off=0.012, edge_off=0.026, point=0.024)
    buttons(B, (1.00, 1.10, 1.20, 1.30), 0.0, 0.014, col=(0.5, 0.5, 0.5), r=0.005)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, pale, [zband(1.205, 1.232, mulc(pale, 0.75), soft=0.15)], weave=0.06, period=0.0025, rough=0.7)
        B.arm(s, sl, short=True, off=0.004)
        shorts = paint("shorts%d" % s, navy, [zband(0.585, 0.60, mulc(navy, 0.5), a=0.9, soft=0.3)], weave=0.2, period=0.004, wear=0.12, rough=0.8)
        sock = paint("shin%d" % s, tone, [zband(0.0, 0.26, (0.012, 0.012, 0.015), soft=0.03)], mottle=0.06, mottle_scale=180.0)
        thigh = paint("thigh%d" % s, tone, mottle=0.06, mottle_scale=180.0)
        B.leg(s, thigh, kind="shorts", shin_mat=sock, short_mat=shorts, short_len=0.26)
    sm = paint("sole", (0.012, 0.01, 0.01), rough=0.7)
    for s in (1, -1):
        sh = paint("shoe%d" % s, (0.01, 0.01, 0.011), [{"c": (s * HIP_X, -0.14, 0.05), "r": (0.04, 0.05, 0.03), "col": (0.10, 0.10, 0.11), "a": 0.4, "soft": 1.0}], mottle=0.05, rough=0.35)
        B.shoe(s, sh, sm, top=0.12, sole=0.026, heel=0.010, bulk=1.05)
    # the bag on his left hip, its strap over his right shoulder
    k.set_part("body")
    red = (0.32, 0.035, 0.025)
    bag = paint("pbag", red, [zband(0.98, 1.0, mulc(red, 0.5), a=0.8, soft=0.3), {"c": (0, 0, 0.9), "r": (1, 1, 1), "col": (0.12, 0.08, 0.06), "a": 0.35, "soft": 0.5, "noise": 12.0, "thresh": 0.6, "width": 0.08}],
                weave=0.3, period=0.004, wear=0.25, rough=0.9)
    k.rigid(k.box("postbag", (0.11, 0.36, 0.30), (0.27, 0.0, 0.86), bag, bevel=0.045, taper=(0.85, 0.95)))
    k.rigid(k.box("flap", (0.125, 0.37, 0.13), (0.272, 0.0, 0.955), bag, bevel=0.03))
    strap = ([(0.25, -0.06, 0.99)] + [tuple(B.pt(z, a, 0.034)) for z, a in ((1.08, 0.75), (1.20, 0.30), (1.32, -0.15), (1.42, -0.45))]
             + [(-0.125, -0.02, 1.488), (-0.13, 0.05, 1.478)] + [tuple(B.pt(z, a, 0.034)) for z, a in ((1.40, -2.75), (1.28, -3.05), (1.16, 2.80), (1.06, 2.40))] + [(0.25, 0.08, 0.99)])
    k.rigid(k.sweep("strap", strap, [(-0.022, -0.002), (0.022, -0.002), (0.022, 0.002), (-0.022, 0.002)], bag, side=(0, 1, 0)))
    return finish("postie")


def headscarf():
    """A woman in her fifties back from the shops: a South Asian family of the town (it had one
    since the sixties); a soft headscarf in a dark red print over her hair, tied under the chin; a
    long oatmeal cardigan open over a long print kameez and loose cream trousers, flat shoes; a
    carrier bag of shopping in each hand."""
    H = pk.Head("woman", BROWN, H_BLACK, crop="full", crop_a=0.9, iris=(0.06, 0.035, 0.015), blush=0.12, lip=mixc(BROWN, (0.30, 0.09, 0.09), 0.5), lip_a=0.6, liner=0.25, wrinkles=0.55,
                brow=(0.03, 0.02, 0.016), brow_w=0.65, brow_z=0.003, brow_arch=0.06, eye_shadow=0.35)
    fm = dict(FEMALE)
    fm.update(waist=1.0, hip=1.10, depth=0.98, limb=0.92, bust=0.03, belly=0.02, seat=0.01)
    B = pk.Body(H.skin, **fm)
    k = pk.k
    maroon = (0.20, 0.03, 0.05)
    scarf = paint("scarf", maroon, [{"c": (0, 0, 1.65), "r": (1, 1, 1), "col": (0.55, 0.40, 0.12), "a": 0.85, "soft": 1.0, "noise": 60.0, "thresh": 0.64, "width": 0.04},
                                    {"c": (0, 0, 1.65), "r": (1, 1, 1), "col": (0.08, 0.10, 0.20), "a": 0.7, "soft": 1.0, "noise": 70.0, "thresh": 0.64, "width": 0.04}],
                  weave=0.12, period=0.0025, mottle=0.1, mottle_scale=40.0, rough=0.6)

    def extras():
        pk.hood(scarf)
        # the knot under the chin and its two short ends
        kn = Vector((0.0, -0.068, 1.548))
        pk.hair_blob("knot", scarf, [("e", tuple(kn), (0.016, 0.012, 0.013)), ("c", tuple(kn), tuple(kn + Vector((0.020, -0.006, -0.050))), 0.011, 0.007),
                                     ("c", tuple(kn), tuple(kn + Vector((-0.016, -0.008, -0.055))), 0.011, 0.007)], tris=220, voxel=0.0025, smooth=3)
    H.build(extras)
    oat = (0.38, 0.32, 0.24)
    ck = dict(stripes=[dict(axis="x", period=0.006, duty=0.4, col=(0.0, 0.0, 0.0), a=0.25)], weave=0.3, period=0.004, wear=0.12, rough=0.95)
    card = paint("cardigan", oat, [zband(0.60, 0.64, mulc(oat, 0.7), a=0.7, soft=0.1)], **ck)
    cream = (0.46, 0.42, 0.33)
    kam = paint("kameez", cream, [{"c": (0, 0, 1.0), "r": (1, 1, 1), "col": (0.10, 0.22, 0.24), "a": 0.85, "soft": 1.0, "noise": 28.0, "thresh": 0.60, "width": 0.06},
                                  {"c": (0, 0, 1.0), "r": (1, 1, 1), "col": (0.40, 0.08, 0.10), "a": 0.7, "soft": 1.0, "noise": 16.0, "thresh": 0.64, "width": 0.05}], weave=0.05, period=0.003)
    B.neck()
    # the scarf's ends wrapped loosely round her neck under the knot
    k.set_part("body")
    NK = pk.Curve([(1.44, 0.108, 0.088, 0.10, 0.012), (1.50, 0.090, 0.084, 0.098, 0.014), (1.56, 0.080, 0.080, 0.096, 0.014)])
    pk.form("scarf_neck", NK, scarf, [1.445, 1.49, 1.53, 1.56], nseg=14, caps=(False, False), lip=(0, 0.02))
    B.pelvis(paint("seat", cream, weave=0.08, period=0.003, wear=0.05))
    B.garment("kameez", kam, 0.86, z1=1.475, off=0.008, closed=True, flare=0.010, yoke=0.02, ns=22)
    B.skirts(kam, z0=0.50, z1=0.88, off=0.010, flare=0.030, hang=0.90)
    v = lambda z: 0.30 + 0.06 * bump(z, 1.1, 0.2) + (0.20 * ((z - 1.30) / 0.15) ** 1.1 if z > 1.30 else 0.0)
    B.garment("cardigan", card, 0.80, off=0.020, a0=v, flare=0.016, yoke=0.026, hang=0.90,
              wr=lambda a, z: 0.003 * math.sin(z * 45 + 2.0 * math.sin(a * 3)) * bump(z, 1.0, 0.12))
    B.neck_fill(card, 1.458, 0.020, yoke=0.026, gap=0.55)
    B.skirts(paint("cardskirt", oat, [zband(0.60, 0.64, mulc(oat, 0.7), a=0.7, soft=0.1)], **ck), z0=0.60, z1=0.84, off=0.022, flare=0.035, hang=0.90)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, oat, [zband(0.822, 0.86, mulc(oat, 0.7), a=0.7, soft=0.1)], **ck)
        B.arm(s, sl, off=0.012)
        B.leg(s, paint("leg%d" % s, cream, [zband(0.07, 0.11, mulc(cream, 0.8), a=0.6, soft=0.3)], weave=0.08, period=0.003, wear=0.05), lw=1.10, hem_z=0.07)
    sm = paint("sole", (0.03, 0.025, 0.02), rough=0.7)
    for s in (1, -1):
        sh = paint("shoe%d" % s, (0.05, 0.03, 0.02), [zband(0.0, 0.02, (0.02, 0.015, 0.01), soft=0.2)], mottle=0.12, mottle_scale=50.0, rough=0.45)
        B.shoe(s, sh, sm, top=0.09, sole=0.020, heel=0.008, bulk=0.95)
    carrier_bag(1, col=(0.72, 0.72, 0.70), band=(0.05, 0.16, 0.42), name="bag")
    carrier_bag(-1, col=(0.66, 0.62, 0.30), band=(0.35, 0.06, 0.04), name="bag2")
    k.set_part("body")
    return finish("headscarf")


def goth():
    """A goth girl of sixteen or so: long black hair with a heavy fringe, kohl, dark plum lips;
    a black jumper with long sleeves over her hands, a short dark tartan skirt, purple and black
    striped tights, tall black boots; Walkman headphones on, the Walkman clipped at her waist."""
    tone = mixc(PALE, (0.58, 0.46, 0.42), 0.35)
    H = pk.Head("lass", tone, H_BLACK, crop="full", crop_a=0.95, iris=(0.10, 0.14, 0.12), blush=0.05, lip=(0.10, 0.02, 0.05), lip_a=0.9, liner=1.0,
                brow=(0.02, 0.015, 0.012), brow_w=0.5, brow_z=0.004, brow_arch=0.09, eye_shadow=0.9)
    fm = dict(FEMALE)
    fm.update(sh=0.88, waist=0.80, hip=0.96, depth=0.84, limb=0.80, bust=0.016)
    B = pk.Body(H.skin, **fm)
    k = pk.k
    black = (0.012, 0.012, 0.014)
    phones = paint("phones", (0.03, 0.03, 0.035), mottle=0.1, rough=0.4, surf="plastic")
    foam = paint("foam", (0.10, 0.10, 0.11), weave=0.4, period=0.002, rough=0.95)

    def extras():
        pk.style("bob", hair_mat(H_BLACK, 0.25), line=pk.LINE_WOMAN, jaw=1.50, count=110)
        # the headphones: a thin band over the crown and a foam pad on each ear
        band = [(0.093 * math.cos(t), 0.012, 1.640 + 0.142 * math.sin(t) ** 0.9) for t in [PI * i / 14 for i in range(15)]]
        k.tube("band", band, 0.0035, phones, segs=5)
        for s in (1, -1):
            k.cyl("pad", 0.024, 0.016, (s * 0.090, 0.010, 1.640), foam, rot=(0, PI / 2, 0), segs=12)
    H.build(extras)
    jm = paint("jumper", black, [zband(0.86, 0.90, (0.0, 0.0, 0.0), a=0.5, soft=0.1)], stripes=[dict(axis="x", period=0.005, duty=0.4, col=(0.03, 0.03, 0.035), a=0.6)],
               weave=0.3, period=0.004, wear=0.15, rough=0.95)
    B.neck()
    stripes = [dict(axis="z", period=0.05, duty=0.5, col=(0.12, 0.02, 0.20), a=1.0)]
    B.pelvis(paint("seat", black, mottle=0.03))
    B.garment("jumper", jm, 0.86, z1=1.478, off=0.016, closed=True, flare=0.012, ns=24,
              wr=lambda a, z: 0.004 * math.sin(z * 44 + 2.2 * math.sin(a * 3)) * bump(z, 1.0, 0.10) - 0.006 * bump(z, 0.87, 0.02))
    B.stand_collar(jm, top=1.52, gap=0.05, off=0.010, base_off=0.008, rim=0.004)
    tartan = paint("tartan", (0.07, 0.015, 0.02), stripes=[dict(axis="x", period=0.05, duty=0.25, col=(0.01, 0.01, 0.012), a=0.85), dict(axis="z", period=0.05, duty=0.25, col=(0.01, 0.01, 0.012), a=0.85),
                                                          dict(axis="x", period=0.05, duty=0.04, phase=0.5, col=(0.30, 0.25, 0.10), a=0.6)], weave=0.2, period=0.003, rough=0.9)
    B.garment("skirt_top", tartan, 0.84, z1=0.95, off=0.020, closed=True, yoke=0.0, ns=16, zs=[0.84, 0.90, 0.95])
    B.skirts(tartan, z0=0.66, z1=0.86, off=0.020, flare=0.05, hang=0.90)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, black, [zband(0.76, 0.80, (0.0, 0.0, 0.0), a=0.5)], stripes=[dict(axis="y", period=0.005, duty=0.4, col=(0.03, 0.03, 0.035), a=0.6)], weave=0.3, period=0.004, rough=0.95)
        B.arm(s, sl, off=0.012, cuff_z=0.775, wr_amt=1.3)
        lg = paint("leg%d" % s, black, stripes=stripes, weave=0.05, wear=0.05, rough=0.6)
        B.leg(s, lg, kind="slim", lw=0.98)
    boots(B, (0.010, 0.010, 0.011), sole=(0.02, 0.018, 0.016), top=0.22, toe_scuff=0.15)
    # the Walkman at her waist, and its lead up to the headphones
    k.set_part("body")
    k.rigid(k.box("walkman", (0.030, 0.085, 0.115), (0.172, -0.02, 0.92), paint("walkman", (0.30, 0.31, 0.33), [zband(0.94, 0.96, (0.05, 0.05, 0.06), soft=0.2)], mottle=0.08, rough=0.35, surf="metal"), bevel=0.006))
    lead = [(0.17, -0.06, 0.97)] + [tuple(B.pt(z, 0.5 - 0.3 * (z - 1.0) / 0.45, 0.022)) for z in (1.02, 1.12, 1.24, 1.36)] + [(0.07, -0.03, 1.50)]
    k.rigid(k.tube("lead", lead, 0.0018, phones, segs=4))
    return finish("goth")


def busker():
    """The busker in the market place: thirties, brown hair to his collar parted in the middle,
    a week's stubble; a red and green check shirt open over a grey T-shirt, faded jeans, brown
    boots. His guitar and its open case are the game's (`prop_folk` parts `guitar`, `case`)."""
    tone = mixc(FAIR, RUDDY, 0.5)
    H = pk.Head("wiry", tone, H_BROWN, crop="short", stubble=0.85, iris=GREEN_EYE, blush=0.30, wrinkles=0.3, weather=0.3)
    B = pk.Body(H.skin, sh=0.98, waist=0.96, depth=0.95, limb=0.96)
    H.build(lambda: pk.style("curtains", hair_mat(mixc(H_BROWN, H_MOUSE, 0.5), 0.35), line=pk.LINE_CROP, top=0.11, count=90))
    red, green = (0.24, 0.028, 0.024), (0.012, 0.012, 0.016)
    check = [dict(axis="x", period=0.06, duty=0.35, col=green, a=0.85), dict(axis="z", period=0.06, duty=0.35, col=green, a=0.85),
             dict(axis="x", period=0.06, duty=0.06, phase=0.5, col=(0.5, 0.45, 0.3), a=0.5)]
    sm = paint("shirt", red, stripes=check, weave=0.25, period=0.0035, wear=0.15, rough=0.9)
    tee = paint("tee", (0.24, 0.24, 0.25), weave=0.05, period=0.003, wear=0.08)
    B.neck()
    B.pelvis(paint("seat", (0.05, 0.085, 0.17), weave=0.3, period=0.0035, wear=0.2))
    B.under(tee, z0=0.93, keep=lambda a, z: abs(wrap(a)) < 0.8 or z > 1.36, off=0.003)
    v = lambda z: 0.30 + 0.06 * bump(z, 1.15, 0.2) + (0.26 * ((z - 1.34) / 0.12) ** 1.2 if z > 1.34 else 0.0)
    B.garment("shirt", sm, 0.86, off=0.013, a0=v, flare=0.008, ns=20,
              wr=lambda a, z: 0.004 * math.sin(z * 50 + 2.0 * math.sin(a * 3)) * bump(z, 1.05, 0.10))
    B.fold_collar(paint("scollar", red, stripes=check, weave=0.25, period=0.0035), ztop=1.505, leaf=0.036, gap=0.62, off=0.013, edge_off=0.020, point=0.028)
    for s in (1, -1):
        sl = paint("sleeve%d" % s, red, [zband(0.82, 0.86, mulc(red, 0.6), a=0.5)], stripes=check, weave=0.25, period=0.0035, wear=0.15, rough=0.9)
        B.arm(s, sl, off=0.010, wr_amt=1.2)
        B.leg(s, jeans_mat("jeans%d" % s, s * HIP_X, base=(0.05, 0.09, 0.18), fade=0.7), lw=1.04)
    boots(B, (0.18, 0.09, 0.04), top=0.16, toe_scuff=0.45)
    return finish("busker")


FOLK = {"pensioner": pensioner, "mum": mum, "postie": postie, "headscarf": headscarf, "goth": goth, "busker": busker}

PEOPLE = {"trackie": trackie, "shell": shell, "stripes": stripes, "redwhite": redwhite, "oldlad": oldlad, "puffer": puffer, "coat": coat, "workman": workman,
          "hoodie": hoodie, "denim": denim, "bobby_hivis": bobby_hivis, "bobby_jumper": bobby_jumper, "armed": armed,
          # the named cast
          "abraham": abraham, "sophi": sophi, "maureen": maureen, "lieutenant": lieutenant, "mallone": mallone, "constable": constable,
          "lad_one": lad_one, "lad_two": lad_two, "dealer": dealer, "brenda": brenda,
          # the lads on the scramblers
          "dazza": dazza, "kev": kev, "shaun": shaun,
          # more townsfolk, and the busker
          **FOLK,
          # the Genie (the bag of white dust: core/src/eggs/genie.rs), last
          "genie": genie,
          # the man by Hartwell's Yard (core/src/eggs/yardman.rs)
          "yardman": yardman,
          # the pair behind the pub (the arcade egg: core/src/eggs/arcade.rs)
          "ben": ben, "whyyou": whyyou}

if ARGS.get("list"):
    result = {"names": list(PEOPLE)}
elif ARGS.get("face"):
    # the faces and hands of exported files in the poses of hwm.FACE_POSES and HAND_POSES (no bake): face=1 only=player,trackie
    pk.begin()
    result = {nm: hwm.face_preview(nm if nm == "player" else "person_" + nm) for nm in (ONLY or ["player"] + list(PEOPLE))}
elif ARGS.get("skin"):
    # posed previews of exported, skinned files (no bake): skin=1 only=player,trackie [skinviews=knees,arms,neck] [poses=walk,sit]
    pk.begin()
    result = {}
    for nm in (ONLY or ["player"] + list(PEOPLE)):
        full = nm if nm == "player" else "person_" + nm
        kw = {}
        if ARGS.get("poses"):
            kw["poses"] = tuple(str(ARGS["poses"]).split(","))
        if ARGS.get("skinviews"):
            kw.update(views=[v for v in SKIN_VIEWS if v[0] in str(ARGS["skinviews"]).split(",")], tag="skinc", res=(1400, 900))
        result[nm] = hwm.skin_preview(full, **kw)
elif ARGS.get("chest"):
    # the trunk close up, front, three quarters each way, back and from above in front, in a few
    # poses side by side (backs of faces left out, as the game draws them, on a flat sky): any
    # gap in the clothes shows as sky. chest=1 only=abraham [poses=rest,sit,flex,aim]
    pk.begin()
    result = {}
    poses = tuple(str(ARGS.get("poses", "rest,sit,flex,aim")).split(","))
    sp = 1.0
    half = (len(poses) - 1) / 2 * sp
    d = (half + 0.6) / (18.0 / 85.0)
    views = [("front", (0.0, -d, 1.25), (0, 0, 1.2), 85), ("3q", (d * 0.5, -d * 0.87, 1.3), (0, 0, 1.2), 85), ("3qr", (-d * 0.5, -d * 0.87, 1.3), (0, 0, 1.2), 85),
             ("back", (0.0, d, 1.25), (0, 0, 1.2), 85), ("above", (0.0, -d * 0.9, 1.2 + d * 0.35), (0, 0, 1.2), 85)]
    for nm in (ONLY or ["player"] + list(PEOPLE)):
        full = nm if nm == "player" else "person_" + nm
        result[nm] = hwm.skin_preview(full, poses=poses, views=views, spacing=sp, res=(2400, 900), tag="chest", lift=False, samples=16)
elif ARGS.get("lineup"):
    names = [n if n == "player" else "person_" + n for n in (ONLY or ["player"] + list(PEOPLE)) if n == "player" or os.path.exists(os.path.join(hwm.GAME, "person_%s.hwm" % n))]
    pose = pk.WALK if ARGS.get("pose") == "walk" else None
    result = pk.render_models(str(ARGS.get("out", "person_lineup")), names, pose=pose, res=(int(ARGS.get("w", 3000)), int(ARGS.get("h", 760))), turn=float(ARGS.get("turn", 0)),
                              spacing=float(ARGS.get("spacing", 0.72)))
else:
    result = {}
    for nm in (ONLY or list(PEOPLE)):
        pk.begin()
        result[nm] = PEOPLE[nm]()
