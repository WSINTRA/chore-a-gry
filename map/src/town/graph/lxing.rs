//! The level crossings (`roads::signals::crossings`): automatic half barriers as a late-90s branch line
//! has them where a lane or a main road crosses it on the level. Across the road, dark rubber
//! panels between and either side of the rails, flush with the road and its pavements or verges,
//! the rails' heads in them with their flangeways (the ballast stops at the edge of the road,
//! `graph::rails`); on each approach a solid stop line across the left-hand lane, the barrier's
//! machine on the left with its boom, a light unit on a post either side of the road (two red
//! lamps on a black backboard with a white edge, an amber one under them, "STOP WHEN LIGHTS
//! SHOW" under that), and back along the road the red triangle with the gate in it over a
//! "LEVEL CROSSING" plate. The lines along the road stop short of the stop lines and start again
//! beyond them (`edge_surface`). The lamps' lit faces and the booms move: they are
//! `render/signals.rs`'s; here are their dark lenses and the machine they turn on.
use super::*;
use crate::roads::signals::{crossings, Approach, Crossing, BOOM_Y, LX_AMBER_Y, LX_LAMP_OUT, LX_RED_X, LX_RED_Y, PANEL};

/// The rubber of the panels, the joints between them, the rails' heads, the flangeways.
const RUBBER: u32 = 0x33312e;
const JOINT: u32 = 0x1c1b1a;
const RAIL_HEAD: u32 = 0x9a9a9c;
const FLANGE: u32 = 0x141414;
const POST_GREY: u32 = 0x8a8c88;
const BLACK: u32 = 0x161616;
const SIGN_RED: u32 = 0xb8231e;
const SIGN_WHITE: u32 = 0xeeeee8;

/// Everything of the crossings that stands in the tile at (`x0`, `z0`).
pub(super) fn build(g: &mut Gen, n: &Net, gr: &ground::Ground, x0: f32, z0: f32) {
    for c in crossings() {
        if c.at[0] < x0 - 120.0 || c.at[0] > x0 + CELL + 120.0 || c.at[1] < z0 - 120.0 || c.at[1] > z0 + CELL + 120.0 {
            continue;
        }
        if inside(x0, z0, c.at) {
            panels(g, n, gr, c);
        }
        for a in c.approaches() {
            approach(g, n, gr, c, &a, x0, z0);
        }
    }
}

/// The height of the road's surface at `p` near the crossing: the road's own height there, and
/// over it the carriageway's skin, or a pavement's or a verge's top for a point `o` metres from
/// its centre line.
fn surface_at(n: &Net, gr: &ground::Ground, c: &Crossing, p: P, o: f32) -> f32 {
    let ed = &n.edges[c.e as usize];
    let cl = c.class;
    let s = (c.s + dot(sub(p, c.at), c.d)).clamp(0.0, ed.len);
    let o = o.abs();
    gr.profile(n, c.e, s)
        + if o <= cl.half() {
            SKIN
        } else if cl == Class::Estate || (cl.pavement() > 0.0 && o > cl.half() + cl.verge()) {
            PAVE_Y + SKIN
        } else {
            0.03
        }
}

