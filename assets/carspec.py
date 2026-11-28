# Dimensions and features of the eight vehicles and the farm pickup (see cars.py). Lengths and widths follow
# game/src/sim.rs `Spec`; heights, wheel radii and axle positions follow game/src/models.rs `shape`.
# x forward, z up; `top` and `belt` are side-view profiles (x, z) of the roof line and waistline.
# `xf`/`xr` are the ends of the body shell; the bumpers stand proud of them.
import math


def circ(y, z, r, n=14):
    return [(y + r * math.cos(i / n * 2 * math.pi), z + r * math.sin(i / n * 2 * math.pi)) for i in range(n)]


SPECS = {}

SPECS["hatch"] = dict(          # rounded mid-90s three-door supermini
    tint=0xb01c1c, reg="P417 KVN",
    xr=-1.785, xf=1.765, W2=0.81, H=1.43, z0=0.20, wr=0.60, top_r=0.09, rf=0.06,
    top=[(1.765, 0.70), (1.67, 0.775), (0.99, 0.93), (0.38, 1.40), (-0.30, 1.43), (-1.22, 1.395), (-1.65, 0.98), (-1.785, 0.90)],
    belt=[(1.765, 0.70), (0.99, 0.885), (0.3, 0.915), (-1.4, 0.955), (-1.785, 0.93)],
    front=dict(rc=0.34, pc=0.84, n=2.4, bulge=0.07, rake=0.25, df=0.5, zref=0.40),
    rear=dict(rc=0.30, pc=0.86, n=2.6, bulge=0.05, rake=0.12, df=0.4, zref=0.40),
    r=0.28, axle=(1.24, -1.20), tyre_w=0.165, track=0.71,
    screen=(0.98, 0.41), door=(-0.42, 0.87), sill=0.30, dwin_x1=0.70,
    side_wins=[(-1.30, -0.50)],
    rear_style="hatch", tailgate_x=-1.235, tailgate_u=(0.72, 0.84), rscreen=(-1.59, -1.28), rscreen_u=0.66,
    bump_f=(0.50, 0.21), bump_r=(0.52, 0.22),
    nose=dict(lamp=[(0.28, 0.555), (0.575, 0.565), (0.575, 0.645), (0.28, 0.672)], grille=(0.24, 0.578, 0.652), slats=2,
              indicator=(1.60, 1.745, 0.565, 0.648), intake=(0.9, 0.26, 0.32)),
    tail=dict(lamp=[(0.53, 0.58), (0.645, 0.58), (0.645, 0.80), (0.53, 0.82)], lid=(0.50, 0.545), plate_z=0.655, handle=0.765),
    rub_z=0.56, fuel=(-1.06, 0.76),
    seat_x=-0.06, bench=(-0.86, 1.20), shelf=(-1.66, -1.05),
)

SPECS["mini"] = dict(           # boxy 80s city hatchback
    tint=0xc4b488, reg="E862 TBR", wheel="steel",
    xr=-1.64, xf=1.635, W2=0.78, H=1.36, z0=0.20, wr=0.635, top_r=0.045, rf=0.035, crown=0.022,
    top=[(1.635, 0.745), (1.56, 0.80), (0.84, 0.895), (0.36, 1.33), (-0.30, 1.36), (-1.20, 1.345), (-1.55, 0.93), (-1.64, 0.885)],
    belt=[(1.635, 0.745), (0.84, 0.86), (0.2, 0.875), (-1.3, 0.885), (-1.64, 0.87)],
    front=dict(rc=0.20, pc=0.90, n=3.0, bulge=0.03, rake=0.12, df=0.35, zref=0.40),
    rear=dict(rc=0.18, pc=0.90, n=3.0, bulge=0.025, rake=0.05, df=0.3, zref=0.40),
    r=0.26, axle=(1.12, -1.10), tyre_w=0.145, track=0.68, barrel=0.008,
    screen=(0.84, 0.38), door=(-0.40, 0.76), sill=0.29, dwin_x1=0.60,
    side_wins=[(-1.22, -0.48)],
    rear_style="hatch", tailgate_x=-1.22, tailgate_u=(0.66, 0.84), rscreen=(-1.49, -1.26), rscreen_u=0.60,
    bump_f=(0.50, 0.22), bump_r=(0.50, 0.22),
    nose=dict(lamp=[(0.37, 0.575), (0.60, 0.575), (0.60, 0.695), (0.37, 0.695)], lamp_r=0.012, grille=(0.335, 0.585, 0.685), slats=4,
              indicator=(1.50, 1.62, 0.59, 0.685), intake=(0.7, 0.265, 0.31)),
    tail=dict(lamp=[(0.50, 0.56), (0.625, 0.56), (0.625, 0.785), (0.50, 0.785)], lamp_r=0.01, lid=(0.47, 0.54), plate_z=0.64, handle=0.74),
    rub_z=0.53, fuel=(-0.98, 0.72),
    seat_x=-0.08, seat_w=0.47, seat_y=0.34, bench=(-0.82, 1.14), shelf=(-1.55, -1.02),
)

