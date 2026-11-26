//! Names in the world: street name plates at junctions, fingerposts where the main roads meet
//! other roads, the town sign on each main road in, bus stop flags, and name boards for the
//! places that have none of their own. All lettering is `Gen::sign` (the road-sign sans of `signfont.rs`).
use super::*;
use crate::roads::{self, add, cross, dist, dot, left, mul, spots::Spot, sub, unit, Class, Net, P};
use crate::grid::CELL;
use crate::math::hash;

/// Splits a name over two lines if it is long: (first, second or "").
fn two_lines(text: &str, max: usize) -> (String, String) {
    if text.chars().count() <= max {
        return (text.to_string(), String::new());
    }
    let words: Vec<&str> = text.split(' ').collect();
    let mut best = (usize::MAX, 1);
    for k in 1..words.len() {
        let (a, b) = (words[..k].join(" ").chars().count(), words[k..].join(" ").chars().count());
        if a.max(b) < best.0 {
            best = (a.max(b), k);
        }
    }
    (words[..best.1].join(" "), words[best.1..].join(" "))
}

/// A quarter-mile figure as the old fingerposts gave it: "1/4", "1 1/2", "2".
pub fn miles(metres: f32) -> String {
    let q = ((metres / 1609.0) * 4.0).round().max(1.0) as u32;
    match (q / 4, q % 4) {
        (0, r) => ["", "1/4", "1/2", "3/4"][r as usize].to_string(),
        (w, 0) => w.to_string(),
        (w, r) => format!("{} {}", w, ["", "1/4", "1/2", "3/4"][r as usize]),
    }
}

impl Gen {
    /// A street name plate on two short posts: white with a black edge, standing on the ground
    /// at the frame's origin and read from its front.
    pub(super) fn name_plate(&mut self, f: &F, text: &str) {
        let px = 0.03;
        let (a, b) = two_lines(&text.to_uppercase(), 13);
        // (the plate keeps the 5 x 7 font's measure, six of its pixels a letter, which leaves the
        // sign font a margin each side; its posts, and so who walks round them, as they were)
        let n = a.chars().count().max(b.chars().count()) as f32;
        let w = n * 6.0 * px + 0.22;
        let hgt = if b.is_empty() { 0.34 } else { 0.62 };
        let (wx, wz) = f.p(0.0, 0.0);
        on_ground(self, wx, wz, |g| {
            for s in [-1.0f32, 1.0] {
                g.cbox(f, 0x2a2c2e, s * (w / 2.0 - 0.12) - 0.035, 0.0, s * (w / 2.0 - 0.12) + 0.035, 0.07, 0.0, 0.75 + hgt);
            }
            g.cbox(f, 0x1c1c1e, -w / 2.0, -0.035, w / 2.0, 0.0, 0.72, 0.78 + hgt);
            g.cbox(f, 0xf2f0e6, -w / 2.0 + 0.03, -0.045, w / 2.0 - 0.03, -0.03, 0.75, 0.75 + hgt);
            if b.is_empty() {
                g.sign(f, &a, 0.0, 0.815, -0.05, px, 0x141416);
            } else {
                g.sign(f, &a, 0.0, 1.095, -0.05, px, 0x141416);
                g.sign(f, &b, 0.0, 0.815, -0.05, px, 0x141416);
            }
        });
        self.gcoll(f, -w / 2.0, -0.06, w / 2.0, 0.08, 1.2, false);
    }

