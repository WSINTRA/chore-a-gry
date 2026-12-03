//! The speed humps of a road as they are drawn (`roads::humps` says where they are and how
//! high): each a skin of tarmac laid over the carriageway to the hump's own shape (the same
//! function what stands on it is asked, so feet and tyres are on what is seen), the white
//! triangles painted on the ramp each lane comes to it by, and a warning triangle on a post
//! where a street with humps is come into from one without.
use super::edges::Sec;
use super::lxing::{rect, shape};
use super::*;
use crate::roads::humps::{self, Hump};

/// Slices along a hump, and the offsets across a round-top one where its skin bends.
const SLICES: usize = 12;
/// Pieces a cushion's ramp and side are each cut into.
const CUT: usize = 4;
const POST_GREY: u32 = 0x8a8c88;
const SIGN_RED: u32 = 0xb8231e;
const SIGN_WHITE: u32 = 0xeeeee8;
const BLACK: u32 = 0x161616;

/// The section of edge `e` at `s` along it.
fn sec(n: &Net, gr: &ground::Ground, e: u32, s: f32) -> Sec {
    let (p, d) = n.edges[e as usize].at(s);
    Sec { p, l: left(d), y: gr.profile(n, e, s), s }
}

/// The humps of edge `e` whose middles are in the tile at (`x0`, `z0`), and the signs for them.
pub(super) fn edge_humps(g: &mut Gen, n: &Net, gr: &ground::Ground, e: u32, x0: f32, z0: f32) {
    let hs = humps::on(e);
    if hs.is_empty() {
        return;
    }
    let ed = &n.edges[e as usize];
    let c = ed.class;
    layers::mark(g, Layer::Carriageway);
    for h in hs {
        if !inside(x0, z0, ed.at(h.s).0) {
            continue;
        }
        // where its skin bends across the road: a round-top's two tapers, a cushion's sides
        // (a cushion's corners, where a ramp meets a side, are not flat: cut small, so that
        // what is drawn is the shape stood on to a millimetre or two)
        let across: Vec<f32> = if h.cushions {
            let (w, t) = (humps::CUSHION_WIDE * 0.5, humps::CUSHION_SIDE);
            [-1.0f32, 1.0].iter().flat_map(|s| (0..=CUT).map(move |k| s * c.lane() - w + t * k as f32 / CUT as f32).chain((0..=CUT).map(move |k| s * c.lane() + w - t + t * k as f32 / CUT as f32))).collect()
        } else {
            let w = c.half() - humps::GUTTER;
            vec![-w, -w + humps::TAPER, w - humps::TAPER, w]
        };
        let half = h.len() * 0.5;
        // (a cushion's ramps end where its flat top begins: a slice's edge there)
        let along: Vec<f32> = if h.cushions {
            (0..=CUT).map(|k| -half + humps::CUSHION_RAMP * k as f32 / CUT as f32).chain((0..=CUT).map(|k| half - humps::CUSHION_RAMP + humps::CUSHION_RAMP * k as f32 / CUT as f32)).collect()
        } else {
            (0..=SLICES).map(|k| -half + h.len() * k as f32 / SLICES as f32).collect()
        };
        let (tu, tv) = tile_m(T_TARMAC);
        for w in along.windows(2) {
            let (a, b) = (sec(n, gr, e, h.s + w[0]), sec(n, gr, e, h.s + w[1]));
            for (k, o) in across.windows(2).enumerate() {
                // (between a pair of cushions and outside them there is only the road)
                if h.cushions && k == 2 * CUT + 1 {
                    continue;
                }
                let up = |ds: f32, off: f32| SKIN + humps::shape(h, c, ds, off);
                let q = [g.at(&a, o[1], up(w[0], o[1])), g.at(&a, o[0], up(w[0], o[0])), g.at(&b, o[0], up(w[1], o[0])), g.at(&b, o[1], up(w[1], o[1]))];
                g.p.tex(T_TARMAC).quad(q, q.map(|v| (v.x / tu, v.z / tv)));
            }
        }
        triangles(g, n, gr, e, h);
    }
    layers::mark(g, Layer::Furniture);
    signs(g, n, gr, e, x0, z0);
    layers::mark(g, Layer::Carriageway);
}