SPECS["sedan"] = dict(          # early-90s family saloon, four doors
    tint=0xb4b8bc, reg="L253 HPY",
    xr=-2.135, xf=2.125, W2=0.86, H=1.39, z0=0.20, wr=0.62, top_r=0.07, rf=0.05,
    top=[(2.125, 0.71), (2.02, 0.79), (1.02, 0.95), (0.42, 1.365), (-0.2, 1.39), (-0.90, 1.375), (-1.46, 0.99), (-2.03, 0.95), (-2.135, 0.895)],
    belt=[(2.125, 0.71), (1.02, 0.90), (0.4, 0.93), (-1.4, 0.955), (-2.135, 0.93)],
    front=dict(rc=0.26, pc=0.90, n=2.8, bulge=0.04, rake=0.18, df=0.45, zref=0.40),
    rear=dict(rc=0.24, pc=0.90, n=2.8, bulge=0.03, rake=0.06, df=0.4, zref=0.40),
    r=0.30, axle=(1.32, -1.30), tyre_w=0.175, track=0.75,
    screen=(1.01, 0.45), door=(-0.08, 0.93), sill=0.30, dwin_x1=0.76,
    rear_doors=[(-0.90, -0.10, -0.83, -0.155)],
    rear_style="boot", rscreen=(-1.40, -0.95), boot_x=-1.50, boot_u=0.86,
    bump_f=(0.50, 0.21), bump_r=(0.52, 0.22),
    nose=dict(lamp=[(0.36, 0.585), (0.655, 0.585), (0.655, 0.675), (0.36, 0.685)], lamp_r=0.015, grille=(0.33, 0.60, 0.675), slats=3,
              indicator=(1.955, 2.105, 0.59, 0.675), intake=(1.0, 0.27, 0.33)),
    tail=dict(lamp=[(0.30, 0.655), (0.70, 0.655), (0.70, 0.79), (0.30, 0.79)], lamp_r=0.012, bands="y", lid=(0.70, 0.81), plate_z=0.72),
    rub_z=0.58, fuel=(-1.72, 0.80),
    seat_x=0.0, bench=(-0.92, 1.30), shelf=(-1.44, -1.02), cabin_rear=-1.47,
)

SPECS["police"] = dict(SPECS["sedan"], cop=True, reg="R552 GNL", scale=(4.2 / 4.4, 1.70 / 1.72), stripe=(0.60, 0.77),
                       extras=("cop",), bar_x=0.05, bar_w=1.06, letters=[(0.18, 0.76, 0.80, 0.916)], cloth=(0.05, 0.05, 0.055))

SPECS["sports"] = dict(         # hot hatch: flared arches, deep bumpers, whale-tail spoiler, alloys
    tint=0x1f2f5a, reg="N908 JDC", wheel=("alloy", 5, 0.17), dish=0.02,
    xr=-1.94, xf=1.84, W2=0.86, H=1.37, z0=0.18, wr=0.60, top_r=0.08, rf=0.05,
    top=[(1.84, 0.665), (1.74, 0.745), (0.98, 0.905), (0.38, 1.335), (-0.30, 1.37), (-1.12, 1.34), (-1.72, 0.96), (-1.94, 0.90)],
    belt=[(1.84, 0.665), (0.98, 0.86), (0.3, 0.89), (-1.4, 0.93), (-1.94, 0.91)],
    front=dict(rc=0.30, pc=0.86, n=2.6, bulge=0.06, rake=0.22, df=0.5, zref=0.40),
    rear=dict(rc=0.26, pc=0.88, n=2.6, bulge=0.04, rake=0.10, df=0.4, zref=0.40),
    r=0.31, axle=(1.30, -1.22), tyre_w=0.195, track=0.765, flare=0.03, flare_w=0.075, arch=0.055,
    screen=(0.97, 0.41), door=(-0.42, 0.89), sill=0.28, dwin_x1=0.72,
    side_wins=[(-1.22, -0.50)],
    rear_style="hatch", tailgate_x=-1.13, tailgate_u=(0.62, 0.84), rscreen=(-1.62, -1.18), rscreen_u=0.60,
    bump_f=(0.50, 0.16), bump_r=(0.52, 0.18), bump_out=0.045, bumper_paint=True, mirror_paint=True,
    nose=dict(lamp=[(0.30, 0.545), (0.63, 0.55), (0.63, 0.625), (0.30, 0.64)], bulbs=(-0.085, 0.085), grille=(0.26, 0.565, 0.625), slats=1,
              indicator=(1.68, 1.82, 0.55, 0.625), intake=(0.75, 0.21, 0.29), fogs=(0.56, 0.27, 0.055)),
    tail=dict(lamp=[(0.50, 0.60), (0.685, 0.60), (0.685, 0.79), (0.50, 0.80)], lid=(0.47, 0.56), plate_z=0.67, handle=0.77),
    fuel=(-1.10, 0.76), cloth=(0.045, 0.045, 0.05), fleck=(0.5, 0.05, 0.05),
    seat_x=-0.06, bench=(-0.86, 1.26), shelf=(-1.66, -1.02), extras=("sports",),
)

