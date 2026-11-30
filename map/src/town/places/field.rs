//! A playing field: the pitch and a running track inside railings, on a site that faces its
//! road at any angle.
use super::*;
use crate::roads::Net;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "field",
    build: Some(build),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    field(g, &at.f);
}

fn goal_f(g: &mut Gen, f: &F, x: f32, z: f32, back: f32) {
    let (wx, wz) = f.p(x, z);
    on_ground(g, wx, wz, |g| {
        for s in [-1.0f32, 1.0] {
            g.cbox(
                f,
                0xf0f0ec,
                x - 0.06,
                z + s * 2.75 - 0.06,
                x + 0.06,
                z + s * 2.75 + 0.06,
                0.1,
                2.3,
            );
            g.cbox(
                f,
                0xd8d8d2,
                x.min(x + back),
                z + s * 2.75 - 0.03,
                x.max(x + back),
                z + s * 2.75 + 0.03,
                2.2,
                2.26,
            );
            g.cbox(
                f,
                0xd8d8d2,
                x + back - 0.03,
                z + s * 2.75 - 0.03,
                x + back + 0.03,
                z + s * 2.75 + 0.03,
                0.1,
                2.26,
            );
            g.coll(
                f,
                x - 0.1,
                z + s * 2.75 - 0.1,
                x + 0.1,
                z + s * 2.75 + 0.1,
                2.4,
                false,
            );
        }
        g.cbox(
            f,
            0xf0f0ec,
            x - 0.06,
            z - 2.8,
            x + 0.06,
            z + 2.8,
            2.24,
            2.36,
        );
        g.cbox(
            f,
            0xd8d8d2,
            x + back - 0.03,
            z - 2.8,
            x + back + 0.03,
            z + 2.8,
            2.2,
            2.26,
        );
    });
}

/// A football pitch marked out on the grass: long axis along local x, centred on (0, zc).
fn pitch(g: &mut Gen, f: &F, zc: f32, hl: f32, hw: f32) {
    let (w, y, line) = (0.12, 0.15, 0xe9e9e2);
    g.gbox_lines(f, line, -hl, zc - hw, hl, zc + hw, w, y);
    g.gline(f, line, (0.0, zc - hw), (0.0, zc + hw), w, y);
    for k in 0..16 {
        let (a, b) = (k as f32 / 16.0 * TAU, (k + 1) as f32 / 16.0 * TAU);
        g.gline(
            f,
            line,
            (a.cos() * 4.6, zc + a.sin() * 4.6),
            (b.cos() * 4.6, zc + b.sin() * 4.6),
            w,
            y,
        );
    }
    for s in [-1.0f32, 1.0] {
        g.gline(
            f,
            line,
            (s * hl, zc - 10.0),
            (s * (hl - 8.0), zc - 10.0),
            w,
            y,
        );
        g.gline(
            f,
            line,
            (s * hl, zc + 10.0),
            (s * (hl - 8.0), zc + 10.0),
            w,
            y,
        );
        g.gline(
            f,
            line,
            (s * (hl - 8.0), zc - 10.0),
            (s * (hl - 8.0), zc + 10.0),
            w,
            y,
        );
        g.gline(
            f,
            line,
            (s * hl, zc - 4.6),
            (s * (hl - 2.8), zc - 4.6),
            w,
            y,
        );
        g.gline(
            f,
            line,
            (s * hl, zc + 4.6),
            (s * (hl - 2.8), zc + 4.6),
            w,
            y,
        );
        g.gline(
            f,
            line,
            (s * (hl - 2.8), zc - 4.6),
            (s * (hl - 2.8), zc + 4.6),
            w,
            y,
        );
        goal_f(g, f, s * hl, zc, s * 1.4);
    }
}

fn field(g: &mut Gen, c: &F) {
    g.top(c, T_GRASS, -31.0, -31.0, 31.0, 31.0, 0.12);
    SiteKit::perimeter(g, 30.5, (-3.0, 3.0), |g, a, b| {
        g.railing(c, a, b, 1.8, true)
    });
    pitch(g, c, 6.0, 26.0, 16.0);
    // a sprint track down the front: six lanes
    for k in 0..7 {
        let z = -26.0 + k as f32 * 1.22;
        g.gline(c, 0xe9e9e2, (-27.0, z), (27.0, z), 0.07, 0.15);
    }
    for x in [-27.0f32, 27.0] {
        g.gline(c, 0xe9e9e2, (x, -26.0), (x, -18.68), 0.07, 0.15);
    }
    for (x, z, h) in [
        (-28.0, 27.5, 10.0),
        (-12.0, 28.0, 12.0),
        (8.0, 28.0, 9.0),
        (27.0, 27.0, 11.0),
    ] {
        let (wx, wz) = c.p(x, z);
        g.tree(wx, wz, h);
    }
    let (x, z) = c.p(20.0, -14.0);
    g.c.pickups.push((x, z));
}
