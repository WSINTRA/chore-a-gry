//! The shooting box on The Quarry's shoulder: a little domed prospect house, its doorway down its
//! hill; a stand-in always drawn far off.
use super::*;
use crate::roads::layout::Place;
use crate::roads::{self, sub, unit, Net, P};
use crate::town::far::col;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "folly",
    build: Some(build),
    far: Some(far),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, n: &Net, at: &At) {
    let (x, z) = (at.pl.x, at.pl.z);
    folly(g, x, z, folly_face(n, x, z));
}

/// Its walls and dome, a little inside the real ones, always drawn (a light box on the
/// hillside from the town; it must not pop in at 320 m).
fn far(out: &mut FarCell, pl: &Place) {
    let f = F::facing(pl.x, pl.z, folly_face(roads::net(), pl.x, pl.z));
    let gy = folly_base(&f);
    col(&mut out.hard, 0xb0a07e).cuboid_m(
        &f.mat(0.0, gy + 1.7, 0.0),
        v3(4.3, 3.6, 4.3),
        (1.0, 1.0, 1.0),
    );
    let quarter = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), PI / 4.0).to_homogeneous();
    col(&mut out.hard, 0xa8987a).prism(
        &(f.mat(0.0, gy + 3.5, 0.0) * quarter),
        2.8,
        0.2,
        2.1,
        4,
        true,
    );
}

/// Which way a folly's front (its doorway) looks: down its hill, away from the summit.
fn folly_face(n: &Net, x: f32, z: f32) -> P {
    n.layout
        .hills
        .iter()
        .min_by(|a, b| a.polar([x, z]).0.total_cmp(&b.polar([x, z]).0))
        .map_or([-1.0, 0.0], |h| unit(sub([x, z], h.c)))
}

/// The floor of a folly standing in frame `f`: the highest ground under it.
fn folly_base(f: &F) -> f32 {
    let mut h = f32::MIN;
    for i in 0..=4 {
        for j in 0..=4 {
            let (x, z) = f.p(-2.55 + 5.1 * i as f32 / 4.0, -2.55 + 5.1 * j as f32 / 4.0);
            h = h.max(ground_y(x, z));
        }
    }
    h
}

/// The shooting box on The Quarry's south-west shoulder (a `folly`, `map/MAP.md`): a little
/// late-18th-century prospect house, square, of coursed dressed sandstone on a plinth, with a
/// moulded cornice and a square stone ogee dome with a ball finial; a doorway in the front (its
/// `face`, down the hill) and a window in each other wall. As it was in the 1990s: the door and
/// shutters long gone, dark inside, the weather vane bent. Its terrace is a `pitch` area.
fn folly(g: &mut Gen, cx: f32, cz: f32, face: [f32; 2]) {
    const H: f32 = 2.25;
    const T: f32 = 0.4;
    const Y0: f32 = 0.45;
    const Y1: f32 = 3.4;
    let f = F::facing(cx, cz, face);
    let base = folly_base(&f);
    g.lifted(base, |g| {
        let st = T_PRISON_STONE;
        // the plinth
        g.tblock(&f, st, -H - 0.3, -H - 0.3, H + 0.3, H + 0.3, -1.2, Y0);
        let inner = H - T;
        // (half-width, sill, head) of the doorway and the windows
        let door = (0.55, Y0, 2.6);
        let win = (0.42, 1.35, 2.45);
        // front (-z): the doorway
        for (x0, x1) in [(-H, -door.0), (door.0, H)] {
            g.tblock(&f, st, x0, -H, x1, -inner, Y0, Y1);
        }
        g.tblock(&f, st, -door.0, -H, door.0, -inner, door.2, Y1);
        // back (+z) and the two sides: a window each
        g.tblock(&f, st, -H, inner, -win.0, H, Y0, Y1);
        g.tblock(&f, st, win.0, inner, H, H, Y0, Y1);
        g.tblock(&f, st, -win.0, inner, win.0, H, Y0, win.1);
        g.tblock(&f, st, -win.0, inner, win.0, H, win.2, Y1);
        for (x0, x1) in [(-H, -inner), (inner, H)] {
            g.tblock(&f, st, x0, -inner, x1, -win.0, Y0, Y1);
            g.tblock(&f, st, x0, win.0, x1, inner, Y0, Y1);
            g.tblock(&f, st, x0, -win.0, x1, win.0, Y0, win.1);
            g.tblock(&f, st, x0, -win.0, x1, win.0, win.2, Y1);
        }
        // the dark inside and its floor of flags
        g.cbox(
            &f,
            0x1a1814,
            -inner + 0.02,
            -inner + 0.02,
            inner - 0.02,
            inner - 0.02,
            Y0,
            Y1 - 0.05,
        );
        g.cbox(
            &f,
            0x6e6658,
            -inner,
            -inner,
            inner,
            inner,
            Y0 - 0.05,
            Y0 + 0.02,
        );
        // the moulded cornice: a band and a projecting course over it
        g.tblock(
            &f,
            st,
            -H - 0.06,
            -H - 0.06,
            H + 0.06,
            H + 0.06,
            Y1,
            Y1 + 0.16,
        );
        g.tblock(
            &f,
            st,
            -H - 0.22,
            -H - 0.22,
            H + 0.22,
            H + 0.22,
            Y1 + 0.16,
            Y1 + 0.34,
        );
        // the square ogee dome: swelling, then drawn in to a neck (half-widths by height)
        let quarter =
            UnitQuaternion::from_axis_angle(&Vector3::y_axis(), PI / 4.0).to_homogeneous();
        let prof = [
            (0.0, 2.05),
            (0.35, 2.08),
            (0.7, 1.9),
            (1.0, 1.55),
            (1.25, 1.1),
            (1.45, 0.7),
            (1.65, 0.42),
            (1.85, 0.24),
            (2.0, 0.16),
        ];
        let y = Y1 + 0.34;
        for w in prof.windows(2) {
            let ((ya, ra), (yb, rb)) = (w[0], w[1]);
            let m = f.mat(0.0, y + ya, 0.0) * quarter;
            g.p.col(0xa8987a).prism(
                &m,
                ra * std::f32::consts::SQRT_2,
                rb * std::f32::consts::SQRT_2,
                yb - ya,
                4,
                true,
            );
        }
        // the ball finial on its neck, and what is left of the vane
        let (fx, fz) = f.p(0.0, 0.0);
        g.p.col(0xa8987a)
            .prism(&tr(fx, y + 2.0, fz), 0.1, 0.1, 0.25, 8, true);
        g.p.solid.ball(
            v3(fx, y + 2.45, fz),
            v3(0.24, 0.24, 0.24),
            8,
            6,
            pal_uv(0xa8987a),
        );
        g.p.col(0x2a2a28)
            .prism(&tr(fx, y + 2.65, fz), 0.02, 0.02, 0.7, 4, true);
        let bent = tr(fx + 0.12, y + 3.25, fz)
            * UnitQuaternion::from_euler_angles(0.0, 0.6, 0.9).to_homogeneous();
        g.p.col(0x2a2a28)
            .cuboid_m(&bent, v3(0.5, 0.03, 0.12), (1.0, 1.0, 1.0));
        g.coll(&f, -H - 0.3, -H - 0.3, H + 0.3, H + 0.3, Y1 + 2.4, true);
    });
}