SPECS["jeep"] = dict(           # big square luxury 4x4
    tint=0x1f4a34, reg="M64 RFT", wheel=("alloy", 3, 0.30), dish=0.03, tyre_square=1.0,
    xr=-2.16, xf=2.16, W2=0.91, H=1.78, z0=0.44, wr=0.80, top_r=0.035, rf=0.035, crown=0.02, barrel=0.006, tuck=0.03,
    top=[(2.16, 1.03), (2.10, 1.075), (0.80, 1.13), (0.50, 1.75), (0.1, 1.78), (-2.05, 1.78), (-2.16, 1.765)],
    belt=[(2.16, 1.03), (0.80, 1.085), (0.4, 1.10), (-2.16, 1.10)],
    front=dict(rc=0.12, pc=0.93, n=3.0, bulge=0.015, rake=0.0, df=0.3, zref=0.6),
    rear=dict(rc=0.07, pc=0.965, n=2.0, bulge=0.015, rake=0.0, df=0.3, zref=0.6),
    r=0.39, axle=(1.32, -1.25), tyre_w=0.235, track=0.765, arch=0.08, flare=0.008,
    screen=(0.80, 0.51), door=(0.0, 0.80), sill=0.54, dwin_x1=0.70,
    rear_doors=[(-0.76, -0.02, -0.70, -0.075)], side_wins=[(-2.02, -0.86)],
    rear_style="flat",
    bump_f=(0.68, 0.50), bump_r=(0.68, 0.50), bump_out=0.05, bump_style="box", plastic=(0.02, 0.02, 0.022),
    nose=dict(lamp=circ(0.65, 0.895, 0.088), lamp_r=0.0, grille=(0.52, 0.81, 0.985), slats=5, amber=[(0.565, 0.735, 0.725, 0.778)], plate_z=0.59),
    tail=dict(lamp=[(0.715, 0.72), (0.80, 0.72), (0.80, 1.04), (0.715, 1.04)], lamp_r=0.01, lid=(0.69, 0.60), split=1.085, rwin=(0.60, 1.17, 1.66),
              plate_z=0.84, handle=1.03),
    rub_z=0.78, fuel=(-1.80, 0.98), handle_drop=0.12,
    seat_x=-0.10, seat_h=0.30, seat_w=0.54, seat_y=0.40, dash_depth=0.32, bench=(-0.86, 1.44), shelf=(-2.08, -0.98), extras=("jeep",),
    cloth=(0.16, 0.12, 0.075), fleck=(0.3, 0.22, 0.12), aerial=(0.9, 0.72), see=0.42,
)