    /// A fingerpost at a world point: a white post with a finial and an arm for each
    /// (the way it points, a unit vector on the map; its text). Arms pointing much the same way
    /// stack down the post. Each arm is lettered on both faces.
    pub(super) fn fingerpost(&mut self, x: f32, z: f32, arms: &[(P, String)]) {
        on_ground(self, x, z, |g| {
            g.p.col(0xf2f0e6).prism(&tr(x, 0.0, z), 0.075, 0.06, 3.1, 8, false);
            g.p.col(0x1c1c1e).prism(&tr(x, 0.0, z), 0.085, 0.085, 0.5, 8, false);
            g.p.solid.ball(v3(x, 3.18, z), v3(0.12, 0.12, 0.12), 6, 4, pal_uv(0x1c1c1e));
            for (k, (u, text)) in arms.iter().enumerate() {
                let px = 0.027;
                let len = super::places::sign_w(text, px) + 0.3;
                let level = arms[..k].iter().filter(|a| dot(a.0, *u) > 0.8).count();
                let y = 2.72 - level as f32 * 0.3;
                // the arm runs out from the post along its direction; its two faces look
                // across it
                let t = 0.022;
                let m = 0.08 + len * 0.5;
                let f = F::free(x + u[0] * m, z + u[1] * m, u[0], u[1]);
                g.cbox(&f, 0xf2f0e6, -len * 0.5, -t, len * 0.5, t, y, y + 0.25);
                // (the camera keeps out of it; whoever walks under it does not touch it)
                let gy = ground_y(x, z);
                g.c.screens.push((Obb { cx: x + u[0] * m, cz: z + u[1] * m, ax: u[0], az: u[1], hx: len * 0.5, hz: t, h: gy + y + 0.25, los: false }, gy + y));
                for b in [f, f.turned()] {
                    g.sign(&b, text, 0.0, y + 0.03, -t - 0.006, px, 0x141416);
                }
            }
        });
        self.c.colliders.push(Collider { min_x: x - 0.12, max_x: x + 0.12, min_z: z - 0.12, max_z: z + 0.12, h: ground_y(x, z) + 3.0, los: false });
    }

    /// The sign at the edge of the town, on two posts, read from the frame's front.
    pub(super) fn town_sign(&mut self, f: &F) {
        let (wx, wz) = f.p(0.0, 0.0);
        on_ground(self, wx, wz, |g| {
            for s in [-0.85f32, 0.85] {
                g.cbox(f, 0x5a5f63, s - 0.04, 0.0, s + 0.04, 0.08, 0.0, 2.1);
            }
            g.cbox(f, 0x1c1c1e, -1.2, -0.04, 1.2, 0.0, 1.0, 2.2);
            g.cbox(f, 0xf2f0e6, -1.16, -0.05, 1.16, -0.035, 1.04, 2.16);
            g.sign(f, "SKELBY", 0.0, 1.62, -0.056, 0.058, 0x141416);
            g.sign(f, "welcomes", 0.0, 1.36, -0.056, 0.026, 0x141416);
            g.sign(f, "careful drivers", 0.0, 1.12, -0.056, 0.026, 0x141416);
        });
        self.gcoll(f, -1.2, -0.08, 1.2, 0.1, 2.2, false);
    }

    /// A bus stop flag on a pole with the routes that call, read from the frame's front.
    pub(super) fn bus_flag(&mut self, f: &F, routes: &str) {
        let (wx, wz) = f.p(0.0, 0.0);
        on_ground(self, wx, wz, |g| {
            g.cbox(f, 0x5a5f63, -0.035, -0.035, 0.035, 0.035, 0.0, 2.75);
            for back in [false, true] {
                let b = if back { f.turned() } else { *f };
                let s = if back { -1.0 } else { 1.0 };
                g.cbox(&b, 0xd8b83a, s * 0.04 - 0.0 - if s > 0.0 { 0.0 } else { 0.62 }, -0.02, s * 0.04 + if s > 0.0 { 0.62 } else { 0.0 }, 0.0, 2.2, 2.7);
                let xc = s * 0.35;
                g.sign(&b, "BUS", xc, 2.5, -0.028, 0.026, 0x141416);
                g.sign(&b, "STOP", xc, 2.3, -0.028, 0.02, 0x141416);
            }
            g.cbox(f, 0xf2f0e6, 0.04, -0.02, 0.66, 0.0, 1.5, 2.12);
            let (a, b) = two_lines(routes, 12);
            g.sign(f, &a, 0.35, 1.86, -0.028, 0.014, 0x141416);
            g.sign(f, &b, 0.35, 1.66, -0.028, 0.014, 0x141416);
        });
    }
}