/// The panels and the rails across the road: in the rails' own frame, `a` metres along them
/// from the middle of the road and `b` across them.
fn panels(g: &mut Gen, n: &Net, gr: &ground::Ground, c: &Crossing) {
    let sin = c.sin();
    let lr = left(c.r);
    let reach = (c.reach() + 0.3) / sin;
    let pt = |a: f32, b: f32| add(add(c.at, mul(c.r, a)), mul(lr, b));
    // the slabs along the rails: cut where they cross a kerb line (so each lies at one level)
    // and otherwise every 1.2 m
    let mut cuts: Vec<f32> = vec![-reach, reach];
    let cl = c.class;
    for o in [cl.half(), cl.half() + cl.verge()] {
        if o > 0.0 && o < c.reach() {
            cuts.push(o / sin);
            cuts.push(-o / sin);
        }
    }
    let mut a = -reach + 1.2;
    while a < reach - 0.3 {
        cuts.push(a);
        a += 1.2;
    }
    cuts.sort_by(f32::total_cmp);
    cuts.dedup_by(|x, y| (*x - *y).abs() < 0.2);
    let l = g.lift;
    let lay = |g: &mut Gen, hex: u32, a0: f32, a1: f32, b0: f32, b1: f32, dy: f32| {
        // a slab lies at the level of what is under the middle of its length (one between two
        // kerb lines is all carriageway, or all pavement), following the road's own rise
        let om = dot(sub(pt((a0 + a1) * 0.5, 0.0), c.at), left(c.d));
        let v = |a: f32, b: f32| {
            let p = pt(a, b);
            v3(p[0], surface_at(n, gr, c, p, om) + dy - l, p[1])
        };
        // (facing up whichever way round the rails' frame turns)
        let q = [v(a0, b1), v(a1, b1), v(a1, b0), v(a0, b0)];
        let q = if (q[1] - q[0]).cross(&(q[2] - q[0])).y > 0.0 { q } else { [q[3], q[2], q[1], q[0]] };
        g.p.col(hex).quad_n(q, [(0.0, 0.0); 4], [Vector3::y(); 4]);
    };
    for w in cuts.windows(2) {
        let (a0, a1) = (w[0], w[1]);
        // the rubber between and beside the rails, the joint along the slab's end
        for (b0, b1) in [(-PANEL, -0.78), (-0.62, 0.62), (0.78, PANEL)] {
            lay(g, RUBBER, a0 + 0.02, a1 - 0.02, b0, b1, 0.012);
        }
        lay(g, JOINT, a0, a1, -PANEL - 0.05, PANEL + 0.05, 0.006);
        // the rails' heads (where the track's are, `graph::rails`) with the flangeway inside each
        for s in [-1.0f32, 1.0] {
            lay(g, RAIL_HEAD, a0, a1, s * 0.72 - 0.04, s * 0.72 + 0.04, 0.016);
            let (f0, f1) = if s > 0.0 { (0.62, 0.68) } else { (-0.68, -0.62) };
            lay(g, FLANGE, a0, a1, f0, f1, 0.010);
        }
    }
    // the edging along each side of the panels: a concrete strip
    for b in [-PANEL - 0.12, PANEL] {
        for w in cuts.windows(2) {
            lay(g, 0x9a968c, w[0], w[1], b, b + 0.12, 0.01);
        }
    }
}

/// A flat convex shape on a sign, in the sign's frame: `pts` as the viewer in front sees them
/// (u to their right, v up), `z` in front of the sign's face.
pub(super) fn shape(g: &mut Gen, f: &F, hex: u32, pts: &[(f32, f32)], z: f32) {
    let v = |p: (f32, f32)| f.v(-p.0, p.1, -z);
    for k in 1..pts.len() - 1 {
        g.p.col(hex).quad2([v(pts[0]), v(pts[k]), v(pts[k + 1]), v(pts[k + 1])], [(0.0, 0.0); 4]);
    }
}

pub(super) fn rect(g: &mut Gen, f: &F, hex: u32, u0: f32, u1: f32, v0: f32, v1: f32, z: f32) {
    shape(g, f, hex, &[(u0, v0), (u1, v0), (u1, v1), (u0, v1)], z);
}

/// A round lens (dark: the renderer lights it) at (u, v) on a face, `r` across.
fn lens(g: &mut Gen, f: &F, hex: u32, u: f32, v: f32, r: f32, z: f32) {
    let pts: Vec<(f32, f32)> = (0..12).map(|k| {
        let a = k as f32 * std::f32::consts::TAU / 12.0;
        (u + a.cos() * r, v + a.sin() * r)
    }).collect();
    shape(g, f, hex, &pts, z);
}