/// The white triangles: two on the ramp each lane climbs, their points up the hump.
fn triangles(g: &mut Gen, n: &Net, gr: &ground::Ground, e: u32, h: &Hump) {
    let c = n.edges[e as usize].class;
    let half = h.len() * 0.5;
    // (a round-top's run from the road nearly to its crest, as they were painted)
    let reach = if h.cushions { humps::CUSHION_RAMP } else { 1.7 };
    let wide = if h.cushions { 0.26 } else { 0.375 };
    // (the lane going towards the edge's far end keeps left of its centre line: it comes to
    // the hump from its near side)
    for (lane, from) in [(c.lane(), -1.0f32), (-c.lane(), 1.0)] {
        for mid in if h.cushions { vec![lane - 0.38, lane + 0.38] } else { vec![lane - 0.55, lane + 0.55] } {
            const N: usize = 6;
            for k in 0..N {
                let (t0, t1) = (k as f32 / N as f32, (k + 1) as f32 / N as f32);
                let (d0, d1) = (from * (half - reach * t0), from * (half - reach * t1));
                let (a, b) = (sec(n, gr, e, h.s + d0), sec(n, gr, e, h.s + d1));
                let (w0, w1) = (wide * (1.0 - t0), wide * (1.0 - t1));
                let up = |ds: f32, off: f32| PAINT + humps::shape(h, c, ds, off);
                let q = [g.at(&a, mid + w0, up(d0, mid + w0)), g.at(&a, mid - w0, up(d0, mid - w0)), g.at(&b, mid - w1, up(d1, mid - w1)), g.at(&b, mid + w1, up(d1, mid + w1))];
                // (whichever way along the road the ramp is climbed, the paint faces up)
                let q = if from < 0.0 { q } else { [q[1], q[0], q[3], q[2]] };
                g.p.col(WHITE).quad(q, [(0.0, 0.0); 4]);
            }
        }
    }
}

/// Where the warning signs of edge `e` stand and the way each faces: before the first hump
/// from each end at which the street is come into from a road without humps, on the left of
/// those coming in, at the back of the kerb.
pub(crate) fn sign_spots(n: &Net, e: u32) -> Vec<(P, P)> {
    let hs = humps::on(e);
    let ed = &n.edges[e as usize];
    let mut out = vec![];
    if hs.is_empty() {
        return out;
    }
    let named = |o: u32| n.layout.humps.iter().any(|h| h.0 == n.name(o));
    for (node, s, fwd) in [(ed.a, hs[0].s - 12.0, true), (ed.b, hs[hs.len() - 1].s + 12.0, false)] {
        let others: Vec<u32> = n.nodes[node as usize].out.iter().map(|o| o.0).filter(|o| *o != e).collect();
        if !others.is_empty() && others.iter().all(|o| named(*o)) {
            continue;
        }
        let (p, d) = ed.at(s);
        let travel = if fwd { d } else { mul(d, -1.0) };
        // (the left of those coming in: left of the edge going forward, right of it going back)
        let side = if fwd { 1.0 } else { -1.0 };
        let q = add(p, mul(left(d), side * (ed.class.half() + ed.class.verge() + 0.55)));
        out.push((q, mul(travel, -1.0)));
    }
    out
}

fn signs(g: &mut Gen, n: &Net, _gr: &ground::Ground, e: u32, x0: f32, z0: f32) {
    for (q, face) in sign_spots(n, e) {
        if inside(x0, z0, q) {
            warning_sign(g, q, face);
        }
    }
}

/// The warning triangle with a hump in it over a plate, on a post at `q` facing `face`.
fn warning_sign(g: &mut Gen, q: P, face: P) {
    let f = F::facing(q[0], q[1], face);
    on_ground(g, q[0], q[1], |g| {
        g.p.col(POST_GREY).prism(&tr(q[0], 0.0, q[1]), 0.04, 0.04, 2.75, 8, true);
        let (cy, r) = (2.3, 0.5);
        let tri = |k: f32| [(0.0, cy + r * k), (-0.866 * r * k, cy - 0.5 * r * k), (0.866 * r * k, cy - 0.5 * r * k)];
        let z = 0.06;
        shape(g, &f, 0x7a7c78, &tri(1.04), z - 0.012);
        shape(g, &f, SIGN_RED, &tri(1.0), z);
        shape(g, &f, SIGN_WHITE, &tri(0.72), z + 0.004);
        // the hump: the road as a bar, and a round back on it
        let (gy, gw) = (cy - 0.15, 0.2);
        rect(g, &f, BLACK, -gw, gw, gy - 0.018, gy + 0.012, z + 0.008);
        let back: Vec<(f32, f32)> = (0..=8).map(|k| {
            let a = std::f32::consts::PI * k as f32 / 8.0;
            (0.13 * a.cos(), gy + 0.01 + 0.075 * a.sin())
        }).collect();
        shape(g, &f, BLACK, &back, z + 0.008);
        // the plate under it: a white plate, three black bars where the words are
        rect(g, &f, 0x7a7c78, -0.36, 0.36, 1.66, 1.94, z - 0.012);
        rect(g, &f, SIGN_WHITE, -0.34, 0.34, 1.68, 1.92, z);
        rect(g, &f, BLACK, -0.24, 0.24, 1.84, 1.875, z + 0.004);
        rect(g, &f, BLACK, -0.18, 0.18, 1.77, 1.8, z + 0.004);
        rect(g, &f, BLACK, -0.24, 0.24, 1.70, 1.735, z + 0.004);
        g.c.colliders.push(Collider { min_x: q[0] - 0.06, max_x: q[0] + 0.06, min_z: q[1] - 0.06, max_z: q[1] + 0.06, h: 2.75, los: false });
    });
}