/// The places the fingerposts point to, most important first: (name on the arm, x, z).
fn destinations() -> &'static Vec<(String, f32, f32)> {
    use std::sync::OnceLock;
    static D: OnceLock<Vec<(String, f32, f32)>> = OnceLock::new();
    D.get_or_init(|| {
        let lay = &roads::net().layout;
        let mut v: Vec<(String, f32, f32)> = vec![];
        let short = |kind: &str, name: &str| match kind {
            "market" => "Town Centre".to_string(),
            "pier" => "The Front".to_string(),
            "busstation" => "Bus Station".to_string(),
            "football" => "Football Ground".to_string(),
            "power" => "Beckfoot Works".to_string(),
            "mast" => "Skelby Moor".to_string(),
            "enginehouse" => "Blea Rigg".to_string(),
            "station" => "Station".to_string(),
            "prison" => "HM Prison".to_string(),
            _ => name.to_string(),
        };
        let groups: [&[&str]; 7] = [&["market"], &["pier"], &["station", "busstation"], &["power", "football"], &["mast", "enginehouse"], &["fair", "cemetery", "school", "scrapyard", "allotments"], &["farm"]];
        for (k, kinds) in groups.iter().enumerate() {
            for p in lay.places.iter().filter(|p| kinds.contains(&p.kind.as_str())) {
                let s = short(&p.kind, &p.name);
                if !v.iter().any(|d| d.0 == s) {
                    v.push((s, p.x, p.z));
                }
            }
            if k == 3 {
                // the harbour has no landmark of its own: the middle of its basin
                if let Some(a) = lay.areas.iter().find(|a| a.kind == "basin") {
                    let c = roads::poly_centroid(&a.poly);
                    v.push(("Coble Landing".to_string(), c[0], c[1]));
                }
                // the hills: The Quarry, by its car park where it has one
                for h in &lay.hills {
                    let park = lay.areas.iter().find(|a| a.name.starts_with("Quarry Car Park")).map(|a| roads::poly_centroid(&a.poly));
                    let at = park.unwrap_or(h.c);
                    v.push((h.name.clone(), at[0], at[1]));
                }
            }
        }
        v
    })
}

/// One road leaving a junction: its edge, the point where its own carriageway starts (the
/// junction's mouth), the way it leaves (and a way further out, for where it goes), its class.
struct Arm {
    e: u32,
    p: P,
    d: P,
    far: P,
    class: Class,
}

fn arms(n: &Net, ni: u32) -> Vec<Arm> {
    let nd = &n.nodes[ni as usize];
    nd.out
        .iter()
        .map(|&(e, at_b)| {
            let ed = &n.edges[e as usize];
            let (p, d) = ed.at(if at_b { ed.len - ed.tb } else { ed.ta });
            let (q, _) = ed.at(if at_b { (ed.len - 60.0).max(0.0) } else { 60.0f32.min(ed.len) });
            Arm { e, p, d: if at_b { mul(d, -1.0) } else { d }, far: unit(sub(q, [nd.x, nd.z])), class: ed.class }
        })
        .collect()
}

/// The arms of the fingerpost at a junction, if it has one: where a main road meets other
/// roads (roundabouts included), and at some junctions of three or more lanes out in the
/// country. Up to two places each way: (the way the arm points, its lettering).
pub fn fingerpost_arms(ni: u32) -> Vec<(P, String)> {
    let n = roads::net();
    let nd = &n.nodes[ni as usize];
    let mut out = vec![];
    let a = arms(n, ni);
    let ways: Vec<&Arm> = a.iter().filter(|a| a.class.traffic() && !(n.edges[a.e as usize].oneway)).collect();
    let main = a.iter().any(|a| matches!(a.class, Class::Main | Class::A | Class::Dual));
    let country = n.layout.district_at([nd.x, nd.z]).is_none();
    let lanes = country && ways.iter().all(|a| matches!(a.class, Class::Lane | Class::A | Class::Main)) && hash(n.nkey(ni), 1, 91) % 2 == 0;
    if a.iter().filter(|a| a.class.traffic()).count() < 3 || !(main || lanes) {
        return out;
    }
    let mut used: Vec<&str> = vec![];
    for arm in ways {
        let u = arm.far;
        let mut got = 0;
        for (name, dx, dz) in destinations() {
            let r = [dx - nd.x, dz - nd.z];
            let (along, across) = (dot(r, u), cross(u, r).abs());
            // farms only when they are close; everything else from anywhere ahead
            let farm = name.ends_with("Farm");
            if along < 150.0 || across > along * 0.8 || (farm && along + across > 900.0) || used.contains(&name.as_str()) {
                continue;
            }
            used.push(name);
            out.push((u, format!("{} {}", name, miles(along + across))));
            got += 1;
            if got == 2 {
                break;
            }
        }
    }
    out
}