/// One approach: its stop line, the barrier's machine, the light units on their posts, and the
/// warning sign back along the road.
fn approach(g: &mut Gen, n: &Net, gr: &ground::Ground, c: &Crossing, a: &Approach, x0: f32, z0: f32) {
    let ed = &n.edges[c.e as usize];
    let cl = c.class;
    let half = cl.half();
    let face = mul(a.travel, -1.0);
    // the stop line across the left-hand lane
    let sec_at = |s: f32| {
        let (p, d) = ed.at(s);
        Sec { p, l: left(d), y: gr.profile(n, c.e, s), s }
    };
    if inside(x0, z0, ed.at(a.stop_s).0) {
        let (sa, sb) = (sec_at(a.stop_s - 0.15), sec_at(a.stop_s + 0.15));
        // (left of the traffic coming: on the edge's left when it comes along it)
        let side: f32 = if a.side < 0.0 { 1.0 } else { -1.0 };
        g.stripe(WHITE, &sa, &sb, (side * 0.12).min(side * (half - 0.25)), (side * 0.12).max(side * (half - 0.25)));
    }
    // the barrier's machine: a grey cabinet on a concrete plinth, the boom's hub on its side to
    // the road
    let h = a.hinge;
    if inside(x0, z0, h) {
        let back = add(h, mul(a.boom_dir, -0.42));
        let f = F::facing(back[0], back[1], face);
        on_ground(g, back[0], back[1], |g| {
            g.cbox(&f, 0x8c8a84, -0.55, -0.45, 0.55, 0.45, -0.3, 0.12);
            g.cbox(&f, 0xa4a8a6, -0.3, -0.26, 0.3, 0.26, 0.12, 1.25);
            g.cbox(&f, 0x7a7e7c, -0.33, -0.29, 0.33, 0.29, 1.25, 1.31);
            g.c.obbs.push(Obb { cx: back[0], cz: back[1], ax: f.p(1.0, 0.0).0 - f.ox, az: f.p(1.0, 0.0).1 - f.oz, hx: 0.33, hz: 0.29, h: 1.3, los: false });
        });
        on_ground(g, h[0], h[1], |g| {
            let m = tr(h[0], BOOM_Y, h[1]) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), face[0].atan2(face[1])).to_homogeneous() * nalgebra::Matrix4::new_rotation(Vector3::x() * std::f32::consts::FRAC_PI_2);
            g.p.col(0x2a2a2a).prism(&(m * tr(0.0, -0.2, 0.0)), 0.12, 0.12, 0.4, 10, true);
        });
    }
    // the light units: a grey post, the backboard with its white edge, the lamps in their hoods,
    // the plate under them
    for p in &a.posts {
        if !inside(x0, z0, *p) {
            continue;
        }
        let f = F::facing(p[0], p[1], face);
        on_ground(g, p[0], p[1], |g| {
            g.p.col(POST_GREY).prism(&tr(p[0], 0.0, p[1]), 0.065, 0.06, 3.15, 8, true);
            let z = 0.1;
            rect(g, &f, SIGN_WHITE, -0.56, 0.56, LX_AMBER_Y - 0.17, LX_RED_Y + 0.25, z);
            rect(g, &f, BLACK, -0.52, 0.52, LX_AMBER_Y - 0.13, LX_RED_Y + 0.21, z + 0.004);
            g.cbox(&f, BLACK, -0.5, -(z - 0.01), 0.5, -(z - 0.06), LX_AMBER_Y - 0.12, LX_RED_Y + 0.2);
            for (u, v, r, hex) in [(-LX_RED_X, LX_RED_Y, 0.11, 0x3a0c0a), (LX_RED_X, LX_RED_Y, 0.11, 0x3a0c0a), (0.0, LX_AMBER_Y, 0.08, 0x3a2a08)] {
                lens(g, &f, hex, u, v, r, LX_LAMP_OUT - 0.01);
                // the lamp's body behind it, and the hood over it
                g.cbox(&f, BLACK, -u - r * 0.8, -(LX_LAMP_OUT - 0.012), -u + r * 0.8, -z - 0.006, v - r * 0.8, v + r * 0.8);
                g.cbox(&f, BLACK, -u - r - 0.02, -LX_LAMP_OUT - 0.12, -u + r + 0.02, -z - 0.008, v + r, v + r + 0.02);
            }
            // "STOP WHEN LIGHTS SHOW"
            rect(g, &f, BLACK, -0.5, 0.5, 1.83, 2.23, z);
            rect(g, &f, SIGN_WHITE, -0.48, 0.48, 1.85, 2.21, z + 0.004);
            g.sign(&f, "STOP WHEN", 0.0, 2.06, -(z + 0.008), 0.0145, BLACK);
            g.sign(&f, "LIGHTS SHOW", 0.0, 1.9, -(z + 0.008), 0.0145, BLACK);
            g.c.colliders.push(Collider { min_x: p[0] - 0.09, max_x: p[0] + 0.09, min_z: p[1] - 0.09, max_z: p[1] + 0.09, h: 3.2, los: false });
        });
    }
    // the warning sign: the red triangle with the gate (a crossing with barriers), and the plate
    let back = c.barrier_back();
    let far = if cl == Class::Lane { 45.0 } else { 60.0 };
    let (lo, hi) = (ed.ta + 3.0, ed.len - ed.tb - 3.0);
    let s = (c.s + a.side * (back + far)).clamp(lo, hi);
    if (s - c.s).abs() < back + 15.0 {
        return;
    }
    let (p, d) = ed.at(s);
    let o = if cl.pavement() > 0.0 && cl.verge() == 0.0 { half + cl.pavement() - 0.5 } else if cl.verge() > 0.0 { half + cl.verge() * 0.5 + 0.4 } else { half + 0.9 };
    let travel = mul(d, -a.side);
    let q = add(p, mul(left(travel), o));
    if !inside(x0, z0, q) || !crate::town::signs::off_carriageway(n, q, 0.1) {
        return;
    }
    warning_sign(g, q, mul(travel, -1.0));
}