SPECS["van"] = dict(            # panel van
    tint=0xe8e6de, reg="K731 WAJ", wheel="steel",
    xr=-2.36, xf=2.33, W2=0.98, H=1.96, z0=0.30, wr=0.86, top_r=0.05, rf=0.05, barrel=0.004, tuck=0.03,
    top=[(2.33, 0.94), (2.25, 1.02), (1.86, 1.14), (1.30, 1.86), (0.9, 1.94), (0.3, 1.96), (-2.25, 1.96), (-2.36, 1.94)],
    belt=[(2.33, 0.94), (1.86, 1.10), (1.2, 1.16), (-2.36, 1.18)],
    front=dict(rc=0.20, pc=0.88, n=2.8, bulge=0.03, rake=0.15, df=0.35, zref=0.48),
    rear=dict(rc=0.07, pc=0.965, n=2.0, bulge=0.0, rake=0.0, df=0.3, zref=0.5),
    r=0.33, axle=(1.50, -1.45), tyre_w=0.185, track=0.865, arch=0.07,
    screen=(1.86, 1.32), door=(0.25, 1.08), sill=0.50, dwin_x1=1.02, mirror_x=1.05,
    side_wins=[(1.14, 1.70)],
    rear_style="flat",
    bump_f=(0.62, 0.34), bump_r=(0.56, 0.36), bump_out=0.04,
    nose=dict(lamp=[(0.50, 0.70), (0.74, 0.70), (0.74, 0.87), (0.50, 0.87)], lamp_r=0.015, grille=(0.46, 0.705, 0.865), slats=4,
              indicator=(2.17, 2.31, 0.72, 0.86), intake=(1.0, 0.39, 0.45)),
    tail=dict(lamp=[(0.80, 0.62), (0.885, 0.62), (0.885, 0.98), (0.80, 0.98)], lamp_r=0.01, lid=(0.78, 0.52), vsplit=True, rwin=(0.70, 1.25, 1.72, 0.09),
              plate_z=0.465, plate_on_bumper=True),
    rub_z=0.62, fuel=(-0.30, 0.80), handle_drop=0.14, wipers=(-0.45, 0.08), aerial=(1.2, 0.5),
    seat_x=0.42, seat_h=0.26, floor_h=0.37, dash_depth=0.72, firewall=1.80, cabin_rear=0.20, rear_wall_full=True, humps=False,
    extras=("van", "rack"),
)

SPECS["pickup"] = dict(         # small late-90s single-cab farm pickup: a flat deck with drop sides behind the cab
    tint=0x4a5a3a, reg="R318 DVN", wheel="steel", tyre_square=1.0,
    xr=-2.20, xf=2.10, W2=0.82, H=1.60, z0=0.36, wr=0.70, top_r=0.05, rf=0.045, crown=0.02, barrel=0.006, tuck=0.03,
    top=[(2.10, 0.93), (2.02, 0.985), (1.02, 1.05), (0.60, 1.565), (0.25, 1.60), (-0.36, 1.59), (-0.50, 1.05), (-2.12, 1.02), (-2.20, 0.99)],
    belt=[(2.10, 0.93), (1.02, 1.00), (0.5, 1.01), (-2.20, 0.985)],
    front=dict(rc=0.16, pc=0.92, n=2.8, bulge=0.02, rake=0.08, df=0.35, zref=0.5),
    rear=dict(rc=0.07, pc=0.965, n=2.0, bulge=0.0, rake=0.0, df=0.3, zref=0.5),
    r=0.34, axle=(1.30, -1.25), tyre_w=0.20, track=0.72, arch=0.07,
    screen=(1.02, 0.62), door=(-0.30, 0.86), sill=0.47, dwin_x1=0.74,
    rear_style="flat",
    bump_f=(0.60, 0.40), bump_r=(0.58, 0.40), bump_out=0.045, bump_style="box",
    nose=dict(lamp=[(0.46, 0.74), (0.70, 0.74), (0.70, 0.88), (0.46, 0.88)], lamp_r=0.015, grille=(0.42, 0.745, 0.875), slats=3,
              indicator=(1.95, 2.08, 0.75, 0.87), intake=(0.9, 0.44, 0.50)),
    tail=dict(lamp=[(0.66, 0.66), (0.76, 0.66), (0.76, 0.92), (0.66, 0.92)], lamp_r=0.01, lid=(0.62, 0.60), plate_z=0.78, handle=0.93),
    rub_z=0.70, fuel=(-0.90, 0.86), handle_drop=0.12,
    seat_x=-0.16, seat_h=0.28, floor_h=0.06, dash_depth=0.36, cabin_rear=-0.40, rear_wall_full=True, humps=False,
    extras=("pickup",),
)

SPECS["swat"] = dict(SPECS["van"], cop=True, reg="N193 UBB", r=0.36, floor_h=0.43, scale=(5.2 / 4.8, 2.06 / 1.96), stripe=(0.78, 0.99),
                     extras=("van", "swat", "cop"), bar_x=0.95, bar_w=1.30, letters=[(-1.85, -0.55, 1.10, 1.36)], cloth=(0.05, 0.05, 0.055))