/// Where the town signs stand: on the verge of each main road coming into Skelby, on the left
/// of the traffic coming in, facing it, a little before the first houses. (x, z, the way it
/// faces.)
pub fn town_signs() -> &'static Vec<(P, P)> {
    use std::sync::OnceLock;
    static T: OnceLock<Vec<(P, P)>> = OnceLock::new();
    T.get_or_init(|| {
        let n = roads::net();
        let lay = &n.layout;
        let town = |p: P| lay.district_at(p).is_some_and(|d| lay.districts[d].pattern != crate::roads::layout::Pattern::Village);
        let mut v: Vec<(P, P)> = vec![];
        for (e, ed) in n.edges.iter().enumerate() {
            if !matches!(ed.class, Class::A | Class::Main) || ed.oneway {
                continue;
            }
            let mut s = ed.ta + 4.0;
            let mut was = town(ed.at(s).0);
            while s < ed.len - ed.tb - 4.0 {
                let now = town(ed.at(s).0);
                if now != was {
                    // coming in is the way from country to town: back out 35 m into the country
                    let into = if now { 1.0 } else { -1.0 };
                    let at = s - into * 35.0;
                    if at > ed.ta + 2.0 && at < ed.len - ed.tb - 2.0 {
                        let sp = Spot { e: e as u32, s: at, side: into };
                        // (its board, 2.4 m wide, faces the traffic: its near end half a metre
                        // from the kerb at least)
                        let p = n.out(sp, (ed.class.half() + ed.class.verge().max(1.4) * 0.7 + 0.4).max(ed.class.half() + 1.75));
                        if !town(p) && !v.iter().any(|q| dist(q.0, p) < 300.0) {
                            v.push((p, mul(n.lane_dir(sp), -1.0)));
                        }
                    }
                    was = now;
                }
                s += 8.0;
            }
        }
        v
    })
}

/// The name plates at a junction: in town at every junction of three or more roads, a plate for
/// each named street at the back of the pavement just round its corner, facing across it; out
/// of town a lane has its name where it leaves a bigger road. (Where, the way it faces, the
/// name.)
pub fn plates_at(ni: u32) -> Vec<(P, P, &'static str)> {
    let n = roads::net();
    let nd = &n.nodes[ni as usize];
    let a = arms(n, ni);
    let mut out = vec![];
    if a.len() < 3 {
        return out;
    }
    let town = n.layout.district_at([nd.x, nd.z]).is_some();
    let big = a.iter().any(|a| matches!(a.class, Class::Main | Class::A | Class::Dual));
    for arm in &a {
        let name = n.name(arm.e);
        let ed = &n.edges[arm.e as usize];
        if name.is_empty() || ed.oneway || ed.len - ed.ta - ed.tb < 12.0 {
            continue;
        }
        let o = match arm.class {
            Class::Main | Class::Street | Class::Estate | Class::Terrace if town => arm.class.corridor() - 0.35,
            Class::Lane if big => arm.class.half() + arm.class.verge() + 0.6,
            _ => continue,
        };
        let l = left(arm.d);
        // just round the corner, or further along where the corner is still the junction's
        let Some(p) = [3.5, 6.0, 9.0, 13.0].iter().map(|s| add(add(arm.p, mul(arm.d, *s)), mul(l, o))).find(|p| off_carriageway(n, *p, PLATE_REACH)) else { continue };
        out.push((p, mul(l, -1.0), name));
    }
    out
}

/// How far from its middle a name plate reaches (its posts, or the end of the plate), and a
/// fingerpost's post.
const PLATE_REACH: f32 = 0.8;
const POST_REACH: f32 = 0.15;

/// Does something standing at `p`, reaching `r` metres from it, keep half a metre off every
/// carriageway that traffic uses, out of every junction and roundabout (`Net::clearance`), and
/// off the railway and out from under its bridges (`signals::off_railway`: a bypass lamp stood
/// in the cutting under the bypass's bridge over the line, V40)?
pub(crate) fn off_carriageway(n: &Net, p: P, r: f32) -> bool {
    n.clearance(p, |e| e.class.traffic(), |c| c.half()) >= r + 0.5 && crate::signals::off_railway(n, p)
}