/// The triangle with the gate over "LEVEL CROSSING", on a post at `q` facing `face`.
fn warning_sign(g: &mut Gen, q: P, face: P) {
    let f = F::facing(q[0], q[1], face);
    on_ground(g, q[0], q[1], |g| {
        g.p.col(POST_GREY).prism(&tr(q[0], 0.0, q[1]), 0.04, 0.04, 2.55, 8, true);
        let (cy, r) = (2.12, 0.55);
        let tri = |k: f32| [(0.0, cy + r * k), (-0.866 * r * k, cy - 0.5 * r * k), (0.866 * r * k, cy - 0.5 * r * k)];
        let z = 0.06;
        // the back of the plates (grey), the red border, the white middle
        shape(g, &f, 0x7a7c78, &tri(1.04), z - 0.012);
        shape(g, &f, SIGN_RED, &tri(1.0), z);
        shape(g, &f, SIGN_WHITE, &tri(0.72), z + 0.004);
        // the gate: top and bottom rails, the stiles and pales, the brace
        // (inside the white: at height y it is 0.577 x (its apex's height - y) across either side)
        let (gy, gw, gh) = (cy - 0.09, 0.2, 0.085);
        let zz = z + 0.008;
        rect(g, &f, BLACK, -gw, gw, gy + gh - 0.022, gy + gh, zz);
        rect(g, &f, BLACK, -gw, gw, gy - gh, gy - gh + 0.022, zz);
        for k in 0..5 {
            let u = -gw + k as f32 * gw * 0.5;
            rect(g, &f, BLACK, u - 0.011, u + 0.011, gy - gh, gy + gh, zz);
        }
        shape(g, &f, BLACK, &[(-gw, gy - gh), (-gw + 0.03, gy - gh), (gw, gy + gh - 0.03), (gw, gy + gh)], zz);
        // the plate under it
        rect(g, &f, SIGN_WHITE, -0.46, 0.46, 1.3, 1.66, z);
        rect(g, &f, BLACK, -0.44, 0.44, 1.32, 1.64, z + 0.002);
        rect(g, &f, SIGN_WHITE, -0.425, 0.425, 1.335, 1.625, z + 0.004);
        g.sign(&f, "LEVEL", 0.0, 1.5, -(z + 0.008), 0.0165, BLACK);
        g.sign(&f, "CROSSING", 0.0, 1.36, -(z + 0.008), 0.0165, BLACK);
        g.c.obbs.push(Obb { cx: q[0], cz: q[1], ax: -face[1], az: face[0], hx: 0.06, hz: 0.06, h: 2.0, los: false });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every level crossing has, on each approach, its barrier's machine by the hinge and a light
    /// unit's post either side of the road, the warning sign back along it, and none of them in
    /// the carriageway (V37).
    #[test]
    fn every_level_crossing_has_its_barriers_lights_and_signs() {
        let n = roads::net();
        let cs = crossings();
        assert!(cs.len() >= 3, "the three level crossings: {}", cs.len());
        for c in cs {
            let mut tiles = vec![];
            for dx in [-120.0f32, -40.0, 0.0, 40.0, 120.0] {
                for dz in [-120.0f32, -40.0, 0.0, 40.0, 120.0] {
                    let t = cell_of(c.at[0] + dx, c.at[1] + dz);
                    if !tiles.contains(&t) {
                        tiles.push(t);
                    }
                }
            }
            let cells = super::super::tests::build_tiles(&tiles);
            let colliders: Vec<_> = cells.iter().flat_map(|(_, cl)| cl.colliders.iter()).collect();
            let obbs: Vec<_> = cells.iter().flat_map(|(_, cl)| cl.obbs.iter()).collect();
            let name = n.name(c.e);
            for a in c.approaches() {
                let machine = add(a.hinge, mul(a.boom_dir, -0.42));
                assert!(obbs.iter().any(|o| (o.hx - 0.33).abs() < 0.01 && dist([o.cx, o.cz], machine) < 0.1), "{name}: a barrier at {:.1}, {:.1}", machine[0], machine[1]);
                for p in a.posts {
                    let found = colliders.iter().any(|k| ((k.min_x + k.max_x) * 0.5 - p[0]).abs() < 0.05 && ((k.min_z + k.max_z) * 0.5 - p[1]).abs() < 0.05 && k.max_x - k.min_x < 0.2);
                    assert!(found, "{name}: a light unit at {:.1}, {:.1}", p[0], p[1]);
                    assert!(n.clearance(p, |e| e.class.traffic(), |cl| cl.half()) > 0.3, "{name}: a light unit in the road");
                }
                assert!(n.clearance(machine, |e| e.class.traffic(), |cl| cl.half()) > 0.2, "{name}: the barrier's machine in the road");
            }
            let signs = obbs.iter().filter(|o| (o.hx - 0.06).abs() < 0.001 && (o.hz - 0.06).abs() < 0.001 && dist([o.cx, o.cz], c.at) < 140.0).count();
            assert!(signs >= 2, "{name}: the warning sign on each approach ({signs})");
            println!("{name}: {:.1}, {:.1}: two barriers, four light units, {signs} warning signs", c.at[0], c.at[1]);
        }
    }
}