/// The fingerpost at a junction, if it has one: where it stands (on the pavement or verge of
/// the first road out, just past the corner) and its arms.
pub fn fingerpost_at(ni: u32) -> Option<(P, Vec<(P, String)>)> {
    let n = roads::net();
    let fp = fingerpost_arms(ni);
    if fp.is_empty() {
        return None;
    }
    let nd = &n.nodes[ni as usize];
    let town = n.layout.district_at([nd.x, nd.z]).is_some();
    // on the first road out that has a place for it clear of the carriageways: 6 m past the
    // corner, or further along (the first road's corner may still be the junction itself, or the
    // next road's carriageway where two meet at a narrow angle: one stood in the middle of the
    // junction at the foot of Staithe Bank, P28)
    let a = arms(n, ni);
    a.iter()
        .filter(|a| a.class.traffic() && !n.edges[a.e as usize].oneway)
        .flat_map(|arm| {
            let c = arm.class;
            let o = if c.pavement() > 0.0 && (town || c != Class::A) { c.corridor() - 1.0 } else { c.half() + c.verge().max(1.2) * 0.7 + 0.3 };
            [6.0, 9.0, 12.0, 16.0].map(|s| add(add(arm.p, mul(arm.d, s)), mul(left(arm.d), -o)))
        })
        .find(|p| off_carriageway(n, *p, POST_REACH))
        .map(|p| (p, fp))
}

/// Everything a tile owns in the way of signs: the name plates and the fingerposts of the
/// junctions in it, and the town signs standing in it. (The bus stops' flags go up with the
/// stops, `graph::edge_surface`.)
pub(super) fn tile_signs(g: &mut Gen, x0: f32, z0: f32) {
    let n = roads::net();
    let inside = |p: P| p[0] >= x0 && p[0] < x0 + CELL && p[1] >= z0 && p[1] < z0 + CELL;
    for ni in n.nodes_in(x0, z0, x0 + CELL, z0 + CELL) {
        let nd = &n.nodes[ni as usize];
        if !inside([nd.x, nd.z]) {
            continue;
        }
        for (p, f, name) in plates_at(ni) {
            g.name_plate(&F::facing(p[0], p[1], f), name);
        }
        if let Some((p, arms)) = fingerpost_at(ni) {
            g.fingerpost(p[0], p[1], &arms);
        }
    }
    for (p, f) in town_signs() {
        if inside(*p) {
            g.town_sign(&F::facing(p[0], p[1], *f));
            super::furniture::limit_sign(g, *p, *f);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every fingerpost and name plate stands off the carriageway and out of the junction: its
    /// post half a metre and more from every kerb of a road that traffic uses, outside every
    /// roundabout's ring and every plain junction's rim (`Net::clearance`). The fingerpost at the
    /// foot of Staithe Bank, where Garth Road comes up to it, stood in the middle of the junction
    /// and Sophi's van drove through it (P28).
    #[test]
    fn fingerposts_and_name_plates_stand_off_the_carriageway() {
        let n = roads::net();
        let (mut posts, mut plates) = (0, 0);
        for ni in 0..n.nodes.len() as u32 {
            if let Some((p, _)) = fingerpost_at(ni) {
                let c = n.clearance(p, |e| e.class.traffic(), |c| c.half());
                assert!(c >= POST_REACH + 0.5, "the fingerpost at {:.1}, {:.1} is {c:.2} m from the carriageway", p[0], p[1]);
                posts += 1;
            }
            for (p, _, name) in plates_at(ni) {
                let c = n.clearance(p, |e| e.class.traffic(), |c| c.half());
                assert!(c >= PLATE_REACH + 0.5, "the {name} plate at {:.1}, {:.1} is {c:.2} m from the carriageway", p[0], p[1]);
                plates += 1;
            }
        }
        println!("{posts} fingerposts, {plates} name plates");
        assert!(posts > 20 && plates > 300, "{posts} fingerposts, {plates} name plates");
        // the one at the foot of Staithe Bank: on the pavement, not in the junction
        let ni = n.nearest_node(-125.0, -559.0, 20.0).unwrap();
        let (p, arms) = fingerpost_at(ni).expect("a fingerpost where Garth Road meets Staithe Bank");
        let nd = &n.nodes[ni as usize];
        println!("foot of Staithe Bank: node {:.1}, {:.1}, the post at {:.1}, {:.1}, {} arms", nd.x, nd.z, p[0], p[1], arms.len());
        assert!(n.clearance(p, |e| e.class.traffic(), |c| c.half()) >= 0.65);
    }
}
